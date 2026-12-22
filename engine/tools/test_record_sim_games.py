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
            self.app, self.port, self.n, self.extra_args, self.procs = app, port, n, extra_args, {}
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


def test_the_default_copy_is_todays():
    copy = rec.sim_copy(None)
    assert copy.app == rec.REPO / "sim" / "OPTCGSim.app"
    assert copy.data_dir == rec.SIM_DATA_DIR
    assert copy.source == "sim-1.45b-recorder"


def test_a_named_version_has_its_own_copy_data_folder_and_source():
    copy = rec.sim_copy("1.46a")
    assert copy.app == rec.REPO / "sim" / "1.46a" / "OPTCGSim.app"
    assert copy.data_dir == rec.SIM_DATA_DIR.with_name("com.Batsu.OPTCGSim.ai-1.46a")
    assert copy.source == "sim-1.46a-recorder-own-copy"


def test_sim_option_names_the_version():
    assert rec.parse_args([]).sim is None
    assert rec.parse_args(["--sim", "1.46a"]).sim == "1.46a"


def test_the_policy_writes_the_source_it_is_given(tmp_path):
    policy = rec.RecordingPolicy(StubInner(), tmp_path, cap_bytes=10**9, source="sim-1.46a-recorder-own-copy")
    asyncio.run(play(policy))
    assert read(tmp_path / "7.json.gz")["source"] == "sim-1.46a-recorder-own-copy"


def test_record_starts_the_copy_it_is_given(monkeypatch, tmp_path):
    from optcg_ai.protocol import encode

    async def on_game(cfg, writer, reader):
        writer.write(encode(end(cfg.game)))

    _, pools = install_fake_sim(monkeypatch, on_game)
    policy = rec.RecordingPolicy(StubInner(), tmp_path, cap_bytes=10**9)
    app = tmp_path / "OPTCGSim.app"

    assert asyncio.run(rec.record(policy, rec.make_matchups(1, 1.0), workers=1, log_dir=tmp_path, app=app)) == 0
    assert pools[0].app == app


@pytest.mark.parametrize("asked", [False, True])
def test_single_don_cards_are_recorded_only_when_asked(monkeypatch, tmp_path, asked):
    """A reader that doesn't know the state's "don_cards" takes it for a difference, so it is off by default."""
    assert rec.parse_args([]).don_cards is False
    assert rec.parse_args(["--don-cards"]).don_cards is True
    from optcg_ai.protocol import encode

    async def on_game(cfg, writer, reader):
        writer.write(encode(end(cfg.game)))

    install_fake_sim(monkeypatch, on_game)
    given: list = []
    fake = rec.WorkerPool
    monkeypatch.setattr(rec, "WorkerPool", lambda *a, **k: given.append(k["extra_args"]) or fake(*a, **k))
    policy = rec.RecordingPolicy(StubInner(), tmp_path, cap_bytes=10**9)
    extra = {"don_cards": True} if asked else {}

    assert asyncio.run(rec.record(policy, rec.make_matchups(1, 1.0), workers=1, log_dir=tmp_path, **extra)) == 0
    assert given == [rec.WORKER_ARGS + (["-optcgDonCards"] if asked else [])]


def test_main_hands_the_don_cards_switch_on(monkeypatch, tmp_path):
    path = write_playlist(tmp_path / "p.json")
    for flags, expected in (([], False), (["--don-cards"], True)):
        where = tmp_path / f"run-{expected}"
        code, _, _, started = playlist_main(monkeypatch, where, ["--playlist", str(path), "--out", str(where / "out"), *flags])
        assert code == 0 and started["don_cards"] is expected


def test_main_uses_the_named_copy_for_decks_and_workers(monkeypatch, tmp_path):
    app = tmp_path / "sim" / "OPTCGSim.app"
    app.mkdir(parents=True)
    copy = rec.SimCopy(app=app, data_dir=tmp_path / "data", source="sim-9.9z-recorder")
    asked: list = []
    monkeypatch.setattr(rec, "sim_running", lambda: False)
    monkeypatch.setattr(rec, "sim_copy", lambda version: asked.append(version) or copy)
    installed: dict = {}
    monkeypatch.setattr(rec, "install_decks", lambda decks, data_dir: installed.update(names=sorted(decks), dir=data_dir))
    started: dict = {}

    async def fake_record(policy, matchups, workers, log_dir, app):
        started.update(app=app, source=policy.source)
        return 0

    monkeypatch.setattr(rec, "record", fake_record)

    code = rec.main(["--games", "1", "--random-share", "1", "--sim", "9.9z", "--out", str(tmp_path / "out")])

    assert code == 0
    assert asked == ["9.9z"]
    assert installed == {"names": ["buggy_user", "rocks"], "dir": tmp_path / "data"}
    assert started == {"app": app, "source": "sim-9.9z-recorder"}


