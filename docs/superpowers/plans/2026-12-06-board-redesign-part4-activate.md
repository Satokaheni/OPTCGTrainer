# Board redesign, part 4: the Activate button — Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** A card on Zach's mat whose [Activate: Main] ability they can use right now shows an **Activate** button at the top of the card, and a click on it uses the ability, as the card menu's item does.

**Architecture:**
- `Buttons::new` (`crates/app/src/buttons.rs`) already sorts Zach's options by where they go. It gains a map of the cards on Zach's mat that the engine offers to activate, with that one option each. The option also stays in the card's menu.
- `spawn_card` (`crates/app/src/card.rs`) draws the button inside the top of the card's face. It is a child of the card's slot, not of the card, so it stays upright on a rested card. The card's tags ("just played") move down below it. It is built with `buttons::plays`, so it sends the same `Choose` the menu item sends and lights the card's cyan outline on hover.
- Nothing changes outside `optcg_app`. A replay's read-only session has no options, so a replay draws no button.

**Tech Stack:** Rust, Bevy 0.20 UI (release builds only), the headless app tests in `crates/app/tests`.

**Spec:** `docs/superpowers/specs/2026-12-05-test-board-redesign-design.md`, section "4. Buttons on cards", plus Goals, Anti-goals, Constraints and "Left to the builder". Board rulings R1–R70 are in `docs/superpowers/plans/2026-11-14-rust-engine-e2-ledger.md`.

## Global Constraints

- **What may change:** `engine/crates/app`, `engine/README.md` and the ledgers. `optcg_play`, `optcg_core`, `optcg_cards`, `optcg_simfmt`, `optcg_conform` and `crates/py` don't change. No new dependency.
- **The log's words don't change,** and neither do the moves a file records.
- Never run any git command, for any reason. Never run `cargo fmt` in any form. Never edit or write under `engine/playtests/`; tests use temp folders.
- **Builds and tests** run only with `--release`, under `nice -n 10`, from `engine/`:
  - `nice -n 10 cargo test --release -p optcg_app -q`
  - `nice -n 10 cargo clippy --release -p optcg_app --all-targets -- -D warnings`
- **Python:** never install into `python/.venv`, and never run `tools/py_test.sh` or `tools/py_build.sh`. Part 4 needs neither.
- **Window sizes:** the board works at 1280×800, the smallest, and larger. Layout tests run at 1280×800, with the tools menu and the Log both open where the test says so. Mat cards are 75×104 points with both panels closed and about 45×61 with both open.
- **Hidden cards:** the button names only Zach's own cards on their mat, which both players see. It shows nothing new.
- **Drawing order:** unchanged: attack arrow 2 < banner 3 < the window and its Hide bar 4 < card menus and the replay bar 5 < reader 6 < dragged put-back card 8 < flag dialog 10. The button has no `GlobalZIndex`: it draws in its card's slot, above the card, its chips and its symbols, and under everything above.
- **The reference site:** no name, logo, image, font file or code from it. The button borrows only the idea of a small "Activate" pill on the card. System fonts only; nothing downloads.
- **Disk:** `engine/` stays under 10 GB.
- **Words:** plain language in the board and the README; Zach uses they/them. The button's one word is **Activate**.
- **Tests first:** every behavior change gets its test first, seen failing, then passing.
- **Rulings:** list each R-ruling a task replaces or amends in its ledger line. New rulings continue from R71.

## Review Focus

1. **A click on the button opens the card's menu too, or the button's row steals clicks meant for the card.** A click on the button plays exactly one move and opens no menu, even with another card's menu open; a click on the card away from the button opens the card's menu as before. Task 1: `a_click_on_activate_plays_it_and_opens_no_menu`.
2. **The button hides the power, the DON!! count, a status symbol or a tag.** At 1280×800 with both panels closed, the button lies in the top part of the face, above the band where the 26-point symbols sit, and a "just played" tag lies wholly below it. Task 1: `activate_sits_at_the_top_of_its_card`.
3. **A rested card.** The button stays upright, at the top of the turned face, and can be clicked. Task 1: `the_activate_button_stays_upright_on_a_rested_card`.
4. **A button that outlives its ability.** Once the ability is used (its cost paid, the card gone), the button goes; at every decision of random games, the cards with a button are exactly the cards the engine offers to activate. Task 1: `every_option_has_one_button` (extended) and `activate_does_what_the_menu_item_does`.
5. **The narrowest window.** At 1280×800 with both panels open, every button can be clicked at its center, starts inside its card's face, and overlaps no other card. Task 1: `activate_stays_reachable_with_both_panels_open`.

