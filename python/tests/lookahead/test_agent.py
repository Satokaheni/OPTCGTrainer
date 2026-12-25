import asyncio
import math
import time

import pytest

from optcg_ai.lookahead.agent import Choice, DecisionContext, LookaheadAgent, LookaheadConfig
from optcg_ai.lookahead.flat import FlatConfig
from optcg_ai.protocol import Decision
from tests.lookahead.toy import ToyGame, ToyPlayers, ToyTracker, toy_key

INFO_KEYS = {"net_pick", "pick", "candidates", "seconds", "passes", "lethal", "fallback", "forced",
             "worlds_mismatched", "worlds_failed"}


def table_eval(probs, value=0.25):
    """A stand-in for the net's root evaluation: the same probs and value for every decision."""
    return lambda ctx: (list(probs), value)


def make_ctx(game, keep=None, source="game", rocks_seat=0):
    d = game.full_decision()
    dec = Decision(game=0, step=0, actor=d["actor"], state=d["state"], log=d["log"], actions=d["actions"],
                   last_noop=False)
    return DecisionContext(dec, list(range(len(d["actions"]))) if keep is None else keep, None, ToyTracker(), {},
                           rocks_seat, game if source == "game" else source)


def toy_hooks(ctx):
    """The tree's node key and offered options for the toy: its decisions show no hidden card, and every action is
    offered."""
    return toy_key, None


def make_agent(probs, passes=8, players=None, seed=7, flat=None, factory=None, tree=False, **kw):
    cfg = LookaheadConfig(passes=passes, flat=flat or FlatConfig(block=2, lethal_worlds=4), tree=tree)
    if factory is None:
        factory = (lambda ctx: players) if players is not None else (lambda ctx: ToyPlayers())
    return LookaheadAgent(None, None, None, cfg, seed, players_factory=factory, root_eval=table_eval(probs),
                          tree_hooks=toy_hooks, **kw)


def open_position(seed=1):
    """Rocks (seat 0) to move on its own turn; nobody is close to winning."""
    return ToyGame.start(seed, first=0)


def own_lethal():
    """Rocks to move; Zach has no life and no cards, so attacking wins at once."""
    return ToyGame.position(0, life=[2, 0], hands=[[1], []], decks=[[1], []], seed=3)


def his_lethal():
    """Zach's attack is pending; Rocks has no life, so only the 2-counter stops it (action 0), not 'done' (action 1)."""
    return ToyGame.position(1, life=[0, 1], hands=[[2], [1]], decks=[[], []], seed=3, don=0, attacks=1,
                            pending_attack=True)


def test_a_forced_move_takes_no_time():
    calls = []
    agent = make_agent([1.0], factory=lambda ctx: calls.append(ctx) or ToyPlayers())
    agent.begin_game(0)
    before = agent.clock(0).own_left
    c = agent.decide(0, make_ctx(open_position(), keep=[2]))
    assert c.index == 0 and c.logp == pytest.approx(0.0) and c.value == 0.25
    assert c.info["forced"] is True and set(c.info) == INFO_KEYS
    assert c.info["fallback"] is None and c.info["passes"] == 0
    assert calls == []
    assert agent.clock(0).own_left == before and agent.clock(0).pool_left == 300.0


def test_broken_following_plays_the_net_pick_and_says_so():
    agent = make_agent([0.2, 0.3, 0.5])
    agent.begin_game(0)
    before = agent.clock(0).own_left
    c = agent.decide(0, make_ctx(open_position(), source=None))
    assert c.index == 2 and c.info["pick"] == c.info["net_pick"] == 2
    assert c.info["fallback"] == "following broken" and c.info["forced"] is False
    assert c.logp == pytest.approx(math.log(0.5)) and c.value == 0.25
    assert agent.clock(0).own_left == before


class RaisingPlayers(ToyPlayers):
    def pick(self, items):
        raise RuntimeError("boom")

    def score(self, items):
        raise RuntimeError("boom")


