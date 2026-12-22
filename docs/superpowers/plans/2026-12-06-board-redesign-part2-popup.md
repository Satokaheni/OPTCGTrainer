# Board redesign, part 2: the pop-up window — Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** Searches, put-backs, Life [Trigger]s and trash picks each open one clear window over the table, where Zach selects cards then confirms. Other reveals sit small in the banner, and a trash is looked through in the same window.

**Architecture:**
- `optcg_play` decides when a moment opens the window and describes it as data: `Board::popup`, built only while Zach decides, from the cards he may see. It is testable without the UI.
- `optcg_app` draws that data as one window over the table, below the Tools and Log buttons; the panels and those buttons stay in reach. It reuses today's selection (`Play::picked`), put-back drag and option commands. Every move is still an option, `choose_many` or `arrange` call, so the log and the saved files don't change.
- Part 1's interim choice area in the right margin goes away. The resolving card and reveals move into the banner as small pictures.

**Tech Stack:** Rust, Bevy UI (release builds only), the headless app tests in `crates/app/tests`, the `optcg_play` tests in `crates/play/tests`.

**Spec:** `docs/superpowers/specs/2026-12-05-test-board-redesign-design.md`, section "2. The pop-up window". It also covers section 1's "Looking through a trash opens in the pop-up, look only", plus Goals, Anti-goals and Constraints. Board rulings R1–R57 are in `docs/superpowers/plans/2026-11-14-rust-engine-e2-ledger.md`.

## Global Constraints

- **What may change:** `engine/crates/app`, `engine/crates/play`, `engine/README.md` and the ledgers.
  - In `optcg_play` only: the new module `popup.rs`, `Board::popup`, `Board::boxes` including the window's cards, and helpers in `step.rs` and `session.rs`.
  - `optcg_core`, `optcg_cards`, `optcg_simfmt`, `optcg_conform` and `crates/py` don't change.
- **The log's words and the playtest files don't change.** Every move the window makes is an option played with `Session::choose`, a selection played with `Session::choose_many`, or an order played with `Session::arrange`, exactly as today. The window's own words ("Use [Trigger]", "None", "Take to hand · 1/1") label buttons over unchanged options. Why: part 3's replays compare saved logs line by line.
- Never run any git command, for any reason. Never run `cargo fmt` in any form.
- **Builds and tests** run only with `--release`, under `nice -n 10`, from `engine/`:
  - `nice -n 10 cargo test --release -p optcg_app -q`
  - `nice -n 10 cargo test --release -p optcg_play -q`
  - `nice -n 10 cargo clippy --release -p optcg_app -p optcg_play --all-targets -- -D warnings`
- **The training run:** until the training session says its run has ended, never install anything into `python/.venv`, and never run `tools/py_test.sh` or `tools/py_build.sh`.
- **Window sizes:** the window works at 1280×800, the smallest, and larger. Layout tests run at 1280×800 and at the other shapes the tests already walk.
- **Hidden cards:** the board never shows the bot's hand, deck order or face-down Life unless Show everything is on.
  - The bot's searches, put-backs and trash picks never open the window, whatever Show everything says. Rulings R31 and R52 keep holding for what is hidden.
- **The reference site:** no name, logo, image, font file or code from it goes into the repo. System fonts only; nothing downloads.
- **Disk:** `engine/` stays under 10 GB. Card pictures stay in `engine/card-art/`.
- **Words:** plain language in the board and the README. Zach uses they/them.
- **Tests first:** every behavior change gets its test first, seen failing, then passing.
- **Drawing order:** the banner moves from 4 to 3. The order becomes: attack arrow 2 < banner 3 < the window and its Hide bar 4 < card menus 5 < reader 6 < dragged put-back card 8 < flag dialog 10.
- **Rulings:** list each R-ruling a task replaces or amends in its ledger line. New rulings continue from R58.

## Review Focus

1. **The narrowest window** (1280×800 with the tools menu and the Log both open, a table of about 780 points): the window's title, Hide and every button show whole, at least one row of cards shows whole, and the cards scroll to the last. Task 2: `the_window_fits_with_both_panels_open`.
2. **A search with nothing Zach can take** (Cross Guild with no {Cross Guild} card in the top 4): the window shows the four faded cards and **None**. Ruling R28's automatic play waits for the window, so the cards are never skipped unseen. None plays "Done choosing" with the same log line R28 writes, then step 2 opens with "2 Order the rest" lit. Task 1: `a_search_with_nothing_to_take_goes_to_the_put_back`; Task 2: `a_search_with_nothing_to_take_waits_for_none`; Task 3: `a_search_with_nothing_to_take_opens_on_the_order`.
3. **A second click in a one-card step,** and a selection left from an earlier decision: the second card replaces the first, and a new decision starts with nothing selected. Task 2: `a_second_card_replaces_the_one_selected` and `a_selection_ends_with_its_decision`.
4. **A trash pick from a long trash** (25 cards at 1280×800): every card can be scrolled whole into view, and none lies under the window's buttons. Task 2: `a_long_trash_pick_scrolls`.
5. **The bot's moments with Show everything on:** no window and no Hide bar while the bot decides, over the walked games. Task 1: `the_bots_moments_open_no_window`; Task 2: `the_bots_searches_never_open_the_window`.