## Files

- `crates/app/src/buttons.rs`: `activations`, `Buttons.activate`, `ActivateButton` (Task 1).
- `crates/app/src/card.rs`: the button on the slot, and the tags moved below it (Task 1).
- `crates/app/src/shot.rs`, `lib.rs` (`Until`), `main.rs` (flag): `--activate` (Task 2).
- Tests: `crates/app/tests/ui_tree.rs`, `layout.rs`, `replay.rs`, `common/mod.rs` (Task 1).
- `engine/README.md`, the E2 ledger and the part 4 ledger (Task 2).

---

### Task 1: The Activate button

**Files:**
- Modify: `crates/app/src/buttons.rs`, `crates/app/src/card.rs`
- Test: `crates/app/tests/common/mod.rs`, `ui_tree.rs`, `layout.rs`, `replay.rs`; a `#[cfg(test)] mod tests` in `buttons.rs`

**Interfaces:**
- Consumes: `Buttons::new(board: &Board, options: Vec<OptionView>, serial: u64)`, `buttons::plays(serial, &OptionView)`, `OptionView` (`index`, `card`, `action`), `Board.me.{leader, characters, stage}`.
- Produces:

```rust
// optcg_app::buttons
/// The cards on my mat (Leader, Characters, Stage) that exactly one of my options activates
/// (`Action::Activate`), with that option. A card with two such options is left out.
pub(crate) fn activations(board: &Board, options: &[OptionView]) -> HashMap<Uid, OptionView>;
pub(crate) struct Buttons { /* …, */ pub activate: HashMap<Uid, OptionView> }
/// The Activate button on the card `uid`. Reachable from the tests the way `OptionButton` is.
#[derive(Component)] pub struct ActivateButton { pub uid: Uid }
```

**Which cards.**
- `Buttons::new` fills `activate` from `activations`. It stays empty while Zach puts cards back (the early return) and when no option activates a card on the mat.
- The option also keeps its place in `menu`: the menu still lists **Use {name}'s effect**.
- An Event in the hand never gets the button (its option names a hand card). The bot's cards never do (the options are Zach's). A card's copy in the banner, the window or the reader never does: only `Size::Mat(Whose::Mine)` draws it. A replay never does (its session has no options).

