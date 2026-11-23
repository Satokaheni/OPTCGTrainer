import asyncio

import pytest

from optcg_ai.protocol import Act, Config, Decision, ErrorMsg, GameEnd, Hello, HumanMove, Quit, decode, encode
from optcg_ai.server import BridgeServer, Matchup


class RecordingPolicy:
    def __init__(self):
        self.begun, self.ended, self.aborted, self.acted = [], [], [], []

    def begin_game(self, worker, m):
        self.begun.append((worker, m))

    async def act(self, worker, d):
        self.acted.append((worker, d))
        return len(d.actions) - 1

    def end_game(self, worker, e):
        self.ended.append((worker, e))

    def abort_game(self, worker, game, reason):
        self.aborted.append((worker, game, reason))


class OneGameMatchmaker:
    def __init__(self):
        self.calls = 0

    def next_game(self, worker):
        self.calls += 1
        if self.calls == 1:
            return Matchup(game=5, deck_a="rocks", deck_b="buggy_user", agents=("rocks", "buggy_user"), mode="train")
        return None


def decision(game, step, n_actions=3):
    return Decision(game=game, step=step, actor=step % 2, state={}, log=[],
                    actions=[{"kind": "end_turn"}] * n_actions, last_noop=False)


async def connect(port, human_seat=None):
    reader, writer = await asyncio.open_connection("127.0.0.1", port)
    writer.write(encode(Hello(worker=1, pid=42, sim_version="1.44a", human_seat=human_seat)))
    await writer.drain()
    config = decode(await reader.readline())
    return reader, writer, config


def run(coro):
    return asyncio.run(asyncio.wait_for(coro, timeout=10))


def test_full_game_flow():
    async def scenario():
        policy, mm = RecordingPolicy(), OneGameMatchmaker()
        server = BridgeServer(policy, mm)
        port = await server.start()
        reader, writer, config = await connect(port)
        assert config == Config(game=5, deck_a="rocks", deck_b="buggy_user", seed=config.seed)
        for step in range(3):
            writer.write(encode(decision(5, step)))
            await writer.drain()
            act = decode(await reader.readline())
            assert isinstance(act, Act) and 0 <= act.index < 3
        writer.write(encode(GameEnd(game=5, winner=1, turns=9, reason="win", decisions=3, forced=2, noops=0, log=[])))
        await writer.drain()
        assert isinstance(decode(await reader.readline()), Quit)
        writer.close()
        await server.stop()
        return policy, server

    policy, server = run(scenario())
    assert len(policy.ended) == 1 and policy.aborted == []
    assert server.stats["games"] == 1
    assert server.stats["decisions"] == 3
    assert server.stats["forced"] == 2


def test_disconnect_mid_game_aborts():
    async def scenario():
        policy = RecordingPolicy()
        server = BridgeServer(policy, OneGameMatchmaker())
        port = await server.start()
        reader, writer, _ = await connect(port)
        writer.write(encode(decision(5, 0)))
        await writer.drain()
        await reader.readline()
        writer.close()
        await writer.wait_closed()
        for _ in range(50):
            if policy.aborted:
                break
            await asyncio.sleep(0.02)
        await server.stop()
        return policy, server

    policy, server = run(scenario())
    assert policy.aborted == [(1, 5, "disconnect")]
    assert policy.ended == []
    assert server.stats["disconnects"] == 1


def test_silent_worker_times_out_and_is_killed():
    killed = []

    async def scenario():
        policy = RecordingPolicy()
        server = BridgeServer(policy, OneGameMatchmaker(), idle_timeout=0.3, kill=killed.append)
        port = await server.start()
        reader, writer, _ = await connect(port)
        writer.write(encode(decision(5, 0)))
        await writer.drain()
        await reader.readline()
        await asyncio.sleep(1.0)  # the worker goes silent mid-game
        writer.close()
        await server.stop()
        return policy, server

    policy, server = run(scenario())
    assert policy.aborted == [(1, 5, "timeout")]
    assert server.stats["timeouts"] == 1
    assert killed == [42]


def test_policy_exception_counts_as_error_not_disconnect():
    class Failing(RecordingPolicy):
        async def act(self, worker, d):
            raise RuntimeError("encode blew up")

    async def scenario():
        policy = Failing()
        server = BridgeServer(policy, OneGameMatchmaker())
        port = await server.start()
        reader, writer, _ = await connect(port)
        writer.write(encode(decision(5, 0)))
        await writer.drain()
        await reader.readline()
        writer.close()
        await server.stop()
        return policy, server

    policy, server = run(scenario())
    assert policy.aborted == [(1, 5, "error")]
    assert server.stats["errors"] == 1 and server.stats["disconnects"] == 0