def test_main_names_the_script_when_the_copy_is_missing(monkeypatch, tmp_path, caplog):
    missing = rec.SimCopy(app=tmp_path / "nope" / "OPTCGSim.app", data_dir=tmp_path, source="sim-9.9z-recorder")
    monkeypatch.setattr(rec, "sim_running", lambda: False)
    monkeypatch.setattr(rec, "sim_copy", lambda version: missing)
    monkeypatch.setattr(rec, "record", lambda *a, **k: pytest.fail("started recording"))

    with caplog.at_level(logging.ERROR, logger="optcg.record"):
        code = rec.main(["--games", "1", "--sim", "9.9z", "--out", str(tmp_path)])

    assert code == 1
    assert "scripts/update_cards.sh 9.9z" in caplog.text


@pytest.mark.parametrize("version", ["", ".", "./", "..", "../sim", "/", "1.46A", "1.46ab", "1.46a/x", "1.", ".46", "x", "1.46a\n", "1.45b-x"])
def test_a_sim_version_that_is_not_a_version_is_an_error_and_starts_nothing(monkeypatch, tmp_path, caplog, version):
    monkeypatch.setattr(rec, "sim_running", lambda: False)
    monkeypatch.setattr(rec, "install_decks", lambda *a, **k: pytest.fail("installed decks"))
    monkeypatch.setattr(rec, "record", lambda *a, **k: pytest.fail("started recording"))

    with caplog.at_level(logging.ERROR, logger="optcg.record"):
        code = rec.main(["--games", "1", "--sim", version, "--out", str(tmp_path)])

    assert code == 2
    assert "--sim needs a version like 1.46a" in caplog.text


@pytest.mark.parametrize("version", ["1.46a", "1.45b", "1.46", "10.2z"])
def test_a_sim_version_like_the_downloads_is_accepted(monkeypatch, tmp_path, version):
    app = tmp_path / "sim" / "OPTCGSim.app"
    app.mkdir(parents=True)
    monkeypatch.setattr(rec, "sim_running", lambda: False)
    monkeypatch.setattr(rec, "sim_copy", lambda v: rec.SimCopy(app=app, data_dir=tmp_path / "data", source="s"))
    monkeypatch.setattr(rec, "install_decks", lambda *a, **k: None)
    monkeypatch.setattr(rec, "record", lambda *a, **k: asyncio.sleep(0, 0))

    assert rec.main(["--games", "1", "--random-share", "1", "--sim", version, "--out", str(tmp_path / "out")]) == 0


# Playlists: decks from `optcg playlist`, random bots, deck lists and set stored in each game

DECK_A = "1xOP09-042\n4xOP08-051\n"
DECK_B = "1xOP17-039\n4xOP17-050\n"


def write_playlist(path, pairs=((DECK_A, DECK_B), (DECK_B, DECK_A), (DECK_A, DECK_A)), set_name="1.45b"):
    path.write_text(json.dumps({"set": set_name, "seed": 1, "games": len(pairs), "pairs": [list(p) for p in pairs]}))
    return path


def test_a_playlist_is_read(tmp_path):
    plan = rec.read_playlist(write_playlist(tmp_path / "p.json"))
    assert plan.set == "1.45b" and plan.pairs[0] == (DECK_A, DECK_B) and len(plan.pairs) == 3


@pytest.mark.parametrize("text", ["", "[]", "{}", '{"set": "1.45b"}', '{"set": "../x", "pairs": [["a", "b"]]}',
                                  '{"set": "1.45b", "pairs": []}', '{"set": "1.45b", "pairs": [["a"]]}',
                                  '{"set": "1.45b", "pairs": [["a", 3]]}', '{"set": "1.45b", "pairs": [["a", " "]]}',
                                  "not json"])
def test_a_playlist_of_another_shape_is_refused(tmp_path, text):
    path = tmp_path / "p.json"
    path.write_text(text)
    with pytest.raises(ValueError, match="not a playlist"):
        rec.read_playlist(path)


