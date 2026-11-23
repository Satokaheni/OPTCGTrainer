# Training on Ranked Games (step 3) Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** Each self-play update also gives Rocks and Buggy a small pull toward ranked players' moves, and trains them on
ranked results. Held-back ranked games and the fixed-opponent report show the effect.

**Architecture:**
- A new module, `ranked_train.py`, loads audited example files, splits off the held-back games, and measures agreement.
- `ppo_update` gets a second pull next to the existing pull toward his games.
- The Trainer wires the pull in, extends the copy tripwire to Rocks, and logs the held-back measures at each eval.
- The report gets a ranked section and a training-alone baseline taken from its own earlier reports.

**Tech Stack:** Python 3, PyTorch, pytest (`cd python && uv run pytest`).

**Spec:** `docs/superpowers/specs/2026-11-16-ranked-training-design.md`

## Global Constraints

- No git commits: the project has no repo ("I don't have a git repo for it"). There are no commit steps.
- Hidden information: the AI never sees his hand, deck order or face-down life. Never re-encode ranked boards. Use
  only the `enc` the step-2 build wrote, and only from days whose hidden-card audit came back clean.
- Read-only: `~/Downloads/1.44a_Mac`, `~/Downloads/1.45a_Mac`, `~/Library/Application Support/com.Batsu.OPTCGSim`,
  `data/replays/ranked`.
- Nothing leaves the Mac.
- Ranked training is opt-in (`--ranked DIR`). Without it, a run behaves exactly as today, and old checkpoints and
  runs load unchanged.
- Values: `ranked_coef` = 0.1. `ranked_passes` = 0.1, meaning a tenth of the copy set per update. The value term is
  `ranked_coef × vf_coef` (0.5). A game is held back when `int(sha256(game.encode()).hexdigest()[:8], 16) % 10 == 0`.
- Players and leaders: `rocks` → `OP17-039`, `buggy_user` → `OP09-042`.
- Every task's test command is the whole suite: `cd python && uv run pytest -q` (sim tests stay deselected, 823 pass
  today).
- The plan ends **before** the run. The run itself waits on Zach's go.

## Review Focus

1. A day's `.pt` rebuilt after its audit (the sha no longer matches) must be skipped with a log line, never trained
   on. Pinned in Task 2.
2. A mirror game (both seats Rocks) sends both seats to `rocks`, and both land on the same side of the split.
   Pinned in Task 2.
3. An example with no moves offered (`act_kind` empty) must stay out of the value set, because `collate` and the
   value pass would choke on it. Pinned in Task 2.
4. A run resumed without `--ranked` after a ranked stretch adds no pull, keeps `ranked_from` in state.json, and still
   reports the same stats keys (zeros). Pinned in Task 4.
5. A frozen player, or a player with an empty ranked set, gets no pull and no ranked tripwire. Pinned in Task 4.

---

### Task 1: Per-day audit files

**Files:**
- Modify: `python/optcg_ai/ranked_examples.py` (`audit`, `main`)
- Test: `python/tests/test_ranked_examples.py`

**Interfaces:**
- Produces:
  - `audit(store: Path, defs, db, out_dir: Path = OUT) -> dict` returns the totals as today. It also writes
    `<out_dir>/<day>.audit.json` = `{"sha": sha256 of <out_dir>/<day>.pt bytes, "examples": int, "changed": int}`
    for each day whose `.pt` exists.
  - `audit_ok(pt: Path) -> bool`: True only if the `.audit.json` next to `pt` exists, its `sha` matches `pt`'s bytes
    now, `changed == 0`, and `examples` equals the number of rows in `pt`.