def test_engine_change_from_worker_is_fatal():
    async def scenario():
        server = BridgeServer(RecordingPolicy(), OneGameMatchmaker())
        port = await server.start()
        reader, writer, _ = await connect(port)
        writer.write(encode(ErrorMsg(message="System.InvalidOperationException: OPTCGSim no longer has: Rematch()")))
        await writer.drain()
        await asyncio.sleep(0.2)
        writer.close()
        await server.stop()
        return server

    server = run(scenario())
    assert server.fatal is not None and "Rematch()" in server.fatal


def test_probe_failures_are_counted():
    async def scenario():
        server = BridgeServer(RecordingPolicy(), OneGameMatchmaker())
        port = await server.start()
        reader, writer, _ = await connect(port)
        writer.write(encode(GameEnd(game=5, winner=0, turns=9, reason="win", decisions=3, forced=2, noops=0,
                                    probe_fails=2, log=[])))
        await writer.drain()
        await reader.readline()
        writer.close()
        await server.stop()
        return server

    assert run(scenario()).stats["probe_fails"] == 2


def test_worker_is_recycled_after_n_games():
    class Endless:
        def __init__(self):
            self.n = 0

        def next_game(self, worker):
            self.n += 1
            return Matchup(game=self.n, deck_a="rocks", deck_b="buggy_user", agents=("rocks", "buggy_user"), mode="train")

    async def scenario():
        policy, mm = RecordingPolicy(), Endless()
        server = BridgeServer(policy, mm, games_per_worker=2)
        port = await server.start()
        reader, writer, config = await connect(port)
        for _ in range(2):
            writer.write(encode(GameEnd(game=config.game, winner=0, turns=5, reason="win", decisions=1, forced=0, noops=0)))
            await writer.drain()
            config = decode(await reader.readline())
        writer.close()
        await server.stop()
        return policy, mm, config

    policy, mm, last = run(scenario())
    assert isinstance(last, Quit), "after its 2nd game the worker is told to quit (it gets relaunched fresh)"
    assert len(policy.ended) == 2 and policy.aborted == []
    assert mm.n == 2, "no game is handed out that would then be abandoned"


def test_stall_end_counts():
    async def scenario():
        policy = RecordingPolicy()
        server = BridgeServer(policy, OneGameMatchmaker())
        port = await server.start()
        reader, writer, _ = await connect(port)
        writer.write(encode(GameEnd(game=5, winner=None, turns=4, reason="stall:Attack_WaitOnCounters:ResolveAttack",
                                    decisions=10, forced=1, noops=0, log=[])))
        await writer.drain()
        assert isinstance(decode(await reader.readline()), Quit)
        writer.close()
        await server.stop()
        return policy, server

    policy, server = run(scenario())
    assert policy.ended == []
    assert policy.aborted == [(1, 5, "stall:Attack_WaitOnCounters:ResolveAttack")]
    assert server.stats["stalls"] == 1
    assert server.stats["aborts"] == 1
    assert server.stats["games"] == 0


class HumanGamePolicy(RecordingPolicy):
    def __init__(self):
        super().__init__()
        self.observed = []

    def observe_human(self, worker, m):
        self.observed.append((worker, m))


class OneHumanGameMatchmaker(OneGameMatchmaker):
    def next_game(self, worker):
        self.calls += 1
        if self.calls == 1:
            return Matchup(game=5, deck_a="buggy_user", deck_b="rocks", agents=("human", "rocks"), mode="human",
                           human_seat=0, first=1)
        return None


def test_human_moves_reach_the_policy_without_a_reply():
    async def scenario():
        policy, mm = HumanGamePolicy(), OneHumanGameMatchmaker()
        server = BridgeServer(policy, mm)
        port = await server.start()
        reader, writer, config = await connect(port)
        assert (config.human_seat, config.first) == (0, 1)
        move = HumanMove(game=5, step=0, actor=0, state={}, log=[], actions=[{"kind": "end_turn"}] * 2, chosen=1)
        writer.write(encode(move))
        writer.write(encode(decision(5, 1)))
        await writer.drain()
        reply = decode(await reader.readline())
        writer.close()
        await server.stop()
        return policy, reply

    policy, reply = run(scenario())
    assert policy.observed == [(1, HumanMove(game=5, step=0, actor=0, state={}, log=[],
                                             actions=[{"kind": "end_turn"}] * 2, chosen=1))]
    assert reply == Act(index=2), "only the decision gets an answer"