def test_an_error_plays_the_net_pick_and_records_it():
    agent = make_agent([0.2, 0.5, 0.3], players=RaisingPlayers())
    agent.begin_game(0)
    c = agent.decide(0, make_ctx(open_position()))
    assert c.index == 1 and c.info["pick"] == c.info["net_pick"] == 1
    assert c.info["fallback"] == "error: RuntimeError: boom"
    assert c.logp == pytest.approx(math.log(0.5)) and set(c.info) == INFO_KEYS


def test_a_forced_win_is_taken():
    agent = make_agent([0.2, 0.3, 0.5])  # the net would end the turn
    agent.begin_game(0)
    c = agent.decide(0, make_ctx(own_lethal()))
    assert c.info["net_pick"] == 2
    assert c.info["lethal"]["forced"] == 1 and c.info["pick"] == 1 and c.index == 1
    assert c.logp == pytest.approx(math.log(0.3))
    assert c.info["passes"] == 0 and c.info["candidates"] == [] and c.info["fallback"] is None


def test_a_lethal_leaving_option_is_never_picked():
    agent = make_agent([0.1, 0.9])  # the net would play 'done' and lose
    agent.begin_game(0)
    c = agent.decide(0, make_ctx(his_lethal()))
    assert c.info["net_pick"] == 1
    assert c.info["lethal"]["dropped"] == [1] and c.info["lethal"]["forced"] is None
    assert c.info["pick"] == 0 and c.index == 0 and c.logp == pytest.approx(math.log(0.1))
    assert c.info["fallback"] is None


def test_the_record_has_every_field():
    agent = make_agent([0.2, 0.3, 0.5], passes=6)
    agent.begin_game(0)
    c = agent.decide(0, make_ctx(open_position()))
    assert isinstance(c, Choice) and set(c.info) == INFO_KEYS
    assert c.info["fallback"] is None and c.info["forced"] is False
    assert c.info["lethal"] == {"dropped": [], "forced": None, "unknown": 0, "unmatched": 0, "skipped": None}
    assert c.info["net_pick"] == 2 and c.info["pick"] in (0, 1, 2)
    assert [s["index"] for s in c.info["candidates"]] == [0, 1, 2]
    assert all(set(s) == {"index", "mean", "diff", "se", "passes"} for s in c.info["candidates"])
    assert c.info["passes"] == 6 and c.info["worlds_mismatched"] == 0
    assert c.info["seconds"] > 0
    assert c.value == 0.25 and c.logp == pytest.approx(math.log([0.2, 0.3, 0.5][c.info["pick"]]))
    assert c.index == c.info["pick"]


class HiddenHandPlayers(ToyPlayers):
    """Scores a guessed game by the cards in Zach's guessed hand, so the numbers depend on the dealt worlds."""

    def score(self, items):
        super().score(items)
        return [sum(g.game.hidden_hand(1)) / 10 for g, _ in items]


def test_seeds_never_come_from_the_game():
    infos = []
    for game_seed in (1, 2):
        game = ToyGame.position(0, life=[2, 2], hands=[[1, 2], [1, 2, 1]], decks=[[1, 1], [2, 1]], seed=game_seed)
        agent = make_agent([0.2, 0.3, 0.5], players=HiddenHandPlayers(), passes=12)
        agent.begin_game(0)
        c = agent.decide(0, make_ctx(game))
        info = dict(c.info)
        info.pop("seconds")
        infos.append(info)
    assert infos[0] == infos[1]
    assert infos[0]["candidates"][0]["mean"] != 0.0  # the search really ran in the dealt worlds


class SleepyPlayers(ToyPlayers):
    def pick(self, items):
        time.sleep(0.2)
        return super().pick(items)

    def score(self, items):
        time.sleep(0.2)
        return super().score(items)


def test_search_runs_off_the_event_loop():
    async def go():
        agent = make_agent([0.2, 0.3, 0.5], players=SleepyPlayers(), passes=3, flat=FlatConfig(block=1, lethal_worlds=2))
        agent.begin_game(0)
        ticks = 0
        done = asyncio.Event()

        async def ticker():
            nonlocal ticks
            while not done.is_set():
                await asyncio.sleep(0.05)
                ticks += 1

        t = asyncio.create_task(ticker())
        c = await agent.choose_decision(0, make_ctx(open_position()))
        done.set()
        await t
        return c, ticks

    c, ticks = asyncio.run(go())
    assert ticks >= 5
    assert c.info["fallback"] is None and c.info["passes"] == 3


