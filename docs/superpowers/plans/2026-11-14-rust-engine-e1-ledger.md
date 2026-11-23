# Rust engine E1 ledger

Plan: `2026-11-14-rust-engine-e1.md`. Decision trail: `2026-11-14-rust-engine-e1-decisions.tsv`. Only the lead writes this file.

Execution: pstack Feature playbook, with `pstack:poteto-agent` workers (sonnet high, or opus high for the hardest tasks) and a reviewer on a different model for each task. No git.

## Throughput checkpoint

- **Blocking first steps.** T2 makes the workspace, all five crates, every E1 dependency and Cargo.lock. Every Rust task waits on it. T3 then gates the rest of core.
- **Independent workstreams.**
  - Lane B runs T1 (`data/rules/`, `~/Work/optcg-recon/decompiled-1.45a/`, `engine/docs/`).
  - Lane C runs T10a (`bridge/BridgeArgs.cs`, `bridge/GameDriver.cs`, `python/optcg_ai/protocol.py`, `python/tests/test_protocol.py`, `engine/tools/`).
  - Both run alongside the core chain from the start.
  - Lane D runs T9 (`engine/crates/simfmt`) after T6, alongside T7, then T11 (`engine/crates/conform`) after T9, alongside T8.
- **Shared mutable state.**
  - Cargo.toml and Cargo.lock: written only in T2.
  - Cargo target dir: lane D uses `CARGO_TARGET_DIR=engine/target-lane-d`.
  - Ledger, decision trail, and the differences files after T1: only the lead writes them. Workers propose D-entries in their reports.
  - Core's public API: lane D only reads it.
  - The sim copy: busy with rocks_v3 training, so T10b (sim rebuild, sim test, recording) waits until `pgrep -f OPTCGSim` is empty.
- **Smallest safe decomposition.** One worker per task. The core chain T3 to T8 is serial because each task extends the core API the next one uses.

## Tasks

### T1. Reference material and the differences files
- **Worker** (sonnet high): PASS.
  - Comprehensive Rules v1.2.1 (last updated 8/28/2026), plus official Q&A for OP06, OP08, OP09, OP16, OP17, ST25 (the combined ST-23..28 file), ST33, EB05 and P, plus the rules Q&A. All are in `data/rules/` with `SOURCES.md`, extracted with pypdf.
  - 1.45a decompiled into `~/Work/optcg-recon/decompiled-1.45a/` (GameplayLogicScript.cs is 34,728 lines).
- **1.45a vs 1.44a.**
  - `CanUseV3ActionStep` gains `details.LeaderActive` and `details.NoAllyBasePowerXOrMore`.
  - `DoV3ActionStep` gains StartTopDeckFromDeckAndTrash, TrashAllLife, TakeAllLife and ActivateTriggerOfCard.
  - `TrashSelf` now requires `!acaAction.bFree` (1.45a:1155).
  - A hand-card branch was added to add-to-bottom-of-Life.
  - `CheckCardIsViableTargetV3`, `SetupPendingActionTargets`, `QueueUpV3ActionDetailed` and `CheckPendingActions` are identical.
- **D-entries:** D001, D002 and D003 are seeded as provisional.
- **Review** (opus high): ISSUES. Two were blocking:
  - the engine offering an illegal move was never called a failure
  - D003's excuse wasn't limited to a card, prompt, seat or the moved cards

  Five non-blocking citation fixes. All went to a fix worker.
- **Fix** (sonnet high): all 7 findings fixed. The lead checked the two blocking ones (`differences.md:20,71,107` and the four D003 limits). **T1 done.**

### T10a. Gap-free recordings, code part
- **Worker** (sonnet high): PASS.
  - Bridge flag `-optcgSendForced` in `BridgeArgs.cs` and `GameDriver.cs` (the multi-option send was refactored into `Ask`). `Decision.forced` defaults to `False`.
  - `engine/tools/record_sim_games.py` with 9 tests, and `python/tests/sim/test_send_forced.py` (not run yet; the sim is busy).
  - Python unit suite: 689 passed before, 690 after (exactly the new protocol test). Bridge builds with 0 warnings.
- **Open:** forced no-op picks may repeat in recordings. The review will decide whether to save `last_noop`.

### T2. Workspace and the card loader with coverage
- **Worker** (sonnet high): PASS.
  - All 5 crates and the workspace deps are in place.
  - Cards load in 0.2-0.4 s release and 2.3-3 s debug, using a parallel parse.
  - Rocks+Buggy use 103 settings.
  - 11 integration and 2 unit tests pass (the lead re-ran them).
  - Deviations: `real_db` reads `../../../data`, a `repo_path()` helper, a `targetOverrides.*` section, an `effect.Choices` marker, and `Section::take`.
