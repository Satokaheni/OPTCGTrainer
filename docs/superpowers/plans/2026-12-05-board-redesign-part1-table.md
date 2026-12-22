# Board redesign, part 1: the table — Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** The test board's table fills the window in the reference site's layout: dark navy, tinted mats, hands in the margins, a banner between the mats, cards read large on click, and the test tools and the Log in panels that push the table aside.

**Architecture:** All work is in `optcg_app` (`engine/crates/app`). Today's three columns (left column, mats, right panel) under a top bar become: an optional tools panel on the left, the table (left margin | mats with a banner strip between them | right margin), and an optional side panel on the right. The mats' scale keeps coming from `mat::fits`, now given the room left after the margins, the banner and any open panel. Part 2 (the pop-up) replaces this part's interim choice area in the right margin.

**Tech Stack:** Rust, Bevy UI (release builds only), the headless app tests in `crates/app/tests`.

**Spec:** `docs/superpowers/specs/2026-12-05-test-board-redesign-design.md`, section "1. The table" plus Goals, Anti-goals and Constraints. Board rulings R1–R54: `docs/superpowers/plans/2026-11-14-rust-engine-e2-ledger.md`.

## Global Constraints

- Only `engine/crates/app`, `engine/README.md` and the ledgers change. `optcg_core`, `optcg_simfmt`, `optcg_conform`, `crates/py` and `optcg_play` don't change in part 1.
- Never run any git command, for any reason. Never run `cargo fmt` in any form.
- `optcg_app` builds and tests only with `--release`, under `nice -n 10`: `nice -n 10 cargo test --release -p optcg_app -q` and `nice -n 10 cargo clippy --release -p optcg_app --all-targets -- -D warnings`, from `engine/`.
- A training run holds `python/.venv` (2026-12-05, about 14.5 h): never install anything there and never run `tools/py_test.sh` or `tools/py_build.sh`.
- The window works at 1280×800, the smallest, and larger. Layout tests run at 1280×800 and at the other shapes the tests already walk.
- The board never shows the bot's hand, deck order or face-down Life unless Show everything is on.
- No name, logo, image, font file or code from the reference site goes into the repo. System fonts only; nothing downloads.
- `engine/` stays under 10 GB. Card pictures stay in `engine/card-art/`.
- Plain language in the board and the README. Zach uses they/them.
- Every behavior change gets its test first, seen failing, then passing.
- Rulings: list each R-ruling a task replaces or amends in the task's ledger line. New rulings continue from R55.

## Review Focus

