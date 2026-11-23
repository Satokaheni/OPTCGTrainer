"""Milestone 2, risk 1: one human seat in solo mode.

Zach plays seat 0 through the normal UI while the bridge plays seat 1. In these tests a scripted human stands
in for him: it picks random legal actions and performs them through the same input calls the UI makes."""
import re

import pytest

from optcg_ai.agents import RandomPolicy
from tests.sim.conftest import run_games

HUMAN = ["-optcgHumanSeat", "0", "-optcgScriptedHuman", "7", "-optcgMaxDecisions", "1500"]


@pytest.mark.sim
def test_bridge_never_asks_for_the_human_seat():
    result = run_games(RandomPolicy, n_games=4, workers=2, extra_args=HUMAN)
    assert len(result.ends) == 4 and result.aborts == []
    assert result.decisions and all(d.actor == 1 for d in result.decisions)


@pytest.mark.sim
@pytest.mark.window
def test_board_stays_on_the_human_side(tmp_path):
    run_games(RandomPolicy, n_games=2, workers=1, windowed=True, log_dir=tmp_path,
              extra_args=[*HUMAN, "-optcgScreenshots", str(tmp_path)])
    views = re.findall(r"seat0_bottom=(\w+)", (tmp_path / "view.log").read_text())
    assert views and set(views) == {"True"}
    assert list(tmp_path.glob("turn*.png")), "one screenshot per turn, to look at by eye"


class TimingPolicy:
    """Plays the AI seat at random and notes when each AI decision and human move arrives."""

    def __init__(self):
        import random as _random
        import time as _time
        self._rng, self._now = _random.Random(0), _time.monotonic
        self.events: list[tuple[str, int, float]] = []

    def begin_game(self, worker, m):
        pass

    async def act(self, worker, d):
        self.events.append(("ai", d.game, self._now()))
        return self._rng.randrange(len(d.actions))

    def observe_human(self, worker, m):
        self.events.append(("human", m.game, self._now()))

    def end_game(self, worker, e):
        pass

    def abort_game(self, worker, game, reason):
        pass


@pytest.mark.sim
def test_ai_moves_are_spaced_by_the_delay():
    timing = TimingPolicy()
    result = run_games(lambda: timing, n_games=1, workers=1, timeout=300,
                       extra_args=[*HUMAN, "-optcgAiDelayMs", "300"])
    assert len(result.ends) == 1
    gaps = [b[2] - a[2] for a, b in zip(timing.events, timing.events[1:])
            if a[0] == b[0] == "ai" and a[1] == b[1]]
    assert len(gaps) > 10
    assert sorted(gaps)[len(gaps) // 2] >= 0.29


class SlowBetweenGames(RandomPolicy):
    """Takes a second after each game, as the play session's learning does."""

    def end_game(self, worker, e):
        import time as _time
        _time.sleep(1.0)
        super().end_game(worker, e)


@pytest.mark.sim
def test_the_window_keeps_running_while_the_next_game_is_prepared():
    result = run_games(SlowBetweenGames, n_games=2, workers=1, timeout=300, extra_args=HUMAN)
    assert len(result.ends) == 2
    assert result.ends[1].waited_frames > 30, "the sim kept drawing frames while it waited for its next game"


@pytest.mark.sim
def test_a_seat_with_no_decision_ends_as_a_stall_not_a_hang():
    """A person on the human seat with nothing the bridge can open for them would wait forever with every click
    dropped; the game ends as a stall (dropped) instead, and the next one can start."""
    result = run_games(RandomPolicy, n_games=1, workers=1, timeout=120,
                       extra_args=["-optcgHumanSeat", "0", "-optcgDebugNoActions", "-optcgStallFrames", "60"])
    assert [reason for *_, reason in result.aborts][0].startswith("stall:")


class SlowEveryFifth(RandomPolicy):
    """Takes a second to answer every 5th decision, as a look-ahead search would."""

    def __init__(self):
        super().__init__()
        self.n = 0

    async def act(self, worker, d):
        import asyncio
        self.n += 1
        if self.n % 5 == 0:
            await asyncio.sleep(1.0)
        return await super().act(worker, d)


@pytest.mark.sim
def test_the_sim_keeps_drawing_while_rocks_thinks():
    result = run_games(SlowEveryFifth, n_games=1, workers=1, timeout=600, extra_args=HUMAN)
    assert len(result.ends) == 1 and result.aborts == []
    assert result.ends[0].think_frames > 30, "the sim kept drawing frames while it waited for Rocks's answers"


class ThinksUntilTheGameEnds(RandomPolicy):
    """The first game's first decision never answers on its own: it waits until end_game/abort_game (or 60 s).
    Later games answer normally."""

    def __init__(self):
        super().__init__()
        self.stopped = None
        self.thinking_since = None
        self.stuck = False

    async def act(self, worker, d):
        import asyncio
        import time
        if d.game == 0 and self.stopped is None and not self.stuck:
            self.stuck = True
            self.thinking_since = time.monotonic()
            for _ in range(600):
                if self.stopped is not None:
                    break
                await asyncio.sleep(0.1)
            return 0
        return await super().act(worker, d)

    def end_game(self, worker, e):
        import time
        if e.game == 0:
            self.stopped = time.monotonic()
        super().end_game(worker, e)

    def abort_game(self, worker, game, reason):
        import time
        if game == 0:
            self.stopped = time.monotonic()
        super().abort_game(worker, game, reason)


@pytest.mark.sim
def test_a_concede_during_a_think_ends_the_game_as_a_concede():
    policy = ThinksUntilTheGameEnds()
    result = run_games(lambda: policy, n_games=2, workers=1, timeout=300,
                       extra_args=[*HUMAN, "-optcgDebugConcedeWhileThinking"])
    assert result.aborts == []
    assert len(result.ends) == 2
    first = next(e for e in result.ends if e.game == 0)
    assert (first.reason, first.winner) == ("concede", 1)
    assert policy.stopped - policy.thinking_since < 30, "the concede ended the think well before the 60 s limit"
    assert first.think_frames >= 30
    second = next(e for e in result.ends if e.game == 1)
    assert second.reason in ("win", "concede")
