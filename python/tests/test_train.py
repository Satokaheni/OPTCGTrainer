import json
from collections import deque
from types import SimpleNamespace

import pytest
import torch

from optcg_ai import train
from optcg_ai.model import mean_top_prob
from optcg_ai.train import TrainConfig, Trainer, exit_message, parse_args, worker_args
from optcg_ai.workers import RestartBudget


def test_decision_cap_reaches_every_sim_worker():
    assert parse_args(["--run", "x"]).max_decisions == 1500
    assert worker_args(parse_args(["--run", "x"])) == ["-optcgMaxDecisions", "1500"]
    assert worker_args(parse_args(["--run", "x", "--max-decisions", "900"])) == ["-optcgMaxDecisions", "900"]


def watched_trainer(tmp_path, outcomes, last_cap=None):
    trainer = Trainer(parse_args(["--run", "w", "--runs-dir", str(tmp_path), "--d-model", "16", "--layers", "1"]))
    trainer._pool = SimpleNamespace(restart_dead=lambda: [])
    trainer._server = SimpleNamespace(fatal=None)
    trainer._budget = RestartBudget(limit=8)
    trainer._results_checked = 0
    trainer._policy = SimpleNamespace(results=[], outcomes=deque(outcomes), last_cap=last_cap)
    return trainer


def test_watchdog_stops_a_run_whose_games_keep_getting_cut_off(tmp_path):
    cap = "decision_cap game 41788 (buggy_user): ... top actions [('{\"card\": -1, \"kind\": \"ability\"}', 200)]"
    trainer = watched_trainer(tmp_path, [True] * 180 + [False] * 20, last_cap=cap)
    assert trainer._unhealthy()
    assert trainer.exit_code == 5
    assert "20 of the last 200 games" in trainer.halt_reason
    assert '"ability"' in trainer.halt_reason, "the halt names what the capped games kept doing"


def test_watchdog_lets_a_rare_abort_through(tmp_path):
    trainer = watched_trainer(tmp_path, [True] * 190 + [False] * 10)
    assert not trainer._unhealthy()
    assert trainer.exit_code == 0


def bump(trainer):
    """Change every player's weights, as a PPO update would."""
    with torch.no_grad():
        for net in trainer.nets.values():
            next(net.parameters()).add_(1.0)


def checkpoint_at(trainer, update, bad_games):
    trainer.update = update
    trainer._policy.bad_games = bad_games
    bump(trainer)
    trainer._checkpoint()
    return {p: next(net.parameters()).clone() for p, net in trainer.nets.items()}


def small(tmp_path, *extra):
    return parse_args(["--run", "r", "--runs-dir", str(tmp_path), "--d-model", "16", "--layers", "1", *extra])


def test_a_checkpoint_is_clean_only_if_no_game_was_cut_off_since_the_last_one(tmp_path):
    trainer = Trainer(small(tmp_path))
    trainer._policy = SimpleNamespace(bad_games=0)
    checkpoint_at(trainer, 5, bad_games=0)
    checkpoint_at(trainer, 10, bad_games=3)
    checkpoint_at(trainer, 15, bad_games=3)
    assert trainer.clean == [0, 5, 15]
    assert json.loads((tmp_path / "r" / "state.json").read_text())["clean"] == [0, 5, 15]


def test_restore_to_clean_rewinds_to_the_last_clean_checkpoint(tmp_path):
    trainer = Trainer(small(tmp_path))
    trainer._policy = SimpleNamespace(bad_games=0)
    at5 = checkpoint_at(trainer, 5, bad_games=0)
    checkpoint_at(trainer, 10, bad_games=4)
    checkpoint_at(trainer, 15, bad_games=9)
    metrics = tmp_path / "r" / "metrics.csv"
    metrics.write_text("update,games\n4,10\n5,12\n9,20\n15,30\n")

    restored = Trainer(small(tmp_path, "--restore-to", "clean"))
    assert restored.update == 5
    assert all(torch.equal(next(restored.nets[p].parameters()), at5[p]) for p in at5)
    assert all(restored.league[p] == [0, 5] for p in restored.league)
    ckpts = tmp_path / "r" / "checkpoints"
    assert not (ckpts / "rocks@10.pt").exists() and not (ckpts / "buggy_user@15.pt").exists()
    assert json.loads((tmp_path / "r" / "state.json").read_text())["update"] == 5
    assert torch.load(ckpts / "rocks@latest.pt", weights_only=True)["update"] == 5, "a later --resume continues from 5"
    assert metrics.read_text() == "update,games\n4,10\n5,12\n"
    assert "9,20" in (tmp_path / "r" / "metrics.rolled_back.csv").read_text()


def test_restore_to_a_missing_snapshot_refuses(tmp_path):
    trainer = Trainer(small(tmp_path))
    trainer._policy = SimpleNamespace(bad_games=0)
    checkpoint_at(trainer, 5, bad_games=0)
    with pytest.raises(SystemExit, match="no snapshot for update 7"):
        Trainer(small(tmp_path, "--restore-to", "7"))


