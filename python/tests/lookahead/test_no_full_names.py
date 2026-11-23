import ast
from pathlib import Path

import pytest

import optcg_ai.lookahead

ALLOWED_FROM_LINK = {"follower", "SeatOnly", "TableRefused", "DeckRefused"}


def violations(source: str) -> list[str]:
    """What in this source reaches the full game: a `full_` name, FullGame, optcg_engine, or anything from
    optcg_ai.engine_link but the allowed names, imported explicitly from it."""
    found = []
    for n in ast.walk(ast.parse(source)):
        if isinstance(n, ast.Attribute) and n.attr.startswith("full_"):
            found.append(f"calls {n.attr}")
        elif isinstance(n, ast.Name) and n.id == "FullGame":
            found.append("names FullGame")
        elif isinstance(n, ast.Import):
            for a in n.names:
                if a.name.split(".")[0] == "optcg_engine":
                    found.append(f"imports {a.name}")
                elif a.name == "optcg_ai.engine_link":
                    found.append("imports the engine_link module whole")
        elif isinstance(n, ast.ImportFrom):
            module = n.module or ""
            names = {a.name for a in n.names}
            if module.split(".")[0] == "optcg_engine":
                found.append(f"imports from {module}")
            elif module == "optcg_ai.engine_link" or (n.level and module == "engine_link"):
                if not names <= ALLOWED_FROM_LINK:
                    found.append(f"imports {sorted(names - ALLOWED_FROM_LINK)} from engine_link")
            elif "engine_link" in names:
                found.append("imports the engine_link module whole")
    return found


@pytest.mark.parametrize("source", [
    "g.full_decision()",
    "x = FullGame",
    "import optcg_engine",
    "import optcg_engine.sub as e",
    "from optcg_engine import new_game",
    "from optcg_ai.engine_link import full_table",
    "from optcg_ai.engine_link import *",
    "from optcg_ai import engine_link",
    "from optcg_ai import engine_link as link",
    "from .. import engine_link",
    "from ..engine_link import full_table",
    "import optcg_ai.engine_link",
    "import optcg_ai.engine_link as link",
])
def test_the_checker_catches(source):
    assert violations(source)


def test_the_checker_allows_the_seat_only_names():
    assert violations("from optcg_ai.engine_link import follower, SeatOnly, TableRefused, DeckRefused") == []
    assert violations("from ..engine_link import follower") == []
    assert violations("from optcg_ai import cards\nimport optcg_ai.lookahead.guesses") == []


def package_violations(pkg: Path) -> dict[str, list[str]]:
    """violations() for every .py file under `pkg`, subpackages too."""
    return {str(f.relative_to(pkg)): v for f in sorted(pkg.glob("**/*.py")) if (v := violations(f.read_text()))}


def test_the_checker_reads_subpackages(tmp_path):
    (tmp_path / "sub").mkdir()
    (tmp_path / "ok.py").write_text("x = 1\n")
    (tmp_path / "sub" / "deep.py").write_text("from optcg_ai import engine_link\n")
    assert list(package_violations(tmp_path)) == ["sub/deep.py"]


def test_the_lookahead_package_never_reaches_the_full_game():
    pkg = Path(optcg_ai.lookahead.__file__).parent
    assert list(pkg.glob("*.py"))
    assert package_violations(pkg) == {}