def test_end_game_cancels_a_running_search():
    async def go():
        agent = make_agent([0.2, 0.3, 0.5], players=SleepyPlayers(), passes=3, flat=FlatConfig(block=1, lethal_worlds=2))
        agent.begin_game(0)
        task = asyncio.create_task(agent.choose_decision(0, make_ctx(open_position())))
        await asyncio.sleep(0.1)
        started = time.monotonic()
        agent.end_game(0)
        c = await asyncio.wait_for(task, 1.0)
        return c, time.monotonic() - started

    c, elapsed = asyncio.run(go())
    assert elapsed < 1.0
    assert c.info["fallback"].startswith("error: Cancelled")
    assert c.info["pick"] == c.info["net_pick"] == 2


class SlowGame:
    """Wraps a guessed game; every decision takes 50 ms, so an uncancelled lethal check would run for minutes."""

    def __init__(self, game):
        self.game = game

    def decision(self):
        time.sleep(0.05)
        return self.game.decision()

    def apply(self, index):
        self.game.apply(index)

    def winner(self):
        return self.game.winner()

    def copy(self):
        return SlowGame(self.game.copy())


class SlowSource:
    def __init__(self, game):
        self.game = game

    def seat_copy(self, seat, seed):
        return SlowGame(self.game.seat_copy(seat, seed))


def test_end_game_cancels_a_slow_lethal_check():
    async def go():
        agent = make_agent([0.2, 0.3, 0.5], flat=FlatConfig(block=1, lethal_worlds=8))
        agent.begin_game(0)
        ctx = make_ctx(open_position(), source=SlowSource(open_position()))
        task = asyncio.create_task(agent.choose_decision(0, ctx))
        await asyncio.sleep(0.2)
        started = time.monotonic()
        agent.end_game(0)
        c = await asyncio.wait_for(task, 1.0)
        return c, time.monotonic() - started

    c, elapsed = asyncio.run(go())
    assert elapsed < 1.0
    assert c.info["fallback"].startswith("error: Cancelled") and c.info["pick"] == 2


def test_a_queued_decision_stays_with_its_own_game():
    import threading
    from concurrent.futures import ThreadPoolExecutor

    async def go():
        loop = asyncio.get_running_loop()
        loop.set_default_executor(ThreadPoolExecutor(1))
        gate = threading.Event()
        blocker = loop.run_in_executor(None, gate.wait)  # keeps the only worker thread busy
        agent = make_agent([0.2, 0.3, 0.5])
        agent.begin_game(0)
        task = asyncio.create_task(agent.choose_decision(0, make_ctx(open_position())))
        await asyncio.sleep(0.1)  # the call is made and queued behind the blocker
        agent.end_game(0)
        agent.begin_game(0)
        new = agent.clock(0)
        left = new.own_left
        gate.set()
        await blocker
        c = await asyncio.wait_for(task, 2.0)
        return c, new, left

    c, new, left = asyncio.run(go())
    assert c.info["fallback"].startswith("error: Cancelled") and c.info["pick"] == c.info["net_pick"] == 2
    assert new.own_left == left and new.turn_left == 0.0 and new.pool_left == 300.0


class RedactingTracker(ToyTracker):
    """Counts redactions; a redacted copy says which seat it was redacted for."""

    def __init__(self, redacted_for=None):
        super().__init__()
        self.redacted_for = redacted_for
        self.redactions = []

    def redacted(self, viewer):
        self.redactions.append(viewer)
        return RedactingTracker(redacted_for=viewer)