def test_playlist_matchups_name_decks_by_their_list_and_alternate_the_first_player():
    ms, texts = rec.playlist_matchups([(DECK_A, DECK_B), (DECK_B, DECK_A), (DECK_A, DECK_A)], start=10)

    assert [m.game for m in ms] == [10, 11, 12]
    assert [m.first for m in ms] == [0, 1, 0]
    assert {m.agents for m in ms} == {("random", "random")} and {m.mode for m in ms} == {"eval"}
    a, b = rec.deck_name(DECK_A), rec.deck_name(DECK_B)
    assert a != b and a.startswith("pl_")
    assert [(m.deck_a, m.deck_b) for m in ms] == [(a, b), (b, a), (a, a)]
    assert texts == {a: DECK_A, b: DECK_B}


def test_a_game_carries_its_deck_lists_and_set(tmp_path):
    names = [rec.deck_name(DECK_A), rec.deck_name(DECK_B)]
    policy = rec.RecordingPolicy(StubInner(), tmp_path, cap_bytes=10**9, deck_texts=dict(zip(names, (DECK_A, DECK_B))),
                                 set_name="1.45b")

    async def go():
        m = Matchup(game=3, deck_a=names[1], deck_b=names[0], agents=("random", "random"), mode="eval", first=0)
        policy.begin_game(0, m)
        await policy.act(0, decision(3, 0, 0, 2, False))
        policy.end_game(0, end(3))

    asyncio.run(go())
    saved = read(tmp_path / "3.json.gz")
    assert saved["deck_texts"] == {"0": DECK_B, "1": DECK_A}
    assert saved["set"] == "1.45b"
    assert saved["decks"] == {"0": names[1], "1": names[0]}


def test_a_game_without_a_playlist_has_neither(tmp_path):
    policy = rec.RecordingPolicy(StubInner(), tmp_path, cap_bytes=10**9)
    asyncio.run(play(policy))
    assert "deck_texts" not in read(tmp_path / "7.json.gz") and "set" not in read(tmp_path / "7.json.gz")


def test_the_cards_file_of_a_set():
    assert rec.cards_file("1.44a") == rec.REPO / "data" / "cards_dump.jsonl"
    assert rec.cards_file("1.45b") == rec.REPO / "data" / "1.45b" / "cards.jsonl"
    assert rec.sim_version_of("1.46a.2") == "1.46a" and rec.sim_version_of("1.46a") == "1.46a"


def playlist_main(monkeypatch, tmp_path, argv, copy_app=True, during=lambda log_dir: None):
    app = tmp_path / "sim" / "OPTCGSim.app"
    if copy_app:
        app.mkdir(parents=True)
    copy = rec.SimCopy(app=app, data_dir=tmp_path / "data", source="sim-1.45b-recorder-own-copy")
    asked: list = []
    monkeypatch.setattr(rec, "sim_running", lambda: False)
    monkeypatch.setattr(rec, "sim_copy", lambda version: asked.append(version) or copy)
    installed: dict = {}

    def fake_install(decks, data_dir):
        installed.update(dir=data_dir, files={name: path.read_text() for name, path in decks.items()})

    monkeypatch.setattr(rec, "install_decks", fake_install)
    started: dict = {}

    async def fake_record(policy, matchups, workers, log_dir, app, don_cards=False):
        started.update(policy=policy, matchups=matchups, app=app, don_cards=don_cards)
        during(log_dir)
        return 0

    monkeypatch.setattr(rec, "record", fake_record)
    return rec.main(argv), asked, installed, started


def test_main_plays_a_playlist_with_random_bots_and_stores_what_the_replay_needs(monkeypatch, tmp_path):
    path = write_playlist(tmp_path / "p.json")
    code, asked, installed, started = playlist_main(monkeypatch, tmp_path, ["--playlist", str(path), "--out",
                                                                             str(tmp_path / "out")])

    assert code == 0
    assert asked == ["1.45b"], "the sim copy is the playlist's set's"
    assert installed["dir"] == tmp_path / "data"
    assert installed["files"] == {rec.deck_name(DECK_A): DECK_A, rec.deck_name(DECK_B): DECK_B}
    assert [m.agents for m in started["matchups"]] == [("random", "random")] * 3
    policy = started["policy"]
    assert policy.set_name == "1.45b" and policy.deck_texts == installed["files"]
    assert policy.source == "sim-1.45b-recorder-own-copy" and policy.out_dir == tmp_path / "out"