@pytest.fixture
def code(tmp_path, monkeypatch):
    """Stand-ins for the bridge, patched sim and trainer source the halt record fingerprints."""
    files = [tmp_path / "code" / "OptcgBridge.dll", tmp_path / "code" / "selfplay.py"]
    for f in files:
        f.parent.mkdir(exist_ok=True)
        f.write_text("v1")
    monkeypatch.setattr(train, "fingerprinted_files", lambda: files)
    return files


def halted(tmp_path, reason="20 of the last 200 games were cut off"):
    trainer = Trainer(small(tmp_path))
    trainer._policy = SimpleNamespace(bad_games=0)
    checkpoint_at(trainer, 5, bad_games=0)
    trainer.exit_code, trainer.halt_reason = 5, reason
    trainer.record_halt()
    return trainer


def test_a_halted_run_will_not_restart_on_the_same_code(tmp_path, code):
    halted(tmp_path)
    for flags in (["--restore-to", "clean"], ["--resume"]):
        with pytest.raises(SystemExit, match="nothing has changed"):
            Trainer(small(tmp_path, *flags))


def test_a_fix_lets_it_restart_and_is_logged_with_the_halt(tmp_path, code):
    halted(tmp_path, reason="Buggy pressed a dead leader ability")
    code[0].write_text("v2")  # the bridge fix
    Trainer(small(tmp_path, "--restore-to", "clean"))
    run = tmp_path / "r"
    assert not (run / "halt.json").exists()
    entry = json.loads((run / "halts.jsonl").read_text().splitlines()[-1])
    assert entry["reason"] == "Buggy pressed a dead leader ability"
    assert entry["halted_at"] == 5 and entry["restarted_from"] == 5
    assert entry["changed"] == [str(code[0])]


def test_retry_unchanged_restarts_a_halt_that_needed_no_fix(tmp_path, code):
    halted(tmp_path, reason="sim workers keep dying")
    Trainer(small(tmp_path, "--resume", "--retry-unchanged"))
    entry = json.loads((tmp_path / "r" / "halts.jsonl").read_text())
    assert entry["changed"] == [] and entry["retry_unchanged"] is True


def test_only_a_run_that_stopped_on_its_own_sends_a_notification(tmp_path):
    trainer = watched_trainer(tmp_path, [False] * 60)
    trainer._unhealthy()
    assert "cut off" in exit_message(trainer)
    trainer.stop_requested = True
    assert exit_message(trainer) is None, "a stop you asked for needs no alert"
    finished = watched_trainer(tmp_path / "f", [])
    assert "finished" in exit_message(finished)


def test_a_snapshot_in_use_survives_pruning(tmp_path):
    trainer = Trainer(small(tmp_path, "--plateau-lookback", "5", "--league-keep-every", "50"))
    in_use = {"rocks@5"}
    trainer._policy = SimpleNamespace(bad_games=0, agents_in_use=lambda: in_use)
    for u in (5, 10, 15, 20):
        checkpoint_at(trainer, u, bad_games=0)
    ckpts = tmp_path / "r" / "checkpoints"
    assert (ckpts / "rocks@5.pt").exists(), "a game is still playing against it"
    in_use.clear()
    checkpoint_at(trainer, 25, bad_games=0)
    assert not (ckpts / "rocks@5.pt").exists(), "pruned once no game uses it"


def test_trainer_feeds_his_decisions_to_buggy_only(tmp_path, monkeypatch):
    from optcg_ai import imitation
    from tests.test_imitation import record_from_fixtures
    imitation.HumanGameStore(tmp_path / "r" / "human_games").save(record_from_fixtures(human_seat=1))
    trainer = Trainer(small(tmp_path))
    calls = {}

    def fake_update(net, opt, trajs, cfg, device, imitation=None, imitation_coef=0.0, imitation_passes=1.0, **kw):
        name = next(p for p, n in trainer.nets.items() if n is net)
        calls[name] = (len(imitation or []), imitation_coef)
        assert all(enc.act_kind.shape[0] > 1 for enc, _ in imitation or []), "only decisions with a choice"
        return {"loss_pi": 0.0, "loss_v": 0.0, "entropy": 0.0, "approx_kl": 0.0, "clip_frac": 0.0, "loss_bc": 0.0}

    monkeypatch.setattr(train, "ppo_update", fake_update)
    trainer.train_step([])
    assert calls["buggy_user"][0] > 0 and calls["buggy_user"][1] == 0.1
    assert TrainConfig(run="x").imitation_coef == 0.1 and TrainConfig(run="x").imitation_passes == 1.0
    assert calls["rocks"] == (0, 0.0)


