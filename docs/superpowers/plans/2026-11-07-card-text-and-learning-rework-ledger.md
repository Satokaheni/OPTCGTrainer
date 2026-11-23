# SDD ledger — plan: docs/superpowers/plans/2026-11-07-card-text-and-learning-rework.md

Spec: docs/superpowers/specs/2026-11-07-card-text-and-learning-rework-design.md (approved by Zach 2026-11-07, "Approve design"). Execution: Native (Zach: "Build it here").

Setup: Ruling: no worktree, no commits, no task-start/task-done scripts (they cut ranges from git commits) — Zach's standing rule "I don't have a git repo for it so we can stop worrying about committing code"; completion lines record the test command and result by hand — cost if wrong: no per-task diff ranges for the final reviewer, who reviews the files named in each task instead.

Baseline before Task 1: `cd python && uv run pytest -q` → 579 passed, 28 deselected.

## Pre-flight (shared interfaces)

| Producer → consumer | Produced | Consumed | Finding |
| --- | --- | --- | --- |
| T1 → T2 | card_text.jsonl keys id, name, category, types, attribute, effect, trigger | CardText(id, name, types, effect, trigger) | consistent; category/attribute unused by the reader |
| T2 → T3, T11 | CardText, load_card_text | cross_check(ct, defn); effect-text lookups | consistent |
| T2 → T6, T13 | TextTable(words, values, segments), load_text_table(db) | net.set_text(table) | consistent; the reader's mask is words != 0 (no mask field) |
| T4 → T5 | SeatView.effect_source, .effect_targets | battle-mark columns 10, 11 | consistent |
| T5 → T6 | F_TOK = 12, F_TOK_V1 = 8, encode_with_index | feat_proj widths; tests | consistent |
| T6 → T8, T10, T12, T13 | PolicyValueNet(**config) builds text buffers from config; model.load treats no `inputs` as 1 | play.py, train._frozen, measure_winrate, report | consistent: every loader must go through config (or model.load), never PolicyValueNet(n_cards) for a checkpoint |
| T7 → T9 | copying on = imitation_coef > 0 and human_examples | copy_tripwire(copying=...) | consistent |
| T8 → T10 | AI moves carry logp/value; record.ai_update | Session.after_game(record) (rocks param removed in T10) | T8 leaves after_game's signature; T10 changes it |
| T8 → T11 | tests/fixtures/human_games_v1/ | misplay regression tests | consistent |
| T10 → T12 | measure_winrate(a_ckpt, b_ckpt, a_deck, b_deck, games, workers) | record_games / report | consistent |
| T11 → T12 | count_misplays, alvida_checks, sureness | report sections | consistent |
| T3 → T12 | check_decks | report section 7 | consistent |