def test_a_playlist_writes_to_a_folder_named_for_its_set_and_games_caps_it(monkeypatch, tmp_path):
    path = write_playlist(tmp_path / "p.json")
    code, asked, _, started = playlist_main(monkeypatch, tmp_path, ["--playlist", str(path), "--games", "2"])
    assert code == 0 and asked == ["1.45b"]
    assert started["policy"].out_dir == rec.REPO / "engine" / "recordings-1.45b"
    assert [m.game for m in started["matchups"]] == [m.game for m in started["matchups"][:2]] and len(started["matchups"]) == 2


def test_a_playlist_is_refused_for_a_sim_other_than_the_one_asked(monkeypatch, tmp_path, caplog):
    path = write_playlist(tmp_path / "p.json", set_name="1.45b")
    with caplog.at_level(logging.ERROR, logger="optcg.record"):
        code, asked, installed, started = playlist_main(monkeypatch, tmp_path, ["--playlist", str(path), "--sim", "1.46a"])
    assert code == 2 and not asked and not installed and not started, "nothing is recorded"
    assert "1.45b" in caplog.text and "1.46a" in caplog.text

    code, asked, _, _ = playlist_main(monkeypatch, tmp_path / "again", ["--playlist", str(path), "--sim", "1.45b"])
    assert code == 0 and asked == ["1.45b"], "the sim the set came from is accepted"


def test_a_playlist_for_a_set_with_no_cards_is_an_error(monkeypatch, tmp_path, caplog):
    path = write_playlist(tmp_path / "p.json", set_name="1.99z")
    with caplog.at_level(logging.ERROR, logger="optcg.record"):
        code, _, installed, started = playlist_main(monkeypatch, tmp_path, ["--playlist", str(path)])
    assert code == 1 and not installed and not started
    assert "1.99z" in caplog.text


def test_a_broken_playlist_starts_nothing(monkeypatch, tmp_path, caplog):
    path = tmp_path / "p.json"
    path.write_text("{}")
    with caplog.at_level(logging.ERROR, logger="optcg.record"):
        code, _, installed, started = playlist_main(monkeypatch, tmp_path, ["--playlist", str(path)])
    assert code == 2 and not installed and not started
    assert "not a playlist" in caplog.text


def sim_log(data_dir, name):
    path = data_dir / "CombatLogs" / "AutoSaved" / name
    path.parent.mkdir(parents=True, exist_ok=True)
    path.write_text("a combat log")
    return path


def test_a_run_deletes_the_sim_logs_it_made_and_no_other(monkeypatch, tmp_path):
    data = tmp_path / "data"
    older, kept = sim_log(data, "older.log"), data / "CombatLogs" / "saved by hand.log"
    kept.write_text("mine")
    made: list = []
    path = write_playlist(tmp_path / "p.json")

    code, *_ = playlist_main(monkeypatch, tmp_path, ["--playlist", str(path), "--out", str(tmp_path / "out")],
                             during=lambda log_dir: made.append(sim_log(data, "this run.log")))

    assert code == 0
    assert made and not made[0].exists(), "the run's own log is gone"
    assert older.exists() and kept.exists(), "what was there before stays"


def test_the_sim_logs_stay_when_a_sim_crashed(monkeypatch, tmp_path):
    made: list = []

    def crash(log_dir):
        made.append(sim_log(tmp_path / "data", "this run.log"))
        (log_dir / "worker-0.crash.log").write_text("boom")

    path = write_playlist(tmp_path / "p.json")
    playlist_main(monkeypatch, tmp_path, ["--playlist", str(path), "--out", str(tmp_path / "out")], during=crash)

    assert made[0].exists(), "it may say why"


def test_the_training_copys_logs_are_never_touched(monkeypatch, tmp_path):
    monkeypatch.setattr(rec, "SIM_DATA_DIR", tmp_path / "training")
    copy = rec.SimCopy(app=tmp_path, data_dir=tmp_path / "training", source="s")
    before = rec.sim_logs(copy)
    new = sim_log(copy.data_dir, "new.log")

    rec.delete_new_sim_logs(copy, before)

    assert new.exists()


def test_a_log_folder_that_is_a_link_is_left_alone(tmp_path):
    elsewhere = tmp_path / "elsewhere"
    elsewhere.mkdir()
    copy = rec.SimCopy(app=tmp_path, data_dir=tmp_path / "data", source="s")
    (copy.data_dir / "CombatLogs").mkdir(parents=True)
    (copy.data_dir / "CombatLogs" / "AutoSaved").symlink_to(elsewhere)
    (elsewhere / "new.log").write_text("not ours")

    rec.delete_new_sim_logs(copy, set())

    assert (elsewhere / "new.log").exists()
