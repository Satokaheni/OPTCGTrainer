# Teach the Net the Search: Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** Fine-tune copies of rocks@600 on recorded look-ahead decisions, one control (A, the search's pick) and three on the search's shrunk scores (B10, B30, B90), and B0 (forced wins only; added by Zach 2026-12-06). Then measure the plain nets against the hunter and the regular Buggy net on fresh deals, against a bar fixed in advance.

**Architecture:**
- `optcg_ai/teach.py` turns each recorded Rocks decision into a stored example. Each example holds the encoding from Rocks's own view, rocks@600's logits and value, and the search's raw scores. Examples are written in shards.
- `optcg_ai/teach_train.py` builds a target for any β from those raw scores, fine-tunes a net, and reports held-out numbers.
- A rates script in the plan workspace pairs `engine_games` runs game by game and gives the verdict.

**Tech Stack:** Python 3, PyTorch (CPU), pytest, the existing `engine_games` CLI and Rust engine link.

**Spec:** `docs/superpowers/specs/2026-12-06-teach-the-net-design.md` (approved by Zach 2026-12-06)

## Global Constraints

- **Hidden information:** the AI never sees his hand, deck order or face-down life, including in training data. Examples are encoded only through `encode(build_view(m["state"], rocks_seat, tracker, seat_decks), actions, db)`, with the tracker fed every move's `log` in step order.
- **Before any training:**
  - Zach's explicit go.
  - The full suite `uv run --no-sync pytest -q` passes.
  - The sim suite `uv run --no-sync pytest -m sim -q` passes. Run `pgrep -f OPTCGSim` first, and message the Rust session `local_0042c944-7fd6-45eb-9f9d-baa5e140e1ab` before taking the sim and when freeing it.
- **Long runs:** any run over 30 minutes is reported to Zach first, with a reminder to keep the lid open and the charger plugged in.
- **Git:** no git commands in optcg-ai, no commits, no pushes. Review ranges come from the plan workspace's snapshots.
- **Python:** commands run from `python/` with `uv run --no-sync`. Never `uv sync`.
- **Seeds:** come from `optcg_ai.lookahead.guesses.SeedStream`.
- **Fixed nets:**
  - Start and baseline: `runs/rocks_v3/checkpoints/rocks@600.pt`.
  - Hunter: `runs/hunter_v2/checkpoints/buggy_user@150.pt`.
  - Regular Buggy: `runs/rocks_v3/checkpoints/buggy_user@600.pt`.
- **Read-only:**
  - `runs/lookahead/engine/`
  - `data/replays/ranked`
  - `~/Downloads/1.44a_Mac`, `~/Downloads/1.45a_Mac`, `~/Downloads/1.45b_Mac`
  - `~/Library/Application Support/com.Batsu.OPTCGSim`
  - Don't re-dump `data/cards_dump.jsonl`.
- **Where things are written:**
  - New code goes outside `optcg_ai/lookahead/`, and nothing in `lookahead/` changes.
  - Nothing is written under `runs/rocks_v3`, `runs/hunter_v2` or `runs/lookahead`. No existing output folder or file is reused.
- **Training runs** (all seed 1): `flat_hunter_main`, `flat_buggy_main`, `flat_hunter_sampled`, `flat_hunter_k8`, `flat_hunter_clock`, `tree_hunter_main`.
- **Held out:** deals 900–999, in every run. Deal = the game number in the record's file name.
- **Push strengths:** β ∈ {0, 10, 30, 90} (0 added by Zach 2026-12-06).
- **Nothing leaves the Mac.**

## Review Focus