- [ ] **Step 1: Write the failing tests**
  - `test_audit_writes_a_clean_file_per_day`: build the small `_game()` store into `tmp_path` (one day), then run
    `audit(store, DEFS, DB, out_dir)`. Assert that `<day>.audit.json` has `changed == 0`,
    `examples == len(load_examples(pt, DB))`, and the sha of `pt`, and that `audit_ok(pt)` is true.
  - `test_a_rebuilt_day_is_not_ok_until_audited_again`: after the audit, rewrite `pt` with one row fewer
    (`save_examples(rows[:-1], pt)`). Assert `not audit_ok(pt)`. Run `audit` again and assert `audit_ok(pt)`.
  - `test_a_day_whose_audit_found_a_change_is_not_ok`: write an audit file with `changed: 1` and the right sha and
    count. Assert `not audit_ok(pt)`.
- [ ] **Step 2: Run them.** `cd python && uv run pytest tests/test_ranked_examples.py -q`. Expected: the three fail
  (`audit` has no `out_dir`; `audit_ok` is not defined).
- [ ] **Step 3: Implement.** Total per day while walking `_games(store)`. Write each file atomically (tmp then
  `os.replace`). `main`'s `audit` subcommand gets `--out` (default `OUT`) and passes it.
- [ ] **Step 4: Run the whole suite.** Expected: all pass.
- [ ] **Step 5: Audit the real store.**
  `cd python && uv run python -m optcg_ai.ranked_examples audit`. Expected: `changed: 0`, and
  `data/replays/examples/2026-11-15.audit.json` exists with `examples: 23111`.
- [ ] **Step 6: Daily task.** Update the `collect-ranked-replays` scheduled task's prompt with
  `mcp__scheduled-tasks__update_scheduled_task`. Read its `SKILL.md` first and keep every other line. Add to step 6,
  after a successful merge: `cd ~/Work/optcg-ai/python && uv run python -m optcg_ai.ranked_examples build && uv run
  python -m optcg_ai.ranked_examples audit`. Add both outputs' `changed`, skipped counts and examples made to the
  step 8 report. Ledger the change.

### Task 2: Loading ranked sets for training

**Files:**
- Create: `python/optcg_ai/ranked_train.py`
- Test: `python/tests/test_ranked_train.py`

**Interfaces:**
- Consumes: `load_examples(path, db)`, `audit_ok(pt)` (Task 1). Example rows are dicts with `enc`, `label`
  (int or None), `result` (±1.0), `leader`, `kind`, `game`, `moves`.
- Produces:
  - `LEADERS = {"rocks": "OP17-039", "buggy_user": "OP09-042"}`
  - `held_back(game: str) -> bool`
  - `@dataclass RankedSet` with these fields:
    - `copy: list[tuple[Encoded, int]]`, `copy_kind: list[str]`
    - `value: list[tuple[Encoded, float]]`
    - `held_copy: list[tuple[Encoded, int]]`, `held_copy_kind: list[str]`
    - `held_value: list[tuple[Encoded, float]]`
    - `days: list[str]`
  - `load_ranked(examples_dir: Path, db: CardDB, players: dict[str, str] = LEADERS) -> dict[str, RankedSet]`. It has
    one key per player. It loads only `.pt` files with `audit_ok`, and logs each skipped day at WARNING.
  - Membership:
    - **copy:** `label is not None and moves > 1`;
    - **value:** `enc.act_kind.shape[0] >= 1`, any label;
    - held-back games go only to the `held_*` lists.

- [ ] **Step 1: Write the failing tests** in `tests/test_ranked_train.py`. Build tiny `.pt` files with
  `save_examples` and the small games from `tests/test_ranked_examples.py`, plus their audit files from Task 1's
  `audit`. Tests:
  - `test_held_back_is_one_game_in_ten_and_stable`: over `[f"g{i}" for i in range(2000)]`, the held-back share is
    between 0.08 and 0.12. The same id always gives the same answer.
  - `test_examples_go_to_the_player_whose_leader_they_have`: every `rocks` entry comes from `OP17-039` rows and every
    `buggy_user` entry from `OP09-042` rows.
  - `test_a_mirror_game_trains_one_player_from_both_seats_on_one_side_of_the_split`: build a Rocks-vs-Rocks game.
    Both seats' rows go to `rocks`, all in the training lists or all in the held lists (use a game id whose
    `held_back` is known).
  - `test_copy_needs_a_label_and_a_real_choice_and_value_needs_a_move`: hand-made rows covering label None,
    `moves == 1`, and an empty `act_kind`. Only the right ones land in `copy` and `value`.
  - `test_a_day_that_fails_its_audit_is_skipped` (Review Focus 1): rewrite the `.pt` after its audit. `load_ranked`
    returns empty sets, `days == []`, and a WARNING naming the day (`caplog`).
