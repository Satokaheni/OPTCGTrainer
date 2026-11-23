# Rust Engine E2 (Zach's test board) Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** A standalone Bevy window where Zach plays Rocks or Buggy against the random bot. Zach sees only their own view, with a show-everything switch for these test games. They click the engine's legal moves, read an event log and "why not" answers, and flag anything that looks wrong, so each problem can be fixed test-first.

**Architecture:** Two new crates.

| Crate | Folder | What it does |
|---|---|---|
| `optcg_play` | `crates/play` | No Bevy. Turns a `Game` into what the screen shows for one seat (`Board`, options, why-not lines, card text). Runs a test game: Zach's moves, the bot's moves, the log, flags, autosave and resume. Holds the tools for turning a flagged moment into a test. |
| `optcg_app` | `crates/app` | Binary `optcg-app`. A thin Bevy 0.20.1 layer that draws `optcg_play::Board` and sends clicks back as commands. It never touches `Game`. |

Training and every E1 crate stay Bevy-free.

**Tech stack:**
- Rust 1.99, edition 2024.
- Bevy `=0.20.1` with `default-features = false, features = ["ui", "system_font_discovery"]`.
- The workspace's serde, serde_json and clap.

**Spec:** `docs/superpowers/specs/2026-11-13-rust-engine-design.md` (approved by Zach 2026-11-14): goals 5, "The Bevy app", and milestone E2. E1 is closed. What exists is in `engine/README.md` and `docs/superpowers/plans/2026-11-14-rust-engine-e1-ledger.md`.

## Global Constraints

- **No git.** Never commit, never ask about merging. Where the skill says "commit", update the ledger `docs/superpowers/plans/2026-11-14-rust-engine-e2-ledger.md` (task, files, test counts, deviations). Task 1 creates it.
- **Paths:**
  - New code only in `engine/`. `python/`, `bridge/` and `runs/` don't change.
  - Never write to `~/Downloads/1.44a_Mac`, `~/Downloads/1.45a_Mac` or `~/Library/Application Support/com.Batsu.OPTCGSim`.
- **The sim isn't needed in E2.** If a step ever wants it, run `pgrep -f OPTCGSim` first. If it prints anything, stop and ask Zach.
- **Network:** crates.io only, without asking. List what was added in the ledger, so Zach can be told afterward: `cargo tree -p optcg_app --depth 1` and the number of packages Cargo.lock gained.
- **Bevy:**
  - Pinned `=0.20.1`, the latest stable release on 2026-11-14.
  - Its API changes every release, so read it from the local copy, not from memory: examples in `~/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/bevy-0.20.1/examples/`, migration notes in `bevy-0.20.1/_release-content/migration-guides/`. Each Bevy task names the examples to read.
  - Only `optcg_app` depends on Bevy.
- **Builds:**
  - Build and test `optcg_app` only with `--release`, so only one Bevy build sits on disk.
  - Run heavy builds with `nice -n 10`, because Zach may be training on this Mac.
- **Commands** (from `engine/`):
  - Bevy-free tests: `cargo test --workspace --exclude optcg_app -q`
  - App tests: `nice -n 10 cargo test --release -p optcg_app -q`
  - Lint: `cargo clippy --workspace --all-targets --exclude optcg_app -- -D warnings`, then `nice -n 10 cargo clippy --release -p optcg_app --all-targets -- -D warnings`
  - Replay check: the two `optcg_conform` commands in `engine/README.md`. Both must still exit 0 after any change to `optcg_core`.
- **Disk:** `engine/` stays under 10 GB (`du -sh engine`; 2.9 GB at the start). Check after the first Bevy build and at the end of every Bevy task.
- **Hidden cards:**
  - With show-everything off, nothing on screen may depend on a card Zach can't know: the bot's hand, either deck's order, face-down Life.
  - `optcg_play` is the only code that reads `Game`. The app gets `Board`, `OptionView`, log lines, why-not lines and `CardDetail`, nothing else.
  - The bot gets only its own `SeatView`, through `RandomBot::choose`.