def test_guessed_games_are_dealt_from_the_tracker_redacted_for_rocks(monkeypatch):
    from optcg_ai.lookahead import agent as agent_mod
    handed = []
    real_deal = agent_mod.deal
    monkeypatch.setattr(agent_mod, "deal", lambda source, seat, seeds, tracker: handed.append(tracker)
                        or real_deal(source, seat, seeds, tracker))
    for pos, rocks_seat in ((open_position(), 0), (his_lethal(), 0)):  # his turn (lethal check) and its own
        handed.clear()
        agent = make_agent([0.2, 0.3, 0.5][:len(pos.full_decision()["actions"])], passes=12)
        agent.begin_game(0)
        ctx = make_ctx(pos, rocks_seat=rocks_seat)
        ctx.tracker = RedactingTracker()
        c = agent.decide(0, ctx)
        assert c.info["fallback"] is None and handed
        assert ctx.tracker.redactions == [rocks_seat]  # once per decision
        assert all(t is handed[0] for t in handed) and handed[0].redacted_for == rocks_seat


def test_sampling_rocks_in_guessed_games_leaves_its_real_move_greedy():
    built = []

    def factory(ctx):
        built.append(ctx)
        return ToyPlayers()

    for seed in range(20):
        cfg = LookaheadConfig(passes=0, flat=FlatConfig(block=2, lethal_worlds=4), rocks_sampled=True)
        agent = LookaheadAgent(None, None, None, cfg, seed, players_factory=factory,
                               root_eval=table_eval([0.3, 0.3, 0.4]))
        agent.begin_game(0)
        c = agent.decide(0, make_ctx(open_position()))
        assert c.info["net_pick"] == c.info["pick"] == c.index == 2


def his_attack_two_counters():
    """Zach's attack is pending and Rocks has no life: 'done' (2) loses, a 1-counter (0) or a 2-counter (1) does not."""
    return ToyGame.position(1, life=[0, 1], hands=[[1, 2], [1]], decks=[[], []], seed=3, don=0, attacks=1,
                            pending_attack=True)


def test_an_error_after_the_lethal_check_plays_its_safe_default():
    agent = make_agent([0.1, 0.2, 0.7], players=RaisingPlayers())  # the net would play 'done' and lose
    agent.begin_game(0)
    c = agent.decide(0, make_ctx(his_attack_two_counters()))
    assert c.info["net_pick"] == 2 and c.info["lethal"]["dropped"] == [2]
    assert c.info["pick"] == c.index == 1  # the most likely move the lethal check kept, not the net's pick
    assert c.info["fallback"].startswith("error: RuntimeError: boom") and "lethal" in c.info["fallback"]
    assert c.logp == pytest.approx(math.log(0.2))


class FailingSource:
    """Deals guessed games of which every third one breaks on its second move."""

    def __init__(self, game):
        self.game, self.n = game, 0

    def seat_copy(self, seat, seed):
        from tests.lookahead.test_playout import BreaksAfter
        self.n += 1
        g = self.game.seat_copy(seat, seed)
        return BreaksAfter(g, 2, RuntimeError("illegal move")) if self.n % 3 == 0 else g


def test_one_failing_guessed_game_drops_its_world_not_the_decision():
    agent = make_agent([0.2, 0.3, 0.5], passes=24, flat=FlatConfig(block=4, lethal_worlds=2))
    agent.begin_game(0)
    ctx = make_ctx(open_position(), source=FailingSource(open_position()))
    c = agent.decide(0, ctx)
    assert c.info["fallback"] is None
    assert c.info["worlds_failed"] > 0 and c.info["passes"] == 24
    assert all(s["passes"] == c.info["candidates"][0]["passes"] > 0 for s in c.info["candidates"])


def test_a_search_where_no_guessed_game_matched_says_so():
    agent = make_agent([0.2, 0.3, 0.5], passes=12)
    agent.begin_game(0)
    no_don = ToyGame.start(1, first=0)
    no_don.don_left = 0  # its guessed games never offer 'attach', one of the candidates
    c = agent.decide(0, make_ctx(open_position(), source=no_don))
    assert c.info["fallback"] == "no guessed game matched"
    assert c.info["passes"] == 0 and c.info["worlds_mismatched"] > 0
    assert c.info["pick"] == c.info["net_pick"] == c.index == 2


