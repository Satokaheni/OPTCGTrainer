import asyncio
import gzip
import json
import logging

import pytest

import record_sim_games as rec
from optcg_ai.protocol import Decision, GameEnd
from optcg_ai.server import Matchup


class StubInner:
    """Plays the first action and remembers everything the recorder forwards."""

    def __init__(self):
        self.seen: list[Decision] = []
        self.began: list[Matchup] = []
        self.ended: list[GameEnd] = []
        self.aborted: list[tuple[int, int, str]] = []

    def begin_game(self, worker, m):
        self.began.append(m)

    async def act(self, worker, d):
        self.seen.append(d)
        return 0

    def end_game(self, worker, e):
        self.ended.append(e)

    def abort_game(self, worker, game, reason):
        self.aborted.append((worker, game, reason))

    def observe_human(self, worker, m):
        pass


def matchup(game=7):
    return Matchup(game=game, deck_a="rocks", deck_b="buggy_user", agents=("random", "rocks"), mode="eval", first=1)


def decision(game, step, actor, n_actions, forced, last_noop=False):
    return Decision(game=game, step=step, actor=actor, state={"turn": step}, log=[f"line {step}"],
                    actions=[{"kind": "end_turn"}] * n_actions, last_noop=last_noop, forced=forced)


def end(game, winner=1, reason="win"):
    return GameEnd(game=game, winner=winner, turns=6, reason=reason, decisions=2, forced=1, noops=0)


async def play(policy, game=7, worker=0):
    policy.begin_game(worker, matchup(game))
    await policy.act(worker, decision(game, 0, 0, 1, True))
    await policy.act(worker, decision(game, 1, 1, 3, False, last_noop=True))
    policy.end_game(worker, end(game))


def read(path):
    with gzip.open(path, "rt") as f:
        return json.load(f)


def test_writes_gz_with_all_moves_including_forced(tmp_path):
    policy = rec.RecordingPolicy(StubInner(), tmp_path, cap_bytes=10**9)
    asyncio.run(play(policy))

    saved = read(tmp_path / "7.json.gz")
    assert saved["game"] == 7 and saved["human_seat"] is None and saved["first"] == 1
    assert saved["decks"] == {"0": "rocks", "1": "buggy_user"}
    assert saved["winner"] == 1 and saved["reason"] == "win"
    assert saved["source"] == "sim-1.45b-recorder"
    assert saved["agents"] == {"0": "random", "1": "rocks"}
    assert [(m["by"], m["step"], m["actor"], m["chosen"], m["forced"]) for m in saved["moves"]] == [
        ("random", 0, 0, 0, True), ("rocks", 1, 1, 0, False)]
    assert set(saved["moves"][0]) == {"by", "step", "actor", "state", "log", "actions", "chosen", "forced", "last_noop"}
    assert [m["last_noop"] for m in saved["moves"]] == [False, True]
    assert policy.written == 1


def test_inner_sees_forced_decisions(tmp_path):
    inner = StubInner()
    policy = rec.RecordingPolicy(inner, tmp_path, cap_bytes=10**9)
    asyncio.run(play(policy))

    assert [(d.step, d.forced) for d in inner.seen] == [(0, True), (1, False)]
    assert [d.log for d in inner.seen] == [["line 0"], ["line 1"]]
    assert [m.game for m in inner.began] == [7] and [e.game for e in inner.ended] == [7]


def test_aborted_game_not_written(tmp_path):
    inner = StubInner()
    policy = rec.RecordingPolicy(inner, tmp_path, cap_bytes=10**9)

    async def go():
        policy.begin_game(0, matchup(3))
        await policy.act(0, decision(3, 0, 0, 2, False))
        policy.abort_game(0, 3, "decision_cap")
        await play(policy, game=4)

    asyncio.run(go())

    assert sorted(p.name for p in tmp_path.iterdir()) == ["4.json.gz"]
    assert inner.aborted == [(0, 3, "decision_cap")]
    assert policy.aborted == 1 and policy.written == 1
    assert [m["step"] for m in read(tmp_path / "4.json.gz")["moves"]] == [0, 1]