1. **Padded action slots.** A batch mixes decisions with different numbers of offered moves. The padded logits are −inf and their target is 0, and the loss must stay finite there, not NaN. (Task 4, `test_kl_loss_is_finite_with_padded_actions`.)
2. **An index not in the offered list.** A candidate, pick, `lethal.forced` or `lethal.dropped` index that isn't in the offered list must skip that decision and count it under `skipped_unoffered`. It must not crash, and it must not build a target from the wrong move. (Task 2, `test_an_unoffered_candidate_skips_the_decision`.)
3. **The held-out flag.** It comes only from the deal number, in every run. A deal at 900 or above is held out, and nothing below 900 is. (Task 3, `test_heldout_is_by_deal_in_every_run`.)
4. **Protected outputs.** An output path that already exists, or that is inside `runs/rocks_v3`, `runs/hunter_v2` or `runs/lookahead`, is refused before any training step. (Task 4, `test_fine_tune_refuses_protected_or_existing_paths`.)
5. **Bad results files.** A results file with an error row, or with fewer games than its config asked for, makes the rates script refuse, not compute rates on what's left. (Task 5, the `--check` self-test.)

---

### Task 1: Target math

**Files:**
- Create: `python/optcg_ai/teach.py` (this task: the pure functions only)
- Test: `python/tests/test_teach.py`

**Interfaces:**
- Produces:
  - `decision_kind(la: dict) -> str`. Returns one of the following, checked in this order:
    - `"fallback"` if `la["fallback"]` is set;
    - `"one_move"` if `la["forced"]`;
    - `"forced_win"` if `la["lethal"]["forced"] is not None`;
    - `"scored"` if `la["candidates"]` is not empty;
    - otherwise `"none"`.
  - `shrunk(d: float, s: float) -> float`. It is `d·d²/(d²+s²)`, with these special cases:
    - 0 when `d == 0`;
    - `d` when `s == 0` and `d != 0`;
    - 0 when `s` is infinite.
  - `scores_target(logits0: Tensor[n], cand_idx: LongTensor[k], cand_d: Tensor[k], cand_s: Tensor[k], dropped: LongTensor[m], kind: str, pick: int, beta: float) -> Tensor[n]`. Probabilities over the n offered moves:
    - `forced_win`: one-hot on `pick`;
    - `scored`: `softmax(logits0 + β·shrunk shifts on cand_idx)`, with `dropped` set to 0 and the rest renormalised.
  - `pick_target(kind: str, pick: int) -> int`. Returns `pick`; it exists so A and B read their labels from one place.

- [ ] **Step 1: Write the failing tests**

```python
def test_shrunk_cases():
    assert shrunk(0.0, 0.0) == 0.0
    assert shrunk(0.05, 0.0) == 0.05
    assert shrunk(0.05, math.inf) == 0.0
    assert shrunk(0.05, 0.05) == pytest.approx(0.025)
    assert shrunk(-0.05, 0.05) == pytest.approx(-0.025)

def test_decision_kind_order():
    base = {"fallback": None, "forced": False, "lethal": {"forced": None, "dropped": []}, "candidates": []}
    assert decision_kind({**base, "fallback": "x", "forced": True}) == "fallback"
    assert decision_kind({**base, "forced": True}) == "one_move"
    assert decision_kind({**base, "lethal": {"forced": 2, "dropped": []}}) == "forced_win"
    assert decision_kind({**base, "candidates": [{"index": 0}]}) == "scored"
    assert decision_kind(base) == "none"

def test_no_shift_gives_the_nets_own_odds():
    z = torch.tensor([1.0, 0.0, -1.0])
    t = scores_target(z, torch.tensor([0, 1]), torch.tensor([0.0, 0.0]), torch.tensor([0.0, 0.01]),
                      torch.tensor([], dtype=torch.long), "scored", 0, 30.0)
    assert torch.allclose(t, torch.softmax(z, 0))

def test_a_better_scored_rival_is_shifted_by_beta_times_shrunk_diff():
    z = torch.zeros(3)
    t = scores_target(z, torch.tensor([0, 2]), torch.tensor([0.0, 0.05]), torch.tensor([0.0, 0.05]),
                      torch.tensor([], dtype=torch.long), "scored", 0, 30.0)
    assert torch.allclose(t, torch.softmax(torch.tensor([0.0, 0.0, 30 * 0.025]), 0))

def test_dropped_moves_get_zero_and_the_rest_renormalise():
    t = scores_target(torch.zeros(3), torch.tensor([0]), torch.tensor([0.0]), torch.tensor([0.0]),
                      torch.tensor([1]), "scored", 0, 30.0)
    assert t[1] == 0 and torch.allclose(t.sum(), torch.tensor(1.0)) and torch.allclose(t[0], t[2])

def test_forced_win_is_one_hot_on_the_pick():
    t = scores_target(torch.zeros(4), torch.tensor([], dtype=torch.long), torch.tensor([]), torch.tensor([]),
                      torch.tensor([], dtype=torch.long), "forced_win", 2, 30.0)
    assert t.tolist() == [0.0, 0.0, 1.0, 0.0]
```