def test_the_record_is_valid_json_when_a_candidate_has_too_few_worlds_for_an_error():
    import json
    agent = make_agent([0.2, 0.3, 0.5], passes=3, flat=FlatConfig(block=1, lethal_worlds=2))  # one world each
    agent.begin_game(0)
    c = agent.decide(0, make_ctx(open_position()))
    assert [s["passes"] for s in c.info["candidates"]] == [1, 1, 1]
    rivals = [s for s in c.info["candidates"] if s["index"] != c.info["net_pick"]]
    assert all(s["se"] is None for s in rivals)
    json.dumps(c.info, allow_nan=False)


def _at_turn(ctx, turn):
    ctx.decision = Decision(game=0, step=0, actor=ctx.decision.actor, state={**ctx.decision.state, "turn": turn},
                            log=ctx.decision.log, actions=ctx.decision.actions, last_noop=False)
    return ctx


def test_the_mulligan_skips_the_lethal_check():
    for pos, probs in ((his_lethal(), [0.1, 0.9]), (own_lethal(), [0.2, 0.3, 0.5])):
        agent = make_agent(probs)
        agent.begin_game(0)
        c = agent.decide(0, _at_turn(make_ctx(pos), 0))  # the sim's mulligan is turn 0
        assert c.info["lethal"]["skipped"] == "mulligan"
        assert c.info["lethal"]["dropped"] == [] and c.info["lethal"]["forced"] is None
        assert c.info["pick"] == c.info["net_pick"] and c.info["fallback"] is None


def test_the_lethal_check_gets_half_the_allowance_on_a_seconds_budget(monkeypatch):
    from optcg_ai.lookahead import agent as agent_mod
    from optcg_ai.lookahead.clock import Clock, ClockConfig
    seen = []
    for name in ("defensive", "offensive"):
        real = getattr(agent_mod, name)
        monkeypatch.setattr(agent_mod, name, lambda *a, _real=real, _name=name, **kw: seen.append((_name, kw["deadline"]))
                            or _real(*a, **kw))
    for pos, probs, check, allowance in ((his_attack_two_counters(), [0.1, 0.2, 0.7], "defensive", 0.4),
                                         (open_position(), [0.2, 0.3, 0.5], "offensive", None)):
        seen.clear()
        cfg = LookaheadConfig(passes=None, flat=FlatConfig(block=1, lethal_worlds=2),
                              clock=ClockConfig(his_cap=0.4, turn_min=0.4, turn_max=0.4))
        agent = LookaheadAgent(None, None, None, cfg, 7, players_factory=lambda ctx: ToyPlayers(),
                               root_eval=table_eval(probs))
        agent.begin_game(0)
        if allowance is None:  # its own turn: what a fresh clock gives the first decision of the turn
            clock = Clock(cfg.clock)
            clock.begin_own_turn()
            allowance = clock.allowance(True)
        before = time.monotonic()
        agent.decide(0, make_ctx(pos))
        after = time.monotonic()
        (name, deadline), = seen
        assert name == check and before + allowance / 2 <= deadline <= after + allowance / 2
    # a passes budget has no deadline: the measurement runs time it
    seen.clear()
    agent = make_agent([0.1, 0.2, 0.7])
    agent.begin_game(0)
    agent.decide(0, make_ctx(his_attack_two_counters()))
    assert seen == [("defensive", None)]


def test_options_the_lethal_check_dropped_only_for_being_unmatched_are_counted():
    agent = make_agent([0.1, 0.2, 0.3, 0.4])
    agent.begin_game(0)
    ctx = make_ctx(his_attack_two_counters())
    ctx.decision.actions.append({"kind": "bogus"})  # no guessed game offers it
    ctx.keep = [0, 1, 2, 3]
    c = agent.decide(0, ctx)
    assert c.info["lethal"]["dropped"] == [2, 3] and c.info["lethal"]["unmatched"] == 1


class Panic(BaseException):
    """Like pyo3's PanicException: a BaseException, not an Exception."""


class PanickingPlayers(ToyPlayers):
    def __init__(self, error):
        super().__init__()
        self.error = error

    def pick(self, items):
        raise self.error

    score = pick