- [ ] **Step 2: Run them.** `cd python && uv run pytest tests/test_ranked_train.py -q`. Expected: fail, because
  `ranked_train` does not exist.
- [ ] **Step 3: Implement** `held_back`, `RankedSet` and `load_ranked`.
- [ ] **Step 4: Run the whole suite.** Expected: all pass.

### Task 3: The ranked pull inside `ppo_update`

**Files:**
- Modify: `python/optcg_ai/ppo.py` (`ppo_update`, new `_ranked_losses`)
- Test: `python/tests/test_ppo.py`

**Interfaces:**
- Consumes: the `copy` and `value` lists from `RankedSet` (Task 2).
- Produces:
  - `ppo_update(net, opt, trajs, cfg, device, imitation=None, imitation_coef=0.0, imitation_passes=1.0,
    ranked_copy: list | None = None, ranked_value: list | None = None, ranked_coef: float = 0.0,
    ranked_passes: float = 0.1) -> dict[str, float]`.
  - The returned keys are always the current six plus `"loss_ranked_pi"` and `"loss_ranked_v"` (0.0 when off).
- Behavior:
  - Per minibatch, `k = max(1, ceil(ranked_passes * len(ranked_copy) / minibatch_steps))` copy examples are sampled.
    The value set gets the same `k`.
  - The loss adds `ranked_coef × CE(copy sample)` and `ranked_coef × cfg.vf_coef × mean((value − result)²)` on the
    value sample.
  - With no trajectories, nothing changes, as today.

- [ ] **Step 1: Write the failing tests:**
  - `test_ranked_pull_shows_a_tenth_of_the_copy_set_per_update` (pattern of
    `test_copying_shows_his_decisions_about_once_per_update`): monkeypatch `_ranked_losses` to record `k`. With
    11,000 copy examples and `_batch(..., n=5000)`, `1100 <= sum(ks) <= 1100 + len(ks)`.
  - `test_ranked_pull_moves_the_policy_toward_the_ranked_move` (pattern of
    `test_imitation_term_pulls_the_policy_toward_his_choice`): neutral trajectories, `ranked_copy=[(enc, 1)] * 8`,
    `ranked_coef=1.0`, `ranked_passes=4.0`. After 25 updates, the chance on move 1 is above `before + 0.1`.
  - `test_ranked_value_moves_toward_the_result`: neutral trajectories, `ranked_value=[(enc, 1.0)] * 8`,
    `ranked_coef=1.0`, `ranked_passes=4.0`. After 25 updates, the value on `enc` is above `before + 0.1`.
  - `test_no_ranked_step_without_self_play_games`: `trajs=[]` with both lists. The weights are unchanged and both
    ranked losses are 0.0.
  - Update `test_update_reports_finite_stats`: its expected key set gains `loss_ranked_pi` and `loss_ranked_v`.
- [ ] **Step 2: Run them.** `cd python && uv run pytest tests/test_ppo.py -q`. Expected: the new tests fail (unknown
  keyword `ranked_copy`), and the updated key-set test fails.
- [ ] **Step 3: Implement.**
  - `_ranked_losses(net, copy, value, k, device) -> tuple[Tensor, Tensor]`. Each side does its own forward pass. An
    empty list gives a zero tensor.
  - Add the two terms inside the existing minibatch loop, beside `_bc_loss`.
- [ ] **Step 4: Run the whole suite.** Expected: the fakes in `tests/test_train.py` (`fake_update` with fixed
  keywords) now fail. Give them `**kw` and rerun. Expected: all pass. Ledger it as a ruling: the test change follows
  the new signature.

### Task 4: Trainer wiring and the Rocks tripwire

