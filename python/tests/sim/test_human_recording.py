"""Milestone 2, risk 3: each of Zach's decisions is captured as exactly one action from the bridge's own list.

A scripted stand-in plays seat 0 through the same input calls the UI makes, waiting 5 frames between the clicks
of one action (as a person pauses after selecting a card). Each recorded move carries the index the stand-in
meant to play, so the recorder's answer can be checked against it."""
import pytest

from optcg_ai.agents import RandomPolicy
from tests.sim.conftest import run_games

HUMAN = ["-optcgHumanSeat", "0", "-optcgScriptedHuman", "11", "-optcgScriptedHumanPause", "5",
         "-optcgMaxDecisions", "1500"]


@pytest.mark.sim
def test_every_human_choice_is_recorded_as_the_listed_action():
    result = run_games(RandomPolicy, n_games=6, workers=2, extra_args=HUMAN, timeout=300)
    moves = result.human_moves
    assert len(result.ends) == 6 and result.aborts == []
    assert moves and all(m.chosen == m.intended for m in moves)
    kinds = {m.actions[m.chosen]["kind"] for m in moves}
    buttons = {m.actions[m.chosen].get("button") for m in moves}
    assert {"deploy", "attack", "attach", "end_turn", "click"} <= kinds
    assert {"StartingHand_Keep", "StartingHand_Mulligan"} & buttons, "mulligan decisions get recorded"
    assert {"NoBlocker", "ResolveAttack"} & buttons, "passes get recorded"
    assert all(e.unattributed == 0 for e in result.ends)
    assert sum(e.human_moves for e in result.ends) == len(moves)
    assert all(d.actor == 1 for d in result.decisions), "the AI is never asked to play the human seat"


@pytest.mark.sim
def test_concede_ends_the_game_as_a_loss_and_the_next_game_starts():
    result = run_games(RandomPolicy, n_games=2, workers=1, extra_args=[*HUMAN, "-optcgDebugConcedeAtTurn", "3"], timeout=300)
    assert [e.reason for e in result.ends] == ["concede", "concede"]
    assert all(e.winner == 1 for e in result.ends)


@pytest.mark.sim
def test_the_config_decides_who_goes_first():
    firsts = [1, 0, 1, 1]
    result = run_games(RandomPolicy, n_games=4, workers=2, extra_args=HUMAN, timeout=300, firsts=firsts)
    assert len(result.ends) == 4
    states = [(d.game, d.step, d.state) for d in result.decisions] + [(m.game, m.step, m.state) for m in result.human_moves]
    for game in range(4):
        turn1 = min(((step, st) for g, step, st in states if g == game and st["turn"] == 1), key=lambda x: x[0])[1]
        turn2 = min(((step, st) for g, step, st in states if g == game and st["turn"] == 2), key=lambda x: x[0])[1]
        f = firsts[game]
        assert turn1["turn_player"] == f, f"game {game}"
        # first-turn rules for whoever goes first: no draw (5 cards), 1 DON; the other side then gets 2 DON
        assert len(turn1["players"][f]["hand"]) <= 5
        don = lambda p: p["don_active"] + p["don_rested"] + sum(c["don"] for c in p["characters"]) + p["leader"]["don"]
        assert don(turn1["players"][f]) == 1
        assert don(turn2["players"][1 - f]) == 2
        # both sides were dealt life (Rocks and Buggy are 5-life leaders), whoever goes first
        assert [len(p["life"]) for p in turn1["players"]] == [5, 5], f"game {game}"


@pytest.mark.sim
def test_both_players_mulligan_and_the_first_player_decides_first():
    firsts = [1, 0, 1, 0]
    result = run_games(RandomPolicy, n_games=4, workers=2, extra_args=HUMAN, timeout=300, firsts=firsts)
    assert len(result.ends) == 4
    mulligan = lambda actions: any(a.get("button") in ("StartingHand_Keep", "StartingHand_Mulligan") for a in actions)
    for game, f in enumerate(firsts):
        ai = [d.step for d in result.decisions if d.game == game and mulligan(d.actions)]
        human = [m.step for m in result.human_moves if m.game == game and mulligan(m.actions)]
        assert len(ai) == 1 and len(human) == 1, f"game {game}: each side decides its opening hand once"
        first_step, second_step = (ai[0], human[0]) if f == 1 else (human[0], ai[0])
        assert first_step < second_step, f"game {game}: the first player decides first"


def rz1_gaps(result) -> list[int]:
    """Move records missing from what reached Python: every RZ1 move line of a game, from the AI's decisions, his
    moves and the game end, should form one unbroken sequence."""
    by_game: dict[int, set[int]] = {}
    for d in result.decisions:
        by_game.setdefault(d.game, set()).update(seqs(d.log))
    for m in result.human_moves:
        by_game.setdefault(m.game, set()).update(seqs(m.log))
    for e in result.ends:
        by_game.setdefault(e.game, set()).update(seqs(e.log))
    gaps = []
    for s in by_game.values():
        if s:
            gaps += sorted(set(range(min(s), max(s) + 1)) - s)
    return gaps


def seqs(lines):
    """Sequence numbers of RZ1 records; move, SEM and DEFENDER records share one counter (CHK repeats a move's)."""
    out = set()
    for f in (line.split("|") for line in lines):
        if f[0] != "RZ1" or len(f) < 3:
            continue
        if f[1].isdigit():
            out.add(int(f[1]))
        elif f[1] in ("SEM", "DEFENDER") and f[2].isdigit():
            out.add(int(f[2]))
    return out


NOISY = [*HUMAN, "-optcgScriptedHumanNoise", "0.5"]


@pytest.mark.sim
def test_stray_clicks_never_break_a_game():
    """Half of the stand-in's actions start with an off-list input, as a person's would: clicking any card on the
    board (his, Rocks's, a DON, his trash), or pressing a shown button the bridge didn't list (Cancel after Attack,
    an ability that can't run). Games still finish; what is recorded is always a listed action; no log line is
    lost."""
    result = run_games(RandomPolicy, n_games=6, workers=2, extra_args=NOISY, timeout=400)
    assert len(result.ends) == 6 and result.aborts == []
    assert result.human_moves and all(0 <= m.chosen < len(m.actions) for m in result.human_moves)
    assert sum(e.off_list for e in result.ends) > 0, "the noise did press unlisted buttons"
    assert rz1_gaps(result) == []


@pytest.mark.sim
def test_a_concede_click_between_games_is_ignored():
    """Concede pressed while the next game is being prepared must not concede that next game."""
    result = run_games(RandomPolicy, n_games=2, workers=1, timeout=300,
                       extra_args=[*HUMAN, "-optcgDebugConcedeWhileWaiting"])
    assert [e.reason for e in result.ends] == ["win", "win"]