## Files

- `crates/play/src/popup.rs` (new): `PopUp` and how a moment is recognized (Task 1).
- `crates/play/src/board.rs`, `step.rs`, `session.rs`, `lib.rs`: `Board::popup`, the verb and flow words, and the "take nothing" option shared with `choose_many` (Task 1).
- `crates/app/src/popup.rs` (new): the window, its buttons and the Hide bar (Tasks 2–5).
- `crates/app/src/card.rs`, `buttons.rs`, `commands.rs`, `driver.rs`, `board_ui.rs`, `center.rs`, `arrange.rs`, `trash.rs`, `shot.rs`, `main.rs`, `lib.rs`.
- `crates/app/src/choices.rs`: shrinks in Tasks 2–3, removed in Task 4.
- Tests: `crates/play/tests/popup.rs` (new), `crates/app/tests/ui_tree.rs`, `layout.rs`, `logic.rs`.

---

### Task 1: The window as data, in `optcg_play`

**Files:**
- Create: `crates/play/src/popup.rs`
- Modify:
  - `board.rs`: `Board::popup`, and `Board::boxes` chains the window's `source` and `cards`;
  - `step.rs`: `pub(crate) fn verb(step: &EffectStep) -> &'static str`, and `Deed`/`From` made visible to `popup.rs`;
  - `session.rs`: the "take nothing" option, factored out of `choose_many` into `pub(crate) fn done_option(game: &Game, me: Seat) -> Option<usize>` so both use it;
  - `lib.rs`.
- Test: `crates/play/tests/popup.rs`, plus unit tests inside `popup.rs`

**Interfaces:**
- Consumes: `build_board`'s `Boxes`, `tray`, `arrange`; `many_picks`; `game.effect()` (its `card` and `action` give the action's `steps` through `game.db()`); `game.shown_to`, `game.trigger_question`, `game.resolving_for`, `game.effect_step`.
- Produces (all `pub` in `optcg_play::popup`):

```rust
pub enum PopUpKind { Search, PutBack, Trigger, TrashPick, Pick }
pub enum SearchStep { Choose, Order }
pub struct Take { pub offered: Vec<Uid>, pub most: usize, pub exact: bool, pub verb: &'static str, pub none: Option<usize> }
pub struct TriggerChoice { pub use_it: usize, pub dont: usize }
pub struct PopUp {
    pub kind: PopUpKind,
    pub title: String,
    pub source: Option<CardBox>,
    pub flow: Option<String>,
    pub step: Option<SearchStep>,
    pub cards: Vec<CardBox>,
    pub take: Option<Take>,
    pub trigger: Option<TriggerChoice>,
}
```

  (All derive `Clone, Debug, PartialEq`; the enums also `Copy, Eq`.) `Board::popup: Option<PopUp>`, `Some` only while `my_decision`.

**What opens the window,** checked in this order (spec, "Four moments open it"):
1. **Trigger:** `trigger_question()` names my Life card.
   - `cards` is that card, printed.
   - `trigger` holds the options of kind `ButtonKind::Trigger` and `NoTrigger`.
   - `title` is "Life card: use its [Trigger]?", and `source` is `None`.
2. **PutBack:** `board.arrange` is `Some`. `cards` is empty, because `Board::arrange` holds them.
   - When the put-back is of the look list (`game.put_back_table()` is `Some`) and the resolving action has a step whose target has `top_deck_card`, `step` is `Some(Order)`, and `title` and `flow` are the search's.
   - Otherwise both `step` and `flow` are `None`, and the title is "{source}'s effect · cards going to the {top|bottom} of your deck".
3. **TrashPick:** my effect step's target has `trash_card`, or the action's look list came from the trash (`start_top_deck_from_trash`).
   - `cards` is every card of each trash that holds an offered card, mine first, in trash order, each with its uid.
   - The title ends "· your trash", "· the bot's trash" or "· both trashes".
4. **Search:** `shown_to(me)` isn't empty, and either my step's target has `top_deck_card` or an option picks a card of it.
   - `cards` is the look list in its order.
   - The title ends "· the top {n} cards of your deck", where `n` is the action's `start_top_deck`, else the look list's length. Use "the bot's deck" when the look list is the bot's.
5. **Pick:** the tray is "Cards to choose from" (cards my options name that nothing on the table shows). `cards` is the tray's cards. The title ends "· cards to choose from".
6. Anything else, a reveal and a [Trigger] resolving included, is `None`: its cards stay in `Board::tray`.

