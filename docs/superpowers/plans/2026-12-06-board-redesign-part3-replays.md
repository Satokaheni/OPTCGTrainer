# Board redesign, part 3: replays — Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** Any game played on the board can be watched again from the start screen, move by move, on the full table. From any move, Zach can play on against the bot or flag the moment, and the old file never changes.

**Architecture:**
- `optcg_play` gets a `Replay`. It plays a saved file again from the deal and checks it move by move, against the saved log and the bot's own picks. It hands out a **read-only `Session`** at any move it reaches. A read-only session refuses every move and can't save, so a replay can never write the file it shows.
- `optcg_app` keeps drawing from `Play.session`, so every screen works as it does now. While a replay is open, `Play.replay` holds the `Replay` and the move on screen, and the session in `Play` is the read-only one at that move.
- Play from here and a flag in a replay both write a **new** file, cut from the old one at the move on screen. The new file is then resumed through `Session::resume`, the path Continue already uses.

**Tech Stack:** Rust, Bevy 0.20 UI (release builds only), including its `Slider` widget, the headless app tests in `crates/app/tests`, and the `optcg_play` tests in `crates/play/tests`.

**Spec:** `docs/superpowers/specs/2026-12-05-test-board-redesign-design.md`, section "3. Replays", plus Goals, Anti-goals, Constraints and "Left to the builder". Board rulings R1–R62 are in `docs/superpowers/plans/2026-11-14-rust-engine-e2-ledger.md`.

## Global Constraints

- **What may change:** `engine/crates/app`, `engine/crates/play`, `engine/README.md` and the ledgers.
  - `optcg_core`, `optcg_cards`, `optcg_simfmt`, `optcg_conform` and `crates/py` don't change. A replay goes around `SavedGame::replay`'s version checks inside `optcg_play`, never by changing core.
  - The only new dependency is `libc` for `optcg_app`, at the version already in `Cargo.lock` (0.2.191).
- **Existing game files are only read.**
  - Nothing a replay does may write, rename or delete a file under `engine/playtests/`.
  - New files take a name no file has: the start time goes up by one second while the name is taken, as `commands::start` does today.
- **The file format stays 1.** `Playtest` gains one optional field, `copied_from`, which is left out of the JSON when it is `None`. An ordinary game's file is then byte for byte what the board writes today, and old files load unchanged.
- **The log's words don't change,** and neither do the moves a file records. Part 3 adds no log line to any file.
- Never run any git command, for any reason. Never run `cargo fmt` in any form. Never edit or write under `engine/playtests/`; tests use temp folders.
- **Builds and tests** run only with `--release`, under `nice -n 10`, from `engine/`:
  - `nice -n 10 cargo test --release -p optcg_app -q`
  - `nice -n 10 cargo test --release -p optcg_play -q`
  - `nice -n 10 cargo clippy --release -p optcg_app -p optcg_play --all-targets -- -D warnings`
- **Python:** never install into `python/.venv`, and never run `tools/py_test.sh` or `tools/py_build.sh`. Part 3 needs neither.
- **Window sizes:** the board works at 1280×800, the smallest, and larger. Layout tests run at 1280×800, with the tools menu and the Log both open where the test says so.
- **Hidden cards:**
  - With Show everything off, a replay shows at each move exactly what play showed at that move: never the bot's hand, deck order or face-down Life, and never a window for the bot.
  - With it on, a replay shows what play's Show everything shows. It also shows the bot's searches in the window (R67).
- **Drawing order:** attack arrow 2 < banner 3 < the window and its Hide bar 4 < card menus and the **replay bar** 5 < reader 6 < dragged put-back card 8 < flag dialog 10.
- **The reference site:** no name, logo, image, font file or code from it. System fonts only; nothing downloads.
- **Disk:** `engine/` stays under 10 GB.
- **Words:** plain language in the board and the README; Zach uses they/them. The exact words below are the ones to use.
- **Tests first:** every behavior change gets its test first, seen failing, then passing.
- **Rulings:** list each R-ruling a task replaces or amends in its ledger line. New rulings continue from R63.

### Words

