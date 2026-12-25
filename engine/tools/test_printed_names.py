"""The file of printed names: the official card list comes first, then the newer card text, then the older."""
import json
import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))

import printed_names


def write(folder, name, cards):
    (folder / name).write_text("".join(json.dumps({"id": i, "name": n}) + "\n" for i, n in cards))


def test_the_first_source_that_has_a_card_names_it(tmp_path):
    write(tmp_path, "card_text_checks.jsonl", [("A-1", "Official")])
    write(tmp_path, "card_text_1.46b.jsonl", [("A-1", "Newer"), ("A-2", "Newer Two")])
    write(tmp_path, "card_text.jsonl", [("A-1", "Older"), ("A-2", "Older Two"), ("A-3", "Older Three")])
    out = tmp_path / "names.tsv"
    printed_names.main(tmp_path, out)
    lines = [l for l in out.read_text().splitlines() if not l.startswith("#")]
    assert lines == ["A-1\tOfficial", "A-2\tNewer Two", "A-3\tOlder Three"]


def test_the_file_in_the_repo_names_every_card_of_the_official_list():
    names = dict(l.split("\t") for l in (Path(__file__).resolve().parent.parent / "cards" / "printed-names.tsv").read_text().splitlines() if not l.startswith("#"))
    official = Path(__file__).resolve().parents[2] / "data" / "card_text_checks.jsonl"
    for line in official.read_text().splitlines():
        card = json.loads(line)
        assert names[card["id"]] == card["name"]