def test_a_conceded_game_counts_as_finished():
    async def scenario():
        policy, mm = HumanGamePolicy(), OneHumanGameMatchmaker()
        server = BridgeServer(policy, mm)
        port = await server.start()
        reader, writer, _ = await connect(port)
        writer.write(encode(GameEnd(game=5, winner=1, turns=4, reason="concede", decisions=3, forced=0, noops=0)))
        await writer.drain()
        await reader.readline()  # quit
        writer.close()
        await server.stop()
        return policy, server

    policy, server = run(scenario())
    assert [e.reason for _, e in policy.ended] == ["concede"] and policy.aborted == []
    assert server.stats["games"] == 1


# --- a decision being thought about while the sim keeps talking -------------------------------------------------

class TwoGameMatchmaker(OneGameMatchmaker):
    def next_game(self, worker):
        self.calls += 1
        if self.calls <= 2:
            return Matchup(game=4 + self.calls, deck_a="buggy_user", deck_b="rocks", agents=("human", "rocks"),
                           mode="human", human_seat=0, first=1)
        return None


class ThinkingPolicy(HumanGamePolicy):
    """act waits until end_game/abort_game (or `delay`), as a look-ahead search does."""

    def __init__(self, delay=60.0, stoppable=True):
        super().__init__()
        self.stop = asyncio.Event()
        self.delay, self.stoppable = delay, stoppable
        self.act_started = self.act_returned = self.stopped_at = None
        self.act_pending_at_stop = None
        self.act_error = None

    async def act(self, worker, d):
        self.act_started = asyncio.get_running_loop().time()
        try:
            if self.stoppable:
                await asyncio.wait_for(self.stop.wait(), self.delay)
            else:
                await asyncio.sleep(self.delay)
        except asyncio.TimeoutError:
            pass
        finally:
            self.act_returned = asyncio.get_running_loop().time()
        return 0

    def _stopped(self):
        if self.stopped_at is not None:
            return  # later calls are the next game's disconnect
        self.stopped_at = asyncio.get_running_loop().time()
        self.act_pending_at_stop = self.act_returned is None
        self.stop.set()

    def end_game(self, worker, e):
        super().end_game(worker, e)
        self._stopped()

    def abort_game(self, worker, game, reason):
        super().abort_game(worker, game, reason)
        self._stopped()


def test_a_game_end_mid_think_stops_the_search_and_sends_no_answer():
    async def scenario():
        policy = ThinkingPolicy()
        server = BridgeServer(policy, TwoGameMatchmaker())
        port = await server.start()
        reader, writer, _ = await connect(port, human_seat=0)
        writer.write(encode(decision(5, 0)))
        await writer.drain()
        await asyncio.sleep(0.2)
        sent = asyncio.get_running_loop().time()
        writer.write(encode(GameEnd(game=5, winner=1, turns=4, reason="concede", decisions=1, forced=0, noops=0)))
        await writer.drain()
        nxt = decode(await reader.readline())
        writer.close()
        await server.stop()
        return policy, server, nxt, sent

    policy, server, nxt, sent = run(scenario())
    assert policy.act_pending_at_stop, "end_game must be called while act is still pending"
    assert policy.act_returned - sent < 1.0
    assert isinstance(nxt, Config) and nxt.game == 6, "the next message is the next game's config, never an Act"
    assert server.stats["games"] == 1 and server.stats["errors"] == 0


def test_a_closed_connection_mid_think_aborts_the_game():
    async def scenario():
        policy = ThinkingPolicy()
        server = BridgeServer(policy, TwoGameMatchmaker())
        port = await server.start()
        reader, writer, _ = await connect(port, human_seat=0)
        writer.write(encode(decision(5, 0)))
        await writer.drain()
        await asyncio.sleep(0.2)
        closed = asyncio.get_running_loop().time()
        writer.close()
        await writer.wait_closed()
        for _ in range(100):
            if policy.aborted:
                break
            await asyncio.sleep(0.01)
        await asyncio.sleep(0.1)
        await server.stop()
        return policy, server, closed

    policy, server, closed = run(scenario())
    assert policy.aborted == [(1, 5, "disconnect")]
    assert policy.act_pending_at_stop
    assert policy.stopped_at - closed < 1.0
    assert server.stats["disconnects"] == 1 and server.stats["errors"] == 0


def test_back_to_back_decisions_are_answered_in_order():
    async def scenario():
        policy = RecordingPolicy()
        server = BridgeServer(policy, OneGameMatchmaker())
        port = await server.start()
        reader, writer, _ = await connect(port)
        writer.write(encode(decision(5, 0, n_actions=2)) + encode(decision(5, 1, n_actions=4)))
        await writer.drain()
        first = decode(await reader.readline())
        second = decode(await reader.readline())
        writer.close()
        await server.stop()
        return policy, first, second

    policy, first, second = run(scenario())
    assert [d.step for _, d in policy.acted] == [0, 1]
    assert (first, second) == (Act(index=1), Act(index=3))