- **Review** (opus high): ISSUES, 5 blocking:
  - `temp` (on OP09-048 and ST25-001's On Play) was wrongly treated as text.
  - `-1` was wrongly treated as a default (16 cards' cost -1).
  - `take` marked a field handled before checking it parsed.
  - Two tests read the shrinking `unsupported` list.
  - core, simfmt and conform lacked serde deps.
- **Non-blocking, also fixed:** `extraStrikeTypes` (on OP16-051 and ST25-003) goes into `CardDef.attributes: Vec<u8>`, the raw structs get `deny_unknown_fields`, `Section::child` is added, and the `test_db` doc is clarified.
- **Plan corrections:** `temp` is a setting, -1 isn't a default, and `attributes: Vec<u8>`.
- **Note for the Task 6 brief:** default values still carry meaning, and coverage can't see them. Examples are `FriendlyOnly: false` on 1,226 targets and `TargetCount: 0` on 717. Whoever types `Target` must implement those meanings.
- **Fix** (sonnet high): all 9 items done.
  - Rocks+Buggy total is now **104** (`action.temp` added).
  - Tests: 5 unit and 17 integration pass, and `cargo build --workspace --locked` passes (the lead re-ran both).
  - The reviewer's independent Python walker finds no escaped settings.
  - `blockNumberOverride` stays ignored: the reviewer found it only feeds the "Banned Block" deck-format check (`GameplayLogicScript.cs:7030`).
  - **Note for whichever task implements `temp`** (OP09-048 and ST25-001 On Play): `convert` needs an action-level `Section::new("action", ...)` to consume it.
  - **T2 done.**

### T3. Game state, random numbers, knowledge, views and seat copies
- **Worker** (opus high): PASS, 24 tests and 1 ignored.
  - Rng is pinned to published xoshiro256** values.
  - 5 deliberate breaks were all caught by the tests.
  - `size_of::<Game>()` is 424 B, about 2 KB of heap per copy. `full_copy` takes ~0.5-0.8 µs and `seat_copy` ~7 µs (release, noisy, machine under load).
  - Setup follows CR 5-2-1-2 to 5-2-1-7. Life is placed so the deck's top card ends at the bottom of Life (CR 5-2-1-7), which is done in Task 4.
- **Deviations:**
  - `Phase` exists now with only `Mulligan`.
  - `Game::rng()` is public, and the slot map is a uid-sorted `Vec`.
  - The view uses `CardIdx` and has no `shown`/`attacker`/`effect_*` fields yet.
  - `my_pool` is "my 51 cards minus the ones I know".
  - `move_card` resets rested, sick and silenced (CR 3-1-6).
- **Leak found, being fixed:** uids follow decklist order, so a seat copy that kept uids on slots revealed the real hidden cards.
  - The fix makes "a uid always holds its canonical card" an invariant.
  - `seat_copy` moves whole unknown cards between positions.
  - One `relabel` step rewrites position references.
- **For T7:** cards known by identity but not by position (CR 3-1-8) need their own re-deal.
- **For later (E3):** SeatView doesn't list known deck positions.
- **Review** (opus high): PASS, nothing blocking.
  - Flag-off is proven byte-identical by reading the diff: the same keys, the same order, `StateWriter.Write` before `TakeLog`, and the same counters.
  - The full unit suite is 690 passed.
- **Non-blocking items, sent to a fix worker:**
  - save `last_noop` per move (the previous pick changed nothing)
  - don't relaunch workers once the playlist is empty
  - offset sim seeds by the first new game id
  - cap `decisions + forced` at 4× MaxDecisions when the flag is on
  - the socket test uses the C# wire shape
- **Plan deviation:** recorded moves gain `last_noop`.
- **Fix** (sonnet high): all 5 items done, 25 tests pass. The lead re-ran them and read the `GameDriver.cs` diff. **T10a done.**
- **Still waiting on the sim (T10b):** `make_sim_copy.sh`, then `tests/sim/test_send_forced.py`, the full sim suite, and the recording.
- **Note:** if the run ends with games unaccounted, the recorder logs a warning and exits 0. Count the files after recording.
- **Leak fix** (opus high): done.
  - `Game.canon` holds each uid's canonical card. `seat_copy` moves whole unknown cards, and `relabel` destructures `Game` and `CardState` exhaustively, so a new field is a compile error.
  - **Second leak found and fixed:** the deal used `Rng::new(seed)`, the same stream as setup's shuffle. A copy seeded with the real game's seed re-dealt the real deck exactly (20 whole-hand matches). The deal now uses `seed ^ DEAL`, which gives 0 whole-hand matches, and per-position matches at chance (714 vs 742).
  - 25 tests pass, 1 ignored. 8 deliberate breaks were all caught.
  - `seat_copy` now takes ~7 µs median (6.3-9.9) and `full_copy` ~0.43 µs. `size_of::<Game>()` is 440 B.
- **Review** (sonnet high): running on a frozen snapshot (`scratchpad/t3-snapshot`) while T4 builds on the live tree.
- **Review** (sonnet high): PASS, 0 blocking.
  - 8 attacker probes found no path from real hidden cards into a copy or view. Examples: worlds differing only in hidden cards give field-identical copies, and per-place real-uid hits are at chance (9639 vs 9600).
  - 5 deliberate breaks were caught.
- **Routed:**
  - **To the running T4 worker:**
    - one constructor sets `canon`, decks and knowledge from zone kind
    - face-up life and open-zone moves set FULL knowledge
    - `describe` never names an unknown card
    - bots get only `SeatView`
  - **To T5:**
    - assert in `seat_copy` that no hidden card has identity known but position unknown, until T7 re-deals those
    - `#[ignore]` the slow cost-print test
    - `relabel` builds the new Vec directly
  - **To T12 and E3:** copy seeds must come from an RNG unrelated to the game seed. Never `game.rng`, never derived from the game seed: `seat_copy(P1, g ^ DEAL)` re-deals the real cards.
- **T3 done.**

### T4. Turn structure, main phase, events and "why not"
- **Worker** (sonnet high): PASS, 57 tests and 1 ignored (the lead re-ran them).
  - `Step` state machine: Mulligan{seat} | Main | DeploySwap{card} | Over.
  - One constructor, `Game::from_table`, sets canon, decks and knowledge from zone kind.
  - **CR sections implemented:**
    - setup and mulligan: 5-2-1-6..8
    - refresh: 6-2-3/4
    - draw: 6-3-1
    - DON!! phase: 6-4-1..3
    - playing cards: 6-5-3-1, 4-7-1
    - summoning sickness: 3-7-4/5
    - 5-Character limit and swap: 3-7-6-1-1
    - Stage replacement: 3-8-5
    - giving DON!!: 6-5-5
    - first-turn battle ban for turns 1 and 2: 6-5-6-1
    - end of turn: 6-6-1-4
    - deck-out: 1-2-2 and 9-2-1
    - concede: 1-2-3/4
  - `describe` never names a hidden card; checked over 20 random games.
  - The random-play seat-copy test runs 200 positions.
- **Deviations:**
  - deck-out is checked at rule processing after every `apply` (CR 1-2-2, over 9-1-2's "immediately")
  - `Outcome.winner` is `Option<Seat>`
  - `Phase::GameOver`
  - mulligan buttons use choice 1 and 2, the sim's indices
  - `Attack` is not offered until T5
- **Review** (opus high): running on `scratchpad/t4-snapshot`.
- **Review** (opus high): ISSUES, 1 blocking.
  - **Blocking:** the mulligan buttons must use `choice: -1` (the sim's `iChoiceInt`; all 96 recorded options).
  - **Rules:** correct against the CR text, and the sim agrees on the DON!! counts, the draw skip, the battle ban and the swap. A probe of 10,000 illegal actions left the game unchanged.
  - **Sent to the running T5 worker (same files):**
    - the blocking choice -1 fix
    - clear summoning sickness on both seats at end of turn
    - `Scenario` refreshes its cached decision
    - DON!! returns home on every way a card leaves the field
    - a test that the mulligan redraw really reshuffles
  - **D-entries written by the lead:**
    - D004: the sim places Life right after each player's own mulligan.
    - D005 (new kind `reading`, excuses nothing): deck-out is checked after each move, like the sim. Strict CR 9-1-2 would end mid-step.
    - D006: both decks empty at once; the sim makes seat 0 lose, the rules make both lose.
  - **Notes for T9 and T11:**
    - The engine's `turn` counts player turns; the sim's `turn` is the round (1,P0), (1,P1), (2,P0).
    - `from_table` is `pub(crate)`, so simfmt needs a public import API.
    - Concede is `Game::concede`, not an Action.
    - The sim's `shown` is `[]` at deploy-swap states.
  - **Note for T12:** raw events carry uids, so bots and logs get `describe` output only.
  - **Note for T6 and T7:** the swap trash fires no K.O. or leave-field triggers. Start-of-turn effects go before refresh. `DeploySwap` must learn where to resume for effect plays.

### T5. Battle
- **Worker** (sonnet high): PASS.
  - Tests: core 79 passed and 2 ignored; workspace 103 (the lead re-ran them).
  - **Random play:** 100 games ended within 1,500 decisions, with 2,471 attacks, 125 blocks, 111 counters and 41 triggers.
  - **Battle state** is four `Step` variants mapped by `Step::map_uids`.
  - **Typed fields:** `Proc.passive`, `Proc.trigger` and `Effect.blocker`. Task 6 must not re-add `trigger`.
  - **All five T4 review fixes are in:**
    - mulligan `choice: -1`
    - sickness cleared on both seats
    - Scenario refreshes its decision
    - DON!! returns home inside `move_card`
    - a reshuffle test
  - **T3 follow-ups are in:**
    - an assert in `seat_copy` that no hidden card is identity-known but position-unknown
    - the slow cost test is ignored
    - `relabel` builds the Vec directly
- **Sim prompt order** (1.45a): StartAttack 25219 → AttackTarget 9492 → BeforeBlocker only with effects pending (9285) → Blocker (SetBlocker 12692, NoBlocker 29166) → Counter (9855) → ResolveAttack_Internal 27706 (`att >= def + counter`) → DrawLifeForCurrent 26014 (Life to hand FIRST) → BeginTriggerPhase 27540.
- **Note for T9 and T11:** the bridge sets `bAutoNoBlock` and `bAutoNoTrigger` (GameDriver.cs:417-418), so the translator must auto-answer a lone `NoBlocker`.
- **Proposed D-entries** (numbered by the lead after review):
  - D007 `picked_no_effect`: Cancel while choosing an attack target. The sim offers it; CR 7-1-1-1 has no take-back.
  - D008 `rule_fix`: the sim moves the Life card to hand before the Trigger prompt (CR 10-1-5-1/3).
- **Review** (opus high): running on `scratchpad/t5-snapshot`.
- **Review** (opus high): ISSUES, 2 blocking.
  - **B1:** `LifeTrigger` dropped the attacker and defender (all 30 recorded `Life_ActivateTrigger` states have both).
  - **B2:** the attacker's seat copy at the Trigger prompt dealt a non-trigger card on top (178/200 copies).
  - **Sent to the running T6 worker:** both, plus:
    - BeforeBlocker is the DEFENDER's [On Your Opponent's Attack] window (14/14 recorded); [When Attacking] resolves in `Attack_WaitOnBlocker` (252 recorded)
    - the [Trigger] card stays in no area during its effect
    - blockers exclude the card being attacked
    - the owner's view shows the card under decision
    - the battle ends if a battler leaves the field
  - **Matches against the 24 games:** targets 353/353, blockers 83/83, counters 505/505, Trigger buttons 10/10, counter amounts 122/122, DON!! power 21,861 (the rest are effect buffs).
  - **Translator notes for T9:**
    - recorded `life` lists the bottom card first (106/106 hits took `life[-1]`)
    - a lone `NoBlocker` is auto-clicked (136 recorded jumps)
    - main-phase options are listed card by card (compare as multisets)
  - **D-entries written:** D007 Cancel at the target pick, D008 Life card in hand at the Trigger prompt, D009 a counter always helps the card being attacked (reading), D010 the Trigger card is in the trash during its effect.

### T6. Effect queue, triggers, step flow, targeting and prompts
- **Worker** (opus high): PASS. The workspace has 126 tests, up from 103 (the lead re-ran them). 5 deliberate breaks were caught.
- **Data shape.** `Game.effects` = `{pending, active, stack}` sits beside `Step`, which says where play resumes. `decide()` checks the active prompt first, then the order prompt, then the Step.
- **Typed fields:** Proc (15), Details (13), Target (22), and Effect `draw_cards`, `trash_card` and `choices`. Moved forward from T7: `deploy_character`, `send_to_hand` and `start_top_deck_from_trash`. Each default value's meaning is documented in the worker's report.
- **Sim behaviours adopted, with 1.45a line numbers:**
  - the queue (10519) and stack ordering (21207, 32507, 33450)
  - the step flow (15983, 636-648)
  - prompts (31826, 31699, 31681)
  - targets (4086, 30644)
  - attack windows (9190, 9244)
  - the Trigger (29109)
- **All T5 review fixes are in:** LifeTrigger keeps the battle; the attacker's copy deals a [Trigger] card; the Trigger card is in no area while it resolves; `SeatView.trigger`; the BeforeBlocker semantics; blockers exclude the target; the battle ends if a battler leaves.
- **Leak found and fixed by its own random play:** an effect play into a full field left the chosen card hidden.
- **Lead decision:** a When Attacking effect whose attacker left the field follows CR 8-1-3-1-3 and is dropped. D012.
- **D-entries written:** D011 (the order question lists effects that can't go first) and D012.
- **Review** (sonnet high): running on `scratchpad/t6-snapshot`.
- **Running in parallel:** T7 (opus, core effects) and T9 (sonnet, simfmt, `target-lane-d`; may add `core/src/import.rs` and one `lib.rs` line).
- **Review** (sonnet high): ISSUES, 1 blocking.
  - **B1:** a conditional passive Blocker was treated as unconditional, so OP06-054, OP11-057 and OP06-010 passed `check_deck` and always blocked.
  - **What matched:**
    - 1,074 recorded effect decisions, across all prompt shapes and phase labels
    - all 40 recorded order prompts
    - all 14 BeforeBlocker states
    - OP17-052's 10 decisions
    - 400 fuzz games, with no panic and no hidden-info leak
  - **Count:** 101 cards with effects pass `check_deck` today. All are Characters, and 33 of them are Blocker-only.
  - **Sent to the running T7 worker:**
    - the B1 safe fix: those proc fields stay unconsumed when passive, so the cards stay refused until T8's `passive_in_effect` evaluator
    - remove the deploy-swap victim from `picked`
    - queue On K.O. before the move
    - an owner guard on hand, trash and deploy targets
    - the `target_count: 0` doc
    - two test gaps (Trigger stack-1; On Play dropped after a bounce)
    - `new_game` becomes `pub(crate)`
- **Card backlog for later batches:** OP14-048 Shiryu's data lacks EnemyOnly; the card says "your opponent's Characters". It needs a `card_fix` when that batch comes.

### T9. The translator
- **Worker** (sonnet high): PASS, 30 tests and 1 ignored (the lead re-ran them on a snapshot). 13 deliberate breaks were caught.
- **Traps handled, each with a test:**
  - round-based `turn`
  - life and deck listed bottom-first
  - a lone `NoBlocker` auto-answered (126 of the 136 recorded jumps; the other 10 hit a Newgate prompt)
  - AI single options auto-played
  - `shown` empty at deploy swaps
  - D003 ordering picks dropped for the AI seat
  - `order_like_sim` (668/668 exact where the option sets match)
  - buttons use choice -1
  - concede is a method
  - V1/V2/V3 record versions, with a V1 fixture from the real Python
- **Results:**
  - 24/24 mulligans reach the recorded first main table.
  - 2,447 mid-game tables round-trip.
  - Recorded log lines match for deploy (211+2), attach (214+7) and draw (208), with 0 mismatches.
  - Reveal lines go through the real `reveals.py` with the same result.
- **Deviations:**
  - `resync_hidden` re-deals hand+deck+life (needed after a redraw). Call it only after a shuffle.
  - `log_lines` has a wildcard for unknown events, so T7's look and reveal events need mapping later.
  - There are no SEM/CHK or battle English lines.
- **Review** (opus high): running on `scratchpad/t9-snapshot`.

### T11. Replay runner
- Launched on sonnet high in lane D (`target-lane-d`).

### T7. Effect actions
- **Worker** (opus high): PASS.
  - Tests: 202 in the workspace, and core+cards 172 passed with 4 ignored on the snapshot (the lead ran them). 6 deliberate breaks were caught.
  - **`FLAG_ORDER`** comes from 1.45a `DoV3ActionStep`: StartTopDeck 695 → … → ForceOpponent 2609, a test-checked table.
  - **New state:**
    - `ActiveEffect.forced` (`bOpponentReaction`) and `ActiveEffect.arrange` (the D003 prompt)
    - per-place `power_this_turn`, `power_this_battle`, `cant_attack` and `unblockable`
    - `Game.cant_play_characters`
  - **CR 3-1-8 re-deal:** identity-known, position-unknown cards are shuffled among their own places; tested with OP06-058.
  - **Cards supported (18 of 30):**
    - Rocks: OP17-039, OP08-051, OP17-050, OP17-052, OP17-046, EB05-028, OP17-049, OP17-040, OP17-055, OP17-056
    - Buggy: OP09-042, OP09-056, OP09-057, OP06-058, OP16-051, OP16-056, EB05-021, OP09-051
  - **Left for T8 (12):** OP09-048, OP17-044, OP17-045, OP17-048, OP17-054, OP17-118, P-084, ST25-001, ST25-002, ST25-003, ST25-005, ST33-004.
  - **All T6 review fixes are in:**
    - B1: conditional passives stay refused
    - N1: the swap victim is removed from `picked`
    - N4: On K.O. is queued before the move
    - the owner guard and the target doc
    - 2 test gaps
    - `new_game` renamed to `new_game_unchecked`
  - No `card_fix` was needed: every supported card's data matches its text.
- **Proposed D-entries, pending review:**
  - amend D003 (OP17-050, the Pick/Finalize meanings, no Pick under 2 cards, the OP06-058 owner case)
  - a `rule_fix` for OP06-058 owner ordering
  - a `reading` for when "can't attack until the end of your opponent's next End Phase" clears (sim 23608)
- **Review** (sonnet high): running on `scratchpad/t7-snapshot`.

### T8. Passives, conditions, replacements and history
- Launched on opus high.
- **T9 review** (opus high): ISSUES, 4 blocking. None leaks a hidden card.
  - **B1:** the core never emits `Revealed` for Mr.3 and Cross Guild deck picks, so no reveal line is written (62 recorded). The test built its own events, which is why it passed.
  - **B2:** `action_choices` exported live rested/don/sick; the sim exports fresh copies (82/82 recorded).
  - **B3:** the ordering picks must be dropped for both seats in recorded games (62/62 human-seat Finalize decisions list it alone).
  - **B4:** `resync_hidden` could hide a wrong draw. It is replaced by `resync_after_redraw` and `resync_deck_order`.
- **Confirmed:** 7,124 tracker checks gave 0 differences, `effect`/`shown`/`attacker`/`defender` export exactly, and `correct_old_power` matches the Python.
- **Routed:**
  - To T8: B1 core (emit `Revealed`) and N2 (`Played.from`).
  - To T11, now simfmt's owner: B2, B3, B4, N1 (no false reveal line at a deploy swap), N7 (tighter tests), plus adapting to the B1 and N2 events.
- **Deferred to T13:**
  - N4: make `log.rs`'s Event match exhaustive, so a new core variant can't silently write nothing.
  - N3: a test that engine logs are never read with `trust_visibility_flags=True`.
- **T8 worker** (opus high): PASS.
  - Tests: core+cards 196 passed, 1 ignored (the lead re-ran them).
  - **Both decks pass `check_deck`.** `coverage_refuses_luffy` passes.
  - **Passive evaluator** `conditions_hold`, after sim `V3PassiveInEffect` 3108.
  - **Replacements:** Kyo and C&M, as `Save` entries in `Effects.saves`. The remover steps aside at stack-10, and the replacement goes in at stack-20.
  - **New state:** `Game.history` (`hand_trashed`, `cant_play_characters`) and `Event::Revealed` on deck picks (T9 B1).
  - **`Event::Played{from}`** (T9 N2).
  - **Random play:** 100 real games with no stand-ins, longest 481 decisions.
- **Proposed D-entries** (pending review):
  - +X cost applies only on the field (CR 2-2-4-1)
  - a replacement that can't be carried out isn't offered (CR 8-1-3-4-5, the OP17-045 Q&A)
  - a `reading` on the remover's controller
  - amend D002
- **Review** (sonnet high): running on `scratchpad/t8-snapshot`.

### T11. Replay runner
- **Worker** (sonnet high): PASS.
  - **Tests:** conform 70, simfmt 42.
  - **Matchers:** one per non-reading id (D001-D004, D006-D008, D010-D012), each with an excuse test and a near-miss test.
  - **Gaps** are filled in order: log, then auto, then breadth-first search (depth 6).
  - **Panics** are caught per game.
  - **Reveals:** the Rust port of `RevealTracker` matches the Python on all 24 games.
  - **All T9 review simfmt fixes are in:**
    - B2: fresh `action_choices`
    - B3: both seats drop ordering picks
    - B4: `resync_after_redraw` and `resync_deck_order`
    - N1, N2, N7
    - the Mr.3 reveal test now drives the real engine
- **Real run** (`engine/reports/conform-2026-11-14-0550`): 24/24 games fail early, with 186/209 decisions matched. D003 was excused 39 times and D004 24 times.
  - **First causes:**
    - 22 games: the `sick` flag lifetime (the sim keeps it until the owner's next turn).
    - 1 game: the Rocks leader's reveal writes no line.
  - **With `sick` ignored:** 433/434 decisions match. Then 23 games fail on the Rocks reveal and 1 on deck order.
- **Lead decision:** match the sim's sick lifetime, cleared at the start of the owner's turn. It is rules-equivalent, and it supersedes the T4 review's end-of-turn change.

### T13. Acceptance
- **Fix loop** (opus high): running on the 24 saved games.
- **T12** is held until the reviews finish, to keep the bench measurement quiet.
- **T7 review** (sonnet high): PASS, 0 blocking.
  - All 18 supported cards match their text and the recordings. Example counts: OP17-039 83/85 (the 2 mismatches were Task 8 passives), OP17-049 24/24, OP09-056 32/32.
  - `FLAG_ORDER` lines are all correct.
  - A 600-game fuzz (69,336 decisions) found no leak.
  - 617 cards in the whole dump pass `check_deck`, and none uses a partly-implemented field.
  - **D-entry changes (the lead wrote them):**
    - D003 amended: OP06-058 out (the sim has no ordering step for it), OP17-050 in (top or bottom).
    - D013 `rule_fix`: OP06-058's owner orders the cards (CR 3-1-7, the OP06 Q&A).
    - D014 `reading`: when the can't-attack lock clears.
    - D015 `rule_fix`: the sim keeps `sick` on cards that left the field; it is compared on the field only.
  - **Sent to the fix loop:**
    - update the D003 matcher and add D013/D015 matchers
    - a test that the unblockable mark clears at end of turn
    - the `flag_order_matches_sim` test skips when the decompiled file is missing

### T10b. Sim steps
- **Handover:** the main session handed over the sim (rocks_v3 300→400 and its report finished, exit 0).
- **Checks before the rebuild:** `pgrep -f OPTCGSim` was empty. The script's card-dump copy (from the spike) is byte-identical to `data/cards_dump.jsonl`, so the engine's card data is unchanged.
- **Rebuild:** `scripts/make_sim_copy.sh` took 7.9 s. The upload senders are still no-ops.
- **`tests/sim/test_send_forced.py`:** 2/2 passed.
- **Running in the background:**
  1. the full sim suite
  2. a diff of the fixtures against a backup (`scratchpad/fixtures-backup`)
  3. the python unit suite
  4. `record_sim_games.py --games 1000`

  The log is `scratchpad/sim_steps.log`.
- **T8 review** (sonnet high): ISSUES, 1 blocking. The blocking item was a proposed D-entry that was false.
  - **Rejected entry:** the sim also gates "+X cost" passives to the field (`V3PassiveInEffect` 3465-3468).
  - **What held:** the evaluator matches the sim field by field, the replacement flow and its hidden information are sound, and a patched replay matched 3,348/3,351 decisions.
  - **D-entries written by the lead:**
    - D016 `offered_not_allowed`: Kyo's replacement offered with fewer than 2 hand cards (CR 8-1-3-4-5, Q&A OP17.txt:112-115).
    - D017 `reading`: the remover is the controller of the removing effect.
    - D018 `offered_not_allowed`: a second replacement for a removal already replaced (code reading only).
    - A D002 note: Shiki's no-target case is reachable.
  - **Important gap:** 383 non-deck cards with effects pass `check_deck` without being checked against their text, and OP07-042, OP14-048 and P-067 play wrongly. The spec requires a text check, so a text-verified allow-list (`engine/crates/cards/verified.txt`, the 30 deck cards for E1) was sent to the fix loop.

### T13 fix loop, round results
| Round | Report | Clean | Decisions matched | Top causes |
|---|---|---|---|---|
| 0 | conform-2026-11-14-0550 | 0/24 | 186/209 | `sick` lifetime 22, Rocks reveal 1 |
| 1 | r1 | 0/24 | 433/434 | reveals 23, deck order 1 |
| 2 | r2 | 21/24 | 3348/3351 | deck order 2, battle power at the Trigger 1 |
| 3 | r3 | 23/24 | 3502/3503 | battle power at the Trigger 1 |
| 4 | conform-2026-11-14-0623 | **24/24** | **3562/3562** | none |

- Round 4 was run with the battle-boost entry in a scratch copy of the docs.
- **Excused counts:** D003 90, D004 24, D008 10, D010 20, D013 14, D015 1723, and the battle boost 3.
- **Fixes:**
  - the sick lifetime is cleared at the owner's turn start (test `summoning_sickness_ends_at_its_owners_next_turn`)
  - the Rocks top-deck reveal line is written when the reveal happens
  - the replay kept losing the D003 ordering record during log gap fills (the root cause of games 1000012 and 1000023)
  - deck-bottom placements emit deck-to-deck moves, as the sim's RZ1 records do
  - the report wording
- **D019 (lead):** the battle-boost entry, renumbered from the worker's D016. Per CR 7-1-5-3/4, "during this battle" boosts last through the Trigger; the sim resets them at 27726.
- **Workspace:** 323 tests passed, clippy clean, `engine/` is 2.4 GB.
- **Pending:** the worker is renaming its matcher to D019, adding the D016/D018 matchers, and building the text-verified allow-list. Then a final rerun against the real docs.
- **Final saved-game run** (fix loop round 5, against the real docs, re-run by the lead): **24/24 clean, 3562/3562 decisions, exit 0** (`engine/reports/conform-lead-check.md`).
  - Excuse counts: D003 90, D004 24, D008 10, D010 20, D013 14, D015 1723, D019 3.
  - The workspace has 333 tests (the lead re-ran them).
  - **Added in this round:**
    - `crates/cards/verified.txt` holds the 30 deck cards. `check_deck` refuses any other card with effects as "not text-checked"; synthetic `test_db` cards count as checked.
    - D016/D018 matchers are in, as `Site::RecordedOnly`.
    - D019 matcher.
    - test gaps closed
    - `can_carry_out` now checks targets even when the step is optional

### T10b. Sim steps, finished
- **Sim suite:** 33 passed, 2 skipped (the earlier 31 plus the 2 new). The python unit suite is 690 passed, unchanged.
- **Fixtures:** the re-recorded `python/tests/fixtures/decisions/*.json` differ only in the random `RZ1|META` game id; the states and actions are identical.
- **Recording:** 1,000 games, 0 aborted, 62 MB in `engine/recordings/`.
  - Games 1-500 are random vs random; the rest are rocks_v3@latest vs buggy_user@latest.
  - It took 06:11-06:40.
- **Handback:** the main session was told the sim is free.

### Next, running in parallel
- the fix loop on the 1,000 recorded games (opus)
- T12, the bot, saved games, bench and CLI (sonnet); the bench is preliminary while the machine is loaded

### T12. Random bot, saved games, bench and the CLI
- **Worker** (sonnet high): PASS. The workspace has 353 tests, and 7 deliberate breaks were caught.
- **New code:**
  - `RandomBot` sees only `view(actor)` plus the options.
  - `SavedGame` replays exactly: zones, cards, DON!!, views, decision and `Rng` state all match.
  - `optcg bots|bench|coverage|replay`.
- **`optcg bots --games 10000`:** 16.0 s, 625 games/s on one core, 0 hangs and 0 panics, longest game 545 decisions, average 251. 9,862 games ended by life-out and 138 by deck-out.
- **Bench, PRELIMINARY** (load about 9 on 8 cores; `engine/reports/bench-2026-11-14-0658.md`):

  | Measure | Median |
  |---|---|
  | steps/s | 375,537 |
  | full_copy/s | 1,257,371 |
  | seat_copy/s | 146,152 (about 6.8 µs each) |
  | view/s | 316,063 |

  - **Limiter:** allocation for copies, zone scans for steps.
  - **Posted** to the shared notes (`rust-engine-speed.md`) for the main session.
- **Coverage for Luffy:** 1 of 17 cards playable. The rest are missing settings or not text-checked.
- **Review:** folded into the final whole-E1 review.

### T13. Recorded-games fix loop
- **Worker** (opus high): PASS against the real docs plus its proposed D020-D022.
  - **Rounds:**
    - r0: 596/1000 clean
    - r1: 939/1000
    - r2/r3: 974 clean, 26 `left_rules`, 0 unexplained
  - **Fixes:**
    - The non-turn player now clicks even their only waiting effect (sim `CreateActionChoices` 32507).
    - Effect targets include the save queue (bridge `StateWriter.Effect`).
    - The translator writes the sim's in-place field records (`ReplaySync_FlushFieldState` 34239) via `LogMemory`/`log_lines_tracked`.
    - The [Trigger] card's log records follow the sim's moves.
    - Removals after a declined replacement happen last-queued first (sim `ResolvePending*` 13604-13740).
- **Lead accepted:**
  - D020 `left_rules`: a second replacement carried out (26 games)
  - D021 `picked_no_effect`: a decision recorded after a deck ran out (5 games)
  - D022 `rule_fix`: the sim ends the battle while a replacement for a [Trigger]'s removal still waits (3 games)
  - scope notes on D010, D013, D015, D016 and D018
  - The docs from before this change are in `scratchpad/docs-before-d020`.
- **Lead re-ran both replays on the real docs:**
  - recordings: 974 clean, 26 `left_rules`, 0 unexplained; 201,950/202,107 decisions
  - saved games: 24/24
- **Workspace:** 372 tests, clippy clean.
- **Disk:** `engine/` is 1.9 GB after removing `target-lane-d`.
- **Bench rerun** (`reports/bench-2026-11-14-0749.md`): steps/s 376,570, seat_copy/s 145,529, full_copy/s 1,232,922. That is within 2% of the preliminary run, and the shared speed note is updated.
- **Open:** the CR 3-1-7 owner ordering on the declined-replacement path (fix 5 says the engine doesn't ask), and how that fits with the D013 note. The final review checks it.

### Final review
- Opus high, on `scratchpad/e1-final`: running.
- **Final review** (opus high): ISSUES.
  - **B1:** after a declined replacement, the engine puts 2+ of one owner's Characters at the deck bottom with no owner ordering. CR 3-1-7 and D013 say the owner orders; recording 147 moves 106-110 hits this path.
  - **B2:** the README, the E1 report and the roadmap line were missing.
  - **Verified:**
    - Hidden info end to end: 30 random games, 8,513 decisions, a world differing only in hidden cards. There were 0 differences in `SeatView`, in Python `build_view` with the real RevealTracker fed from `log_lines_tracked`, and in the options. The tracker over-claimed 0 times.
    - The gate: exactly the 30 `verified.txt` cards with effects pass.
    - Excuses: every Table excuse refused a one-field change. D015's 455,512 differences are all off-field `true` vs `false`.
    - Fire counts on the recordings: D003 3,629, D004 1,000, D008 538, D010 768, D013 78, D015 105,028, D016 39, D018 24, D019 177, D020 26, D021 5, D022 6. D001/D002/D006/D007/D011/D012 never fired.
    - `bots` 10,000 games: 15.7 s, 0 hangs.
    - Bench reproduced: steps/s 375,996, seat_copy/s 146,012.
- **Final fix round** (opus high), running. It covers B1 and the README, plus:
  - real hand visibility flags in the logs
  - an exhaustive Event match
  - the reveal line keyed on its setting
  - tighter D016 and D020
  - refusing cards with no official text
  - a `testing` feature for the gate bypasses
  - one deck parser
  - removing `OPTCG_DIFFS`
  - `coverage` exits 1 for a refused deck
  - `prev_names` rebuilt in copies
- **Deferred to later milestones:**
  - E4: the [Trigger] owner's Python view. At `Life_ActivateTrigger` the card is top Life and face-down in the export.
  - E3/E4: give the AI the engine's own knowledge. The tracker knows less than the engine in 1,196 of 8,513 decisions; that is safe but under-informed.
  - `Section::child`'s `allow(dead_code)`.
- **Final fix round** (opus high): PASS.
  - **B1:** `carry_out_saves` now routes 2+ bottomed Characters of one non-remover owner through the `Arrange` owner prompt. `Save` records `source`/`action`, and `Flow::Ended` was added. Test: `declined_replacement_lets_the_owner_order_the_bottomed_characters`.
  - **Other fixes:**
    - Real hand visibility flags. A text-revealed hand move is flagged for its owner only, because the Python tracker double-counts in trust mode; that is an E4 note. Test: `engine_logs_are_safe_to_read_with_trusted_visibility_flags`.
    - The Event match is exhaustive.
    - The reveal line is keyed on `reveal_top_deck_to_opponent`.
    - D016/D020 check `covered_waiting`.
    - `NO_OFFICIAL_TEXT` refusal.
    - A `testing` cargo feature, with `repo_path` moved to `optcg_cards::repo_path`.
    - One `optcg_cards::parse_deck`.
    - `OPTCG_DIFFS` removed.
    - `coverage` exits 1 on a refused deck.
    - `prev_names` are uids mapped in `relabel`.
    - `engine/README.md`.
  - **Count changes:** D013 78→90, D016 39→31, D018 24→32.
- **Lead:** updated the D013 text to cover both paths, then re-ran everything:
  - 376 tests, clippy clean, locked build
  - recordings: 974 clean, 26 `left_rules`, 0 unexplained, 201,950/202,107
  - saved games: 24/24, 3,562/3,562
  - Luffy coverage exits 1, Buggy 15/15
  - `engine/` is 2.7 GB
- **Deliverables:**
  - the E1 report `engine/reports/E1-2026-11-14.md`
  - the `docs/roadmap.md` line
  - `engine/README.md`
- **E1 DONE 2026-11-14.** The D-entries wait for Zach's review, all provisional. There are 23 after D023 was added.

### Trail review and follow-up
- **Trail review** (sonnet high): no false claim found. Flags:
  - the sick-lifetime choice wasn't written down
  - the final fix round and T12 were never independently reviewed
  - the late matcher changes weren't re-probed
  - the report left out caveats (random-play scope, 0/0 entries, D020 tails, the trust-mode quirk, copy-seed rules not enforced, Kidd's reason)
  - the evidence was only in the scratchpad
- **Lead's actions:**
  - added **D023** (`reading`: the sick mark lasts until the owner's next turn, as in the sim)
  - corrected the report on each point
  - wrote down how the 30 text-checked cards were checked (T7 review: 18 per-card; T8 review: 12 + Gloriosa and Newgate per-card) and the card data version `028c41eb4b45c03d`
  - saved the review probes to `engine/reports/review-evidence/` (the T7 review's probes were lost with its snapshot)
  - re-ran both replays: both exit 0
- **Verifier** (sonnet high) for the final fix round, T12, and re-probing D013/D016/D018/D020: running.
- **Verifier** (sonnet high): PASS, 0 blocking.
  - `SavedGame` replays exactly at every step over 200 games.
  - The new visibility flags over-claim 0 times, against 69,323 before, and the default tracker is unchanged.
  - The `testing` feature is absent from production builds.
  - D013 corruptions fail 4x104/104, and its legitimate reorder is accepted.
  - D016/D018 persisting changes are caught at the next compared table.
  - The 8 moves from D016 to D018 are explained by an empty save queue (games 269, 372, 706, 923, 977, 982, 993, 998).
  - Its probes are in `engine/reports/review-evidence/verify_*`.
- **The verifier's 5 non-blocking items**, sent to a final small worker:
  - `Flow::Ended` and bounds tests
  - a `debug_assert` for the two-owner edge
  - `SavedGame` returns `BadChoice` and checks `engine_version`
  - the readings list includes D023
- **Last small round** (sonnet high): all 5 items done. Workspace 383 tests, clippy clean; both replays unchanged (exit 0). The lead re-ran everything. **E1 closed.**