- **Show-everything** is for test games only, and starts off.
- **Playtest files** hold the whole game (its seed). They live in `engine/playtests/` and must never go into `runs/` or any training data.
- **Look:**
  - Our own plain look. Cards are boxes with name, cost, power, counter and attached DON!!, with the official text on hover or select.
  - **Card pictures (Zach's decision, 2026-11-14).** Each card box shows the card's picture, copied from Zach's sim install into the local folder `engine/card-art/`. Copy only, and only by reading: never write to the sim folder. The pictures are never shipped, shared or put into training data. Without a picture, the box falls back to plain text.
  - The screen layout is our own; nothing else is copied from OPTCGSim.
  - Window title: `Rust engine – test board`.
- **Rules don't change in E2** except through Task 6's test-first fix loop. The only core additions are Task 1's three read-only calls.
- **Plain language** in docs, reports and messages to Zach. Zach uses they/them.

## Review Focus

Each has its test in the task named.

1. **A hidden card reaches the screen.** It could come through the tray, an option label, why-not text, a bot's choice in the log, or a uid, with show-everything off. Expected: nothing about the bot's hand, either deck's order or face-down Life changes what Zach sees. Tests: `screen_ignores_cards_zach_cant_know` (Task 1), `bot_choice_lines_only_with_show_all` (Task 2), `ui_tree_has_no_hidden_bot_cards` (Task 5).
2. **A click lands on the wrong decision.** A click on an option button arrives after the bot already moved, or a double-click sends it twice. Expected: a click made for an earlier decision is ignored, never applied to the new one. Tests: `stale_choice_is_ignored` (Task 2), `stale_click_command_is_ignored` (Task 4).
3. **Two identical cards.** Two copies of one Character on the field have options with the same label. Expected: each button acts on its own card, and selecting a card shows only that card's options. Test: `twin_cards_keep_their_own_options` (Task 1).
4. **The app is closed or crashes mid-game.** Expected: the game is saved after every move, and "Continue" resumes at the same decision, with the bot making the same choices it would have. Tests: `resume_continues_the_same_game` (Task 2), `continue_resumes_the_saved_game` (Task 4).
5. **The game ends on the bot's move, mid-effect, or by concession during a prompt.** Expected: no more moves are applied, the result shows, and the file is marked finished. Tests: `bot_stops_when_the_game_ends`, `concede_mid_prompt_finishes_the_file` (Task 2), `game_over_stops_the_driver` (Task 4).

## Order and parallel work

```
Task 1 → Task 2 → Task 3 ─┐
                └→ Task 4 → Task 5 → Task 6
```

Tasks 3 and 4 touch different crates and can run at the same time. Give Task 3 its own build folder, `CARGO_TARGET_DIR=target-lane-3`, and delete that folder when it's done.

---

### Task 1: What the screen shows

**Files:**
- Modify: `engine/crates/core/src/state.rs` (`db()`), `engine/crates/core/src/effects/mod.rs` (`shown_to`, `resolving_for`)
- Test: `engine/crates/core/tests/screen_reads.rs`
- Create: `engine/crates/play/{Cargo.toml,src/lib.rs,src/options.rs,src/board.rs,src/whynot.rs,src/detail.rs}`
- Modify: `engine/Cargo.toml` (add member `crates/play` and workspace dep `optcg_play = { path = "crates/play" }`)
- Test: `engine/crates/play/tests/{options.rs,board.rs,why_not.rs,hidden.rs}`
- Create: `docs/superpowers/plans/2026-11-14-rust-engine-e2-ledger.md`

**Interfaces:**
- **Consumes** from `optcg_core`:
  - `Game::{view, decision, why_not_for, card, zone, attacker, defender, power, cost, hand_counter, outcome, seat_copy}`
  - `SeatView`, `CardView`, `Action`, `Phase`, `effects::ORDER_BASE`
  - `bot::{RandomBot, play_out}`, `rng::Rng`, `testing::{Scenario, uid}` (tests)
- **Consumes** from `optcg_cards`: `CardDb`, `CardIdx`, `CardKind`, `CardDef.text`.
- **Produces** in `optcg_core`:
  - `Game::db(&self) -> &Arc<CardDb>`
  - `Game::shown_to(&self, seat: Seat) -> Vec<Uid>`: the active effect's look list (the cards still to arrange while an arrangement waits), in look order, keeping only cards whose identity `seat` knows. Empty when no effect is looking.
  - `Game::resolving_for(&self, seat: Seat) -> Option<Uid>`: the active effect's source card, when `seat` knows its identity.
- **Produces** in `optcg_play` (all types `Clone, Debug, PartialEq`):

```rust
// options.rs
pub struct OptionView { pub index: usize, pub label: String, pub card: Option<Uid> }
/// The card an action names: Deploy, Activate.card, Attack, AttachDon, and Pick below ORDER_BASE.
pub fn option_card(a: &Action) -> Option<Uid>;
/// The decision's options in engine order. Empty unless `me` decides and the game isn't over.
pub fn my_options(game: &Game, me: Seat) -> Vec<OptionView>;

// board.rs
pub struct CardBox {
    pub uid: Option<Uid>, pub card: CardIdx, pub name: String, pub kind: CardKind,
    pub cost: i8, pub power: i32, pub counter: i32, pub don: u8,
    pub rested: bool, pub sick: bool, pub silenced: bool, pub actionable: bool,
}
pub struct SideBoard {
    pub leader: CardBox, pub characters: Vec<CardBox>, pub stage: Vec<CardBox>,
    pub hand: Vec<CardBox>, pub hand_count: u8,
    pub life_count: u8, pub life_face_up: Vec<CardBox>,
    pub deck_count: u8, pub trash: Vec<CardBox>,
    pub don_active: u8, pub don_rested: u8, pub don_deck: u8,
}
pub struct Battle { pub attacker: Uid, pub defender: Option<Uid>, pub text: String }
pub struct Tray { pub title: String, pub cards: Vec<CardBox> }
pub struct Hidden { pub my_deck: Vec<CardBox>, pub my_life: Vec<CardBox>, pub opp_deck: Vec<CardBox>, pub opp_life: Vec<CardBox> } // top first
pub struct Board {
    pub turn: u32, pub my_turn: bool, pub phase: Phase, pub my_decision: bool, pub status: String,
    pub me: SideBoard, pub opp: SideBoard,
    pub battle: Option<Battle>, pub tray: Option<Tray>, pub resolving: Option<CardBox>,
    pub hidden: Option<Hidden>,
}
pub fn build_board(game: &Game, me: Seat, show_all: bool) -> Board;

// whynot.rs
pub fn why_not_lines(game: &Game, me: Seat, uid: Uid) -> Vec<String>;

// detail.rs
pub struct CardDetail {
    pub id: String, pub name: String, pub kind: String, pub cost: i8, pub power: i32, pub counter: i32,
    pub colors: Vec<String>, pub types: Vec<String>, pub effect: String, pub trigger: String,
}
pub fn card_detail(db: &CardDb, card: CardIdx) -> CardDetail;
```

**How `build_board` decides** (my calls):
- **What it reads.** With `show_all` off it reads only:
  - `game.view(me)` and `my_options`
  - `shown_to(me)` and `resolving_for(me)`
  - `attacker()` and `defender()`, because an attack is declared openly
  - `game.card(uid)`, `power`, `cost` and `hand_counter`, for uids the view shows or my options name
- **Sides.** `me` and `opp` come from `view.me` and `view.opp`.
  - `me.hand` is `view.my_hand`, with uids.
  - `opp.hand` has one box per card counted in `view.opp_known_hand`, with `uid: None`. With `show_all`, it has every card in the bot's hand, with uids.
- **Numbers.** Field and hand boxes take power and cost from `CardView`. `counter` is `hand_counter(uid)` for my hand and the printed counter elsewhere.
- **Highlights.** `actionable` is true when some `OptionView.card` is that box's uid.
- **The tray** holds the first of these that isn't empty, else `None`:
  1. the Life card being checked (`view.trigger`), titled `"Life card: use its [Trigger]?"`
  2. `shown_to(me)`, titled `"Cards you're looking at"`
  3. cards my options name that no other box on the board shows (a trash card, for example), titled `"Cards to choose from"`
- **The battle line.** `Some` while `attacker()` is `Some`. The text is `"<attacker> (<power>) is attacking <defender> (<power>)"`, or `"<attacker> is choosing a target"` with no defender yet. It ends with `" · counters +<n>"` when `view.counter_amount > 0`.
- **The status line** is `"Turn {n} · {Your turn | The bot's turn} · {phase} · {You decide | The bot decides | Game over}"`. The phase words:

  | Phase | Words |
  |---|---|
  | Mulligan | Keep or redraw |
  | Main | Main phase |
  | AttackTarget | Choosing an attack target |
  | BeforeBlocker | Before blocks |
  | Blocker | Block step |
  | Counter | Counter step |
  | LifeTrigger | Life [Trigger] check |
  | DeploySwap | Field is full: trash a Character |
  | EndTurnEqualDon | End of turn |
  | GameOver | Game over |

- **Hidden cards.** `hidden` is `Some` only with `show_all`.

**How `why_not_lines` decides** (my calls):
- **Which actions to ask about.** It asks `why_not_for(me, a)` for each candidate action below that isn't an option now.

  | Where the card is | Candidates |
  |---|---|
  | My hand, Character or Stage | `Deploy(uid)` |
  | My hand, Event | `Activate { card: uid, choice: i }` for each `i` in `0..def.actions.len()` |
  | My Leader or Characters | `Attack(uid)`, `AttachDon(uid)`, `Activate { card: uid, choice: i }` for each `i` |
  | My Stage | `Activate { card: uid, choice: i }` for each `i` |
  | Any card on the board, when the decision offers some `Pick` | `Pick(uid)` |

- **What it drops:** the answers whose rule is `"wrong_phase"` or `"no_ability"`, and repeated texts.
- **The lines.** Each line is `"<verb>: <text>"`. The verbs are `Play`, `Use`, `Attack`, `Give DON!!` and `Choose`.
- **Special cases:**
  - When it isn't Zach's decision, the lines are only `["It is not your turn to decide."]`.
  - When nothing is left and the card has no option, the line is `"Nothing to do with <name> right now."`.
  - A uid that isn't on Zach's board gets no lines.

- [ ] **Step 1: Write failing core tests** in `crates/core/tests/screen_reads.rs`. Reuse the Scenario of `card_op09_056_looks_4_takes_one_then_orders_the_rest_to_the_bottom` in `crates/core/tests/cards_buggy.rs`.
  - `shown_to_lists_the_look_for_the_looker_only`:
    - Once the look starts, `shown_to(looker)` equals the 4 former top-deck uids, in order.
    - `shown_to(looker.other())` is empty.
    - After the last placement it is empty.
  - `resolving_for_names_the_source_once_known`:
    - During that effect, `resolving_for(looker)` and `resolving_for(other)` are both `Some(op09_056 uid)`, since it was played face up.
    - Before the play it is `None`.
- [ ] **Step 2: Write failing `optcg_play` tests.** Add `optcg_core` and `optcg_cards` with `features = ["testing"]` to `[dev-dependencies]`.
  - `options.rs`:
    - `my_options_mirror_the_decision`: at a fresh `rocks` vs `buggy_user` game's first mulligan, the first player's labels are `["Keep this hand", "Redraw 5 cards (once)"]`, both with `card: None`, and the other seat's options are empty.
    - `option_card_names_the_card`: `Deploy(10)`, `Attack(1)`, `AttachDon(20)`, `Activate { card: 30, choice: 0 }` and `Pick(-40)` give their uid. `Pick(ORDER_BASE + 1)`, `EndTurn` and every `Button` give `None`.
    - `twin_cards_keep_their_own_options` (Review Focus 3):
      - Set up a Scenario with two `OP08-051` on my field and 1 active DON!!.
      - The two `AttachDon` options have equal labels and different `card` uids.
      - Each matches a Character box with `actionable == true`.
  - `board.rs`:
    - `fresh_game_board`: at the first mulligan:
      - each `hand_count` is 5, each `deck_count` 45 and each `life_count` 0
      - each `don_deck` is 10
      - `status` contains `"Keep or redraw"`
      - `hidden` is `None`
    - `battle_banner_names_both_cards`: in a Scenario at the Counter step after an attack on the Leader, `battle.text` contains both names.
    - `tray_shows_the_look`: in the OP09-056 Scenario, the tray title is `"Cards you're looking at"` with 4 cards.
    - `show_all_lists_every_hidden_card`:
      - `hidden.opp_deck` names equal the names of `game.zone(bot, Deck)`, in order. The same holds for both Life lists and `my_deck`.
      - `opp.hand.len()` equals the bot's hand size.
    - `card_detail_has_official_text`: `card_detail(db, idx("OP09-042")).effect` starts with `"[Activate: Main] You may rest 5"`.
  - `why_not.rs`:
    - `why_not_sick_character`: a Character played this turn gives a line containing `"was played this turn"`.
    - `why_not_first_turn_attack`: my Leader on turn 1 gives a line containing `"Neither player can battle on their first turn."`
    - `why_not_too_expensive`: a hand Character that costs more than my active DON!! gives a line containing `"costs"`.
    - `why_not_bot_deciding`: the lines are `["It is not your turn to decide."]`.
    - `why_not_skips_what_is_offered`: a card whose only candidate is an option now has no lines.
  - `hidden.rs` (Review Focus 1):
    - Play 30 seeded `RandomBot` games of `rocks` vs `buggy_user` through `play_out`. Alternate the seats and the first player.
    - Check at every decision, with `me` as each seat in turn.
    - Take each copy's seed from `Rng::new(0x5EA7_C0B1)`, never from the game's seed (README rule).
    - `screen_ignores_cards_zach_cant_know` compares `g` with `c = g.seat_copy(me, seed)`:
      - `build_board(g, me, false) == build_board(c, me, false)`
      - `my_options(g, me) == my_options(c, me)`
      - `why_not_lines` is equal for every uid on that board
    - `the_check_has_power`: across those games, `build_board(.., true)` differs between `g` and `c` at least once.
    - `tray_cards_are_known_to_me`: every tray box with a uid is identity-known to `me` or is in an open zone.
- [ ] **Step 3: Run** `cargo test -p optcg_core --test screen_reads -q` and `cargo test -p optcg_play -q`. Expected: compile failures.
- [ ] **Step 4: Implement** the three core calls and the four `optcg_play` files. `optcg_play` depends on `optcg_core`, `optcg_cards`, `serde` and `serde_json`, and must not depend on Bevy.
- [ ] **Step 5: Run** `cargo test --workspace --exclude optcg_app -q`, the lint command, and both replay commands. Expected: all pass, and both replays exit 0 with E1's counts (974 + 26, and 24/24).
- [ ] **Step 6: Ledger.** Create the ledger with this task's entry.

### Task 2: The test-game session

**Files:**
- Create: `engine/crates/play/src/{decks.rs,log.rs,playtest.rs,session.rs}`
- Test: `engine/crates/play/tests/{decks.rs,session.rs,playtest.rs}`

**Interfaces:**
- **Consumes:**
  - Task 1
  - `optcg_core::{Game, bot::{RandomBot, first_player}, save::{SavedGame, ReplayError}, Event::describe, Illegal}`
  - `optcg_cards::{parse_deck, check_deck, CardDb, DeckError, Unsupported}`
- **Produces** in `optcg_play`:

```rust
pub struct DeckFile { pub name: String, pub text: String }
pub struct DeckChoice { pub file: DeckFile, pub refusal: Option<String> }
pub fn deck_choices(decks_dir: &Path, db: &CardDb) -> Vec<DeckChoice>; // every *.txt, sorted by name

pub enum First { Me, Bot, CoinFlip }
pub struct GameSetup { pub mine: DeckFile, pub bots: DeckFile, pub me: Seat, pub first: First, pub seed: u64 }

pub enum LogKind { Event, MyChoice, BotChoice, Flag, Result }
pub struct LogLine { pub text: String, pub kind: LogKind }
pub fn visible_log(log: &[LogLine], show_all: bool) -> Vec<&LogLine>; // drops BotChoice unless show_all

pub enum Waiting { Me, Bot, Over(String) }

// serde JSON
pub struct Flag { pub decision: usize, pub turn: u32, pub note: String }
pub struct Playtest {
    pub format: u32, // 1
    pub saved: SavedGame, pub me: Seat, pub deck_names: [String; 2], // [mine, bot's]
    pub started_unix: u64, pub flags: Vec<Flag>, pub log: Vec<String>, pub result: Option<String>,
}
impl Playtest {
    pub fn load(path: &Path) -> Result<Playtest, PlaytestError>;
    pub fn file_name(&self) -> String; // "{started_unix}-{mine}-vs-{bots}.json"
}
pub fn latest_unfinished(dir: &Path) -> Option<PathBuf>; // newest file with result == None

pub struct Session { /* db, game, me, bot, playtest, log */ }
impl Session {
    pub fn start(db: Arc<CardDb>, setup: &GameSetup, started_unix: u64) -> Result<Session, StartError>;
    pub fn resume(db: Arc<CardDb>, playtest: Playtest) -> Result<Session, ResumeError>;
    pub fn me(&self) -> Seat;
    pub fn serial(&self) -> u64; // moves applied so far, == saved.choices.len()
    pub fn waiting(&self) -> Waiting;
    pub fn options(&self) -> Vec<OptionView>;
    pub fn only_choice(&self) -> bool; // Zach decides and has exactly one option (ruling R9: never the bot's count)
    pub fn choose(&mut self, serial: u64, index: usize) -> Result<(), ChooseError>;
    pub fn choose_only(&mut self) -> bool; // plays my move when it is my only option
    pub fn bot_move(&mut self) -> bool;    // plays one bot move when the bot decides
    pub fn board(&self, show_all: bool) -> Board;
    pub fn why_not(&self, uid: Uid) -> Vec<String>;
    pub fn detail(&self, card: CardIdx) -> CardDetail;
    pub fn log(&self) -> &[LogLine];
    pub fn flag(&mut self, note: &str) -> usize; // returns the flag's number, from 1
    pub fn concede(&mut self);
    pub fn playtest(&self) -> &Playtest;
    pub fn save(&self, dir: &Path) -> std::io::Result<PathBuf>; // writes dir/file_name()
    #[cfg(feature = "testing")] pub fn game(&self) -> &Game;
}
pub enum ChooseError { NotMyDecision, Stale { now: u64, got: u64 }, NoSuchOption(usize), Illegal(Illegal) }
pub enum StartError { Deck { name: String, error: DeckError }, Unsupported { name: String, refused: Unsupported } }
pub enum ResumeError { Replay(ReplayError), BotDisagrees { step: usize } }
pub enum PlaytestError { Io(std::io::Error), Json(serde_json::Error) }
```

**How the session decides** (my calls):
- **The game.**
  - The bot is `RandomBot::pair(seed)[me.other().index()]`.
  - `First::CoinFlip` becomes `bot::first_player(seed)`.
  - `saved.decks[me.index()]` is `mine.text`, and the other entry is `bots.text`.
- **The log.**
  - My move adds `MyChoice` `"You: <label>"`. A bot move adds `BotChoice` `"Bot: <label>"`. Each comes before the move's event lines.
  - The event lines are one per `Event`, from `describe(&game, me)` after the move, skipping `PhaseChanged`. The status line shows the phase instead.
  - `choose_only` adds `" (only choice)"` to its `MyChoice` line.
  - The end of the game adds a `Result` line and sets `playtest.result`. The text is `"You won: …"`, `"You lost: …"` or `"Draw: …"`, with the reason from `Outcome`.
  - `playtest.log` keeps every line's text.
- **Choosing.** `choose` checks in this order:
  1. `Waiting::Me`, else `NotMyDecision`
  2. `serial == self.serial()`, else `Stale` (Review Focus 2)
  3. that the index is in range, else `NoSuchOption`

  Any error leaves everything unchanged.
- **Resuming.**
  1. Call `playtest.saved.replay(db)` first, for its version and choice checks.
  2. Replay from the deal with logging, calling `bot.choose` at each bot decision. It must pick the recorded index, else `BotDisagrees`, so that the bot's random stream carries on exactly.
  3. Keep the flags.
- **Deck refusals.** A refused deck's text is `"{n} of {m} different cards can't be played yet"`. `n` is `Unsupported.cards.len()`. `m` counts the deck's distinct card ids, including the leader. A deck file that doesn't parse gets the `DeckError` text.

- [ ] **Step 1: Write failing tests.** For temporary folders, use a fresh folder under `std::env::temp_dir()`, named by process id and nanoseconds.
  - `decks.rs`:
    - `deck_choices_offer_rocks_and_buggy_and_refuse_the_others`: `rocks` and `buggy_user` have `refusal == None`. `luffy_rg`'s refusal starts with `"16 of 17"`. `robin_gy` is refused.
  - `session.rs`. Every game uses `rocks` vs `buggy_user` with a fixed seed. A test-side `Rng` picks Zach's moves.
    - `a_whole_game_plays_out`:
      - Seed 11, me P0, `First::Me`.
      - The game ends within 1,500 moves, with `Waiting::Over(_)` and `playtest.result.is_some()`.
      - The last log line is a `Result` line.
    - `stale_choice_is_ignored` (Review Focus 2):
      - At my decision, `choose(serial() + 1, 0)` and `choose(serial().wrapping_sub(1), 0)` both return `Stale`.
      - `serial()` and `board(true)` are unchanged.
    - `choose_refuses_when_the_bot_decides`: it returns `NotMyDecision`.
    - `bot_choice_lines_only_with_show_all` (Review Focus 1): after a bot move, the log has a `BotChoice` line, `visible_log(log, false)` has none, and `visible_log(log, true)` has it.
    - `bot_stops_when_the_game_ends` (Review Focus 5): after the game ends, `bot_move()` is false, `choose` returns `NotMyDecision`, and `serial()` stays put.
    - `concede_mid_prompt_finishes_the_file` (Review Focus 5):
      - Play until I decide in the Counter step, or while an effect waits on me.
      - After `concede()`, `waiting()` is `Over` with text starting `"You lost"`, `result` is `Some`, and `bot_move()` is false.
    - `coin_flip_matches_first_player`: `First::CoinFlip` with seed 7 starts with `bot::first_player(7)` deciding.
    - `flag_records_the_decision`:
      - `flag("x")` at `serial() == n` returns 1 and stores `Flag { decision: n, note: "x", .. }`.
      - The next flag returns 2.
      - The log has a `Flag` line `"Flag 1 saved at move n."`
    - `my_only_choice_plays_itself`: at a decision of mine with exactly one option, `choose_only()` is true and the last `MyChoice` line ends with `"(only choice)"`.
  - `playtest.rs`:
    - `resume_continues_the_same_game` (Review Focus 4):
      1. Play 80 moves, then `save` and `Playtest::load` the file.
      2. `resume` it, and check that `board(true)` and `serial()` are equal.
      3. Drive both sessions with equal `Rng` streams for 200 more moves.
      4. Their `board(true)` and log texts are equal after every move.
    - `resume_refuses_a_changed_bot`: change one recorded bot choice to a different valid index, and `resume` returns `BotDisagrees`.
    - `latest_unfinished_skips_finished_games`.
    - `playtest_json_round_trips`.
- [ ] **Step 2: Run** `cargo test -p optcg_play -q`. Expected: compile failures.
- [ ] **Step 3: Implement** the four files. `Session` delegates `options`, `board`, `why_not` and `detail` to Task 1's functions.
- [ ] **Step 4: Run** `cargo test --workspace --exclude optcg_app -q` and the lint command. Expected: all pass.
- [ ] **Step 5: Ledger.**

### Task 3: Turning a flagged moment into a test

**Files:**
- Create: `engine/crates/play/src/cases.rs`, `engine/crates/cli/src/playtest.rs`, `engine/playtests/cases/README.md`
- Modify: `engine/crates/cli/src/main.rs` (subcommand), `engine/crates/cli/Cargo.toml` (`optcg_play`)
- Test: `engine/crates/play/tests/cases.rs`, `engine/crates/cli/tests/cli.rs`

**Interfaces:**
- **Consumes:** Task 2's `Playtest` and `Session`.
- **Produces:**

```rust
// optcg_play::cases (serde JSON; labels match exactly)
pub enum Expect {
    Offered(String),
    NotOffered(String),
    AfterChoosing { label: String, log_has: String },
}
pub struct PlaytestCase { pub about: String, pub playtest: Playtest, pub at: usize, pub expect: Vec<Expect> }
/// Replays `playtest` to move `at`, then checks each expectation against that decision's labels,
/// whoever decides. AfterChoosing plays the labelled option and looks for `log_has` in that move's
/// log lines. Err names the first failure: a step that no longer replays, or the expectation and
/// the labels actually offered.
pub fn check_case(db: Arc<CardDb>, case: &PlaytestCase) -> Result<(), String>;
pub fn load_cases(dir: &Path) -> Vec<(PathBuf, Result<PlaytestCase, String>)>;
```

- **Produces** these `optcg` subcommands:
  - `optcg playtest --file F [--at N]` prints:
    - the decks, the seats, the result and every flag
    - for move N (by default, each flag's move, or the last move when there are no flags):
      - the turn, phase and actor
      - the numbered options with their labels
      - both seats' full zones, marked `everything (debug)`
      - the last 30 log lines up to that move
  - `optcg playtest --check-cases [DIR]` runs `check_case` on every case in `DIR` (default `engine/playtests/cases/`). It exits 1 if any case fails.

- [ ] **Step 1: Write failing tests.**
  - `cases.rs`:
    - `a_case_checks_offered_labels`: a case at a seeded game's first mulligan:
      - `Offered("Keep this hand")` passes.
      - `NotOffered("Keep this hand")` fails, with a message containing `Keep this hand`.
    - `a_case_that_no_longer_replays_fails`: an out-of-range choice in the prefix gives an `Err` naming its step.
    - `after_choosing_reads_the_moves_log`: at the mulligan, `AfterChoosing { label: "Keep this hand", log_has: "kept their opening hand" }` passes.
    - `every_saved_case_passes`: `load_cases(<repo>/engine/playtests/cases)` is all `Ok`, and each case passes `check_case`. An empty folder passes.
  - `cli.rs`:
    - `cli_playtest_prints_the_flagged_move`: write a playtest with one flag at move 3, then run `optcg playtest --file <it>`. Stdout contains `Flag 1` and the labels of move 3's options.
- [ ] **Step 2: Run** `cargo test -p optcg_play --test cases -q` and `cargo test -p optcg --test cli -q`. Expected: failures.
- [ ] **Step 3: Implement.** `engine/playtests/cases/README.md` says in a few plain lines what a case is and how Task 6 makes one.
- [ ] **Step 4: Run** `cargo test --workspace --exclude optcg_app -q` and the lint command. Expected: all pass.
- [ ] **Step 5: Ledger.** Delete `target-lane-3`.

### Task 4: The app's frame, start screen and game loop (Bevy)

**Files:**
- Create: `engine/crates/app/{Cargo.toml,src/lib.rs,src/main.rs,src/commands.rs,src/driver.rs,src/start.rs,src/style.rs}`
- Modify: `engine/Cargo.toml` (add member `crates/app`)
- Test: `engine/crates/app/tests/logic.rs`

**Read first** in `bevy-0.20.1/examples/`:
- `ui/widgets/button.rs` and `ui/widgets/standard_widgets_observers.rs`: `Button`, `Activate`, `observe`, `Hovered`
- `window/low_power.rs`: `WinitSettings`, `UpdateMode`
- `ui/text/system_fonts.rs`: `FontSource::Family`
- `app/headless.rs`: `MinimalPlugins`

**Interfaces:**
- **Consumes:** Task 2's API.
- **Produces** in `optcg_app` (lib `optcg_app`, bin `optcg-app`):

```rust
pub struct AppConfig { pub root: PathBuf, pub resume: Option<PathBuf>, pub seed: Option<u64>, pub shot: Option<ShotSpec> }
pub struct ShotSpec { pub path: PathBuf, pub moves: u32, pub show_all: bool, pub detail: Option<String> } // used by Task 5
#[derive(States, Default, Clone, Copy, PartialEq, Eq, Hash, Debug)] pub enum Screen { #[default] Start, Playing }
pub enum BotSpeed { Step, Slow, Normal, Fast } // waits 1500 / 600 / 150 ms; Step waits for NextBotMove
#[derive(Resource)] pub struct Library { pub db: Arc<CardDb>, pub decks: Vec<DeckChoice>, pub playtests_dir: PathBuf }
#[derive(Resource)] pub struct Play {
    pub session: Session, pub setup: GameSetup, pub show_all: bool, pub play_only_choices: bool,
    pub speed: BotSpeed, pub selected: Option<Uid>, pub hovered: Option<CardIdx>,
    pub flag_open: bool, pub dirty: bool,
}
#[derive(Message, Clone)] pub enum UiCommand {
    Start(GameSetup), Continue(PathBuf), Choose { serial: u64, index: usize },
    Select(Uid), Hover(Option<CardIdx>), ToggleShowAll, TogglePlayOnlyChoices, CycleSpeed,
    NextBotMove, OpenFlag, SaveFlag(String), CloseFlag, Concede, Rematch, BackToStart,
}
pub struct LogicPlugin; // commands, bot driver, autosave. No window, so tests can use it headless.
pub fn run(config: AppConfig) -> AppExit; // DefaultPlugins + LogicPlugin + Task 5's UiPlugin
```

**How the app decides** (my calls):
- **Commands.** `apply_commands` handles every `UiCommand`.
  - After a change, it sets `dirty = true`.
  - After every applied move, flag or concession, it saves the session to `playtests_dir`.
  - `Choose` with an old serial changes nothing (Review Focus 2).
- **The bot driver.** `drive_bot` runs while the bot decides.
  - Every bot decision waits the same delay, including one with a single option (ruling R9). The bot's option count depends on its hidden cards, so playing its forced moves faster would tell Zach what it holds.
  - Otherwise it waits the speed's delay, then calls `bot_move()`.
  - `Step` waits for `NextBotMove`.
- **Zach's only-choice moves.** When I decide, `play_only_choices` is on and `only_choice()` is true, `choose_only()` runs after 300 ms.
- **Seeds.** `AppConfig.seed` is used once. After that, each new game takes its seed from the clock's nanoseconds.
- **New games.**
  - `Rematch` keeps `Play.setup` with a new seed.
  - After `Continue`, `Play.setup` is rebuilt from the playtest: both decks' names and text, Zach's seat, who went first (`First::Me` or `First::Bot`) and the seed.
  - `BackToStart` returns to `Screen::Start`.
- **The start screen** (`start.rs`):
  - Two deck lists. A refused deck is shown greyed with its refusal and can't be picked.
  - Your seat: `Player 1` or `Player 2`.
  - Who goes first: `You`, `The bot` or `Coin flip`.
  - The seed, with a `New seed` button.
  - `Start`.
  - `Continue unfinished game (<file name>)`, when `latest_unfinished` finds one. A resume that fails shows its reason on the start screen, for example: "This game can't continue: the engine changed since it was saved."
  - Defaults: my deck `rocks`, the bot's `buggy_user`, `Player 1`, `Coin flip`.
- **The window:**
  - It opens at 1600×1000, is resizable, and can't go below 1280×800.
  - `WinitSettings { focused_mode: UpdateMode::reactive(50 ms), unfocused_mode: UpdateMode::reactive_low_power(250 ms) }`, so it idles while Zach trains.
- **Text** uses system fonts from the family list `Helvetica Neue, Helvetica, Arial`, because card text has `−` and `•`. Colors and sizes live in `style.rs`.
- **Command-line flags** (`main.rs`, clap): `--root`, `--resume FILE`, `--seed N`, and Task 5's `--screenshot`.

- [ ] **Step 1: Write the crate manifest.** Use `bevy = { version = "=0.20.1", default-features = false, features = ["ui", "system_font_discovery"] }`, plus `optcg_play`, `optcg_cards`, `optcg_core` and `clap`. Then run `nice -n 10 cargo build --release -p optcg_app` on a stub `main`. Expected: it builds.
- [ ] **Step 2: Check the cost.** Run `du -sh engine`. Expected: under 10 GB. Record the size, the build time and the crates added in the ledger.
- [ ] **Step 3: Write failing headless tests** in `tests/logic.rs`:
  - The app has `MinimalPlugins`, `StatesPlugin` and `LogicPlugin`.
  - Insert a `Library` built from the repo, with a fresh temp `playtests_dir`.
  - Use `TimeUpdateStrategy::ManualDuration(100 ms)`.
  - Tests:
    - `start_command_begins_a_game`: after `Start(setup seed 5)` and one update:
      - the screen is `Playing` and `Play` exists
      - one playtest file is in `playtests_dir`
    - `bot_waits_for_its_delay`: with `First::Bot` at `Normal`:
      - `serial()` is 0 after 3 updates (300 ms)
      - it is at least 1 after 8 updates
    - `step_speed_waits_for_next_bot_move`: at `Step`, `serial()` stays 0 for 20 updates and moves after `NextBotMove`.
    - `stale_click_command_is_ignored` (Review Focus 2): `Choose { serial: old, index: 0 }` leaves `serial()` unchanged.
    - `continue_resumes_the_saved_game` (Review Focus 4):
      - Play 30 moves through commands at `Fast`.
      - In a fresh app, `Continue(file)` gives an equal `board(true)` and `serial()`.
    - `game_over_stops_the_driver` (Review Focus 5):
      - Drive to the end at `Fast`, with my moves sent as `Choose` commands.
      - 10 more updates don't change `serial()`.
      - The file's `result` is `Some`.
- [ ] **Step 4: Run** `nice -n 10 cargo test --release -p optcg_app -q`. Expected: failures.
- [ ] **Step 5: Implement** the files.
- [ ] **Step 6: Run** the app tests, both lint commands and `du -sh engine`. Expected: pass, and under 10 GB.
- [ ] **Step 7: Ledger.**

### Task 5: The board window

**Files:**
- Create: `engine/crates/app/src/{board_ui.rs,panel.rs,topbar.rs,flag.rs,shot.rs,art.rs}`
- Modify: `engine/crates/app/src/lib.rs`, `engine/crates/app/src/main.rs`
- Modify: `engine/crates/app/Cargo.toml` (Bevy feature `jpeg`), `engine/crates/play/src/{log.rs,session.rs}` (the simple log, R14)
- Test: `engine/crates/app/tests/{ui_tree.rs,art.rs}`

**Read first** in `bevy-0.20.1/examples/`:
- `ui/scroll_and_overflow/scroll.rs`
- `ui/text/text_input.rs` (`TextInput`, `EditableText`)
- `window/screenshot.rs` (`Screenshot::primary_window`, `save_to_disk`)
- `ui/styling/borders.rs`
- `ui/layout/z_index.rs`

**Interfaces:**
- **Consumes:** Task 1's `Board` and `CardBox`, and Task 4's `Play`, `UiCommand` and `ShotSpec`.
- **Produces:**
- Ruling R10: Task 4 left a start-screen plugin in `start.rs` and a `run()` without the board. Add `UiPlugin` to `run()`. Screenshot mode also takes `--start-screen`, which shows the start screen instead of starting a game.

```rust
pub struct UiPlugin; // draws the start screen and the board; needs a window
#[derive(Component)] pub struct BoardRoot;
#[derive(Component)] pub struct CardNode { pub uid: Option<Uid>, pub card: CardIdx }
#[derive(Component)] pub struct OptionButton { pub serial: u64, pub index: usize }
/// Despawns the old board and spawns the whole tree from `board` (my call: about 100 nodes,
/// rebuilt only when `Play.dirty`).
pub fn rebuild_board(mut commands: Commands, play: ResMut<Play>, roots: Query<Entity, With<BoardRoot>>);
```


**Card pictures** (Zach's decision, 2026-11-14; ruling R12; my calls on the details):
- **Where they come from.**
  - The sim keeps them at `<sim>/StreamingAssets/Cards/<set>/<card id>.jpg`, or `.png` for some cards (OP08-051 and OP06-058, for example). Every card also has `<card id>_small.jpg`. `<set>` is the part of the id before the first `-` (`OP09`, `ST33`, `P`).
  - `CardBacks/CardBackRegular.png` and `Cards/Don/Don.png` sit beside them.
  - The default `<sim>` is `~/Downloads/1.45a_Mac/OPTCGSim.app/Contents/Resources/Data`. `--art-from DIR` overrides it.
  - The sim folder is protected: only read from it, never write.
- **The copy.** `art.rs` has `pub fn sync_art(from: &Path, to: &Path, ids: &[String]) -> ArtReport { copied, present, missing }`.
  - It copies the full picture and the `_small.jpg` of each id, plus the card back and Don.png, into `engine/card-art/`, keeping the same `<set>/` layout.
  - It copies only files that aren't there yet.
  - The app runs it once at start-up, for every card in the decks `deck_choices` offers as playable, and logs the report.
  - A missing source folder is not an error: everything stays text-only.
- **The card boxes.**
  - The `_small.jpg` fills the box.
  - On top of it, small chips show the current power, `DON!! ×N` when above 0, `Counter +N` for hand cards, and the tags: `just played`, `no effects`, and `Leader` for the Leader.
  - A rested Leader or Character is turned 90° (see `ui/ui_transform.rs`), in a square slot as wide as a card is tall, so nothing overlaps. That replaces the dimming and the `rested` tag.
  - A missing picture falls back to the plain text box described below.
- **The bot's hand** is drawn as card backs, one per card it holds. A card back is a `CardBack` node with no uid and no card, never a `CardNode`.
- **The Card panel** shows the full picture above the official text.
- **DON!!** counts get a small Don.png icon.
- **Bevy:** add the `jpeg` feature (`png` is already on through `ui`). Load the pictures by path from `engine/card-art/`. Find in the 0.20.1 examples or the `bevy_asset` source how to load files from outside the assets folder; `ui/images/image_node.rs` shows `ImageNode`.

**The simple log** (Zach, 2026-11-14: "can we add the ability for it to be simplified? Like just simple things like did the user mulligan and what they chose from a search"; ruling R14; my calls on the details):
- **In `optcg_play`.**
  - `LogLine` gets `pub key: bool`: whether the line stays in the simple log.
  - Add `pub fn simple_log<'a>(lines: Vec<&'a LogLine>) -> Vec<&'a LogLine>`, which keeps the key lines. The screen shows `simple_log(visible_log(log, show_all))` in Simple mode, and `visible_log(log, show_all)` in Full mode.
  - `visible_log`'s signature doesn't change.
- **Key lines:**
  - each "Turn N began" line
  - mulligans (kept or redrew)
  - cards played
  - cards revealed
  - cards moved by effects (a search adding a card to the hand, a trash from the hand, a card put on the bottom)
  - attacks, blocks, counters, the power comparison, K.O.s and damage
  - "X's effect began"
  - the game's end, results and flags
- **Left out of Simple:**
  - draws
  - every DON!! line (added, given, rested, returned)
  - refresh, rests and "the battle ended"
  - "X's effect ended"
  - "You: …" and "Bot: …" choice lines

  If a play also writes a separate "moved from the hand" line for the same card, leave that line out too, so each play shows once.
- **The switch.** The top bar gets `Log: Simple | Full`, starting at **Simple**. Changing it never loses lines.
  - Add `UiCommand::ToggleLogDetail` and `Play.simple_log: bool`.
  - Resume recomputes `key` from the replayed lines.
- **Tests,** in `crates/play/tests/session.rs`:
  - `simple_log_keeps_mulligans_searches_and_battles`: in a whole seeded game, `simple_log(visible_log(log, false))`:
    - has both mulligan lines
    - has every "revealed" line
    - has at least one attack line
    - has no "drew", no "DON!!" and no "effect ended" lines
    - is shorter than the full log
  - `the_simple_switch_keeps_every_line`: switching back to Full gives the same lines as before.

**What the window shows** (my calls; the builder may adjust sizes):
- **The layout.** A top bar runs across. Below it, the board takes the left 72% and a side panel the right 28%. The board rows, from the top:
  1. the bot's hand: its known boxes and "N cards"
  2. the bot's strip: Stage, Life (count and face-up boxes), DON!! (`active / rested / deck`), Deck N, Trash N
  3. the bot's Leader and Characters: the Leader is a full-size card box at the left end of the row, tagged `Leader`, and is clicked like any Character (attack, give DON!!, use its effect) (Zach asked, 2026-11-14)
  4. a center strip: the battle line, the tray, and the game-over banner
  5. my Leader and Characters, laid out the same way
  6. my strip
  7. my hand
- **A card box** is about 104×140. It shows:
  - a stripe in the first card color, and the name
  - `Cost N` and the power
  - `Counter +N` when above 0, and `DON!! ×N` when above 0
  - tags: `rested` (the box is dimmed), `just played`, `no effects`
- **Highlights:** an actionable box gets a bright outline, the selected box a thicker one. The card named by the option under the mouse is highlighted too.
- **Clicks:**
  - Clicking a card sends `Select(uid)`. Hovering one sends `Hover(Some(card))`.
  - Clicking an option button sends `Choose { serial, index }`.
  - Clicking a trash count opens its list in the tray area.
- **The side panel**, from the top:
  - **Your move:** the status line and one button per option. While the bot decides, it says "The bot is deciding…", with a `Next bot move` button at `Step` speed.
  - **Why not:** the selected card's lines. With no card selected: "Click a card to see what it can do."
  - **Card:** `CardDetail` of the hovered card, else the selected one: name, kind, cost, power, counter, types, and the official effect and [Trigger] text.
  - **Hidden cards:** only with show-everything on. Both decks and both face-down Life lists, top first, as compact names.
  - **Log:** `visible_log`, scrolling (Zach, 2026-11-14: "scroll back and remember what the enemy chose on a search"):
    - It follows the newest line only while you are already at the bottom. Once you scroll up, it stays where you are, and a `Jump to newest` button appears.
    - Each "Turn N began" line is drawn as a separator.
    - Your lines, the bot's lines and flag lines are told apart by a small marker or colour.
    - The log keeps every line of the game; nothing is dropped.
- **The top bar:**
  - the status line
  - `Show everything` (off)
  - `Play my only-choice moves` (off)
  - `Bot speed: <speed>` (click to change)
  - `Log: Simple | Full` (starts at Simple; R14)
  - `Flag this moment`
  - `Concede`
  - `New game`
- **The flag dialog:**
  - A modal with a one-line `TextInput`, "What looks wrong? (optional)".
  - Enter or `Save flag` sends `SaveFlag(text)`. Esc or `Cancel` sends `CloseFlag`.
  - The log shows "Flag N saved at move M."
- **Game over:**
  - The banner shows the `Waiting::Over` text.
  - `Play again (same decks, new seed)` sends `Rematch`. `Back to start` sends `BackToStart`.
- **Screenshot mode** (`shot.rs`). The command is `optcg-app --screenshot PATH [--moves N] [--show-all] [--detail CARD_ID] [--seed S]`.
  1. It starts `rocks` (me, Player 1, I go first) vs `buggy_user`.
  2. It plays N moves, choosing mine from a separate `Rng` stream.
  3. It sets `hovered` to `--detail`.
  4. It opens a 1280×800 window and waits 20 frames.
  5. It saves the PNG and exits.

  The window appears on Zach's screen briefly, so run only the shots in Step 5.

- [ ] **Step 1: Write failing headless tests** in `tests/ui_tree.rs`. The app has `MinimalPlugins`, `StatesPlugin`, `LogicPlugin` and the `rebuild_board` system only, with no rendering.
  - `ui_tree_matches_the_board`: after `Start`:
    - the number of `CardNode`s equals the number of boxes the board draws from `board(false)`: both Leaders, Characters, Stages and hands, face-up Life, the tray and `resolving`. Trash boxes count only while a trash list is open.
    - the `OptionButton` count equals `options().len()`, and every `OptionButton.serial` equals `serial()`
  - `art.rs`: `sync_art_copies_only_what_is_missing`. Build a fake sim folder in a temp dir with one `.jpg` card, one `.png` card, their `_small.jpg`, a card back and Don.png. Then:
    - the first run copies them all and reports each one
    - a second run copies nothing
    - an id with no picture is reported as missing
    - the fake source folder is unchanged afterwards (compare its file list and sizes)
  - `ui_tree_has_no_hidden_bot_cards` (Review Focus 1):
    - With show-everything off, no `CardNode` has a uid in the bot's hand, deck or face-down Life.
    - The bot's hand shows exactly `hand_count` `CardBack` nodes, none carrying a uid or card.
    - After `ToggleShowAll`, the bot's hand uids appear.
- [ ] **Step 2: Run** the app tests. Expected: failures.
- [ ] **Step 3: Implement** the five files. Wire `--screenshot` in `main.rs`.
- [ ] **Step 4: Run** the app tests and both lint commands. Expected: pass.
- [ ] **Step 5: Check by eye.** Write three shots to the scratchpad:
  - `--moves 0`
  - `--moves 120 --detail OP17-049`
  - `--moves 120 --show-all --detail ST33-004`
  - `--start-screen` (ruling R10: the start screen, which Task 4 built without a way to look at it)

  Look at each with the Read tool. Expected:
  - card pictures show in the boxes, with readable power and DON!! chips, and a rested card is turned sideways
  - nothing is cut off at 1280×800, and the text is readable
  - `•` (Charlotte Linlin) and `−` (Borsalino) render in the Card section
  - the third shot lists the hidden cards and the bot's hand
  - the start-screen shot shows both deck lists, with luffy_rg and robin_gy greyed and their refusal text, plus the seat, first-player, seed and Start controls

  Fix and re-shoot until they hold. Name the shot files in your report (the lead copies it to the ledger).
- [ ] **Step 6: Run** `du -sh engine`. Expected: under 10 GB.
- [ ] **Step 7: Ledger.** Put your proposed ledger entry at the end of your report file. The lead writes the ledger (ruling R2).

### Task 6: Zach's test, the fixes, and sign-off

**Files:**
- Create: `engine/play.sh`, `engine/reports/E2-<date>.md`
- Modify: `engine/README.md` (a "Play the test board" section, and the new test and lint commands), `docs/roadmap.md` (the engine line)
- Modify: whatever Zach's findings point at. Each fix adds its failing test first.
- Create: one `engine/playtests/cases/<name>.json` per rules bug

- [ ] **Step 1: Run every check.**
  - the Bevy-free tests and the app tests
  - both lint commands
  - both replay commands, which must exit 0 with E1's counts
  - `cargo run --release -p optcg -- bots --games 10000 --seed 1 --decks rocks,buggy_user`, which must exit 0
  - `du -sh engine`
- [ ] **Step 2: Write `engine/play.sh`.** It builds with `nice -n 10 cargo build --release -p optcg_app`, then runs `target/release/optcg-app "$@"` at normal priority. Write the README section, which covers:
  - how to start
  - what each switch does
  - where playtest files go
  - how to flag a moment
  - that playtest files never go into training
  - where the card pictures come from (`engine/card-art/`, copied from the sim folder at start-up), and that they stay on this Mac
- [ ] **Step 3: Hand it to Zach** in plain words:
  - how to start: `engine/play.sh`
  - what to try: both decks, both seats, both first players, each of the 30 cards' effects, and the switches
  - how to report: flag the moment with a note, or name the game in chat
  - that the 23 differences are still open for their review, now or after playing

  Then wait for Zach.
- [ ] **Step 4: Fix what Zach finds, one report at a time.**
  1. Look at the moment: `optcg playtest --file F --at N`.
  2. Sort it into one of four kinds:
     - **A screen bug** (`optcg_play` or `optcg_app`). Write a failing test there, then fix it.
     - **A rules bug** (`optcg_core`):
       - Write a failing Scenario test in `crates/core/tests/`.
       - Add a case file in `engine/playtests/cases/`, with `Expect` lines that fail now.
       - Fix the engine.
       - Run all tests, `optcg playtest --check-cases`, and both replay commands. A changed replay count is investigated, and never excused without a written difference.
     - **The engine follows the rules, but Zach expected otherwise.** Answer with the rule number and source. If Zach still disagrees, it's their call. Record it as a reading in `differences.md` and `known_differences.json`, provisional until approved.
     - **A new difference from the sim.** Write a provisional D-entry with its matcher, as the README says.
  3. Log each report in the ledger: the flag, its kind, the test, the case, and the fix.
  4. Rebuild, and tell Zach what changed.

  Don't change `CARGO_PKG_VERSION` in E2. Case files must keep replaying under the current engine, and the case test is what shows that a fix changed an earlier decision.
- [ ] **Step 5: When Zach says it's good, write `engine/reports/E2-<date>.md`** in plain words:
  - games played: finished and unfinished, by deck, seat and who went first
  - every flag and what it became
  - each fix, with its test and case
  - the full differences table again, each entry marked provisional or approved, for Zach's OK (spec: "again at his E2 sign-off")
  - the crates added, and the disk use
  - what comes next: E3
- [ ] **Step 6: Record Zach's answers.**
  - Set a difference to `"status": "approved"` in both files only when Zach approves it in chat.
  - Update `docs/roadmap.md`.
  - Write "**E2 closed.**" in the ledger only after Zach signs off in chat.

---

### Task 7: The playmat board (Zach's redesign, 2026-11-14)

**Why.** Zach played two short games on the E2 board and asked for a different one. Zach's words:

> I don't like the board visual yet. I like having the leader in the middle. So don at the bottom, leader in the middle and regular characters above the leader. I think the deck should be above the trash instead of side by side. I didn't like how reorganizing the bottom deck after a search worked. I like being able to just drag them into a order and then put them at the bottom instead of one by one like you have. I would also like the buttons closer to the actions. So if I need to select a card the button to select is closer to the card selection than where it is now.

Also: "I can't see my don at all" (DON!! is one line of small text today), and the board should look like a real table. Zach approved a sketch of two playmats. This task builds it. The rules engine's behaviour doesn't change.

**Files:**
- Modify: `engine/crates/app/src/{board_ui.rs,card.rs,center.rs,panel.rs,commands.rs,style.rs,shot.rs,lib.rs,main.rs}`. New app files are fine (for example `mat.rs`, `menu.rs`, `arrange.rs`).
- Modify: `engine/crates/play/src/{board.rs,session.rs}`.
- Modify: `engine/crates/core/` — one read-only call only (ruling R20 below).
- Test: `engine/crates/play/tests/` (new or existing file), `engine/crates/app/tests/{ui_tree.rs,logic.rs}`.
- Docs: `engine/README.md`, section "Play the test board".

**Read first** in `~/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/bevy-0.20.1/examples/`:
- `ui/ui_drag_and_drop.rs` and `picking/dragdrop_picking.rs` (Pointer drag events on UI nodes)
- `ui/ui_transform.rs` (rotation; rested cards already use `UiTransform::from_rotation`)
- `ui/layout/z_index.rs` (the card menu draws above the table)
- `ui/ui_scaling.rs`, and the grid example under `ui/layout/` if there is one
- Migration notes in `bevy-0.20.1/_release-content/migration-guides/` when an API surprises you.

Also read the current app first: `board_ui.rs` (`table`, `field`, `strip`, `bot_hand`, `my_hand`), `card.rs` (`card`, sizes, rotation), `center.rs`, `panel.rs` (`your_move`, `fill_move`, the Card and Log sections), `commands.rs` (`Play`, `UiCommand`, `selected`).

---

#### The layout (approved sketch)

Screen: the top bar stays as it is. Left: the table. Right: a **narrower side panel** with only the **Card** section (picture and text of the card under the mouse, else the selected one) and the **Log**. "Your move" and "Why not" leave the panel (see below).

**The table, top to bottom:**
1. The bot's hand: small backs, plus known cards, exactly as today.
2. The bot's mat.
3. The center prompt.
4. My mat.
5. My hand along the bottom. End turn sits at the right end of this row whenever it's offered.

**My mat** is a rounded panel in a plain mat color, laid out in three rows and three columns (left, middle, right):

| Row | Left | Middle | Right |
|---|---|---|---|
| 1, nearest the center | Characters (spans all three columns) | | |
| 2 | Life | Leader, with Stage to its right | Deck |
| 3, nearest me | DON!! deck | Cost area | Trash |

So the Deck sits directly above the Trash.

- Each zone gets a light outline and its name in small muted text in a corner: "Characters", "Life", "Leader", "Stage", "Deck", "DON!! deck", "Cost area", "Trash".
- **The bot's mat** has the same zones turned around, as if it sat across the table. The row order is reversed: Cost-area row at the top, Characters nearest the center. Left and right are swapped: its Life on the right, its Deck and Trash on the left. Its card pictures stay upright.

**Drawing each zone:**
- **Cost area:** one DON!! card (the `Don.png` picture) per DON!! there. Active ones stand upright; rested ones lie sideways (rotated 90°). Without the picture, use a small amber box.
- **DON!! deck:** one pile with its count.
- **Attached DON!!:** small DON!! cards tucked under the bottom edge of the card they're attached to, peeking out, with the number clear (for example up to 5 drawn plus "×N" above that; your call). This replaces the "DON!! ×1" chip.
- **Life:** face-down backs lying sideways, stacked with overlap, with the count. `life_face_up` cards are drawn face up in the stack.
- **Deck:** one back with the count.
- **Trash:** the latest trash card face up, with the count. Clicking it opens the trash list in the center, as the Trash button does today.
- Rested Characters and Leader stay turned sideways, as today.

**Sizes.** At 1280×800 logical (the screenshot size and the window minimum), the whole table fits with no scrolling and no overlaps. At the default 1600×1000 the cards are bigger. My call: card size follows the window height. You choose the mechanism.

#### Buttons next to the action (ruling R21)

R16 ("every option stays listed in the panel") is replaced by: **every option has exactly one button on screen, placed beside the thing it acts on.**

- **Card menu.** Clicking a card that some option names opens a small menu right beside that card, drawn above everything else. It holds:
  - one button per option naming that card, with today's labels; a click chooses it
  - then that card's why-not lines, in muted text
  
  Clicking a card with no options still opens the menu with its why-not lines; that's where "Why not" now lives. A click elsewhere, a second click on the card, or Escape closes the menu. Cards with an option keep the "actionable" outline. This works wherever the card is drawn: my mat, my hand, the bot's mat (targets) and the trash list.
- **Shown cards** sit in the center prompt with each card's buttons directly under that card, with no menu. These are search candidates, revealed cards, the [Trigger] card and the card resolving.
- **No-card options** are buttons in the center prompt, right under the status line. Examples: Keep this hand, Redraw, Don't block, No counter, Done, Take none, yes or no. The exception is End turn, which sits at the right end of my hand row.
- **Fallback:** an option naming a card that isn't drawn anywhere gets a button in the center prompt with the card's name in its label, so no option is ever unreachable.
- **"The bot is deciding…"** and the **Next bot move** button (Step speed) move to the center prompt.
- The center prompt keeps everything `center.rs` shows today: the battle line, the tray, the card resolving, the trash list, show-everything's hidden lists and the game-over banner.

#### Put-back order by dragging (ruling R22)

When my decision is a put-back (the engine's `FinalizeTopDeck` arrangement: Mr.3, Cross Guild, Streusen and the like):
- The center prompt shows the cards left to place, in a row, in the engine's current order.
- **The left end goes nearest the top; the right end ends up at the very bottom.** For a put-on-top arrangement, the left end becomes the new top card. Small labels at the two ends say this.
- Zach drags a card to a new place in the row to reorder it. The drop must work; a live preview while dragging is nice to have.
- One button under the row, "Put on bottom" (or "Put on top"), sends the whole order. The per-card "Put X next…" buttons go away.
- **The engine's mapping** (lead's reading of `crates/core/src/effects/topdeck.rs`; test it, don't trust it):
  - `Pick(uid)` places that card next. To the bottom, it goes to the very bottom so far, so cards end up top-to-bottom in the order picked. To the top, the first one picked ends up on top.
  - `FinalizeTopDeck` ("Keep the rest in this order") places the rest as listed.
  - With fewer than 2 cards left, nothing remains to choose and the effect goes on.
  - So the row's left-to-right order is the pick order.

#### Interfaces

- **core** (ruling R20): one read-only call. For example: `Game::arranging(&self, seat: Seat) -> Option<(Vec<Uid>, bool)>` returns the cards left to place and `to_bottom`. It is `Some` only while `seat` is deciding that arrangement. You choose the name. It must not change behaviour: both replays must still exit 0 with E1's counts.
- **play:**
  - `Board.arrange: Option<ArrangeView>`, with `pub struct ArrangeView { pub cards: Vec<CardBox>, pub to_bottom: bool }`. It is set only while it's my decision. The bot's arrangement is never shown: those cards are hidden from Zach.
  - `Session::arrange(&mut self, serial: u64, order: &[Uid]) -> Result<(), ChooseError>`:
    - It rejects a stale serial, or an order that isn't exactly the cards left.
    - Each pick is recorded like any other choice, so saving, resuming and `optcg playtest --check-cases` replay exactly.
    - If the order already equals the engine's order, one `FinalizeTopDeck` may do. Either way, the deck must end in the requested order.
- **app:** `UiCommand::Arrange { serial: u64, order: Vec<Uid> }`, plus whatever menu open/close commands you need.

#### Hidden cards (unchanged; restated because this task touches every place they could leak)

- With show-everything off, nothing on screen depends on a card Zach can't know: the bot's hand, either deck's order, or face-down Life.
- Card menus and why-not appear only for cards drawn on screen. The bot's hand backs never get a menu. The put-back row is shown only for my own arrangement.
- `optcg_play` stays the only code that reads `Game`.
- `ui_tree_has_no_hidden_bot_cards` and `screen_ignores_cards_zach_cant_know` keep passing. You may strengthen them, never weaken them.

#### Tests (write each one failing first)

**play:**
- `arrange_puts_cards_in_the_dragged_order`:
  - Reach a put-back decision for my seat: find a seed and moves where Mr.3, Cross Guild or Streusen fires for me.
  - Call `arrange` with an order that differs from the engine's.
  - Check the bottom of my deck, top to bottom, equals that order. Test-only access is fine.
  - Check that saving and resuming reproduces the same board.
- `arrange_rejects_a_wrong_order`: a missing card, an extra card, a duplicate and a stale serial each give `Err`, with the game unchanged.
- `the_bots_arrangement_is_not_shown`: while the bot arranges, my `Board.arrange` is `None`.

**app:**
- `the_table_is_laid_out_as_mats`:
  - On my mat, the zones run Characters, then Leader with Stage, then Cost area, moving away from the center. Deck is above Trash. Life is on the left.
  - The bot's mat is the mirror.
  - Use marker components; use layout positions if the headless app computes them.
- `don_is_drawn_as_cards`:
  - The cost area has one DON!! node per active plus rested DON!!, and the rested ones are rotated.
  - The attached DON!! under a card match its `don` count.
- `clicking_a_card_opens_its_menu_beside_it`:
  - The menu holds that card's options and why-not lines.
  - A menu button chooses the option.
  - Escape and a click elsewhere both close the menu.
- `every_option_has_one_button`:
  - Play a few hundred decisions of random games, both decks, both seats.
  - For each of my decisions, every option index has exactly one button: in a card's menu (open each card's menu in turn), in the center prompt, or End turn.
- `dragging_reorders_the_put_back_row` and `put_on_bottom_sends_the_order`:
  - Drive the drag with picking events, or with the reorder function plus a drop event, then press the button.
  - The session receives the order and the deck ends that way.
- **Rewrite the tests this change makes obsolete** so they check the same promise in its new place. Don't just delete them:
  - `end_turn_stays_in_the_fixed_row` becomes: End turn is always reachable at the end of the hand row.
  - `the_wheel_scrolls_the_option_list_then_the_panel`: keep the log's wheel and scroll behaviour.
  - `clicks_select_cards_and_play_options`
  - `hover_changes_the_card_section_only`

#### Screenshots

`--screenshot` keeps working at 1280×800. Save these to `/private/tmp/claude-501/-Users-zachstallbohm-Work/a69fb53b-89c9-4152-82d3-f54a9db64542/scratchpad/e2/shots/`:
- `t7-midgame.png`: a busy midgame (around `--moves 120`) with DON!! attached and rested cards.
- `t7-menu.png`: a card menu open (`--select`).
- `t7-putback.png`: a put-back row. Add a screenshot option if needed to stop at one.
- `t7-showall.png`: the same midgame with show-everything on.

Put the seeds and move counts you used in the report.

#### Done when

- These pass:
  - the Bevy-free tests (with the Python skip below), the app tests and both clippies
  - both replay commands from `engine/README.md`: they exit 0 with E1's counts, because core changed
  - `optcg playtest --check-cases`
- `engine/` is under 10 GB.
- The four shots exist.
- The README's "Play the test board" section explains the card menus, the drag-to-order put-back and where each kind of button now sits.
### Task 8: The board, round 2 (Zach's play-test of the playmat, 2026-11-15)

**Why.** Zach played a full game on the Task 7 playmat board (buggy_user against rocks, and won). Zach's words:

> I don't think we need the labeled boxes. I think they can just exist like the leader box or stage box I don't think need to be there you can just have the card there. Similar to life and characters and don deck you can just have the cards there you don't need the box like that
> same with deck and trash
> Also you don't need a redraw button you can have it just say mulligan
> I think when doing things like buggy effect or others you need to specify where in the process we are. So Buggy effect
> First we trash a card - it should specify we're trashing a card not just choosing
> Second we play a character and it should be like "play a cross guild character"
> Because right now I'm unaware of what I'm doing when choosing a card if I'm trashing or playing it
> The bot also played stussy and I can't tell which card can't attack. So when a card can't attack or is nullified or is blocker can we have a special symbol for each that is overlayed onto the card so we know what's happening
> Also is there anyway to increase the size of the cards? Don, characters, leader, cards in hand, etc...
> Also is there a way instead of one don at a time I can just select the amount of don I want and attach it
> It also has the bug of when I do alvida -> crocodile and mihawk it asks me to play a card from crocodile and mihawk effect but I cannot play another character because of alvida effect

The rules engine's behaviour doesn't change. Core gets only the read-only calls named below (rulings R25, R26).

**Files:**
- Modify: anything under `engine/crates/app/` and `engine/crates/play/`.
- Modify: `engine/crates/core/`, but only to add read-only calls (R25, R26). No behaviour change; both replays must still give E1's counts.
- Add: one case in `engine/playtests/cases/` (item 7).
- Docs: `engine/README.md`, section "Play the test board".
- Never run `cargo fmt` on the whole workspace. Format only the files you change (`rustfmt --edition 2024 <file>`, or `cargo fmt -p optcg_app -p optcg_play`).

**Read first:** the current app (`mat.rs`, `card.rs`, `buttons.rs`, `menu.rs`, `center.rs`, `arrange.rs`, `style.rs`), `crates/play/src/{board.rs,session.rs}`, `crates/core/src/effects/prompts.rs` (how each effect prompt and its option labels are made), `crates/core/src/rules/turn.rs` (the mulligan's options), and `crates/cli/src/playtest.rs` (how `sick` and `silenced` are shown today). The Task 7 brief and report are in the same folder as this file (`task-7-brief.md`, `task-7-report.md`).

---

#### 1. No zone boxes (ruling R23)

- The zones lose their outlines and their names: Characters, Life, Leader, Stage, Deck, DON!! deck, Cost area and Trash. The cards sit on the plain mat in the same places as today. The two mats keep their rounded mat colour.
- An empty zone shows nothing. Exception: the Deck, Trash and DON!! deck piles still show their count, even at 0.
- Life stays a stack of sideways backs with its count. The Trash pile still opens the trash list when clicked.
- Keep whatever invisible marker components the layout tests need.

#### 2. "Mulligan" (ruling R24)

- The engine's "Redraw 5 cards (once)" option is shown as **Mulligan**, on its button and in the log line ("You: Mulligan", "Bot: Mulligan").
- Do the renaming in `optcg_play`, where options and log lines are built for the board. Core's label stays as it is.

#### 3. Say what each effect step does (ruling R25)

- While an effect asks me to choose cards, the center prompt says which effect is running and what this choice does, in plain words, for example:
  - "Buggy's effect: trash 1 card from your hand."
  - "Buggy's effect: play up to 1 {Cross Guild} type Character card from your hand."
- Show "step N of M" if the step list gives it cheaply; your call.
- The card buttons name the action instead of "Choose": "Trash Buggy", "Play Alvida", "Add Kyo to your hand", "K.O. Stussy", "Rest Don Marlon", "Return X to the hand", "Give X −2000 power" and so on. Use whatever the step's data supports.
- When the step's purpose can't be read, fall back to today's "Choose X". Under the prompt line, show the source card's effect text, so Zach can still read what it does.
- Data source: add **one read-only core call** that describes the current effect step for the deciding seat. It returns what kind of action the step takes, from where, how many (exactly or up to N), and the filter (types, cost limit, power limit, Character/Leader/Stage) as structured data. `optcg_play` turns it into words.
  - It must be `None` when the deciding seat isn't the one asking.
  - It must not describe hidden cards. The filter is printed card text and the zone is public, so that's fine. Never name a card Zach can't know.
- Labels for a pick of a hidden card stay "Choose a card".

#### 4. Status symbols on cards (ruling R26)

Three symbols, drawn on top of the card picture (on the mats, in the hand and in the center prompt), each clear at the card's size:
- **Can't attack:** an effect stops this card from attacking. Example: the bot's Stussy targeted one of Zach's Characters. Being rested or just played is not this; "just played" keeps its own text tag.
- **Effects negated:** today's `silenced`.
- **Blocker:** the card has [Blocker] right now, printed or given by an effect, and it isn't negated.

Rules for the symbols:
- They are our own simple symbols, for example a coloured round badge with a plain glyph or a drawn shape, each with its own colour. Make sure the glyph renders with the fonts Bevy finds on this Mac. Don't use colour emoji.
- The card's menu and its Card section say in words what each symbol on it means.
- Add the two missing facts to `CardBox` (for example `cant_attack: bool` and `blocker: bool`). Read them through read-only core calls; add them only if core has no public way already.
- Bot hand backs and face-down cards never get symbols.

#### 5. Bigger cards (ruling R29)

- At 1280×800 logical, every card on the table must be at least 25% taller than today: my Characters and Leader, the bot's, the hand, the DON!! cards and the piles. Today's sizes are the ones in `card.rs` and `style.rs` after Task 7's fix round.
- The table must still fit with no scrolling and no overlaps between zones. Cards still grow with the window height.
- Where the room comes from is your call, and the screenshots must show it works. Ideas:
  - the removed boxes, padding and names
  - smaller gaps between rows
  - a center prompt that is only as tall as its content, laid over the gap between the mats rather than reserving a fixed band
  - a slimmer bot hand row
  - a narrower side panel
- Write the new sizes in the report.

#### 6. Give several DON!! at once (ruling R27)

- When a card's menu holds "Give 1 DON!! to X", it shows a count picker instead: − and + buttons around a number, from 1 to the number of active DON!! I can give. Next to it is one button, "Give N DON!!".
- The count picker plus that button count as the one button for all of that card's "Give 1 DON!! to X" options. The `every_option_has_one_button` test must still pass, adapted to this.
- **play:** `Session::give_don(&mut self, serial: u64, target: Uid, count: u8) -> Result<u8, ChooseError>`.
  - It checks everything before any move: a stale serial, a target with no "Give 1 DON!!" option, a count of 0 and a count above the active DON!! I have all give `Err`, with the game unchanged.
  - Then it plays "Give 1 DON!! to X" `count` times, each as a normal recorded move, so saving, resuming and `--check-cases` replay exactly.
  - Between gives, it stops early if the decision changes (it's no longer mine, or the option is gone), and it returns how many it gave. It must never panic.
- **app:** `UiCommand::GiveDon { serial, target, count }`.

#### 7. Choices with nothing to choose (ruling R28)

- **Zach's Alvida report, checked by the lead.**
  - Game `playtests/1794778334-buggy_user-vs-rocks.json`, before move 77: Alvida's [On Play] played Crocodile & Mihawk. Crocodile & Mihawk's [On Play] then asked to play a {Cross Guild} Character, and offered only "Done choosing".
  - The engine is right: the official EB05 Q&A for Alvida says Crocodile & Mihawk can't then play another Character. Mohji and Cabaji (ST25-005, ST25-002), both {Cross Guild} with cost 4, were in hand and correctly not offered.
  - The problem is the pointless prompt.
- **Board change:** when my decision's only option is the "Done choosing" of a card choice (nothing can be picked), the board plays it for me at once, whether or not "Play my only-choice moves" is on.
  - It's a normal recorded move.
  - The log gets one line saying so, for example "Crocodile & Mihawk's effect: no card can be chosen."
  - It never does this for the bot's decisions, or when any other option exists.
- **Case:** add a case in `playtests/cases/` from that game at move 77. Copy the file in, as `playtests/cases/README.md` explains. The case expects that no "Play …" or "Choose …" option is offered there.
  - It pins the rule rather than a fix, so it passes before and after. Say so in its `about`.
  - Check that `--at 77` is the right move: `optcg playtest --file … --at 77` shows "Options: 0. Done choosing".

#### Hidden cards (unchanged)

- With show-everything off, nothing on screen depends on a card Zach can't know.
- Step descriptions, symbols and labels must not name or reveal hidden cards.
- `optcg_play` stays the only code that reads `Game`.
- `ui_tree_has_no_hidden_bot_cards` and `screen_ignores_cards_zach_cant_know` keep passing. You may strengthen them, never weaken them.

#### Tests (write each one failing first, and keep the red output)

**play:**
- `the_mulligan_is_called_mulligan`: option labels and log lines.
- `effect_steps_say_what_they_do`:
  - Buggy's [Activate: Main] gives a trash step labelled "Trash …" with a prompt line about trashing, then a play step labelled "Play …" whose line names {Cross Guild} type Character.
  - One more effect of a different kind, for example a K.O. or an add-to-hand search.
- `step_descriptions_never_name_hidden_cards`: over random games, no description or label names a card not known to me.
- `statuses_show_cant_attack_negated_and_blocker`: find positions where each happens. For example, the bot's Stussy effect on my Character, a negated Character, and a Character with [Blocker].
- `give_don_gives_several_at_once`: count 3 makes the target's `don` +3 and active DON!! −3, and saving and resuming reproduces the board.
- `give_don_rejects_bad_requests`: stale serial, no such option, a count of 0, too many. Each gives `Err` with the game unchanged.
- `an_empty_choice_is_played_for_me`: Zach's Alvida position, or any position with only "Done choosing".

**app:**
- `zones_have_no_boxes_or_names`.
- `status_symbols_are_drawn_on_cards`.
- `the_don_picker_gives_the_chosen_count`.
- `cards_are_bigger_than_before`: the computed card node sizes at 1280×800 against Task 7's.
- Keep all Task 7 tests passing, rewritten only where this task changes the promise. Say which ones and why.

**case:** the Alvida case passes `--check-cases`.

#### Screenshots

At 1280×800, in `scratchpad/e2/shots/`:
- `t8-midgame.png`: busy, with attached DON!! and at least one symbol.
- `t8-menu.png`: a card menu with the DON!! count picker.
- `t8-step.png`: an effect step prompt, Buggy's trash or play step if you can reach it.
- `t8-symbols.png`: can't-attack, negated and Blocker symbols on screen. Several shots are fine.
- `t8-putback.png`: the put-back row still works.

Put the seeds and move counts in the report. Add screenshot flags if needed.

#### Done when

- The Bevy-free tests (with the Python skip), the app tests, both clippies, both replays (exit 0 with E1's counts) and `--check-cases` all pass.
- `engine/` is under 10 GB.
- The shots exist.
- The README's "Play the test board" explains the symbols, the DON!! picker, the step lines and that nothing-to-choose steps are skipped.

---

### Task 9: Choices beside my hand (Zach's ask, 2026-11-15)

**Why.** Task 8 left the cards in the center prompt at 43×60, because the strip between the two mats is only about 80–97 points tall at 1280×800. Zach's words after Task 8:

> the cards shown in the middle should be larger too

and then:

> Actually can we not do it similar to the sim where it does it next to what's in my hand so I can see my hand, board and the search?
> That way when the other player does it the animation doesn't have to show for me because I don't need to see it

So the cards I deal with during my own choices move out of the strip and sit beside my hand, at hand size. The board stays fully visible. The bot's searches don't show there at all.

Rulings R30–R32 (in the ledger). The rules engine doesn't change. Core and `optcg_play` don't change; if you find you need a change in `optcg_play`, stop and say why in the report before making it.

**Files:**
- Modify: anything under `engine/crates/app/`.
- Docs: `engine/README.md`, section "Play the test board".
- Never run `cargo fmt` on the whole workspace. Format only the files you change (`rustfmt --edition 2024 <file>`, or `cargo fmt -p optcg_app`).

**Read first:** `crates/app/src/{center.rs,board_ui.rs,arrange.rs,card.rs,menu.rs,buttons.rs,mat.rs,shot.rs}`, `crates/app/tests/{layout.rs,ui_tree.rs}` (the `every_option_has_one_button` test and the hidden-card tests), and `crates/play/src/board.rs` (`Board`, `Tray`, `ArrangeView`, how the tray is built). The Task 8 brief and report are in the same folder as this file (`task-8-brief.md`, `task-8-report.md`); the report has today's sizes and how the center prompt is laid over the gap.

---

#### 1. Cards beside my hand (ruling R30)

- **What moves there, while the decision is mine:**
  - the tray: the cards I'm looking at, the cards to choose from, and the Life card with its [Trigger];
  - the resolving card ("Resolving");
  - my put-back row.
- **Also there, whenever Zach opens it:** the trash list (from a click on a Trash pile), whoever is deciding.
- **Where:** in my hand row, to the right of my hand cards, and left of End turn when End turn is shown.
  - Each group keeps a short title in words, as today: "Cards you're looking at", "Cards to choose from", "Resolving", the put-back's words, the trash list's name. When a step line is showing, the tray keeps no title, as today.
  - Our own plain look: a slightly lighter backing behind the group, set apart from the hand by a gap or a thin line, so Zach can tell at a glance which cards are his hand and which aren't. Nothing else copied from OPTCGSim; only the placement idea is Zach's request.
- **Size:** the same size as my hand cards (`Size::Hand`'s box), growing with the window the same way. Status symbols and chips draw as they do on hand cards.
- **Clicks:** these cards behave like hand cards.
  - A card with options gets the green outline. A click opens its menu, opening upward, holding its option buttons.
  - No more buttons under cards. `every_option_has_one_button` keeps passing.
  - The trash list's cards keep whatever menu they have today.
- **The put-back:** the drag-to-reorder, the "Higher" / "Very bottom" (or top) words and the "Put on bottom" / "Put on top" button go with the cards. The words and button sit left of the cards, in a column, within the hand row's height. The drag still works and the order still means what it means today.
- **The trash list:** its cards at hand size, scrolling sideways when long, with its close button. Where it sits when a tray is also showing is your call.
- **Room:** the hand row is as wide as the table.
  - When my hand plus the cards beside it don't fit, every card keeps its full size. The hand's cards may overlap (a fan) or the hand part may scroll sideways; your call.
  - The beside-hand group scrolls sideways if it alone is wider than its share.
  - The hand never disappears: give it a minimum share (for example room for 3 cards); say what you chose.
  - Every card stays reachable with the mouse. Nothing leaves the window, and the window never scrolls.
- **What stays in the strip between the mats:**
  - the status line, or the step line with the effect text;
  - the buttons that name no card ("Don't use it", "Done choosing", "Mulligan" and so on) and the hint;
  - the bot's turn line with "Next bot move";
  - the battle line;
  - the bot's resolving card (see 2);
  - show-everything's hidden lists;
  - the game-over banner.
  - The strip stays only as tall as that content.

#### 2. The bot's choices stay off my screen (ruling R31)

- While the bot decides (`Waiting::Bot`), nothing from the bot's effects appears beside my hand: no tray. (`Board.arrange` is mine only already.) The log already says what the bot revealed, played or searched.
- The bot's resolving card stays in the strip at today's small size (`SHOWN`, 43×60) with its "Resolving" label, so Zach still sees what the bot is resolving.
- An open trash list stays open beside my hand whoever decides, because Zach opened it.
- Do this in the app. `Board` stays as it is (ruling R32), so saved games, cases and the CLI's views don't change.

#### Hidden cards (unchanged)

- With show-everything off, nothing on screen depends on a card Zach can't know.
- `optcg_play` stays the only code that reads `Game`.
- `ui_tree_has_no_hidden_bot_cards` and `screen_ignores_cards_zach_cant_know` keep passing. You may strengthen them, never weaken them.

#### Tests (write each one failing first, and keep the red output)

**app:**
- `choices_sit_beside_my_hand`: over random games at 1280×800 (reuse `layout.rs`'s loop), at every position where I decide and the board has a tray, a resolving card or a put-back, and at positions with the trash list open:
  - each of those cards is a child of the hand row;
  - its height equals my hand cards' height (at least 95 at 1280×800);
  - it lies inside the window and overlaps no mat card and no hand card;
  - none of them is inside the center prompt.
  - Count each kind (tray, resolving, put-back, trash list); each count is above 0.
- `the_bots_choices_stay_off_my_screen`: at positions where the bot decides and the board has a tray or a resolving card, nothing is drawn beside my hand except an open trash list, and the bot's resolving card is in the center prompt at `SHOWN` size. Count the positions met with a tray during the bot's decision. If none turn up in a fair number of games, say so in the report and build one position that has it.
- `beside_hand_cards_open_their_menu`: a click on a tray card with options opens its menu, and pressing one of its buttons applies that option (for example an "Add X to your hand" or a "Play X").
- `layout.rs`: also assert that the center prompt now lies inside the gap between the two mats (this closes Task 8's deferred minor). If some position breaks it, report the position and the prompt's content rather than dropping the check.
- Keep every other app test passing, rewritten only where this task changes the promise (for example tests that looked for buttons under shown cards). Say which ones changed and why.

#### Screenshots

At 1280×800, in `scratchpad/e2/shots/`:
- `t9-search.png`: a look-at or choose-from tray beside my hand; if you can, with a tray card's menu open.
- `t9-step.png`: one of my effect steps, with the resolving card beside my hand (Buggy's trash step if you can reach it).
- `t9-putback.png`: the put-back row beside my hand.
- `t9-trash.png`: the trash list open beside my hand.
- `t9-bot.png`: the bot resolving an effect: nothing beside my hand, its resolving card small in the strip.
- `t9-bighand.png`: a hand of 7 or more cards plus a tray, showing how they share the row.

Put the seeds and move counts in the report. Add screenshot flags to `shot.rs` if needed.

#### Done when

- The app tests and both clippies pass.
- The Bevy-free tests pass. Run `pgrep -f OPTCGSim` first; if it prints anything, leave out the two Python-calling test targets (`optcg_conform --test reveals`, `optcg_simfmt --test log`) and say so.
- `optcg playtest --check-cases` passes.
- `engine/` is under 10 GB.
- The shots exist.
- The README's "Play the test board" says where the cards you choose from, the resolving card, the put-back and the trash list now appear, and that the bot's searches don't show there.

### Task 10: The board, round 3 (Zach's play-test, 2026-11-16)

**Why.** Zach played a full game on the Task 9 board (buggy_user against rocks, and won): `engine/playtests/1794844682-buggy_user-vs-rocks.json`. Zach's words:

> Could we make the middle text more central instead of anchored on the left?
> Can we make the don attached to a card or leader larger so it's easier to see?
> When I drag each card to reorder it can it just reorder while dragging instead of me having to let go of it first?
> Can we also get a better visual of who is attacking who? Like in the sim there is an [arrow] showing what is attacking what
> Can we do the reordering at the hand but the resolution part in the middle still
> Also if I don't have a blocker on the board it shouldn't ask me to block
> Also can the icon we're using to show nullify, blocker, etc.. can we put it in the middle of the card and little larger
> Also if I ever have to multi select for a effect like the op09 alivida where I have to trash two can I just multi select them instead of having to do one at a time? And you can just have the selected ones highlighted
> The don are also still too small

What the lead checked in that game:
- Both times the board asked Zach to block (before moves 43 and 75), the only option was "Don't block". None of Zach's Characters had [Blocker]. The engine is right to have a Blocker step; the prompt is pointless.
- The Alvida that trashes two is ST25-001 ("draw 3 cards and trash 2 cards from your hand"). Zach picked "Trash Cross Guild", then "Trash Alvida", one at a time (log lines 233–236).
- Rough log lines, all to fix (item 9): "You moved Mohji from the deck to the deck." for put-back cards; "Bot: Choose ButtonChoiceType.ConfirmRevealedCard"; "2 DON!! given to your opponent cards went back to the cost area, rested." and "1 DON!! given to you cards went back…"; two game-over lines in a row ("You won: a Leader took damage with no Life left." then "You won: the bot's Life ran out.").

Rulings R33–R41 are in the ledger. The rules engine doesn't change.

**Files:**
- Modify: anything under `engine/crates/app/` and `engine/crates/play/`.
- Core (`engine/crates/core/`) doesn't change. If you find you need a core change, stop and say why in the report before making it.
- Docs: `engine/README.md`, section "Play the test board".
- Never run `cargo fmt` on the whole workspace. Format only the files you change (`rustfmt --edition 2024 <file>`, or `cargo fmt -p optcg_app -p optcg_play`).

**Read first:** `crates/app/src/{center.rs,beside.rs,board_ui.rs,arrange.rs,card.rs,mat.rs,menu.rs,buttons.rs,shot.rs}`, `crates/app/tests/{layout.rs,ui_tree.rs}`, `crates/play/src/{board.rs,session.rs,step.rs,options.rs,log.rs}`, and `crates/core/src/events.rs` (`Event::describe`, where today's log words come from). The Task 9 brief and report are in the same folder as this file (`task-9-brief.md`, `task-9-report.md`); they explain the hand row and how the strip is laid over the gap between the mats.

---

#### 1. The middle text is centered (ruling R33)

- The prompt strip between the mats sits centered across the table (its middle at the middle of the mats), not anchored at the left.
- Inside it, every line is centered: the status or step line, the effect text, the battle line, the bot's turn line, the buttons row and the hint, the game-over banner.
- It stays inside the gap between the mats, as tall as its content (Task 9's check keeps passing).

#### 2. The resolving card goes back to the middle (ruling R34)

- The card whose effect is resolving shows in the strip for both seats, as the bot's does today: left of the centered words, with its "Resolving" tag, at today's `SHOWN` size (43×60) or larger if it fits in the strip without the strip leaving the gap.
- Everything else beside the hand stays there: the tray (cards I'm looking at or choosing from, the Life [Trigger] card), my put-back row, the trash list.
- At game over no resolving card shows, so no empty menu can open (closes a Task 9 minor).
- Clicking my resolving card in the strip opens its menu, if it has options, as the beside-hand one does today.

#### 3. The put-back reorders while I drag (ruling R35)

- While I drag a put-back card, the row reorders live. As the pointer crosses the middle of a neighbour, the dragged card's slot moves there and the other cards shift over. Letting go keeps the order shown at that moment, wherever the pointer is.
- The order still means what it means today, and "Put on bottom" / "Put on top" still sends it.
- Put-back cards lose the green outline, since a click does nothing on them (closes a Task 9 minor). Show something that says "drag me" instead; your call (for example the grab cursor while pointing at one).

#### 4. An arrow from attacker to target (ruling R36)

- From the moment an attack is declared (the board's `Battle` has a `defender`) until the battle ends, an arrow runs from the attacking card to the attacked card, for my attacks and the bot's.
- Our own look: a thick line (at least 6 points at 1280×800) with an arrowhead at the target's end, in the attacker's side colour (`style::MINE` for mine, `style::BOTS` for the bot's), a little see-through so the cards under it stay readable. It sits above the mat cards, below menus and the strip. It is never clickable and never blocks a click.
- It follows the cards when the window changes size.
- Only the arrow idea follows the sim, at Zach's request; nothing else is copied.

#### 5. No pointless "Don't block" (ruling R37)

- When my decision's only option is "Don't block", the board plays it for me at once, whether or not "Play my only-choice moves" is on, like R28's "Done choosing".
- It's a normal recorded move. The log gets one line, for example "You have no Blocker that can block."
- Never for the bot's decisions, never when another option exists (an active Blocker still asks).
- Do it in `optcg_play`, next to R28's rule.

#### 6. Status symbols in the middle, a little larger (ruling R38)

- The can't-attack, effects-negated and Blocker symbols move to the middle of the card picture, about 1.5 times today's size (`BADGE` is 17 points today; about 26), with the glyph grown to match. Several symbols sit side by side, centered.
- They must not cover the power number or the counter chip.
- On a fanned hand card, center them in the part of the card that shows. If that turns out not to be simple, center them on the card and say so in the report.
- Everywhere symbols are drawn today: mats, hand, beside the hand, the strip.

#### 7. Pick several cards at once (ruling R39)

- When one of my effect steps picks 2 or more cards (exactly N or up to N, N ≥ 2, read from the R25 step description), a click on a pickable card selects it instead of opening a menu. A click on a selected card unselects it. Selected cards are highlighted in a look that differs from the green "has moves" outline and from the hover outline.
- Once N cards are selected, other cards can't be selected; the hint says so.
- The strip shows one button that names the action and the count, for example "Trash 2 cards". For exactly N it works only with N selected; for up to N it works with 1 to N selected. With nothing selected, today's "Done choosing" (for up to N) stays as it is.
- The selection clears when the decision changes.
- When the step can't be read (no step description) or picks 1 card, cards keep today's menus.
- **play:** `Session::choose_many(&mut self, serial: u64, picks: &[Uid]) -> Result<u8, ChooseError>`.
  - All or nothing. Check first: a stale serial, an empty list, a repeated card, a card that isn't one of this step's picks, more picks than the step allows, and fewer than exactly N all give `Err` with the game unchanged. Then try the whole list on a copy of the game (`Game` is `Clone`) and give `Err`, game unchanged, if any pick stops being offered along the way.
  - Then play each pick as a normal recorded move, in the order given, and play "Done choosing" too if the same step still asks after the last pick, so saving, resuming and `--check-cases` replay exactly.
  - It returns the number of picks made. It must never panic.
- **app:** `UiCommand::ChooseMany { serial, picks }`.

#### 8. Bigger DON!! (ruling R40)

- **Cost area:** each DON!! card at least 76 points tall at 1280×800 (today `SMALL`, 55), growing with the window as today. When 10 don't fit side by side they may overlap; active (upright) and rested (sideways) stay easy to tell apart. Show the counts in words beside them too (for example "3 active · 2 rested"), at `style::SMALL` size or larger.
- **Attached to a card or Leader:** at least twice as easy to see. The DON!! peeking out under the card at least 20 points tall at 1280×800 (today `PEEK` is 10), and the count ("×3") at least as large as the card's power number.
- The table still fits at every window size `layout.rs` checks, with no scrolling and no overlaps between zones. Where the room comes from is your call (the mats have empty bands; see `shots/t9-bighand.png`). The screenshots must show it works.

#### 9. Plain log lines (ruling R41)

- Put-back cards: "You put Mohji at the bottom of your deck." (or "on top of your deck"). If the board can't tell which end, "You put Mohji back in your deck." Hidden cards stay "a card".
- The bot's reveal confirm: a plain label, for example "Bot: Confirm the revealed card". No option label or log line ever shows a raw engine name like `ButtonChoiceType.…`.
- DON!! going back: "2 DON!! on your opponent's cards went back to the cost area, rested." and "1 DON!! on your cards went back…".
- One game-over line, not two.
- Do this in `optcg_play` where the board's log lines and labels are made, as R24 did for "Mulligan". Core's `Event::describe` stays as it is.

#### Hidden cards (unchanged)

- With show-everything off, nothing on screen depends on a card Zach can't know.
- `optcg_play` stays the only code that reads `Game`.
- `ui_tree_has_no_hidden_bot_cards` and `screen_ignores_cards_zach_cant_know` keep passing. You may strengthen them, never weaken them. The arrow and the selection highlight must not reveal anything (an attack target is always open).

#### Tests (write each one failing first, and keep the red output)

**play:**
- `a_lone_dont_block_is_played_for_me`: over random games, at every position where my only option is "Don't block", the session plays it before handing me the decision, and the log has the line. Bot decisions with only "Don't block" are untouched. A position where I have an active Blocker still asks. Count both kinds of positions met; if none with an active Blocker turn up, build one.
- `choose_many_makes_every_pick`: the ST25-001 Alvida trash-2 step (or any 2+ pick step): both cards move, each pick is a recorded move, and saving and resuming reproduces the board. Also an up-to-N step picked short of N ends the step.
- `choose_many_rejects_bad_requests`: stale serial, empty list, repeated card, a card not on offer, too many, too few for exactly N. Each gives `Err` with the game unchanged.
- `log_lines_read_plainly`: over random games, no log line says "from the deck to the deck", none contains `ButtonChoiceType` or another raw engine name, the DON!! return line reads as in item 9, and a finished game has exactly one game-over line.

**app:**
- `the_center_prompt_is_centered`: over random games at 1280×800, the strip's middle is within 2 points of the table's middle, and each of its lines is centered in it.
- `my_resolving_card_sits_in_the_middle`: at positions where I decide and a card is resolving, it is inside the strip and not in the hand row; the tray and the put-back are still in the hand row.
- `put_back_reorders_while_dragging`: dragging a put-back card past its neighbour's middle changes the order shown before the drag ends; ending the drag keeps that order and "Put on bottom" sends it.
- `an_arrow_joins_attacker_and_target`: at positions with a declared attack (both mine and the bot's), one arrow exists, it starts on the attacker's box and ends on the defender's box; at positions with no battle, there is none. The arrow isn't pickable.
- `status_symbols_sit_in_the_middle`: a symbol's middle is within a few points of the card picture's middle (of the shown part, for a fanned hand card), and it is at least 1.5 times as big as before.
- `don_cards_are_bigger`: cost-area DON!! at least 76 points tall, the attached peek at least 20, at 1280×800.
- `several_picks_are_selected_then_sent`: in the Alvida trash-2 step, clicking two hand cards highlights them and opens no menu, a third click on another card does nothing, and pressing the button trashes both.
- `every_option_has_one_button` keeps passing, adapted for multi-pick steps (each pick is reached by selecting its card, and the step has its one send button).
- Keep every other app test passing, rewritten only where this task changes the promise. Say which ones changed and why.

#### Screenshots

At 1280×800, in `scratchpad/e2/shots/`:
- `t10-center.png`: one of my effect steps: the centered strip with my resolving card in it, the tray or put-back beside my hand.
- `t10-arrow-mine.png` and `t10-arrow-bot.png`: an attack each way, with the arrow.
- `t10-multipick.png`: a 2-card pick with two cards selected and the send button.
- `t10-don.png`: a busy cost area plus DON!! attached to the Leader and a Character.
- `t10-symbols.png`: the centered symbols, including one on a fanned hand card if you can.
- `t10-drag.png`: a put-back mid-drag, if the shot tool can hold a drag; skip it and say so if not.

Put the seeds and move counts in the report. Add screenshot flags to `shot.rs` if needed.

#### Done when

- The app tests and both clippies pass.
- The Bevy-free tests pass. Run `pgrep -f OPTCGSim` first; if it prints anything, leave out the two Python-calling test targets (`optcg_conform --test reveals`, `optcg_simfmt --test log`) and say so.
- `optcg playtest --check-cases` passes.
- `engine/` is under 10 GB.
- The shots exist.
- The README's "Play the test board" covers: the centered strip with the resolving card, live drag reordering, the attack arrow, the skipped "Don't block", the centered symbols, picking several cards at once, and the DON!! counts.

---

### Task 11: The board, round 4 (Zach's play-test, 2026-11-17)

**Why.** Zach played a full game on the Task 10 board (buggy_user against rocks, and won; no flags): `engine/playtests/1794938824-buggy_user-vs-rocks.json`. Zach's words:

> Don is still small you can have them overlap similar to how the actual sim does
> For the life stack we make it extend higher? There seems to be more room since characters should appear that far to the left
> When trying to view the trash I'm not sure how to view all of it like being able to scroll through it as after the first two cards in trash it cuts off
> Since the characters are so centered we have so much more room on the left and right of the board for our deck, life and trash

What the lead saw on the Task 10 board (`shots/t10-don.png`, `shots/t9-trash.png`):
- Each mat has three rows, and its outer columns are only as wide as the Life stack and the Deck. Left and right of the Characters there is a lot of empty mat. The Characters row spans the whole mat but its cards sit in the middle.
- The Trash is a `SMALL` card (39×55) and the DON!! deck is `SMALL`. Cost-area DON!! are 54×76; mat cards are 69×95.
- The Life stack moves each card down 6 points, at most 24 in all, so it is a short block at the bottom left.
- The trash list sits in my hand row and is the first part to give way when the row is full. With a few hand cards it shrinks to its minimum, one or two cards, and only the wheel scrolls it sideways. Nothing on screen says there is more.

Rulings R42–R46 are in the ledger. The rules engine doesn't change, and `optcg_play` should need no change (say so in the report if it does).

**Files:**
- Modify: anything under `engine/crates/app/`.
- Core (`engine/crates/core/`) doesn't change. `engine/crates/play/` only if you find you must; say why.
- Docs: `engine/README.md`, section "Play the test board".
- Never run `cargo fmt` on the whole workspace. Format only the files you change (`rustfmt --edition 2024 <file>`, or `cargo fmt -p optcg_app`).

**Read first:** `crates/app/src/{mat.rs,beside.rs,board_ui.rs,card.rs,center.rs,panel.rs,arrow.rs,shot.rs,commands.rs,style.rs}`, `crates/app/tests/{layout.rs,ui_tree.rs}`. The Task 10 brief and report are in the same folder as this file (`task-10-brief.md`, `task-10-report.md`); they explain the cost area beside the Leader, the DON!! peeks and the shot flags. `panel.rs` already has a vertical scroll area with a scrollbar that hides when idle.

---

#### 1. The mat's new shape (ruling R42)

Each mat becomes two rows with an outer column on each side that runs the mat's full height.

- **Middle column, from the center out:** the Characters row; then the Leader row: the Leader in the middle, the Stage on one side (right on my mat, as today) and the Cost area on the other (left on my mat), with the DON!! deck at the Cost area's outer end.
- **Outer columns, full mat height:** on my mat, Life on the left, the Deck and the Trash on the right, the Deck nearer the center and the Trash under it.
- **Both outer columns are the same width,** so the Leader and the Characters stay centered on the table and the two mats' Leaders line up.
- **The bot's mat is mine turned around,** as today: its Leader row is outermost (at the top), its Life on the right, its Trash at the top left with its Deck under it, its Cost area to the right of its Leader.
- The Characters row no longer spans the outer columns.
- The DON!! peeks keep their bands: under my Characters and my Leader and Stage, over the bot's.
- The old third row (DON!! deck, Cost area, Trash) goes away. The center prompt stays centered on the table (R33) and the arrow (R36) still joins attacker and target.

#### 2. Mat cards grow into the room (ruling R43)

- One mat-card size for everything on the mats: Characters, Leader, Stage, the cost-area DON!!, the Deck, the Trash's top card, and the Life cards (sideways).
- Make it as large as fits, with these limits at 1280×800:
  - both mats together no taller than they are today (measure the current build before you change it);
  - the gap between the mats and my hand row each at least as tall as today;
  - no zone overlaps another, nothing leaves the window, at every window size `layout.rs` checks.
- Expect about 80×110. It must be at least 77×106 (today 69×95). If it can't be, stop and say why in the report.
- The DON!! deck pile may stay smaller (at least today's `SMALL`, 39×55), with its count.
- Hand cards and the cards beside my hand keep their size. The attached DON!! (R40) and the status symbols (R38) may grow with the cards; they must not shrink.

#### 3. Cost-area DON!! at card size, overlapping (ruling R44)

- One DON!! card per DON!! in the Cost area at the mat-card size: the active ones upright, then the rested ones sideways, as today.
- When they don't fit side by side, each covers part of the one before, and the last shows whole, like a fanned row. Zach asked for the sim's overlap; only the overlap idea follows the sim, the look is our own.
- With 10 DON!! (any mix of active and rested) in the Cost area at 1280×800, each card shows at least 14 points of its own width, and all of them stay inside the Cost area's half of the Leader row, clear of the Leader, the DON!! deck pile and the Life column.
- The counts in words stay ("3 active · 7 rested"), over the cards or beside them, at `style::SMALL` size or larger.

#### 4. Life fans up the side (ruling R45)

- The Life cards lie sideways in the outer column, spread so the stack runs most of the mat's height: with 5 Life, from the top card's outer edge to the last card's other edge at least 85% of the mat's height at 1280×800.
- The top card (taken first when damage is dealt) shows whole, at the outer end: the bottom of my mat, the top of the bot's. Face-up Life cards stay on top, as today.
- Up to 8 Life fit in the column with each card showing at least a 12-point strip. 1 Life is one card. The count stays.

#### 5. The trash viewer (ruling R46)

- A click on either Trash pile opens a viewer for that trash. It replaces the trash list in my hand row, which goes away; the hand row's give-way rules then cover only my hand and the cards I'm choosing from.
- **Where:** a panel over the table, covering the mats and the gap between them, never the top bar, my hand row, or the right column with the Card section and the Log. Hovering a card in it shows that card in the Card section, as everywhere else.
- **What:** a title "Your trash (N), oldest first" or "The bot's trash (N), oldest first", a Close button, and every card of that trash at hand size (or larger), in rows that wrap, oldest first.
- **Room:** at 1280×800 it shows at least 3 full rows of at least 10 cards with no scrolling. With more cards, it scrolls up and down under the wheel or a trackpad swipe, with a scrollbar beside it (reuse `panel.rs`'s), and the last card can be scrolled fully into view.
- **Closing:** Close, the Escape key (a menu that is open closes first), or a click on the same Trash pile if it shows. A click on the other Trash pile switches the viewer to that trash. A new game or a game-over closes it.
- Clicking a card in the viewer opens its menu, as the trash list's cards do today.
- Nothing hidden shows: both trashes are open information.

#### Hidden cards (unchanged)

- With show-everything off, nothing on screen depends on a card Zach can't know.
- `optcg_play` stays the only code that reads `Game`.
- `ui_tree_has_no_hidden_bot_cards` and `screen_ignores_cards_zach_cant_know` keep passing. You may strengthen them, never weaken them.

#### Tests (write each one failing first, and keep the red output)

- `the_mat_has_tall_side_columns`: over walked games at 1280×800 and at least one taller and one wider window, for both mats: the Life zone and the Deck and Trash zones each lie wholly in an outer column, left or right of every Characters, Leader, Stage and Cost-area box; the Life column runs at least 90% of the mat's height; the Deck is nearer the center than the Trash; both outer columns are the same width (within 1 point); the two Leaders' middles are within 2 points of the table's middle.
- `mat_cards_use_the_room`: at 1280×800, every Character, Leader, Stage, cost-area DON!!, Deck and Trash top card is the same mat-card size, at least 77×106; both mats together are no taller than the number you measured before the change (pin it in the test, with where it came from); the gap between the mats and the hand row are at least as tall as before (also pinned).
- `ten_don_overlap_inside_the_cost_area`: with 10 DON!! in a Cost area (5 active and 5 rested, and 10 rested), each card shows at least 14 points of its own width, every card is inside the Cost area's half of the Leader row, and none overlaps the Leader, the DON!! deck pile or the Life column. Both mats.
- `life_fans_up_the_side`: with 5 Life, the stack runs at least 85% of the mat's height; with 8, each card shows at least a 12-point strip; the whole card is at the outer end; 1 Life is one card. Both mats.
- `the_trash_viewer_shows_every_card`: with a trash of at least 30 cards (walk a long game, or build one), opening it shows a panel holding one card box per trash card, oldest first; at 1280×800 at least 30 show whole with no scrolling; the panel doesn't overlap the top bar, the hand row or the right column; scrolling the panel to its end shows the last card whole inside the panel; Escape closes it; a click on the other pile switches it; Close closes it.
- Update `check()` in `layout.rs` for the new sizes (the Trash is no longer `SMALL`; the "25% taller than before" floors stay true or grow).
- Remove or rewrite the tests that put the trash list in the hand row (`wanted_beside` with a trash, `with_trash_open`, the trash parts of `choices_sit_beside_my_hand`, `the_hand_row_fits_every_window`, `the_wheel_scrolls_a_long_list_sideways`). Keep the sideways wheel test for the tray if a tray can still give way. Say in the report which tests changed and why.
- `don_cards_are_bigger`, `an_arrow_joins_attacker_and_target`, `the_center_prompt_is_centered` and every other app test keep passing, rewritten only where this task changes the promise.

#### Screenshots

At 1280×800, in `scratchpad/e2/shots/`:
- `t11-board.png`: a mid-to-late game: both mats with Characters, 4–5 Life each, a Stage if one comes up, the new outer columns.
- `t11-don.png`: a Cost area with 10 DON!! (some rested) on at least one mat, and DON!! attached to a Leader and a Character.
- `t11-trash.png`: the trash viewer open on a trash of 30 or more cards, unscrolled.
- `t11-trash-end.png`: the same viewer scrolled to its end, if the shot tool can scroll it; skip it and say so if not.
- `t11-tall.png`: the board at 1280×1000, to show the mats and the hand row at a taller window.

Put the seeds and move counts in the report. Add screenshot flags to `shot.rs` if needed (for example `--don N` already exists; a flag that opens the trash viewer and one that scrolls it).

#### Done when

- The app tests and both clippies pass.
- The Bevy-free tests pass. Run `pgrep -f OPTCGSim` first; if it prints anything, leave out the two Python-calling test targets (`optcg_conform --test reveals`, `optcg_simfmt --test log`) and say so.
- `optcg playtest --check-cases` passes.
- `engine/` is under 10 GB.
- The shots exist, and you have looked at each one.
- The README's "Play the test board" covers the new mat (Life up the side, Deck and Trash on the other side, the Cost area in the Leader row with the DON!! deck), the bigger mat cards and DON!!, and the trash viewer (how to open, scroll and close it).

### Task 12: The board, round 5 (Zach's play-test, 2026-11-18)

**Why.** Zach played a short game on the Task 11 board (`engine/playtests/1795046040-buggy_user-vs-rocks.json`, 4 turns, no flags). Zach's words:

> I don't quite like the new don design where it's right next to the leader.
> I also don't like how small the opponents hand is being able to see how many cards they have is useful so I can determine how much counter they might have in hand so I can calculate my swings.
> Would it be better to somewhat mimic how to sim handles it where the hand is off to it's own side instead of under the board?

The lead played one random game in a window of the sim and looked at its screen (`scratchpad/e2/sim-look/turn000_09.png`): both hands sit on the left at full card size (the bot's backs top-left, mine bottom-left); the board is a column in the middle; each mat has three rows, with the DON!! fanned in a row of their own along the mat's outer edge; the two mats meet in the middle. The lead sketched our version and Zach said "Yes, build it". Searching sits in the left column, right above my hand.

Rulings R47–R53 are in the ledger. The rules engine doesn't change, and `optcg_play` should need no change (say so in the report if it does).

**Files:**
- Modify: anything under `engine/crates/app/`.
- Core (`engine/crates/core/`) doesn't change. `engine/crates/play/` only if you find you must; say why.
- Docs: `engine/README.md`, section "Play the test board".
- Never run `cargo fmt` on the whole workspace. Format only the files you change (`rustfmt --edition 2024 <file>`, or `cargo fmt -p optcg_app`).

**Read first:** `crates/app/src/{board_ui.rs,mat.rs,beside.rs,center.rs,trash.rs,card.rs,panel.rs,arrow.rs,arrange.rs,shot.rs,style.rs}`, `crates/app/tests/{layout.rs,ui_tree.rs}`. The Task 11 brief, report and review are in the same folder as this file (`task-11-brief.md`, `task-11-report.md`, `task-11-review.md`); they explain the two-row mat, the mats' own scale, the fanned DON!!, the Life fan and the trash viewer. Look at `shots/t11-board.png` (today's board) and `sim-look/turn000_09.png` (the sim's placement; only the placement idea is used, the look stays ours).

---

#### 1. Three columns (ruling R47)

- **Left column**, top to bottom: the bot's hand (section 2), then the prompt (section 6), then my hand (section 3). It is as narrow as holds two hand-size cards side by side with padding (expect about 160–180 points at 1280×800). It comes out of the table's share of the width; the right column (Card section and Log) keeps its width.
- **Middle:** the two mats, the bot's above mine, meeting in the middle with only a small gap (at most 16 points at 1280×800). The attack arrow (R36) still joins attacker and target.
- **Right column** and the **top bar** don't change.
- **Gone:** the hand row under the board, and the bot-hand line under the top bar ("The bot holds N cards").
- At taller or wider windows nothing overlaps and nothing leaves the window (every window size `layout.rs` checks). Where the extra room goes is your call; say it in the report.

#### 2. The bot's hand (ruling R48)

- At the top of the left column: one card back per card it holds, at hand size (69×95) or larger, side by side while they fit, then overlapping in a row, all inside the column.
- The cards I know (revealed to me) show face up at hand size in place of a back, as today, now with a small "Known" tag on each.
- The count as a big number, at `style::TITLE` size or larger, next to or over the backs, with words: "1 card" or "N cards", plus ", K known" when I know some. This replaces "The bot holds 1 cards".
- With show-everything on, its cards show face up at hand size, as today.
- Hovering a known or shown card shows it in the Card section. Backs show nothing there.

#### 3. My hand (ruling R49)

- At the bottom of the left column, at hand size, with menus as today.
- Side by side while they fit; then each covers part of the one before (the last whole); when a card would show less than 24 points of its own width, the hand goes to two rows. With up to 10 cards at 1280×800, every card shows at least 24 points of its own width, all inside the column, and hover and click reach each one.

#### 4. DON!! get a row of their own (ruling R50)

- Each mat gets back a third row at its outer edge, inside the middle column (between the outer columns): under my Leader row, over the bot's.
- **In that row:** the DON!! deck pile at the end nearer the Life column (left on my mat, right on the bot's), then the Cost area: one DON!! card per DON!! at mat-card size, the active ones upright, then the rested ones sideways, fanned when they don't fit (the last whole), as in R44. The words ("3 active · 7 rested") stay, at `style::SMALL` or larger.
- **The Leader row** now holds the Leader in the middle and the Stage on its right (mine; mirrored on the bot's). Nothing on the Leader's other side.
- **Outer columns** (R42, R45) run the full height of the now three-row mat: on mine Life on the left, the Deck over the Trash on the right; the bot's turned around. Life still fans up the whole column.
- The DON!! peeks keep their bands.
- With 10 DON!! in a Cost area (5 active and 5 rested, and 10 rested): each shows at least 30 points of its own width at 1280×800 and at least 20 at every window `layout.rs` checks; all inside the Cost area's row, clear of the DON!! deck pile, the Leader row and both outer columns. Both mats. (This closes Task 11's minor about thin strips at other windows.)

#### 5. Mat cards fill the new height (ruling R51)

- Still one mat-card size for everything on the mats (Characters, Leader, Stage, cost-area DON!!, Deck, Trash's top card, Life sideways).
- As large as fits at 1280×800, with no zone overlapping another. Expect about 77×106 (two mats of three rows now share the height the hand row, the bot-hand line and the old gap gave back). It must be at least 74×102; if it can't be, stop and say why. Say in the report if it comes out under 77×106.
- The mats' own scale (Task 11) keeps working at other windows; the cap that lets five sideways Characters fit between the outer columns stays.
- Hand cards stay 69×95.

#### 6. The prompt and searching in the left column (ruling R52)

- **The prompt** (everything the strip between the mats holds today: turn and step words, prompt buttons, the battle line, the hidden lists, the resolving card for either seat) moves to the middle of the left column, between the two hands. Its lines are centered in the column.
- **My choices** (the tray of cards I pick from, my put-back, and the resolving card while I decide) sit there too, above my hand, at hand size, two per row, wrapping, with menus like hand cards (as R30 had them beside my hand).
- **Room:** with 5 cards in my hand at 1280×800, a 5-card search (the words, the resolving card, the 5 cards and the buttons) shows whole with no scrolling. Anything bigger scrolls up and down inside the middle part, with `panel.rs`'s scrollbar; the words and the buttons stay in view while the cards scroll, and the last card can be scrolled fully into view.
- **Put-back:** reads left to right, then the next row. Dragging still reorders live (R35), across rows.
- **The bot's choices:** nothing of its effect shows as cards I pick from (R31); its resolving card shows in the same spot at `SHOWN` size or larger.
- The game-over words and buttons sit here too.

#### 7. The trash viewer (ruling R53)

- It now covers the middle column of both mats (between their outer columns, from the top of the bot's mat to the bottom of mine), never the left column, the outer columns, the top bar or the right column. Both Trash piles, both Lives, both Decks, both hands and the prompt with its buttons stay visible and clickable while it's open. (This closes Task 11's minor about the viewer hiding the prompt.)
- At 1280×800 at least 30 cards show whole with no scrolling. Everything else of R46 stays: title, Close, oldest first, hand size, wrapping rows, vertical scroll with the scrollbar, Escape, the same pile closes it, the other pile switches it, a new game or game-over closes it.

#### 8. Clean-up from Task 11's minors

- Remove code the hand row no longer needs (the sideways scroll beside my hand: `SideList`, `SideScroll`, `scroll_sideways`, the give-way constants), unless you reuse it and test it.
- Rename `follow_row_scale` to fit what it keeps.

#### Hidden cards (unchanged)

- With show-everything off, nothing on screen depends on a card Zach can't know. The bot's hand shows backs for every card Zach doesn't know.
- `optcg_play` stays the only code that reads `Game`.
- `ui_tree_has_no_hidden_bot_cards` and `screen_ignores_cards_zach_cant_know` keep passing. You may strengthen them, never weaken them.

#### Tests (write each one failing first, and keep the red output)

- `the_screen_has_three_columns`: over walked games at 1280×800 and at least one taller and one wider window: the bot's hand, the prompt and my hand lie wholly in a left column, left of both mats; the bot's hand above the prompt above my hand; the left column clear of the top bar, the mats and the right column; nothing under my mat but the window's edge (no hand row); the gap between the mats at most 16 points at 1280×800.
- `the_bot_hand_is_easy_to_count`: with 0, 1, 5 and 10 cards: one back (or known face) per card, each at least 69×95, all inside the left column; the count's text says "1 card" / "N cards" and its font is at least `style::TITLE`; known cards carry the tag.
- `my_hand_fits_the_left_column`: with 1, 5, 7 and 10 cards at 1280×800: each shows at least 24 points of its own width, all inside the column; hovering each shows it in the Card section.
- `don_have_a_row_of_their_own`: on both mats, the DON!! deck pile and every cost-area DON!! lie in the outer row, clear of the Leader row and both outer columns; the Leader row holds only the Leader and the Stage. The ten-DON!! floors from section 4 at 1280×800 and at every window `layout.rs` checks (replaces `ten_don_overlap_inside_the_cost_area`).
- `mat_cards_fill_the_height`: at 1280×800, every Character, Leader, Stage, cost-area DON!!, Deck and Trash top card is the same mat-card size, at least 74×102; pin the measured size in the test (replaces `mat_cards_use_the_room`).
- `searching_sits_above_my_hand`: with my tray open (and with a put-back): the resolving card, the tray or put-back cards and the prompt buttons lie in the left column between the bot's hand and my hand, cards at hand size; the 5-and-5 case of section 6 shows whole with no scrolling; with a bigger search, scrolling reaches the last card whole and the buttons stay in view; no mat card is covered. Replaces `choices_sit_beside_my_hand`.
- Put-back across rows: a drag from the first row to the second reorders live and keeps the order on release (extend the existing put-back drag test).
- `the_trash_viewer_shows_every_card`: rewritten for section 7; add that the prompt's buttons and both Trash piles stay visible and clickable while it's open.
- Rewrite, never weaken: `the_center_prompt_is_centered` (now centered in the left column), `the_mat_has_tall_side_columns` (three rows), `life_fans_up_the_side`, `the_table_is_laid_out_as_mats`, `check()`/`check_in` in `layout.rs`, and anything else whose promise this task changes. `don_cards_are_bigger`, `an_arrow_joins_attacker_and_target` and every other app test keep passing. Say in the report which tests changed and why.

#### Screenshots

At 1280×800 unless named, in `scratchpad/e2/shots/`:
- `t12-board.png`: a mid-to-late game: both mats with Characters and DON!!, 4–5 Life each, the bot holding 4 or more cards, my hand of 5 or more.
- `t12-hand.png`: my hand of 9 or 10 cards (two rows), and the bot's of 7 or more.
- `t12-search.png`: my tray open on a search of 5 cards with 5 cards in my hand, unscrolled.
- `t12-putback.png`: a put-back of 3 or more cards.
- `t12-don.png`: a Cost area with 10 DON!! (some rested) on at least one mat, and DON!! attached to a Leader and a Character.
- `t12-attack.png`: an attack with the arrow and the battle line.
- `t12-trash.png`: the trash viewer open on a trash of 30 or more cards, unscrolled.
- `t12-tall.png`: the board at 1280×1000.

Put the seeds and move counts in the report. Add screenshot flags to `shot.rs` if needed.

#### Done when

- The app tests and both clippies pass.
- The Bevy-free tests pass. Run `pgrep -f OPTCGSim` first. Zach's training run holds the sim for several hours, so expect it to print something: then leave out the two Python-calling test targets (`optcg_conform --test reveals`, `optcg_simfmt --test log`) and say so. Never start the sim.
- `optcg playtest --check-cases` passes.
- `engine/` is under 10 GB.
- The shots exist, and you have looked at each one.
- The README's "Play the test board" covers the three columns (both hands on the left with the bot's count, the prompt and searching between them), the DON!! row, and where the trash viewer opens; nothing in it still describes the hand row or the Cost area beside the Leader.