def test_you_bot_loads_from_its_latest_checkpoint(tmp_path):
    trainer = Trainer(small(tmp_path))
    torch.save({"config": trainer.nets["buggy_user"].config, "state_dict": trainer.nets["buggy_user"].state_dict()},
               tmp_path / "r" / "checkpoints" / "you@latest.pt")
    agent = trainer._frozen("you")
    assert torch.equal(next(agent.net.parameters()), next(trainer.nets["buggy_user"].parameters()))


def test_rocks_trains_on_his_recent_games(tmp_path, monkeypatch):
    from optcg_ai import imitation
    from tests.test_imitation import record_with_ai_probs
    trainer = Trainer(small(tmp_path))
    rec = record_with_ai_probs(ai_update=0)
    rec.ai_lineage = trainer.lineage  # as a play session against this run stamps it
    imitation.HumanGameStore(tmp_path / "r" / "human_games").save(rec)
    seen = {}

    def fake_update(net, opt, trajs, cfg, device, imitation=None, imitation_coef=0.0, imitation_passes=1.0, **kw):
        seen[next(p for p, n in trainer.nets.items() if n is net)] = list(trajs)
        return {"loss_pi": 0.0, "loss_v": 0.0, "entropy": 0.0, "approx_kl": 0.0, "clip_frac": 0.0, "loss_bc": 0.0}

    monkeypatch.setattr(train, "ppo_update", fake_update)
    trainer.train_step([])
    assert [t.player for t in seen["rocks"]] == ["rocks"] and seen["buggy_user"] == []
    trainer.update = 10
    trainer.train_step([])
    assert seen["rocks"] == [], "retired after 10 updates"


def test_the_tripwires_low_eval_streak_survives_resume(tmp_path):
    t = Trainer(small(tmp_path))
    t.improve_buggy_low = 1
    t._checkpoint()
    again = Trainer(small(tmp_path, "--resume"))
    assert again.improve_buggy_low == 1


def copying_trainer(tmp_path):
    """A trainer copying Zach, at update 10, with Buggy's last decisions kept (its @0 snapshot is the look-back)."""
    from optcg_ai import imitation
    from tests.test_imitation import record_from_fixtures
    from tests.test_ppo import _two_action_decision
    imitation.HumanGameStore(tmp_path / "r" / "human_games").save(record_from_fixtures(human_seat=1))
    t = Trainer(small(tmp_path))
    t.update = 10
    t.last_choices = [_two_action_decision()] * 4
    return t


def test_the_tripwire_stops_the_run_while_copying(tmp_path, monkeypatch):
    t = copying_trainer(tmp_path)
    snapshot = t._frozen("buggy_user@0").net
    # the look-back Buggy (and only it) is measured here: 80% on the same decisions against Buggy's 60% now
    monkeypatch.setattr(train, "mean_top_prob", lambda net, encs, device="cpu": 0.80 if all(
        torch.equal(a, b) for a, b in zip(net.state_dict().values(), snapshot.state_dict().values())) else 0.0)
    t.last_sureness = 0.60
    t._check_copying({"improve_buggy": ""})
    assert t.exit_code == 6 and t.halt_reason.startswith("copying is hurting Buggy (his games): ")


def test_the_tripwire_compares_buggy_with_its_earlier_self_on_the_same_decisions(tmp_path):
    """Hard decisions are not a drop. rocks_v3 stopped itself at update 60 (2026-11-08) against a best of 73% measured
    in games before the cuts, though Buggy@50 and Buggy@60 were equally sure (61%) on the same decisions."""
    t = copying_trainer(tmp_path)
    t.last_sureness = mean_top_prob(t.nets["buggy_user"], t.last_choices)  # unchanged since @0
    t.sureness_best = 0.99  # the old kind of baseline, as rocks_v3's state.json still holds it: ignored
    row = {"improve_buggy": ""}
    t._check_copying(row)
    assert t.exit_code == 0
    assert row["buggy_sureness_lookback"] == pytest.approx(t.last_sureness)
    assert "buggy_sureness_lookback" in train.METRIC_FIELDS


def test_buggy_sureness_is_measured_each_update(tmp_path):
    from tests.test_ppo import _batch, _two_action_decision
    t = Trainer(small(tmp_path))
    trajs = [tr for tr in _batch(t.nets["buggy_user"], _two_action_decision(), n=8)]
    for tr in trajs:
        tr.player = "buggy_user"
    t.train_step(trajs)
    assert 0.5 <= t.last_sureness <= 1.0  # two options: the favourite has at least half
    assert "buggy_sureness" in train.METRIC_FIELDS


def trainer_with_you_bot(tmp_path):
    from optcg_ai import imitation
    from tests.test_imitation import record_from_fixtures
    imitation.HumanGameStore(tmp_path / "r" / "human_games").save(record_from_fixtures(human_seat=1))
    t = Trainer(small(tmp_path))
    net = t.nets["buggy_user"]
    torch.save({"config": net.config, "state_dict": net.state_dict()}, tmp_path / "r" / "checkpoints" / "you@latest.pt")
    return t