1. **Window shapes other than 1280×800** (tall, wide, large): the margins stay on both sides of the mats, the mats stay centered, nothing overlaps. Task 2's `the_table_has_margins_beside_the_mats` walks every shape the tests know.
2. **A long effect-step line in the 64-point banner** (Cross Guild's four-step text): it never spills onto a mat. Task 2's `the_banner_sits_between_the_mats` checks every node under the banner over the test games.
3. **Ten cards in hand with both panels open** (narrowest left margin): every hand card still shows at least `LEAST_SHOWN` (24 points). Task 4's `open_panels_shrink_the_table_and_cover_nothing`.
4. **Reading a card that is then hidden** (Show everything turned off while a bot card is open large): the large view closes, and a card back can never be opened. Task 3's `the_reader_never_shows_a_hidden_card`.
5. **Esc with several things open** (menu, large view, flag dialog): Esc closes only the topmost, and the flag dialog keeps holding the bot. Task 3's `esc_closes_only_the_topmost`.

## Files

- `crates/app/src/style.rs`: the navy palette and the mat tints.
- `crates/app/src/mat.rs`: the mat's inside (Task 1); `fits` takes the new room (Task 2).
- `crates/app/src/board_ui.rs`: the window's frame, the margins and the scale (Tasks 2 and 4).
- `crates/app/src/center.rs`: becomes the banner (Task 2).
- `crates/app/src/choices.rs`: drawn in the right margin, as an interim (Task 2).
- `crates/app/src/reader.rs` (new): the large card view (Task 3).
- `crates/app/src/card.rs`, `menu.rs`, `commands.rs`, `shot.rs`, `main.rs`, `lib.rs`: click routing, Read card, commands, screenshot flags.
- `crates/app/src/topbar.rs` → `crates/app/src/tools.rs`: the tools menu (Task 4).
- `crates/app/src/panel.rs`: the side panel with the Log and the hidden lists; the Card section goes (Tasks 3 and 4).
- Tests: `crates/app/tests/layout.rs`, `ui_tree.rs`, `logic.rs`.

---

### Task 1: The navy palette and the mats' inside

**Files:**
- Modify: `crates/app/src/style.rs`, `crates/app/src/mat.rs` (the module doc, `cell`, the row builders)
- Test: `crates/app/tests/layout.rs`
- Docs: `engine/README.md` ("The table")

**Interfaces:**
- Consumes: `Zone { whose, name }`, `ZoneName`, `Mat(Whose)` as today.
- Produces: the same components; zone positions change as below. `style::BACKGROUND`, `style::MAT_MINE`, `style::MAT_BOTS` keep their names with new values, plus `style::MINE_EDGE` and `style::BOTS_EDGE` for the mats' tinted edges.

The mat, Zach's side, in three rows from the center out (spec, "The table"):
1. Life as a column at the left, spanning rows 1 and 2; the Characters across the rest of row 1.
2. The Leader in the mat's middle, then the Stage, then the Deck to its right.
3. The DON!! deck at the left under Life, the Cost area across the middle, the Trash at the right.

The bot's mat is the same turned half a turn, as today. The right outer column goes away.

- [ ] **Step 1: Write the failing tests** in `layout.rs`:
  - `the_mat_is_laid_out_like_the_site`: over `GAMES` at `SMALLEST`, for my mat, check the following with `zone_of` and `rect`:
    - Life is left of Characters and of Leader;
    - Life overlaps rows 1–2 vertically but not the DON!! row;
    - the DonDeck is under Life;
    - the Leader, Stage and Deck share a row, left to right;
    - the CostArea and Trash share the bottom row, the Trash rightmost;
    - the Leader's center x is within 2% of the mat's center x.

    For the bot's mat, check the same turned half a turn: Life on the right, the order reversed, the DON!! row on top.
  - `the_mats_are_tinted_by_side`: the bot's `Mat` background has more red than blue, mine more blue than red, and both are darker than 0.3 in every channel.
- [ ] **Step 2: Run** `nice -n 10 cargo test --release -p optcg_app --test layout the_mat -q`. Expected: both fail on the old layout and colors.
- [ ] **Step 3: Implement.** Do the following:
  - Set the palette: a dark navy `BACKGROUND`, and the mats a dark tint of blue (mine) and red (the bot's).
  - Give each mat a 1–2 point edge in `MINE_EDGE` or `BOTS_EDGE`, with a soft `BoxShadow` glow of the same hue.
  - Move the zones as above, and rewrite `mat.rs`'s module doc to match.

  Keep R40's bands, R23 (no outlines or names on zones) and the counts on piles.
- [ ] **Step 4: Rewrite the tests the move breaks**, to the new layout and not loosened:
  - `the_table_is_laid_out_as_mats`;
  - `the_mat_has_tall_side_columns` (now: Life's column spans rows 1–2);
  - `don_have_a_row_of_their_own`;
  - `life_fans_up_the_side`, where 5 Life cards fit the two-row column.
- [ ] **Step 5: Run** the app tests and clippy (Global Constraints). Expected: all pass, clippy clean.
- [ ] **Step 6: README and ledger.** Update the mat description in "The table". The ledger line names the rulings amended: R42 and R50 (the mat's arrangement).

### Task 2: The table's frame: margins, banner, hands, End turn

**Files:**
- Modify: `board_ui.rs` (`table`, `bot_hand`, `my_hand`, `follow_table_scale`, the constants), `center.rs`, `choices.rs`, `buttons.rs` (where End turn is drawn), `panel.rs` (the hidden lists move in), `mat.rs` (`fits`), `lib.rs`
- Test: `layout.rs`, `ui_tree.rs`
- Docs: README ("The prompt", "Your hand", "The bot's hand")

**Interfaces:**
- Consumes: Task 1's mats.
- Produces:
  - components `LeftMargin`, `RightMargin`, `Banner` (replaces `CenterPrompt` and `LeftColumn`), `EndTurnButton` and `HiddenLists`, all exported from `lib.rs`;
  - constants in `board_ui.rs`: `BANNER: f32 = 64.0` (the banner strip's height) and `MARGIN_MIN: f32 = 180.0` (a margin's least width), both in points at 1280×800, grown by the row scale.

Layout, at any window:
- The mats are centered in the table's width with the banner strip between them.
- The margins share what's left of the width equally, each at least `MARGIN_MIN`.
- `mat::fits` gets the room `(table width − 2·MARGIN_MIN, table height − BANNER − edges − gaps)`.

What goes where:
- **The left margin:** the player labels "Bot" and "You", each beside its own mat. Zach's hand, fanned as today (R49's two rows when a card shows less than 24 points), with its bottom level with the bottom of Zach's mat.
- **The right margin:** the bot's hand at the top, level with the top of its mat. Below it, the interim choice area, `choices.rs` as it is: the card resolving, the tray and the put-back. At the bottom, **End turn**.
- **The banner:**
  - the step line, or the status line when there is no step;
  - the battle line, joined to it with " · " when both are shown;
  - one row of the buttons that name no card, including **Next bot move** and the game-over buttons.

  The words wrap to at most two lines, and anything longer scrolls inside the banner (`panel::scrollbar`). The hint line is dropped: the green outline says it.
- **Show everything's hidden lists** move out of the prompt into `HiddenLists`, at the top of today's right panel, above the Log. This is their final home: Task 4 turns that panel into the side panel.

- [ ] **Step 1: Write the failing tests** in `layout.rs`:
  - `the_table_has_margins_beside_the_mats`: at every shape walked, over `GAMES`:
    - `LeftMargin` is left of both mats and `RightMargin` right of them, with no overlaps;
    - the two margins' widths differ by at most 1 point, and each is ≥ `MARGIN_MIN` × row scale − 0.5;
    - `MyHand` is inside `LeftMargin`, its bottom within 8 points of my mat's bottom;
    - `BotHand` is inside `RightMargin`, its top within 8 points of the bot's mat's top;
    - `EndTurnButton`, when drawn, is inside `RightMargin`, its bottom within 8 points of the table's bottom.
  - `the_banner_sits_between_the_mats`: the `Banner` lies between the bot's mat bottom and my mat top (±0.5), with height ≤ `BANNER` × row scale + 0.5, and every node under it lies inside its rect. This is Review Focus 2.
  - `choices_sit_in_the_right_margin`: the `ChoiceList`, when drawn, lies inside `RightMargin`, below `BotHand` and above `EndTurnButton`.
  - `hidden_lists_sit_beside_the_log`: with Show everything on, `HiddenLists` lies outside the table and above `LogSection`.
- [ ] **Step 2: Run** them. Expected: they fail to compile, since the components don't exist yet.
- [ ] **Step 3: Implement** the frame as above. **End turn** becomes its own button in the right margin. `buttons.rs` still gives it its option and serial, and `end_turn_closes_the_prompt` still holds.
- [ ] **Step 4: Rewrite or remove the tests that pin the old frame.**
  - Rewrite these to the margins and the banner:
    - `the_left_column_fits_every_window`;
    - `the_screen_has_three_columns`, which becomes "the table, then the right panel";
    - `my_hand_fits_the_left_column`, which becomes `my_hand_fits_the_left_margin` with the same 24-point rule;
    - `searching_sits_above_my_hand`, which becomes the right margin;
    - `the_center_prompt_is_centered`, which becomes the banner's words centered in it;
    - `my_resolving_card_leads_the_prompt`, which becomes leading the choice area;
    - `mat_cards_fill_the_height`;
    - `the_bot_hand_is_easy_to_count`.
  - `cards_are_bigger_than_before` stays if it still passes. While today's right column keeps its 24% of the width (until Task 4), the mats can come out a little smaller. If so, mark the test ignored, with a ledger line, until Task 4's `mat_cards_stay_large` replaces it.
  - Keep the rest. Remove none without a ledger line that says why.
  - Effects that only reveal a card stay in the interim choice area until part 2 puts them in the banner.
- [ ] **Step 5: Run** the app tests and clippy. Expected: all pass.
- [ ] **Step 6: README and ledger.** The ledger names the rulings replaced: R47 (the left column), R52 (where the prompt and choices sit; choices are interim until part 2) and R15 (where the hidden lists sit). It also names R49 as amended (the hand's rows, now in the margin), and the new ruling R55: the frame and its two constants.

### Task 3: Reading a card large

**Files:**
- Create: `crates/app/src/reader.rs`
- Modify:
  - `card.rs`: click routing;
  - `menu.rs`: **Read card** first in every menu;
  - `commands.rs`: `UiCommand::Read(Pointed)`, `UiCommand::CloseReader`, `Play::reading: Option<Pointed>`, and removing `UiCommand::Hover` and `Play::hovered`;
  - `panel.rs`: the Card section goes, and `card_contents` moves to `reader.rs`;
  - `board_ui.rs`: `send_hover` goes, and the reader is drawn last over everything;
  - `flag.rs` and the Esc handling in `lib.rs`/`menu.rs`: Esc order;
  - `shot.rs`: `--detail <card id>` opens the reader on that card;
  - `lib.rs`: export `CardReader`.
- Test: `ui_tree.rs`
- Docs: README ("The Card section" becomes "Read a card"; `--detail` in "Screenshots")

**Interfaces:**
- Consumes: `Pointed { card, uid }`; `card::can_take(b, d)`; `Session::why_not(uid, show_all)`; `Session::detail(card)`.
- Produces: component `CardReader` (the overlay root) with `pub card: CardIdx`, `pub uid: Option<Uid>`. Function `card::has_moves(b: &CardBox, d: &Draw) -> bool`, true when `b.actionable` or `b` is a card of the current step that picks several.

Behavior (spec, "Reading a card works like the site"):
- A click on a box opens the reader when `has_moves` is false, and otherwise does what it does today: open the menu, or toggle the pick.
- The reader shows the card's picture large, `READ_CARD = (300.0, 419.0)` points at 1280×800 grown by the row scale, or the plain face when there is no picture. Beside it are today's Card section contents: name, text, numbers and status lines, then, for a card with a uid, its why-not lines.
- It sits over a backdrop of `style::BARRIER` covering the whole window. A click anywhere or Esc closes it.
- It may cover the table, and nothing else covers the table in this task.
- A face-down card (`CardBack`) never opens it.
- If the card it shows stops being drawn, it closes, as `selected` does today. That happens when Show everything is turned off, or when a move takes the card away.

- [ ] **Step 1: Write the failing tests** in `ui_tree.rs`:
  - `clicking_a_card_without_moves_opens_it_large`: at a decision of mine, activate a `CardNode` whose box isn't actionable (the bot's Leader). Then:
    - exactly one `CardReader`, with that card;
    - no `CardMenu`;
    - after `CloseReader` (the backdrop's click), no `CardReader`;
    - reopen it, press Esc, and again no `CardReader`.
  - `a_card_with_moves_has_read_card_in_its_menu`: activate an actionable card. Then:
    - its `CardMenu`'s first button is labelled "Read card";
    - activating that button opens the `CardReader` and closes the menu.
  - `the_reader_never_shows_a_hidden_card` (Review Focus 4):
    - with Show everything on, open the reader on a card of the bot's hand;
    - send `ToggleShowAll`, and there's no `CardReader`;
    - no `CardBack` entity has a `Button`.
  - `esc_closes_only_the_topmost` (Review Focus 5):
    - with a menu open, Read card, then Esc: the menu is still closed and the reader is gone;
    - with the flag dialog open over the reader, Esc closes the dialog only, and the bot waits (as `the_flag_dialog_holds_the_bot_and_saves_or_cancels` checks).
- [ ] **Step 2: Run** them. Expected: they fail.
- [ ] **Step 3: Implement** the behavior above, then remove the Card section and hovering.
- [ ] **Step 4: Rewrite the tests the removal breaks:**
  - `hover_changes_the_card_section_only`: remove it, with a ledger line;
  - `the_wheel_scrolls_the_log_and_the_card_section_apart`: becomes the Log alone;
  - `clicking_a_card_opens_its_menu_beside_it`: cards with moves only;
  - `ui_tree_matches_the_board`: if it counts the Card section.
- [ ] **Step 5: Run** the app tests and clippy. Expected: all pass.
- [ ] **Step 6: README and ledger.** The ledger names the rulings amended: R21 (the menu gains Read card, and a card with no moves has no menu). The new ruling is R56, the reader.

### Task 4: The tools menu and the side panel

**Files:**
- Rename and modify: `topbar.rs` → `tools.rs`. `ConcedeArm` and `disarm_concede` move with it.
- Modify:
  - `board_ui.rs`: `spawn_board` is now the tools panel, the table and the side panel, with no top bar and no fixed right column, and `follow_table_scale` subtracts the open panels;
  - `panel.rs`: the side panel holds `HiddenLists` then the Log;
  - `commands.rs`: `UiCommand::ToggleTools`, `UiCommand::ToggleLog`, `Play::tools_open: bool`, `Play::log_open: bool`. Both start false, and both keep their value across New game and Play again;
  - `shot.rs` and `main.rs`: new flags `--tools` and `--log`, which open them for the picture;
  - `lib.rs`: exports.
- Test: `layout.rs`, `ui_tree.rs`, `logic.rs`
- Docs: README ("The top bar" becomes "The menu"; "Screenshots")

**Interfaces:**
- Consumes: Task 2's margins and `HiddenLists`; Task 3's removal of the Card section.
- Produces:
  - components `ToolsButton`, `ToolsPanel`, `LogButton`, `SidePanel`, `TurnChip`;
  - constants `TOOLS_PANEL: f32 = 220.0` and `SIDE_PANEL: f32 = 280.0`, in points at 1280×800, grown by the row scale.

Behavior (spec, "Test tools go in a side menu" and "The Log opens from a button and shrinks the table"):
- `ToolsButton` sits at the top left of the left margin, with `TurnChip` ("Turn 3 · Your turn") beside it. When a save fails, a "Not saved" chip in `style::WARNING` sits beside them too, and the reason is in the panel.
- `ToolsPanel` slides in at the window's left edge and holds, in this order:
  - Show everything;
  - Play my only-choice moves;
  - Bot speed;
  - Log: Simple/Full;
  - Flag this moment;
  - Concede (still two clicks);
  - New game.
- `LogButton` sits at the top right of the right margin. `SidePanel` is at the window's right edge whenever the Log is open or Show everything is on. It holds `HiddenLists` (with Show everything on) above the Log (when open).
- Open panels never overlap the table: the table's width is the window minus the open panels, and the mats re-fit (`play.dirty` on a change).

- [ ] **Step 1: Write the failing tests:**
  - `the_tools_menu_holds_every_tool` (`ui_tree.rs`):
    - there's no top bar entity;
    - activating `ToolsButton` gives one `ToolsPanel` whose buttons are labelled, in order: "Show everything", "Play my only-choice moves", "Bot speed: …", "Log: Simple" or "Log: Full", "Flag this moment", "Concede", "New game";
    - activating it again removes the panel.
  - `the_log_button_opens_and_closes_the_log` (`ui_tree.rs`): there's no `LogSection` at the start. After `LogButton`, there's one inside `SidePanel`. After it again, there's none.
  - `show_everything_opens_the_hidden_lists` (`ui_tree.rs`): with the Log closed, `ToggleShowAll` gives a `SidePanel` holding `HiddenLists`, and toggling it back removes them.
  - `mat_cards_stay_large` (`layout.rs`): at 1280×800 with both panels closed, every mat card is at least 74×102. This keeps R51's floor; if it can't hold, stop and report. It replaces `cards_are_bigger_than_before`.
  - `open_panels_shrink_the_table_and_cover_nothing` (`layout.rs`, Review Focus 3):
    - at `SMALLEST`, with the tools and the Log open, `ToolsPanel`, the table's margins, the mats, the banner and `SidePanel` don't overlap;
    - the mats are no wider than with both panels closed;
    - at a position with 9 or more cards in my hand, found by walking `GAMES`, every hand card shows at least `LEAST_SHOWN` × row scale of its width.
- [ ] **Step 2: Run** them. Expected: they fail.
- [ ] **Step 3: Implement** the behavior above.
- [ ] **Step 4: Rewrite the tests that reached tools through the top bar,** clicking through the menu instead:
  - `concede_takes_two_clicks`;
  - `the_log_switch_shows_simple_then_full`;
  - `the_flag_dialog_holds_the_bot_and_saves_or_cancels`;
  - `enter_in_the_flag_dialog_saves_the_note`;
  - `turning_show_everything_off_forgets_hidden_cards`;
  - `a_failed_save_is_reported_and_play_goes_on` (`logic.rs`: the chip and the panel's reason);
  - the log-scroll tests, which open the Log first.
- [ ] **Step 5: Run** the app tests and clippy. Expected: all pass.
- [ ] **Step 6: README and ledger.** New ruling R57: the tools panel, the side panel, their widths, that they start closed and keep their state across games.

### Task 5: Close part 1

**Files:**
- Modify: `engine/README.md` (a read-through of "Play the test board"), `docs/superpowers/plans/2026-11-14-rust-engine-e2-ledger.md` (the rulings marked replaced or amended)

- [ ] **Step 1: The rulings.** In the E2 ledger, mark each ruling replaced or amended by Tasks 1–4 with a pointer to R55–R57. R53 (the trash viewer) stays until part 2.
- [ ] **Step 2: The README.** Read "Play the test board" top to bottom against the running board, and fix every line that still describes the old frame (the top bar, the left column, the Card section, hover).
- [ ] **Step 3: Full checks,** from `engine/`:
  - `nice -n 10 cargo test --release -p optcg_app -q`, which passes;
  - `nice -n 10 cargo clippy --release -p optcg_app --all-targets -- -D warnings`, which is clean;
  - `nice -n 10 cargo test --workspace --exclude optcg_app -q`, which passes unchanged;
  - a recursive diff of `engine/crates` against the part's base snapshot, which shows changes under `crates/app` only;
  - `du -sh .`, which is under 10 GB.
- [ ] **Step 4: Screenshots for Zach,** into the scratchpad. Take each of these at 1280×800 and at `--size 1920x1080`:
  - the plain board, `--moves 12`;
  - `--tray 4 --mine buggy_user --bots rocks`;
  - `--tools`;
  - `--log`;
  - `--show-all --log`;
  - `--detail OP09-056`.

  Send them to Zach. Part 2 starts only after Zach says the table is right.
