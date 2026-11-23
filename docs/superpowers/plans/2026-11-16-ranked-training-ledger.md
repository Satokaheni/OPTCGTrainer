# SDD ledger — plan: docs/superpowers/plans/2026-11-16-ranked-training.md

Spec: docs/superpowers/specs/2026-11-16-ranked-training-design.md (approved by Zach 2026-11-16, "Approved").
Execution: subagent-driven (Zach, 2026-11-17: "once I get back subagent driven").

## Setup rulings
- Ruling: no commits; BASE for task N = a file snapshot `snap-N/` (snap.sh N) of python/optcg_ai/*.py, python/tests/*.py,
  scripts/ and the daily task's SKILL.md; the review package = `diff -ruN` of that snapshot against the working tree (pkg.sh N)
  — Zach's rule "I don't have a git repo for it so we can stop worrying about committing code" (an old .git exists with
  milestone-1 commits but most work is uncommitted) — cost if wrong: a file outside those paths changed by a task would
  miss review; implementers are told to list every file they touch and the controller checks the list against the package.
- Ruling: Task 1 Step 6 (update the daily task's prompt) is done by the controller, since it needs the scheduled-tasks tool
  — the implementer may not have it — cost if wrong: none (one prompt edit, reviewed via the SKILL.md snapshot diff).
- Ruling: Task 7 (readiness check) is run by the controller, not an implementer: it is verification and needs the sim,
  the Rust-session message and the report to Zach — cost if wrong: none.

## Pre-flight scan
| Rows | Produces / consumes | Found |
|---|---|---|
| T1→T2 | `audit_ok(pt)` → `load_ranked` skips days that fail it | consistent |
| T2→T3 | `RankedSet.copy` (enc,label) / `.value` (enc,result) → `ppo_update(ranked_copy, ranked_value)` | consistent |
| T2,T3→T4 | `load_ranked`, `LEADERS`, new ppo kwargs → Trainer; T3 Step 4 turns test fakes to `**kw` before T4 adds tests | consistent |
| T2→T5 | `held_copy`, `held_copy_kind`, `held_value` → `measure` | consistent |
| T4→T5 | both add `METRIC_FIELDS` columns in train.py; sequential | consistent |
| T4,T5→T6 | `ranked_from` in state.json, `measure`, `load_ranked` → report | consistent |
| T1 self | tests build the store with `build(store, out_dir, DEFS, DB)` then `audit(..., out_dir)` | consistent |
| T2 self | mirror test needs a game id with known `held_back`; `_game()` ids are settable | consistent |
| T3 self | updates `test_update_reports_finite_stats` key set; adds 4 tests | consistent |
| T4 self | `ranked_from` = update number when the first ranked train_step runs (600 → 600); restore test | consistent |
| T5 self | `_measure_ranked(row)` named in its test | consistent |
| T6 self | baseline values Buggy [8,-2,6,-3,8,2], Rocks [6,0,5,4,0,8] recomputed from the 6 real reports | consistent |
| T7 self | controller-run (ruling above) | consistent |

## Progress
- Task 1 Step 6 (controller): daily task prompt updated via update_scheduled_task. Step 6 now runs
  `ranked_examples build && ranked_examples audit` after the merge and flags a non-zero "changed"; step 8 reports them.
  Also fixed step 4's stray " ." argument (made yesterday's `replays known` call fail once) and replaced "the site keeps
  several days of games" with the 2026-11-17 finding (the site lists only about the last 6 hours; alreadyStored 0 on a
  daily run is expected).
- Task 1: Ruling: the audit file's `examples` is the count the audit itself encoded from the day's games, and `audit_ok`
  requires the `.pt`'s row count to equal it (plus sha match and changed == 0) — the plan's test "rewrite the .pt with one
  row fewer, re-audit, then ok" contradicts the point of the check: a truncated or otherwise different .pt is not what
  the audit verified, so it must stay not ok even after a re-audit; it becomes ok again only after a rebuild plus audit.
  The implementer had recorded the .pt's own row count instead (making the count check only a second sha check) —
  cost if wrong: a correctly built day is never wrongly refused (build and audit walk the same games with the same
  code), so the only cost is a stricter check.
- Task 1: review Approved (spec ✅, 0 Critical/Important). Minor #1 (trailing " ." after commands in the daily prompt,
  the same hazard that broke 2026-11-16's `replays known`) fixed by the controller: every command in the prompt is now in
  backticks. Final: minor (deferred): audit_ok catches OSError/ValueError/KeyError/TypeError, not torch.load's
  UnpicklingError/RuntimeError (only reachable if an audit was written over an already-corrupt .pt).
  Final: minor (deferred): no explicit tests for "day with games but no .pt" and "missing audit file" (behaviour correct).
- Task 1: complete (snap-1 → working tree, review clean; suite 826 passed, 36 deselected)
- Data (controller, 11:30): 2026-11-16's collector finished after the Mac came back online; the collection session merged
  it as 2026-11-17.jsonl (store 836 games). build → 2026-11-17.pt 26,867 examples (260 games skipped for a never-named deck
  card, 1 OP18); audit → 49,978 examples, changed 0; audit_ok True for both days.
  Ruling: Task 7's expected counts double (about 2x the spec's 11,000 Rocks / 6,400 Buggy copy examples) — the spec's
  numbers were for one day — cost if wrong: none (a check value).
- Task 2: review Approved (spec ✅, 0 Critical/Important; reviewer verified real rows with a label and moves > 1 always
  have a valid label index and ≥ 2 actions).
  Final: minor (deferred): copy rule doesn't also require act_kind ≥ 2 (a synthetic row could reach CE with no logits; real data can't).
  Final: minor (deferred): players sharing a leader would collapse in by_leader; glob "2*.pt" date-prefix; empty game id
  hashes to one side; hand-written audit JSON duplicated in two tests; held_back stability assertion nearly vacuous.
- Task 2: complete (snap-2 → working tree, review clean; suite 832 passed, 36 deselected)
- Task 3: review Approved (spec ✅, 0 Critical/Important).
  Final: minor (deferred): k-count fallback to the value list (`len(ranked_copy or ranked_value)`) untested; no test pins
  "off = identical update and RNG" (holds by reading); key-tuple continuation alignment.
- Task 3: complete (snap-3 → working tree, review clean; suite 836 passed, 36 deselected)
- Task 4: Ruling: the Buggy tripwire prefix changes from "copying Zach is hurting Buggy: " to
  "copying is hurting Buggy (his games): " (and "... (his games and ranked games): " when both pulls are on); the old
  tests were updated to the new prefix — the plan's Interfaces block requires the prefix to name who and which pulls —
  cost if wrong: anything grepping the old text (only tests and README, both updated).
- Task 4: review Needs fixes — 3 Important: (1) empty ranked set still arms Buggy's tripwire / three disagreeing
  "pull on" checks (Review Focus 5 untested); (2) _restore keeps ranked_from when target == ranked_from; (3) Rocks halt
  text names Buggy, Buggy@N and improve_buggy (and a test pins it).
  Task 4: Ruling: restore clears ranked_from when target <= ranked_from (plan said "below") — checkpoint @U holds the
  weights from before step U's update, so restoring to ranked_from restores weights that never saw a ranked pull —
  cost if wrong: a report after restoring exactly to the start would lack its ranked section (correct, nothing ranked).
  Task 4: minor (deferred): README exit-6 text — next sentence ("Rewind ... with less copying", --imitation-coef 0.05) reads
  as the approved next step and names only buggy_sureness; should start "Once Zach has decided" and add the Rocks/ranked form.
  Task 4: minor (deferred): Rocks sureness sample includes his reused games' moves (Buggy's is self-play only); fair since
  the look-back uses the same decisions.
  Task 4: minor (deferred): second restore in the clear-ranked_from test proves nothing; `streak` var holds a reason
  string in test_selfplay; _tripwire uses getattr/setattr by name.
- Task 4: fix round 1/5 (3 addressed, 0 open — one _ranked_pull helper at all three sites + Review Focus 5 test;
  restore clears ranked_from at target <= it + boundary test; Rocks halt text names Rocks, Rocks@N, improve_meta;
  snap-4b → working tree). Re-review clean.
- Task 4: complete (snap-4 → working tree, 1 fix round; suite 853 passed, 36 deselected)
- Task 5: review Approved (spec ✅; reviewer checked no overlap with the threaded train_step — _evaluate runs after it).
  Task 5: minor (deferred): events.log line prints train agreement / winner rates unformatted; _ranked_kinds not
  initialised in __init__ (getattr default); mid-file imports in test_ranked_train; per-kind log/TB not directly tested.
- Task 5: complete (snap-5 → working tree, review clean; controller full-suite run 858 passed, 36 deselected)
- Task 6: review Needs fixes — 1 Important: the baseline test reads the real runs/rocks_v3/reports at test time
  (brief said copies in tmp_path); fails if runs/ is absent and silently changes if reports are pruned.
  Task 6: minor (deferred): load_ranked on a missing config.ranked dir raises (a "not measured" guard would match);
  live drifts unrounded vs baseline's rounded percentages; the verdict assertion is any(...) over all three verdicts
  (can't fail — test_report.py:279); a malformed old report is skipped with no note.
- Task 6: fix round 1/5 (1 addressed, 0 open — baseline test embeds the real report texts as literals in tmp_path;
  snap-6b → working tree). Re-review clean (literals match the real reports character for character).
- Task 6: complete (snap-6 → working tree, 1 fix round; suite 862 passed, 36 deselected)
- Ruling: run the final whole-plan review before Task 7's readiness checks — Task 7 is verification, so it should
  run on the code after the final fix wave — cost if wrong: none.
- Task 7 Step 3 (controller, dry load): load_ranked on data/replays/examples with the trainer's CardDB.from_dump — both
  days used ('2026-11-15', '2026-11-17'); rocks copy 24,454 / value 28,889 / held_copy 2,899 / held_value 3,479;
  buggy_user copy 13,334 / value 16,101 / held_copy 1,212 / held_value 1,460 (held ≈ 1/9–1/8 of training); 29.3 s,
  peak RSS 1.51 GB. Per update at ranked_passes 0.1: about 2,450 Rocks and 1,330 Buggy ranked moves (+ the same
  number of value examples), each move about once every 10 updates.

## Final review (Opus) — "With fixes"; 0 Critical, 3 Important
- Final: re-graded the README exit-6 minor to Important — a monitoring session could follow the relaunch command that
  follows "Zach decides", breaking his "don't lower the pull without me" rule; enters the fix wave.
- Fix wave: (1) --ranked with a missing folder / no audited day / no trained player with a set → SystemExit naming
  the folder and skipped days; (2) report verdict adds "below training alone's range (within noise)" for
  drift < min(baseline) and keeps "weaker" beyond the noise, with exact-verdict test assertions; (3) the report's
  held-back section shows held-back games and seats per player, winner-guess counts, and the new net's
  training-sample agreement and winner guess next to held-back ones; (4) README exit-6 text.
- Final: minor (deferred): a resume without --ranked saves config.ranked = None, so a later report says "not recorded"
  (store the folder next to ranked_from).
- Final: minor (deferred): audit doesn't tie the .pt to the code that built it (audit alone after an encoder fix would
  approve an old-code file); today's rebuild matched byte for byte.
- Final: minor (deferred): each .pt is read three times (hash, row count, load); 28 s startup for two days.
- Final: minor (deferred): memory grows about 260 MB per day of examples (tok_static is half of it); fine on 16 GB now.
- Final: minor (deferred): the eval measure blocks the event loop about 6 s (bridge waits 30 min, so harmless).
- Final: minor (deferred): the report measures held-back games after the win-rate games; an error there would lose them.
- Final: Ruling (declined: shared clip_grad_norm 0.5 across PPO and both pulls) — inherent to approach 1 that Zach
  approved; the tripwire watches the effect — cost if wrong: a slower self-play step, visible in the report.
- Final: Ruling (declined: build/train consistency of card DB, move cuts, tok_static over time) — step 2's audit plus
  the sha check cover a rebuilt day; an encoder change needs a rebuild + audit (README/daily task do both) — cost if
  wrong: the deferred "audit doesn't tie to code" minor above.
- Final: Ruling (declined: global random/torch RNG used from the training thread; tripwire-eval row not written;
  mean_top_prob without no_grad; improve_meta's smoothed window; daily re-encode of every day) — existing behaviour
  this plan didn't change — cost if wrong: none new.
- Final: Ruling (declined: pull 0.1, passes 0.1, 1-in-10 hold-back, concede = loss, copy everyone's moves) — Zach's
  approved settings — cost if wrong: his to change.
- Final fix wave: all 4 findings ADDRESSED (re-review, Opus). Fix report: 73 passed in the three files; full suite
  866 passed, 36 deselected.
- Final: parked — test_an_empty_ranked_set_gives_no_pull_and_no_tripwire no longer pins "no ranked tripwire for an
  empty set" (test_train.py:707 patches buggy_user@0's look-back; should patch rocks@0) — Ruling: real but not
  load-bearing: the code is correct (the re-reviewer forced _ranked_pull("rocks") True and only the rocks@0 version
  catches it; with the real code both pass), and no later work builds on it; the one-line fix is offered to Zach
  rather than a second fix wave — cost if wrong: a future regression arming a tripwire on an empty set would slip
  past this test (the run would halt with a wrong "copying is hurting Rocks" message, not train wrongly).
- Final: minor (deferred): refusal message says "no day files found" when days loaded but only a frozen player /
  an unknown leader had data; report wording "sample of games" (it samples decisions); measure runs the value pass
  twice (winner_rate + winner_count); unused third tuple element in report cols; README recovery forms use --run
  rocks_v2 and omit --sparring/--max-updates, and the Buggy form drops --ranked (all gated behind "Once Zach has
  decided"); report prints rounded noise while the verdict uses unrounded; report reloads the ranked folder from
  state.json (a moved folder gives an empty section).

## Task 7 (controller readiness check, on the final code)
- Step 1: full suite 866 passed, 36 deselected (fix-wave run, confirmed in its log).
- Step 2: pgrep empty; messaged the Rust session before and after; sim suite `uv run pytest -q -m sim` → 34 passed,
  2 skipped, 866 deselected in 19:48 (same as last time); sim closed after.
- Step 3: dry load (above): both audited days, rocks copy 24,454, buggy copy 13,334, held ≈ 1/9; 29 s, 1.5 GB peak.
- Step 4: one real ppo_update per player on rocks_v3@600, 2,000 one-step trajectories from training encodings, idle
  CPU: rocks plain 14.8 s → with ranked 39.3 s; buggy plain 16.1 s → 33.7 s; all stats finite; first ranked losses
  rocks CE 4.27 / value 0.99, buggy CE 3.52 / value 0.97. The ranked part costs a fixed ~25 s (Rocks) + ~18 s (Buggy)
  per update (its sample size doesn't depend on the update's game count), so an update gets ~45 s longer; at ~116 s
  of play per update today, expect 100 updates in ~4-4.5 h plus ~1 h for the report.
- Step 5: run commands (from the repo root, after Zach's go; check pgrep and message the Rust session first; lid open
  or charger in):
  `scripts/train.sh --run rocks_v3 --resume --max-updates 700 --sparring "$PWD/runs/hunter_v1/checkpoints/buggy_user@150.pt" --ranked "$PWD/data/replays/examples"`
  then `scripts/report.sh --run rocks_v3 --old rocks_v3@600`.
- Step 6: on an exit-6 halt with no bug, stop and bring it to Zach.
- Ruling: skip superpowers:finishing-a-development-branch's merge/PR menu — Zach's rule "I don't have a git repo for
  it so we can stop worrying about committing code" — cost if wrong: none (no branch exists).
- Ruling: keep this ledger at docs/superpowers/plans/2026-11-16-ranked-training-ledger.md before deleting the
  workspace — with no commits, git history can't be the record, and earlier plans keep their ledgers there — cost if
  wrong: none.