def test_stops_at_cap(tmp_path, caplog):
    policy = rec.RecordingPolicy(StubInner(), tmp_path, cap_bytes=1)

    async def go():
        for game in (1, 2, 3):
            await play(policy, game=game)

    with caplog.at_level(logging.WARNING, logger="optcg.record"):
        asyncio.run(go())

    assert sorted(p.name for p in tmp_path.iterdir()) == ["1.json.gz"]
    assert policy.capped and policy.skipped == 2
    assert len([r for r in caplog.records if "cap" in r.getMessage()]) == 1


def test_cap_counts_files_already_in_the_folder(tmp_path):
    (tmp_path / "0.json.gz").write_bytes(b"x" * 50)
    policy = rec.RecordingPolicy(StubInner(), tmp_path, cap_bytes=50)
    asyncio.run(play(policy, game=1))
    assert [p.name for p in tmp_path.iterdir()] == ["0.json.gz"]


def test_matchups_alternate_seats_and_first():
    ms = rec.make_matchups(games=8, random_share=0.5)

    assert [m.game for m in ms] == list(range(8))
    assert [m.deck_a for m in ms] == ["rocks", "buggy_user"] * 4
    assert [m.deck_b for m in ms] == ["buggy_user", "rocks"] * 4
    assert [m.first for m in ms] == [0, 0, 1, 1, 0, 0, 1, 1]
    assert [m.agents for m in ms[:4]] == [("random", "random")] * 4
    assert [m.agents for m in ms[4:]] == [("rocks", "buggy_user"), ("buggy_user", "rocks")] * 2
    assert {m.mode for m in ms} == {"eval"}


def test_matchups_start_after_existing_games(tmp_path):
    (tmp_path / "4.json.gz").write_bytes(b"")
    (tmp_path / "9.json.gz").write_bytes(b"")
    assert rec.next_free_game(tmp_path) == 10
    assert rec.next_free_game(tmp_path / "missing") == 0
    assert [m.game for m in rec.make_matchups(2, 0.0, start=10)] == [10, 11]


def test_main_refuses_while_the_sim_runs(monkeypatch, tmp_path):
    monkeypatch.setattr(rec, "sim_running", lambda: True)
    monkeypatch.setattr(rec, "record", lambda *a, **k: pytest.fail("started recording"))
    assert rec.main(["--games", "1", "--out", str(tmp_path)]) == 1


def wire_decision(game, step, n_actions, forced):
    """A decision line as the C# bridge's Ask builds it: "forced" is present only on a forced decision."""
    msg = {"type": "decision", "game": game, "step": step, "actor": 0, "state": {"turn": step}, "log": [f"line {step}"],
           "actions": [{"kind": "end_turn"}] * n_actions, "last_noop": False}
    if forced:
        msg["forced"] = True
    return json.dumps(msg).encode() + b"\n"


class FakeProc:
    def __init__(self, task):
        self.task = task

    def poll(self):
        return 0 if self.task.done() else None


def install_fake_sim(monkeypatch, on_game):
    """Replaces WorkerPool with workers that speak the wire protocol to the real BridgeServer. `on_game(cfg, writer,
    reader)` plays one game. Returns the worker ids in launch order and the pools created."""
    from optcg_ai.protocol import Config, Hello, Quit, decode, encode

    launches: list[int] = []

    async def worker(port, worker_id):
        reader, writer = await asyncio.open_connection("127.0.0.1", port)
        writer.write(encode(Hello(worker=worker_id, pid=1, sim_version="test")))
        while True:
            cfg = decode(await reader.readline())
            if isinstance(cfg, Quit):
                break
            assert isinstance(cfg, Config)
            await on_game(cfg, writer, reader)
        writer.close()

    class FakePool:
        def __init__(self, app, port, log_dir, n, extra_args=None):
            self.port, self.n, self.extra_args, self.procs = port, n, extra_args, {}
            pools.append(self)

        def _launch(self, i):
            launches.append(i)
            self.procs[i] = FakeProc(asyncio.get_running_loop().create_task(worker(self.port, i)))

        def start(self):
            for i in range(self.n):
                self._launch(i)

        def restart_dead(self):
            dead = [i for i, p in self.procs.items() if p.poll() is not None]
            for i in dead:
                self._launch(i)
            return dead

        def stop(self):
            for p in self.procs.values():
                p.task.cancel()

    pools: list[FakePool] = []
    monkeypatch.setattr(rec, "WorkerPool", FakePool)
    return launches, pools


