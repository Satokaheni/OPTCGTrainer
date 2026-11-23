import collections
import dataclasses
import json
import shutil
from pathlib import Path

import pytest

from optcg_ai.agents import RandomPolicy
from tests.sim.conftest import run_games

pytestmark = pytest.mark.sim

FIXTURES = Path(__file__).resolve().parents[1] / "fixtures" / "decisions"
REQUIRED_PHASES = {"PlayerTurn_Action", "Attack_WaitOnCounters", "Attack_WaitOnBlocker", "Start_WaitOnMulliganChoice"}
MACRO_KINDS = {"deploy", "ability", "attack", "attach", "end_turn"}


@pytest.fixture(scope="module")
def twenty_games():
    return run_games(RandomPolicy, n_games=20)


def save_fixtures(result, per_phase: int = 8) -> list[dict]:
    """Keep a phase-stratified sample, each with the game's full log so far and the seat decks."""
    decks = {m.game: {"0": m.deck_a, "1": m.deck_b} for m in result.matchups}
    log_so_far: dict[int, list[str]] = collections.defaultdict(list)
    picked: list[dict] = []
    per = collections.Counter()
    shown_kept = False
    for d in result.decisions:
        log_so_far[d.game].extend(d.log)
        phase = d.state["phase"]
        keep = per[phase] < per_phase or (d.state["shown"] and not shown_kept)
        if keep:
            per[phase] += 1
            shown_kept = shown_kept or bool(d.state["shown"])
            picked.append({**dataclasses.asdict(d), "log_so_far": list(log_so_far[d.game]), "decks": decks[d.game]})
    if FIXTURES.exists():
        shutil.rmtree(FIXTURES)
    FIXTURES.mkdir(parents=True)
    for i, fx in enumerate(picked):
        (FIXTURES / f"{i:03d}_{fx['state']['phase']}.json").write_text(json.dumps(fx))
    return picked


def test_no_noops_no_stalls(twenty_games):
    result = twenty_games
    assert result.aborts == []
    assert len(result.ends) == 20
    assert all(e.reason == "win" for e in result.ends)
    assert sum(e.noops for e in result.ends) == 0
    assert sum(e.probe_fails for e in result.ends) == 0
    assert result.stats["stalls"] == 0

    picked = save_fixtures(result)
    assert len(picked) >= 30
    assert REQUIRED_PHASES <= {fx["state"]["phase"] for fx in picked}
    assert any(fx["state"]["shown"] for fx in picked)


def test_main_phase_uses_macros_only(twenty_games):
    # Top-level main-phase choices only: an effect resolving during the main phase (e.g. an On Play
    # "use this effect?") or a "which pending effect first" choice is answered with buttons/clicks.
    main = [d for d in twenty_games.decisions
            if d.state["phase"] == "PlayerTurn_Action" and d.state["effect"] is None and not d.state["action_choices"]]
    assert main
    for d in main:
        assert {a["kind"] for a in d.actions} <= MACRO_KINDS, d.actions


def test_macros_only_for_turn_player(twenty_games):
    # Main-phase moves belong to the player whose turn it is; solo-mode reaction frames flip the actor.
    for d in twenty_games.decisions:
        if {a["kind"] for a in d.actions} & MACRO_KINDS:
            assert d.actor == d.state["turn_player"], (d.state["phase"], d.actor, d.state["turn_player"])


def test_unenumerable_state_aborts_cleanly():
    result = run_games(RandomPolicy, n_games=2, extra_args=["-optcgDebugNoActions"], timeout=240)
    assert len(result.aborts) == 2
    assert all(reason.startswith("stall:") for _, _, reason in result.aborts)
    assert result.stats["stalls"] == 2
