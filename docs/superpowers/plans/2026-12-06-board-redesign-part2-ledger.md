# SDD ledger — plan: docs/superpowers/plans/2026-12-06-board-redesign-part2-popup.md

Spec: `docs/superpowers/specs/2026-12-05-test-board-redesign-design.md` (approved by Zach 2026-12-05: "Approve it"). Plan approved for building on 2026-12-06 when Zach answered "Build it". It runs as part 1 did: a worker and a reviewer per task.

How this runs, as in part 1: no git at all, so there are no commits.
- **Base:** before each task, an rsync snapshot of `engine/crates` and `engine/README.md` goes to `scratchpad/bd2/base-tN/`.
- **Review package:** `diff -ruN` of that snapshot against the live tree.
- **Scratch files:** briefs, reports and packages are in `scratchpad/bd2/`, under the session scratchpad `<tmp>/a69fb53b-89c9-4152-82d3-f54a9db64542/scratchpad/`. `bd2/constraints.md` holds the plan's Global Constraints plus the standing rules, and goes to every worker and reviewer.
- **Models:** workers are `pstack:poteto-agent` on sonnet, reviewers general-purpose on opus.
- **Training run:** until the training session says its run has ended, there are no Python tests, nothing is installed into `python/.venv`, and every build runs under `nice -n 10`.

Before the plan, an independent reviewer on another model answered the plan's design questions without seeing them (`bd2/duck-answer.md`). Three of its calls went into the plan: the window over the table below the Tools and Log buttons, a search with nothing to take waiting for None, and the [Trigger] text beside the Life card.

## Pre-flight scan

| Tasks | Shared file or interface | Found |
|---|---|---|
| 1 → 2 | `PopUp`, `Take`, `PopUpKind`, `SearchStep`; `build_board` builds `popup` before `many` | Compatible. |
| 1 → 2 | `Board::boxes()` gains the window's cards; `ui_tree.rs`'s `drawn_boxes` counts `boxes()` against the drawn cards | **Conflict:** in Task 1 the window's cards are in `boxes()` but not drawn yet (and a search's are also the tray's), so `ui_tree_matches_the_board` can fail at a window moment. Ruling below. |
| 1 → 3 | `TriggerChoice`, `PopUpKind::PutBack`, `SearchStep::Order` | Compatible. |
| 2 → 3 | `buttons.rs`: Task 2 places PutBack and Trigger options as today; Task 3 moves those moments into the window | **Gap:** Task 3's text doesn't say the Trigger options leave the banner. Ruling below. |
| 2 → 3 | app `popup.rs`, `PopUpWindow`, `PopUpCards`, `StepsLine`; `arrange.rs` | Compatible, done in order. |
| 2 → 4 | `Kept<PopUpCards>` (Task 2, keyed by game and decision) also keeps the trash look's scroll (Task 4) | **Gap:** the key can't tell a trash look from a moment. Ruling below. |
| 2 → 4 | `center.rs`: Task 2 sets the banner to z 3 and drops the moment's buttons; Task 4 adds the pictures | Compatible. |
| 3 → 4 | `choices.rs`: Task 3 drops the put-back, Task 4 removes the file | Compatible. |
| 2, 4 → 5 | The window and the trash look's order; Task 5 adds the bar under it | Compatible. |
| 3, 5 → 6 | `--trigger` (Task 3) and `--hide` (Task 5) used by Task 6's screenshots | Compatible. |

| Task | Agrees with itself? |
|---|---|
| 1 | Yes, except that `the_window_shows_only_known_cards` as written ("found by `Board::find` or in `boxes()`") holds by construction once `boxes()` chains the window's cards, so it asserts nothing. Ruling below. |
| 2 | Yes. Its files include `driver.rs` (the at-once rule), and its tests use `click_button_on`, which exists (ui_tree.rs:2480). |
| 3 | Yes, with the Trigger-options gap above. |
| 4 | Yes. |
| 5 | Yes. |
| 6 | Yes. Its flags exist or come from Tasks 3 and 5. |