def test_an_engine_panic_falls_back_but_stopping_the_process_does_not():
    agent = make_agent([0.2, 0.5, 0.3], players=PanickingPlayers(Panic("engine panicked")))
    agent.begin_game(0)
    c = agent.decide(0, make_ctx(open_position()))
    assert c.info["fallback"] == "error: Panic: engine panicked" and c.index == c.info["pick"] == 1
    for error in (KeyboardInterrupt(), SystemExit(1), asyncio.CancelledError(), GeneratorExit()):
        agent = make_agent([0.2, 0.5, 0.3], players=PanickingPlayers(error))
        agent.begin_game(0)
        with pytest.raises(type(error)):
            agent.decide(0, make_ctx(open_position()))


def test_a_search_on_his_turn_plays_out_to_rocks_next_turn():
    from tests.lookahead.toy import RecordingPlayers
    seen = []
    # his attack is pending and Rocks has life to spare: three moves, none of them losing
    pos = ToyGame.position(1, life=[2, 2], hands=[[1, 2], [1]], decks=[[1, 1], [1, 1]], seed=3, don=0, attacks=1,
                           pending_attack=True)
    agent = make_agent([0.3, 0.3, 0.4], passes=12, players=RecordingPlayers(seen))
    agent.begin_game(0)
    own_before, pool_before = agent.clock(0).own_left, agent.clock(0).pool_left
    c = agent.decide(0, make_ctx(pos))
    assert c.info["fallback"] is None and c.info["lethal"]["dropped"] == []
    assert [s["index"] for s in c.info["candidates"]] == [0, 1, 2] and c.info["passes"] == 12
    assert seen and {s for s in seen if s[0] == "score"} == {("score", 2, 0)}  # stopped at Rocks's next turn
    assert {(turn, tp) for kind, turn, tp in seen if kind == "pick"} <= {(1, 1)}  # played out the rest of his
    assert agent.clock(0).own_left == own_before and agent.clock(0).pool_left < pool_before


# ---- the tree ----------------------------------------------------------------------------------------------------

def test_a_tree_agent_takes_a_forced_win_and_never_a_lethal_dropped_option():
    agent = make_agent([0.2, 0.3, 0.5], tree=True)
    agent.begin_game(0)
    c = agent.decide(0, make_ctx(own_lethal()))
    assert c.info["lethal"]["forced"] == 1 and c.info["pick"] == c.index == 1
    assert c.info["passes"] == 0 and "tree" not in c.info  # the tree never ran
    for passes in (2, 24):
        agent = make_agent([0.1, 0.2, 0.7], passes=passes, tree=True)  # the net would play 'done' and lose
        agent.begin_game(0)
        c = agent.decide(0, make_ctx(his_attack_two_counters()))
        assert c.info["net_pick"] == 2 and c.info["lethal"]["dropped"] == [2]
        assert c.info["pick"] in (0, 1) and c.index == c.info["pick"] and c.info["fallback"] is None
        assert 2 not in [s["index"] for s in c.info["candidates"]]


def test_a_tree_agent_records_its_tree():
    import json
    agent = make_agent([0.2, 0.3, 0.5], passes=24, tree=True)
    agent.begin_game(0)
    c = agent.decide(0, make_ctx(open_position()))
    assert set(c.info) == INFO_KEYS | {"tree"}
    assert c.info["tree"]["reused"] is False and c.info["tree"]["nodes"] >= 1 and c.info["tree"]["max_depth"] >= 0
    assert set(c.info["tree"]) == {"reused", "nodes", "max_depth"}
    assert c.info["fallback"] is None and c.info["passes"] == 24 and c.info["worlds_mismatched"] == 0
    assert all(set(s) == {"index", "mean", "diff", "se", "passes"} for s in c.info["candidates"])
    assert c.index == c.info["pick"] and c.logp == pytest.approx(math.log([0.2, 0.3, 0.5][c.info["pick"]]))
    json.dumps(c.info, allow_nan=False)


def test_a_flat_agents_info_has_no_tree():
    agent = make_agent([0.2, 0.3, 0.5], passes=6)
    agent.begin_game(0)
    c = agent.decide(0, make_ctx(open_position()))
    assert c.info["fallback"] is None and "tree" not in c.info