def write_admission(tmp_path, admitted: bool):
    (tmp_path / "r" / "checkpoints" / "you_admission.json").write_text(
        json.dumps({"update": 0, "you": 0.1, "buggy": 0.1, "games": 200, "admitted": admitted}))


def test_trainer_skips_the_you_bot_until_admitted(tmp_path):
    t = trainer_with_you_bot(tmp_path)
    assert t._you_prob() == 0.0
    write_admission(tmp_path, admitted=False)
    assert t._you_prob() == 0.0
    write_admission(tmp_path, admitted=True)
    assert t._you_prob() == 0.2


def test_a_new_run_reads_card_text(tmp_path):
    t = Trainer(small(tmp_path))
    assert all(n.config["inputs"] == 3 and bool(n.text_words.any()) for n in t.nets.values())  # reads put-backs too
    assert all(n.config["inputs"] == 3 for n in t.infer.values())


def test_a_resumed_run_keeps_its_network_version(tmp_path):
    from optcg_ai.model import PolicyValueNet
    t = Trainer(small(tmp_path))
    ckpts = tmp_path / "r" / "checkpoints"
    for p in t.nets:  # make it look like a rocks_v1 run: version-1 networks, configs without "inputs"
        old = PolicyValueNet(t.db.size, d=16, layers=1)
        cfg = {k: v for k, v in old.config.items() if k not in ("inputs", "vocab", "text_len")}
        torch.save({"config": cfg, "state_dict": old.state_dict(), "optimizer": torch.optim.Adam(old.parameters()).state_dict(),
                    "update": 0}, ckpts / f"{p}@latest.pt")
    again = Trainer(small(tmp_path, "--resume"))
    assert all(n.config["inputs"] == 1 for n in again.nets.values())


def test_max_games_stops_the_run(tmp_path):
    t = Trainer(small(tmp_path, "--max-games", "12400"))
    t.games = 12399
    assert not t._should_stop()
    t.games = 12400
    assert t._should_stop()


def test_restore_drops_the_streak_of_low_evals(tmp_path):
    """--restore-to (the halt loop's restart) carries no streak of low evals from the dropped updates."""
    t = Trainer(small(tmp_path))
    for u in (10, 20):
        t.update = u
        t._checkpoint()
    t.improve_buggy_low = 1
    t._checkpoint()
    again = Trainer(small(tmp_path, "--restore-to", "10"))
    assert again.improve_buggy_low == 0
    assert "sureness_best" not in json.loads((tmp_path / "r" / "state.json").read_text())


def test_a_restore_starts_a_new_lineage_and_sessions_stamp_it(tmp_path):
    from optcg_ai.play import PlayConfig, Session
    from tests.test_play import zach_record
    t = Trainer(small(tmp_path))
    first = t.lineage
    assert first and json.loads((tmp_path / "r" / "state.json").read_text())["lineage"] == first
    s = Session(PlayConfig(run="r", runs_dir=str(tmp_path), measure_games=0, notify=False))
    s.after_game(zach_record(winner=1, first=1))
    saved = next((tmp_path / "r" / "human_games").glob("*.json"))
    assert json.loads(saved.read_text())["ai_lineage"] == first
    again = Trainer(small(tmp_path, "--restore-to", "0"))
    assert again.lineage != first
    assert json.loads((tmp_path / "r" / "state.json").read_text())["lineage"] == again.lineage
    assert Trainer(small(tmp_path, "--resume")).lineage == again.lineage


def test_a_restore_rewinds_the_game_and_hour_counters(tmp_path):
    """--max-games / --max-hours count the training the network actually kept, not the updates a restore dropped."""
    t = Trainer(small(tmp_path))
    for u, games, hours in ((10, 640, 0.2), (20, 1280, 0.4)):
        t.update, t.games, t.hours = u, games, hours
        t._checkpoint()
    again = Trainer(small(tmp_path, "--restore-to", "10"))
    assert (again.games, again.hours) == (640, 0.2)
    state = json.loads((tmp_path / "r" / "state.json").read_text())
    assert (state["games"], state["hours"]) == (640, 0.2)


def test_an_older_metrics_file_gets_the_new_columns_before_rows_are_added(tmp_path):
    """Resuming a run whose metrics.csv predates a column (rocks_v1 has no buggy_sureness) must not append wider rows
    under the old header."""
    import csv
    path = tmp_path / "metrics.csv"
    old_fields = [f for f in train.METRIC_FIELDS if f != "buggy_sureness"]
    with path.open("w", newline="") as f:
        w = csv.DictWriter(f, fieldnames=old_fields)
        w.writeheader()
        w.writerow({**{k: "" for k in old_fields}, "update": 5, "games": 320})
    f, writer = train.open_metrics(path)
    writer.writerow({**{k: "" for k in train.METRIC_FIELDS}, "update": 6, "buggy_sureness": 0.7})
    f.close()
    rows = list(csv.DictReader(path.open()))
    assert list(rows[0].keys()) == train.METRIC_FIELDS
    assert (rows[0]["update"], rows[0]["games"], rows[0]["buggy_sureness"]) == ("5", "320", "")
    assert (rows[1]["update"], rows[1]["buggy_sureness"]) == ("6", "0.7")