A title is "{source name}'s effect · {what}". With no `source` (the resolving card isn't known to me), it is "{What}" alone.

`build_board` builds `popup` before it filters `many`, so that `many`'s check that every card is drawn sees the window's cards. A step that picks several from a trash then gets `many`, which it couldn't before, because trash cards on the mats carry no uid.

**`take`** (Search, TrashPick, Pick):
- `offered`: the uids my options pick, in engine order.
- `most`, `exact`: from `many_picks` when it is `Some`; else 1, and the step's `exact`.
- `verb` (by `Deed`):

| Deed | Verb |
|---|---|
| ToHand | "Take to hand" |
| Play | "Play" |
| Trash, MakeRoom | "Trash" |
| ToBottom | "Place at bottom" |
| any other, or no step | "Choose" |

- `none`: `done_option(game, me)`.

**`flow`** (Search, TrashPick, and a PutBack with `step: Some(Order)`) comes from the action's steps, as `pub(crate) fn flow_words(steps: &[v3::Step], from_trash: bool) -> Option<String>`:
- **Where from:** "Deck" for a look list from the deck, "Trash" for a trash pick.
- **Then:** " → {where to} {count}". Where to is "Hand" (ToHand), "Field" (Play), "Trash" (Trash) or "Bottom of deck" (ToBottom). Count is "up to {n}", or "{n}" when the step is exact, from the pick step's `target_count`.
- **Then, if the action puts the rest back:** " · The rest → Bottom of deck" (`top_deck_to_deck_bottom`) or " · The rest → Top of deck" (`top_deck_to_deck_top`).
- `None` when the pick step's deed or source is none of these (spec: "When an effect's data can't say where the cards go, the line is left out").

- [ ] **Step 1: Write the failing tests.**

  Unit tests in `popup.rs` for `flow_words`, with hand-built `v3::Step`s (they derive `Default`):
  - a look of 4, ToHand up to 1, rest to the bottom: "Deck → Hand up to 1 · The rest → Bottom of deck";
  - Play exactly 1, rest on top: "Deck → Field 1 · The rest → Top of deck";
  - from the trash, ToHand up to 1, no rest: "Trash → Hand up to 1";
  - a pick step that gives power: `None`.

  In `crates/play/tests/popup.rs`, on `Scenario`s built as `crates/play/tests/steps.rs` and `board.rs` build theirs:
  - `a_search_opens_the_window_then_puts_the_rest_back`: Cross Guild (OP09-057) in my hand, my deck's top `["OP09-051", FILLER, FILLER, FILLER, FILLER]`, played as in `steps.rs`. At the pick:
    - `kind == Search`;
    - `title == "Cross Guild's effect · the top 4 cards of your deck"`;
    - `flow == Some("Deck → Hand up to 1 · The rest → Bottom of deck")`;
    - `step == Some(Choose)`, and `cards` is the 4 look cards in order;
    - `take` has offered == [OP09-051's uid], `most == 1`, not exact, `verb == "Take to hand"`, and `none` is the index of "Done choosing".

    After the pick, at my next put-back decision:
    - `kind == PutBack` with the same title and flow;
    - `step == Some(Order)`, and `cards` is empty.
  - `a_search_with_nothing_to_take_goes_to_the_put_back` (Review Focus 2): the same with four FILLER on top.
    - At the pick: `kind == Search`, `take.offered` is empty, `none` is `Some`, and all 4 cards are in `cards`.
    - After "Done choosing": `kind == PutBack` with `step == Some(Order)`.
  - `a_trigger_opens_the_window`: the position of `trigger_tray_title_follows_the_trigger` (board.rs:202), asked of P1.
    - P1's popup: `kind == Trigger`, `cards` is the one Life card, `title == "Life card: use its [Trigger]?"`, and `trigger` points at the `Trigger` and `NoTrigger` options.
    - P0's popup is `None`.
    - After the Trigger button, P1's popup isn't a Trigger.
  - `a_trash_pick_shows_the_whole_trash`: Mr.1 (OP02-063) in my hand. My trash holds three cards: a blue Event of cost 1, found by scanning `real_db()`; a FILLER; and an Event of cost 2.
    - When it resolves: `kind == TrashPick`, `title == "Mr.1(Daz.Bonez)'s effect · your trash"`, `flow == Some("Trash → Hand up to 1")`, `step == None`.
    - `cards` is the 3 trash cards in trash order, each with `Some` uid.
    - `take.offered` is the cost-1 blue Event alone.
    - If the engine doesn't offer Mr.1's pick, use the first card in `real_db()` whose action has a step targeting `trash_card` with `friendly_only`, and name it in the report.
  - `a_reveal_opens_no_window`: my Leader is Rocks.D.Xebec (OP17-039; build the Scenario with the leaders `["OP17-039", "OP09-042"]`). It attacks, trashes a hand card, and reaches "Confirm the reveal": `tray` is `Some` and `popup` is `None`.
  - `the_bots_moments_open_no_window` (Review Focus 5): the Cross Guild search, the put-back and the trash pick played by P1. `build_board(g, P0, show_all)` has `popup == None` for `show_all` in both values, and P1's board has it `Some`.
  - `the_window_shows_only_known_cards`: in every test above, each `popup.cards` and `popup.source` box is found by `Board::find` or is in `Board::boxes()`. `crates/play/tests/hidden.rs`'s walk then covers them, and must still pass unchanged.
- [ ] **Step 2: Run** `nice -n 10 cargo test --release -p optcg_play --test popup -q`. Expected: they fail to compile, since `popup` doesn't exist yet.
- [ ] **Step 3: Implement** `popup.rs` and the changes above. `choose_many` uses `done_option` and keeps its behavior.
- [ ] **Step 4: Run** the `optcg_play` tests, the app tests and clippy (Global Constraints). Expected: all pass, clippy clean, `steps.rs`, `board.rs`, `choose_many.rs` and `hidden.rs` unchanged.
- [ ] **Step 5: Ledger.** New ruling R58: the moments that open the window, how they are recognized, and their titles, flow line and steps, all from the data `optcg_play` builds for the seat deciding.

### Task 2: The window, and select then confirm

**Files:**
- Create: `crates/app/src/popup.rs`
- Modify:
  - `card.rs`:
    - `Click::Select` replaces `Click::Offered`;
    - new `Click::Read` (a left click opens the reader, never a menu);
    - `Size::PopUp` with `POPUP_CARD`;
    - the `Filled` veil on a selected card;
  - `buttons.rs`:
    - `Buttons::window: Vec<OptionView>`;
    - while `board.popup` is `Some`, options naming a window card get no button, and the moment's other options go to `window`;
    - `Picks` also serves a window step with `take.most == 1`;
  - `commands.rs`: `TogglePick` in a step with `take.most == 1` replaces the card selected;
  - `driver.rs`: the at-once rule (ruling R28) doesn't play a decision whose `board.popup` is a Search, TrashPick or Pick, so Zach sees the cards and presses None. "Play my only-choice moves", when on, still plays it. `Session::at_once` doesn't change: `apply_move` takes the log line from it, so None writes the same line R28 would;
  - `board_ui.rs`: the window is drawn over the table, and `picks()` builds from `board.popup.take` when `board.many` is `None`;
  - `center.rs`: the banner at z 3; while the window is up, the banner shows its words and no buttons of the moment;
  - `choices.rs`: draws no tray while `board.popup` is `Some`;
  - `lib.rs`: exports.
- Test: `ui_tree.rs`, `layout.rs`
- Docs: README (a new "The pop-up window" section; the search parts of "The prompt")

**Interfaces:**
- Consumes: Task 1's `PopUp`, `Take`, `PopUpKind`, `SearchStep`.
- Produces, all exported from `lib.rs`:
  - components:
    - `PopUpWindow(pub Window)`, where `pub enum Window { Moment(PopUpKind), Trash(Whose) }`;
    - `PopUpTitle`, `FlowLine`, `StepsLine`, `PopUpCards` (the card list that scrolls), `ConfirmButton`, `NoneButton`, `Filled`;
  - constants `POPUP_CARD: (f32, f32) = (120.0, 168.0)` and `WINDOW_INSET: f32 = 16.0`, in points at 1280×800, grown by the row scale.

**The window** (spec, "What it shows" and "Taking cards is select then confirm"):
- **Where:** it lies over the table, at z 4. Its top is `WINDOW_INSET` below the lower of the Tools and Log buttons' bottoms, and its other sides are `WINDOW_INSET` inside the table's edges.
  - The panels, the Tools button, the turn chip and the Log button stay in view and in reach, so Flag this moment is two clicks away as now.
  - It covers both hands and End turn, which offer nothing during a moment; **Hide** is how Zach looks at them (spec).
  - At 1280×800 with both panels open the table is about 780 points wide, which holds five cards to a row.
- **Its rows, from the top:**
  1. a header: the source card small (`Click::Read`), the title;
  2. the flow line, when `Some`;
  3. the steps line "1 Choose → 2 Order the rest", the current step in `style::TEXT` and the other in `style::MUTED`, only when `step` is `Some`;
  4. the step's words (`board.step`, with its effect text when it has one), small and muted, since the banner is covered;
  5. the cards at `POPUP_CARD`, in rows that wrap, centered, scrolling up and down beside `panel::scrollbar` when they don't fit, and keeping their scroll across redraws (`Kept<PopUpCards>`, keyed by game and decision);
  6. the button row.
- **The cards:** an offered card is `Pick::Selectable` (2-point `style::ACTIONABLE` outline). A selected one is `Pick::Selected` (4-point `style::PICKED` outline plus the `Filled` veil, `style::PICKED` at alpha 0.3, `Pickable::IGNORE`). Any other is `Faded` (ruling R54).
  - A left click toggles an offered card and opens the reader on a faded one.
  - A right click reads any card (ruling R56).
- **The buttons:**
  - `ConfirmButton` reads "{verb} · {n}/{most}", for example "Take to hand · 0/1". It acts only when the count is one the step takes (1 to `most`, or exactly `most` when `exact`), and is `InteractionDisabled` otherwise.
    - With one card it sends `UiCommand::Choose { serial, index }`, where `index` is the option whose action is `Action::Pick(uid)`.
    - With several it sends `UiCommand::ChooseMany { serial, picks }`.
  - `NoneButton` "None" sends `Choose` of `take.none`, and is drawn only when that is `Some`.
  - Then any other option of `Buttons::window`, with its own label.

- [ ] **Step 1: Write the failing tests.**

  In `ui_tree.rs`, with the Mr.3 search (`searching` in layout.rs:2896 shows four {Cross Guild} cards; give ui_tree the same helper, or a shared one in a test module both use):
  - `a_search_opens_the_window`:
    - one `PopUpWindow(Window::Moment(Search))`;
    - a `PopUpTitle` ending "the top 4 cards of your deck";
    - a `FlowLine` "Deck → Hand up to 1 · The rest → Bottom of deck";
    - a `StepsLine` holding "1 Choose" and "2 Order the rest";
    - 4 `CardNode`s under `PopUpCards`;
    - `ConfirmButton` labelled "Take to hand · 0/1" with `InteractionDisabled`, and a `NoneButton`;
    - no `OptionButton` for a pick option anywhere;
    - no `CardMenu` after activating each window card in turn.
  - `select_then_confirm_takes_the_card`:
    - activate an offered card: it gets a `Filled` child, and the label is "Take to hand · 1/1" with no `InteractionDisabled`;
    - activate it again: no `Filled`, and the label is "· 0/1";
    - select it again, then activate `ConfirmButton`: that card is in `board.me.hand`.
  - `none_takes_nothing`: after `NoneButton`, my hand is unchanged and the next decision is the put-back.
  - `a_second_card_replaces_the_one_selected` (Review Focus 3): select card A, then activate card B. `Play::picked()` is `[B]`, and the label reads "1/1".
  - `a_selection_ends_with_its_decision` (Review Focus 3): select, confirm, and `Play::picked()` is empty at the next decision.
  - `two_copies_are_told_apart`: Mr.1 with two copies of the offered Event in my trash. Selecting one gives exactly one `Filled`, on that copy's box, and confirm takes that uid.
  - `a_search_with_nothing_to_take_waits_for_none` (`logic.rs`, Review Focus 2):
    - Mr.3 with no card he can take; after 30 updates the serial is unchanged and the window is drawn, its 4 cards all `Faded`;
    - `NoneButton` then plays "Done choosing", and the new log line equals the one `Session::play_at_once` writes in a copy of the same session.
  - `continuing_mid_search_opens_the_window` (`logic.rs`): save at the Mr.3 search, `Continue` the file. The window is drawn, nothing is selected, and it isn't hidden.
  - `a_trash_pick_opens_the_window_with_the_whole_trash`: Task 1's Mr.1 position. One `PopUpWindow(Window::Moment(TrashPick))` holds every card of my trash; all but the offered one are `Faded`; and the label is "Take to hand · 0/1".
  - `the_bots_searches_never_open_the_window` (Review Focus 5): walk `GAMES`, with Show everything both off and on. At every redraw while `Waiting::Bot`, there is no `PopUpWindow` with `Window::Moment`.
  - `window_cards_read_without_choosing`:
    - a right click (with `click_button_on`'s secondary path) on an offered card opens the `CardReader`, and `Play::picked()` is unchanged;
    - a left click on a faded card opens the reader;
    - the reader's `GlobalZIndex` is above the window's.

  In `layout.rs`:
  - `the_window_covers_the_table_below_its_buttons`: at every shape walked, at the Mr.3 search, with each panel combination:
    - the `PopUpWindow` lies inside the table (±0.5), its top below the bottoms of `ToolsButton`, `TurnChip` and `LogButton`;
    - it overlaps neither `ToolsPanel` nor `SidePanel`;
    - the hit test at the centers of `ToolsButton` and `LogButton` finds those buttons.
  - `the_window_fits_with_both_panels_open` (Review Focus 1): at 1280×800 with the tools menu and the Log open, the `PopUpTitle`, every button of the window, and the first row of cards show whole inside the window. Scrolling `PopUpCards` to its end shows the last card whole.
  - `a_long_trash_pick_scrolls` (Review Focus 4): Mr.1 with 25 cards in my trash, at 1280×800. At each scroll position, every card that shows whole lies inside `PopUpCards` and above the button row, and every card shows whole at some position.
  - `window_cards_are_large`: each window card is `POPUP_CARD` × row scale (±1).
- [ ] **Step 2: Run** them. Expected: they fail to compile, since the components don't exist yet.
- [ ] **Step 3: Implement** the window as above, for Search, TrashPick and Pick. PutBack and Trigger still show in the right margin until Task 3, and for them `Buttons` places options as today.
- [ ] **Step 4: Rewrite the tests the move breaks,** to the window and not loosened:
  - `search_cards_i_cant_take_are_faded` and `a_faded_card_of_a_search_opens_the_reader`: in the window;
  - `every_option_has_one_button`: the window's pick options are reached by selecting and confirming; every other option keeps exactly one button;
  - `choice_cards_open_their_menu` and `searching_sits_in_the_right_margin`: remove them, with a ledger line each, since the window tests replace them;
  - `an_empty_choice_is_played_at_once` (`logic.rs`) keeps passing on an empty choice that isn't a window moment (a step on the table). If its position is a search, move it to one, with a ledger line;
  - `the_banner_sits_between_the_mats` and `a_long_step_scrolls_inside_the_banner`: at a search, the banner's words still lie in it, under the window.
- [ ] **Step 5: Run** the app tests, the play tests and clippy. Expected: all pass, clippy clean.
- [ ] **Step 6: README and ledger.**
  - New ruling R59: the window's place, its parts, select then confirm, its card size, and the drawing order.
  - Amended: R21 (the window's pick options have no buttons of their own), R28 (its automatic play waits for a window moment, with the same log line), R39 (a selection also in the window, and for one-card steps there), R54 (faded in the window) and R52 (the tray leaves the right margin).

### Task 3: The put-back and the [Trigger] in the window

**Files:**
- Modify:
  - `popup.rs`: the PutBack and Trigger windows;
  - `arrange.rs`: its words and cards are drawn in the window at `POPUP_CARD`;
  - `choices.rs`: no put-back;
  - `card.rs`: `Size::Trigger` with `TRIGGER_CARD`;
  - `shot.rs` and `main.rs`: a new `--trigger` flag ("plays on, after --moves, until I'm asked whether to use a Life card's [Trigger]").
- Test: `ui_tree.rs`, `layout.rs`
- Docs: README ("The pop-up window", and the put-back's old section)

**Interfaces:**
- Consumes: Task 2's `PopUpWindow`, `PopUpCards`, `StepsLine`; `arrange::{words, cards, PutBackCard, PutBackButton}`.
- Produces:
  - components `UseTrigger` and `DontUseTrigger`;
  - the constant `TRIGGER_CARD: (f32, f32) = (230.0, 320.0)`, in points at 1280×800, grown by the row scale.

**Behavior** (spec, "Step 2 is in the same window" and "[Trigger]"):
- **PutBack:**
  - the window shows the header, the flow and the steps line with "2 Order the rest" lit (after a search), then the put-back's cards at `POPUP_CARD`, dragged as today (rulings R22, R35, and `DRAG_SLOP`);
  - then the put-back's words, which say which end goes to the bottom, and its `PutBackButton` in the button row;
  - a click that isn't a drag reads a card.
- **Trigger:** the Life card alone at `TRIGGER_CARD` (`Click::Read`: a left click reads it). Beside it is its [Trigger] text (`Session::detail(card).trigger`), since that is the whole decision. Then come `UseTrigger` "Use [Trigger]" and `DontUseTrigger` "Don't use", which send `Choose` of `trigger.use_it` and `trigger.dont`.

- [ ] **Step 1: Write the failing tests.**
  - `the_put_back_follows_the_search_in_the_window` (`ui_tree.rs`):
    - at the Mr.3 search, select a card and confirm;
    - there is one `PopUpWindow(Window::Moment(PutBack))`, its `StepsLine` with "2 Order the rest" lit;
    - 3 `PutBackCard`s under `PopUpCards`, and no `PutBackCard` outside the window.
  - `a_search_with_nothing_to_take_opens_on_the_order` (`ui_tree.rs`, Review Focus 2): Mr.3 with no card he can take. After `NoneButton`, the window is the PutBack with the order step lit.
  - `a_put_back_with_no_search_has_no_steps` (`ui_tree.rs`): the position of `my_characters_put_at_the_bottom_show_on_the_put_back_row` (`crates/play/tests/board.rs:134`), given to the app with `Session::around`. The window is a PutBack with no `StepsLine` and no `FlowLine`.
  - `a_trigger_opens_the_window` (`ui_tree.rs`):
    - the trigger position, built as `trigger_tray_title_follows_the_trigger` does with the seats swapped so I (P0) am asked, then given to the app with `Session::around`;
    - one `PopUpWindow(Window::Moment(Trigger))` with one `CardNode` of `TRIGGER_CARD` × row scale, and a text holding the card's [Trigger] text;
    - activating `UseTrigger` plays the Trigger option, and the log's last line is the same as `Choose` of that index gives;
    - in a fresh copy, `DontUseTrigger` plays NoTrigger;
    - a left click on the card opens the reader.
  - Rewrite these to find the put-back cards in the window, without loosening them:
    - `dragging_reorders_the_put_back_row`, `put_on_bottom_sends_the_order` (ui_tree);
    - `a_put_back_shows_every_card`, `put_back_reorders_while_dragging`;
    - `a_click_on_a_put_back_card_reads_it_but_a_drag_doesnt`, `a_click_that_slips_a_point_still_reads_a_put_back_card`;
    - `a_right_drag_across_the_put_back_row_changes_nothing`, `a_short_right_drag_that_ends_on_its_card_reads_nothing` (layout).
- [ ] **Step 2: Run** them. Expected: the new ones fail.
- [ ] **Step 3: Implement** the above, and `--trigger`.
- [ ] **Step 4: Run** the app tests, the play tests and clippy. Expected: all pass.
- [ ] **Step 5: README and ledger.**
  - New ruling R60: the put-back and the [Trigger] in the window, and `TRIGGER_CARD`.
  - Amended: R22 and R35 (the put-back's place and card size; dragging unchanged).

### Task 4: The trash look in the window, and small pictures in the banner

**Files:**
- Modify:
  - `trash.rs`: the viewer becomes `PopUpWindow(Window::Trash(whose))`;
  - `center.rs`: the banner's pictures;
  - `card.rs`: `Size::Banner` with `BANNER_CARD`;
  - `board_ui.rs`: what the window shows when more than one could;
  - `commands.rs`: a move that opens a moment closes the trash look;
  - `flag.rs`: the Esc doc;
  - `shot.rs`: `--trash` and `--scroll-trash` act on the window.
- Remove: `choices.rs`, `ChoiceList`, `Kept<ChoiceList>`, `TrashList`'s own keeping (now `Kept<PopUpCards>`).
- Test: `ui_tree.rs`, `layout.rs`, `logic.rs`
- Docs: README ("The trash viewer" becomes "Looking through a trash"; "The banner")

**Interfaces:**
- Consumes: Task 2's window.
- Produces:
  - component `BannerCard`;
  - the constant `BANNER_CARD: (f32, f32) = (40.0, 56.0)`, in points at 1280×800, grown by the row scale.

**Behavior:**
- **The trash look:** spec, "Looking through a trash opens in the pop-up, look only".
  - A left click on a Trash pile opens the window, look only, on that trash:
    - the title "Your trash ({n}), oldest first" or "The bot's trash ({n}), oldest first";
    - every card at `POPUP_CARD`, `Click::Read`;
    - a "Close" button.
  - A click on the other pile switches it. The same pile, Close, Esc (as today's order), a new game and the game's end close it (ruling R46).
- **One window at a time:** the trash look comes first, then the moment's window. A move that opens a moment closes the trash look.
- **The banner:**
  - At its left: the card resolving (`board.resolving`), then, while I decide and there is no `popup`, the tray's cards (a reveal, or a [Trigger] resolving), at `BANNER_CARD`, `Click::Read`, each a `BannerCard`. Then its words and buttons, as before.
  - "Confirm the reveal" stays a banner button.
  - While the bot decides, only its resolving card shows (rulings R31, R52).
- **The right margin** now holds the bot's hand and End turn only.

- [ ] **Step 1: Write the failing tests.**
  - `the_trash_look_opens_in_the_window` (`ui_tree.rs`):
    - activating my `TrashPile` gives one `PopUpWindow(Window::Trash(Mine))` holding every card of my trash;
    - activating the bot's pile switches it to `Trash(Bots)`;
    - Esc closes it;
    - no `TrashViewer` exists.
  - `a_moment_closes_the_trash_look` (`ui_tree.rs`): with my trash open in Main, play Mr.3. The window is the Search, and `Play::trash` is `None`.
  - `the_resolving_card_leads_the_banner` (`layout.rs`, replaces `my_resolving_card_leads_the_choices`): at an effect step of mine on the table (not a window moment), the first `BannerCard` is the resolving card, inside the `Banner`, `BANNER_CARD` × row scale, left of the words.
  - `a_reveal_sits_small_in_the_banner` (`ui_tree.rs`): Task 1's Rocks reveal. There is no window moment, and there are two `BannerCard`s (Rocks.D.Xebec resolving, then the revealed card) and a banner `OptionButton` "Confirm the reveal".
  - `the_bots_effects_show_only_their_card` (`layout.rs`, replaces `the_bots_choices_stay_off_my_screen`): while the bot decides an effect over the walked games, the banner holds at most one `BannerCard` (its resolving card), and no window moment exists.
- [ ] **Step 2: Run** them. Expected: they fail.
- [ ] **Step 3: Implement** the above, and remove the choice area.
- [ ] **Step 4: Rewrite or remove the tests that pin the old places,** without loosening them:
  - `the_trash_viewer_shows_every_card` becomes `the_trash_look_shows_every_card` (every card can be scrolled whole into view, in the window);
  - `a_right_click_on_the_top_trash_card_leaves_the_viewer_alone`: the look;
  - `choices_sit_in_the_right_margin`: removed, with a ledger line;
  - `the_table_has_margins_beside_the_mats`: no choice area;
  - the Esc tests that use the trash viewer.
- [ ] **Step 5: Run** the app tests, the play tests and clippy. Expected: all pass.
- [ ] **Step 6: README and ledger.**
  - New ruling R61: the trash look in the window, one window at a time, the banner's small pictures, and the right margin's contents.
  - Replaced: R53 (the trash viewer's place) and R52's interim choice area.
  - Amended: R46 (what closes the look) and R55 (the right margin).

### Task 5: Hide

**Files:**
- Modify:
  - `popup.rs`: `HideButton` in the window's header, and the `PopUpBar`;
  - `commands.rs`: `UiCommand::HidePopUp`, `UiCommand::ShowPopUp`, and `Play::popup_hidden: Option<u64>`;
  - `shot.rs` and `main.rs`: a new `--hide` flag ("hides the pop-up window").
- Test: `ui_tree.rs`, `layout.rs`, `logic.rs`
- Docs: README ("The pop-up window")

**Interfaces:**
- Consumes: Tasks 2–4's window.
- Produces:
  - components `HideButton` and `PopUpBar`;
  - `Play::popup_hidden: Option<u64>`, the decision serial the window was hidden in;
  - `pub fn popup_is_hidden(&self) -> bool`, true while it equals the session's serial;
  - the constant `HIDE_BAR: (f32, f32) = (320.0, 32.0)`, in points at 1280×800, grown by the row scale.

**Behavior** (spec, "Hide"):
- **Hide:** `HideButton` "Hide", on a moment's window only (never the trash look), sends `HidePopUp`.
- **The bar:** the window is replaced by the `PopUpBar`, "{title} · Show", centered on the table with its bottom at the table's bottom, at z 4. A click on it sends `ShowPopUp`, and the window comes back with its selection and scroll as they were.
- **While hidden:** the table is as with no window. Cards read, menus open where a card has moves, the trash piles open the trash look, and the tools and the Log work. The moment's options are only in the window, so the game waits. The trash look shows over the bar's place, and the bar comes back when it closes.
- **A new decision** shows the window again: Hide lasts for the decision it was pressed in. Esc never hides or shows it.

- [ ] **Step 1: Write the failing tests.**
  - `hide_tucks_the_window_into_a_bar` (`ui_tree.rs`):
    - at the Mr.3 search with one card selected, activate `HideButton`;
    - there is no window moment, and one `PopUpBar`;
    - activating a card of my hand opens the reader;
    - after 30 updates with the fastest bot speed, the session's serial is unchanged;
    - activating `PopUpBar` brings the window back, with `Play::picked()` still that card.
  - `the_bar_sits_at_the_foot_of_the_table` (`layout.rs`): at every shape walked, the `PopUpBar` lies inside the table, centered on it (±1), its bottom within 8 points of the table's bottom. It overlaps no card of `MyHand` and not `EndTurnButton`, when drawn.
  - `the_trash_look_shows_over_the_hidden_window` (`ui_tree.rs`): hide, then open my trash. The trash look shows and no `PopUpBar` exists. Close it, and the `PopUpBar` is back.
  - `a_new_decision_shows_the_window` (`logic.rs`): hide at the search, `ShowPopUp`, select, confirm. At the put-back, `popup_is_hidden()` is false and the window is drawn.
  - `esc_leaves_the_window_alone` (`ui_tree.rs`): with the window up, Esc changes nothing. Hidden, Esc changes nothing.
- [ ] **Step 2: Run** them. Expected: they fail.
- [ ] **Step 3: Implement** the above, and `--hide`.
- [ ] **Step 4: Run** the app tests, the play tests and clippy. Expected: all pass.
- [ ] **Step 5: README and ledger.** New ruling R62: Hide, the bar, how long it lasts, and what the table allows while it is hidden.

### Task 6: Close part 2

**Files:**
- Modify: `engine/README.md` (a read-through of "Play the test board"), `docs/superpowers/plans/2026-11-14-rust-engine-e2-ledger.md` (the rulings marked)

- [ ] **Step 1: The rulings (the lead's bookkeeping).** In the E2 ledger, add "Rulings after the board redesign, part 2" with R58–R62. Mark each ruling replaced or amended by Tasks 1–5 in place, with a pointer.
- [ ] **Step 2: The README.** Read "Play the test board" top to bottom against the running board. Fix every line that still describes the choice area, the trash viewer over its mat, or menus on searched cards.
- [ ] **Step 3: Full checks,** from `engine/`:
  - the app tests, the play tests and clippy (Global Constraints) pass clean;
  - `nice -n 10 cargo test --release --workspace --exclude optcg_app --exclude optcg_play -q` passes unchanged;
  - a recursive diff of `engine/crates` against the part's base snapshot shows changes under `crates/app` and `crates/play` only;
  - `du -sh .` is under 10 GB.
- [ ] **Step 4: Screenshots for Zach,** into the scratchpad, each at 1280×800 and at `--size 1920x1080`:
  - a search: `--tray 4 --mine buggy_user --bots rocks`;
  - the put-back after it: `--put-back 3 --mine buggy_user --bots rocks`;
  - `--trigger`;
  - a trash look: `--trash --trash-cards 6`;
  - the search hidden: `--tray 4 --mine buggy_user --bots rocks --hide`;
  - the search with both panels: `--tray 4 --mine buggy_user --bots rocks --tools --log`.

  Send them to Zach. Part 3 starts only after Zach says the pop-up is right.