def test_the_tree_seed_comes_from_the_agents_seed_stream(monkeypatch):
    from optcg_ai.lookahead import agent as agent_mod
    from optcg_ai.lookahead.guesses import SeedStream
    seen = []
    real = agent_mod.tree_search
    monkeypatch.setattr(agent_mod, "tree_search", lambda *a, **kw: seen.append(kw["seed"]) or real(*a, **kw))
    infos = []
    for game_seed in (1, 2):
        game = ToyGame.position(0, life=[2, 2], hands=[[1, 2], [1, 2, 1]], decks=[[1, 1], [2, 1]], seed=game_seed)
        agent = make_agent([0.2, 0.3, 0.5], players=HiddenHandPlayers(), passes=12, tree=True)
        agent.begin_game(0)
        c = agent.decide(0, make_ctx(game))
        info = dict(c.info)
        info.pop("seconds")
        infos.append(info)
    assert infos[0] == infos[1] and infos[0]["candidates"][0]["mean"] != 0.0
    stream = SeedStream(7)
    draws = [stream.next() for _ in range(1 + 4 + 1)]  # the players' seed, 4 lethal-check guesses, then the tree's
    assert seen == [draws[-1], draws[-1]]


def _shaped_eval(ctx):
    n = len(ctx.keep)
    return [0.6] + [0.4 / (n - 1)] * (n - 1), 0.25


def test_a_tree_agent_reuses_its_tree_within_a_turn_and_a_new_game_starts_fresh():
    cfg = LookaheadConfig(passes=24, flat=FlatConfig(block=2, lethal_worlds=4), tree=True)
    agent = LookaheadAgent(None, None, None, cfg, 7, players_factory=lambda ctx: ToyPlayers(),
                           root_eval=_shaped_eval, tree_hooks=toy_hooks)
    agent.begin_game(0)
    game = open_position()
    c = agent.decide(0, make_ctx(game))
    assert c.info["pick"] == 0 and c.info["tree"]["reused"] is False  # attach
    game.apply(0)
    c = agent.decide(0, make_ctx(game))  # Rocks's next decision, the same turn: a child of the last root
    assert c.info["tree"]["reused"] is True and c.info["fallback"] is None
    agent.end_game(0)
    agent.begin_game(0)
    c = agent.decide(0, make_ctx(game))
    assert c.info["tree"]["reused"] is False


def test_end_game_cancels_a_running_tree_search():
    async def go():
        agent = make_agent([0.2, 0.3, 0.5], players=SleepyPlayers(), passes=6, flat=FlatConfig(block=1, lethal_worlds=2),
                           tree=True)
        agent.begin_game(0)
        task = asyncio.create_task(agent.choose_decision(0, make_ctx(open_position())))
        await asyncio.sleep(0.1)
        started = time.monotonic()
        agent.end_game(0)
        c = await asyncio.wait_for(task, 1.0)
        return c, time.monotonic() - started

    c, elapsed = asyncio.run(go())
    assert elapsed < 1.0
    assert c.info["fallback"].startswith("error: Cancelled") and c.info["pick"] == c.info["net_pick"] == 2


def test_a_tree_agent_thinks_within_its_clock():
    from optcg_ai.lookahead.clock import ClockConfig
    cfg = LookaheadConfig(passes=None, flat=FlatConfig(block=2, lethal_worlds=2), tree=True,
                          clock=ClockConfig(turn_min=0.3, turn_max=0.3))
    agent = LookaheadAgent(None, None, None, cfg, 7, players_factory=lambda ctx: ToyPlayers(),
                           root_eval=table_eval([0.2, 0.3, 0.5]), tree_hooks=toy_hooks)
    agent.begin_game(0)
    before = agent.clock(0).own_left
    c = agent.decide(0, make_ctx(open_position()))
    assert c.info["fallback"] is None and c.info["passes"] > 0 and "tree" in c.info
    assert c.info["seconds"] < 0.5 and 0.0 < before - agent.clock(0).own_left < 0.5
