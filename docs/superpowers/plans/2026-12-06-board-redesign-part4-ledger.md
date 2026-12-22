# SDD ledger — plan: docs/superpowers/plans/2026-12-06-board-redesign-part4-activate.md

Spec: `docs/superpowers/specs/2026-12-05-test-board-redesign-design.md`, section "4. Buttons on cards" (approved by Zach 2026-12-05). Plan approved for building on 2026-12-06 when Zach answered "Build it", keeping the menu's "Use …'s effect" item. It runs as parts 1–3 did: a worker and a reviewer per task.

How this runs, as in parts 1–3: no git at all, so there are no commits.
- **Base:** before each task, an rsync snapshot of `engine/crates` (without `target`), `Cargo.toml`, `Cargo.lock` and `README.md` goes to `scratchpad/bd4/base-tN/`.
- **Review package:** `diff -ruN` of that snapshot against the live tree.
- **Scratch files:** briefs, reports and packages are in `scratchpad/bd4/`, under the session scratchpad `<tmp>/a69fb53b-89c9-4152-82d3-f54a9db64542/scratchpad/`. `bd4/constraints.md` holds the plan's Global Constraints plus the standing rules, and goes to every worker and reviewer.
- **Models:** workers are `pstack:poteto-agent` on sonnet, reviewers general-purpose on opus (sonnet for scoped re-reviews).
- **Training session:** its runs use the installed engine package from Nov 28. It asked for no engine log-line changes and no rebuild of that package until it sends "engine free". Part 4 changes only `optcg_app`, so it needs neither. Builds run under `nice -n 10`.

Before the plan, an independent reviewer on another model answered the design questions without seeing the lead's picks (`bd4/duck-answer.md`, `bd4/lead-picks.md`). The plan took its placement (top of the card, tags below) and its "no drawing level of its own"; Zach kept the lead's call to keep the menu item.

## Pre-flight scan

| Tasks | Shared file or interface | Found |
|---|---|---|
| 1 → 2 | `activations` (crate-private) used by `shot.rs`'s `holds`; `Until` in `lib.rs` | Compatible: same crate. |
| 1 → 2 | R71 and the amendments Task 1's ledger line names; Task 2 writes them into the E2 ledger | Compatible. |

| Task | Agrees with itself? |
|---|---|
| 1 | Yes, with P1–P3. The cards are right: OP09-048 (Mihawk) is a {Cross Guild} Character, so Buggy's ability has a target; Mr. 3 OP16-056 costs 4, Loguetown EB01-030 is a Stage (cost 2), the Cross Guild Event OP09-057 costs 1, all within 10 DON!!. The names it uses exist: `Buttons::new`, `plays`, `OptionButton`, `OptionCard`, `CardMenu`, `BoxLook`, `StatusBadge`, `CardNode`, `Session::around`, `session.game()`, `session.me()`, `my_options`, `reaches`, `click_at`, `layout_app`, `put_in_position_of`, `mr3_search`, `CROSS_GUILD_TOP`, `FILLER`. |
| 2 | Yes. The README lines it edits exist ("**A card's moves are in its menu.**", "While the mouse is on a move button, the card it names gets a cyan outline", the `--effect-step` bullet), and so do R21 and R38 in the E2 ledger. |

- Ruling P1: in `a_click_on_activate_plays_it_and_opens_no_menu`, "Open Loguetown's menu" becomes "open the hand Event's menu with `UiCommand::Select(event)`, then assert `reaches` at the Mr. 3 button's center before the click". — Why: a menu opened from the Stage opens upward, at drawing level 5, and can cover the Mr. 3's button in the Characters row above it; the test is about one move with some menu open, and a hand card's menu opens in the left margin. — Cost if wrong: none; the test still checks one move and a closed menu.
- Ruling P2: `a_replay_shows_no_activate_where_play_offered_one` draws, so it starts its game in `layout_app(dir)` with `UiCommand::Start(setup(&app, …))` as `started` does, instead of `started` (whose app draws nothing). — Why: counting `ActivateButton`s needs the board drawn. — Cost if wrong: none.
- Ruling P3: the unit test in `buttons.rs` gets its card data from `optcg_cards::testing::real_db()`; the app's dev-dependency on `optcg_core` with `testing` turns on `optcg_cards/testing`. — Why: the plan names `Session::around` and a Scenario but not where the data comes from. — Cost if wrong: none.