# --frozen: a player that only plays (the weak-spot hunter run trains Buggy against a fixed Rocks)

def test_no_player_is_frozen_unless_asked(tmp_path):
    assert small(tmp_path).frozen == []
    assert small(tmp_path, "--frozen", "rocks").frozen == ["rocks"]


def test_freezing_a_player_the_run_does_not_have_refuses(tmp_path):
    with pytest.raises(SystemExit, match="luffy"):
        small(tmp_path, "--frozen", "luffy")


def test_a_frozen_player_never_trains_and_skips_his_games(tmp_path, monkeypatch):
    from optcg_ai import imitation
    from tests.test_imitation import record_with_ai_probs
    trainer = Trainer(small(tmp_path, "--frozen", "rocks"))
    rec = record_with_ai_probs(ai_update=0)
    rec.ai_lineage = trainer.lineage  # a game Rocks would otherwise train on
    imitation.HumanGameStore(tmp_path / "r" / "human_games").save(rec)
    seen = {}

    def fake_update(net, opt, trajs, cfg, device, imitation=None, imitation_coef=0.0, imitation_passes=1.0, **kw):
        seen[next(p for p, n in trainer.nets.items() if n is net)] = list(trajs)
        return {"loss_pi": 0.0, "loss_v": 0.0, "entropy": 0.0, "approx_kl": 0.0, "clip_frac": 0.0, "loss_bc": 0.0}

    monkeypatch.setattr(train, "ppo_update", fake_update)
    played = [SimpleNamespace(player="rocks", steps=[]), SimpleNamespace(player="buggy_user", steps=[])]
    stats = trainer.train_step(played)
    assert "rocks" not in seen and "rocks" not in stats
    assert [t.player for t in seen["buggy_user"]] == ["buggy_user"] and "buggy_user" in stats


def test_a_frozen_player_plays_its_favourite_move_and_the_trained_one_samples(tmp_path):
    agents = Trainer(small(tmp_path, "--frozen", "rocks"))._current_agents()
    assert agents["rocks"].greedy is True
    assert agents["buggy_user"].greedy is False
    assert Trainer(small(tmp_path / "plain"))._current_agents()["rocks"].greedy is False


# --sparring: a fixed Buggy (the weak-spot hunter) in a share of Rocks's training games

def test_the_sparring_partner_loads_from_its_checkpoint(tmp_path):
    trainer = Trainer(small(tmp_path))
    path = tmp_path / "hunter.pt"
    torch.save({"config": trainer.nets["buggy_user"].config, "state_dict": trainer.nets["buggy_user"].state_dict()}, path)
    trainer = Trainer(small(tmp_path / "with", "--sparring", str(path)))
    assert trainer._sparring_prob() == 0.3
    agent = trainer._frozen("sparring")
    assert agent.greedy is False, "it plays as it trained, sampling"
    saved = torch.load(path)["state_dict"]
    assert all(torch.equal(v, saved[k]) for k, v in agent.net.state_dict().items())


def test_no_sparring_partner_unless_asked(tmp_path):
    assert Trainer(small(tmp_path))._sparring_prob() == 0.0


def test_a_missing_sparring_checkpoint_refuses(tmp_path):
    with pytest.raises(SystemExit, match="nowhere.pt"):
        Trainer(small(tmp_path, "--sparring", str(tmp_path / "nowhere.pt")))


# --- ranked folder refusals ---------------------------------------------------------------------------------------
def test_a_missing_ranked_folder_refuses(tmp_path, monkeypatch):
    monkeypatch.setattr(train, "load_ranked", lambda *a, **k: pytest.fail("loaded a missing folder"))
    with pytest.raises(SystemExit, match="no such folder") as e:
        Trainer(small(tmp_path, "--ranked", str(tmp_path / "nowhere")))
    assert str(tmp_path / "nowhere") in str(e.value)


def test_a_ranked_folder_with_no_usable_day_refuses_naming_the_skipped_days(tmp_path, monkeypatch):
    (tmp_path / "ranked").mkdir()

    def fake(path, db, players=None, skipped=None):
        skipped.append(("2026-11-15", "no clean audit matching the file"))
        from optcg_ai.ranked_train import RankedSet
        return {"rocks": RankedSet(), "buggy_user": RankedSet()}

    monkeypatch.setattr(train, "load_ranked", fake)
    with pytest.raises(SystemExit) as e:
        Trainer(small(tmp_path, "--ranked", str(tmp_path / "ranked")))
    msg = str(e.value)
    assert str(tmp_path / "ranked") in msg and "2026-11-15" in msg and "audit" in msg