def test_a_think_longer_than_the_idle_timeout_is_not_a_timeout():
    killed = []

    class Slow(RecordingPolicy):
        async def act(self, worker, d):
            await asyncio.sleep(0.5)
            return 1

    async def scenario():
        policy = Slow()
        server = BridgeServer(policy, OneGameMatchmaker(), idle_timeout=0.2, kill=killed.append)
        port = await server.start()
        reader, writer, _ = await connect(port)
        writer.write(encode(decision(5, 0)))
        await writer.drain()
        act = decode(await reader.readline())
        writer.close()
        await server.stop()
        return policy, server, act

    policy, server, act = run(scenario())
    assert act == Act(index=1)
    assert killed == [] and server.stats["timeouts"] == 0 and "timeout" not in [r for _, _, r in policy.aborted]


def test_a_policy_that_ignores_the_game_end_does_not_hang_the_server():
    async def scenario():
        policy = ThinkingPolicy(delay=30.0, stoppable=False)
        server = BridgeServer(policy, TwoGameMatchmaker())
        port = await server.start()
        reader, writer, _ = await connect(port, human_seat=0)
        writer.write(encode(decision(5, 0)))
        await writer.drain()
        await asyncio.sleep(0.2)
        writer.write(encode(GameEnd(game=5, winner=1, turns=4, reason="concede", decisions=1, forced=0, noops=0)))
        await writer.drain()
        nxt = decode(await asyncio.wait_for(reader.readline(), 7))
        writer.close()
        await server.stop()
        return nxt

    nxt = asyncio.run(asyncio.wait_for(scenario(), timeout=12))
    assert isinstance(nxt, Config) and nxt.game == 6


def test_another_message_mid_think_is_a_protocol_error():
    async def scenario():
        policy = ThinkingPolicy()
        server = BridgeServer(policy, TwoGameMatchmaker())
        port = await server.start()
        reader, writer, _ = await connect(port, human_seat=0)
        writer.write(encode(decision(5, 0)))
        await writer.drain()
        await asyncio.sleep(0.1)
        writer.write(encode(decision(5, 1)))
        await writer.drain()
        for _ in range(100):
            if policy.aborted:
                break
            await asyncio.sleep(0.01)
        writer.close()
        await server.stop()
        return policy

    policy = run(scenario())
    assert policy.aborted == [(1, 5, "disconnect")] and policy.act_pending_at_stop


class TwoTrainGameMatchmaker(OneGameMatchmaker):
    def next_game(self, worker):
        self.calls += 1
        if self.calls <= 2:
            return Matchup(game=4 + self.calls, deck_a="rocks", deck_b="buggy_user", agents=("rocks", "buggy_user"),
                           mode="train")
        return None


def test_a_game_without_a_human_seat_answers_on_the_inline_path():
    """Training keeps its old per-decision path: the line after a decision is not read until the answer is sent,
    so the Act goes out first even when the game end is already waiting."""
    class Slow(RecordingPolicy):
        async def act(self, worker, d):
            await asyncio.sleep(0.3)
            return 1

    async def scenario():
        policy = Slow()
        server = BridgeServer(policy, TwoTrainGameMatchmaker())
        port = await server.start()
        reader, writer, _ = await connect(port)
        writer.write(encode(decision(5, 0)) + encode(GameEnd(game=5, winner=1, turns=4, reason="win", decisions=1,
                                                              forced=0, noops=0)))
        await writer.drain()
        first = decode(await reader.readline())
        second = decode(await reader.readline())
        writer.close()
        await server.stop()
        return first, second

    first, second = run(scenario())
    assert first == Act(index=1) and isinstance(second, Config) and second.game == 6


def test_the_bridges_own_hello_decides_the_concurrent_path_not_the_matchup():
    """The sim tests' matchups carry no human_seat though the sim runs with one: the hello is what counts."""
    async def scenario():
        policy = ThinkingPolicy()
        server = BridgeServer(policy, TwoTrainGameMatchmaker())
        port = await server.start()
        reader, writer, _ = await connect(port, human_seat=0)
        writer.write(encode(decision(5, 0)))
        await writer.drain()
        await asyncio.sleep(0.2)
        sent = asyncio.get_running_loop().time()
        writer.write(encode(GameEnd(game=5, winner=1, turns=4, reason="concede", decisions=1, forced=0, noops=0)))
        await writer.drain()
        nxt = decode(await reader.readline())
        writer.close()
        await server.stop()
        return policy, nxt, sent

    policy, nxt, sent = run(scenario())
    assert policy.act_pending_at_stop and policy.act_returned - sent < 1.0
    assert isinstance(nxt, Config) and nxt.game == 6