## Tasks

- Task 1: dispatched (base `bd4/base-t1`, worker pstack:poteto-agent on sonnet, agent a89aa018b29b49ce6).
- Task 1: worker reported DONE_WITH_CONCERNS (full app suite and clippy green; report `bd4/task-1-report.md`). Concerns, both accepted before review:
  - Ruling P4: the activate position's Character is P-033 Monkey.D.Luffy ("place this Character at the bottom of the owner's deck: draw 1") instead of Mr. 3 OP16-056. — Why: Mr. 3's second step has no card to choose, and the board plays that at once, so a click moved the serial by two; the brief allowed a swap of the same role. — Cost if wrong: none; same role, rested or not.
  - Ruling P5: `paint_highlights` moves from `UiPlugin`'s window-only systems to `BoardPlugin`, run while `Play` exists. — Why: the headless layout app has only `BoardPlugin`, and the hover test needs it; `UiPlugin` adds `BoardPlugin`, so the real window runs it as before. — Cost if wrong: the reviewer finds a frame-order difference; one line back.
- Task 1: review r1 (opus, `bd4/task-1-findings-r1.md`): spec ✅, quality approved; 0 Critical, 0 Important, 6 Minor. The one ⚠️ (the ledger line isn't in the diff) is answered below: the worker was told to leave it to the controller.
- Task 1 ledger line. Rulings, for Task 2 to write into the E2 ledger:
  - **R71, the Activate button.** A card on Zach's mat (Leader, Character, Stage) that exactly one of Zach's options activates (`Action::Activate`) shows an **Activate** button inside the top of its face, centered, 2 points below the face's top edge (the turned face's top on a rested card), upright. The card's tags move down by 18 points below it. A click plays that option, closes any open menu and opens none; a right click on the button reads nothing. A card with two such options has no button, and its menu holds both. Never on an Event in the hand, the bot's cards, a card's copy in the banner, window or reader, or in a replay. The card's menu keeps its "Use …'s effect" item (Zach's choice). Hovering the button gives the card the cyan outline, as any move button does.
  - **R21 amended:** an Activate option of a card on Zach's mat has two buttons, the menu item and the card's button. Every other option keeps exactly one.
  - **R38 amended:** the button sits at the top of the card, above the symbols' band, and the tags move below it.
  - **R64 amended** (the ledger first said R65; the final review caught it): nothing in a replay acts, the Activate button included.
- Task 1 deferred minors (for the final review to weigh; details in `bd4/task-1-findings-r1.md`): M1 the doc comment claims the button draws over a rested card's chip overlay and DON!! count, which are spawned after it; M2 `activate_does_what_the_menu_item_does` takes the first menu `OptionButton` instead of the one labelled "Use …'s effect"; M3 the layout test's `mat_card` lacks `mat_box`'s `Zone` filter and is duplicated inline; M4 `activate_buttons` and the card-id lookup are duplicated across test files; M5 no test for the right click on the button, or for clearance of the power chip, DON!! count and tucked DON!!; M6 unverified: a just-played card with a button at 45×61 (both panels open) may push its power chip past the face's bottom.
- Task 1: complete (base `bd4/base-t1` → live, review clean, 6 minors deferred).
- Task 2: dispatched (base `bd4/base-t2`, which also holds `e2-ledger.md`, the E2 ledger before Task 2).
- Task 2: worker reported DONE_WITH_CONCERNS (app suite and clippy green; report `bd4/task-2-report.md`). Concerns are observations: `./play.sh` has no execute bit on this Mac, so shots ran with `sh play.sh`; no shot of a just-played card with a button (Task 1's M6 covers that question). Screenshots: `bd4/shots/activate.png` and `bd4/shots/activate-panels.png`, from `sh play.sh --mine buggy_user --bots rocks --seed 1 --activate [--tools --log] --screenshot <path>` (the button on the Buggy Leader at move 35). The lead looked at the panels-open shot: the button sits inside the top of the Leader's face, nothing covers it.
- Task 2: review r1 dispatched (sonnet; small diff).
- Task 2: review r1 (sonnet, `bd4/task-2-findings-r1.md`): spec ✅, quality approved; 0 Critical, 0 Important, 4 Minor, deferred: T2-M1 the `--activate` addition lengthens an already long line in `shot.rs`'s module comment; T2-M2 the panels-open shot can't answer Task 1's M6 (no just-played card); T2-M3 the E2 ledger's R71 drops the `Action::Activate` mention (same substance); T2-M4 the screenshot commands belong in this ledger (they are, in the Task 2 report line above).
- Task 2: complete (base `bd4/base-t2` → live, review clean, 4 minors deferred).

## Final review

- Package `bd4/part4-package.diff`: `bd4/base-t1` (before part 4) against the live tree, plus the E2 ledger from `bd4/base-t2/e2-ledger.md`. Reviewer on opus, with the deferred minors of both tasks to triage.
- Final review (opus, `bd4/final-findings.md`): **ready**; 0 Critical, 0 Important, 5 Minor; nothing must be fixed first.
  - It answered Task 1's M6 by measuring a throwaway test (deleted after; the tree left as found): at 1280×800 with both panels open, a just-played card with a button (face 45×62) has the button at 465–481, the two-line "just played" tag at 483–511 and the power chip at 511–525, ending exactly on the face's bottom edge. Nothing is clipped. It also confirmed by test that a right click on the button reads nothing and one on the face opens the reader (M5a). Full suite 192 passed.
  - New minors: N1 a rested, just-played card with a button, panels open, would draw its power chip about 17 points below the turned card (worked out from the code; no test position can make a card both rested and just played); N2 on a rested card with panels open, the button covers the top 9 of 26 points of a status symbol; N3 the ledgers named R65 for "nothing in a replay acts", where R64 is the look-only ruling; N4 the README doesn't say a card with two Activate abilities gets no button; N5 on a card with no picture the button covers its name's first line (every mat card of the board's decks has a picture).
  - Triage of deferred minors: M1–M5 and T2-M1 can wait; M6, T2-M2 and T2-M4 answered or closed; T2-M3 needs no change.
- Fix wave: N3, N4 and M1, the reviewer's cheapest worthwhile items, in one fix round (base `bd4/base-fix`, which holds `e2-ledger.md` too). The lead fixed N3 in this ledger and the plan directly. Left as they are, for Zach to judge on the screenshots: N1, N2, N5, M2–M5, T2-M1.
- Fix wave done (sonnet; `bd4/fix-report.md`): N3 (the E2 ledger names R64, and R64's line got the part 4 note like R21 and R38), N4 (the README bullet says a card with two usable [Activate: Main] abilities has no button and both are in its menu), M1 (the button is drawn as the slot's last overlay, just before the menu; its doc comment matches). Scoped re-review (sonnet; `bd4/fix-findings.md`): all three fixed, no new findings.
- Final checks by the lead after the fix wave: `nice -n 10 cargo test --release -p optcg_app -q` 192 passed, 0 failed (`bd4/final-app-test.txt`); clippy `-D warnings` clean (`bd4/final-clippy.txt`). Against `bd4/base-t1`, only `crates/app` changed; `Cargo.toml` and `Cargo.lock` unchanged; `engine/playtests/` gained no file; `engine/` is 8.9 GB.
- Ruling P6: keep `bd4/` (snapshots, briefs, reports, screenshots) until Zach approves part 4, as `bd3/` was kept. — Why: the screenshots Zach reviews live there, and the no-git snapshots are the only record of each task's diff. — Cost if wrong: about 7 MB of scratch.
- Part 4 built and reviewed; waiting for Zach to look at the screenshots.
- **Part 4 approved (2026-12-06).** Asked "Does the Activate button look right?" after the two screenshots, Zach answered in chat: "Looks right". The board redesign spec's four parts are all built and approved. `bd4/` stays in the session scratch, as `bd3/` does. Still deferred: N1, N2, N5, M2–M5 and T2-M1.