def test_a_ranked_folder_only_the_frozen_player_has_a_set_for_refuses(tmp_path, monkeypatch):
    (tmp_path / "ranked").mkdir()
    from optcg_ai.ranked_train import RankedSet
    sets = {"rocks": fake_ranked_set(), "buggy_user": RankedSet()}
    monkeypatch.setattr(train, "load_ranked", lambda *a, **k: sets)
    with pytest.raises(SystemExit, match="buggy_user"):
        Trainer(small(tmp_path, "--ranked", str(tmp_path / "ranked"), "--frozen", "rocks"))


# --- ranked-replay pull (Task 4) ---------------------------------------------------------------------------------
STATS = {"loss_pi": 0.0, "loss_v": 0.0, "entropy": 0.0, "approx_kl": 0.0, "clip_frac": 0.0, "loss_bc": 0.0,
         "loss_ranked_pi": 0.0, "loss_ranked_v": 0.0}


def fake_ranked_set():
    from optcg_ai.ranked_train import RankedSet
    from tests.test_ppo import _two_action_decision
    enc = _two_action_decision()
    return RankedSet(copy=[(enc, 1)] * 4, copy_kind=["main"] * 4, value=[(enc, 1.0)] * 4,
                     held_copy=[(enc, 1)] * 4, held_copy_kind=["main"] * 4, held_value=[(enc, 1.0)] * 4,
                     held_games={"g1", "g2"}, held_seats={("g1", 0), ("g1", 1), ("g2", 0)}, days=["2026-11-15"])


def ranked_trainer(tmp_path, monkeypatch, *extra):
    sets = {"rocks": fake_ranked_set(), "buggy_user": fake_ranked_set()}
    loads = []
    monkeypatch.setattr(train, "load_ranked", lambda *a, **k: loads.append(a) or sets)
    (tmp_path / "ranked").mkdir(parents=True, exist_ok=True)
    t = Trainer(small(tmp_path, "--ranked", str(tmp_path / "ranked"), *extra))
    t.loads = loads
    return t, sets


def record_calls(trainer, monkeypatch):
    calls = {}

    def fake_update(net, opt, trajs, cfg, device, **kw):
        calls.setdefault(next(p for p, n in trainer.nets.items() if n is net), []).append(kw)
        return dict(STATS)

    monkeypatch.setattr(train, "ppo_update", fake_update)
    return calls


def test_ranked_sets_go_to_each_trained_player_at_the_approved_strength(tmp_path, monkeypatch):
    t, sets = ranked_trainer(tmp_path, monkeypatch)
    calls = record_calls(t, monkeypatch)
    t.train_step([])
    for p in ("rocks", "buggy_user"):
        kw = calls[p][0]
        assert kw["ranked_copy"] is sets[p].copy and kw["ranked_value"] is sets[p].value
        assert kw["ranked_coef"] == 0.1 and kw["ranked_passes"] == 0.1 and kw["ranked_moves"] is True
    assert TrainConfig(run="x").ranked_coef == 0.1 and TrainConfig(run="x").ranked_passes == 0.1
    assert len(t.loads) == 1


def test_winner_guess_only_sends_the_results_at_the_same_strength_and_copies_no_moves(tmp_path, monkeypatch):
    t, sets = ranked_trainer(tmp_path, monkeypatch, "--ranked-value-only")
    calls = record_calls(t, monkeypatch)
    t.train_step([])
    for p in ("rocks", "buggy_user"):
        kw = calls[p][0]
        assert kw["ranked_moves"] is False and kw["ranked_value"] is sets[p].value
        assert kw["ranked_coef"] == 0.1 and kw["ranked_passes"] == 0.1
        assert t._ranked_pull(p)  # still a ranked pull: the tripwire keeps watching both
    assert t.ranked_from is not None


def test_no_ranked_pull_without_the_flag(tmp_path, monkeypatch):
    monkeypatch.setattr(train, "load_ranked", lambda *a, **k: pytest.fail("loaded without --ranked"))
    t = Trainer(small(tmp_path))
    calls = record_calls(t, monkeypatch)
    t.train_step([])
    assert t.ranked == {} and t.ranked_from is None
    for kws in calls.values():
        assert all(kw.get("ranked_coef", 0.0) == 0.0 and kw.get("ranked_copy") is None for kw in kws)


def test_a_frozen_player_gets_no_ranked_pull(tmp_path, monkeypatch):
    t, sets = ranked_trainer(tmp_path, monkeypatch, "--frozen", "rocks")
    calls = record_calls(t, monkeypatch)
    t.train_step([])
    assert "rocks" not in calls
    assert calls["buggy_user"][0]["ranked_copy"] is sets["buggy_user"].copy