**Files:**
- Modify: `python/optcg_ai/train.py`, `python/optcg_ai/selfplay.py` (`copy_tripwire`)
- Test: `python/tests/test_train.py`, `python/tests/test_selfplay.py`

**Interfaces:**
- Consumes: `load_ranked` and `LEADERS` (Task 2), and the new `ppo_update` keywords (Task 3).
- Produces:
  - **Config:** `TrainConfig.ranked: str | None = None`, `ranked_coef: float = 0.1`, `ranked_passes: float = 0.1`.
    Flags `--ranked`, `--ranked-coef`, `--ranked-passes`.
  - **Trainer state:**
    - `Trainer.ranked: dict[str, RankedSet]`, empty without `--ranked`;
    - `Trainer.ranked_from: int | None`, the first update trained with a ranked pull, saved in and loaded from
      state.json;
    - `Trainer.meta_sureness`, `Trainer.meta_choices` and `Trainer.improve_meta_low`, which mirror the Buggy fields.
      `improve_meta_low` is saved in state.json.
  - **Tripwire:** `copy_tripwire(..., who: str = "Buggy", pulls: tuple[str, ...] = ("his games",))`. Its reason
    starts `f"copying is hurting {who} ({' and '.join(pulls)}): "`, and the logic is unchanged. Replace
    `COPY_TRIPWIRE` with a function `copy_tripwire_prefix(who, pulls) -> str`.
  - **Metrics:** new `METRIC_FIELDS` columns `ranked_meta_pi`, `ranked_meta_v`, `ranked_buggy_pi`, `ranked_buggy_v`,
    `meta_sureness`, `meta_sureness_lookback`.

- [ ] **Step 1: Write the failing tests** in `tests/test_train.py`. Give the `small(...)` trainer a ranked dir built
  as in Task 2.
  - `test_ranked_sets_go_to_each_trained_player_at_the_approved_strength`: fake `ppo_update`. Both players get their
    own `ranked_copy`/`ranked_value`, with `ranked_coef == 0.1` and `ranked_passes == 0.1`. Assert the defaults:
    `TrainConfig(run="x").ranked_coef == 0.1` and `.ranked_passes == 0.1`.
  - `test_no_ranked_pull_without_the_flag`: without `--ranked`, every call has `ranked_coef == 0.0` and
    `ranked_copy` None.
  - `test_a_frozen_player_gets_no_ranked_pull` (Review Focus 5): with `--frozen rocks`, `rocks` gets no
    `ppo_update` call and Buggy still gets its pull.
  - `test_ranked_from_is_set_once_and_survives_resume_without_the_flag` (Review Focus 4): the first `train_step` at
    update 600 sets `ranked_from = 600`. A later step keeps it. After `_checkpoint()` and a `--resume` without
    `--ranked`, `ranked_from == 600` and calls get `ranked_coef == 0.0`.
  - `test_a_restore_to_before_ranked_training_clears_ranked_from`: `ranked_from = 10`, then restore to 5 →
    `ranked_from is None`.
  - `test_the_tripwire_stops_the_run_when_copying_hurts_rocks`: ranked on, with Rocks's look-back 80% against now
    60% on the same decisions (as in `test_the_tripwire_stops_the_run_while_copying`). Exit code 6, with a reason
    starting `"copying is hurting Rocks (ranked games): "`.
  - `test_the_buggy_tripwire_names_both_pulls`: his games plus ranked on, same setup for Buggy. The reason starts
    `"copying is hurting Buggy (his games and ranked games): "`.
  - Update `test_the_tripwire_stops_the_run_while_copying` to expect
    `"copying is hurting Buggy (his games): "`. Ledger the ruling.
  - `test_rocks_has_no_tripwire_without_a_ranked_pull`: without `--ranked`, a Rocks sureness drop doesn't stop the
    run.
  - In `tests/test_selfplay.py`, `test_copy_tripwire_names_who_and_which_pulls`.
- [ ] **Step 2: Run them.** `cd python && uv run pytest tests/test_train.py tests/test_selfplay.py -q`. Expected: the
  new tests fail.
