# SDD ledger — plan: docs/superpowers/plans/2026-11-14-rust-engine-e2.md

Rust engine E2 (Zach's test board). Spec: `docs/superpowers/specs/2026-11-13-rust-engine-design.md`. Only the lead writes this file.

**Execution.** Zach approved the plan on 2026-11-14 ("Looks good, build it"). It runs subagent-driven:

- `pstack:poteto-agent` workers (sonnet high; opus high for the Bevy tasks).
- A reviewer on the other model for each task.
- No git.

**Review packages.** Before each task, the lead snapshots `engine/` (without `target*`, `recordings` or `reports`) into `scratchpad/e2/snap-<name>`. The review package is a `diff -ruN` between two snapshots (`scratchpad/e2/pkg.sh`). Briefs, reports and packages live in `scratchpad/e2/`.

**Starting point.** E1 closed: 383 tests passed and 1 ignored, clippy clean. Both replays exit 0: recordings 974 + 26 left_rules, 201,950/202,107; saved 24/24, 3,562/3,562. `engine/` is 2.9 GB.

## Pre-flight scan

| Tasks | What one produces, the other consumes | Finding |
|---|---|---|
| T1 → T2 | `my_options`, `build_board`, `why_not_lines`, `card_detail`, `OptionView`, `Board` | The names and types agree. T2 has to add its modules to `play/src/lib.rs`, which its file list doesn't name. Ruling R1. |
| T1 (step 6) vs Global Constraints | The ledger | T1 says to create the ledger. E1's practice is that only the lead writes it. Ruling R2. |
| T2 → T4 | `GameSetup` and `DeckFile` held in `Play`; `UiCommand: Clone` carries a `GameSetup` | T2 names no derives for its types. Ruling R3. |
| T2 → T3 | `Playtest`, and `Session` internals for `check_case` | `check_case` needs the decision's labels whoever decides, and `Session::options()` gives only Zach's. Ruling R4. |
| T3 ∥ T4 | Cargo.lock and the workspace manifest | T3 adds `optcg_play` to the CLI, and T4 adds Bevy and a new member. Both would rewrite Cargo.lock at the same time. Ruling R5. |
| T3 ∥ T4 | The build folder | T3 uses `CARGO_TARGET_DIR=target-lane-3`, as the plan says. Clean. |
| T4 → T5 | `Play`, `UiCommand`, `ShotSpec`, `run`, `LogicPlugin` | The names agree, and T5 lists `lib.rs` and `main.rs` as modified. Clean. |
| T1 → T5 | `Board`, `CardBox`, the CardNode count rule | They agree: trash boxes count only while a list is open. Clean. |
| T2, T3 → T6 | `optcg playtest`, `--check-cases`, case files | Clean. |
| T1 alone | Its tests against the engine's text | The twin `AttachDon` labels are both `"Give 1 DON!! to Buckin"` (`rules/main.rs:50`), and the why-not texts match `whynot.rs`. Life is 0 at the first mulligan (`setup.rs`). Clean. |
| T2 alone | `"16 of 17"` for luffy_rg | `optcg coverage` gives "1 of 17 distinct cards playable" and 16 refused. Concession's "You lost" agrees with T2's result rule. Clean. |
| T3 alone | `after_choosing_reads_the_moves_log` | The engine writes "You kept their opening hand." (`events.rs` `who()`), so the test passes, but the wording is odd. Ruling R6. |
| T4 alone | `bot_waits_for_its_delay` | 3 × 100 ms is under Normal's 600 ms, and 8 × 100 ms is over it. The bot's first decision is a two-option mulligan, so it isn't played at once. Clean. |
| T5, T6 alone | — | Clean. |

## Rulings

- **R1.** Any task may add `mod` and `pub use` lines to a crate's `lib.rs`, even when its file list doesn't name the file. Why: new modules have to be declared. If wrong: nothing; the line is mechanical.
- **R2.** The lead writes the ledger. Workers write report files and may propose ledger text. Why: it's E1's practice, and one writer keeps it consistent. If wrong: nothing.
- **R3.** T2's data types derive `Clone, Debug, PartialEq` (and `Eq` where it fits): `DeckFile`, `DeckChoice`, `GameSetup`, `First`, `LogLine`, `LogKind`, `Waiting`, `Flag` and `Playtest`. `Playtest` and `Flag` also derive serde. `Session` need not be `Clone`. Why: T4 holds and clones setups and commands. If wrong: a derive added later.
- **R4.** `cases.rs` may use `pub(crate)` parts of `Session`. No new public `Session` calls. Why: the bot's labels must stay off the app's API (hidden cards). If wrong: a small refactor.
- **R5.** Before T3 and T4 start, the lead adds `optcg_play.workspace = true` to `crates/cli/Cargo.toml` and refreshes Cargo.lock. T3 then edits no manifest. From then on T4 owns `engine/Cargo.toml` and the lock. Why: two workers must not rewrite Cargo.lock at once. If wrong: one re-resolve.
- **R6.** Keep E1's event wording in E2; wording changes come only through Task 6. T3's test looks for `"opening hand"`, so a later fix doesn't break it. "You kept their opening hand" is noted for Zach's test. Why: the plan's rule that the engine changes only through Task 6. If wrong: one odd log line until Task 6.

## Tasks

### T1. What the screen shows
- **Worker** (sonnet high): dispatched. Base snapshot `snap-base1`.
- **Note:** the main chat started Rocks training on the sim for about 4 hours (4 sim copies). E2 doesn't use the sim. Builds and replays run under `nice -n 10`, and timings measured during this window are noisy.
- **Worker** (sonnet high): DONE_WITH_CONCERNS.
  - **Files:**
    - core `state.rs` (`Game::db`), `effects/mod.rs` (`shown_to`, `resolving_for`), `tests/screen_reads.rs`
    - new crate `crates/play`: `options.rs`, `board.rs`, `whynot.rs`, `detail.rs`, and tests `options`, `board`, `why_not`, `hidden` and `common`
    - the workspace member and dep
  - **Tests:** core screen_reads 2; optcg_play 18. Bevy-free suite 403 passed, 1 ignored. Clippy clean.
  - **Replays:** both exit 0 with E1's counts.
  - **Hidden cards:** no engine-side leak found. Two throwaway mutations (the bot's real hand on screen, an unfiltered look list) each made the hidden tests fail.
  - **Disk:** engine 3.0 GB.
  - **Worker's calls:**
    - `why_not_lines` gives "The game is over." after the end.
    - Off-board uids get no lines.
    - `Board::uids()` added.
    - Two extra why-not tests.
  - **Concerns:**
    - The Trigger tray title also shows while the Trigger resolves.
    - The "Cards to choose from" tray came up in 1 of about 7,900 positions, so its leak coverage is thin.
    - Each hidden test takes about 44 s in debug.
- **Review** (opus high): running on `snap-t1`, package `t1-review.diff`.
- **Review** (opus high): ✅ spec compliant, quality Approved. No Critical or Important findings. 10 minor findings:
  - board.rs has a duplicated uid block.
  - The "Cards to choose from" tray reads `by_uid` without a knowledge check, and is barely tested.
  - Tray cards get no why-not lines.
  - The power check is weak.
  - The 30 games run 3 times.
  - No `shown_to` check between placements.
  - Colours use Debug text.
  - `as u8` truncates silently.
  - Plan-mandated, left alone: the unused serde dependency and the `--exclude` notice.
- **Ruling R7.** Fix round 1 by the same worker, for minor findings 1–8 plus the worker's tray-title concern:
  - tray (c) shows only cards known to me
  - tray cards count as on the board for Pick why-not lines
  - the power check asserts over 90% of post-mulligan positions
  - one shared pass of the 30 games
  - the Trigger tray says "Life card: [Trigger] resolving" while `resolving_for(me)` is Some

  Why: hidden cards are E2's main risk, and the suite's run time hits every later task. If wrong: about 30 minutes of worker time.
- **Fix round 1** (same worker): DONE.
  - **Tests:** Bevy-free suite 406 passed, 1 ignored. Clippy and fmt clean. Only `tests/screen_reads.rs` changed in core, so no replay re-run.
  - **Hidden pass:** shared, 14.1 s in debug (was about 44 s). The show-all board differed in 15,732 of 15,732 post-mulligan positions.
  - **Tray (c)** now leaves out cards unknown to me. It occurs when I order my own Characters that the opponent's OP06-058 bottomed; a new Scenario test covers this.
  - **Worker's concerns:**
    - An unknown card in tray (c) can't be built honestly, since the engine never offers an option naming one. It is covered by `tray_cards_are_known_to_me` over 30 games.
    - `why_not_lines` builds the board per call.
- **Re-review** (opus high): running on `snap-t1` → `snap-t1f1`, package `t1f1-review.diff`.
- **Re-review** (opus high): all 9 addressed, no new Critical or Important findings. 3 new minor findings:
  - The title predicate should use core's exact `trigger_question()`.
  - The hidden why-not loop leaves out tray uids.
  - `why_not_lines` builds the board per call. That's fine per click, but not per frame.
- **Ruling R8.** Task 2's worker also makes the first two small changes, flagged in its report: use `trigger_question()` for the tray title, and add tray uids to hidden.rs's why-not loop. The third stays a deferred minor for Task 5: never call `why_not_lines` per frame. Why: both changes touch the main risk, and each is a few lines. If wrong: a slightly mixed review package for T2.
- Task 1: complete (snapshots base1..t1f1, review clean after 1 round).

### T2. The test-game session
- **Worker** (sonnet high): dispatched. Base snapshot `snap-base2`.
- **Worker** (sonnet high): DONE_WITH_CONCERNS.
  - **Files:**
    - `play/src/{decks,log,playtest,session}.rs` and tests `{decks,session,playtest}`
    - edits to `Cargo.toml` (a `testing` feature and a self dev-dependency), `lib.rs`, `board.rs` (R8a) and `tests/{common/mod,hidden}.rs` (R8b)
  - **Tests:** `optcg_play` 46 (was 21). The worker's suite total "155" was a miscount: the lead re-ran it and got **431 passed, 0 failed, 1 ignored** over 47 binaries (406 + 25). Mutations of the stale check and of the bot comparison were caught.
  - **Extras:** `Display` impls on the errors, an atomic `save` (temp file, then rename), and `load` rejecting formats other than 1 as a Json error.
  - **Concerns:**
    - `log()` and `playtest()` hold the bot's lines and the seed, by design. The app must show only `visible_log` and never render `playtest()`. Carried to Task 4.
    - A concession isn't a recorded move, so `resume` re-concedes a file whose result is set.
    - Resume restores the log kinds and flag lines by matching the saved text.
- **Review** (opus high): running on `snap-t2`, package `t2-review.diff`.
- **Review** (opus high): ✅ spec compliant, quality **Needs fixes**. 2 Important:
  1. `only_choice()` also counted the bot's options (plan-mandated). The plan's Task 4 driver would play the bot's lone-option moves at once, and that timing leaks hidden cards: at the bot's Counter step, a lone option means it holds no counter.
  2. `deal` copies core's dealing code verbatim on the resume path.

  Plus 13 minor findings.
- **Ruling R9.** `only_choice()` is true only for Zach's own decisions. Every bot decision waits the same delay, single-option ones included. The plan (now lines 291 and 466) and Task 4's brief are corrected. Why: the bot's option count depends on its hidden cards, so instant forced moves are a timing leak. If wrong: the bot's turns are a little slower, and Fast speed exists for that.
  - **Parked, lower confidence:** the number of bot decisions could still reflect hidden cards if the engine skips a prompt when no hidden target exists. Task 4's reviewer gets this named risk.
- **Fix round 1** (same worker): dispatched for Important 1–2, plus minor findings:
  - the whole-game BotChoice check
  - the stale-test loop exit
  - the exact `latest_unfinished` assert
  - a test pinning R8(a)
  - `load` parsing the format first
  - `resume` destructuring instead of cloning
- **Deferred minors** (for the final review):
  - `latest_unfinished` offers a file from another engine version.
  - `deck_choices` hides read errors.
  - `seat_as_number` copies core's private module, forced by the no-core-change rule.
  - `restore_log`'s fallback is silent.
  - `session.rs` is 488 lines.
  - Feature unification may turn on `testing` in other members' test builds.
  - No hidden-twin comparison of Event-line texts.
- **Fix round 1** (same worker): DONE. All 8 items are in.
  - `only_choice()` is true for Zach's decisions only. The replacement test fails if the old code is put back.
  - `resume` and `start` deal through core's `replay`, so the copied code is gone.
  - **R8(a) is pinned.** In `fresh_game(P0, 209)` after 65 decisions, a [Trigger] resolves with no prompt open, and the old predicate gives the wrong title there. The worker found this state by scanning 399 games.
  - **Tests:** optcg_play 47, suite 432 passed, 0 failed, 1 ignored. Clippy clean.
- **Re-review** (opus high): running on `snap-t2` → `snap-t2f1`.
- **Re-review** (opus high): all 8 addressed, no new breakage. The 432/0/1 count checked against the saved suite output.
- Task 2: complete (snapshots base2..t2f1, review clean after 1 round).

### T3 ∥ T4
- **R5 done by the lead.** Added `optcg_play.workspace = true` to `crates/cli/Cargo.toml`. Cargo.lock gained one line (`"optcg_play"` under `optcg`), and `cargo check -p optcg` passes. Base snapshot `snap-base3` is shared by T3 and T4.
- **Ruling R10.** In T4, `run()` adds DefaultPlugins, `LogicPlugin` and a start-screen plugin from `start.rs`. Task 5 adds the board's `UiPlugin`. T5's screenshot mode also gets a fourth shot, of the start screen (`--start-screen`), since T4 has no screenshot path. Why: the start screen is UI and needs a plugin, but T4 can't open a window to look at it. If wrong: one more flag.
- **Lanes.**
  - T3 (sonnet high) edits only `crates/play/src/cases.rs`, `crates/play/src/lib.rs`, `crates/play/tests/cases.rs`, `crates/cli/src/{main,playtest}.rs`, `crates/cli/tests/cli.rs` and `playtests/cases/README.md`, with `CARGO_TARGET_DIR=target-lane-3`.
  - T4 (opus high) edits only `crates/app/**`, `engine/Cargo.toml` and Cargo.lock.
- **T3 worker** (sonnet high) and **T4 worker** (opus high): dispatched in parallel from `snap-base3`.
- **Ruling R10, part two:** Task 5's brief now has the `--start-screen` shot and what it must show.
- **Zach (2026-11-14)** asked where the Leader is, after a layout sketch drew it as a small label. **Ruling R11:** each Leader is a full-size card box at the left end of its Characters row, tagged `Leader`, and is clicked like a Character. This is now in the plan and Task 5's brief. Zach also asked about card artwork like the sim's; that question is with him (see the next entry when answered).
- **Zach (2026-11-14) on card art:** "copy the images from the sim folder or feel free to find them on the web". **Ruling R12:**
  - The pictures come from the sim folder, so nothing is downloaded. They're files there: `StreamingAssets/Cards/<set>/<id>.{jpg,png}` plus `<id>_small.jpg`; the 30 cards' full pictures are about 4 MB.
  - Task 5 adds `art.rs` with `sync_art`, which copies only what's missing into `engine/card-art/` and never writes to the sim folder.
  - Boxes show the small picture with power, DON!!, counter and tag chips on top. A rested card is turned 90°. The bot's hand is drawn as card backs (`CardBack` nodes with no uid or card). The Card panel shows the full picture. Missing pictures fall back to text.
  - Bevy gets the `jpeg` feature.
  - The spec gets decision 16, its "Not in this project" and "Look" lines are updated, and the plan's Look constraint is rewritten. The plan's Task 5 section now equals the brief (R10, R11, R12).
  - Why: Zach's call on his own board; the sim folder already has every picture, so no download is needed. If wrong: a picture-free fallback already exists.
- **T3 worker** (sonnet high): DONE_WITH_CONCERNS.
  - **Files:** `play/src/cases.rs` (also exports `game_at` and `moment_at`), `play/tests/cases.rs` (16 tests), `cli/src/playtest.rs`, `cli/src/main.rs`, `cli/tests/cli.rs` (5 new), and `playtests/cases/README.md`.
  - **Tests:** suite without the app 453 passed, 0 failed, 1 ignored (432 + 21). Clippy clean. `target-lane-3` deleted. No manifest edits.
  - **Concerns:**
    - R4's `pub(crate)` access didn't exist, so `cases.rs` replays through `SavedGame`.
    - `cases.rs` repeats the session's log-line format; a test pins the two together.
    - A version bump breaks every case.
- **T3 review** (opus high): running. Package `t3-review.diff` holds only T3's paths, since T4 is still editing `crates/app`.
- **Zach (2026-11-14)** asked for a scrollable combat log like the sim's, "so I can scroll back and remember what the enemy chose on a search". The plan already had one. **Ruling R13** sharpens it in Task 5:
  - The log follows the newest line only while you're at the bottom, with a `Jump to newest` button once you scroll up.
  - "Turn N began" lines are drawn as separators.
  - Your, the bot's and flag lines get markers.
  - Nothing is dropped.
- **Zach (2026-11-14)** asked for a simplified log: "did the user mulligan and what they chose from a search". **Ruling R14,** in Task 5:
  - `LogLine.key` plus `simple_log()`, on top of the unchanged `visible_log`.
  - A `Log: Simple | Full` switch that starts at Simple.
  - Key lines are turns, mulligans, plays, reveals, effect moves, the battle and its result, "effect began", the end and flags. Draws, DON!! lines, refresh, rests, "effect ended" and choice lines are left out.
  - Task 5's file list gains `play/src/{log,session}.rs`, done after T4 so T4's build isn't disturbed.
- **T3 review** (opus high): ❌, **Needs fixes**.
  - **Important:** `cases.rs` re-implements Session's move logging and the replay loop, and the copy already drifted. `moment_at` skips resume's re-concession, so the CLI shows a game conceded mid-prompt as still live.
  - **Extra:** public `game_at` and `moment_at` hand out a full `Game`.
  - **Minor:** 9 findings, including a weak CLI test, dropped directory errors, a missing `deny_unknown_fields`, "1 cases" and a dead branch.
- **R4, ruled again:** R4 allows ADDING `pub(crate)` parts to `session.rs`. **Fix round 1** (same worker):
  - build the moment from `Session::resume` on a truncated copy
  - add `pub(crate)` accessors for the game and for applying any seat's option
  - delete the copies and add a concession test
  - mark `game_at` and `moment_at` `#[doc(hidden)]`, CLI-only
  - minor findings 1–7

  The worker writes whole files at once, so T4's build never sees a half-edited `session.rs`.
- **T4 worker** (opus high): DONE_WITH_CONCERNS.
  - **Files:** `crates/app/{Cargo.toml, src/{lib,main,commands,driver,start,style}.rs, tests/logic.rs}`, and the workspace member.
  - **Tests:** optcg_app 11: the brief's 6, plus the R9 uniform-delay test, rematch, two start-screen tests and a failed-continue test. Both clippy commands clean. The RED stubs failed all 11, and a mutation was caught by the R9 test.
  - **Crates added:** Bevy =0.20.1 (default-features off, `ui` + `system_font_discovery`). Cargo.lock went from 41 to 577 packages (+536). `cargo tree --depth 1`: bevy, clap, optcg_cards, optcg_core, optcg_play; dev: serde_json.
  - **Cost:** the first release build took 14m16s at load about 40, with training running. `engine/` went 3.3 → 5.8 GB and is 5.3 GB now.
  - **Concerns:**
    - Save failures are only logged.
    - A failed Continue shows "This game can't continue: " plus the engine's reason.
    - Rematch keeps the speed and switches.
    - `selected` is never cleared.
  - **Notes for T5:**
    - `style::paint_buttons` is registered once by `StartPlugin`.
    - `apply_commands` runs in PreUpdate.
    - The driver uses `Time<Real>`.
    - A headless click is `world.trigger(Activate { entity })`.
- **T4 review** (sonnet high): running. The package holds only T4's paths.
- **T4 review** (sonnet high): ✅ spec compliant, quality **Needs fixes**.
  - R9, stale clicks, exact resume and game over were all checked against the source and hold.
  - **Important:**
    1. `commands.rs:103` swallows `ChooseError`.
    2. A failed autosave is invisible.
  - **Minor:** 12 findings.
- **T4 fix round 1** (same worker): dispatched for both Important findings, plus:
  - stronger game-over and concede tests
  - tests for the untested claims
  - the exact seed string
  - a refused deck inserted in the test
  - continue stepping forward
  - `selected` cleared on every game change, and `dirty` only on a real change
  - a failed rematch logged
  - the start-screen tests split out

  The worker stays inside `crates/app`, since the T3 fix owns `crates/play`.
- **Deferred to T5:**
  - `setup_of` → `Session::setup()`
  - the `SystemParam` refactor
  - `redraw`'s length
  - `run()` already spawns a `Camera2d`, so don't add a second
  - `NextState::set` runs identity transitions
  - `--seed` is used up on resume
  - the start screen doesn't scroll
- **T3 fix round 1** (same worker): DONE_WITH_CONCERNS.
  - **Moments.** `cases.rs` builds every moment through `Session::resume` on a cut copy, using new `pub(crate)` `game_ref()` and `play_for_case(index)`. The copies and `game_at` are deleted, and a conceded game is over at its last moment.
  - **Minor findings 1–7 fixed.** The stderr assertions exposed two real CLI bugs: `--at` with `--check-cases` was accepted, and the no-arguments message named nothing. Both are fixed with an `ArgGroup` and a conflict.
  - **Tests:** suite without the app 459 passed, 0 failed, 1 ignored (453 + 6). Clippy clean.
  - **Concerns:**
    - Cases now depend on the bot's stream.
    - A file cut short loses the "(only choice)" notes and flags in the CLI log.
- **T3 re-review** (opus high): running on `snap-t3` → `snap-t3f1`.
- **T4 fix round 1** (same worker): DONE.
  - **Fixes:**
    - `ChooseError` is matched: silent for Stale and NotMyDecision, `warn!` for NoSuchOption and Illegal.
    - A `SaveProblem` resource holds "Couldn't save this game: <error>", cleared on the next good save.
    - A `Play::commit` helper replaces the repeated "mark dirty, then save" pair.
    - `selected` is cleared on every move, and redraws are marked only on a real change.
    - The start-screen tests are split out.
  - **Tests:** 15 app tests (logic 12, start_screen 3). Both clippy commands clean. `engine/` is 5.4 GB.
- **T4 re-review** (sonnet high): running on `snap-t4` → `snap-t4f1`.
- **T4 re-review** (sonnet high): all 10 addressed, no new Critical or Important findings.
  - **Minor:** Continue now saves at once, so a `--resume` file from outside `playtests_dir` is copied in right away.
  - **Minor:** the continue test doesn't compare the state after its last step.
- Task 4: complete (snapshots base3..t4f1, review clean after 1 round).
- **T3 re-review** (opus high): all 8 addressed, no new Critical or Important findings. The `ArgGroup` and the `pub(crate)` reach were checked.
  - **Out of scope, deferred:**
    - Cases depend on `RandomBot`'s stream, so a change to `RandomBot` breaks every case.
    - A cut moment's log lacks the "(only choice)" notes.
    - `PlaytestCase` may not deny unknown top-level fields; this contradicts the first review, so check it in the final review.
    - `check_case` errors list a bot decision's labels, which is by design for the CLI.
    - `paths.sort()` is redundant.
- Task 3: complete (snapshots base3..t3f1, review clean after 1 round).

### T5. The board window
- **Worker** (opus high): dispatched. Base snapshot `snap-base5`.
- **The brief carries:**
  - R10: the start-screen shot
  - R11: the Leader in the Characters row
  - R12: card pictures
  - R13: log scroll-back
  - R14: the simple log
  - Task 4's notes
- **T5 worker** (opus high): DONE_WITH_CONCERNS.
  - **Files:**
    - app `art.rs`, `board_ui.rs`, `panel.rs`, `topbar.rs`, `flag.rs`, `shot.rs`, and tests `art` and `ui_tree`
    - edits to `commands`, `driver`, `lib`, `main`, `start`, `style` and the app's `Cargo.toml` (`jpeg`)
    - `play/src/{log,session}.rs` and `tests/session.rs` (R14)
  - **Tests:** app 19 (4 new). Bevy-free 461 passed, 0 failed, 1 ignored (459 + 2). Both clippy commands clean.
  - **Shots:** four in `scratchpad/e2/shots/`, looked at by the lead and sent to Zach.
  - **`sync_art`:** 61 copied, then 61 present and 1 missing (OP17-056_small.jpg; its full picture is used). `engine/` is 6.2 GB.
  - **Concerns:**
    - Nothing has been clicked through by hand: the flag dialog, log scroll-back, Jump to newest and the trash list.
    - Every redraw resets the scroll of the option list, the panel and the board; only the log keeps its place.
  - **Deviations:**
    - The hidden-card lists are in the center strip.
    - The picture sits beside the numbers in the Card panel.
    - The bot's known cards come after its card backs.
    - The bot pauses while the flag dialog is open.
- **T5 review** (sonnet high): running, package `t5-review.diff`.
- **T5 review** (sonnet high): ❌ minor (the hidden-card lists sit in the center strip), quality **Needs fixes**.
  - **Checked and sound:** no path from hidden data to the screen; the sim folder only read; click targets stale-safe; log scroll memory by reparenting; the counts match the logs.
  - **Important:**
    1. Hover rebuilds the whole board, which resets scroll and can lose clicks.
    2. No tests for the log scroll, follow, flag dialog, click path or rematch log.
    3. `engine/card-art/` isn't git-ignored.
  - **Minor:** 9 findings.
- **Discovery:** `optcg-ai` IS a git repository, with the main chat's commits. Nothing under `engine/` was ignored, including the 5 GB `target/`. **Ruling R15b:** the lead added `engine/.gitignore`:
  - ignored: `/target/`, `/target-*/`, `/card-art/`, `/playtests/*.json`, `/recordings/`
  - not ignored, so they can be kept: `playtests/cases/`

  This edit stays inside `engine/`, the root `.gitignore` (which the main chat is editing) is untouched, and nothing is committed. Why: it stops a `git add` from taking the build folder, the card pictures or seed-bearing playtests. If wrong: one file to delete.
- **Ruling R15:** the hidden-card lists in the center strip are accepted, since they show only with Show everything on and the panel has no room. *(Part 1 of the board redesign replaced or amended this ruling: see "Rulings after the board redesign, part 1" at the end of this ledger.)*
- **T5 fix round 1** (same worker): dispatched for Important 1–2 and minor findings 3–12:
  - hover updates only the Card section
  - tests for scroll memory, follow, clicks, the flag dialog, rematch and hover
  - the WhyCache key, a picture-decode fallback, a warning for a wrong art source, a canonical root
  - a concede confirmation and deselecting
  - repeats collapsed in the simple log
  - an "each play shows once" test
  - `board_ui.rs` split into `card.rs` and `center.rs`
  - a fifth shot (Zach deciding, a selected long card, 1280×800) with a panel scroll if needed
- **Deferred:** log markers match text prefixes; they should carry a seat on `LogLine`.
- **T5 fix round 1** (same worker): DONE_WITH_CONCERNS. All 12 items are in.
  - **Tests:** app 25 (ui_tree 9). Bevy-free 462 passed, 0 failed, 1 ignored. Clippy clean. Each of the 6 new tests failed with its mechanism broken.
  - **Real bug found:** reparented kept sections vanished after many redraws in a real window. Now the board is spawned once per game, a redraw refills only the top bar, the table and Your move with Why not, and the log is positioned on its own.
  - **Frame cost** (noisy, with training running): hover went from 18–24 ms to 5–6 ms, and a full redraw from 21–28 ms to 7–9 ms.
  - **Shots:** the fifth shot showed overflow, so the upper panel now scrolls with a visible bar. All 5 shots were re-taken; the lead looked at the fifth.
  - **Concerns:**
    - Dragging the scrollbar, Esc, Enter and the two-step Concede are untested by hand.
    - The thin scrollbar line shows even with no overflow.
- **T5 re-review** (sonnet high): running on `snap-t5` → `snap-t5f1`.
- **T5 re-review** (sonnet high): all 12 addressed, but **one new Important finding**, a hidden-card leak. The kept hover (`Play.hovered` no longer cleared on leaving a card, and not cleared by `ToggleShowAll`) keeps showing a bot hand card in the Card panel after Show everything is turned off. A selected bot-hand uid also keeps its WhyCache lines.
  - **Minor:**
    - `sync_log` allocates `game_id` every frame.
    - Deselecting leaves the Card section empty under the pointer.
    - `ConcedeArm` survives `BackToStart`.
  - **Out of scope, deferred:**
    - The scrollbar line shows with no overflow.
    - The log markers match text prefixes.
    - Drag-scroll, Enter and Concede are untested by hand.
- **T5 fix round 2** (same worker): dispatched.
  - On every Show-everything-off and every game change, clear `hovered` and `selected` when they aren't on `board(false)`.
  - `sync_card` and Why-not accept only cards on the current board.
  - `show_all` goes into the WhyCache key.
  - New test `turning_show_everything_off_forgets_hidden_cards`, with mutation output saved to a file.
  - The 3 minor findings.
- **T5 fix round 2** (same worker): DONE.
  - Layer 1: `Play::forget_hidden()` runs when Show everything turns off and after every move.
  - Layer 2: the redraw and `sync_card` accept only cards on the current board. The WhyCache key now includes `show_all`.
  - **Tests:** app 26, with the new `turning_show_everything_off_forgets_hidden_cards`. Clippy clean.
  - **Evidence:** RED captured, and 4 mutations saved to `t5f2-mutations.txt`.
  - **Minor fixes:** `game_id` is a `u64` counter, a deselect click keeps the card shown, and any command resets the Concede arm.
- **T5 re-review round 2** (sonnet high): running on `snap-t5f1` → `snap-t5f2`. It will also check that `forget_hidden` after a move clears only cards that are no longer visible.
- **T5 re-review round 2** (sonnet high): all 4 addressed, no new breakage. `forget_hidden` after a move clears only cards that are no longer drawn, so long text stays readable during the bot's turn.
- Task 5: complete (snapshots base5..t5f2, review clean after 2 rounds).

## Final review and Task 6
- **Whole-milestone review** (opus high): package `e2-final-review.diff` (`snap-base1` → `snap-t5f2`, 9,611 lines). It is pointed at this ledger's deferred minors and rulings.
- **T6 steps 1–2** (sonnet high), in parallel:
  - every check (both test suites, both clippy runs, both replays, `bots --games 10000`, `du`)
  - `engine/play.sh`
  - the README's "Play the test board" section and the new commands
  - the `docs/roadmap.md` engine line
- **T6 steps 1–2** (sonnet high): DONE. Every check exits 0 on the live tree:
  - Bevy-free 462/0/1, and the app 26.
  - Both clippy runs clean.
  - Recordings replay 974 + 26 left_rules, 201,950/202,107. Saved games 24/24, 3,562/3,562 (reports `conform-{rec,saved}-e2`).
  - `bots` 10,000 games with 0 hangs.
  - `engine/` is 6.2 GB.
  - **Files:** `engine/play.sh` (`--help` works from `/`), the README (new commands, "Play the test board", "Turn a flagged moment into a test", a .gitignore note, and the crates table now listing 7 crates, which wasn't asked for but was right), and the roadmap engine line.
- **Whole-milestone review** (opus high): **Ready for Zach to play? Yes, after fixes.**
  - No path from the bot's hand, deck order or face-down Life to the screen, apart from the Life [Trigger] prompt (minor 2).
  - The seams hold. A 40-game probe ran 27,499 same-label checks against seat copies.
  - **Important:**
    1. "End turn" is hidden below the fold of a 240 px options scroll area with no scrollbar.
    2. The review tooling's `snap.sh` used the unanchored exclude `target*`, so it dropped `crates/core/src/effects/targets.rs` from every E2 snapshot.
  - **Minor:** 8 findings. The deferred minors are triaged (most dropped or can wait). The one "fix before Zach plays" is the untested clicks.
- **Important 2 handled by the lead** (tooling, not code): `snap.sh` now anchors `/target*`, `/recordings`, `/reports` and `/card-art`.
  - `targets.rs` was last changed at 08:44:50, before `snap-base1`, so E2 never changed it.
  - E1's T6 and T9 snapshots do contain `targets.rs`, so E1's reviews saw it.
- **Ruling R16.** Keep all options listed, with the selected card's first (a deviation from Review Focus 3's "only that card's options"). Why: no-card moves like End turn must stay visible, and twin cards are told apart by the hover highlight. If wrong: a filter toggle later.
- **Ruling R17.** The bot's Life [Trigger] check step is visible only when its Life card has a [Trigger]. Recorded as a known limit in the README, and it closes R9's parked risk. Why: it is E1's knowledge model and matches the sim. Hiding it would also need fake delays. If wrong: Zach can tell a damaged Life card had a [Trigger], like a real opponent's pause.
- **Ruling R18.** Drag-scrolling and real mouse clicks are left to Zach's play-test. Two-click Concede and Enter-to-save get headless tests in the fix wave. Why: the lead can't click the window without taking over Zach's screen. If wrong: Zach meets a broken click and flags it.
- **Final fix wave** (opus high, one worker): dispatched for:
  - Important 1: a fixed row for no-card options, a scrollbar, wheel scrolling, a test and a re-shot
  - minor 1 (R16 doc), 2 (`hand_count − known` backs), 3 (resolving-card why-not), 4 (`Board::boxes`/`find`), 5 (comment), 6 (`Session::file_name`)
  - headless Concede and Enter tests
  - the cases README note on `RandomBot`
  - README additions, with the known limits
- **Deferred to Task 6:** `latest_unfinished` offering a file whose resume fails. Fix it with the first rules fix.
- **Final fix wave** (opus high): DONE. All 10 items are in.
  - **End turn:** no-card options sit in a fixed row. The card list has its own scrollbar, hidden with no overflow, and wheel hand-off to the panel. Every hidden-card test passes.
  - **Tests:** Bevy-free 464/0/1 (+2 why-not tests). App 30 (+4 UI tests). Clippy clean. `engine/` is 6.2 GB. Mutations saved in `ff-mutations.txt`.
  - **Re-shot:** the lead looked at it. End turn is at the top of Your move.
  - **Concerns:**
    - Two thin scrollbars side by side when both the list and the panel overflow.
    - The "known" tag hasn't been seen in a shot.
    - The wheel hand-off is proven only headless.
    - `TextInput` has no submit event, so the Enter test sends a real Enter key.
- **Fix-wave re-review** (sonnet high): running on `snap-fixbase` → `snap-ffix`.
- **Fix-wave re-review** (sonnet high): all 10 addressed, no new breakage. The hidden-card paths, the backs-plus-known count and the `Board::boxes`/`find` routing were checked.
  - **Cosmetic, deferred:**
    - The "known" chip may overlap the power number.
    - The hidden scrollbar keeps about 10 px.
    - Two bars side by side.
    - The wheel hand-off's first windowed use is Zach's.
- **Lead's own check on the final code:** Bevy-free 464 passed, 0 failed, 1 ignored over 48 binaries. App 30 passed, 0 failed. `engine/` 6.2 GB. `play.sh` executable. The replays were run on this tree by T6 (exit 0 with E1's counts); the fix wave didn't touch core.
- **E2 built and handed to Zach (Task 6 step 3).** Steps 4–6 wait on Zach's play-test: fix what Zach finds, the E2 report with the differences table, and sign-off. The workspace `scratchpad/e2/` is kept for Task 6's reviews.
- **Main chat (2026-11-14):** the sim is free again (Rocks training finished at 500). The sim copy was reinstalled with `bridge/PutBack.cs`:
  - At FinalizeTopDeck, AI seats are now offered Finalize plus one click per unplaced look card. Human seats still get only Finalize.
  - States gain `placed` and `to_top` at those steps.
  - The Python inputs are now version 3 (F_TOK 17).
  - **Effect on the engine:**
    - The two Python-backed engine tests still pass (`conform --test reveals` 3, `simfmt --test log` 13).
    - E2 doesn't use the sim.
    - `simfmt::SeatRules::filter` still drops put-back Picks for AI seats, as the old bridge did. That stays right for the 1,000 existing recordings.
  - **Carried to E3/E4:**
    - Before any new recording batch, and for E4's bridge worker, make the AI-seat rule depend on the bridge version (offer the clicks), and export `placed` and `to_top`.
    - D003's excuse then applies only to recordings made before PutBack.

## Task 7: the playmat board (Zach's redesign, 2026-11-14 evening)

- **Zach's play-test, round 1:** two short games (`1794704781-rocks-vs-buggy_user.json` conceded after 1 choice; `1794704800-buggy_user-vs-rocks.json` left after 6). No flags. Zach didn't like the board: DON!! can't be seen, wants the Leader in the middle, the deck above the trash, drag-to-order put-backs and buttons beside the action. Zach asked to copy the sim's screen; the lead declined (it's the sim's own design) and offered our own table instead. Zach shaped it over three sketches (the third laid out like a real table, from a match video Zach sent) and said "Build it".
- **Ruling R19.** The board becomes two playmats as in the approved sketch (Task 7 in the plan). It's Zach's design, drawn in our own plain style; nothing is taken from OPTCGSim's screen, so the Look constraint still holds. If wrong: the layout is reworked again; rules code is untouched.
- **Ruling R20.** One more read-only core call (the put-back cards left and their direction), beyond Task 1's three. Why: the order and direction live only in core's running effect, and reading them from button labels would break silently. If wrong: core changed for a UI need; both replays are re-run to prove nothing moved.
- **Ruling R21.** R16 is replaced: every option has exactly one button on screen, beside the card it names or in the center prompt (End turn at the end of the hand row). A test walks random games to prove no option is unreachable. If wrong: an option Zach needs is hard to find; the fallback button in the center prompt covers cards drawn nowhere. *(Part 1 of the board redesign replaced or amended this ruling: see "Rulings after the board redesign, part 1" at the end of this ledger.)* *(Part 2 of the board redesign replaced or amended this ruling: see "Rulings after the board redesign, part 2" at the end of this ledger.)* *(Part 4 of the board redesign amended this ruling: see "Rulings after the board redesign, part 4" at the end of this ledger.)*
- **Ruling R22.** In the put-back row, left goes nearest the top and right ends at the very bottom. If wrong: Zach expects the reverse and the labels and mapping are swapped. *(Part 2 of the board redesign replaced or amended this ruling: see "Rulings after the board redesign, part 2" at the end of this ledger.)*
- **Python-backed tests skipped while the main chat trains (from 2026-11-14 ~7 pm until it says the sim is free, expected about 4–5 am on 2026-11-15, after a hunter run against Rocks@600):** `optcg_conform --test reveals` and `optcg_simfmt --test log` aren't run until the main chat says the sim is free. Re-run them then.
- Worker: opus high (design-heavy Bevy UI). Reviewer: sonnet high.
- **Worker report (DONE_WITH_CONCERNS):** Bevy-free 451 passed (Python tests skipped), app 37 passed, both clippies clean, both replays exit 0 with E1's counts, `--check-cases` exit 0, `engine/` 6.4 GB, four shots made. Concerns: the app tests were written after the code (13 scripted mutations stand in as red evidence); the drag is tested headless only; one screenshot hung at exit; two judgment calls (shown cards still open a why-not menu; `to_bottom` is also true for cards already at the bottom of my deck). Report: `scratchpad/e2/task-7-report.md`.
- **Ruling: the worker's workspace-wide `cargo fmt` is undone outside the task's files.** It reformatted 39 files the brief doesn't list (cards, cli, conform, simfmt, core). The lead checked that each was exactly rustfmt's output of the base text, then restored those 39 to their base text and put `core/src/effects/mod.rs` back to the base text plus the 8-line `arranging` call. Why: the brief allows one read-only core call and no other changes outside app/play. The in-scope files keep their formatting. The review package compares against a formatted copy of the base (`snap-base7fmt`), so the reviewer sees only real changes. If wrong: nothing is lost; `cargo fmt` can be re-run any time.
- **Task review (sonnet high): spec ✅, task quality Approved, no Critical or Important.** It read `topdeck.rs` and confirmed the put-back mapping for both directions; no hidden card or stale command gets through. ⚠️ items: a real mouse drag, click-elsewhere under real picking, and 1600×1000 were checked only by hand or not at all. Full review: `scratchpad/e2/task-7-review.md`. The lead looked at the four shots: they match the approved sketch.
- **Ruling: three of the review's minors go into one fix round**, because each can hit Zach in the game they are about to play. Why: (1) `Session::arrange` keeps looping after `FINALIZE` or the engine's auto-finish; if a second put-back for me opens at once, its `expect` panics and the app crashes mid-game. (2) The tucked attached DON!! show only 8 points and are nearly invisible, and "I can't see my don" was Zach's first complaint. (3) A card drawn twice (resolving and on the mat) opens two menus. If wrong: one short extra round.
- Task 7: minor (deferred): no test for the put-on-top direction (no card in the two decks puts cards on top; mapping checked by reading `topdeck.rs`).
- Task 7: minor (deferred): the `at_bottom` label check says "bottom" when the deck is exactly the cards left (label only).
- Task 7: minor (deferred): trash-list cards and the Trash pile's top card have no uid, so they get no menu or why-not (their options still get buttons through the tray or the fallback).
- Task 7: minor (deferred): End turn is found by the engine's label "End turn" (`buttons.rs`); `end_turn_sits_at_the_end_of_the_hand_row` would catch a change.
- Task 7: minor (deferred): `ui_tree.rs` grew about 700 lines; `mat.rs`, `board_ui.rs` and `panel.rs` are near split size.
- Task 7: fix round 1/5 (3 addressed, 0 open: `Session::arrange` stops at the end of its own put-back and can't panic; attached DON!! peek 12 pt in amber with an outline; a card drawn twice opens one menu; snapshots snap-t7..snap-t7f1). Re-review (sonnet): all addressed, no new breakage. It also confirmed from Bevy 0.20.1's source that a real click on empty table space reaches the menu-close system (every visible UI node is pickable; the board covers the window). The worker's run: Bevy-free 454 passed, app 38 passed, both clippies clean. An API error (expired SSL certificate) cut the worker's turn off once; it was resumed and finished. Remaining concerns: the arrange fix is tested on its extracted rule (`next_placement`), since no game in 2,400 had back-to-back put-backs for me; DON!! visibility is checked by screenshot only.
- **Lead's check after fix round 1 (2026-11-15):** Bevy-free 451 passed earlier (after the format restore; the worker's run after the fix: 454); app 38 passed; play 79 passed; both clippies clean; replays exit 0 with E1's counts (1,000 recordings: 201,950 of 202,107 matched, 26 left on D020; 24 saved games: 3,562 of 3,562); `--check-cases` 0 cases, 0 failed; `engine/` 6.4 GB. The Python-calling `reveals` and `log` tests are still skipped until the main chat frees the sim.
- Task 7: complete (snap-base7..snap-t7f1, review clean after 1 fix round, 5 minors deferred).

## Task 8: the board, round 2 (Zach's play-test of the playmat, 2026-11-15)

- **Zach's play-test, round 2:** one full game, `1794778334-buggy_user-vs-rocks.json`; Zach won. No flags. Feedback in chat: drop the zone boxes, say "Mulligan", say what each effect step does (trash vs play), symbols for can't-attack, negated and Blocker, bigger cards, give several DON!! at once, and a reported bug (Alvida → Crocodile & Mihawk asks to play a card).
- **The Alvida report, checked:** at move 77 the engine offered only "Done choosing" for Crocodile & Mihawk's play step, and correctly left out Mohji and Cabaji ({Cross Guild}, cost 4). The official EB05 Q&A for Alvida says exactly this, so it is not a rules bug: the pointless prompt is. Handled as R28 plus a case that pins the rule.
- **Ruling R23.** The zone boxes and names go; cards sit on the plain mat. Piles keep their counts. Replaces the "outline + name" part of Task 7. If wrong: names come back as faint text.
- **Ruling R24.** The engine's "Redraw 5 cards (once)" is shown as "Mulligan", renamed in `optcg_play`; core's label is unchanged. If wrong: one label.
- **Ruling R25.** One more read-only core call describes the current effect step (action, zone, count, filter), so the prompt says "trash 1 card from your hand" and buttons say "Trash X" / "Play X". Fallback: "Choose X" plus the effect text. Replays re-run. If wrong: core gained a UI-only call; it changes no behaviour.
- **Ruling R26.** Status symbols drawn on cards for can't-attack (from an effect), effects negated and Blocker; our own simple badges, explained in the menu and Card section. Read-only core access for the facts the board lacks. If wrong: symbols are redrawn. *(Part 1 of the board redesign replaced or amended this ruling: see "Rulings after the board redesign, part 1" at the end of this ledger.)*
- **Ruling R27.** DON!! are given in one go: a count picker and one "Give N DON!!" button in the card's menu; `Session::give_don` plays that many "Give 1 DON!!" moves, each recorded. If wrong: back to one at a time.
- **Ruling R28.** When my decision's only option is the "Done choosing" of a card choice, the board plays it for me and logs it, whatever the only-choice toggle says. Never for the bot, never when another option exists. If wrong: Zach sees one fewer prompt than the sim would show. *(Part 2 of the board redesign replaced or amended this ruling: see "Rulings after the board redesign, part 2" at the end of this ledger.)*
- **Ruling R29.** Every card at least 25% taller at 1280×800, with the room from the removed boxes and tighter rows; the table still fits with no scrolling. If wrong: sizes are tuned again after Zach plays.
- Worker: opus high (design-heavy UI plus a core read-only call). Reviewer: sonnet high. The Python-calling tests stay skipped until the main chat says the sim is free (it isn't running at 15:45, but it hasn't said so).
- **The skipped Python-calling tests, re-run (2026-11-15 ~15:50, after the main chat said the sim is free):** `optcg_conform --test reveals` and `optcg_simfmt --test log` both exit 0, 16 passed in all (the 16 skipped since 2026-11-14 evening). This covers Task 7's code plus whatever Task 8 had changed by then; the lead's Task 8 check runs them again.
- **Worker report (DONE_WITH_CONCERNS):** Bevy-free 482 passed (Python tests included, the sim being free), app 43, both clippies clean, both replays with E1's counts, `--check-cases` 1 case 0 failed, `engine/` 6.8 GB; shots t8-midgame, menu, step, step-play, symbols, putback, showall. Core: `cant_attack` made `pub` (body unchanged), plus the read-only `effect_step` / `EffectStep`. New: `crates/play/src/step.rs` (step words, type names inferred from card data), `Session::give_don`, the Alvida case `playtests/cases/alvida-stops-crocodile-mihawk-playing.json`. Some app tests came after their code; 6 mutations all red (`t8-mutations.txt`). Report: `scratchpad/e2/task-8-report.md`.
- **Ruling: the edit to `crates/cli/tests/cli.rs` outside the listed files stands.** The new case broke a test that pinned "0 cases". If wrong: a test outside scope changed; its assertion is weaker (see the minor below).
- **Task review (sonnet high): spec ✅, Approved, no Critical or Important.** `effect_step` is pure and returns `None` for the wrong seat or an unknown source. R28's auto-play only acts on my decision, is recorded, and can't loop or go stale. `give_don` has no panic path. End turn is now found by `Action::EndTurn`, which closes Task 7's deferred label minor. The lead looked at all the shots.
- Task 8: minor (deferred): `step.rs` `type_name` matches types as substrings ("Rocks Pirates" inside "{Former Rocks Pirates}"); match the braced `{type}` instead. Not hit by the two decks.
- Task 8: minor (deferred): `Deed::of` words a step by one deed and ignores side fields (draw, rest self).
- Task 8: minor (deferred): the auto-played "Done choosing" after some picks logs "no card can be chosen", which is slightly wrong in that case.
- Task 8: minor (deferred): `give_don` returns `Err` after some gives if `apply_move` fails midway (practically unreachable).
- Task 8: minor (deferred): `layout.rs` doesn't assert the prompt stays inside the gap between the mats; taller prompts can cover mat edges (no card).
- Task 8: minor (deferred): `cli_check_cases_defaults_to_the_saved_cases_folder` now counts the folder's own files; pinning "1 case" would be sharper.
- Task 8: minor (deferred): no direct test for the verb labels' "known" check (no effect in either deck picks a hidden card).
- Task 8: minor (deferred), seen by the worker, not from this task: the Card section prints "[Trigger] [Trigger]" for some cards (seen on Gravity Blade Raging Tiger).
- Task 8: minor (deferred): `playtests/cases/README.md` doesn't say a case's `AfterChoosing` now sees the board's words ("You: Mulligan").
- **Lead's check (2026-11-15):** Bevy-free 482 passed, 0 failed, 1 ignored (52 binaries, the Python tests included); app 43 passed; both clippies clean; replays exit 0 with E1's counts (201,950 of 202,107, 26 on D020; 3,562 of 3,562); `--check-cases` 1 case, 0 failed; `engine/` 6.8 GB.
- Task 8: complete (snap-base8..snap-t8, review clean, 9 minors deferred). Handed to Zach for play-test round 3.

## Task 9: choices beside my hand (Zach's ask, 2026-11-15)

- **Zach's ask, after Task 8:** "the cards shown in the middle should be larger too". The strip between the mats (about 80–97 points at 1280×800) can't hold hand-size cards. Asked where a bigger panel should go; Zach first picked "over the bot's side", then asked instead for the cards to sit next to the hand "similar to the sim", so hand, board and search all show, and the bot's searches don't need to show.
- **Ruling R30.** While I decide, the tray, the resolving card and my put-back sit in my hand row, right of the hand, at hand size, with menus like hand cards (no buttons under cards). The open trash list sits there too. The strip keeps words, prompt buttons, the battle line, the hidden lists and the bot's resolving card. Only the placement idea follows the sim, at Zach's request; the look stays our own (constraint "nothing else copied" otherwise holds). If wrong: the groups move back to the strip.
- **Ruling R31.** While the bot decides, nothing of its effect shows beside my hand; its resolving card stays small (43×60) in the strip; the log carries what it revealed. If wrong: Zach misses a bot reveal that the log already states.
- **Ruling R32.** Done in the app only; `Board`, `optcg_play` and core don't change, so saved games, cases and CLI views stay the same. If wrong: none; a later task can move the rule into `Board`.
- Base snapshot: `snap-base9`. Worker: opus high (Bevy layout with judgment calls). Reviewer: sonnet high.
- **Worker report (DONE_WITH_CONCERNS):** app 47 passed (43 + 4 new), Bevy-free 482 passed (Python included; the sim wasn't running), both clippies clean, `--check-cases` 1 case 0 failed, `engine/` 6.8 GB; 9 mutations all red (`t9-mutations.txt`). Only `optcg_app` and the README changed (new `crates/app/src/beside.rs`). Choices: when the row is full the hand's cards overlap. Concerns: overlapped hand cards hide their top-right symbols (the menu and Card section still say them); End turn's width under a full row isn't pinned by a test; the new "prompt inside the gap" check already passed before; put-back cards show a green outline but drag rather than open a menu (as in Task 8); at game over a resolving card shows small in the strip. Shots t9-search, step, putback, trash, bot, bighand; the lead looked at them and they match the brief. Report: `scratchpad/e2/task-9-report.md`. Review package: `t9-pkg.diff` (snap-base9..snap-t9).
- **Task review (sonnet high): spec ✅, quality Changes needed, 0 Critical, 2 Important, 6 Minor.** Important 1: the row's minimum widths grow with window height but the table is 76% of window width, so in a window less than about 1.5 times as wide as it is tall (for example 1280×1000) resolving + tray + open trash + End turn overflow, and the right end is clipped and can't be reached; every layout test is at 1280×800. Important 2: a put-back of 5 cards (common: Cross Guild looks at 5 and all 5 can go back) needs about 573 against about 540, so it scrolls and a drag can't reach a hidden card. No weakened tests; hidden-card, one-button, one-menu and stale-serial paths untouched. Review: `scratchpad/e2/task-9-review.md`.
- **Ruling: Minors 1 and 5 go into fix round 1 with the two Importants**, because the new tall-window tests touch the same code: Minor 1 (End turn's no-shrink isn't pinned by a test) is pinned by checking End turn stays reachable; Minor 5 (the four counts share one assert) is a one-line split. If wrong: a slightly bigger fix diff.
- Task 9: minor (deferred): overlapped hand cards hide their top-right status badges (the menu and Card section still say them).
- Task 9: minor (deferred): at game over mid-effect, the resolving card shows small in the strip with a menu that has no options; not in the README.
- Task 9: minor (deferred): put-back cards show the green outline, but a click does nothing (they drag); more noticeable at hand size.
- Task 9: minor (deferred): the give-way order relies on flex-shrink weights 1e6/1e3/1 acting as priorities; covered only by walked games.
- The lead's background check of the pre-fix code was stopped, since the fix round changes the code.
- **Fix round 1 worker report (DONE_WITH_CONCERNS):** app 49 passed (layout 7, ui_tree 24), app clippy and the format check clean, each new test red before its fix, every fix-round mutation red (`t9f1-*.txt`). Changes: the hand row grows with the window's height but no faster than its width (below 16:10 its cards stay at the 1280×800 size while the mats grow); "Resolving" is a tag on the card instead of a label beside it; the put-back's words are shorter; End turn's no-shrink line did nothing and was removed, and a check that End turn's words stay on one line at four window sizes pins it; the four counts are separate asserts; `--put-back` takes an optional card count; new shot `t9-putback4.png`. The lead's "look at 5" was wrong: Cross Guild (OP09-057) looks at 4 (checked in `data/card_text.jsonl`), so 4 is the largest put-back the playable decks make; the test uses a real 4-card put-back and measures room for a fifth (98 points spare against 75 needed at 1280×800). Concerns: with the trash list also open a put-back can still scroll (README says so); below 16:10 hand cards (69×95) are smaller than mat cards (88×122 at 1280×1024); one stale frame after a resize. Fix diff: `t9f1-pkg.diff` (snap-t9..snap-t9f1).
- Task 9: minor (deferred), seen by the lead, not from this task: the log says "You moved X from the deck to the deck" for each put-back card (seen in t9-putback4 and t8-step); it should say the card went to the bottom (or top) of the deck.
- Task 9: fix round 1/5 (4 addressed, 0 open — tall windows no longer clip the hand row; a put-back of up to 4 shows whole with room for a fifth; End turn stays whole on one line; the four counts are separate asserts; snapshots snap-t9..snap-t9f1). Re-review (sonnet): all addressed, no new Critical or Important; two disclosed minors (one stale frame after a resize; below 16:10 hand cards stay 69×95 while mat cards grow). Re-review: `scratchpad/e2/task-9-rereview-1.md`.
- Task 9: minor (deferred): the board draws one frame at the old size after a resize.
- Task 9: minor (deferred): below 16:10, hand cards stay at 69×95 while mat cards grow (88×122 at 1280×1024).
- Task 9: minor (deferred): with the trash list open during a put-back, the put-back can scroll (README says so).
- **Lead's check (2026-11-15):** Bevy-free 482 passed, 0 failed, 1 ignored (52 binaries, the Python tests included; the sim wasn't running); app 49 passed (8 binaries); both clippies clean; `--check-cases` 1 case, 0 failed; `engine/` 6.8 GB. Only `crates/app/` and the README differ from snap-base9, so core is unchanged and the replays weren't re-run. The lead looked at all the t9 shots.
- Task 9: complete (snap-base9..snap-t9f1, review clean after 1 fix round, 8 minors deferred). Handed to Zach for play-test round 3.

## Task 10: the board, round 3 (Zach's play-test, 2026-11-16)

- **Zach's play-test, round 3:** one full game, `1794844682-buggy_user-vs-rocks.json`; Zach won. No flags. Feedback in chat: center the middle text; bigger attached DON!!; reorder the put-back live while dragging; an arrow from attacker to target "like in the sim"; keep the put-back by the hand but the resolving card in the middle; don't ask to block with no Blocker; status symbols in the card's middle and a little larger; pick several cards at once for steps like Alvida's trash 2, selected ones highlighted; cost-area DON!! still too small.
- **Checked in the game:** both block prompts (before moves 43 and 75) offered only "Don't block", and none of Zach's Characters had [Blocker]. The Alvida that trashes 2 is ST25-001; the two picks were made one at a time. The log also shows "from the deck to the deck", "Bot: Choose ButtonChoiceType.ConfirmRevealedCard", "DON!! given to your opponent cards went back" and two game-over lines.
- **Ruling R33.** The strip is centered across the table and every line in it is centered. If wrong: alignment only.
- **Ruling R34.** The resolving card goes back to the strip for both seats (SHOWN size or larger if it fits), beside the centered words; the tray, the put-back and the trash list stay beside the hand. This reads Zach's "the resolution part in the middle" as the card tagged "Resolving". Amends R30 and R31. If wrong: the tray moves back to the middle too, one more round.
- **Ruling R35.** The put-back row reorders live while a card is dragged; letting go keeps the shown order. Put-back cards lose the green outline. If wrong: drag feel only. *(Part 2 of the board redesign replaced or amended this ruling: see "Rulings after the board redesign, part 2" at the end of this ledger.)*
- **Ruling R36.** An arrow from the attacking card to the attacked card while an attack is declared, both seats, in the attacker's side colour, not clickable. Only the arrow idea follows the sim, at Zach's request; the look is our own. If wrong: one overlay to restyle or remove.
- **Ruling R37.** When my only option is "Don't block", the board plays it for me with a log line, as R28 does for "Done choosing". Never for the bot or when another option exists. Done in `optcg_play`. If wrong: Zach sees one fewer prompt than the sim.
- **Ruling R38.** Status symbols move to the middle of the card picture at about 1.5 times the size (26 points), without covering power or counter. If wrong: placement only. *(Part 4 of the board redesign amended this ruling: see "Rulings after the board redesign, part 4" at the end of this ledger.)*
- **Ruling R39.** Steps that pick 2 or more cards are picked by selecting cards (highlighted) and one send button naming the action and count; `Session::choose_many` is all or nothing (checked on a copy of the game first), each pick a recorded move. Single picks keep menus. If wrong: back to one at a time. *(Part 2 of the board redesign replaced or amended this ruling: see "Rulings after the board redesign, part 2" at the end of this ledger.)*
- **Ruling R40.** Cost-area DON!! at least 76 points tall at 1280×800 (from 55), overlapping when many, with the active and rested counts in words; the attached DON!! peek at least 20 points (from 10) with a count as large as the power number. If wrong: sizes tuned again.
- **Ruling R41.** Log lines and labels are reworded in `optcg_play` (put-back, the reveal confirm, DON!! returning, one game-over line); core's `Event::describe` stays. Closes Task 9's "deck to the deck" minor. If wrong: words only.
- Base snapshot: `snap-base10`. Worker: opus high (design-heavy Bevy UI plus play logic). Reviewer: sonnet high. Brief: `scratchpad/e2/task-10-brief.md`, also appended to the plan.
- **Worker report (DONE_WITH_CONCERNS):** Bevy-free 492 passed, 0 failed, 1 ignored (Python included; the sim wasn't running); app 57 passed; both clippies, the format check and `--check-cases` (1 case, 0 failed) clean; `engine/` 6.8 GB. Every new test red first (compile red, stub red or one of 32 mutations; two mutations that first stayed green exposed a vacuous test and a too-shallow fan, both fixed). Core unchanged. New in play: `Session::at_once` (R28 + R37), `choose_many`, `picks_fit`, `ManyPicks`, the R41 wording. Sizes at 1280×800: cost-area DON!! 54×76 (from 39×55), attached DON!! 30×42 peeking 20 (from 21×29 and 10), DON!! count 13 pt, symbols 26 with a 19-pt glyph (from 17 and 13), resolving card in the strip 60×83 for both seats, arrow line 9 with a 28×32 head. Calls: the cost area sits beside the Leader's column (left on my mat, right on the bot's) with the Leader's DON!! peeking into its row, so the mats keep 269 points; the bot's attached DON!! peek out above its cards; the counter chip reads "+1000" in amber on hand cards only; the grab cursor marks put-back cards; "Bot: Confirm the reveal" (not "revealed card", which the simple-log filter would treat as a reveal). Concerns: `ManyPicks::most` is greedy; the grab cursor isn't testable headless; the arrow lags one frame; the disabled send button isn't greyed. Report: `scratchpad/e2/task-10-report.md`. Package: `t10-pkg.diff` (snap-base10..snap-t10).
- **The lead looked at all seven t10 shots:** centered strip with the resolving card at its left; both arrows drawn with heads at the target (the middle hides under the strip, as briefed); two pink-outlined hand cards with "Trash 2 cards"; bigger DON!! with "N active · M rested"; the Blocker symbol centered, also on a fanned hand card; a put-back mid-drag with the cards shifted. Seen: with 8–10 DON!! the cost area overlaps them heavily while the right half of the bottom band stays empty; left for Zach to judge.
- **Task review (sonnet high): spec ✅, Approved, 0 Critical, 0 Important, 6 Minor.** `choose_many` is all or nothing (stale check, then a trial on a clone) and plays "Done choosing" after a short up-to-N pick; R37 acts only on my decisions with "Don't block" alone; R41 lives in play; hidden-card tests strengthened; rewritten tests not weaker in substance. Review: `scratchpad/e2/task-10-review.md`.
- Task 10: minor (deferred): `ManyPicks::most` is greedy, so a total-cost or different-names step could cap a legal bigger pick (no deck in play has one).
- Task 10: minor (deferred): `choose_many` presses the first non-Cancel button as "Done choosing" instead of matching its kind; its apply loop can `?` midway (unreachable after the clone trial).
- Task 10: minor (deferred): unselecting a card skips `picks_fit`, so in an order-dependent step the send button can look ready and then be refused.
- Task 10: minor (deferred): the "+1000" counter chip is amber like the DON!! count, and pictureless mat and strip cards lost their counter text.
- Task 10: minor (deferred): `PickError` prints Debug text; a `const` between `use` lines in `mat.rs`; one doc line over 100 columns; a slightly looser stray-words filter in `the_bots_choices_stay_off_my_screen`.
- Task 10: minor (deferred): selectable cards are checked with a game copy each on every redraw (fine at hand sizes).
- Task 10: minor (deferred), from the worker: the grab cursor isn't covered by a test, the arrow lags one frame, and the disabled send button isn't greyed.
- **Lead's check (2026-11-16):** sim not running; Bevy-free 492 passed, 0 failed, 1 ignored (54 binaries, the Python tests included); app 57 passed (8 binaries); both clippies clean; `--check-cases` 1 case, 0 failed; `engine/` 6.8 GB; the live tree matches snap-t10. Core is unchanged from snap-base10, so the replays weren't re-run.
- Task 10: complete (snap-base10..snap-t10, review clean, 7 minors deferred). Handed to Zach for play-test round 4.

## Task 11: the board, round 4 (Zach's play-test, 2026-11-17)

- **Zach's play-test, round 4:** one full game, `1794938824-buggy_user-vs-rocks.json` (166 moves); Zach won ("the bot's Life ran out"). No flags. Feedback in chat: DON!! still small, may overlap like the sim; the Life stack should reach higher, since the Characters don't come that far left; the trash list cuts off after two cards with no clear way to scroll; the Characters are so centered there is room left and right for the Deck, Life and Trash.
- **Checked on the Task 10 board** (`t10-don.png`, `t9-trash.png`): three-row mats whose outer columns are only as wide as Life and the Deck; Trash and DON!! deck at `SMALL` (39×55); cost-area DON!! 54×76 against 69×95 mat cards; the Life stack spreads at most 24 points; the trash list is the first part of the hand row to give way, down to one or two cards, scrolled only by the wheel.
- **Ruling R42.** Each mat becomes two rows (Characters; the Leader row with the Stage on one side and the Cost area plus DON!! deck on the other) with full-height outer columns of equal width: Life on the left of my mat, Deck over Trash on the right; the bot's mat turned around. Amends R40's placement and the old three-row grid. If wrong: the grid goes back, one round. *(Part 1 of the board redesign replaced or amended this ruling: see "Rulings after the board redesign, part 1" at the end of this ledger.)*
- **Ruling R43.** One mat-card size for everything on the mats, as large as fits with both mats no taller than today at 1280×800 (expect about 80×110, at least 77×106); hand cards keep their size. Reads Zach's "so much more room" as room to grow the mat cards, not only to move piles. If wrong: one constant back to 69×95. *(Part 1 of the board redesign replaced or amended this ruling: see "Rulings after the board redesign, part 1" at the end of this ledger.)*
- **Ruling R44.** Cost-area DON!! at the mat-card size, overlapping in a fanned row when they don't fit (each shows at least 14 points with 10), counts in words kept. Only the overlap idea follows the sim, at Zach's request. Amends R40's 76-point floor upward. If wrong: sizes only.
- **Ruling R45.** Life lies sideways up the outer column, spread over at least 85% of the mat's height with 5 Life; the top card whole at the outer end; up to 8 fit. If wrong: the spread only. *(Part 1 of the board redesign replaced or amended this ruling: see "Rulings after the board redesign, part 1" at the end of this ledger.)*
- **Ruling R46.** The trash list leaves the hand row and becomes a viewer: a panel over the mats (never the top bar, hand row or right column), every card at hand size in wrapping rows, at least 30 whole at 1280×800, scrolling up and down with a scrollbar beyond that; Close, Escape, or the same pile closes it; the other pile switches it. Amends R30 for the trash list only. Closes Task 9's "trash list open during a put-back" minor. If wrong: the viewer moves, the hand row is untouched. *(Part 1 of the board redesign replaced or amended this ruling: see "Rulings after the board redesign, part 1" at the end of this ledger.)* *(Part 2 of the board redesign replaced or amended this ruling: see "Rulings after the board redesign, part 2" at the end of this ledger.)*
- Base snapshot: `snap-base11`. Worker: opus high (layout-heavy Bevy UI). Reviewer: sonnet high. Brief: `scratchpad/e2/task-11-brief.md`, also appended to the plan.
- Worker dispatched (opus, poteto-agent, id a5c30a7b5b019b46c) on snap-base11; report to `scratchpad/e2/task-11-report.md`.
- Sim hold (2026-11-17): the main session took the sim for its Python sim tests (about 10 minutes). The worker was told to leave out the two Python-calling targets until the lead says the sim is free.
- Sim free again (main session's sim suite: 34 passed, 2 skipped); the worker was told it may run the Python-calling targets after its own pgrep check.
- **Worker report (DONE_WITH_CONCERNS):** app 61 passed (6 new tests, each red first; 15 of 17 mutations red, the two greens redone and red); Bevy-free 492 passed, 0 failed, 1 ignored (the two Python targets run after the sim was freed, `pgrep` empty); both clippies and the format check clean; `--check-cases` 1 case, 0 failed; `engine/` 7.5 GB. Core and play unchanged; `Cargo.lock` unchanged (the app's dev-dependencies turn on the existing `testing` features of core and play, so a second build of those crates sits in `target/release`, about 0.7 GB). Sizes at 1280×800: mat cards 80×110 (from 69×95; Trash from 39×55); outer columns 110 and 110; one mat 263 (from 269), both 526 (from 538); gap 91–107 (from 79–95); hand row 95. Calls: the viewer covers both Characters rows and the gap but leaves both Leader rows (and so both Trash piles) in view, so it hides the center prompt while open; the mats have their own scale (window height, capped so five sideways Characters fit between the outer columns; 1.196× at 1280×1000, unchanged at 16:10); Life slots of 80 that give way, so 1–3 Life sit whole at the outer end; the Cost area's words sit in the band; the game's end closes the viewer. Removed `the_wheel_scrolls_a_long_list_sideways` (only the trash list ever gave way) and the grid-cell `the_table_is_laid_out_as_mats` (replaced by a geometric one). New shot flags `--trash [bot]`, `--trash-cards N`, `--scroll-trash`, `--cost-don N`, `--size WxH`. Concerns: no `t11-trash-end.png` (no random game passes 36 trash cards, what the viewer holds unscrolled); the viewer hides the prompt's buttons until closed; the sideways scroll beside the hand is kept but now untested; hover in the viewer untested; the 14-point DON!! floor is close (about 14.4 in the tightest case). Report: `scratchpad/e2/task-11-report.md`. Package: `t11-pkg.diff` (snap-base11..snap-t11).
- **The lead looked at the four t11 shots:** two-row mats with Life fanned up the full outer column (5 Life on mine), Deck over Trash at full card size on the far side, both Leaders centered; cost-area DON!! at card size, fanned with the last whole beside the Leader (10 on the bot's side in t11-don, 5 side by side on mine); the trash viewer with 31 cards in 3 rows of 12, title and Close, both Leader rows in view; at 1280×1000 the mats grow and the gap between them is tall and mostly empty. Seen, not from this task: the top line says "The bot holds 1 cards".
- **Task review (sonnet high): spec ✅, Approved, 0 Critical, 0 Important, 7 Minor.** The mat rewrite is parametrized by `whose` with no duplicated layout; tests assert geometry (uncovered strips via `ComputedStackIndex`, outer-column order, Leaders within 2 points of the middle, the viewer clear of the top bar, hand row, right column and Trash piles); before-numbers pinned with their source; old tests rewritten, not weakened; hidden-card rule unchanged (the viewer reads only the public trashes). Review: `scratchpad/e2/task-11-review.md`.
- Task 11: minor (deferred): ten DON!! are tested only at 1280×800 (14.4 against the 14-point floor); at windows narrower than 16:10 the Cost area grows less than the cards, so the strips thin (the reviewer's estimate at 1280×1000 is about 4 points, not measured; the lead's own estimate is about 11). Zach's 16:10 window scales evenly.
- Task 11: minor (deferred): the sideways wheel scroll beside my hand (`SideList`, `SideScroll`, `scroll_sideways`, about 40 lines) is kept with no test; only a tray of 9 or more cards could reach it.
- Task 11: minor (deferred): no shot of the viewer scrolled to its end. No random game passes 36 trash cards, the shot tool's `--size` stops at 1280×800 (the lead tried 1024×800), and the scroll is covered only by the test with a built 50-card trash.
- Task 11: minor (deferred): the viewer covers the center prompt and its buttons ("No counter", "Next bot move") until Close or Escape; the README doesn't say so. Told to Zach directly.
- Task 11: minor (deferred): `follow_row_scale` keeps its old name though it now keeps the mats' scale too.
- Task 11: minor (deferred): the app's tests now build positions with core's and play's `testing` builders (README says so); app code still reads only `Board` and session calls.
- Task 11: minor (deferred): `remember_scroll` keeps the first changed list; a side switch in the same frame as a scroll could store a stale position for the new side.
- Task 11: minor (deferred), seen by the lead, not from this task: the top line says "The bot holds 1 cards".
- **Lead's check (2026-11-17):** sim not running; Bevy-free 492 passed, 0 failed, 1 ignored (54 binaries, the Python tests included); app 61 passed (8 binaries); both clippies clean; `--check-cases` 1 case, 0 failed; `engine/` 7.5 GB; the live tree matches snap-t11. Core and play are unchanged from snap-base11, so the replays weren't re-run.
- Task 11: complete (snap-base11..snap-t11, review clean, 8 minors deferred). Handed to Zach for play-test round 5.
- Sim hold (2026-11-17, after Task 11): the training session took OPTCGSim for about 5–6 hours (the 100-update rocks_v3 run with the ranked pull: test suites, then the run, then the report). Don't launch the sim, and leave out the two Python-calling targets (`optcg_conform --test reveals`, `optcg_simfmt --test log`), until it says the sim is free. The test board (`play.sh`) doesn't use the sim, so play-test round 5 can go ahead; its build runs under `nice -n 10`.
- Sim free again (2026-11-17): the training run stopped early at update 610 when its safety check tripped. The Python-calling targets may run again after the usual `pgrep -f OPTCGSim` check. The training session may take the sim later for an hour-long report and will message before it does.
- Sim hold (2026-11-17): the training session took the sim again for about an hour (the fixed-opponent report on update 610, which Zach asked for). Don't launch the sim or run the two Python-calling targets until it says the sim is free. The test board doesn't use the sim.
- Sim free again (2026-11-17): the report finished and no sim is running. Nothing more is planned on the sim; the training session will message before taking it again. The Python-calling targets may run after the usual `pgrep -f OPTCGSim` check.
- **Zach's play-test, round 5 (2026-11-18):** one short game, `1795046040-buggy_user-vs-rocks.json` (4 turns, closed at the start of turn 5, no result, no flags). Feedback in chat: doesn't like the DON!! beside the Leader (R42/R44's Cost area in the Leader row); the bot's hand is too small, and its count matters ("so I can determine how much counter they might have in hand so I can calculate my swings"); asked whether the hands should sit off to their own side like the sim instead of under the board. Design is open with Zach; the lead asked for a sim screenshot of where the hands sit (no local picture of the sim's in-game screen exists, and the lead won't launch the sim to look, since that writes to its protected folder).
- Sim hold (2026-11-18): the training session took OPTCGSim for about 6–7 hours (ranked training rerun from update 600 on the fixed examples: the sim suite, then 100 updates, then the report). Don't launch the sim or run the two Python-calling targets until it says the sim is free. Zach was told that a new sim screenshot should wait for the release too; an old screenshot or a match-video frame is fine.
- **Zach (2026-11-18):** the training uses two sims and the Mac runs up to four, so the lead may take one sim for the design. The lead waited until the training's sim tests ended (`test_train_smoke` kills the newest `-optcgWorker 0` sim, which could have hit ours), then played one random game in a window of the patched sim copy with the sim's own per-turn screenshots (`scratchpad/e2/sim_look.py`, through `tests/sim/conftest.run_games`; nothing written to `runs/`, training or the protected folders). 1 game ended, 0 aborted; shots in `scratchpad/e2/sim-look/` (turn 9 is the reference). What the sim does: both hands on the left at full card size, the bot's backs top-left and mine bottom-left, the log between them; the board a narrow column in the middle; each mat three rows, with the Cost area (DON!! fanned and overlapping, DON!! deck at one end, Trash at the other) along the mat's outer edge, the Leader and Stage in the middle row, Life a column beside the Leader row; the two mats meet with no gap; turn, Concede and End Turn on the right.
- The training session saw the sim-look sim start after its tests and held its launch; "my tests finished" isn't the free signal, only its "sim is free" message is. The lead replied that the sim was already done and exited, with no watcher left. Rule from now on: no sim use, even with Zach's go for a spare sim, until the training session says the sim is free (or the lead has told it first and it agrees).

## Task 12: the board, round 5 (Zach's play-test, 2026-11-18)

- **Zach's ask:** the DON!! beside the Leader is out; the bot's hand must be easy to count (to judge its counters before a swing); the hands should sit off to their own side like the sim's. The lead sketched our version (left column: the bot's hand on top with a big count, the prompt in the middle, my hand at the bottom; two three-row mats meeting in the middle with the DON!! in an outer row; Card and Log on the right). Zach asked where searching goes; the lead answered "in the left column, right above my hand" with a second sketch. Zach: "Yes, build it".
- **Ruling R47.** Three columns: left (the bot's hand, the prompt, my hand), middle (the two mats meeting with a gap of at most 16 points at 1280×800), right (Card and Log, unchanged). The hand row and the bot-hand line go. Only the placement idea follows the sim, at Zach's request; the look stays our own. Amends R33 (prompt between the mats) and R30/R34 (choices beside my hand, the resolving card in the strip). If wrong: one more layout round; rules untouched. *(Part 1 of the board redesign replaced or amended this ruling: see "Rulings after the board redesign, part 1" at the end of this ledger.)*
- **Ruling R48.** The bot's hand: a back per card at hand size or larger (overlapping when they don't fit), known cards face up with a "Known" tag, the count as a number at `style::TITLE` or larger with "1 card"/"N cards" words. Show-everything shows its faces. Closes Task 11's "1 cards" minor. If wrong: size or place of the count only.
- **Ruling R49.** My hand at the bottom of the left column at hand size; overlapping, then two rows; every card shows at least 24 points of its own width with up to 10 cards at 1280×800. If wrong: Zach finds big hands cramped; the column widens and the mats shrink a little. *(Part 1 of the board redesign replaced or amended this ruling: see "Rulings after the board redesign, part 1" at the end of this ledger.)*
- **Ruling R50.** Each mat gets a third row at its outer edge inside the middle column: the DON!! deck pile at the end nearer Life, then the Cost area (mat-card size, active then rested, fanned, words kept). The Leader row holds only the Leader and the Stage. The outer columns run the full three-row height. Ten DON!! show at least 30 points each at 1280×800 and 20 at every checked window. Amends R42 and R44. If wrong: DON!! placement again. *(Part 1 of the board redesign replaced or amended this ruling: see "Rulings after the board redesign, part 1" at the end of this ledger.)*
- **Ruling R51.** One mat-card size, as large as fits; expected about 77×106 at 1280×800, at least 74×102 (stop and report if not). Amends R43 (the mats now fill the height the hand row, the bot-hand line and the old gap gave back). If wrong: slightly smaller mat cards than round 4's 80×110. *(Part 1 of the board redesign replaced or amended this ruling: see "Rulings after the board redesign, part 1" at the end of this ledger.)*
- **Ruling R52.** The prompt (words, buttons, battle line, hidden lists, either seat's resolving card) and my choices (tray, put-back, the resolving card) sit in the middle of the left column, above my hand; my choices at hand size, two per row, wrapping. With 5 cards in my hand, a 5-card search shows whole with no scrolling at 1280×800; more scrolls vertically with the words and buttons kept in view. Put-back reads across rows and still reorders live (R35). The bot's searches still show no cards I pick from (R31). If wrong: the choices move again. *(Part 1 of the board redesign replaced or amended this ruling: see "Rulings after the board redesign, part 1" at the end of this ledger.)* *(Part 2 of the board redesign replaced or amended this ruling: see "Rulings after the board redesign, part 2" at the end of this ledger.)*
- **Ruling R53.** The trash viewer covers the middle column of both mats (between the outer columns), never the left column, the outer columns, the top bar or the right column, so the prompt stays usable while it's open. At least 30 whole unscrolled at 1280×800; the rest of R46 stays. Closes Task 11's viewer-hides-the-prompt minor. If wrong: the viewer's area only. *(Part 1 of the board redesign replaced or amended this ruling: see "Rulings after the board redesign, part 1" at the end of this ledger.)* *(Part 2 of the board redesign replaced or amended this ruling: see "Rulings after the board redesign, part 2" at the end of this ledger.)*
- Task 11 minors closed by this task's brief: the sideways scroll beside the hand (removed with the hand row unless reused and tested), `follow_row_scale`'s name, the ten-DON!! floor at other windows, the viewer hiding the prompt, "1 cards".
- Brief: `scratchpad/e2/task-12-brief.md` (also appended to the plan as Task 12).
- Base snapshot `snap-base12` (the live tree matched snap-t11 apart from the new playtest file; `engine/` 7.5 GB). Worker dispatched (opus, poteto-agent, id afcf7fd5e654ef7d9); report to `scratchpad/e2/task-12-report.md`. Told: the training holds the sim, so leave out the two Python-calling targets and never start the sim; the left column may widen a little if the 5-and-5 search doesn't fit, keeping mat cards at or above 74×102.
- **Paused (2026-11-18), Zach's ask** ("can we pause I'm about to leave campus"). The lead stopped the worker while it was still reading: no file changed (the live tree matches snap-base12), no build running, no report. To resume: resume the same worker with a message to carry on from the brief (or dispatch a fresh one on snap-base12 with the same prompt if it can't resume).
- Sim free (2026-11-18): Zach paused the ranked training at update 604 to head home; no training sim is running. The training session will message before taking the sim again when Zach resumes it. Until then the Python-calling targets may run after the usual `pgrep -f OPTCGSim` check; if the training resumes first, the worker's brief already says to leave them out.
- **Resumed (2026-11-19), Zach: "resme".** The live tree still matched snap-base12 and no sim was running. The same worker was resumed with its context, told the training is paused, and that it may run the Python-calling targets after its own pgrep check.
- Sim hold (2026-11-19): the training session took OPTCGSim for about 5–6 hours (ranked training resumed from update 604, then the report). The worker was told to leave out the two Python-calling targets again. No sim use until the training session says the sim is free.
- Sim free (2026-11-19): the ranked training stopped itself at update 610 (safety check). The training session may take the sim for an hour-long report and will message first. The worker was told it may run the Python-calling targets after its own pgrep check.
- Sim hold (2026-11-19): the training session took the sim for about an hour (the fixed-opponent report on update 610). The worker was told to leave out the Python-calling targets again. No sim use, and no tests that start one, until it says the sim is free.
- Sim free (2026-11-19): the update-610 report finished; nothing more is planned on the sim until Zach picks the next training step. The worker was told it may run the Python-calling targets after its own pgrep check.
- **Worker report (DONE_WITH_CONCERNS):** app 64 passed (every new or rewritten test red first, `t12-red-*.txt`; 18 of 18 mutations red); Bevy-free 492 passed, 1 ignored, the Python targets included (run after an empty `pgrep`); both clippies clean; `--check-cases` 1/0; `engine/` 7.5 GB. Only `crates/app` and the README changed (`beside.rs` gone, `choices.rs` new); core, play and `Cargo.lock` unchanged. Sizes at 1280×800: left column 176; mat cards 77×106; each mat 368–376 tall; gap between the mats 4; ten DON!! narrowest strips 34.5–35 (5 and 5) and 40 (10 rested), the same at 1280×1000 and 1280×1024, 50–58 at 1600×900; my hand's narrowest strip 25 (5 or 10 cards). Calls: the DON!! deck is a mat-card pile (the small pile would fall under `check_in`'s 55 floor); `PEEK` 21 so attached DON!! still peek 20; lengths rounded to whole points; `send_hover` moved into `BoardPlugin` so tests hover through real picking; End turn is the prompt's last button; the left column was not widened. Concerns: no deck the engine plays has a 5-card search, so the 5-and-5 test and `t12-search.png` use Mr. 3's 4-card search with 5 in hand (the test checks a fifth card fits the free spot) and the "bigger search" case shrinks the room instead (10 in hand and show-everything); at tall windows the mats' rows spread out (cards stay 77×106 at 1280×1000); wrapped text in centered containers overlapped twice in this Bevy version, fixed by making the prompt's containers span the column, with `check_left` asserting no overlap in the prompt. Report: `scratchpad/e2/task-12-report.md`.
- **Scratchpad loss:** macOS's temp cleaner deleted older files in `scratchpad/e2/` (`snap.sh`, `pkg.sh`, `shoot.sh`, `constraints.md`, the Task 1–6 briefs and reports, some early outputs). The snapshots survived. The worker recreated `shoot.sh` unchanged; the lead recreated `snap.sh` (same text as before), `pkg.sh` (changed-file list plus `diff -ruN -U10`) and `constraints.md` (the plan's Global Constraints and Review Focus sections). The ledger and plan live in `docs/` and are safe.
- Snapshot `snap-t12`; package `t12-pkg.diff` (snap-base12..snap-t12, 6,762 lines).
- **The lead looked at the t12 shots** (board, search, hand, trash, don, attack, tall): the left column holds the bot's backs at hand size under a big "5 cards" / "9 cards, 2 known" (known cards face up with the tag), the prompt in the middle, my hand at the bottom (5 overlapping in a row, 6–9 in two rows); the mats meet; each mat's outer row holds the DON!! deck and the fanned DON!! with the words over them; Life up the outer column, Deck over Trash; the search shows the resolving card and 4 searched cards two per row above my hand with Done choosing; the attack's arrow joins attacker and target with the battle line in the left column; the trash viewer covers only the middle of the mats with both piles and the prompt in view ("1 card", "Your hand is empty"); at 1280×1000 the mats' rows spread out. Seen: in a one-row hand of 5, each card's power number is cut to its first digits (the card itself shows on hover).
- Task reviewer dispatched (sonnet, general-purpose, id a028e60e1dcf9a5af) with the brief, the report and `t12-pkg.diff`; review to `scratchpad/e2/task-12-review.md`.
- **Task review (sonnet): spec ✅, Approved, 0 Critical, 0 Important, 8 Minor.** The 4-card search standing in for a 5-card one is geometrically equivalent (three rows plus a free cell); no hidden-card leaks. Cannot-verify items: the red outputs and green counts (the lead's check re-runs the suites), six of the eight shots (the lead looked at seven of them), and a real 5-card search (none exists in the playable decks).
- Task 12: minor (deferred): `tests/layout.rs` comments still name `SHOWN` (gone) and "my hand row" for `Shape::scale`.
- Task 12: minor (deferred): `TableScale.row`, `Draw::row` and `Draw.row_scale` still say "row" though they scale the left column (only the function was renamed).
- Task 12: minor (deferred): `mat_cards_fill_the_height` doesn't check the DON!! deck pile, now mat-card size.
- Task 12: minor (deferred): `center.rs`'s header comment reads as a stitched list; rewrite in plain sentences.
- Task 12: minor (deferred): one reflowed comment line in `shot.rs` is over 100 columns.
- Task 12: minor (deferred): `card.rs`'s chips doc says only the hand shows the counter; the prompt, the trash viewer and the bot's known cards show it too.
- Task 12: minor (deferred): with 10 cards in the bot's hand the backs overlap to about 11-point strips and known cards sit last, so a known card can show only a strip and hide its counter chip. The count (what Zach asked for) is unaffected; listing known cards first is the likely fix if Zach notices.
- Task 12: minor (deferred), seen by the lead: in a one-row hand of 5, each card's power number is cut to its first digits.
- **Lead's check (2026-11-19):** sim not running (`pgrep` empty); Bevy-free 492 passed, 0 failed, 1 ignored (54 binaries, the Python tests included); app 64 passed (8 binaries); both clippies clean; `--check-cases` 1 case, 0 failed; `engine/` 7.5 GB; the live tree matches snap-t12. Core and play are unchanged from snap-base12, so the replays weren't re-run. Outputs: `scratchpad/e2/t12-lead-*.txt`.
- Task 12: complete (snap-base12..snap-t12, review clean, 8 minors deferred). Handed to Zach for play-test round 6.
- **Sim hold (2026-11-19):** the training session took the sim for its sim test suite (about 10–20 min) and asked for no sim use until it sends "sim is free". Seen running: one headless worker. Task 12 needs no sim; Zach's play-test uses only the Bevy board.
- **Sim release (2026-11-19):** the training session sent "sim is free" (its sim tests are done, no sim running) and will message again before its training run takes the sim.
- **Sim hold (2026-11-20):** the training session took the sim for a training run (rocks_v3, updates 600 to 700, a few hours, 4 sim copies) and asked for no sim use until it sends "sim is free". Zach's play-test needs no sim.
- **Sim release (2026-11-20):** the training session sent "sim is free" (the rocks_v3 run finished at update 700, no sim running) and will message again before anything there takes the sim; a strength report may follow if Zach asks.
- **Note from the training session (2026-11-20):** Zach switched Rocks's next fix back to look-ahead ("Switch to look-ahead"). Three ranked-replay training runs didn't make Rocks stronger, so no more ranked training runs are planned on the sim. That puts E3 (Python link with seeded seat copies) next after E2 closes, per Zach's 2026-11-13 order. The look-ahead method itself stays in the training session; it will send what it needs from E3 once it and Zach have worked it out. Nothing changes for E2: it still waits on Zach's round-6 play-test.
- **E3 request from the training session (2026-11-21):** Zach approved the look-ahead design (`docs/superpowers/specs/2026-11-21-lookahead-design.md`; its "What it needs from the engine (E3)" is the binding list). The engine follows the live sim game from the first mulligan, the replay test's way, one move at a time, instead of rebuilding from each table: 30% of Rocks's choices come mid-effect, which the importer refuses. This replaces the engine spec's E3 line about loading sim tables. Reply sent with the names the E3 plan will use:
  - module `optcg_engine` from a new crate `engine/crates/py` (pyo3, abi3, Python 3.12)
  - `CardDb.load()`; `Follower(db, deck0, deck1, first, start)`, which calls `check_deck`
  - `sync(decision)` takes the bridge's whole decision dict, because the match check also compares the offered moves and the reveals; `apply(action)`, `restart(decision)`, `seat_copy(seat, seed)`, `full_table()`
  - two types: `GuessedGame` (`decision`, `apply`, `winner`, `copy`) and `FullGame` (`new`, `full_decision`, `full_table`, `full_copy`, `apply`, `winner`, `seat_copy`)
  - `step_many`, `bench`; errors `DeckRefused`, `RestartRefused`, `IllegalMove`
  - Rust tests: the replay test runs on the Follower, plus a forced break and restart
  - Import: a built wheel in `engine/target/wheels/` (maturin from crates.io), which the Python side installs with `uv pip install`; no pyproject change. A plain `uv sync` removes it.
  - E3's start is Zach's call: the plan can be written while E2 waits on his round-6 play-test; building only after he approves the plan.
- **E3 request, three more items (2026-11-21):** (9) `GuessedGame.copy()`, an exact copy with the same cards and random state; `FullGame` and `Follower` have none, only `full_copy()`. (10) A seat copy's later randomness comes only from the seed passed in: `copy.rs` already sets `copy.rng = Rng::new(seed ^ RESEED)`; E3 adds the through-Python test that changing the live game's seed leaves guessed games unchanged, move for move. (11) `FullGame.from_sim_table(db, deck0, deck1, table, first, seed)`: calls `check_deck`, refuses a table with an effect resolving, and `Follower.restart` shares it. The error is renamed from `RestartRefused` to `TableRefused`, shared by both. Timing unchanged: waiting on Zach's call on writing the E3 plan now.
- **E3 names fixed on the training side (2026-11-21):** the look-ahead plan now uses `Follower.sync(decision)`, `GuessedGame`, `FullGame`, `from_sim_table`, `TableRefused` and `IllegalMove`, so the E3 plan must keep these names. On the Python side, only `python/optcg_ai/engine_link.py`, which sits outside the look-ahead package, imports `optcg_engine`. Its leak test fails if the package names `FullGame`, calls a `full_` name or imports `optcg_engine`. It installs the wheel with `uv pip install` and reinstalls it after any `uv sync`; `pyproject.toml` stays unchanged. Nothing more is needed from it for the E3 plan.
- **Hidden-info rule from the training session, at Zach's request (2026-11-22):** this covers a card that leaves seat s's hand for anywhere but a hand.
  - If the other seat saw the leave (the card went to an open zone, or the trusted visibility flag says the other seat saw it), the viewer forgets that card only.
  - Any other leave (deck bottom, Life and so on): the viewer forgets one copy of *every* known card in that hand, floor 0, whatever card actually left. The result must not depend on which card left.
  - Python's `RevealTracker._move` had this leak and is fixed (`python/optcg_ai/reveals.py` ~114-122). In ranked games it fired through Karai Bari Island (OP09-060): 83 decisions in 68 of 4,430 games. It never fired in Zach's matchup, where the only face-down leaves are mulligans.
- **The engine has the same leak, latent (lead's check, 2026-11-22):**
  - `Game::land` (`crates/core/src/state.rs`) keeps a card's `known` when it moves into a closed zone other than a hand.
  - `send_to_deck_bottom` (`crates/core/src/effects/actions.rs`) takes cards from a hand. After a face-down move from hand to deck, the viewer keeps knowing the moved card by its real uid, and keeps every other known card in that hand. So seat copies and the board's "Known" tags would show which card was hidden.
  - No card in `decks/` (buggy_user, luffy_rg, robin_gy, rocks) moves a hand card face down to a deck or Life. A text search found only false hits: EB05-055 moves deck to Life, and OP17-039 trashes, which is public. The mulligan shuffles, and a shuffle forgets every card. So neither the board nor Zach's matchup triggers it today.
  - Ruling: fix it test-first as E3's first task, in core, by the rule above. It goes in at the point where a card leaves a hand, so seat copies, views and the board all follow from it. Why: E3's seat copies are what it threatens, and nothing triggers it before E3. Cost if wrong: a deck added before E3 with such a card would show Zach which bot card was hidden.
- **Zach's round-6 verdict (2026-11-22, relayed verbatim by the training session):** "Most of my issues with it are visual the other issue is the rust sim doesn't have the new OP18 cards. I've downloaded the new sim update 1.45b" and "So if you need it for mechanics and training you can use it and I can fix visual errors later but if you find bugs during your testing please have them fixed in the rust engine as well". No flags were filed and no visual issues were listed yet.
  - Ruling: this is Task 6 step 5's "Zach says it's good" for the mechanics, so the E2 report gets written now, with the visual issues recorded as deferred until Zach lists them. Why: Zach cleared the engine for mechanics and training, and put the visual fixes off himself. Cost if wrong: a report written early, which is cheap to redo. "E2 closed." still waits on Zach's sign-off in this chat, together with his answers on the differences table.
  - Engine bugs that the training session's look-ahead testing (Phase B, after E3) finds come here, to be fixed test-first.
- **Sim 1.45b (2026-11-22):** Zach downloaded `~/Downloads/1.45b_Mac`, which is read-only like 1.45a. The repo's sim copy and `data/cards_dump.jsonl` are still 1.45a. The training session will ask Zach before rebuilding the sim copy.
  - My reply: keep the 1.45a recordings. Don't re-dump the card data without telling me, because the engine reads it directly. Check the engine against fresh 1.45b recordings before E3's follower relies on them. OP18 needs a new dump plus a text check for each card, which is separate work and Zach's call.
- **E2 report written (Task 6 step 5, 2026-11-22):** `engine/reports/E2-2026-11-22.md`, drafted by an opus writer from the ledger and the files, then read in full by the lead.
  - It covers 7 games (425 moves; Zach won 3, conceded 1, 3 unfinished), no flags, no rules fixes (R28 and R37 were board changes), the board rounds, the 23 provisional differences with five yes-or-no questions (D005, D009, D014, D017, D023), crates and disk (7 crates, 7.5 GB), the deferred items, and E3.
  - The lead fixed the stale line in `engine/docs/differences.md`: "The three entries below are all provisional" now reads "All 23 entries below are provisional".
  - Waiting on Zach: sign-off, then the five readings, then the other 18.

- **Sim copy is 1.45b (2026-11-22).** The training session rebuilt `sim/OPTCGSim.app` from `~/Downloads/1.45b_Mac` and moved its 1.45a defaults (`make_sim_copy.sh`, `bridge/OptcgBridge.csproj`, `python/tests/conftest.py`) to 1.45b. Its sim suite passes (35, 2 window tests skipped). `data/cards_dump.jsonl` is byte-identical to before, so no engine test changes. `make_sim_copy.sh` now also marks the copy's program executable (the download came without execute bits). The sim is free again.
  - The recorder's label is now `sim-1.45b-recorder` (`engine/tools/record_sim_games.py`). I changed the test first and saw it fail; now it passes (12). The loader ignores the label, and `optcg_conform --test load` passes (7). Recordings already in `engine/recordings/` keep their 1.45a label.
  - Still on 1.45a: the board's default picture folder (`crates/app/src/main.rs:143`, `~/Downloads/1.45a_Mac`). It works while that folder stays. Changing it waits for the visual round.
  - Not done yet: the replay check against fresh 1.45b recordings, which needs sim time from the training session.

- **OP18 waits until after E3 (2026-11-22).** Zach's answer, relayed by the training session: "After E3". OP18 support means a new card dump from sim 1.45b plus a text check for each OP18 card. The training session won't re-dump `data/cards_dump.jsonl`. How the dump is made is the engine side's call when it comes up. It's noted in `docs/roadmap.md`.
- **Bridge change, not engine (2026-11-22).** Zach chose to make Rocks's decision wait non-blocking, so the sim window stays live and Concede works while Rocks thinks. The training session is doing it in `bridge/` only, and the engine is unchanged. It will message before it takes the sim for that work's tests and rebuild. The 1.45b replay check should use the bridge after that rebuild.

- **1.45b replay check (2026-11-23).** I recorded 500 games on the 1.45b sim copy with the live-window bridge, with the sim lent by the training session. It took 12 min 42 s, 0 aborted, 32 MB in `engine/recordings-1.45b`: 250 random vs random, 250 rocks_v3 vs buggy_user, all labelled `sim-1.45b-recorder`. The sim was handed back right after.
  - Replay (`reports/conform-rec-1.45b`): **483 of 500 games stop at an unexplained difference**, and only 14 play through. Every failure is a put-back of D003's three cards: OP09-056 188, OP09-057 149, OP17-050 146 (top and bottom). The recording lists one click per unplaced card next to FinalizeTopDeck, and the engine lists only Finalize.
  - Root cause: not 1.45b, and not the live-window change. The training side's put-back plan (`docs/superpowers/plans/2026-11-14-putback-ordering.md`, `bridge/PutBack.cs` written 2026-11-14 14:20) made the bridge list an AI seat's put-back order whenever 2 or more cards are left (`ActionEnumerator.Enumerate`, `aiPicksPutBacks: !forPerson`). E1's 1,000 recordings were made earlier that day (06:11-06:40), so no recording had gone through that code. `SeatRules::filter` (`crates/simfmt/src/seat_rules.rs`) still drops the engine's `Pick` options at every put-back, for both seats, as D003 described the old bridge.
  - Ruling: fix it now, test-first, in `optcg_simfmt` and `optcg_conform`. An AI seat's rules list the put-back picks, as the current bridge does and as E3's follower and seat copies need. The replayer turns them off for a recording whose AI seat never lists a put-back click, which covers the pre-change recordings. A person's seat never lists them. D003's text is updated to say so, and its status stays provisional. Why: Zach said to fix bugs found in testing in the engine, and E3's live follower would hit this at the first put-back. Cost if wrong: one small change in the replay rules, easy to undo.
  - Round 1 (worker, sonnet high): `SeatRules.put_back_picks` (`new(ai)` sets it to `ai`) and `lists_put_back_picks(rec, seat)` in the replayer, test-first, with D003's text updated. The 1.45a recordings and saved games replay exactly as before (974/26/0 and 24/0, report bodies equal). 1.45b still fails 483/500, now on the table: 473 "table: placed [PlayerTurn_Action]", 10 on Life triggers. There are no non-put-back failures.
  - The worker ran `git stash` and then `git stash pop` in `~/Work/optcg-ai`. There is a git repo at the root, though the session said there wasn't. `engine/` is untracked and wasn't touched. The training session's uncommitted bridge/python/patcher files were back at HEAD for a moment, then restored at 00:24:03 (pop clean, stash list empty, `git diff --stat HEAD -- bridge` still +689 -71). No commit. I told the training session. From now on every brief says: never run any git command.
  - Second gap: the sim keeps a put-back's deck as it was until FinalizeTopDeck. A pick only reorders `shown` (placed cards first) and counts `placed`, and the table carries `placed` and `to_top` (`bridge/StateWriter.cs`). Recording 0, decisions 5-7: the deck list is the same, and `shown` is reordered. The engine's `place_next` moves each picked card in the deck at once and drops it from `shown`.
  - Ruling: for a look-list put-back (cards being looked at in the deck), the engine defers the placement as the sim does. A pick reorders `shown` (placed first, then the rest as laid out) and records it, and `finish_arrange` moves them all. The export writes `placed` and `to_top` while such an arrangement waits, and the table comparison checks them only when the recorded table has them (older recordings lack both). Other arrangements (actions.rs, replace.rs: cards not in the deck) are unchanged. Why: the engine's table must equal the sim's at every decision for E3's live follower. CR 11-3-2 keeps looked-at cards in the deck until they're placed, and the end order is the same. Cost if wrong: a contained change in `topdeck.rs` and the export, easy to undo.
  - Checkpoint commit (2026-11-23): with Zach's yes, the training session made a local commit, 2bff1a9 on `milestone1-rocks-buggy`. It holds 282 files, has no remote, and nothing was pushed. `engine/` is left out and still untracked. When the put-back fix passes review, I tell the training session, and it commits `engine/` with `engine/.gitignore` (now also ignoring `/recordings-1.45b/`) deciding what goes in.
  - Round 2 (worker, sonnet high): a look-list put-back's placement now waits for Finalize. A pick reorders `shown` and counts `placed`; `export_state` writes `placed` and `to_top`, and the comparison checks them only when the recording has them. New tests: `crates/core/tests/put_back_table.rs` and `crates/simfmt/tests/export_put_back.rs`. Replays: 1.45a 1000 games and saved 24 games, bodies equal the last clean reports; **1.45b: 500 games, 0 unexplained, 487 clean, 13 left the rules, 104129 of 104216 matched, no new findings.**
  - Ruling on the worker's concerns: (1) `Game::wait_for_finalize(bool)` is accepted. The sim asks for a lone Finalize after the pick that leaves one card, and the engine used to finish there. The setting is off by default (board, bots, play unchanged) and the replay turns it on. **E3: the follower, FullGame and GuessedGame must turn it on.** (2) The changed expectation in `cards_buggy.rs` (`card_op09_056_...`) is accepted: no move at the Pick, all four at Finalize, same total sequence. (3) `placed` and `to_top` are hidden from the other seat, which matches the Python AI (`infofilter.py` reads them only at its own put-back).
  - Formatting churn: the `cargo fmt -p` my brief allowed reformatted whole crates (there's no `rustfmt.toml`, and the code keeps longer lines). I put back the 21 files whose only change was formatting (each one equals rustfmt of its original); the 12 with real changes stay reformatted. Lesson: briefs say "don't run cargo fmt at all". Review package: `scratchpad/e2/putback-review-package.diff` (real changes only, 1,117 lines). Reviewer: opus high.
  - Review of rounds 1-2 (opus high): spec ✅; quality: 2 Important, 7 Minor, no Critical.
    - I1: D003's table excuse could still reach an AI seat whose picks the replay plays (`apply` snapshots `ordering` at every Finalize, and `d003_table` never checks the seat), so it would hide a wrong AI put-back order. It's latent: 1.45b counts 0 D003 uses.
    - I2: the hidden-info test can't see `placed` in the other seat's copy (deleting `arr.placed.clear()` would still pass).
    - Minors: M1 two flags (`looked`, `to_bottom`) leave dead branches, so use one enum; M2 add a debug_assert in `place_group`; M3 one helper for the arranging seat; M4 stale test and doc text; M5 inline a one-caller helper; M6 rename to `set_wait_for_finalize`, move the flag onto `Game`, and document it; M7 the board's log groups a bot's put-back lines at Finalize.
  - Ruling: fix I1, I2 and M1-M6 in one round (fresh worker, sonnet high, `scratchpad/e2/putback-fix3-brief.md`; base copy `putback-r3-base/`). M7 is accepted: it matches the sim, the final lines are the same, and only the full log shows the grouping. Why fix the Minors now: they sit in the same few files, and E3 builds on this code. Cost if wrong: one more round.
  - Open for E3 and Zach's next sim games: no recording made after 2026-11-14 has a person's seat, so nothing yet checks what the new bridge writes for `shown` and `placed` while a person drags cards.
  - Fix round (sonnet high): I1, I2 and M1-M6 fixed, with no git and no cargo fmt. 9 files, about 230 changed lines. Tests, `optcg_app` release tests and both clippy runs pass. Replays: 1000/0 unexplained, 24/0, 500/0, each body equal to its reference.
    - I2's test needed a no-pick baseline before it failed with `placed.clear()` removed.
    - I1's test fails before the fix (the failure moves to decision 9).
    - The setting is now `Game::set_wait_for_finalize`, a field on `Game` that copies carry.
    - `place_next` lost its unused `ev` argument.
    - Scoped re-review: the same opus reviewer, package `scratchpad/e2/putback-fix3-package.diff`.
  - Re-review (same opus reviewer): **approved**. All eight findings are fixed, with no new Critical or Important finding. Its one new Minor: `prompts.rs` `effect_decision` still took the arranging seat from `left[0]`. The lead fixed it: `arrange_owner(&Arrange)` is now the one rule, used by `arranger()` and `effect_decision`.
  - Final check after that change: workspace 508 passed / 0 failed (56 binaries), clippy clean; `optcg_app` release 64 passed, clippy clean; `engine/` is 7.8 GB.
  - README: the 1.45b replay command, `set_wait_for_finalize`, and `recordings-1.45b/` added to the gitignore line. The E2 report's 1.45b line is updated.
  - **Put-back fix complete (review clean).** E3 carries: turn on `Game::set_wait_for_finalize(true)` after each table import, in the follower, `FullGame.from_sim_table` and `restart`; and check a person's put-back on the new bridge (no recording has one yet).
- **engine/ committed (2026-11-23):** the training session made local commit 21cd41a: 267 engine files plus this ledger, 12 MB, nothing pushed. None of target/, card-art/, playtests/*.json, recordings/ or recordings-1.45b/ is tracked, and the working tree was clean after it. `engine/` is now tracked, so its edits show as git changes. Still no git commands from this side. The training session logged the `set_wait_for_finalize(true)` requirement for its Phase B check.
- **Zach's sign-off (2026-11-23).** Asked "Do you sign off on E2?", Zach answered in chat: "Yes, sign off". The E2 report, `docs/roadmap.md` and this ledger now say E2 is done. The 23 differences are still provisional in both files: the five readings (D005, D009, D014, D017, D023) go to Zach one at a time, then the other 18. The E3 plan waits for Zach's go. **E2 closed.**
- **D005 approved (2026-11-23).** Asked whether a player whose deck runs out partway through an effect may lose right after that move, Zach answered in chat: "Yes, approve D005". The status is `approved` in `engine/docs/known_differences.json` and `engine/docs/differences.md`, and the E2 report's table says so. Nothing else changed (the status is only printed in replay reports). `optcg_conform` tests pass (105). Next reading: D009.
- **D009 overturned (2026-11-24).** Asked whether a Character counter from hand may always boost the card being attacked, Zach answered in chat: "No, ask which card", then "Yes you need to know which card so you can determine if it's worth saving or not". So the engine follows CR 7-1-3-1-1: after the counter card is trashed, the defender chooses their Leader or 1 Character, when there is more than one. A boost on the card in the battle works as today; on another card it is "+X during this battle".
  - Ruling: D009 becomes a `rule_fix` entry, like D013. The sim never asks, so the replay answers the new question with the card in the battle through one `optcg_simfmt` function, which E3's follower will call too, and counts it as D009. Its status stays provisional until Zach approves the rewritten entry with the others. Why: the replay and the live follower must answer the way the sim plays. Cost if wrong: a reworded entry.
  - Ruling: the question's labels give each card's power and mark the card being attacked (Zach's second message).
  - E3 note: on the sim, a Character counter can only boost the card in the battle. The AI's search on a sim seat must answer the question the sim's way, or it would plan moves the sim can't make.
  - Worker (sonnet high): brief `scratchpad/e2/d009-fix-brief.md`, base copy `scratchpad/e2/d009-base/`.
- **D014 approved (2026-11-24).** Asked whether the "can't attack" lock from Mr.3 and Stussy may end when the locked card's owner's next turn ends, Zach answered in chat: "Yes, approve D014". The status is `approved` in both files, and the E2 report says so. I told the D009 worker, which is editing the same two files. Next reading: D017.
  - Worker result (DONE_WITH_CONCERNS): new `Step::CounterTarget`; `sim_counter_target` in `optcg_simfmt`; D009 matcher with a per-entry engine-only answer (D013 unchanged), also used in the replay's `finish()` (saved game 1000004 ends on a counter). Playtest compat: `SavedGame.counter_asked` (missing in old files), so 3 of Zach's playtests and the Alvida case that reach the question resume as they played. Tests 520 passed; app release and both clippy runs clean; `--check-cases` 1/0. Replays: 1000/0, 24/0, 500/0 unexplained, with the same played-through, left-the-rules and matched counts; D009 used 8348, 170 and 4399 times, and the per-game Excused column rises by exactly that.
  - Ruling on its concerns: the Excused totals rising by D009's uses is expected. An old playtest resumed stays old and never shows the question: accepted, since it keeps Zach's files playing as they did. The battle card's label power includes counters already played this battle: accepted, since that is the power the defender has to beat. The lead fixed "He added" to "Zach added" in D009's entry, and "the live follower uses" to "E3's live follower will use".
  - Review (opus high): package `scratchpad/e2/d009-review-package.diff`.
  - Lead's rerun: workspace 520 passed / 0 failed (57 binaries), clippy clean; `optcg_app` release 64 passed / 0 failed, clippy clean (the worker's "24" was a miscount); `engine/` is 7.9 GB.
  - Review (opus high): spec ✅; quality 0 Critical, 1 Important, 6 Minor (`scratchpad/e2/d009-review.md`). Important 1: `counter_asked` is one flag per file, so an old playtest that is resumed and played on never asks the question, which goes against Zach's ruling for new moves (3 unfinished playtests haven't reached a counter yet). Process gap: the play test was never seen failing.
  - Ruling: fix round 1 (same worker) fixes Important 1 with `counter_asked_from: Option<u32>` (recorded moves of an old file are answered the old way, every new move asks), plus Minors 1 (`skip_counter_question` checks `counter_question()`), 2 (`finish()` answers only D009, so D013 is unchanged as the brief required), 3 (`engine_only_answer` names D013 and panics on anything else), 6 (the Resolve "why not" line at the question, and the owner in the `CounterBoosted` line), and the test part of 5. Why: they sit in the same few files, and Minor 2 breaks a brief requirement. Cost if wrong: one more short round.
  - D009 minor (deferred): the replay's gap search tries every answer to the question, not only the sim's (`gaps.rs:104`). Same design as D013, and it can't hide a table difference.
  - E3 note (from the review): `export_state` at the question leaves out the pending counter, and an import there comes back as a plain Counter step. The follower must answer the question (with `sim_counter_target`) before it exports or compares.
  - Fix round 1 (same worker): `counter_asked_from: Option<u32>`, so in an old file only the saved moves skip the question and every new move asks; Minors 1, 2, 3 and 6 fixed; new tests for old-file replay, old-file resume asking, and every playtest resuming to its move count (that one can't fail on the old code, and the new "why not" test wasn't seen failing; the rest were). The play test was seen failing once with the targets cut. Tests 526 passed, app release 64, both clippy runs clean, `--check-cases` 1/0. Replays 1000/0, 24/0, 500/0 unexplained, each body equal to its `-d009` report except the title. Scoped re-review: the same opus reviewer, package `scratchpad/e2/d009-r1-package.diff`.
  - Re-review of fix round 1: all 7 items ADDRESSED, but 1 new Important: a cut old file (`--at n`, cases) whose last move was a Character counter waits at a question never asked when it was played (seen on `1794778334` at 49 and 71).
  - Ruling: fix round 2 (same worker): a question raised by a saved move of an old file is answered the old way, even at or past the cut; that also covers a whole old file whose last move was such a counter, which the reviewer's one-line fix would miss. Tests: every cut of every present old playtest, and an old file ending on a counter. Fix round 1/5 logged: 7 addressed, 1 new open. Base copy `scratchpad/e2/d009-r2-base/`.
  - Fix round 2 (same worker): the old-file rule now keys on the counter move that raised the question, in `save.rs` and `session.rs`. Round 1's test that expected a question at an old file's last counter was replaced. New tests, both seen failing first: every cut of every present old playtest (it failed at `1794844682` cut at 71), and an old file ending on a counter (not asked about it; the next counter asks). Tests 527 passed, app release 64, both clippy runs clean, `--check-cases` 1/0. Replays 1000/0, 24/0, 500/0 unexplained, bodies equal to `-d009r1` except the title. Re-review: the same opus reviewer, package `scratchpad/e2/d009-r2-package.diff`.
  - Re-review 2 (same opus reviewer): ADDRESSED, no new Critical or Important. It ran `--at n` on every cut of the three affected playtests (0-85, 0-103, 0-166): none asks, none errors. Whole-file resume, resume → save → resume and new files hold. Fix round 2/5 logged: 1 addressed, 0 open.
  - D009 minor (deferred): in case play, the saved move `play_for_case` makes at the cut counts as new, so if it is a Character counter the case's game is left waiting at the question. `check_case` compares only that move's log lines, which are the same either way.
  - E2 report: D009's row, its answer line, a note under "Worth weighing", and the two E3 carry-overs (answer with `sim_counter_target` on a sim seat; answer before exporting or comparing a table).
  - Lead's final check: workspace 527 passed / 0 failed (57 binaries), clippy clean; `optcg_app` release 64 passed, clippy clean; `--check-cases` 1 case, 0 failed; `engine/` is 8.0 GB. **D009 fix complete (review clean).** D009 stays provisional until Zach OKs its new text. Next reading: D017.
- **D017 approved (2026-11-24).** Asked whether an effect that makes the other player choose still counts as its owner's effect for Kyo and Crocodile & Mihawk, Zach answered in chat: "Yes, approve D017". The status is `approved` in both files, and the E2 report says so. The `optcg_conform` differences tests pass (59). Next reading: D023.
- **D023 approved (2026-11-24).** Asked whether a just-played Character may stay marked "just played" until its owner's next turn starts, as in the sim, Zach answered in chat: "Yes, approve D023". The status is `approved` in both files, `differences.md` now counts 4 approved and 19 provisional, and the E2 report says so. All five readings are answered. Next: the other 18 entries plus D009's new text.
- **D008 approved (2026-11-25).** Asked to approve the other 18 plus D009's new text, Zach answered in chat on two of them. On D008: "the rules say once you bring a card to hand you can no longer activate it's trigger so it displays the card for the user to see and gives them a choice". That is the engine's side: the card stays the top Life card until the choice (`core/src/rules/life.rs`), and the board shows it in the tray as "Life card: use its [Trigger]?" (`play/src/board.rs:329`). Ruling: D008 approved on that word — it states the rule the entry follows — cost if wrong: one status word. Status `approved` in both files, with his words in the md entry, and in the E2 report.
- **D009 overturned again (2026-11-25).** Zach: "when you counter it only counters the card being attacked you cannot choose a different character when doing basic countering with cards. If you're doing events that's different". This replaces his 2026-11-24 answer. The engine goes back to its pre-2026-11-24 behavior: no counter-target question.
  - Lead's checks: no playtest file was saved after 2026-11-18, so none holds `counter_asked_from` or an answer to the question; the Counter prompt already named the attacked card and both powers before the change, so nothing on the board is lost. `diff -rq` of `scratchpad/e2/d009-base/` against today: exactly the D009 file list (19 changed, `simfmt/tests/counter_target.rs` added), plus the docs.
  - Docs (lead): D009 back to `reading`, title "A Character counter always adds to the card being attacked", approved 2026-11-25 with Zach's words; the md notes CR 7-1-3-1-1's text ("their Leader or 1 Character card") and that Zach reads it as the card being attacked. `differences.md` counts 6 approved, 17 provisional. E2 report: D008 and D009 rows, D009's later answer, the D009 "Worth weighing" bullet and the two D009 E3 notes removed.
  - Ruling: D009 approved on that word — it answers the original reading question (does a Character counter always boost the card being attacked?) with yes — cost if wrong: one status word.
  - Ruling: the D009 minors deferred on 2026-11-24 (gap search; case-play move at the cut) and the two D009 E3 notes are dropped, since the question goes away.
  - Worker (sonnet high): brief `scratchpad/e2/d009-out-brief.md`, base copy `scratchpad/e2/d009-out-base/`, report `scratchpad/e2/d009-out-report.md`. Test first, then restore the 19 files from `d009-base`, keep tests that don't involve the question, replay against the `putback3` reports.
  - Worker result (DONE_WITH_CONCERNS): 3 new core battle tests (Leader attacked with a Character out; a Character attacked; a blocked attack), seen failing before the restore. All 19 files restored from `d009-base`, `simfmt/tests/counter_target.rs` deleted; no hunk had to be kept. Kept from the change: play's `every_saved_playtest_resumes_to_its_move_count`. README had nothing to remove. Tests pass, both clippy runs clean, app release tests pass, `--check-cases` 1/0. Replays 1000/0, 24/0, 500/0 unexplained; bodies equal to the `putback3` reports except the title and the six statuses. Its one concern: it couldn't find the poteto-mode skill file and worked from the brief.
  - Lead's check: `diff -rq` of `d009-base/crates` against today differs only in `core/tests/battle.rs` and `play/tests/session.rs` (the new and kept tests).
  - Review (opus high): package `scratchpad/e2/d009-out-package.diff`, review `scratchpad/e2/d009-out-review.md`.
  - Review (opus high): spec ✅; quality 0 Critical, 0 Important, 2 Minor. It rebuilt `d009-out-base` from `d009-base` plus the three change diffs (exact), found no question names left in `engine/`, and reran the 3 new tests on a copy of the pre-restore code: all failed at the "Counter step again" check. 512 tests pass (527 − 18 dropped + 3 new). M1: nothing the worker ran resumes `playtests/cases/` to its full 85 moves (the kept test skips `cases/`, `--check-cases` stops at 77); the reviewer checked it holds today. M2: the worker gave changed report lines as line numbers; the reviewer diffed them and they are as described. ⚠️ items: the release app run (the `app` crate is byte-identical throughout; the lead reruns it), and the pre-restore state (agreed by the lead's `diff -rq`).
  - Ruling: M1 and M2 parked as Minor (no fix loop), cost if wrong: a later change that breaks resuming the case file past move 77 goes unnoticed until it's played.
  - Deferred (from the reviewer's notes): `conform/src/report.rs:202` prints "excuses nothing (a reading for Zach to confirm)" for every reading, approved or not. Changing it changes replay report lines, so it waits for a change of its own. Briefs should give the poteto-mode skill's real path, `~/.claude/plugins/cache/cursor-plugins/pstack/0.15.36/skills/poteto-mode/SKILL.md`.
  - Lead's final check: workspace 512 passed / 0 failed (56 binaries), clippy clean; `optcg_app` release 64 passed / 0 failed, clippy clean; `--check-cases` 1 case, 0 failed; `engine/` is 8.2 GB. Replay bodies against `putback3`: only the six status cells differ. **D009 question taken out (review clean).** Left for Zach: the other 17.
- **The other 17 approved (2026-11-25).** Asked "Approve the remaining 17 in one go?", Zach answered in chat: "Yes, approve all 17". D001, D002, D003, D004, D006, D007, D010, D011, D012, D013, D015, D016, D018, D019, D020, D021 and D022 are `approved` in both files; `differences.md` says all 23 are approved. E2 report: the 17 rows, an answer line, the count line, and the two "From you" items that are now answered. **All 23 differences are approved.** Left from Zach: the visual issues, and the go to write the E3 plan.
- **E3 plan written (2026-11-27).** Asked "Shall I write the E3 plan now?", Zach answered in chat: "Yes, write it". The plan is `docs/superpowers/plans/2026-11-27-rust-engine-e3.md` (8 tasks: the hand-card leak fix; the replay made an incremental `Follow`, with the replay test running on it; `SimGame` in `optcg_simfmt`; the `optcg_engine` pyo3 crate with `FullGame` and `GuessedGame`; `Follower`; `step_many`, `bench` and a speed report; a person's put-back on the new bridge, which waits for a sim game Zach plays; close). Its rulings R1-R4 include three additions to the names agreed with the training session (`human_seat=None` on `Follower`, `FollowStatus.at_decision`, `seat_view`), told to it before Task 5. Building waits for Zach's OK on the plan. `docs/roadmap.md` and the E2 report say so.
- **Repo history rewritten (training session, 2026-11-27).** The repo is getting a public GitHub remote (nothing pushed yet). Before any push, the training session rewrote the local history: the engine checkpoint commit 21cd41a above is now b1dfd62, and 2bff1a9 is now 8e84296. The working tree is unchanged. Asked: keep the ranked replay site's name, Zach's email and player names out of anything committed under `engine/`. Lead's check: a grep over `engine/` (leaving out `target/`, recordings, `card-art/` and `playtests/`) finds none of them, and no absolute home path. The E3 plan now says so in its Global Constraints and greps for them at close, and its `.cargo/config.toml` uses a relative path.

## Board changes after E2 (Zach's visual list, from 2026-12-05)

- **Zach (2026-12-05):** "when doing searches if the card isn't something I can pick we should make it look like you can't pick it". They showed a reference site they play on: its search screen fades a card that can't be taken to about 45% (opacity 0.45), leaves it clickable only to enlarge, and shows the cards that can be taken at full strength.
- **Ruling R54.** While I decide, a tray card I can't take now is faded: a veil of the prompt's background (`style::CENTER`) at 55% over the box and its status symbols. In a step that picks several (R39), "can't take" means it is neither selected nor able to join the selection; otherwise no option names it. Only cards with a uid fade, and only while some tray card can be taken, so a Life card or a reveal with nothing to take is unchanged. A faded card still shows in the Card section on hover and still opens its menu. The tray only; the trash viewer and the table are unchanged. Why: Zach's ask, matching the reference. Cost if wrong: a style tweak (`style::FADE`) or widening it to the trash viewer. *(Part 1 of the board redesign replaced or amended this ruling: see "Rulings after the board redesign, part 1" at the end of this ledger.)* *(Part 2 of the board redesign replaced or amended this ruling: see "Rulings after the board redesign, part 2" at the end of this ledger.)*
- Built by the lead, test first: `search_cards_i_cant_take_are_faded` (`crates/app/tests/ui_tree.rs`) failed to compile before the change. With the change in but the fade switched off, it failed ("Borsalino on the tray", left `[false]`, right `[true]`). It was then switched back on, and the test passes. `put_back_session` and the new `search_session` share `session_at` in `crates/app/tests/common/mod.rs`. `optcg_app` release: 65 passed, 0 failed; clippy clean. Screenshot: `--mine buggy_user --bots rocks --tray 4 --seed 1` (Cross Guild's search: two Mr.3 copies faded, two cards outlined).
- **Board redesign approved (2026-12-05).** After R54, Zach asked to borrow the reference site's whole design ("Can we also borrow the design I like how it looks"). A design conversation followed, and `docs/superpowers/specs/2026-12-05-test-board-redesign-design.md` was written and checked by a builder-check reviewer (opus). Five of the reviewer's six questions were settled as marked calls. Zach answered the sixth: reveals stay small, in the banner. Asked "Approve the redesign document?", Zach answered in chat: "Approve it". The four parts are built in order: table, pop-up, replays, Activate button. Part 1's plan comes next, and Zach approves it before building.

## Rulings after the board redesign, part 1 (2026-12-05)

Part 1, the table, was built from `docs/superpowers/plans/2026-12-05-board-redesign-part1-table.md`. Its ledger, with every task's review, is `docs/superpowers/plans/2026-12-05-board-redesign-part1-ledger.md`. The earlier rulings below are replaced or amended by part 1. Every ruling not named here still holds.

**New rulings:**
- **R55, the frame.** The table is a left margin, the centered mats with a banner strip between them, and a right margin.
  - `BANNER` is 64 and `MARGIN_MIN` 180 points at 1280×800, grown by the row scale.
  - The player labels and Zach's hand sit in the left margin, the hand level with the bottom of Zach's mat.
  - The bot's hand sits at the top of the right margin, then the interim choice area (`choices.rs`; part 2's pop-up replaces it), then **End turn** at the bottom.
  - The banner holds the step or status line (two lines, then it scrolls) and one row of buttons that name no card.
- **R56, the reader.** A click on a card with no moves, a face-up Life card, or a put-back card (not a drag) opens it large.
  - A card with moves has **Read card** first in its menu, and menus need moves.
  - The reader sits at z 6 over a `style::BARRIER` backdrop covering the whole window. A click anywhere or Esc closes it, and Zach closes it before flagging.
  - The Esc order: flag dialog, then reader, then menu, then trash viewer.
- **R57, the panels.** The top bar is gone.
  - A tools menu (220 pt) slides in from the left, with Show everything, Play my only-choice moves, Bot speed, Log: Simple/Full, Flag this moment, Concede and New game. The save problem shows there.
  - The Tools button, the turn chip and a "Not saved" chip sit at the top of the left margin.
  - A side panel (280 pt) on the right holds the hidden lists (while Show everything is on) over the Log (from the Log button).
  - Both panels start closed and keep their state across games. They push the table aside and never cover it.
  - Right-margin cards, right-half mat cards and Zach's Stage open their menus leftward.

**Replaced:**
- **R15** (the hidden lists in the center strip): they now sit in the side panel (R57).
- **R47** (three columns): replaced by R55 and R57.
- **R52** (the prompt and choices in the left column): replaced by R55. The choices are interim until part 2.
- **The top bar:** replaced by R57.

**Amended:**
- **R21** (the card menu): **Read card** comes first, and a card with no moves has no menu (R56).
- **R26** (status symbols explained in the menu and Card section): they're explained in the menu and the reader.
- **R42 and R50** (the mat's arrangement):
  - Life is a column on one side over the Characters and Leader rows, and there is no right outer column.
  - The Leader sits in the middle, with the Stage then the Deck to its right on Zach's mat.
  - The DON!! deck sits under Life, then the Cost area, then the Trash.
  - The bot's mat is the same turned half a turn.
  - The mats are tinted (blue for Zach, red for the bot), with a matching edge and glow, on a navy table.
- **R43 and R51** (mat card size): the floor still holds, 75×104 at 1280×800 with both panels closed (`mat_cards_stay_large`).
- **R45** (Life spread): now measured against the two-row Life column.
- **R49** (my hand's rows): the same rule, in the left margin.
- **R53** (the trash viewer): it covers only the mat of the trash it shows, never the banner, until part 2 moves it into the pop-up.
- **R54** (faded tray cards): a faded card opens in the reader, not the Card section.
- **R46 and R53, amended (2026-12-05, part 1).** Their "at least 30 cards whole" no longer holds. The trash viewer now covers only the mat of the trash it shows (R53 as amended). At 1280×800 with both panels closed it shows 15 whole cards, 5 to a row, and scrolls for the rest; the test pins that. Part 2's pop-up replaces the viewer.

## Rulings after the board redesign, part 2 (2026-12-06)

Part 2, the pop-up window, was built from `docs/superpowers/plans/2026-12-06-board-redesign-part2-popup.md`. Its ledger, with every task's review, is `docs/superpowers/plans/2026-12-06-board-redesign-part2-ledger.md`. The earlier rulings below are replaced or amended by part 2. Every ruling not named here still holds. The log's words and the playtest files didn't change: every move the window makes is the same option, `choose_many` or `arrange` call as before.

**New rulings:**
- **R58, the window as data.** `optcg_play`'s `Board::popup` is `Some` only while Zach decides. It opens, in this order, for:
  - his Life card's [Trigger] question;
  - his put-back (after a search: the search's title and flow, step 2 lit);
  - a trash pick (the whole trash, the ones he can't take faded);
  - a search (a look list with a step or option that picks from it);
  - cards to choose from that nothing on the table shows.

  A reveal and a [Trigger] resolving open nothing, and the bot's moments never do, whatever Show everything says. The title is "{card}'s effect · {what}". The flow line ("Deck → Hand up to 1 · The rest → Bottom of deck") and the steps line come from the card data, and each is left out when the data can't say.
- **R59, the window.** It lies over the table at z 4, from just below the Tools, turn-chip, "Not saved" and Log row to the table's foot. The panels and those buttons stay in reach.
  - Its parts: the source card small, the title, the flow line, the steps line, the step's words, the cards at `POPUP_CARD` (120×168 at 1280×800) wrapping and scrolling, and a button row.
  - Select then confirm: an offered card is outlined, a selected one is filled, others are faded and read on a left click. In a one-card step, a second card replaces the first. "{verb} · n/m" confirms, and **None** plays the take-nothing option.
  - R28's automatic play waits for a window with cards in it (a search whose cards are all faded included), and None writes the same log line. An empty window is played at once, as before.
  - The banner moves to z 3. The "Bot" and "You" labels hide while a window or the trash look is drawn.
- **R60, the put-back and the [Trigger] in the window.**
  - The put-back's cards are dragged in the window at `POPUP_CARD`, with "Put on bottom" or "Put on top".
  - The Life card shows at `TRIGGER_CARD` (230×320) with its [Trigger] text beside it, with **Use [Trigger]** and **Don't use**. New flag `--trigger`.
- **R61, the trash look and the banner's pictures.**
  - A left click on a Trash pile opens that trash in the window, look only, or switches to it, and never closes it. A header button switches to the other trash. Close, Esc, a new game and game end close it. Its scroll is kept per game and side. It shows 9 to a row, 27 whole, at 1280×800.
  - One window at a time: the trash look first, then the moment's window. A move that opens a moment closes the look.
  - The banner shows the card resolving and, while Zach decides with no window up, a reveal's cards, as small pictures (`BANNER_CARD`, 40×56) that read on a click.
  - The right margin holds only the bot's hand and End turn.
- **R62, Hide.** A moment's window has **Hide**, which tucks it into a bar at the foot of the right margin, in End turn's place (End turn is never offered during a moment), reading "Show the window" with the title under it. It covers no card. The bar brings the window back with its selection and scroll.
  - Hide lasts for one decision. While hidden, the table works as with no window, and the game waits.
  - New flag `--hide`.

**Replaced:**
- **R52** (the prompt and choices), as part 1 left it: the interim choice area is gone (R59–R61).
- **R53** (the trash viewer over its mat): the trash look in the window (R61).

**Amended:**
- **R21** (one button per option): a window card's pick options are reached by selecting and confirming; every other option keeps exactly one button, and a window card's other options get a window button.
- **R22 and R35** (the put-back): in the window at `POPUP_CARD`; dragging is unchanged.
- **R28** (an empty choice played at once): it waits for a window with cards in it, with the same log line when None is pressed. An empty window still plays at once.
- **R39** (steps that pick several): the selection also works in the window, and for one-card steps there.
- **R46** (what closes the trash viewer): now the trash look (R61). Its "30 cards" is now 27 whole at 1280×800.
- **R54** (faded tray cards): faded in the window.
- **R55** (the frame, part 1): the right margin no longer has the choice area.
- **R56** (the reader, part 1): the Esc order ends with the trash look instead of the trash viewer, and Esc never touches a moment's window.
- **Part 2 approved (2026-12-06).** Asked "Does the pop-up look right?", Zach answered in chat: "Looks right". Part 3 (replays) comes next; its plan is written and approved by Zach before building.
- **Part 3 plan written (2026-12-06).** Asked "Shall I write the part 3 plan now?", Zach answered in chat: "Write part 3 plan". The plan is `docs/superpowers/plans/2026-12-06-board-redesign-part3-replays.md`, with 7 tasks:
  1. the replay and a read-only session;
  2. the cut, copies and Past games' summary;
  3. the bot's window and the hidden-card check;
  4. the replay screen, look only;
  5. the replay bar;
  6. Play from here and flagging in a replay;
  7. Past games, screenshot flags, the README and screenshots.

  An independent reviewer (sonnet) answered the design questions without seeing the lead's picks. Its answer and the lead's picks are kept in the scratch folder `bd3/`. Building waits for Zach's OK on the plan.

## Rulings after the board redesign, part 3 (2026-12-06)

Part 3, replays, was built from `docs/superpowers/plans/2026-12-06-board-redesign-part3-replays.md` after Zach answered "Build it". Its ledger, with every task's review and every lead ruling (P1–P8 and the rest), is `docs/superpowers/plans/2026-12-06-board-redesign-part3-ledger.md`. The earlier rulings named below are amended by part 3; every ruling not named here still holds. The log's words and the moves a file records didn't change; ordinary game files are byte for byte what the board wrote before (`copied_from` is left out when it is `None`).

- **R63, what a replay checks.** `Replay::open` deals the file with today's engine and card data, its versions ignored. It plays the choices through the move loop `Session::resume` uses, and stops at the first move that isn't an option, that the game refuses, that the bot wouldn't pick, or whose log lines differ from the saved ones (flag lines skipped, " (only choice)" accepted). After a move whose lines match, the next saved line must start a move, or that move doesn't fit; after the last move, only flag lines and a concession's lines may follow. The note is "From move {fits+1} this game was played under older rules."
- **R64, look only.** `Replay::at(k)` is a read-only session: every move is refused, `concede` and `flag` change nothing, and `save` refuses before touching the disk. In the app, while a replay is open, `Play::apply` refuses every play command, `commit` never saves, and the driver does nothing. Window cards look as in play (the offered ones outlined, the rest faded) and only open the reader; table cards are plain. *(Part 4 of the board redesign amended this ruling: see "Rulings after the board redesign, part 4" at the end of this ledger.)*
- **R65, the replay screen.** `OpenReplay` opens at move 0, paused, Show everything off, the panels and speeds as the last game left them. `ReplayTo` clamps and pauses; several in one frame apply only the last. Left, Right, Home and End step; Esc never closes a replay. The tools menu leaves out Show everything, Play my only-choice moves and Concede, and reads "Replay speed: …". **Amends R28 and R37** (never in a replay), **R57** (the tools menu in a replay) and **R62** (Hide also in a replay).
- **R66, the replay bar.** A lasting node at the right margin's foot, drawn at 5, with "|<", "<", "Play"/"Pause", ">", ">|", a slider, "k / T", the older-rules note, Show everything, "Play from here" (or "The game is over here. Step back to play on."), Close and the flag notice. Its buttons last across moves. A "Replay" chip shows beside the turn chip. While replaying, the window's right edge stops at the right margin. **Amends R55** (the foot holds the bar in a replay) and the drawing order (the bar at 5).
- **R67, the bot's window in a replay.** With Show everything on, a read-only board shows the bot's Search, TrashPick or Pick in the window, built as Zach's are, with words from Zach's side and no buttons. **Amends R58** and part 2's rule that the bot's moments never open the window, for replays with Show everything on only.
- **R68, the cut and copies.** `Replay::cut(k, …)` makes a new file from a move (today's versions, the log through k, flags ≤ k, no result, `copied_from`). Play from here and a flag in a replay write it under the first free name and never touch the old file. Continue skips flag copies.
- **R69, Past games.** The start screen lists every game file, newest first, with its local date, decks, result, moves, flags, copy words, "replays to move M" when short, and a Replay button; a file that won't load or deal is a muted row. `--replay` and `--at` take screenshots of a replay.
- **Built and checked (2026-12-06).** Seven tasks, each with a worker and a reviewer; a whole-part review ("ready with fixes"), one fix wave and its re-review, all clean. The lead's final run: 27 test binaries, 323 tests passed, 0 failed; clippy clean; `optcg_core`, `optcg_cards`, `optcg_simfmt`, `optcg_conform`, `crates/py` and `crates/cli` byte for byte unchanged; `engine/` 8.8 GB; no file under `engine/playtests/` written. Waiting for Zach to look at the screenshots.
- **Part 3 approved (2026-12-06).** Asked "Do the replays look right?", Zach answered in chat: "Looks right". Part 4 of the spec (the Activate button) is next, after Zach's go. Still open from part 3: whether a change of log words alone should stop a replay. Most of Zach's older games stop early today, because their log words changed since (R41) or a put-back now logs its cards once the order is finished. The answer also decides the core wording bug "You redrew their opening hand." (core/src/events.rs:200): fixing those words would stop every older game with a mulligan at its first move.
- **R70, deliberate rewordings (2026-12-06, on Zach's "Yes, do that").** Core's mulligan line now reads "You kept/redrew your opening hand." for the viewer's own seat ("Your opponent … their …" unchanged); it's display text only, and nothing in `crates/py`, `optcg_simfmt` or Python reads it. `optcg_play/src/rewordings.rs` keeps a list of deliberate rewordings (old pattern to the new forms, with placeholders that must hold the same card, number or seat); the replay accepts a saved line through a rule and shows today's words. Only wording goes in: a change in what happened, its order, cards or numbers (like the put-back moving its cards when the order is finished) still stops a replay. Whenever log words change on purpose, add the old and new forms in the same change; when a listed new form changes again, change it in its rule. Amends R63. Zach's saved games now replay to: 1794704800 whole (6), 1794778334 5 (was 0), 1794844682 11 (was 4); the rest unchanged.

## Rulings after the board redesign, part 4 (2026-12-06)

Part 4, the Activate button, was built after Zach's go. Its ledger, with every task's review and every lead ruling, is `docs/superpowers/plans/2026-12-06-board-redesign-part4-ledger.md`. The earlier rulings named below are amended by part 4; every ruling not named here still holds. The log's words and the moves a file records didn't change.

- **R71, the Activate button.** A card on Zach's mat (Leader, Character or Stage) that exactly one of Zach's options activates shows an **Activate** button inside the top of its face, centered, 2 points below the face's top edge (the turned face's top on a rested card), upright. The card's tags move down by 18 points, below the button. A click plays that option, closes any open menu and opens none; a right click on the button reads nothing. A card with two such options has no button, and its menu holds both. There is never a button on an Event in the hand, on the bot's cards, on a card's copy in the banner, the window or the reader, or in a replay. The card's menu keeps its "Use …'s effect" item (Zach's choice). While the mouse is on the button, the card gets the cyan outline, as with any move button. The screenshot flag `--activate` plays on until a card shows the button. If wrong: the button is in the way of a card's picture or tags, or Zach wants the menu item gone; the placement is one number, and the item can be dropped on its own.
- **R21 amended:** an Activate option of a card on Zach's mat has two buttons, the menu item and the card's button. Every other option keeps exactly one.
- **R38 amended:** the button sits at the top of the card, above the symbols' band, and the tags move below it.
- **R64 amended:** nothing in a replay acts, the Activate button included.
- **Built and checked (2026-12-06).** Two tasks, each with a worker and a reviewer; a whole-part review ("ready"), one fix wave and its re-review, all clean. The lead's final run: `optcg_app` 192 tests passed, 0 failed; clippy clean; only `crates/app` changed, `Cargo.toml` and `Cargo.lock` unchanged; `engine/` 8.9 GB; no file under `engine/playtests/` written.
- **Part 4 approved (2026-12-06).** Asked "Does the Activate button look right?" after the two screenshots, Zach answered in chat: "Looks right". This was the last of the redesign's four parts: the board redesign spec is fully built. Small visual points left as they are (final review N1, N2, N5, in the part 4 ledger) wait for Zach to raise them.

## Rulings from "Any deck on the board" (from 2026-12-19)

The plan is `docs/superpowers/plans/2026-12-19-any-deck.md` and its ledger `2026-12-19-any-deck-ledger.md`. Every earlier ruling not named here still holds. The log's words and the moves a file records didn't change with R72.

- **Ruling R72, the moves spot.** A card with moves, on Zach's mat or in their hand (or a card of the bot's mat that is a target), fills one box in the right margin when clicked. The box is as wide as the margin (180 points at 1280x800 with both panels open, 304 with them closed). Its top is level with the top of Zach's mat and its bottom lies one row gap above End turn's place; End turn's place is kept (hidden) while End turn isn't offered, and a hidden window's bar takes it, the box staying above. The box shows nothing while no card is selected. From the top: the card's name on one line, cut with "…"; its moves as buttons: Play, Activate (Activate 1 and Activate 2 for two), Attack, Give DON!! as − [Give N DON!!] + (the count is only in the button's words), then any other move with its full words; Read card; what its symbols mean; in grey why it can't do anything else. An Event in hand reads Play (Play 1 and Play 2 for two [Main] abilities). When there is more than fits, the box scrolls. A second click on the card, a click elsewhere, Esc, any move, the card leaving the table, the decision passing to the bot and a window opening empty it; a click inside the box that misses a button leaves it. A card with no moves has no box: a click reads it. A card of the pop-up window has none. A replay has none. Esc closes, in order: the flag box, the large view, the spot, the trash look. `--activate` selects the card it stops at. If wrong: the first move at the bottom of the box (the prototype showed Attack 6 points above End turn there), or the box shrunk to its content.
- **R71 withdrawn** by Zach on 2026-12-19 (the Activate button on the card).
- **R21 amended:** every option has one button, in the moves spot of the card it names, the banner, the pop-up window or End turn's place; no card carries a button and an Activate has one button, not two. (Supersedes the R71 amendment.)
- **R38 amended:** the tags on a card go back to the card's top; the Activate button no longer pushes them down 18 points.
- **R56 amended:** Read card is in the moves spot, under the moves, not first in a card menu; a card with no moves has no spot.
- **R57 amended:** the card menu that opened leftward from cards in the right half is gone with the menu, so the 300 point menu width rule is replaced by the spot's fixed width; the panels still push the table aside and the spot is inside the margin, over neither panel.
- **R27 amended:** the picker is in the spot; − and + around one button that says "Give N DON!!", no separate count.
- **R59 amended** (a window card has no menu and no button of its own: "no spot").

- **R73, a question the board doesn't ask twice (2026-12-19, Zach on Yamato: "Never").** Yamato (EB05-046) says "you may trash 1 card from your hand: your Leader's base power becomes 7000 during this turn". Used once, asking again at the next attack only makes Zach pay a card for nothing, so the board answers "no" for them, as a normal saved move. The log line is `Yamato's effect wasn't used again: it would change nothing.` All of these must hold. (1) The question is the first of an effect the game raised ([On Play], [When Attacking], [On Your Opponent's Attack] and the like), and it is Zach's. Never an effect Zach started with Activate or as a Counter, never a [Trigger] Zach pressed, never a replacement ("instead") effect, never the bot's. (2) Zach used the same effect of a card with the same number earlier this turn, meaning they answered its question with anything but no. A second Yamato counts as the first, also when the first has left the field. The session notes it as it plays the moves, so it comes out the same when a game is continued, replayed or played from a move. (3) The price is plain. The price is the leading steps of the effect marked required. It is plain when it only trashes cards from Zach's hand, rests or returns Zach's DON!!, or rests the card itself. This is read off the game, not off the card's data, and each step of a price is judged on its own: a price in steps whose later step can't be paid still counts the steps before it, because Zach could stop there. The table after the price is compared with the table after saying no (the effects that wait behind the question, counted with what they bring Zach, answered "no" in both), and not with the table before the question: an effect that waits behind and needs no answer changes both tables alike and doesn't count, while an effect the price itself sets off (another card that waits for a hand card trashed by Zach's Leader, say) changes only one, so the board asks. A price that takes a card off Zach's field or moves any card anywhere but from the hand to the trash is something, so the board asks: Trafalgar Law (OP09-030) and Crocodile (OP16-045) returning a Character, Teach (OP13-053) trashing one, Eyelashes (OP18-015) trashing itself. Yamato stays as it is, whatever one more card in the trash changes (a Burgess on the field may gain power and the board still doesn't ask). (4) Using it would do nothing beyond its price, alone or with the repeats that wait behind it. On copies of Zach's own view of the game (never the real game, which would let "it changed something" tell Zach what is in a deck), for every way of paying and every way of answering, the table after the whole effect is the table after only the price. "The table" is the cards in every zone, the state of each card in play, the power, cost, counter and [Blocker] of every card Zach can see, and the DON!! counts. After a whole use, when the next question is another repeat (an effect of a card with a number Zach used this turn), that one must be pointless too, from the table the first use left, and so on: two uses together may do what neither does alone. Two Yamatos with 8 cards in the trash are both asked (using one makes 9 and nothing happens, using both makes 10 and the Leader becomes 7000), and after a "no" to the first, the second alone is not. With 7 in the trash they are not asked, and with the Leader at 7000 already they never are. An effect that draws, looks at a deck or puts cards back always counts as doing something. After 200 tried moves the board gives up and asks. A question that offers nothing but "Don't use it", because nothing can be paid, is answered too. **The order.** When the game asks which of Zach's waiting effects goes first, and every one of them would be skipped at its own question by the rules above, the board takes the first by itself and the log says `Yamato's effect goes first: the order doesn't matter, none would be used again.` Each skipped effect then has its own line. Each pick is played on a copy, and the effect picked must come to its own question and be skipped there: an effect that ends by itself, or whose pick brings another effect's question, is not a skip, so the order is asked. The order is asked too when one of the effects would be asked for any reason, including that using two of them together turns the effect on, and when Ask me again is on for one of them. **The words.** Every line depends on the game only: a "no" that Zach gives themselves after Ask me again is written as the board's own "no" in the same situation, in the live log, the file, a continued game and a replay. The first of the waiting effects is written as the board's own order line only when the board takes it. After Ask me again for one of them, the effect is asked and may be used, so what Zach picks is their own line, `You: Resolve Yamato's effect first`. A continued game keeps that line from the file, since it can't know Ask me again. Files that say `You: Don't use it` or `You: Resolve X's effect first` where the board now says its own words still replay (rewordings, R70). **Ask me again.** A card of Zach's whose effect they used this turn and that can come up again this turn has an **Ask me again** button in its moves spot, after its moves. It is not offered for an [On Play] effect, for a [Once Per Turn] effect that is used up, or for a card that has left the field. It works while the bot decides. The board then asks at that card's next question this turn, once. It isn't saved and it ends with the turn. Asking once too often is the safe side: a second question is sometimes asked though using the effect would do nothing (an effect whose later step could draw or look, for example), and the board doesn't try to prevent it. The bot's questions are never answered for it. If wrong: the price kinds that may be skipped are one function (`plain_price` in `repeat.rs`), the order rule is `Session::order`, and the button's rule is `Session::can_ask_again`.

- **R74, choosing single DON!! cards (live 2026-12-20, plan 2's wave 2).** An effect that returns, rests, sets active or holds DON!! ("DON!! −N", "rest up to 2 of your opponent's Characters or DON!! cards", "will not become active") is answered on the board, one DON!! per click, never in a window. Every cost-area pile the effect may take from, mine or the bot's, has a green outline on each card, and so does the DON!! badge of a Leader or Character whose given DON!! it may take. Chosen DON!! are pink, the step's words say how many are left, and a DON!! held for the next Refresh Phase carries a small blue chip. Each click is its own recorded move; a step that also takes Characters is answered one pick at a time, in any order. Where the sim lets a price stop half paid (D028) or lets the opponent's DON!! be clicked for one's own (D029), ours keeps the rule; which DON!! pays first follows D030. The guard against a second click on a DON!! that already went stays.

- **Ruling R75, the playing page (2026-12-24; plan `2026-12-20-new-pages.md`, tasks 5 to 9b, spec `2026-12-20-new-pages-design.md` section 3).** The playing page is three parts side by side. The left part (230 points at 1280×800) holds the labels, each beside its mat with "turn N" on the side whose turn it is, and your hand at the foot, in one row, overlapping and fanned, never past the part. The middle holds the two mats, the AI's over yours, with no strip between them; their cards are 83×114 at 1280×800 and never below 75×104 in a window of 4:3 or wider. The right part (318 points) holds the AI's hand (small backs with the number, known cards face up and "Known"), then the panel, End turn, and Tools and Concede at the foot. The panel is always open: the question (fixed height, scrolls inside, its buttons in reach), the card you clicked (every face-up card, with its moves as buttons, or nothing to press), and the Log, which Tools replace while open. A click on a card that can attack turns its targets green and a click on a target attacks at once (both moves saved together); there is no Attack button. Windows (searches, picks from a trash, put-backs, [Trigger], the trash look) cover the mats' side only; Hide leaves one button, "Show the window", in the panel. A replay's bar lies flat above the mats. An Event whose effect can't happen now (its price can't be paid, its condition fails, or all it asks is "Don't use it") warns first in the question, in the card's own words, with **Play it anyway** and **Don't play**; **Don't play** changes nothing and saves nothing, and the warning is no move of the game (`Game::event_warning`, a trial play on a copy). **Replaces:** R39 (the button's place for the cards a step picks: the question and the panel), R43, R51, R55 (the frame: margins, banner between the mats, two sliding panels), R56 (a click on a card without moves reads it: it shows it in the panel), R57 (the two panels and their buttons), R59 (what the window covers: the mats' side only), R61 and R62 (the strip's pictures, the bar's place: the question's small cards, the panel's button), R65 and R66 (the replay page and its bar's place), R69 (Past games' place on the page), R72 (the moves spot: the panel's card). Also amended: R31 and R34 (the card resolving shows in the panel, not the banner), R48 and R49 (the hands' places and sizes). **Still hold:** R21, R54, R58, R60, R63, R64, R67, R68, R70, R73 and R74.