def test_ranked_from_is_set_once_and_survives_resume_without_the_flag(tmp_path, monkeypatch):
    t, _ = ranked_trainer(tmp_path, monkeypatch)
    calls = record_calls(t, monkeypatch)
    t.update = 600
    t.train_step([])
    assert t.ranked_from == 600
    t.update = 605
    t.train_step([])
    assert t.ranked_from == 600
    t._checkpoint()
    monkeypatch.setattr(train, "load_ranked", lambda *a, **k: pytest.fail("loaded without --ranked"))
    again = Trainer(small(tmp_path, "--resume"))
    assert again.ranked_from == 600
    calls2 = record_calls(again, monkeypatch)
    again.train_step([])
    assert all(kw["ranked_coef"] == 0.0 for kws in calls2.values() for kw in kws)
    assert again.ranked_from == 600


def test_a_restore_to_before_ranked_training_clears_ranked_from(tmp_path):
    t = Trainer(small(tmp_path))
    for u in (5, 10):
        t.update = u
        t._checkpoint()
    t.ranked_from = 10
    t._checkpoint()
    again = Trainer(small(tmp_path, "--restore-to", "5"))
    assert again.ranked_from is None
    assert json.loads((tmp_path / "r" / "state.json").read_text())["ranked_from"] is None


def test_a_restore_to_the_update_ranked_began_clears_ranked_from(tmp_path):
    """@U holds the weights from before update U's step, so they never saw a ranked pull."""
    t = Trainer(small(tmp_path))
    for u in (5, 10):
        t.update = u
        t._checkpoint()
    t.ranked_from = 10
    t._checkpoint()
    assert Trainer(small(tmp_path, "--restore-to", "10")).ranked_from is None


def test_a_restore_after_ranked_began_keeps_ranked_from(tmp_path):
    t = Trainer(small(tmp_path))
    for u in (5, 10):
        t.update = u
        t._checkpoint()
    t.ranked_from = 5
    t._checkpoint()
    again = Trainer(small(tmp_path, "--restore-to", "10"))
    assert again.ranked_from == 5


def lookback_sureness(monkeypatch, snapshot, before=0.80):
    monkeypatch.setattr(train, "mean_top_prob", lambda net, encs, device="cpu": before if all(
        torch.equal(a, b) for a, b in zip(net.state_dict().values(), snapshot.state_dict().values())) else 0.0)


def test_the_tripwire_stops_the_run_when_copying_hurts_rocks(tmp_path, monkeypatch):
    from tests.test_ppo import _two_action_decision
    t, _ = ranked_trainer(tmp_path, monkeypatch)
    t.update = 10
    t.meta_choices = [_two_action_decision()] * 4
    t.meta_sureness = 0.60
    lookback_sureness(monkeypatch, t._frozen("rocks@0").net)
    row = {"improve_meta": ""}
    t._check_copying(row)
    assert t.exit_code == 6 and t.halt_reason.startswith("copying is hurting Rocks (ranked games): ")
    assert row["meta_sureness_lookback"] == 0.80


def test_the_buggy_tripwire_names_both_pulls(tmp_path, monkeypatch):
    from optcg_ai import imitation
    from tests.test_imitation import record_from_fixtures
    from tests.test_ppo import _two_action_decision
    imitation.HumanGameStore(tmp_path / "r" / "human_games").save(record_from_fixtures(human_seat=1))
    t, _ = ranked_trainer(tmp_path, monkeypatch)
    t.update = 10
    t.last_choices = [_two_action_decision()] * 4
    t.last_sureness = 0.60
    lookback_sureness(monkeypatch, t._frozen("buggy_user@0").net)
    t._check_copying({"improve_buggy": ""})
    assert t.exit_code == 6
    assert t.halt_reason.startswith("copying is hurting Buggy (his games and ranked games): ")


def test_the_buggy_tripwire_names_only_ranked_games_without_his(tmp_path, monkeypatch):
    from tests.test_ppo import _two_action_decision
    t, _ = ranked_trainer(tmp_path, monkeypatch)
    t.update = 10
    t.last_choices = [_two_action_decision()] * 4
    t.last_sureness = 0.60
    lookback_sureness(monkeypatch, t._frozen("buggy_user@0").net)
    t._check_copying({"improve_buggy": ""})
    assert t.halt_reason.startswith("copying is hurting Buggy (ranked games): ")


def test_rocks_has_no_tripwire_without_a_ranked_pull(tmp_path, monkeypatch):
    from tests.test_ppo import _two_action_decision
    t = Trainer(small(tmp_path))
    t.update = 10
    t.meta_choices = [_two_action_decision()] * 4
    t.meta_sureness = 0.60
    lookback_sureness(monkeypatch, t._frozen("rocks@0").net)
    t._check_copying({"improve_meta": 0.0})
    assert t.exit_code == 0