| Where | Words |
|---|---|
| The note when a replay stops early (N = the last move it reaches + 1) | "From move N this game was played under older rules." |
| Past games, a game that stops early (M = the last move it reaches) | "replays to move M" |
| The move counter | "k / T": the move on screen, then the file's moves |
| Transport buttons | "\|<", "<", "Play" or "Pause", ">", ">\|" |
| The other bar buttons | "Show everything" (a switch, drawn like the tools menu's switches), "Play from here", "Close" |
| In place of Play from here, where the game is over | "The game is over here. Step back to play on." |
| After a flag in a replay | "Flag saved in a new game file: {file name}" |
| The chip beside the turn chip | "Replay" |
| The tools menu's speed item in a replay | "Replay speed: Slow", "Replay speed: Normal" or "Replay speed: Fast" |
| Start screen heading | "Past games" |
| A copy's row | "Flag copy of {file} at move {k}" or "Played on from {file} at move {k}" |
| A file that won't load | "{file name}: can't be read: {reason}" |
| A file that won't deal | "can't be replayed: {reason}" |
| A failed replay open, on the start screen | "This game can't be replayed: {reason}." |

## Review Focus

1. **A replay never writes its file.** This covers every command a person can give, including clicks on window cards, keys, a flag, Play from here, Close and Esc. Task 4: `a_replay_never_writes_its_file`. Task 6: `forks_leave_the_old_file_as_it_was`.
2. **A game played under older rules.** A file whose log first differs at move 41 stops at move 40, with the note "From move 41 …". Play from here at move 40 opens a game that Continue can resume later. Task 1: `a_changed_log_line_stops_the_replay_before_it`. Task 2: `a_cut_resumes_at_every_move_the_replay_reaches`.
3. **Show everything off shows what play showed.** At every move, a replay's board equals the board the game had at that move in play. Task 3: `a_replay_shows_what_play_showed`.
4. **The narrowest window with a window up.** At 1280×800 with both panels open and Zach's search window showing, the replay bar lies whole inside the right margin. Its buttons and slider are reachable above the window, and the Hide bar sits above the replay bar. Task 5: `the_replay_bar_fits_and_stays_reachable`.
5. **A conceded game's end.** Its last move shows the concession. Previous takes the result line away. Play from here there starts a live game. Task 1: `a_conceded_game_ends_with_its_concession`. Task 6: `play_from_a_conceded_end_plays_on`.

## Files

- `crates/play/src/replay.rs` (new): `Replay`, the cut, and the Past games summary (Tasks 1–2).
- `crates/play/src/session.rs`: the read-only session and the replay's move-by-move check (Task 1); the bot's window in a read-only board (Task 3).
- `crates/play/src/playtest.rs`: `copied_from`, and `latest_unfinished` skipping flag copies (Task 2).
- `crates/play/src/popup.rs`: `bot_window` and words from Zach's side (Task 3).
- `crates/app/src/replay.rs` (new): the replay's state, commands, pacing, keys and bar (Tasks 4–5).
- `crates/app/src/commands.rs`, `driver.rs`, `board_ui.rs`, `buttons.rs`, `popup.rs`, `arrange.rs`, `center.rs`, `tools.rs`, `start.rs`, `shot.rs`, `main.rs`, `lib.rs`, `Cargo.toml`.
- Tests: `crates/play/tests/replay.rs` (new); `crates/app/tests/replay.rs` (new); `start_screen.rs`, `layout.rs`, `ui_tree.rs`.

---

### Task 1: The replay and the read-only session, in `optcg_play`

**Files:**
- Create: `crates/play/src/replay.rs`
- Modify: `crates/play/src/session.rs`, `lib.rs`. Also `crates/app/src/commands.rs`, only so that it builds: `ChooseError::ReadOnly` joins the variants `moved` ignores.
- Test: `crates/play/tests/replay.rs`

**Interfaces:**
- Consumes: `Playtest`, `SavedGame`, `Session` internals (`apply_move`, `bot_pick`, `log`, `concede`, `restore_log`'s matching rules).
- Produces:

```rust
// optcg_play::replay
pub struct Replay { /* the file as loaded, the moves it reaches, where each move's saved log lines end */ }
pub enum ReplayOpenError { Deck { seat: usize, error: DeckError }, Unsupported(Unsupported) }  // Display: plain words
impl Replay {
    pub fn open(db: Arc<CardDb>, playtest: Playtest) -> Result<Replay, ReplayOpenError>;
    pub fn playtest(&self) -> &Playtest;
    pub fn moves(&self) -> usize;             // the file's moves: saved.choices.len()
    pub fn fits(&self) -> usize;              // the moves that replay as saved, 0..=moves()
    pub fn older_rules(&self) -> Option<String>; // Some("From move {fits+1} this game was played under older rules.") when fits < moves
    pub fn at(&self, k: usize) -> Session;    // read-only, after k moves; panics if k > fits()
}
// optcg_play::session
impl Session { pub fn read_only(&self) -> bool; }
pub enum ChooseError { /* …, */ ReadOnly }   // new variant
```

**What `open` does:**
- It deals the file's game with today's engine and card data. It ignores the file's `engine_version` and `cards_version`: it replays a clone of `saved` with both set to today's values and no choices. A deck that won't parse, or cards the engine can't play, is `ReplayOpenError`.
- It then plays the recorded choices one at a time. Each move goes through the same path `Session::resume` uses, with the same `Mover` (the bot's seat is asked what it would pick), and stops at the first move that:
  - isn't one of the decision's options, or the game refuses it;
  - is the bot's, and the bot would pick another option;
  - writes lines that differ from the saved log's next lines. The comparison skips saved "Flag …" lines and accepts a saved " (only choice)" suffix on a line of Zach's, as `restore_log` does.
- `fits` is the number of moves before that first one, or all of them. Why the bot check: a file cut at any move up to `fits` must open with `Session::resume`, which refuses a bot that disagrees (Task 2).

**What `at(k)` returns:**
- A session after the first `k` moves.
- Its log is the saved log's lines through move k, each with its kind and key from the replayed line, the flag lines saved at move k included.
- When `k == moves()` and the file's `result` is a concession, the session concedes, so its log ends with the result line and it waits on nobody.
- It is read-only:
  - `options()` is empty, `only_choice()` is false and `at_once()` is `None`;
  - `choose`, `arrange`, `choose_many` and `give_don` return `Err(ChooseError::ReadOnly)`;
  - `bot_move`, `choose_only`, `play_at_once` and `play_nothing_to_choose` return false;
  - `concede` and `flag` change nothing (`flag` returns 0);
  - `save` returns an `io::Error` of kind `PermissionDenied` and touches no file.
- Building any position from the deal is fine: the longest file has 166 moves, and a replay takes milliseconds.

- [ ] **Step 1: Write the failing tests** in `crates/play/tests/replay.rs`. Games are made in the test: started with `Session::start`, played with random picks, saved to a temp dir, then loaded with `Playtest::load`. A file is changed only as a copy in the temp dir.
  - `a_whole_game_replays_to_its_end`: over 20 seeded games, `fits() == moves()`, `older_rules()` is `None`, and for every k, `at(k).serial() == k` and `at(k).log()`'s texts equal the texts that a session resumed from the file cut at k shows.
  - `a_changed_log_line_stops_the_replay_before_it`: a copy has the first line of move 41 changed. Then `fits() == 40`, the note is "From move 41 this game was played under older rules.", and `at(40)` works.
  - `a_refused_choice_stops_the_replay`: a copy's choice at move 30 is set past its decision's options. Then `fits() == 29`.
  - `a_bot_pick_it_wouldnt_make_stops_the_replay`: a copy changes the choice of the first bot move that has two or more options to another option. Then `fits()` is the number of moves before it: the bot check comes before the move is applied.
  - `other_versions_still_replay`: a copy with `engine_version` "0.0.0" and `cards_version` "old" replays whole.
  - `a_conceded_game_ends_with_its_concession`: a game conceded after 25 moves. `at(25)`'s log ends with "You lost: you conceded." and it waits on nobody. `at(24)` has no result line.
  - `flags_show_at_their_move`: a game flagged at move 12. `at(12)`'s log ends with "Flag 1 saved at move 12.", and `at(11)`'s log has no flag line.
  - `a_replay_session_is_read_only`: for every k of one game, `options()` is empty, `choose(k, 0)` is `Err(ReadOnly)`, `bot_move()` is false, and `save(temp)` is an error that leaves the temp dir empty.
  - `the_bots_first_move_is_drawn_from_my_side`: a game with `me = P1`. `at(0).board(false)` equals the board a fresh session of the same setup shows.
- [ ] **Step 2: Run them and see them fail** (`replay` doesn't exist).
- [ ] **Step 3: Implement** `Replay` and the read-only session. Factor `resume`'s move loop into one private function that both `resume` and `Replay::open` use, so the two can't drift. `resume`'s behavior and errors don't change.
- [ ] **Step 4: Run `optcg_play`'s tests and clippy:** all pass, including the unchanged `session` and `cases` tests.
- [ ] **Step 5: Ledger line.** Rulings: R63 (what a replay checks, the numbers and the note) and R64 (the read-only session).

### Task 2: The cut, copies, and Past games' summary, in `optcg_play`

**Files:**
- Modify: `crates/play/src/replay.rs`, `playtest.rs`, `lib.rs`
- Test: `crates/play/tests/replay.rs`, `crates/play/tests/playtest.rs`

**Interfaces:**
- Consumes: Task 1's `Replay`.
- Produces:

```rust
// optcg_play::playtest
pub struct Playtest { /* …, */ #[serde(default, skip_serializing_if = "Option::is_none")] pub copied_from: Option<CopiedFrom> }
pub struct CopiedFrom { pub file: String, pub at: usize, pub flag: bool }   // Clone, Debug, PartialEq, Eq, Serialize, Deserialize
// optcg_play::replay
impl Replay {
    pub fn cut(&self, k: usize, started_unix: u64, flag: bool) -> Playtest;  // k <= fits()
    pub fn can_play_from(&self, k: usize) -> bool;
}
pub struct GameSummary { pub started_unix: u64, pub deck_names: [String; 2], pub result: Option<String>,
    pub moves: usize, pub flags: usize, pub copied_from: Option<CopiedFrom>, pub fits: Result<usize, String> }
pub struct PastGame { pub path: PathBuf, pub file: String, pub read: Result<GameSummary, String> }
pub fn past_game(path: &Path, db: &Arc<CardDb>) -> PastGame;
pub fn past_games(dir: &Path, db: &Arc<CardDb>) -> Vec<PastGame>;
```

**The cut** (`cut(k, started_unix, flag)`):
- `saved`: the file's, with choices through move k and today's `engine_version` and `cards_version`.
- `log`: the saved lines through move k, flag lines saved at moves ≤ k included, and the concession's lines left out.
- `flags`: the file's flags at moves ≤ k.
- `result`: `None`.
- `started_unix`: as given.
- `copied_from`: `Some(CopiedFrom { file: <the old file's name>, at: k, flag })`.
- `me` and `deck_names`: unchanged.
- `Session::resume(db, cut)` must open it for every k ≤ `fits()`. Its board and log then equal `at(k)`'s, except that the cut is live at a conceded end.

**`can_play_from(k)`** is false when the game is over after k moves (an engine outcome), and true otherwise, a conceded end included.

**`latest_unfinished`** skips a file whose `copied_from` is a flag copy (`flag: true`). A played-on copy can still be continued.

**`past_game` and `past_games`:**
- A file that doesn't load is `read: Err(the PlaytestError's words)`.
- `fits` is `Err(the ReplayOpenError's words)` when the game won't deal.
- `past_games` takes only `*.json` files directly in `dir`, so `cases/` and `*.json.tmp` files are left out. It orders them newest first by `started_unix`, then by file name.

- [ ] **Step 1: Write the failing tests.**
  - `a_cut_resumes_at_every_move_the_replay_reaches`: for three seeded games and every k ≤ fits, `Session::resume(db, replay.cut(k, 1, false))` is `Ok`, and its `board(false)` equals `replay.at(k).board(false)`. Also run it on a copy stopped early by a changed log line.
  - `a_cut_keeps_earlier_flags_and_their_lines`: flags at 5 and 20, cut at 12. The cut has one flag (at 5) and the log line "Flag 1 saved at move 5.". Resuming it and calling `flag("x")` adds "Flag 2 saved at move 12.".
  - `play_from_a_conceded_end_is_live`: a game conceded after 25 moves. `can_play_from(25)` is true, and the resumed cut waits on someone. A game won after its last move gives `can_play_from(moves)` false.
  - `copied_from_is_left_out_when_none`: a saved ordinary game's JSON has no "copied_from" key, and a file written without it loads with `None`. A cut round-trips through save and load with its `CopiedFrom`.
  - `continue_skips_flag_copies`: a dir holding an unfinished game, then a newer unfinished flag copy. `latest_unfinished` gives the game. A newer played-on copy is given instead.
  - `past_games_lists_newest_first`: three games, one unreadable `.json`, a `cases/` subfolder and a `.json.tmp` file. The list has four rows, newest first. The unreadable one is `Err` and names the file. Rows that load have the right `moves`, `flags` and `fits`.
- [ ] **Step 2: Run and see them fail.**
- [ ] **Step 3: Implement.**
- [ ] **Step 4: Run `optcg_play`'s tests and clippy:** all pass. `cases` tests still pass with the new field.
- [ ] **Step 5: Ledger line.** Rulings: R68 (the cut and copies). It amends the start screen's Continue: flag copies are skipped.

### Task 3: The bot's window in a replay, and the hidden-card check

**Files:**
- Modify: `crates/play/src/popup.rs`, `board.rs`, `session.rs`
- Test: `crates/play/tests/replay.rs`, `crates/play/tests/popup.rs`

**Interfaces:**
- Consumes: part 2's `popup()`, `Seen` and `Moment`; Task 1's read-only session.
- Produces: `pub fn bot_window(game: &Game, me: Seat, show_all: bool) -> Option<PopUp>` in `optcg_play::popup`. It is `None` unless `show_all` is true and the bot decides. A read-only session's `board(show_all)` sets `popup` to `bot_window(...)` when the bot decides. A session in play never does: in play, R58 still holds.

**The bot's window:**
- It is built by part 2's `popup()`, from the bot's seat and options, but only for the kinds **Search, TrashPick and Pick**. The bot's put-backs and [Trigger]s stay in the banner and the log.
- Its words are from Zach's side. `Seen` gains `viewer: Seat`, and every "your …" in a title is chosen by `viewer`. So the bot's search reads "{source}'s effect · the top 4 cards of the bot's deck", and its trash pick "· the bot's trash". The flow line has no seat words.
- Its `take` keeps `offered`, `most` and `exact`, so the bot's pickable cards are outlined and the rest faded. Its `none` is `None`: the window never has buttons.

- [ ] **Step 1: Write the failing tests.**
  - `a_replay_shows_what_play_showed`: three seeded games, me in seat P0 and P1. For every k ≤ fits, `replay.at(k).board(false)` equals `Session::resume` of the file cut at k, `.board(false)`. This is the hidden-card check.
  - `the_bots_searches_open_a_window_only_with_show_everything`: replays of seeded games where the bot plays `buggy_user`, whose deck holds Cross Guild (OP09-057), walked to the first move where the bot decides a search. A read-only session can only come from a saved file, so part 2's `put_in_position` helpers don't serve here. There, `board(true).popup` is a Search with the cards the bot looks at, and `board(false).popup` is `None`. The test fails if the walked games never reach such a move.
  - `the_bots_window_never_says_your`: over the walked games with Show everything on, every bot window's title and flow, lowercased, contain no "your".
  - `play_never_opens_the_bots_window`: a live session at that position gives `board(true).popup == None` (part 2's `the_bots_moments_open_no_window` keeps passing).
- [ ] **Step 2: Run and see them fail.**
- [ ] **Step 3: Implement.**
- [ ] **Step 4: Run `optcg_play`'s tests and clippy:** all pass.
- [ ] **Step 5: Ledger line.** Rulings: R67 (the bot's window in a replay). It amends R58 ("`Some` only while Zach decides": also the bot's Search, TrashPick and Pick, in a replay, with Show everything on) and part 2's constraint that the bot's moments never open the window.

### Task 4: The replay screen, look only, in `optcg_app`

**Files:**
- Create: `crates/app/src/replay.rs`
- Modify: `commands.rs`, `driver.rs`, `board_ui.rs`, `popup.rs`, `arrange.rs`, `center.rs`, `tools.rs`, `flag.rs` (keys), `lib.rs`
- Test: `crates/app/tests/replay.rs` (new), `tests/common/mod.rs`

**Interfaces:**
- Consumes: Task 1's `Replay`, `Session::read_only`.
- Produces:

```rust
// optcg_app (commands.rs / replay.rs)
pub enum UiCommand { /* …, */ OpenReplay(PathBuf), ReplayTo(usize), TogglePlaying, PlayFromHere }
pub struct Replaying { pub replay: Replay, pub at: usize, pub playing: bool, pub speed: BotSpeed, pub notice: Option<String> }
```

  `Play` gains the field `pub replay: Option<Replaying>` and `pub fn replaying(&self) -> bool`.

**Opening.** `OpenReplay(path)` loads the file and opens `Replay` on it. On failure, `StartNotice` reads "This game can't be replayed: {reason}.", as Continue's failure does. On success:
- `Play` holds `session = replay.at(0)` and the setup `setup_of` gives.
- `replay` is `Some` with `at = 0`, `playing = false`, and `speed` = the last game's speed, with Step made Normal.
- The screen goes to `Screen::Playing`. The panels keep their open or closed state, as a new game's do (R57). Show everything starts off.

**Moving through it.**
- `ReplayTo(k)` clamps k to `0..=fits`, sets `at` and `session = replay.at(k)`, pauses, and redraws.
- On a new move: the card menu, selection and put-back order go; the reader stays if its card is still drawn (`forget_hidden`); a trash look closes if a moment's window opens (as R61 has it).
- Several `ReplayTo`s in one frame apply only the last.
- `TogglePlaying` switches `playing`. Pressing Play at `fits` starts again from move 0.
- While playing, `replay::step` moves on one move each `speed.delay()`, and pauses at `fits`. The driver's bot and at-once moves never run while `play.replaying()`.
- Keys, while the flag dialog is closed: Left previous, Right next, Home first, End last. Esc keeps its order and never closes a replay.

**Nothing plays a move.**
- `Play::apply` ignores Choose, Arrange, DropPutBack, GiveDon, TogglePick, ChooseMany, NextBotMove, Concede, TogglePlayOnlyChoices and Rematch while replaying.
- `Play::commit` never saves while replaying.
- On the table: no option buttons (the read-only session has no options); no window button row (Confirm, None, Use [Trigger], Don't use) but Hide stays; no `Picks` (window cards are Click::Read); no put-back drag and no Put back button; no "Play again" banner button.
- `CycleSpeed` cycles the replay's speed through Slow, Normal and Fast.
- The tools menu in a replay: Show everything, Play my only-choice moves and Concede are left out; the speed item reads "Replay speed: …"; Log, Flag this moment and New game stay.
- `SaveFlag` and `PlayFromHere` while replaying are Task 6's. Until then they do nothing.

- [ ] **Step 1: Write the failing tests** in `tests/replay.rs`. A helper `replayed(dir) -> App` plays a game of about 60 moves with `common::started` and random picks (`update_choosing`), goes back to the start screen and sends `OpenReplay`. Zach's deck is `buggy_user`, whose Cross Guild searches open the window. A helper `to_my_search(app) -> usize` walks the replay to the first move where Zach's search window shows; a test that needs one fails if none is reached. `put_in_position` can't make a replay, because its session records no deal.
  - `a_replay_opens_at_the_deal`: `serial() == 0`, the log is empty, `replaying()`, `screen() == Playing`, and Show everything is off.
  - `replay_to_shows_that_move`: `ReplayTo(30)` gives `serial() == 30`, with the saved log's lines through move 30. `ReplayTo(10_000)` gives `fits`.
  - `play_steps_on_and_stops_at_the_end`: `TogglePlaying`, then enough `updates` at 100 ms. The serial rises by one per delay, stops at `fits`, and `playing` is false.
  - `a_replay_never_writes_its_file`: record the file's bytes and modified time. Then, at several moves, send every play command (Choose 0, Arrange, ChooseMany, GiveDon, Concede, NextBotMove, TogglePick, HidePopUp, ShowPopUp, ToggleShowAll), Left/Right/Home/End, Esc, `CycleSpeed` and `BackToStart`. The bytes, modified time and the dir's file list are unchanged, and the bot never moved (`serial` only changes by `ReplayTo`).
  - `a_replay_draws_nothing_that_acts` (layout app): at every move of a replay that reaches Zach's search (`to_my_search` finds one), no `OptionButton`, `EndTurnButton`, `ConfirmButton`, `NoneButton`, `UseTrigger`, `DontUseTrigger`, `SendPicks` or `PutBackButton` exists. A click on a window card opens the reader.
  - `the_tools_menu_in_a_replay`: its texts include "Replay speed: Normal", "Flag this moment", "New game" and "Log: Simple", and not "Concede", "Play my only-choice moves" or "Show everything".
  - `keys_step_the_replay_unless_the_flag_dialog_is_open`.
  - `escape_never_closes_a_replay`.
- [ ] **Step 2: Run and see them fail.**
- [ ] **Step 3: Implement.** `replay.rs` holds `Replaying`, the step system, the keys and (Task 5) the bar.
- [ ] **Step 4: Run `optcg_app`'s tests and clippy:** all pass, the play-mode tests unchanged.
- [ ] **Step 5: Ledger line.** Rulings: R64 (amended: the app's half of look only) and R65 (the replay screen). Amends: R28 and R37 (never in a replay), R57 (the tools menu in a replay) and R62 (Hide also in a replay).

### Task 5: The replay bar

**Files:**
- Modify: `crates/app/src/replay.rs`, `board_ui.rs`, `popup.rs` (the Hide bar's place), `tools.rs` (the chip), `lib.rs`
- Test: `crates/app/tests/replay.rs`, `layout.rs`

**Interfaces:**
- Consumes: Task 4's commands and `Replaying`.
- Produces: components `ReplayBar`, `ReplaySlider`, `MoveCounter`, `OlderRulesNote`, `PlayFromHereButton`, `CloseReplayButton`, `TransportButton(Transport)` with `enum Transport { First, Previous, PlayPause, Next, Last }`, `ReplayChip`.

**Where:**
- The bar takes End turn's place, at the foot of the right margin (R55), with the same inset End turn has.
- It is a **lasting** node, not part of the table the board rebuilds. A dragged slider then survives the rebuilds that follow its moves.
  - It is spawned when a replay opens and despawned when the screen leaves Playing or the replay ends.
  - It draws at `GlobalZIndex(5)`, above the window.
  - After layout each frame, it takes the right margin's left edge, width and foot (as `place_window` does for the window's top).
- The rebuilt right margin holds an empty node as tall as the bar, so the bot's hand and the Hide bar ("Show the window") stay above it. In a replay, the Hide bar sits directly above the replay bar.

**What it holds,** top to bottom:
1. The five transport buttons in one row: `|<` first, `<` previous, Play/Pause, `>` next, `>|` last.
2. The slider: Bevy's `Slider` with `SliderRange` 0..=fits, `SliderStep(1.0)` and `TrackClick::Snap`.
   - `BoardPlugin` adds `SliderPlugin` when it isn't added yet, so the test apps have it too.
   - A `ValueChange` sends `ReplayTo(round(value))`. During a drag the table follows, one rebuild a frame at most.
   - The slider entity is never despawned during a replay; its value and range are set in place.
3. The counter, "k / T".
4. The note "From move N …", when the replay stops early. It wraps within the bar.
5. The "Show everything" switch (`ToggleShowAll`).
6. "Play from here" (`PlayFromHere`), or the muted line "The game is over here. Step back to play on." where `can_play_from(at)` is false. Then "Close" (`BackToStart`).
7. The flag notice, when there is one (Task 6).

The buttons are the small button style. First, previous, next, last and the slider pause play. A "Replay" chip shows beside the turn chip, in the tools button's row.

- [ ] **Step 1: Write the failing tests.**
  - `the_replay_bar_fits_and_stays_reachable` (layout, 1280×800, tools and Log open, at the move `to_my_search` finds):
    - every bar node lies inside `RightMargin`'s rect, and overlaps no bot-hand card;
    - `reaches` hits each transport button, the slider, Play from here and Close;
    - after Hide, the Hide bar lies wholly above the replay bar.
  - `the_slider_survives_a_drag`: press on the slider's thumb, move in 10 steps to its right end, then release. The `ReplaySlider` entity is the same one throughout, the serial reaches `fits`, and the counter reads "{fits} / {moves}".
  - `transport_buttons_step`: a click on each, from move 10, gives 0, 9, playing, 11 and fits.
  - `a_short_replay_shows_its_note`: a file copy whose log changes at move 41. The note reads "From move 41 this game was played under older rules.", the slider's end is 40, `>|` goes to 40, and the counter reads "40 / {moves}".
  - `the_game_is_over_here`: at the last move of a won game, no `PlayFromHereButton`, and the words show.
  - `the_bar_leaves_with_the_replay`: after Close, no `ReplayBar` exists.
- [ ] **Step 2: Run and see them fail.**
- [ ] **Step 3: Implement.**
- [ ] **Step 4: Run `optcg_app`'s tests and clippy:** all pass.
- [ ] **Step 5: Ledger line.** Ruling: R66 (the replay bar). Amends: R55 (the right margin's foot holds the bar in a replay) and the drawing order (the bar at 5).

### Task 6: Play from here, and flagging in a replay

**Files:**
- Modify: `crates/app/src/commands.rs`, `replay.rs`
- Test: `crates/app/tests/replay.rs`

**Interfaces:**
- Consumes: Task 2's `Replay::cut`, `can_play_from`, `CopiedFrom`; Task 4's `Play` and commands.

**Play from here** (`PlayFromHere`, only where `can_play_from(at)`):
1. Cut at `at`, with `flag: false` and the time now, raised a second while that file name is taken.
2. `Session::resume` the cut, save it, and make it the game in `Play`, no longer replaying.
3. It keeps the replay's panels, Log Simple/Full, and the bot speed the game had before the replay. Show everything is off. The reader, menus, selection and trash look are closed.
4. If the resume or the save fails, the replay stays, and `SaveProblem` holds the reason.
5. The bot plays on if the move is its own.

**A flag in a replay** (`SaveFlag(note)` while replaying):
1. Cut at `at` with `flag: true`, under a new name as above.
2. Resume it, `flag(note)`, and save it.
3. The replay stays as it was, and its `notice` reads "Flag saved in a new game file: {file name}". A failed save sets `SaveProblem` instead. The dialog closes.

- [ ] **Step 1: Write the failing tests.**
  - `play_from_here_plays_on`: in a replay at move 30, `PlayFromHere`. Then `replaying()` is false, `serial() == 30`, the dir has one new file whose `copied_from` is `{ file: old name, at: 30, flag: false }`, and the panels and Log mode carried over. If the bot is to move, its next move comes after the bot delay.
  - `play_from_a_conceded_end_plays_on`: a game conceded after its last move. `PlayFromHere` at the end gives a live game.
  - `a_flag_in_a_replay_makes_a_copy`: at move 20, `OpenFlag` then `SaveFlag("odd")`. The dir has one new file, with flag decision 20, note "odd", `copied_from.flag == true`, and a log ending "Flag 1 saved at move 20.".
    - The notice names that file, and the replay is still at move 20.
    - `optcg_play::cases`'s `session_at` opens the copy at 20.
    - `latest_unfinished` still gives the original unfinished game.
  - `two_forks_in_one_second_get_two_files`: two flags in a row make two files.
  - `forks_leave_the_old_file_as_it_was`: after the tests above, the old file's bytes are unchanged.
- [ ] **Step 2: Run and see them fail.**
- [ ] **Step 3: Implement.**
- [ ] **Step 4: Run `optcg_app`'s tests and clippy:** all pass.
- [ ] **Step 5: Ledger line.** Ruling: R68 (amended: the app's half).

### Task 7: Past games, the screenshot flags, the README, and screenshots

**Files:**
- Modify: `crates/app/src/start.rs`, `shot.rs`, `main.rs`, `lib.rs`, `Cargo.toml` (`libc`), `engine/README.md`
- Test: `crates/app/tests/start_screen.rs`

**Interfaces:**
- Consumes: Task 2's `past_game`, `PastGame`, `GameSummary`; Task 4's `OpenReplay`.
- Produces: `pub(crate) fn date_words(t: &LocalTime) -> String`, with `pub(crate) struct LocalTime { pub year: i32, pub month: u32, pub day: u32, pub weekday: u32, pub hour: u32, pub minute: u32 }` and `pub(crate) fn local_time(unix: u64) -> LocalTime` (through `libc::localtime_r`).

**Past games** is a section under the Start row. Its heading is "Past games", and its rows are newest first. A row that loads shows, on one line:
- the date, "Sun 6 Dec 2026, 05:37" (local time, 24-hour);
- "{mine} vs {the bot's}";
- the saved result line, or "Unfinished";
- "{T} moves";
- "{n} flag" or "{n} flags" when n > 0;
- the copy words when `copied_from` is set;
- "replays to move M" in the warning color when M < T;
- a **Replay** button, sending `OpenReplay(path)`.

A file that doesn't load, or a game that won't deal, is a muted row with its words and no button. The rows come from `past_game` per file, kept in a resource keyed by path, length and modified time. A visit to the start screen then checks only new or changed files.

**Screenshots:** `--replay FILE` (with `--screenshot`) opens that file's replay instead of a game. `--at N` (needs `--replay`) goes to move N. `--show-all`, `--tools`, `--log`, `--hide` and `--size` work as they do in play. The shot reads the file only.

- [ ] **Step 1: Write the failing tests.**
  - `date_words_reads_plainly`: a `LocalTime` for Sunday 6 Dec 2026, 05:07 gives "Sun 6 Dec 2026, 05:07".
  - `past_games_lists_each_game`: a temp dir with two games (one finished), one flagged copy and one unreadable file. The start screen's texts hold four rows in order, with the words above.
  - `replay_opens_from_past_games`: clicking a row's Replay button gives `replaying()` at move 0.
  - `a_changed_file_is_checked_again`: rewrite a game file with more moves. After leaving and coming back to the start screen, the row's move count follows.
- [ ] **Step 2: Run and see them fail.**
- [ ] **Step 3: Implement.**
- [ ] **Step 4: README.** Rewrite "Play the test board" for Past games, the replay bar, Play from here, flagging in a replay, and `copied_from`. Add `--replay` and `--at`.
- [ ] **Step 5: Run every app and play test and clippy:** all pass. Check that `optcg_core`, `optcg_cards`, `optcg_simfmt`, `optcg_conform` and `crates/py` are byte for byte as before (the lead's snapshot), and that `engine/` is under 10 GB.
- [ ] **Step 6: Screenshots for Zach** (1280×800, to the scratch folder, from the existing playtests read only):
  - the start screen;
  - a replay at a mid-game move;
  - a replay at Zach's search, with the window;
  - the same move, with the window hidden;
  - a bot search with Show everything on;
  - a short replay, from a scratch copy with one log line changed;
  - both panels open.
- [ ] **Step 7: Ledger line.** Ruling: R69 (Past games).
