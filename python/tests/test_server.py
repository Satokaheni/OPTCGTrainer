import asyncio

import pytest

from optcg_ai.protocol import Act, Config, Decision, ErrorMsg, GameEnd, Hello, Quit, decode, encode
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


async def connect(port):
    reader, writer = await asyncio.open_connection("127.0.0.1", port)
    writer.write(encode(Hello(worker=1, pid=42, sim_version="1.44a")))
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