- [ ] **Step 3: Implement.**
  - In `__init__`, load `self.ranked` once after `self.db`. Log the counts per player and the days used.
  - `train_step` passes `ranked_copy`/`ranked_value`/`ranked_coef`/`ranked_passes` for each trained player whose set
    is non-empty. It sets `ranked_from` on the first such update, and measures Rocks's sureness like Buggy's when
    Rocks has a pull.
  - `_check_copying` runs the tripwire for Buggy when any pull is on for it (`pulls` lists which), and for Rocks
    only when a ranked pull is on. It uses `improve_meta` and `improve_meta_low`.
  - `_fill_row` fills the new columns from the stats.
  - `_restore` clears `ranked_from` when the target is below it.
- [ ] **Step 4: Run the whole suite.** Expected: all pass. Fix any test that builds the old prefix (search for
  `COPY_TRIPWIRE`).

### Task 5: Held-back measures at each eval

**Files:**
- Modify: `python/optcg_ai/ranked_train.py` (measure functions), `python/optcg_ai/train.py` (`_evaluate`)
- Test: `python/tests/test_ranked_train.py`, `python/tests/test_train.py`

**Interfaces:**
- Produces:
  - `agreement(net, copy: list[tuple[Encoded, int]], kinds: list[str], device="cpu", chunk: int = 256) ->
    dict[str, tuple[int, int]]` returns `{kind: (favourite == label count, n)}` plus an `"all"` key.
  - `winner_rate(net, value: list[tuple[Encoded, float]], device="cpu", chunk: int = 256) -> float | None` is the
    share of examples where `sign(value) == sign(result)` (value 0 counts as wrong), or None if empty.
  - `measure(net, s: RankedSet, rng: random.Random) -> dict` returns
    `{"held": {"agree": ..., "winner": ...}, "train": {"agree": ..., "winner": ...}}`. "train" uses a sample of the
    training lists the same size as the held lists, drawn with `rng`.
  - New `METRIC_FIELDS`: `ranked_meta_agree_held`, `ranked_meta_agree_train`, `ranked_meta_winner_held`,
    `ranked_meta_winner_train`, and the same four for `buggy`. These are the "all" rates. The per-kind rates go to
    TensorBoard as `ranked/<player>/agree_held/<kind>` and to one `events.log` line per player per eval.

- [ ] **Step 1: Write the failing tests:**
  - `test_agreement_counts_the_favourite_move_by_kind`: use a tiny net. Monkeypatch its forward to return fixed
    logits, then check the counts on 3 examples of two kinds.
  - `test_winner_rate_reads_the_value_sign`: fixed values (+0.3, −0.2, 0.0) against results (+1, +1, −1) give 1/3.
  - `test_training_sample_matches_the_held_back_size`: with `rng = random.Random(0)`, the "train" `"all"` n equals
    the "held" `"all"` n, and two calls with the same seed give the same result.
  - In `tests/test_train.py`, `test_eval_records_the_held_back_measures`: call the measuring helper the eval uses,
    `Trainer._measure_ranked(row)`, directly, and assert the eight columns are filled for a trainer with a ranked dir.
- [ ] **Step 2: Run them.** Expected: they fail.
- [ ] **Step 3: Implement.** `_measure_ranked(row)` runs on the training nets in eval mode and restores train mode
  after. It is called from `_evaluate` after the win-rate measures. Seed `rng` with `cfg.seed + update`.
- [ ] **Step 4: Run the whole suite.** Expected: all pass.

### Task 6: Report section and training-alone baseline

**Files:**
- Modify: `python/optcg_ai/report.py`
- Test: `python/tests/test_report.py`