**Where and how it looks.**
- It sits inside the top of the card's face, centered, 2 points below the face's top edge (`edges.top` in `spawn_card`: 0 for an upright card, the turned face's top for a rested one). Not at the bottom: the power chip, the DON!! count and the tucked DON!! are there, and on a rested card the bottom band runs into the symbols.
- It is a child of the card's **slot**, spawned after the status symbols, in a full-width row that is `Pickable::IGNORE`. The row centers the button, so a button wider than its card overflows equally on both sides, as the status symbols do (R38). It has no `GlobalZIndex`.
- The tags move down: `chips` takes the room to leave above its top column, `ACTIVATE_ROOM = 18.0` points when the card has a button and 0 otherwise, for the upright card's chips and the turned card's slot chips alike. If the measured button is taller than 16 points, raise `ACTIVATE_ROOM` until `activate_sits_at_the_top_of_its_card` passes.
- The button: `ActivateButton { uid }`, `plays(serial, &option)`, `Button`, `Hovered`, `Look::Chosen`; the word **Activate** at `style::TINY`, centered; padding 3 points across and 0 down, a 1-point border in `style::ACTIONABLE`, fully rounded ends. The padding, the text size and `ACTIVATE_ROOM` are in points and don't grow with the mats, like the chips and symbols.
- A click plays the option (`UiCommand::Choose { serial, index }`). A `Button` stops the click (`primary_button.rs`), so the card under it never opens its menu. The move clears any open menu (`Play::commit`). A right click on the button reads nothing; a right click elsewhere on the card still reads it.

- [ ] **Step 1: Write the failing tests.**
  - `common/mod.rs`: constants `ACT_CHARACTER = "OP16-056"` (Mr. 3: "trash this Character: draw 2", usable rested or not), `ACT_STAGE = "EB01-030"` (Loguetown), `ACT_BY_RESTING = "OP17-044"` (Captain John: "rest this Character", so not while rested), `MAIN_EVENT = "OP09-057"` (the Cross Guild Event). Helper `activate_position(app)`: `put_in_position_of(app, ["OP09-042", "OP17-039"], …)` with Zach's field `[ACT_CHARACTER, ACT_STAGE]`, rested field `[ACT_CHARACTER, ACT_BY_RESTING]`, hand `[MAIN_EVENT, CROSS_GUILD_TOP[1], ACT_CHARACTER, FILLER]` and DON!! `(10, 0, 0)`. It asserts that the engine's `Action::Activate` options name exactly the Buggy Leader, both Mr. 3s, Loguetown and the Event, and fails with the options listed otherwise. If a card's condition isn't met as written, swap in a card of the same role from the same deck lists and say so in the report.
  - `ui_tree.rs`:
    - `activate_shows_on_my_table_cards_the_engine_offers`: the `ActivateButton` uids are exactly the Leader, both Mr. 3s and Loguetown; none is on Captain John or on any hand card; each button's text is "Activate"; each card with one keeps its green outline (`BoxLook` width 2, `style::ACTIONABLE`).
    - `activate_does_what_the_menu_item_does`: for the active Mr. 3, `Select` it; its menu holds an `OptionButton` labelled "Use {Mr. 3's name}'s effect" whose `index` equals the `ActivateButton`'s `OptionButton.index`. `Deselect`, then activate the button: the serial goes up by one and no `ActivateButton` names that Mr. 3 any more.
    - `no_activate_on_the_bots_turn_or_in_a_window`: after Zach's End turn, at each bot decision, no `ActivateButton`; at `mr3_search(app, 2, CROSS_GUILD_TOP)`, none.
    - `every_option_has_one_button` (extend `one_button_each` and `placed_buttons`): a new `Place::OnCard(Uid)`, found from an `ActivateButton` ancestor. An `Action::Activate` option naming a card on Zach's mat has exactly two places, `Menu(uid)` and `OnCard(uid)`; every other option keeps exactly one. The final count adds the `OnCard` buttons. The set of `OnCard` uids equals `activations(...)`'s keys as the test recomputes them from `session.options()` and the board (Leader, Characters, Stage of `board.me`). A new counter of decisions with an `OnCard` button is asserted above 0 over the walk; if the walks meet none, lengthen them rather than drop the check.
  - `buttons.rs` unit test `two_activates_on_one_card_get_no_button`: from `Session::around` of a Scenario with one active `ACT_CHARACTER`, take `options()`, push a copy of its Activate option with `index = options.len()`, and call `Buttons::new`: `activate` has no entry for that card, and `menu[&uid]` holds both options.
  - `layout.rs` (the activate position at 1280×800):
    - `activate_sits_at_the_top_of_its_card` (both panels closed): for each `ActivateButton`, with `face` the card's `CardNode` rect (turned about its center for a rested card, so it spans the node's height across and its width down): the button's horizontal center is within 1 point of the face's; `button.min.y >= face.min.y + 1.5`; `button.max.y <= face.center().y - 13.0 + 0.5` (above the symbols' 26-point band); it overlaps no other `CardNode`. Then play the Mr. 3 in the hand (its "Play …" option): the new Mr. 3 shows a button, and the "just played" text under its `CardNode` lies wholly below the button.
    - `activate_stays_reachable_with_both_panels_open` (tools and Log open): each button is reached at its center (`reaches`), `button.min.y >= face.min.y + 1.5`, and it overlaps no other `CardNode`.
    - `a_click_on_activate_plays_it_and_opens_no_menu` (both panels closed, pickable): move the mouse to the active Mr. 3's button center: the Mr. 3's `Outline` color is `style::POINTED`. Open Loguetown's menu (`click_at` its face's center). Then `click_at` the Mr. 3's button center: the serial goes up by exactly one, `Play.selected` is `None` and no `CardMenu` exists. Then `click_at` Loguetown's face, 10 points above its bottom and at its horizontal center: its menu opens (`Play.selected == Some(loguetown)`).
    - `the_activate_button_stays_upright_on_a_rested_card`: the rested Mr. 3's button has no `UiTransform` rotation on itself or any ancestor up to its slot, it is wider than tall, it lies within the turned face from top to bottom, and it is reached at its center.
  - `replay.rs` `a_replay_shows_no_activate_where_play_offered_one`: `started` a game (Zach plays `rocks`, `BotSpeed::Step`), choose at random with `update_choosing` until Zach decides and `session.options()` holds an `Action::Activate` naming a card of `board.me`'s Leader, Characters or Stage (`activations` is crate-private, so the test checks this itself; at most 600 updates; fail if never), note the serial k, go back to the start screen, `OpenReplay` the file, `ReplayTo(k)`: no `ActivateButton` and no `OptionButton`, while `optcg_play::options::my_options(session.game(), session.me())` there still holds an `Action::Activate` naming a card on Zach's mat. In `a_replay_draws_nothing_that_acts` also assert no `ActivateButton` at every move.