- [ ] **Step 2: Run the tests and watch them fail**

Run: `uv run --no-sync pytest tests/test_teach.py -v`
Expected: FAIL with an import error (`optcg_ai.teach` has no `shrunk`).

- [ ] **Step 3: Implement the four functions in `python/optcg_ai/teach.py`**

`scores_target` takes β as an argument and never reads a module constant, so one store serves every β.

- [ ] **Step 4: Run the tests and watch them pass**

Run: `uv run --no-sync pytest tests/test_teach.py -v`
Expected: 6 passed.

---

### Task 2: Examples from one record, and the leak audit

**Files:**
- Modify: `python/optcg_ai/teach.py`
- Test: `python/tests/test_teach.py`

**Interfaces:**
- Consumes: Task 1's `decision_kind`.
- Produces:
  - `class NetPickMismatch(Exception)`. Its message names the run, the deal and the step.
  - `record_examples(path: Path, run: str, db: CardDB, decks: dict[str, Deck], net) -> tuple[list[dict], Counter]`. One example per `forced_win` or `scored` decision of the AI seat (`by == "ai"`; Rocks's seat is `1 - rec.human_seat`). Each example is a dict with:
    - `enc` (Encoded);
    - `logits0` (float tensor [n], rocks@600 over the offered moves);
    - `value0` (float);
    - `pick` (int, the offered index of `la["pick"]`, or of `lethal.forced` for `forced_win`);
    - `net_pick` (int, offered index);
    - `cand_idx` (long [k]), `cand_d` (float [k]) and `cand_s` (float [k]), from `candidates[].index`, `.diff` and `.se`;
    - `dropped` (long [m], from `lethal.dropped`);
    - `kind` (str);
    - `run` (str);
    - `deal` (int, from the file name `<deal>.json.gz`);
    - `heldout` (bool, `deal >= 900`).

    The Counter counts `one_move`, `forced_win`, `scored`, `fallback`, `none`, `skipped_unoffered` and `ties`.
  - `audit_record(path: Path, db: CardDB, decks: dict[str, Deck]) -> dict[str, int]`, returning `{"examples": n, "changed": c}`.

- [ ] **Step 1: Write the failing tests**

They read one real record, read-only: `REPO / "runs/lookahead/engine/flat_hunter_main/0.json.gz"`, with rocks@600 and the `rocks` and `buggy_user` decks, loaded as `engine_games._Runner` loads them. Count `want` with the same rules straight from the JSON (the AI's `forced_win` + `scored` decisions).

```python
def test_one_record_gives_one_example_per_scored_or_forced_win_decision(rec0, db, decks, rocks600):
    ex, counts = record_examples(rec0, "flat_hunter_main", db, decks, rocks600)
    assert len(ex) == want(rec0) and counts["skipped_unoffered"] == 0
    assert all(e["deal"] == 0 and e["heldout"] is False for e in ex)
    assert all(e["logits0"].shape[0] == e["enc"].act_kind.shape[0] for e in ex)

def test_the_net_pick_check_passes_on_the_real_record(rec0, db, decks, rocks600):
    ex, _ = record_examples(rec0, "flat_hunter_main", db, decks, rocks600)
    for e in ex:
        assert e["logits0"].argmax().item() == e["net_pick"] or \
               e["logits0"].max() - e["logits0"][e["net_pick"]] <= 1e-4

def test_a_doctored_net_pick_raises(tmp_path, rec0, db, decks, rocks600):
    # copy rec0 to tmp_path/0.json.gz, set the first scored decision's net_pick to another offered index whose
    # logit is more than 1e-4 below the max
    with pytest.raises(NetPickMismatch):
        record_examples(doctored, "flat_hunter_main", db, decks, rocks600)

def test_an_unoffered_candidate_skips_the_decision(tmp_path, rec0, db, decks, rocks600):
    # copy rec0, set one scored decision's first rival candidate index to len(m["actions"]) + 5
    ex, counts = record_examples(doctored, "flat_hunter_main", db, decks, rocks600)
    assert counts["skipped_unoffered"] == 1 and len(ex) == want(rec0) - 1

def test_the_leak_audit_finds_no_change(rec0, db, decks):
    assert audit_record(rec0, db, decks) == {"examples": want(rec0), "changed": 0}
```

- [ ] **Step 2: Run the tests and watch them fail**

Run: `uv run --no-sync pytest tests/test_teach.py -v -k "record or audit or doctored or unoffered"`
Expected: FAIL with an import error for `record_examples`.

- [ ] **Step 3: Implement `record_examples`, `NetPickMismatch` and `audit_record`**

- **Loading and walking the record:**
  - Load the record as `engine_games._row_from_record` does: `gzip` + `HumanGameRecord.from_json`.
  - Walk `sorted(rec.moves, key=step)`, feeding `tracker.feed(m["log"])` for every move before any skip.
  - Use `keep = offered(m["state"], m["actions"], cuts_for(seat_decks.values()))`.
- **Indices:** map the full-list indices to offered indices with `keep.index`. Any index not in `keep` means skip and count it under `skipped_unoffered`.
- **Logits and the net-pick check:**
  - Compute `logits0` and `value0` with one forward per decision (`net(collate([enc]))` under `torch.no_grad()`). The single-decision forward matched 623/623 in the probe, and a padded batch made one exact tie.
  - Strip the padding: keep the first n logits.
  - A real mismatch, where the net's pick is more than 1e-4 below the max logit, raises `NetPickMismatch`. A tie within 1e-4 counts under `ties`.
- **`audit_record`:** encode each example a second time from `ranked_examples._scrambled(m["state"], rocks_seat, tracker)` and compare with `ranked_examples._same`.

- [ ] **Step 4: Run the tests and watch them pass**

Run: `uv run --no-sync pytest tests/test_teach.py -v`
Expected: 11 passed.

---

### Task 3: The example store

**Files:**
- Modify: `python/optcg_ai/teach.py` (store and CLI)
- Test: `python/tests/test_teach.py`

**Interfaces:**
- Consumes: Task 2's `record_examples` and `audit_record`.
- Produces:
  - `RUNS: tuple[str, ...]`: the six training runs, in the order given in Global Constraints.
  - `build_store(runs_dir: Path, runs: Sequence[str], out: Path, db, decks, net, shard_games: int = 100) -> dict`. Writes:
    - `out/<run>/<first_deal:04d>.pt`, one shard per `shard_games` games, in `ranked_examples.save_examples` format (`tok_static` left out);
    - `out/counts.json`, with the Counter totals per run and in all, plus example counts for training and held-out.

    A shard that already exists is skipped (resume). It returns the counts dict.
  - `iter_store(out: Path, db, heldout: bool) -> Iterator[list[dict]]`. Yields each shard's examples, filtered on `heldout`, loaded with `ranked_examples.load_examples`.
  - `audit_store(runs_dir: Path, runs: Sequence[str], db, decks) -> dict[str, int]`. Sums `audit_record` over every game.
  - CLI:
    - `uv run --no-sync python -m optcg_ai.teach build --out DIR`
    - `uv run --no-sync python -m optcg_ai.teach audit`

    Both use `RUNS`, `runs/lookahead/engine` and rocks@600 as defaults.

- [ ] **Step 1: Write the failing tests**

They use a `tmp_path` runs dir holding two copied records: real `flat_hunter_main/0.json.gz`, saved as `fake_run/0.json.gz` and as `fake_run/905.json.gz`.

```python
def test_a_built_store_loads_back_with_equal_encodings(tmp_path, ...):
    counts = build_store(runs_dir, ["fake_run"], tmp_path / "store", db, decks, rocks600, shard_games=100)
    train = [e for s in iter_store(tmp_path / "store", db, heldout=False) for e in s]
    held = [e for s in iter_store(tmp_path / "store", db, heldout=True) for e in s]
    assert len(train) == len(held) == want(rec0)
    direct, _ = record_examples(runs_dir / "fake_run/0.json.gz", "fake_run", db, decks, rocks600)
    assert all(ranked_examples._same(a["enc"], b["enc"]) for a, b in zip(direct, train))
    assert json.loads((tmp_path / "store/counts.json").read_text())["all"]["scored"] == counts["all"]["scored"]

def test_heldout_is_by_deal_in_every_run(...):
    # deal 905 lands in shard 0900.pt and every one of its examples has heldout True; deal 0 has heldout False
    ...

def test_a_second_build_skips_existing_shards(tmp_path, ..., monkeypatch):
    # after one build, monkeypatch record_examples to raise; the second build returns without calling it
    ...
```

- [ ] **Step 2: Run the tests and watch them fail**

Run: `uv run --no-sync pytest tests/test_teach.py -v -k store`
Expected: FAIL with an import error for `build_store`.

- [ ] **Step 3: Implement `RUNS`, `build_store`, `iter_store`, `audit_store` and the CLI**

Shards go to a `.tmp` file first, then `os.replace`, as `save_examples` does.

- [ ] **Step 4: Run the tests and watch them pass**

Run: `uv run --no-sync pytest tests/test_teach.py -v`
Expected: 14 passed.

---

### Task 4: Losses and fine-tuning

**Files:**
- Create: `python/optcg_ai/teach_train.py`
- Test: `python/tests/test_teach_train.py`

**Interfaces:**
- Consumes:
  - Task 1's `scores_target`;
  - Task 3's `iter_store`;
  - `model.load`, `model.save` and `encode.collate`;
  - `SeedStream`.
- Produces:
  - `kl_loss(logits: Tensor[B, A], target: Tensor[B, A]) -> Tensor`. The mean over the batch of `Σ target·(log target − log_softmax(logits))`, counting only entries where `target > 0`.
  - `pick_loss(logits: Tensor[B, A], pick: LongTensor[B]) -> Tensor`.
  - `batch_targets(rows: list[dict], arm: str, beta: float | None, width: int) -> Tensor[B, width]`. For arm `"B"`, `scores_target` zero-padded to `width`. For arm `"A"`, one-hot on `pick`.
  - `@dataclass TrainConfig`, with fields:
    - `lr: float`, `batch: int`, `anchor_weight: float`;
    - `eval_every: int`, `patience: int`, `max_steps: int`;
    - `seed: int`, `device: str = "cpu"`.

    The builder picks the values. They're the same for every arm, and the chosen values go in the ledger.
  - `stop_step(curve: list[tuple[int, float]], patience: int) -> int | None`. The step with the lowest held-out loss, once `patience` evals have passed after it without a new low. Otherwise `None`.
  - `heldout_report(net, store: Path, db, arm: str, beta: float | None) -> dict`, with keys:
    - `loss` (the arm's own loss);
    - `kl_from_start` (mean `KL(π_rocks600 ‖ π_net)` over held-out decisions);
    - `agree_overruled`, `agree_forced_win_changed` and `agree_kept` (top-move agreement with `pick`);
    - `value_drift` (mean |value − value0|);
    - `n`.
  - `fine_tune(arm: str, beta: float | None, store: Path, out: Path, cfg: TrainConfig, steps: int | None) -> dict`:
    - Starts from rocks@600.
    - The loss is the arm's loss + `anchor_weight · MSE(value, value0)`.
    - Batches are drawn from the training shards (`heldout=False`). Peak memory stays under 2 GB, so not every shard is held at once.
    - With `steps=None` it runs until `stop_step` returns or `max_steps`, and saves the weights from the stop step. With `steps` given, it trains exactly that many steps and saves.
    - Writes `out` (`model.save` format) and `out.with_suffix(".json")`, containing the held-out curve, every `heldout_report` row, the final report, the steps and the config.
    - Returns that JSON dict.
  - CLI: `uv run --no-sync python -m optcg_ai.teach_train --arm {A,B} [--beta B] --store DIR --out PATH [--steps N]`.

- [ ] **Step 1: Write the failing tests**

```python
def test_kl_loss_is_zero_when_the_net_matches_the_target():
    logits = torch.tensor([[1.0, 0.0, -1.0]])
    assert kl_loss(logits, torch.softmax(logits, 1)).abs() < 1e-6

def test_kl_loss_is_finite_with_padded_actions():
    logits = torch.tensor([[1.0, 0.0, float("-inf")]])
    target = torch.tensor([[0.7, 0.3, 0.0]])
    assert torch.isfinite(kl_loss(logits, target))

def test_one_step_on_a_shifted_example_raises_that_moves_odds(tiny_store, db):
    # a store with one scored example whose rival has diff 0.2, se 0.01: after fine_tune(arm="B", beta=30, steps=1,
    # lr large enough to move), the rival's probability under the saved net is higher than under rocks@600
    ...

def test_stop_step_waits_for_patience():
    curve = [(100, 1.0), (200, 0.8), (300, 0.85), (400, 0.9)]
    assert stop_step(curve, patience=3) is None
    assert stop_step(curve + [(500, 0.95)], patience=3) == 200

def test_a_saved_net_loads_in_engine_games(tiny_store, db, tmp_path):
    fine_tune("A", None, tiny_store, tmp_path / "ck" / "rocks_A.pt", small_cfg, steps=2)
    assert engine_games.load_net(tmp_path / "ck" / "rocks_A.pt", db.size) is not None

def test_fine_tune_refuses_protected_or_existing_paths(tiny_store, tmp_path):
    for bad in (REPO / "runs/rocks_v3/checkpoints/x.pt", REPO / "runs/hunter_v2/x.pt", REPO / "runs/lookahead/x.pt"):
        with pytest.raises(ValueError):
            fine_tune("A", None, tiny_store, bad, small_cfg, steps=1)
    (tmp_path / "exists.pt").write_bytes(b"")
    with pytest.raises(ValueError):
        fine_tune("A", None, tiny_store, tmp_path / "exists.pt", small_cfg, steps=1)
```

`tiny_store` is a fixture: Task 3's `build_store` over one copied record. Training uses its deal-0 shard; for held-out it gets a second copy of the record named deal 905.

- [ ] **Step 2: Run the tests and watch them fail**

Run: `uv run --no-sync pytest tests/test_teach_train.py -v`
Expected: FAIL with an import error (`optcg_ai.teach_train`).

- [ ] **Step 3: Implement everything listed under Produces**

- Check the path before loading anything.
- Seed the batch sampling with `SeedStream(cfg.seed)`.

- [ ] **Step 4: Run the tests and watch them pass**

Run: `uv run --no-sync pytest tests/test_teach_train.py tests/test_teach.py -v`
Expected: all pass.

---

### Task 5: The rates script

**Files:**
- Create: `.superpowers/sdd/2026-12-06-teach-the-net/teach_rates.py`. It lives in the plan workspace, as `step2_rates.py` does; output goes to `teach_rates.log` beside it.

**Interfaces:**
- Produces:
  - `load(run_dir: Path, games: int) -> list[dict]`. Reads `results.jsonl` sorted by `game`. `config.json` doesn't record the game count, so the caller passes it: 1,000 for tuning, 4,000 for the test.
    - It refuses with `SystemExit` if the game numbers aren't exactly `range(games)`, or if any row's `reason` starts with `"error"`.
    - A row with `winner` None (the decision cap) counts as not a hunter win, and caps are counted and printed.
  - `check_pairing(runs: list[list[dict]]) -> None`. Asserts `a_seat` and `first` agree game by game.
  - `paired(x: list[bool], y: list[bool]) -> dict`, giving `n`, `both`, `only_x`, `only_y`, `diff = mean(x) − mean(y)`, `se = sqrt(b + c − (b − c)²/n)/n` and `z`.
  - Subcommands:
    - `tune`: the hunter's win rate against each of plain, A, B0, B10, B30 and B90 on seed 2, and β* (the lowest rate; within 1 SE, the smaller β).
    - `test BETA`: the rates and the paired tables for A against plain, B(β*) against plain, and B(β*) against A, for both opponents, plus the verdict on the bar.
    - `--check`: a self-test.
- The hunter "wins" a game when `winner != a_seat`. Rocks is always `--a`.

- [ ] **Step 1: Write the self-test, then run it before the script exists**

`--check` does three things:
- it recomputes step 2's tree-vs-flat pair from `runs/lookahead/engine/tree_hunter_main` and `flat_hunter_main` (1,000 games each, x = tree, y = flat), and asserts `both=5`, `only_x=15`, `only_y=25`, `se≈0.0063` and `z≈−1.58`;
- it asserts `load()` refuses a temp copy of a run with one row's `reason` set to `"error: X"`;
- it asserts `load()` refuses a copy with one row removed.

Run: `uv run --no-sync python ../.superpowers/sdd/2026-12-06-teach-the-net/teach_rates.py --check`
Expected: fails (the functions don't exist yet).

- [ ] **Step 2: Implement the script**

- [ ] **Step 3: Run the self-test**

Run the same command.
Expected: `check ok`.

---

### Task 6: Build and audit the store

**Files:** none new. This task runs Tasks 2–3 on all 4,100 games.

- [ ] **Step 1: Build**

Time the first run's first shard (100 games) and estimate the whole build and audit. If together they come to over 30 minutes, report to Zach first.

Run: `uv run --no-sync python -m optcg_ai.teach build --out ../runs/teach_v1/examples`
Expected: no `NetPickMismatch`. `counts.json` totals match the design's table:
- one_move 31,740;
- forced_win 27,478;
- scored 346,328;
- fallback 0;
- skipped_unoffered 0.

If any total differs, stop and find out why before going on.

- [ ] **Step 2: Audit**

Run: `uv run --no-sync python -m optcg_ai.teach audit`
Expected: `changed 0`. Any change is a leak: stop and bring it to Zach.

- [ ] **Step 3: Write a ledger line**

Record the counts, the held-out example count (deals 900–999 of the three 1,000-game runs), the store's size on disk, and the build's wall time.

---

### Task 7: The go for training (a stop)

- [ ] **Step 1: The full suite**

Run: `uv run --no-sync pytest -q`
Expected: all pass.

- [ ] **Step 2: The sim suite**

Run `pgrep -f OPTCGSim` first; it should print nothing. Message the Rust session that the sim is being taken. Then run `uv run --no-sync pytest -m sim -q`.
Expected: all pass. Message the Rust session that the sim is free.

- [ ] **Step 3: Measure the training cost**

Time 20 training steps at the chosen `TrainConfig`, and measure peak memory with `resource.getrusage`. The peak must be under 2 GB. Estimate:
- B30's run to its stop;
- the four runs at that many steps (three before B0 was added);
- the tuning runs (6 × 1,000 games, ~2 min each; 5 before B0);
- the test runs (6 × 4,000 games, ~8 min each).

- [ ] **Step 4: STOP and ask Zach for his go**

Send him the suite results, the counts, the time estimates and the reminder about the lid and charger. Training starts only on his explicit go. Record his words in the ledger.

---

### Task 8: Train the five nets

- [ ] **Step 1: B30 to its stop**

Run: `uv run --no-sync python -m optcg_ai.teach_train --arm B --beta 30 --store ../runs/teach_v1/examples --out ../runs/teach_v1/checkpoints/rocks_B30.pt --lr 3e-5` (lr 3e-5 is a ledger ruling after the first probe; every arm uses it)
Expected: it stops by `stop_step`, not at `max_steps`, and the JSON records `steps = S`. If it hits `max_steps`, stop and bring it to Zach.

- [ ] **Step 2: A, B0, B10 and B90 at S steps**

Run: `--arm A`, `--arm B --beta 0`, `--arm B --beta 10` and `--arm B --beta 90`, each with `--steps S`. Outputs go to `rocks_A.pt`, `rocks_B0.pt`, `rocks_B10.pt` and `rocks_B90.pt`.
Expected: five checkpoints and five JSON files (with B30's).

- [ ] **Step 3: Write the held-out table to the ledger**

For each net: loss, kl_from_start, the three agreement numbers and value_drift. B10, B30 and B90 should agree more with the search at overruled decisions than rocks@600 does (which is 0 by definition), with modest KL. B0 isn't expected to: its scored targets are the net's own odds.

---

### Task 9: Tuning runs (seed 2)

- [ ] **Step 1: Run six game sets against the hunter, 1,000 games each, from `python/`**

```
uv run --no-sync python -m optcg_ai.engine_games --a net:<CKPT>:rocks:greedy \
  --b net:~/Work/optcg-ai/runs/hunter_v2/checkpoints/buggy_user@150.pt:buggy_user \
  --games 1000 --seed 2 --procs 4 --out ../runs/teach_v1/engine/tune_<NAME>_hunter
```

`<CKPT>` and `<NAME>`: rocks@600 → `plain`, then `rocks_A.pt` → `A`, `rocks_B0.pt` → `B0`, `rocks_B10.pt` → `B10`, `rocks_B30.pt` → `B30`, `rocks_B90.pt` → `B90`. Use absolute paths.
Expected: 1,000 games each, 0 errors.

- [ ] **Step 2: Pick β***

Run: `uv run --no-sync python ../.superpowers/sdd/2026-12-06-teach-the-net/teach_rates.py tune`
Expected: the table and β*. Write a ledger line naming β* and the table behind it.

---

### Task 10: Test runs (seed 3), report and verdict

- [ ] **Step 1: STOP and report to Zach**

The six runs take about 50 minutes. Tell him, with the lid and charger reminder, and wait for his go.

- [ ] **Step 2: Run the six games sets, 4,000 games each, seed 3, `--procs 4`**

Each of plain rocks@600, `rocks_A.pt` and `rocks_B<β*>.pt` plays against the hunter and against `runs/rocks_v3/checkpoints/buggy_user@600.pt:buggy_user`. Output folders are `../runs/teach_v1/engine/test_<NAME>_<hunter|buggy>`.
Expected: 24,000 games, 0 errors.

- [ ] **Step 3: Verdict**

Run: `uv run --no-sync python ../.superpowers/sdd/2026-12-06-teach-the-net/teach_rates.py test <β*>`
Expected: the paired tables, and the verdict on both parts of the bar. The bar:
- the hunter must win less against B(β*) than against plain, by more than 2 paired SE;
- B(β*) must not be worse against buggy_user@600 by more than 2 paired SE.

- [ ] **Step 4: Write `runs/teach_v1/report.md`**

It has these sections:
1. data counts (from `counts.json`);
2. the held-out table;
3. the tuning table and β*;
4. the test tables;
5. the verdict;
6. files.

Add a ledger line with the verdict, and update the memory file `optcg-training-deferred.md` with the result.