def test_rocks_low_eval_streak_survives_resume_and_restore_clears_it(tmp_path):
    t = Trainer(small(tmp_path))
    t.update = 10
    t._checkpoint()
    t.improve_meta_low = 1
    t._checkpoint()
    assert Trainer(small(tmp_path, "--resume")).improve_meta_low == 1
    assert Trainer(small(tmp_path, "--restore-to", "10")).improve_meta_low == 0


def test_train_step_measures_rocks_sureness_only_with_a_ranked_pull(tmp_path, monkeypatch):
    from tests.test_ppo import _batch, _two_action_decision
    t, _ = ranked_trainer(tmp_path, monkeypatch)
    trajs = _batch(t.nets["rocks"], _two_action_decision(), n=8)
    for tr in trajs:
        tr.player = "rocks"
    t.train_step(trajs)
    assert 0.5 <= t.meta_sureness <= 1.0 and t.meta_choices
    plain = Trainer(small(tmp_path / "plain"))
    plain.train_step(trajs)
    assert plain.meta_sureness is None


def test_ranked_stats_reach_the_metrics_row(tmp_path, monkeypatch):
    t, _ = ranked_trainer(tmp_path, monkeypatch)
    t.meta_sureness = 0.7
    for name in ("ranked_meta_pi", "ranked_meta_v", "ranked_buggy_pi", "ranked_buggy_v", "meta_sureness",
                 "meta_sureness_lookback"):
        assert name in train.METRIC_FIELDS
    row = {k: "" for k in train.METRIC_FIELDS}
    sstats = {k: 0 for k in ("decisions", "noops", "stalls", "aborts", "disconnects", "errors", "timeouts", "probe_fails")}
    ppo = {"rocks": {**STATS, "loss_ranked_pi": 1.5, "loss_ranked_v": 2.5},
           "buggy_user": {**STATS, "loss_ranked_pi": 3.5, "loss_ranked_v": 4.5}}
    t._fill_row(row, sstats, ppo, SimpleNamespace(add_scalar=lambda *a: None))
    assert (row["ranked_meta_pi"], row["ranked_meta_v"], row["ranked_buggy_pi"], row["ranked_buggy_v"]) == (1.5, 2.5, 3.5, 4.5)
    assert row["meta_sureness"] == 0.7


def test_an_empty_ranked_set_gives_no_pull_and_no_tripwire(tmp_path, monkeypatch):
    from optcg_ai.ranked_train import RankedSet
    from tests.test_ppo import _two_action_decision
    # Rocks has no ranked examples (Buggy does, so the run starts): Rocks gets no pull and no tripwire
    sets = {"rocks": RankedSet(), "buggy_user": fake_ranked_set()}
    monkeypatch.setattr(train, "load_ranked", lambda *a, **k: sets)
    (tmp_path / "ranked").mkdir()
    t = Trainer(small(tmp_path, "--ranked", str(tmp_path / "ranked")))
    calls = record_calls(t, monkeypatch)
    t.train_step([])
    assert all(kw["ranked_coef"] == 0.0 and kw["ranked_copy"] is None for kw in calls["rocks"])
    assert t.ranked_from == 0 and t.meta_sureness is None  # Buggy is pulled, Rocks is not
    t.update = 10
    t.last_choices = t.meta_choices = [_two_action_decision()] * 4
    t.last_sureness, t.meta_sureness = 0.80, 0.60  # Buggy is as sure as its look-back; Rocks, unpulled, is not watched
    lookback_sureness(monkeypatch, t._frozen("buggy_user@0").net)
    t._check_copying({})
    assert t.exit_code == 0


def test_a_zero_ranked_coef_or_a_frozen_player_is_not_a_ranked_pull(tmp_path, monkeypatch):
    t, _ = ranked_trainer(tmp_path, monkeypatch, "--ranked-coef", "0", "--frozen", "rocks")
    assert not t._ranked_pull("rocks") and not t._ranked_pull("buggy_user")
    t2, _ = ranked_trainer(tmp_path / "b", monkeypatch, "--frozen", "rocks")
    assert not t2._ranked_pull("rocks") and t2._ranked_pull("buggy_user")


def test_eval_records_the_held_back_measures(tmp_path, monkeypatch):
    t, _ = ranked_trainer(tmp_path, monkeypatch)
    row = {k: "" for k in train.METRIC_FIELDS}
    t._measure_ranked(row)
    for p in ("meta", "buggy"):
        for what in ("agree", "winner"):
            for part in ("held", "train"):
                assert isinstance(row[f"ranked_{p}_{what}_{part}"], float)
    assert all(n.training for n in t.nets.values())


def test_no_held_back_measures_without_ranked(tmp_path):
    t = Trainer(small(tmp_path))
    row = {k: "" for k in train.METRIC_FIELDS}
    t._measure_ranked(row)
    assert row["ranked_meta_agree_held"] == "" and row["ranked_buggy_winner_train"] == ""