- [ ] **Step 2: Run and see them fail:** `nice -n 10 cargo test --release -p optcg_app -q` fails to compile on `ActivateButton` and `activations`. Add those two names as stubs (an empty map, an unused component), run again, and see each new test fail on its assertions.
- [ ] **Step 3: Implement** `activations`, `Buttons.activate` and the button in `spawn_card`.
- [ ] **Step 4: Run `optcg_app`'s tests and clippy:** all pass, no warnings.
- [ ] **Step 5: Ledger line.** Ruling R71 (the Activate button). Amends: R21 (an Activate option of a card on Zach's mat has two buttons, the menu item and the card's button), R38 (the button sits at the top of the card, above the symbols, and the tags move below it) and R64 (look only: nothing in a replay acts, no Activate button either).

### Task 2: The screenshot flag, the README, the rulings and screenshots for Zach

**Files:**
- Modify: `crates/app/src/lib.rs` (`Until::Activate`), `crates/app/src/main.rs` (the flag), `crates/app/src/shot.rs` (`holds`), `engine/README.md`, `docs/superpowers/plans/2026-11-14-rust-engine-e2-ledger.md`

**Interfaces:**
- Consumes: Task 1's `activations` and `Buttons`.
- Produces: `Until::Activate` ("I decide, and a card on my mat can be activated"); the flag `--activate`, a play-on flag like `--effect-step`.

- [ ] **Step 1: The flag.** `holds(play, Until::Activate)` is `waiting() == Waiting::Me` and `activations(&board, &play.session.options())` is not empty. Add it to the play-on list in `main.rs` and to the module comment in `shot.rs`.
- [ ] **Step 2: Run `optcg_app`'s tests and clippy:** all pass.
- [ ] **Step 3: README.** In "Play the test board":
  - After the bullet "**A card's moves are in its menu.**", add: "- **Activate on the card.** A card on your mat whose [Activate: Main] ability you can use now shows an **Activate** button at the top of the card, with any "just played" tag below it. A click on it uses the ability, as **Use …'s effect** in the card's menu does, and the menu keeps that item. A click anywhere else on the card opens its menu as usual; a right click on the button reads nothing. An Event in your hand has no button: play it from its menu. A replay shows no button."
  - In the outline paragraph, after "While the mouse is on a move button, the card it names gets a cyan outline", add ", and so does the card under an **Activate** button".
  - In "Screenshots", after `--effect-step`, add: "- `--activate` plays on, after `--moves`, until a card on your mat shows an **Activate** button."
- [ ] **Step 4: Screenshots for Zach,** with `./play.sh` and `--screenshot` into the scratch folder (never `engine/playtests/`): find a seed and move count with `--activate` that reach a button (try `--mine buggy_user --bots rocks` and the default decks; at most 20 seeds), then take it at 1280×800 with both panels closed, and again with `--tools --log`. Record the two commands in the ledger.
- [ ] **Step 5: Rulings.** Append to the E2 ledger, under a heading "## Rulings after the board redesign, part 4 (2026-12-06)": R71 and the amendments Task 1's ledger line lists, each in the ledger's style with "If wrong:". Add "*(Part 4 of the board redesign amended this ruling: see …)*" to R21 and R38.
- [ ] **Step 6: Ledger line.** Task 2 complete, with the screenshot commands.