- Ruling: Task 1 may change `drawn_boxes` in `ui_tree.rs` so that it leaves out the window's cards, which Task 1 doesn't draw. Task 2 makes it count what the window draws, and drops the tray while a window moment hides it. — Why: the plan moves cards into `boxes()` one task before it draws them, and the test is a count of what's drawn. — Cost if wrong: one helper edited twice.
- Ruling: Task 3 includes `buttons.rs`, so that the Trigger's and the put-back's options follow the window rule: the Trigger options get only `UseTrigger` and `DontUseTrigger`, and nothing of either moment is left in the banner. `every_option_has_one_button` must still hold. — Why: otherwise the [Trigger] options would have two buttons (ruling R21). — Cost if wrong: one more file in Task 3's review.
- Ruling: `Kept<PopUpCards>`' key is (game id, decision serial, the trash look's side or none), so a trash look and a moment keep their own scroll. Task 2 builds it with the side always none, and Task 4 fills the side in. — Why: Task 4's look needs its own scroll, as the trash viewer's had (keyed by game and side). — Cost if wrong: a scroll that resets once.
- Ruling: `the_window_shows_only_known_cards` asserts three things. Every window card and the source are in `Board::boxes()`, which proves the chaining. Every one with a uid is a card whose identity I know, or that lies in an open area (`knows`' rule in board.rs). And `hidden.rs` passes unchanged. — Why: as written, the test can't fail. — Cost if wrong: none, since it only strengthens the plan's test.

## Tasks

- Task 1: base snapshot `bd2/base-t1` taken. Worker dispatched (sonnet, poteto-agent, id a800c2b2c3b3f9a2e) with the brief `bd2/task-1-brief.md`, `bd2/constraints.md` and the three rulings that touch it (`drawn_boxes`, the known-cards test, `at_once` unchanged). Its report goes to `bd2/task-1-report.md`.
- Task 1 worker: DONE_WITH_CONCERNS. optcg_play has 113 tests passing (7 popup tests and 4 `flow_words` unit tests are new), the app tests pass, and clippy is clean. RED was a compile failure on the missing `popup`. Files: play `popup.rs` (new), `board.rs`, `step.rs`, `session.rs`, `lib.rs`, `tests/popup.rs` (new); app `tests/ui_tree.rs` (`drawn_boxes` only). Concerns:
  - Mr.1 (OP02-063) has no steps in the card data, so the engine offers no pick. Senor Pink (OP10-067), the same effect, stands in under the brief's fallback. Later tasks' Mr.1 positions use Senor Pink.
  - A look of one card reads "the top card of your deck".
  - `exact` comes from `details.full_targets_required`.
  - The look-from-trash branch of TrashPick is reached only by a random-game walk, which shows all four kinds come up.
- Process slip: the worker left a `sleep 240` watcher shell running; the lead stopped it (it changed nothing).
- Ruling: the concerns are observations, not correctness or scope, so the task goes to review. Why: concern 1 is the brief's own fallback, and the rest are the reviewer's to judge. Cost if wrong: one fix round.
- Task 1 review: dispatched (opus, id a5de47ea625a38d56) on `bd2/task-1-package.diff`.
- Task 1 review (opus, id a5de47ea625a38d56): spec ✅; quality Approved (0 Critical, 0 Important, 8 Minor). The reviewer checked four risks and found each safe: the seat-copy equality in `hidden.rs`, `find`'s precedence (the window's cards are chained last), `choose_many`'s behavior, and where `exact` comes from.
- ⚠️ resolved: (1) the R58 ledger line is the lead's bookkeeping, not the worker's; it is below. (2) Between Tasks 1 and 2, `many` can be `Some` for cards only the window holds. Not a gap: the offered trash cards are on the "Cards to choose from" tray until Task 2 draws the window.
- Ruling (Minor 2 → Task 2): a Search's `step` is `Some(Choose)` only when its action puts the rest back (`top_deck_to_deck_bottom` or `_top`). Otherwise it is `None`, and no steps line shows. Task 2's worker makes this change in play's `popup.rs`, with a test. — Why: without the change, Task 2 would draw a "2 Order the rest" step that never comes; Task 2 is the one that draws it. — Cost if wrong: a steps line on searches that don't put the rest back.
- Ruling (Minor 3): a look of one card reads "the top card of your deck". Ratified as the plain-language form of the plan's "the top {n} cards". Cost if wrong: one string.
- Ruling: Senor Pink (OP10-067) stands in for Mr.1 everywhere the plan names Mr.1 (Tasks 2 and 6). Its trash is EB01-038 (purple Event, cost 1, offered), FILLER and EB01-019 (green Event, cost 2). Why: Mr.1 has no steps in the card data. Cost if wrong: none.
- Task 1: minor (deferred): the Pick moment (popup.rs:297–304) runs in no test, and the walk never met one. Several title branches are untested: the bot's trash, both trashes, the bot's deck, a title with no source, and a put-back that isn't a search's.
- Task 1: minor (deferred): `tests/popup.rs:54–58`'s boxes check holds by construction (plan-mandated, ruling 2); the known-card check is the one with teeth.
- Task 1: minor (deferred): `From`, `From::of` and `Deed::of` were widened to `pub(crate)` but are unused outside step.rs. Docs: popup.rs:1 says "four moments" (there are five kinds), and tests/popup.rs:332–333 reads oddly. popup.rs:246 needs parentheses around the `&&`. A step whose target covers both hand and trash could offer hand cards the window doesn't show; rare.
- R58 (for the E2 ledger at Task 6), the window as data: `Board::popup` is `Some` only while I decide. It opens, in this order, for:
  - my Life card's [Trigger] question;
  - my put-back (a search's takes its title and flow and lights step Order; any other is "cards going to the top/bottom of your deck");
  - a trash pick (the whole trash of each side holding an offered card);
  - a search (a look list with a step or option that picks from it);
  - "cards to choose from".

  A reveal and a [Trigger] resolving open nothing, and the bot's moments never do. Its titles, flow line and step come from the card data the seat deciding may read.
- Task 1: complete (base-t1..live, review clean).
- Task 2: base snapshot `bd2/base-t2` taken. Worker dispatched (sonnet, poteto-agent, id aacf28bca512b2e90) with the brief, the constraints and six rulings:
  - the Search step rule (Minor 2 above);
  - `drawn_boxes` counts what the window draws;
  - the `Kept<PopUpCards>` key;
  - PutBack and Trigger stay as today until Task 3;
  - the drawing order (banner 3, window 4);
  - the README kept true for this task's part.

  It also takes the Senor Pink positions. Its report goes to `bd2/task-2-report.md`.
- Task 2 worker: DONE_WITH_CONCERNS. Tests: play popup 8; app layout 45, logic 19, ui_tree 48, start_screen 3, art 1; clippy clean. Screenshots `bd2/t2-search.png` and `bd2/t2-search-panels.png`. The lead looked at them: the window covers the table below the Tools, turn chip and Log row. With both panels open it sits between them. The two cards Zach can take have green outlines and the other two are faded. The flow line, the steps line ("1 Choose" lit) and the step's words show, with "Take to hand · 0/1" and None at the bottom.
- Process slip: the app code was written before its tests, so there was no compile RED. The worker's substitute: removing the driver's at-once guard made the new logic tests fail. The reviewer is asked to check that each new test can fail.
- Concerns:
  - in a step that picks several, Confirm sends `ChooseMany` even with one card;
  - the window's top is a constant offset;
  - `continuing_mid_search_opens_the_window` has no "isn't hidden" check yet;
  - a new `tests/common/mod.rs`;
  - two tests removed (`choice_cards_open_their_menu`, `searching_sits_in_the_right_margin`), as the plan says.
- Ruling: the brief's "with one card it sends `Choose`" means a step that takes one card (`take.most == 1`), not one card selected. A step that picks several sends `ChooseMany` whatever the count, since a lone `Choose` would leave the step asking. Why: that is how `choose_many` ends a step. Cost if wrong: none.
- Ruling: the "isn't hidden" check of `continuing_mid_search_opens_the_window` moves to Task 5, which adds Hide. Cost if wrong: none.
- Task 2 review: dispatched (opus, id a711aae9af3e7aeb9) on `bd2/task-2-package.diff`. The training session's look-ahead run is live (python processes seen), so the venv constraint stays.
- Task 2 review (opus, id a711aae9af3e7aeb9): spec ❌; quality "Needs fixes" (4 Important, many Minor). The reviewer checked four risks and found each safe: the at-once log lines (`at_once` unchanged, so None writes R28's line), hidden cards, the drawing order, and the rulings R1–R7.
  - Spec: the window's top is a fixed offset, not measured from the buttons. `the_bots_searches_never_open_the_window` doesn't walk `GAMES`.
  - Important 1: the window's top is a magic constant (about 46 points instead of 16 at 1280×800, and the "Not saved" chip could hide under it).
  - Important 2: options naming a window card that aren't picks are dropped, and the R21 test's exemption is wider than the brief.
  - Important 3: `a_search_opens_the_window`'s "no menu" loop is vacuous for cards 2–4.
  - Important 4: scroll across redraws is untested, for the window and (after a removal) for the choice area.
- ⚠️ resolved:
  - "isn't hidden": Task 5, as ruled.
  - The banner at a search: confirmed a real gap, since nothing shows the walk met a window moment. It joins the fix.
  - "Five to a row with both panels": confirmed a real gap, since the README and the doc claim it untested. It joins the fix.
- Task 2: minor (deferred):
  - `popup.rs:254`: an unmatched one-card arm falls through to `ChooseMany`; it should be disabled.
  - `popup.rs:224`: `shown` is called twice.
  - `buttons.rs:159`: an unreachable "Choose {} cards" fallback.
  - `card.rs:252`: `Click::opens()` used as "can be read" needs a better name.
  - `driver.rs:68,91`: `windowed()` builds a Board every frame while a nothing-to-take window waits.
- Task 2: minor (deferred), tests:
  - The {Search, TrashPick, Pick} filter is repeated four times.
  - `the_only_choice_switch_still_plays_a_search_with_nothing_to_take` checks the serial, not the line.
  - `Faded` is counted world-wide (`logic.rs:659`).
  - There is leftover code at `ui_tree.rs:3010–3012`.
  - The steps line's colors, the step-words row and the source card's reading are untested.
  - `a_right_click_on_a_banner_button_does_nothing` now tests the window's None, so banner option buttons lost right-click coverage.
- Task 2: minor (deferred), README and style:
  - The README's "Pick several cards at once" names the banner for a window moment, and the one-card sentence is unclear.
  - `center.rs:6` runs to 114 columns; test imports are unsorted; `lib.rs`'s export order.
  - The report says `tests/common/mod.rs` was new; it existed.
- Task 2: fix round 1 dispatched (resumed the worker) with 7 findings in `bd2/task-2-findings-r1.md`: Important 1–4, the GAMES walk, the banner at a search, and five to a row. Fix base snapshot: `bd2/fix-t2r1-base`.
- Task 2 fix round 1 worker: DONE. The app and play tests pass (232, `--no-fail-fast`, output in `bd2/r1-run.txt`), and clippy is clean.
  - The window's top is now set after layout, from the lowest of Tools, the turn chip, "Not saved" and Log.
  - Options that name a window card but aren't picks get a button in the window.
  - New tests: `the_window_clears_the_not_saved_chip` and `the_choice_area_keeps_its_scroll_across_redraws`.
  - Five to a row holds (at least 632 pt with both panels).
- Task 2 re-review: dispatched (sonnet, id abb81a0edf311bde0) on `bd2/task-2-fix-r1.diff`.
- Task 2: fix round 1/5 (7 addressed, 0 open: the window's top, R21 routing, the vacuous menu loop, scroll across redraws, the GAMES walk, the banner at a search, five to a row; fix-t2r1-base..live). Re-review (sonnet, id abb81a0edf311bde0): all addressed, no new Critical/Important breakage.
- Task 2: minor (deferred): `place_window` has no run condition (it folds the header's bottoms every frame, with or without a window). The top lags one frame when a window first appears or the shape changes. Formatting: a double blank line in `board_ui.rs` (~390), and `buttons.rs:123` runs long. The bot-walk test counts any bot tray seen with Show everything on, a weaker proxy than a bot search.
- R59 (for the E2 ledger at Task 6), the window:
  - It lies over the table at z 4. Its top is `WINDOW_INSET` below the lowest of Tools, the turn chip, "Not saved" and Log, set after layout; its other sides are `WINDOW_INSET` inside the table. The panels and those buttons stay in reach.
  - Its parts, from the top: the header (source card small, title), the flow line, the steps line, the step's words, the cards at `POPUP_CARD` (120×168 at 1280×800) wrapping and scrolling with their scroll kept, and the button row.
  - Select then confirm: offered cards are outlined, a selected one is filled, others are faded and read on a left click. In a one-card step, a second card replaces the first. "{verb} · n/m" confirms (`Choose` for a one-card step, `ChooseMany` for a step that picks several), and None plays the take-nothing option.
  - Every option naming a window card that isn't a pick gets a window button.
  - R28's automatic play waits for a Search, TrashPick or Pick window, with the same log line when None is pressed.
  - The banner moves to z 3.
  - Amends R21, R28, R39, R52 (the tray leaves the right margin) and R54.
- Task 2: complete (base-t2..live, review clean after 1 fix round).
- Task 3: base snapshot `bd2/base-t3` taken. Worker dispatched (sonnet, poteto-agent, id a49779e5e0172b942) with the brief, the constraints, and five rulings: `buttons.rs` for the Trigger and put-back options (pre-flight), the choice area's scroll test turned into the window put-back's, the [Trigger] position via `Session::around` with the seats swapped, the [Trigger] text from `detail().trigger`, and the README. Told to show RED first this time. Its report goes to `bd2/task-3-report.md`.
- R60 (for the E2 ledger at Task 6), the put-back and the [Trigger] in the window:
  - The window now opens for every moment `Board::popup` holds, and `popup::shown` is just that. The right margin keeps only the card resolving and reveals.
  - PutBack: the cards (`arrange::cards`, at `POPUP_CARD`, still dragged with `DRAG_SLOP`), then the words, then `PutBackButton` in the button row. After a search the window has the search's title, flow and "2 Order the rest" lit; with no search it has no steps or flow lines.
  - Trigger: the Life card alone at `TRIGGER_CARD` (230×320 at 1280×800, grown by the row scale; `Click::Read`), its [Trigger] text (`Session::detail(card).trigger`, nothing when empty) beside it, and `UseTrigger` "Use [Trigger]" and `DontUseTrigger` "Don't use" over the same `OptionButton`s (`Choose` of `trigger.use_it` and `trigger.dont`). The banner has none of the moment's buttons.
  - New flag `--trigger`.
  - Amends R22 and R35 (the put-back's place is the window and its card size `POPUP_CARD`; dragging unchanged), R52 (the put-back and the Trigger's tray leave the margin), R59 (the window's moments).
- Task 3 worker: DONE. Tests: app layout 48, ui_tree 52, logic 19, the rest and play all pass; clippy clean. RED was seen first this time: 4 new ui_tree tests failed with "exactly one PopUpWindow, left 0 right 1". Screenshots `bd2/t3-putback.png` and `bd2/t3-trigger.png` (`--trigger --mine buggy_user --bots rocks --seed 2`). The lead looked at both: the put-back window has the search's title and flow, "2 Order the rest" lit, the three cards large, the bottom-first words and "Put on bottom". The [Trigger] window has the Life card large, its [Trigger] text beside it, and "Don't use" and "Use [Trigger]".
  - Concern: `detail.trigger` already starts with "[Trigger]", so the reader's own prefix doubles it (reader.rs:216, from part 1). `popup.rs` is about 420 lines.
- Process slip: the worker appended the R60 lines above to this ledger itself. The lead read them, found them accurate, and keeps them. Workers are told the ledger is the lead's.
- Task 3 review: dispatched (opus) on `bd2/task-3-package.diff`.
- Task 3 review (opus, id a1a8d2aebd2cbf267): spec ❌ (3 gaps, graded Minor); quality Approved (0 Critical, 0 Important). The reviewer checked the named risks and found each safe: the drag inside the window (code untouched, tests not loosened), R21 with the Trigger options moved (stricter now), and the [Trigger] buttons' log lines (they replay `Choose`, and a test compares the lines). Spec gaps:
  - the brief's rewrite of `dragging_reorders_the_put_back_row` and `put_on_bottom_sends_the_order` was skipped;
  - `windows >= 1` no longer proves a window with cards to take came up;
  - README:201 is stale ("and the buttons").
- Ruling: the put-back's button keeps "Put on bottom" / "Put on top" (ruling R22's words), not the spec's generic "Put back". — Why: the brief keeps them, and they say which end the cards go to, which the spec also asks the window to say. — Cost if wrong: two labels.
- Task 3: minor (deferred):
  - Untested behavior: no test checks the put-back's words in the window; the [Trigger] card's left click has no real-picking check; the empty-text branch is untested.
  - The fresh-copy half of `a_trigger_opens_the_window` reuses the first app's serial.
  - The [Trigger] buttons draw "Don't use" first (engine order); the spec names "Use [Trigger]" first.
  - Put-back cards at `Size::PopUp` lose the hand-size counter badge, unmentioned.
- Task 3: to fix in the final wave (found here, from part 1): the reader shows "[Trigger] [Trigger] …" because `detail.trigger` already starts with "[Trigger]" and reader.rs:216 adds its own prefix. Zach would see it.
- Task 3: fix round 1 dispatched (resumed the worker) with the 3 spec gaps, the README `--trigger` seed note and the repeated `PutBackCard` query (`bd2/task-3-findings-r1.md`). Fix base: `bd2/fix-t3r1-base`.
- Task 3: fix round 1/5 (3 addressed, 0 open: the put-back tests find the cards in the window, the window-with-cards-to-take guard, the README and the `--trigger` seed; fix-t3r1-base..live). Re-review (sonnet, id abbe022c55022eb99): all addressed, no new breakage.
- Task 3: complete (base-t3..live, review clean after 1 fix round).
- Task 4: base snapshot `bd2/base-t4` taken. Worker dispatched (sonnet, poteto-agent, id adffba4d2ea8c61ee) with the brief, the constraints and six rulings:
  - the `Kept<PopUpCards>` side for the trash look;
  - the Rocks reveal position;
  - the step on the table for the banner's resolving card;
  - the pile's left and right clicks as in part 1;
  - the README;
  - the `--trash` flags with the window.

  Told the ledger is the lead's. Its report goes to `bd2/task-4-report.md`.
- Task 4 worker: DONE_WITH_CONCERNS. Tests: play ok; app layout 47, logic 19, start_screen 3, ui_tree 55, art 1; clippy clean; RED seen first (7 tests failed on behavior). `trash.rs` and `choices.rs` removed; `popup.rs` is about 430 lines. Screenshots `bd2/t4-trash.png` (my trash in the window, 6 cards, Close) and `bd2/t4-banner.png` (the resolving Rocks card small at the banner's left, its step words and "Don't use it"; the right margin has only the bot's hand). The lead looked at both. Concerns:
  - The window covers both mats, so the Trash piles can't be clicked while the look is open; switching or closing by pile works only as a command.
  - Banner cards are read-only. The tray and the card resolving left Buttons' "drawn" set, so an option naming one gets a banner button.
  - Banner pictures past 40% of the banner's width are clipped.
  - Two test exemptions for banner cards (`status_symbols_are_drawn_on_cards`, `the_banner_sits_between_the_mats`).
- Process slip: the worker left a `sleep 280` shell running; the lead stopped it.
- Ruling (concern 1, a plan defect: the plan's pile click can't reach a pile under the window): the trash look's header gets a button for the other trash ("The bot's trash (n)" / "Your trash (n)"), which sends `ShowTrash(Some(other))`. Close and Esc still close it. Test-first, with one real-picking click; README updated. Sent to the worker before review. — Why: switching was a planned behavior, and the whole-table window (the duck's call, adopted) makes the pile unreachable. — Cost if wrong: one button.
- Ruling: concerns 2–4 go to review as they are. Why: they are judgments about the banner's behavior and test scope, for the reviewer. Cost if wrong: one fix round.
- Task 4 switch button: DONE. `the_trash_look_switches_by_its_button` failed first (no button), then passed, with a real `click_at` each way. Tests: app layout 48, logic 19, start_screen 3, ui_tree 55, art 1; play ok; clippy clean. README updated.
- Process slip: two of the worker's screenshot shells were still running 14 minutes later (an `optcg-app --effect-step` process that had saved its picture but not exited). The lead stopped them, and re-ran the same `--effect-step` and a plain `--moves 12` shot on the current build: each exited in 2–3 s with rc 0. So it was a leftover from the worker's earlier build, not a bug.
- Task 4 review: dispatched (opus, id a6f2415995fa8863d) on `bd2/task-4-package.diff`, with named risks: hidden cards in the banner, R21, Esc and what closes the look, the banner's clipping, and the two exemptions.
- Task 4 review (opus, id a6f2415995fa8863d): spec ❌; quality "Needs fixes" (3 Important). The reviewer checked four risks and found each safe: hidden cards (the banner's tray shows only while I decide and no window is up), R21, the two test exemptions (they hide no real check) and one window at a time.
  - Important 1: the pile toggle survives ruling 7. The bot's pile pokes ~40 pt above the window, so a real click still switches or closes the look; the tests assert it through `activate`; the README says both piles are covered.
  - Important 2: the look loses its scroll on every bot move (ruling 1's key holds the serial), contrary to the README and the old viewer.
  - Important 3: README:227 and README:318 are false ("among the cards of the moment").
  - Spec: the trash look's count assertions were loosened.
- Ruling (Important 1): a left click on a Trash pile always opens that trash, opening the look or switching to it, and never closes it. Close, Esc, a new game and game end close it. — Why: the bot's pile can still be reached above the window, and an open-only click can't surprise. — Cost if wrong: one click rule.
- Ruling (Important 2, revising pre-flight ruling 3 for the look): the trash look's scroll is keyed by (game, side), as the old viewer's was; a moment's window keeps (game, serial). — Why: the driver plays the bot while the look is open, and the old viewer kept its place. — Cost if wrong: a scroll that resets.
- Task 4: minor (deferred):
  - Banner pictures past 40% of the banner are cut with no sign; at 1280×800 that is past 6 cards (resolving + 5 revealed).
  - No banner check with Show everything on. No test pins an option naming a banner-only card landing in the banner row.
  - Stale "trash viewer" comments (center.rs:78, layout.rs:142/155/169). Test-helper tidy-ups at layout.rs:3176 and 2787.
  - The report's line count (472, not about 430).
- Task 4: ⚠️ resolved: `--scroll-trash` with the window is re-shot in the fix round. "A new game closes it" rests on commands.rs:223, unchanged and covered by part 1's tests.
- Task 4: fix round 1 dispatched (resumed the worker) with 4 findings (`bd2/task-4-findings-r1.md`). Fix base: `bd2/fix-t4r1-base`.
- Task 4: fix round 1/5 (4 addressed, 0 open: the pile click only opens, the look keeps its scroll across bot moves, the README lines, the pinned counts of 9 to a row and 27 whole; fix-t4r1-base..live). Re-review (sonnet, id a8c64dd71ef087b4b): all addressed, no new breakage. The fix report gave suite counts rather than raw output (noted).
- R61 (for the E2 ledger at Task 6), the trash look and the banner's pictures:
  - **The trash look.** A left click on a Trash pile opens that trash in the window, look only, or switches to it, and never closes it. The window has the title "Your trash (n), oldest first" or "The bot's trash (n), oldest first", a header button for the other trash, every card at `POPUP_CARD` (they read on a click), and Close. Close, Esc (after the flag dialog, the reader and a card menu), a new game and game end close it. Its scroll is kept per game and side. At 1280×800 it shows 9 to a row and 27 whole.
  - **One window at a time:** the trash look comes first, then the moment's window. A move that opens a moment closes the look.
  - **The banner.** At its left, the card resolving, then (while I decide, with no window up) the tray's cards: a reveal, or a [Trigger] resolving. They are `BANNER_CARD` pictures (40×56 at 1280×800) that read on a click, carry no symbols, and are cut past 40% of the banner. While the bot decides, only its resolving card shows.
  - **The right margin** holds the bot's hand and End turn only.
  - Replaces R53 (the trash viewer's place) and R52's interim choice area; amends R46 (what closes the look) and R55 (the right margin).
- Task 4: complete (base-t4..live, review clean after 1 fix round).
- Task 5: base snapshot `bd2/base-t5` taken. Worker dispatched (sonnet, poteto-agent, id aa8011efa7ecf2954) with the brief, the constraints and five rulings:
  - the "isn't hidden" check moved from Task 2;
  - nothing is played for a hidden window, except by the only-choice switch, and Hide lasts one decision;
  - the bar reads "{title} · Show", for moments only;
  - the bar must clear my hand and End turn;
  - the README.

  Its report goes to `bd2/task-5-report.md`.
- Task 5 worker: DONE_WITH_CONCERNS. Tests: app 50+21+3+58+1 passed; play ok; clippy clean. RED was a compile failure on the new names. Screenshot `bd2/t5-hidden.png`: the bar "Cross Guild's effect · the top 4 cards of your deck · Show" sits centered at the table's foot, over part of my Cost area, with my hand and the mats in view. The lead looked at it. Concerns:
  - `popup.rs` is 552 lines;
  - the layout helper `window_buttons` skips `HideButton`, which sits in the header;
  - the bar is capped at the mats' width, so no narrowing was needed;
  - no driver change was needed.
- Task 5 review: dispatched (opus, id a43fd19aeb73e9329) on `bd2/task-5-package.diff`.
- Task 5 review (opus, id a43fd19aeb73e9329): spec ❌; quality "Needs fixes" (1 Important, 12 Minor). The reviewer checked several risks and found each safe: hidden state can't outlive its decision (it is keyed by serial; a new game, Continue and Play again reset it), the driver needed no change (`windowed()` asks whether a window exists, not whether it is drawn), the `window_buttons` change hides no check, and the bar's drawing order.
  - Important 1: the window's scroll is lost after Hide → trash look → Close → Show, because one `Kept` slot holds both scrolls.
- ⚠️ resolved: "Hide shows whole and can be clicked at every shape" is confirmed a real gap (no real-picking click on Hide), so it joins the fix. The missing raw test output is asked for in the fix report.
- Task 5: minor (deferred):
  - The End turn overlap check never runs at a search; the bar's z is untested.
  - The bar copies the button's style field by field (popup.rs:205–215).
  - Formatting: lib.rs:53 and ui_tree.rs:15 run past 100 columns; indentation at popup.rs:205–215.
  - `popup.rs` is 552 lines; the bar's ~50 lines could be their own module.
  - README nits: a blank line at :214; "at the right of the title".
  - The first round's tests were seen failing only to compile.
  - shot.rs repeats `HidePopUp`'s check rather than sending the command.
- Task 5: for Zach at the end: the bar covers part of my Cost area while hidden, as the spec places it ("at the bottom of the table").
- Task 5: fix round 1 dispatched (resumed the worker) with 3 findings (`bd2/task-5-findings-r1.md`): the two scrolls, a real-picking Hide click, and the put-back kind in `a_new_decision_shows_the_window`. Fix base: `bd2/fix-t5r1-base`.
- Task 5: fix round 1/5 (3 addressed, 0 open: the moment's and the look's scrolls kept apart, a real-picking Hide click at every shape, and the put-back kind; fix-t5r1-base..live). Re-review (sonnet, id a40ea4e29a99eeca7): all addressed, no new breakage. `popup.rs` is 572 lines (noted for the final review).
- R62 (for the E2 ledger at Task 6), Hide:
  - "Hide" sits at the far right of a moment's window header, never the trash look's. It tucks the window into the `PopUpBar`, "{title} · Show", centered at the table's foot (no wider than the mats) at z 4. A click on the bar brings the window back with its selection and scroll as they were.
  - Hide lasts for the decision it was pressed in. A new decision, a new game, Continue and Play again show the window again.
  - While hidden, the table is as with no window (cards read, menus open, the Tools and Log work), and the trash look shows in the bar's place until it closes. R28's automatic play still waits; the only-choice switch, when on, still plays. Esc neither hides nor shows. New flag `--hide`.
- Task 5: complete (base-t5..live, review clean after 1 fix round).
- Task 6 step 1 (the lead's bookkeeping): done. The E2 ledger has "Rulings after the board redesign, part 2" with R58–R62. Replaced: R52 (the interim choice area) and R53. Amended: R21, R22/R35, R28, R39, R46, R54, R55 and R56. In-place pointers were added on R21, R22, R28, R35, R39, R46, R52, R53 and R54. A backup of the ledger before the edit is at `bd2/e2-ledger-before-part2.md`.
- Task 6: base snapshot `bd2/base-t6` taken for the README read-through, the checks and the screenshots.
- Task 6 worker: DONE.
  - Checks: app tests, play tests, clippy and the workspace without app and play all pass, with no Python used. Only `crates/app` and `crates/play` changed since base-t1. `engine/` is 8.0 GB.
  - README: already true; one stale doc comment fixed (center.rs:78).
  - Screenshots: 7 shots × 2 sizes in `bd2/zach/`, every process exited 0.
  - The worker noted two looks for Zach: the hidden bar covers part of my Cost area, and at 1280×800 the window covers the Bot/You labels, so "You" shows as a cut-off "Y".
- Task 6: complete.
- Final review: whole-part package `bd2/part2-package.diff` (base-t1..live, 7,243 lines, 28 files); `bd2/base-final` snapshot taken for the fix wave.
- Final review (opus, id a48d81c759d4f39ff): "Ready to show Zach? With fixes." No Critical; 1 Important; Minors.
  - The reviewer found each of these sound: the log and playtest words unchanged, no hidden-card leak, all state keyed correctly, the driver change, the removals, the windows' interplay, and the Review Focus tests. Nothing changed outside `crates/app`, `crates/play` and the README.
  - Important 1 (a plan defect): the Hide bar, centered at the table's foot, covers my Cost area's DON!! count, because R55 puts my mat at the table's foot.
  - Minors: the window clips the "Bot"/"You" labels; the reader shows "[Trigger] [Trigger]"; README:246–247 put the picks-several buttons in the banner; an empty window waits for None; the window has no battle line; `shown()` is an identity wrapper; stale docs; window cards lack the counter badge.
  - No split of `popup.rs` is warranted now; move the trash look out at part 3.
- Ruling (Important 1, amending R62): the Hide bar sits at the foot of the right margin, in End turn's place (End turn is never offered during a moment). It reads "Show the window" with the title under it, and overlaps no mat or hand card. — Why: it then covers nothing on the table and is still "a bar at the bottom of the table". — Cost if wrong: Zach may prefer another place; it's one node's position.
- Ruling: the fix wave takes the Important plus the Minors the triage marked "fix now": the labels, the reader prefix and README:246–247. It also takes three cheap items: an empty window keeps R28's at-once play, the only-choice test's log line is pinned, and the stale docs are fixed. — Why: Zach would see the first four at once, and the log-line pin is insurance for part 3. — Cost if wrong: small.
- Ruling: these can wait, and go to Zach as open looks:
  - the window has no battle line (Hide shows it);
  - window cards lack the amber counter badge;
  - the [Trigger] buttons are in engine order ("Don't use" first);
  - half-cards peek out around the window's 16 pt inset;
  - the window has empty space at 1920.

  The other deferred minors stay deferred, per the reviewer's triage. — Why: none is wrong behavior. — Cost if wrong: a later polish round.
- Ledger note on R59: the driver waits for any window, not only Search, TrashPick or Pick. That is the same in practice, since put-backs and [Trigger]s never meet R28.
- Final fix wave: dispatched (sonnet, poteto-agent, id ac42ac4727fd5dd66) with `bd2/final-fix-brief.md` (7 fixes). Fix base: `bd2/base-final`.
- Final fix wave worker: DONE_WITH_CONCERNS.
  - All 7 fixes done, with RED seen for Fixes 1, 2, 3 and 5. Fix 6 is a pin that passed at once (no code change). App and play all pass; clippy clean.
  - Fix 5: Senor Pink with an empty trash does reach an empty window, now played at once with R28's line.
  - The lead looked at the re-shot `hidden-1280.png`: the bar "Show the window" / the title sits at the foot of the right margin, the DON!! count "0 active · 1 rested" shows, and the Bot/You labels are back.
- Concerns:
  - Two bar-test assertions (title width, bar height) were never seen failing.
  - The worker's first screenshot batch left 4 stray files with spaces in their names in `bd2/zach/`. Its delete was blocked by a safety check, and it asked the lead to remove them. The lead declined: it won't do what a worker's check blocked. The files are scratch only and won't be sent to Zach.
- Final fix wave re-review: dispatched (sonnet, id addc25ddf07acab53) on `bd2/final-fix.diff`.
- Final fix wave re-review (sonnet, id addc25ddf07acab53): all 7 addressed, no new Critical/Important breakage. Minor: `crates/play/src/popup.rs:1–2` and the `lib.rs` `pub use` lines run long. The bar is hidden during a trash look, as intended.
- The lead updated the E2 ledger's part-2 section to the fix wave: R62's bar sits at the right margin's foot; R59 and the R28 amendment say an empty window still plays at once; R59 notes that the player labels hide under a window.
- The lead's final check on the final tree: `cargo test --release -p optcg_app -p optcg_play -q`, 25 binaries `test result: ok`, 183 passed, 0 failed, no warnings (output in `bd2/lead-final-check.txt`). Clippy clean. `engine/` is 8.0 GB. The lead re-took the five 1280×800 shots made before the label fix (putback, trigger, trash, search-panels, banner); each exited rc 0, and the put-back shot shows no clipped labels.
- Part 2 finished on the lead's side. Screenshots for Zach are in `bd2/zach/` (the seven `*-1280.png` are current; the `*-1920.png` predate the fix wave's label and bar changes, except `hidden-1920.png`). The scratch workspace `bd2/` is kept until Zach has seen them. Part 3 starts only after Zach says the pop-up is right.
- 2026-12-06 05:37 CST (11:37 UTC): the training session reports the look-ahead tree run has finished (1,000 games, no engine errors), so the E3 wheel and the 4 cores are free. It will say before starting another engine run. Part 2 needed neither.
- **Zach (2026-12-06):** asked "Does the pop-up look right?", answered "Looks right". That approves part 2's pop-up window as built, with the open looks above left for a later polish round.
- Next: part 3 (replays) needs its own plan, written and approved by Zach before building.