Task 1: complete (tests: `uv run pytest tests/test_cardtext_fetch.py` → 4 passed; real fetch: 63 series, 2,850 cards, 921 KB, 0 of 30 deck cards missing; 90 sim ids without official text, mostly OP18 and promos, plus "Don" and an empty id)
Task 2: Ruling: a double-quoted phrase in text ('a type including "Rocks Pirates"') also becomes a type word, like {Cross Guild} — the spec's intent is that types in text share the cards' type words, and the official text writes "type including" references in quotes — cost if wrong: one tokenizer rule.
Task 2: Ruling: CardDB gained an `ids` property (index order) so the text table can map rows to card ids — cost if wrong: none.
Task 2: Ruling: numbers are ASCII digits only; other digit-like characters (a circled ➁ in one card) are punctuation words — cost if wrong: one odd card's number reads as a symbol.
Task 2: complete (tests: `uv run pytest tests/test_cardtext.py tests/test_cards.py` → 11 passed; vocab 1,674 words, text length 112 words per card, nothing truncated)
Task 3: Ruling: power changes are compared too (the spec lists them; the plan named only draws and cost limits), and the sim fields read include OriginalCostOrLess, PassivePowerChange and "cost of A or B" ranges — the first deck run flagged ST25-002, P-084 and OP17-054 only because those fields weren't read — cost if wrong: a real mismatch hidden behind a field I now accept.
Task 3: complete (tests: `uv run pytest tests/test_textcheck.py` → 5 passed; check_decks on both decks: 0 mismatches across 30 cards)
Task 4: Ruling: effect targets also read the V3 target ids (aca.llTargetIDs), the previous step's targets (aca.lPrevTargets) and the engine's save queue (lgo_SaveQueue, added to Engine's checked fields) besides goMainTarget/lgoTargets/goSaveTarget — with only the plan's three fields no effect had a target in 8 random games, because V3 cards (every card in both decks) keep targets as ids — cost if wrong: a stale previous-step target marked as a current one.
Task 4: complete (tests: `uv run pytest tests/test_infofilter.py` → 328 passed; `uv run pytest -m sim tests/sim/test_effect_targets.py` → 1 passed after the rebuild, failing before it)
Task 5: Ruling: test_ppo's "centered <= before" half of test_one_won_game_without_centering_reinforces_every_move is dropped — it depended on the random init order, which the wider feat_proj changed, and it illustrates the per-game Rocks step that Task 10 removes; the test and `center_advantages` go entirely in Task 10 — cost if wrong: none (the uncentered path loses its only caller).
Task 5: complete (tests: `uv run pytest tests/test_encode.py` → 136 passed, incl. the 3 new ones that failed at import before; the first 8 columns match the frozen v1 features for all 65 fixtures; unit suite green)
Task 6: Ruling: PolicyValueNet's `inputs` defaults to 1, not 2 — every `PolicyValueNet(**config)` built from an old rocks_v1 config (no "inputs" key) then rebuilds the v1 network without each caller needing model.load; new runs pass inputs=2 (via `model.text_net(db, table)`) — cost if wrong: a new network created without inputs=2 silently reads no text (Task 13's test pins that new runs do).
Task 6: Ruling: TextTable gained `vocab_size` (the reader's embedding size travels with the table) — cost if wrong: none.
Task 6: Speed (CPU, 1 thread, d=128): before the cache, inputs=1 23.5 ms / 0.56 ms per forward at batch 64 / 1, inputs=2 35.8 ms / 12.6 ms — 22x slower for single decisions, over the plan's 2x line. Added the plan's inference cache: in eval mode under no_grad each card's text vector is read once and kept until train(), load_state_dict or set_text; training always reads afresh. After: inputs=2 23.5 ms / 0.59 ms (inputs=1 23.3 / 0.58). Tests: test_inference_reads_each_cards_text_only_once (RED→GREEN), test_inference_cache_gives_the_same_logits and test_cache_is_dropped_when_weights_change (guards).
Task 6: Ruling: test_text_changes_a_cards_vector erases Alvida's text with set_text (the supported path, which drops the cache) instead of writing the buffer directly — cost if wrong: none.
Task 6: complete (tests: `uv run pytest tests/test_model.py` → 12 passed; unit suite 606 passed)
Task 7: Ruling: test_imitation_term_pulls_the_policy_toward_his_choice now runs with self-play games that teach nothing (each result equals the value estimate) and imitation_passes=4, since copy-only steps no longer exist — it still proves the term pulls toward his move — cost if wrong: none.
Task 7: complete (tests: `uv run pytest tests/test_ppo.py tests/test_train.py` → 22 passed; the 4 new/changed ones failed first; unit suite green)
Task 8: complete (tests: `uv run pytest tests/test_imitation.py tests/test_train.py tests/test_play.py` → 42 passed; new: test_his_games_train_rocks_for_ten_updates_then_retire, test_old_records_without_rocks_probabilities_are_skipped, test_reencoded_rocks_decisions_match_what_rocks_saw (live play policy replay, saved logp = recomputed within 1e-5), test_rocks_trains_on_his_recent_games — all failed first)
Task 9: Ruling: the sureness measure lives in model.mean_top_prob (one helper for the tripwire, the play-session report and Task 11's `sureness`), and the eval-time check is Trainer._check_copying(row) so it can be tested without the sim — cost if wrong: none.
Task 9: Ruling: the streak of low improve_buggy evals resets to 0 on a normal eval (two *in a row*), and the best sureness is tracked even while copying is off — cost if wrong: a tripwire that fires on the first copying eval after a long uncopied stretch whose best was higher.
Task 9: complete (tests: `uv run pytest tests/test_selfplay.py tests/test_train.py` → 46 passed; new tripwire, resume, halt and metric tests failed first; unit suite green)
Task 10: Ruling: the post-batch work (rebuild the you bot, measure it and Buggy against Rocks, write you_admission.json and the report) is `play.finish_session(session, cfg)`, called by main, so the admission rule is testable without a window; a batch measured with --measure-games 0 writes admitted false (a rebuilt bot nobody checked never joins) — cost if wrong: none.
Task 10: Ruling: `Session.after_game` stamps record.ai_update (HumanSessionPolicy.end_game also sets it for direct use) — cost if wrong: none.
Task 10: Ruling: the plan's test_ai_moves_keep_probability_value_and_update is covered by Task 8's live-policy replay test (asserts ai_update and logp/value on every AI move) plus the play smoke test (logp on every AI move in real games); no separate unit test — cost if wrong: none.
Task 10: Ruling: `center_advantages` and its test are removed from PPO (Task 5's ruling): the one-game Rocks step was its only caller — cost if wrong: none.
Task 10: complete (tests: `uv run pytest tests/test_play.py tests/test_train.py tests/test_imitation.py` → 48 passed, the 11 new ones failed first; `uv run pytest -m sim tests/sim/test_play_smoke.py` → 2 passed; unit suite 623 passed)
Task 11: Ruling: boost_outside_battle counts only while a battle is in progress (attacker and defender set) — OP17-055's text has "during this battle" in its [Counter] part, and its [Main] Unblockable pick on Rocks's own turn was counted — cost if wrong: none.
Task 11: Ruling: the pinned Rocks count is 3 of 7 battle boosts, not the plan's 2 — the 2026-11-07 analysis looked only at Linlin; the same definition also finds Rocks's [Counter] OP17-055 +2000 given to Captain John while Zach's Alvida attacked the leader (game 1000005, turn 5), a real case of his misplay #4 — cost if wrong: none (the definition is unchanged, only the earlier count was partial).
Task 11: Ruling: misplays.py also carries `chance_on_his_alvida_picks(net, records, db, decks)` for the report's labelled trained-on Alvida number — cost if wrong: none.
Task 11: complete (tests: `uv run pytest tests/test_misplays.py` → 3 passed: Rocks 6/5 of 22 attaches, 9 of 36 attacks, 1 of 3 counters, 3 of 7 battle boosts; Zach 0 of 9, 1 of 52, 0 of 13; Alvida offered 16 taken 15, at discards 33 picked 1)
Task 12: Ruling: record_games keeps the recorded games in memory and writes only sim logs to `out_dir`, deleted afterwards (the plan had it record into out_dir) — disk stays bounded, nothing to clean up — cost if wrong: ~1.5 MB of memory per recorded game while the report runs.
Task 12: Ruling: the misplay table has six columns (new Rocks, new Buggy, old Rocks, old Buggy, Rocks vs Zach, Zach) so both sides of every game group are counted — cost if wrong: none.
Task 12: complete (tests: `uv run pytest tests/test_report.py` → 3 passed, failing at import first; `uv run pytest -m sim tests/sim/test_report_smoke.py` → 1 passed)
Task 13: Ruling: a run keeps its network version — Trainer builds the networks from the run's saved @latest config on --resume/--restore-to (so rocks_v1 still resumes as version 1) and new text-reading networks otherwise — cost if wrong: none.
Task 13: Seeded runs/rocks_v2 with copies of rocks_v1's 6 human games and play_record.json (nothing in rocks_v1 moved or deleted).
Task 13: complete (tests: `uv run pytest tests/test_train.py` → 21 passed, the new-run and max-games tests failing first; full suites: `uv run pytest` → 632 passed; `uv run pytest -m sim` → 28 passed, 2 skipped (the window tests))

## Final review

Final review: Opus 5.5 reviewer, fresh context, all created/changed files against spec, plan, Review Focus and rulings; 1 Critical, 2 Important, 12 Minor.
Final: fixed the inference text cache being dropped on every move (NetAgent._infer calls net.eval() before each batch, and PolicyValueNet.train() dropped the cache on any mode call) — the cache now drops only on entering training (train(True)), load_state_dict and set_text; test_playing_through_netagent_reads_each_cards_text_once RED→GREEN; through NetAgent a single move is now 0.63 ms (was ~12 ms; v1 net 0.68 ms); suite 638/638.
Final: fixed --restore-to wiping the tripwire baseline — the tripwire memory is initialised before restore/load, and a restore sets sureness_best to the best eval-row buggy_sureness up to the snapshot with the low-eval streak reset; test_restore_keeps_the_tripwire_baseline_up_to_the_restore_point RED→GREEN; suite 638/638.
Final: fixed an unmeasured you bot being admittable — measure_winrate returns None when no game finished (`_winrate`), and finish_session writes admitted false before the rebuilt bot replaces the old one, so an interrupted measurement can't let it in; the report's level verdict handles None; test_a_win_rate_over_no_finished_games_is_none and test_an_interrupted_measurement_leaves_the_new_you_bot_out RED→GREEN (test_a_measurement_where_no_game_finished_admits_nothing guards the None path); suite 638/638.
Final: fixed (re-graded Minor 9 → Important: a wrong number on the report row tied to Zach's Kyo example) removal detection matching "[On K.O.]" and "cannot be K.O.'d" — removal is now "K.O. up to/all/N", bottom of the owner's deck, or to the owner's hand; test_only_effects_that_remove_characters_count_as_removal RED→GREEN; suite 638/638.
Final: sim after fixes: test_play_smoke, test_report_smoke, test_train_smoke, test_effect_targets → 7 passed.
Final: minor (deferred): restoring to an update before a play session reuses that session's games with logp/value from a Rocks outside the restored lineage, and the restore log line about not re-applying them is now wrong.
Final: minor (deferred): README's tripwire restart guidance doesn't say where to restore to (--restore-to clean can pick the tripped checkpoint; --resume keeps the old best).
Final: minor (deferred): a restore keeps pre-restore games/hours, so --max-games/--max-hours also count discarded work.
Final: minor (deferred): the report holds recorded games in memory, ~2.8x their JSON size (1-3 GB for 200 games; this Mac has 16 GB).
Final: minor (deferred): his first-batch records predate effect targets, so battle-mark column 11 is always 0 on his 295 copied decisions.
Final: minor (deferred): the live-vs-replay logp test uses a version-1 net, so battle marks and text aren't covered by it.
Final: minor (deferred): the no-finished-games you-bot test only covers a fresh run (no existing bot, no broken games, no Ctrl-C).
Final: minor (deferred): chance_on_his_alvida_picks relies on saved records' moves already being in step order.
Final: minor (deferred): measure_winrate's log dir comes from a_ckpt (old-vs-old writes runs/rocks_v1/measure_logs), and ±95% uses requested rather than finished games.
Final: minor (deferred): scripts/play.sh's comment still says the AIs learn after each game; Session.halted is never set; resuming rocks_v1 appends 21-column rows under its 20-column metrics header.
Final: minor (deferred): train_step re-parses all human-game JSON every update (~9 MB now, ~10 MB more per session); the fetch has no retry; the report's "about 15 minutes" is optimistic for 800 games.

## Deferred minors, fixed on Zach's request ("fix the minors first", 2026-11-08)

Minors: fixed games against a discarded Rocks being reused after a restore — each run lineage has an id in state.json, a restore starts a new one, sessions stamp it on saved games (ai_lineage), and human_trajectories skips other lineages; the restore log line now says so; test_his_games_against_a_discarded_rocks_are_not_reused and test_a_restore_starts_a_new_lineage_and_sessions_stamp_it RED→GREEN.
Minors: fixed a restore keeping pre-restore games/hours — snapshots record games and hours, and a restore rewinds the counters (older snapshots fall back to state.json); test_a_restore_rewinds_the_game_and_hour_counters RED→GREEN.
Minors: fixed the report holding every recorded game in memory — finished games stream into a GameSummary (misplay counts, Alvida checks, encoded Buggy decisions) and are dropped; test_recorded_games_stream_out_instead_of_piling_up and test_a_game_summary_adds_up_like_counting_all_games_at_once RED→GREEN.
Minors: fixed the ±95% ranges using requested games and measurement logs landing in the first checkpoint's run (old-vs-old wrote into rocks_v1) — measure_winrate returns (rate, finished games) and logs to a temp folder (or the caller's), deleted unless a sim crashed; the admission file records finished counts per side; test_a_win_rate_over_no_finished_games_is_none (now (None, 0)/(0.5, 2)) and test_measurement_logs_are_kept_only_when_a_sim_crashed RED→GREEN.
Minors: fixed chance_on_his_alvida_picks depending on move order — it encodes each pick in step order itself; imitation_examples also feeds the tracker in step order; test_alvida_chance_does_not_depend_on_move_order RED→GREEN.
Minors: tightened coverage (passed at once, guards only): the live-vs-replay logp test now uses a text-reading network (battle marks and text covered); test_broken_games_leave_an_existing_you_bot_and_its_admission_alone covers an existing bot and admission with two broken games.
Minors: fixed an older metrics.csv getting wider rows under its old header — train.open_metrics rewrites the file with the current header first; test_an_older_metrics_file_gets_the_new_columns_before_rows_are_added RED→GREEN. Removed the never-set Session.halted; scripts/play.sh's comment and examples updated.
Minors: fixed saved games being re-parsed every update (HumanGameStore caches parsed files by mtime and size; the trainer keeps one store) — test_saved_games_are_read_once_until_they_change RED→GREEN; and the card fetch retries a page read twice before giving up — test_a_page_read_is_retried_before_giving_up RED→GREEN.
Minors: README: tripwire restart steps (rewind to the last eval before buggy_sureness fell, with --retry-unchanged and a lower --imitation-coef; not --restore-to clean or --resume), restores rewinding counters and starting a new lineage, the note that his first 6 games carry no effect-target marks (can't be reconstructed), and the report's run time (about 800 games, 20-25 minutes).
Minors: suites after the minor fixes: `uv run pytest` → 649 passed; `uv run pytest -m sim` → 28 passed, 2 skipped (the window tests).