**Interfaces:**
- Consumes: `load_ranked`, `measure` (Tasks 2 and 5), and state.json's `ranked_from` and `config.ranked`.
- Produces:
  - `drift_baseline(reports_dir: Path, run: str, before: int) -> list[tuple[int, int, int]]` returns one
    `(old_update, buggy_drift, rocks_drift)` per earlier report whose header reads `(<run> against <run>@N)` with
    `N < before`.
    - `buggy_drift = new Buggy against old Rocks − old Buggy against old Rocks`;
    - `rocks_drift = new Rocks against old Buggy − (100 − old Buggy against old Rocks)`;
    - all in whole percentage points, parsed from the three "New against old" lines.
  - `drift_verdict(drift: float, baseline: list[int], noise: float) -> str` returns:
    - `"gain beyond training alone"` if `drift > max(baseline) + noise`;
    - `"weaker than training alone"` if `drift < min(baseline) − noise`;
    - `"no clear change"` otherwise.

    Here `noise = 196 × sqrt(p1(1−p1)/n1 + p2(1−p2)/n2)`, in points.
  - The report gains:
    - a "## Ranked games (held back)" section, only when state.json has `ranked_from`. It holds a table of agreement
      by kind and the winner-guess rate, for new and old, on the held-back games;
    - a "## Against training alone" section, which lists the baseline drifts and each AI's drift and verdict.

- [ ] **Step 1: Write the failing tests:**
  - `test_drift_baseline_reads_the_runs_own_earlier_reports`: copy the six real header-plus-section texts into
    `tmp_path`, plus one `against rocks_v2@194` report (excluded) and one `against rocks_v3@600` (excluded with
    `before=600`). Expect Buggy `[8, -2, 6, -3, 8, 2]` and Rocks `[6, 0, 5, 4, 0, 8]` in update order.
  - `test_drift_verdict_needs_more_than_the_range_plus_noise`: baseline `[-3, 8]` with noise 6. Then 15 gives a gain,
    14 gives no clear change, −10 gives weaker, and −9 gives no clear change.
  - `test_report_has_the_ranked_sections_after_ranked_training` (pattern of `test_report_sections_and_verdict`):
    with `ranked_from` in state.json and a tiny ranked dir, both headings appear. Without it, neither does.
- [ ] **Step 2: Run them.** `cd python && uv run pytest tests/test_report.py -q`. Expected: they fail.
- [ ] **Step 3: Implement.** Measure the new and old Rocks and Buggy nets on their held-back sets with `measure`.
  `old` is the `--old` checkpoint, as today.
- [ ] **Step 4: Run the whole suite.** Expected: all pass.

### Task 7: Readiness check (stop before the run)

- [ ] **Step 1:** Full Python suite: `cd python && uv run pytest -q`. Expected: all pass (823 plus the new tests).
- [ ] **Step 2:** `pgrep -f OPTCGSim`. Expected: empty. Message the Rust session before using the sim, then run the
  sim suite: `cd python && uv run pytest -q -m sim`. Expected: same as last time (34 pass, 2 skipped).
- [ ] **Step 3:** Dry load. A scratchpad script calls `load_ranked(data/replays/examples, CardDB.from_dump(...))`
  and prints, per player, `days` and the length of each of the six lists. Expected:
  - every audited day is used;
  - copy counts close to the spec's (Rocks about 11,000, Buggy about 6,400);
  - each held list about a ninth of its training list.
- [ ] **Step 4:** Time one real update per player. Load `rocks_v3@600` on CPU and run one `ppo_update` with 2,000
  one-step trajectories built from that player's training encodings (the tests' `_batch` pattern) and its ranked
  lists. Expected: finite stats. Note the wall time in the ledger.
- [ ] **Step 5:** Write the run commands into the ledger. Then stop and report to Zach, reminding him the lid must
  stay open or the charger plugged in. The commands, from the repo root:
  - `scripts/train.sh --run rocks_v3 --resume --max-updates 700 --sparring "$PWD/runs/hunter_v1/checkpoints/buggy_user@150.pt" --ranked "$PWD/data/replays/examples"`
  - then `scripts/report.sh --run rocks_v3 --old rocks_v3@600`.
- [ ] **Step 6:** If the tripwire stops the run because the pull is too strong (no bug), stop and bring it to Zach.
  Don't relaunch with a lower pull without him.