def test_record_runs_games_over_the_bridge_socket(monkeypatch, tmp_path):
    """A fake worker writes raw lines the way the C# bridge does: forced decisions are answered and saved, an aborted
    game is not, and the loop stops once every game is accounted for."""
    from optcg_ai.protocol import Act, decode, encode

    async def on_game(cfg, writer, reader):
        for step, n in enumerate((1, 3)):
            writer.write(wire_decision(cfg.game, step, n, forced=n == 1))
            assert isinstance(decode(await reader.readline()), Act)
        if cfg.game == 1:
            writer.write(encode(end(cfg.game, winner=None, reason="decision_cap")))
        else:
            writer.write(encode(end(cfg.game)))

    _, pools = install_fake_sim(monkeypatch, on_game)
    inner = StubInner()
    policy = rec.RecordingPolicy(inner, tmp_path, cap_bytes=10**9)

    code = asyncio.run(rec.record(policy, rec.make_matchups(3, 1.0), workers=1, log_dir=tmp_path))

    assert code == 0
    assert pools[0].extra_args == ["-optcgMaxDecisions", "1500", "-optcgSendForced"]
    assert sorted(p.name for p in tmp_path.glob("*.json.gz")) == ["0.json.gz", "2.json.gz"]
    assert [m["forced"] for m in read(tmp_path / "0.json.gz")["moves"]] == [True, False]
    assert (policy.written, policy.aborted) == (2, 1)
    assert [d.forced for d in inner.seen] == [True, False] * 3


def test_no_relaunch_after_playlist_empty(monkeypatch, tmp_path):
    """With 3 games and 2 workers, the worker that finds the playlist empty is told to quit while the other plays the
    last game. That worker must stay down instead of being relaunched every second until the game ends."""
    from optcg_ai.protocol import encode

    async def on_game(cfg, writer, reader):
        if cfg.game == 2:
            await asyncio.sleep(2.5)
        writer.write(encode(end(cfg.game)))

    launches, _ = install_fake_sim(monkeypatch, on_game)
    policy = rec.RecordingPolicy(StubInner(), tmp_path, cap_bytes=10**9)

    code = asyncio.run(rec.record(policy, rec.make_matchups(3, 1.0), workers=2, log_dir=tmp_path))

    assert code == 0 and policy.written == 3
    assert sorted(launches) == [0, 1]


def test_ends_when_no_worker_is_alive(monkeypatch, tmp_path):
    """If a game never gets accounted for and every worker is gone with the playlist empty, the loop ends."""

    class ForgetfulPolicy(rec.RecordingPolicy):
        def abort_game(self, worker, game, reason):
            pass

    async def on_game(cfg, writer, reader):
        writer.close()
        raise ConnectionResetError

    install_fake_sim(monkeypatch, on_game)
    policy = ForgetfulPolicy(StubInner(), tmp_path, cap_bytes=10**9)

    code = asyncio.run(asyncio.wait_for(rec.record(policy, rec.make_matchups(1, 1.0), workers=1, log_dir=tmp_path), 10))

    assert code == 0 and policy.written == 0


def test_second_run_uses_new_seeds(monkeypatch, tmp_path):
    """BridgeServer numbers seeds from 1 on every run, and the sim seeds its deals with them, so a run that adds to an
    existing folder must not repeat the earlier run's seeds."""
    from optcg_ai.protocol import encode

    seeds: list[int] = []

    async def on_game(cfg, writer, reader):
        seeds.append(cfg.seed)
        writer.write(encode(end(cfg.game)))

    install_fake_sim(monkeypatch, on_game)

    def run(start):
        seeds.clear()
        policy = rec.RecordingPolicy(StubInner(), tmp_path, cap_bytes=10**9)
        asyncio.run(rec.record(policy, rec.make_matchups(3, 1.0, start=start), workers=1, log_dir=tmp_path))
        return sorted(seeds)

    first = run(rec.next_free_game(tmp_path))
    second = run(rec.next_free_game(tmp_path))

    assert first == [1, 2, 3]
    assert second == [4, 5, 6]
