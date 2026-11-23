# Rust Engine E1 (faithful core, Rocks + Buggy) Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** A Rust rules engine in `engine/` that plays Rocks vs Buggy by the official rules, reads card effects from the sim's effect data, gives each seat only its own view and seeded "copy as a seat sees it", and replays Zach's 24 saved games plus ~1,000 recorded sim games with no unexplained differences.

**Architecture:** One Cargo workspace with five parts:

| Part | What it does |
|---|---|
| `optcg_cards` | Loads card data and text, decks, and the coverage table. |
| `optcg_core` | Rules state machine, effect interpreter, views, seat copies, random bot, saved games. |
| `optcg_simfmt` | Translator to and from the sim's JSON and log lines. |
| `optcg_conform` | Replay test. |
| `optcg` | Command-line tool. |

A small Python recorder in `engine/tools/` records sim games through the existing `optcg_ai` server. It uses one new bridge flag that is off by default. Nothing in the existing pipeline changes behaviour.

**Tech stack:**
- Rust 1.99 (Homebrew), edition 2024.
- Crates: serde, serde_json and flate2 (already in the local cargo cache), plus clap. Downloads from crates.io are allowed; list every crate added in the ledger.
- Python 3.12 via `uv` (the project's `python/` env), and the existing C# bridge (`bridge/`, built by `scripts/make_sim_copy.sh`).

**Spec:** `docs/superpowers/specs/2026-11-13-rust-engine-design.md` (approved by Zach 2026-11-14). Read it before any task. This plan covers milestone **E1** in detail; E2–E6 are outlined at the end.

## Global Constraints

- **No git.** Zach has no repo for this: never commit, never ask about merging. Where the skill says "commit", update the ledger `docs/superpowers/plans/2026-11-14-rust-engine-e1-ledger.md` (task, files, test counts, deviations).
- **Paths:**
  - New code only in `engine/`.
  - The Python package changes only additively: `Decision.forced` in Task 10.
  - The bridge gets one flag, off by default (Task 10).
- **Never write** to `~/Downloads/1.44a_Mac`, `~/Downloads/1.45a_Mac` or `~/Library/Application Support/com.Batsu.OPTCGSim`.
- **Sim availability:** run `pgrep -f OPTCGSim` before any sim use (building the sim copy, sim tests, recording). If it prints anything, stop and ask Zach.
- **Runs:** `runs/rocks_v3`, `runs/hunter_v1` and every other run are read-only.
- **Network:**
  - Crates from crates.io: allowed, no need to ask.
  - The official Comprehensive Rules and official Q&A from the public official site: allowed.
  - Nothing else leaves the Mac. Discord rulings are only looked up one card at a time in a browser where Zach is signed in. E1 doesn't need them; ask Zach for the channel link if a ruling is missing.
- **Disk:**
  - `engine/` stays under 10 GB (check with `du -sh engine`).
  - Recordings are gzipped under `engine/recordings/` with a 1 GB cap.
- **Official rules win over the sim.** Every deliberate difference gets an entry in `engine/docs/differences.md` and the same id in `engine/docs/known_differences.json`. Entries are `"status": "provisional"` until Zach reviews them.
  - Ruling sources, best first: Comprehensive Rules > official Q&A > Discord ruling > the sim.
  - Each entry cites its source and date.
- **Unknown settings refuse the card, never approximate.** A card whose effect data uses any setting not yet implemented is refused at deck load. The refusal names the missing settings.
- **Typed fields mean implemented ones.** A setting gets a typed field in `optcg_cards` in the same task that implements its behaviour in `optcg_core`.
- **Write our own code.** Use the decompiled sim code (`~/Work/optcg-recon/decompiled-1.45a/`, made in Task 1, and the 1.44a copy next to it) only to learn behaviour. Don't transcribe it line by line.
- **Stable replays.**
  - Random numbers come only from `optcg_core::rng::Rng` (our own xoshiro256** seeded by SplitMix64), never from an external crate, so saved games replay the same across library updates.
  - Replays and retries never change the deck order, life cards or draw order (Zach's rule).
- **Uids:** card ids follow the sim's numbering.
  - Leader: seat 0 is `1`, seat 1 is `-1`.
  - Deck cards: seat 0 gets `10, 20, …` in decklist order; seat 1 gets the negatives.
  - Imported tables keep their recorded uids.
- **Hidden cards:** views never show a uid or card id for a card the viewer doesn't know.
- **Plain language** in every doc, report and message to Zach. Zach uses they/them.
- **Test commands:**
  - Rust: `cd engine && cargo test --workspace -q`
  - Python: `cd python && uv run pytest ../engine/tools -q`
  - Sim tests: `cd python && uv run pytest tests/sim/<file> -m sim -q`

## Review Focus

Each of these failure modes has its test in the task named.

1. **Hidden-card identity leaking through ids or random numbers.**
   - Uids are assigned in decklist order, so a uid shown for a hidden card reveals which card it is.
   - A seat copy that keeps the real random state replays Zach's real future draws.
   - Expected: views drop uids of unknown cards, and seat copies re-deal identities and reseed.
   - Test: `seat_copy_hides_uid_identity_and_reseeds` (Task 3).
2. **The deck runs out in the middle of an effect** (Alvida's draw 2 with 1 card left).
   - Expected: the loss is applied at the rules check the Comprehensive Rules name, not halfway through a step.
   - Test: `deck_out_during_effect_ends_at_rule_check` (Task 7).
3. **An effect plays a 6th Character into a full field** (Alvida, C&M, Buggy's leader, P-084).
   - Expected: the same trash-one-to-make-room choice as a normal play (sim phase `Action_SelectingDeploySwap`).
   - Test: `effect_deploy_into_full_field_asks_for_swap` (Task 7).
4. **Old records judged by new rules.** Games 1000000–05 left attached DON!! out of field power and lack `power_on_owners_turn` and effect `targets`.
   - Expected: those differences are normalised, never counted as engine failures, and never hide a real power mismatch.
   - Test: `normalize_v1_power_matches_correct_old_power` (Task 9).
5. **A recorded option the engine has no name for** (a sim button not seen in Zach's games, such as `TopDeckToBottom`).
   - Expected: that game is reported as a failure naming the button, the run carries on with the next game, and nothing panics.
   - Test: `unknown_sim_button_is_reported_not_panicking` (Task 11).

---

### Task 1: Reference material and the differences files

**Files:**
- Create: `data/rules/` (fetched documents, as saved, plus `.txt` extractions and `SOURCES.md`)
- Create: `~/Work/optcg-recon/decompiled-1.45a/` (ILSpy output)
- Create: `engine/docs/differences.md`, `engine/docs/known_differences.json`

**Interfaces:**
- Produces:
  - `data/rules/comprehensive_rules.txt`
  - `data/rules/qa/<set>.txt` for sets OP06, OP08, OP09, OP16, OP17, ST25, ST33, EB05 and P (whatever Q&A the official site publishes for them)
  - `known_differences.json`: a JSON array of objects. Each has these keys:
    - `id` (`"D001"`…)
    - `kind`, one of `offered_not_allowed`, `picked_no_effect`, `left_rules`, `bridge_doesnt_list`, `rule_fix`, `card_fix`, `reading` (our reading of an open rule; excuses nothing)
    - `title`, `cards` (list of card ids), `source`, `date`
    - `status`, `"provisional"` or `"approved"`

- [ ] **Step 1: Fetch the rules.**
  - Open `https://en.onepiece-cardgame.com/rules/` and save the current Comprehensive Rules document into `data/rules/`.
  - From the official site's rules or Q&A pages, save the official Q&A for the sets listed above.
  - Extract each to `.txt` with a local tool. Use the `anthropic-skills:pdf` skill if they are PDFs; `pdftotext` isn't installed.
  - Write `data/rules/SOURCES.md`: one line per file with URL, version or date printed in the document, and fetch date.
- [ ] **Step 2: Verify.** Run `wc -l data/rules/*.txt data/rules/qa/*.txt`. Expected: comprehensive_rules.txt has hundreds of lines, and every listed set either has a file or a SOURCES.md line saying the site publishes none.
- [ ] **Step 3: Decompile sim 1.45a** (reads the original, writes only to optcg-recon):
  `DOTNET_ROOT=/opt/homebrew/opt/dotnet/libexec DOTNET_ROLL_FORWARD=Major ~/.dotnet/tools/ilspycmd -p -o ~/Work/optcg-recon/decompiled-1.45a ~/Downloads/1.45a_Mac/OPTCGSim.app/Contents/Resources/Data/Managed/Assembly-CSharp.dll`
  Expected: a `GameplayLogicScript.cs` there (about 34,000 lines). Note in the ledger any change against the 1.44a copy in `DoV3ActionStep`, `CanUseV3ActionStep` or `CheckCardIsViableTargetV3` (`diff` the two files).
- [ ] **Step 4: Write the differences files.**
  - `engine/docs/differences.md`: a short intro (what an entry is, the source ranking, provisional vs approved), then one `## D001 …` section per entry.
  - Seed it with the three differences already known:
    - **D001** `offered_not_allowed`: Buggy's leader OP09-042 ability offered without 5 DON!!. The bridge already filters it; the entry covers the raw sim.
    - **D002** `offered_not_allowed`: Attack offered with no reachable target.
    - **D003** `bridge_doesnt_list`: ordering the cards placed at the deck bottom (OP09-056, OP09-057, OP06-058).
  - Put the same three ids in `known_differences.json`.
- [ ] **Step 5: Ledger.** Record the files fetched, the 1.45a diff notes, and D001–D003.

### Task 2: Workspace and the card loader with coverage

**Files:**
- Create: `engine/Cargo.toml` (workspace: `crates/cards`, `crates/core`, `crates/simfmt`, `crates/conform`, `crates/cli`; edition 2024; `[profile.dev] debug = "line-tables-only"` to keep the build folder small)
- Create: `engine/crates/cards/{Cargo.toml,src/lib.rs,src/def.rs,src/v3.rs,src/settings.rs,src/deck.rs,src/text.rs,src/testing.rs}`
- Test: `engine/crates/cards/tests/load.rs`

**Interfaces:**
- Produces (crate `optcg_cards`):
  - `pub struct CardIdx(pub u16)`, which is Copy, Eq, Hash, Ord.
  - `pub enum CardKind { Leader, Character, Event, Stage }`, from sim `cardType` 0..3.
  - `pub enum Color { Red, Green, Blue, Purple, Black, Yellow }`, from sim `cardColors` 0..5.
  - `pub struct CardDef`, with fields:
    - `id: String, name: String, kind: CardKind`
    - `cost: i8, power: i32, counter: i32, life: u8`
    - `colors: Vec<Color>, categories: Vec<u16>, attribute: u8, extra_names: Vec<String>`
    - `actions: Vec<v3::Action>, legacy_only: bool`
    - `unsupported: BTreeSet<String>, text: Option<CardText>`
  - `pub struct CardText { name, category, types: Vec<String>, attribute: Vec<String>, effect, trigger }`, from `card_text.jsonl`.
  - `CardDb` methods:
    - `pub fn load(dump: &Path, text: &Path) -> Result<CardDb, LoadError>`
    - `pub fn idx(&self, id: &str) -> Option<CardIdx>`
    - `pub fn def(&self, i: CardIdx) -> &CardDef`
    - `pub fn len(&self) -> usize`
    - `pub fn version(&self) -> String`, an FNV-1a hash of the two files' bytes, in hex.
  - `pub mod v3`, the typed V3 structures: `Action { desc, proc: Proc, steps: Vec<Step> }` and `Step { details: Details, targets: Vec<Target>, effect: Effect }`. In this task `Proc`, `Details`, `Target` and `Effect` are empty structs; Tasks 5–8 add fields.
  - `pub fn settings_of(raw_action: &serde_json::Value) -> BTreeSet<String>`. It returns every non-default leaf as `"<section>.<Field>"`:
    - sections are `proc`, `details`, `target`, `effect`, `effect.Choices`
    - default means `false`, `0`, `""`, `null`, `-1`, an empty list, and `GrantEffect.rid == -2`
    - `InternalDesc`, `InternalDescription`, `Description`, `temp` and `ButtonText` are text, never settings
  - `pub fn convert(raw_action: &Value) -> (v3::Action, BTreeSet<String>)` returns the typed action plus the settings it could not consume. `CardDef.unsupported` is the union over the card's actions. A card with any legacy `cardActions` gets `"legacy.cardActions"`.
  - Decks:
    - `pub struct Deck { name: String, leader: CardIdx, cards: Vec<CardIdx> }` (50 cards, decklist order)
    - `pub fn load_deck(path: &Path, db: &CardDb) -> Result<Deck, DeckError>` reads `NxCARDID` lines, leader first
    - `pub fn check_deck(deck: &Deck, db: &CardDb) -> Result<(), Unsupported>`, with `pub struct Unsupported { pub cards: BTreeMap<String, BTreeSet<String>> }` whose Display lists "CARD: setting, setting…" lines
  - `pub mod testing`:
    - `pub fn real_db() -> Arc<CardDb>` loads `../../data/` relative to `CARGO_MANIFEST_DIR`.
    - `pub fn test_db(extra_jsonl: &str) -> Arc<CardDb>` builds synthetic cards from inline `ID\t{json}` lines for rules tests.

- [ ] **Step 1: Write failing tests** in `tests/load.rs`:
  - `loads_whole_dump`: `len() == 2940`.
  - `alvida_stats`: `def(idx("EB05-021"))` has kind Character, cost 9, power 7000, counter 1000.
  - `text_joined`: EB05-021's `text.effect` starts with `"[On Play] Draw 2 cards"`.
  - `settings_of_alvida`: EB05-021's settings include `"proc.OnPlay"` and `"effect.DrawCards"`, and exclude `"proc.Description"`.
  - `rocks_buggy_settings_total`: the union over the 30 Rocks + Buggy cards has between 95 and 110 settings. Record the exact number in the ledger.
  - `deck_loads`: `load_deck("decks/rocks.txt")` has leader OP17-039 and 50 cards.
  - `nothing_supported_yet`: `check_deck(rocks)` is `Err`, and its Display names `OP17-039`.
- [ ] **Step 2: Run** `cd engine && cargo test -p optcg_cards -q`. Expected: fails to compile (crate empty).
- [ ] **Step 3: Implement** the workspace and `optcg_cards` with the interfaces above. Parse the dump line by line (`ID\t{json}`, take `cardDefinition`) with serde_json `Value`, then fill `CardDef`.
- [ ] **Step 4: Run** the same command. Expected: all pass.
- [ ] **Step 5: Ledger.** Record the crate list, the settings total, and `du -sh engine/target`.

### Task 3: Game state, random numbers, knowledge, views and seat copies

**Files:**
- Create: `engine/crates/core/{Cargo.toml,src/lib.rs,src/ids.rs,src/rng.rs,src/state.rs,src/knowledge.rs,src/view.rs,src/copy.rs,src/setup.rs}`
- Test: `engine/crates/core/tests/{rng.rs,setup.rs,seat_copy.rs}`

**Interfaces:**
- Consumes: `optcg_cards::{CardDb, CardIdx, Deck}`.
- Produces (crate `optcg_core`):
  - Basic types:
    - `pub type Uid = i32`
    - `pub enum Seat { P0, P1 }` with `other()` and `index() -> usize`
    - `pub enum ZoneKind { Deck, Hand, Characters, Leader, Stage, Life, Trash }`
  - `rng::Rng` (Clone):
    - `new(seed: u64)`, `next_u64()`, `below(n: u32) -> u32`
    - `shuffle<T>(&mut self, xs: &mut [T])` (Fisher–Yates)
  - `knowledge::Knowledge { identity: bool, position: bool }`, kept per card per seat. Rules:
    - A shuffle of a zone clears both flags for its cards, for both seats.
    - A card in a public zone is known to both seats.
  - `state::Game`, which is `#[derive(Clone)]` and holds `Arc<CardDb>`, so a clone is cheap.
    - `pub fn zone(&self, seat: Seat, z: ZoneKind) -> Vec<(Uid, CardIdx)>`, top or left first
    - `pub fn card(&self, uid: Uid) -> &CardState`
    - `pub fn don(&self, seat: Seat) -> DonCounts { deck: u8, active: u8, rested: u8 }`
    - `pub fn turn(&self) -> u32`, `pub fn turn_player(&self) -> Seat`
  - `setup::new_game(db: Arc<CardDb>, decks: [Deck; 2], first: Seat, seed: u64) -> Game`. It:
    - assigns uids (Global Constraints)
    - shuffles each deck with the game's `Rng`
    - deals 5 cards to hand
    - stops at the first mulligan decision, for the first player
    - places life later, after both mulligans, as many cards as the leader's life value, per the Comprehensive Rules
    - doesn't run `check_deck`: `Game::new` does, in Task 4.
  - `view::SeatView`, with the same fields as `python/optcg_ai/infofilter.py::SeatView`: seat, phase, turn, my_turn, counter_amount, me, opp, my_hand, opp_known_hand, my_pool, opp_pool. Hidden cards appear only as counts. `Game::view(&self, seat) -> SeatView`, which is `PartialEq + Debug`.
  - `copy`:
    - `Game::seat_copy(&self, seat: Seat, seed: u64) -> Game`
    - `Game::full_copy(&self) -> Game`, which is the only way to get an omniscient copy
    - `seat_copy` algorithm (uids stay with their slots):
      1. For each owner, list the slots in hidden zones (hand, deck, face-down life) whose identity `seat` doesn't know.
      2. Build that owner's pool: their decklist (+ leader) minus every card `seat` can account for. That means all public cards plus known hidden ones.
      3. Shuffle the pool with `Rng::new(seed)`.
      4. Assign the pool to the slots in order.
      5. Set the copy's game `Rng` to `Rng::new(seed ^ 0x9E3779B97F4A7C15)`.

- [ ] **Step 1: Write failing tests.**
  - `rng.rs`:
    - `same_seed_same_stream`: two `Rng::new(7)` give equal first 100 `next_u64`.
    - `below_in_range`.
    - `shuffle_is_permutation`.
  - `setup.rs`, using `testing::real_db()` with rocks and buggy_user:
    - `new_game_deals_five`: each hand has 5 cards and each deck 45.
    - `uids_follow_sim_scheme`: the seat-0 leader is 1, seat-1 is -1, seat-0 deck uids are `{10..=500 step 10}`, seat-1 the negatives.
    - `seeded_setup_is_reproducible`: seed 3 twice gives equal `zone(P0, Deck)`.
  - `seat_copy.rs`, over 200 positions. Each position comes from `new_game(seed)`, plus up to 40 uniformly random legal actions once Task 4 lands. Until then, use setup positions only and mark the extended loop `#[ignore]` with a note to un-ignore it in Task 4.
    - `seat_copy_view_unchanged`: `copy.view(s) == game.view(s)` for both seats.
    - `seat_copy_preserves_card_multisets`: each owner's 51 cards across all zones are the same multiset as the original.
    - `seat_copy_keeps_known_cards`: a card with identity known to `s` keeps its card and slot.
    - `seat_copy_varies_unknown_cards`: over 50 seeds, at least one unknown opponent hand slot holds more than one distinct card id, when the pool has more than one distinct id.
    - `seat_copy_is_deterministic`: `seat_copy(s, 9)` twice gives equal zones.
    - `seat_copy_hides_uid_identity_and_reseeds` (Review Focus 1):
      - `SeatView` serialised to JSON contains no uid of a card unknown to `s`;
      - the copy's `Rng` output differs from the original's;
      - over 50 seeds, the card at the original's top-of-deck uid for the opponent varies.
- [ ] **Step 2: Run** `cargo test -p optcg_core -q`. Expected: compile failure.
- [ ] **Step 3: Implement** the files above. Zones are `Vec<Uid>` per player per zone, and `CardState { uid, card: CardIdx, owner: Seat, rested, face_up, don: u8, sick, silenced, known: [Knowledge; 2] }` sits in a `Vec` indexed by a dense slot (keep a uid → slot map). Aim for a table of a few kilobytes so copies stay cheap.
- [ ] **Step 4: Run** the same command. Expected: all pass (the extended loop ignored).
- [ ] **Step 5: Ledger.**

### Task 4: Turn structure, main phase, events and "why not"

**Files:**
- Create: `engine/crates/core/src/{actions.rs,phase.rs,events.rs,whynot.rs,rules/mod.rs,rules/turn.rs,rules/main.rs,rules/checks.rs,testing.rs}`
- Test: `engine/crates/core/tests/{turn.rs,main_phase.rs}`

**Interfaces:**
- Consumes: Task 3.
- Produces:
  - Actions:
    - `pub enum Action { Button { kind: ButtonKind, choice: i8 }, Deploy(Uid), Activate { card: Uid, choice: u8 }, Attack(Uid), AttachDon(Uid), EndTurn, Pick(Uid) }`, with Eq, Hash and Debug.
    - `pub enum ButtonKind { StartingHandKeep, StartingHandMulligan, ResolveAttack, NoBlocker, SelectFriendlyTargets, SelectEnemyCharacters, SelectTargets, Cancel, FinalizeTopDeck, V3Choice, Trigger, NoTrigger, UseV3OnPlay }`, with `sim_name(&self) -> &'static str` (exact sim spelling, for example `"StartingHand_Keep"`) and `from_sim_name(&str) -> Option<ButtonKind>`.
  - `pub enum Phase { Mulligan, Main, AttackTarget, BeforeBlocker, Blocker, Counter, LifeTrigger, DeploySwap, EndTurnEqualDon }`, with `sim_name()` returning, in order: `Start_WaitOnMulliganChoice`, `PlayerTurn_Action`, `Attack_SelectingTarget`, `Attack_BeforeBlocker`, `Attack_WaitOnBlocker`, `Attack_WaitOnCounters`, `Life_ActivateTrigger`, `Action_SelectingDeploySwap`, `EndTurnEqualDon`.
  - Decisions:
    - `pub struct Decision { actor: Seat, phase: Phase, options: Vec<Action>, labels: Vec<String> }`
    - `Game::decision(&self) -> &Decision`, recomputed after each `apply`
    - Every point where a player could choose is a decision, including single-option ones.
  - Applying moves:
    - `Game::apply(&mut self, a: &Action) -> Result<Vec<Event>, Illegal>`, where `Illegal` carries `why_not`'s reason
    - `Game::why_not(&self, a: &Action) -> Option<WhyNot { rule: &'static str, text: String }>`. Examples: `"not_enough_don"`, `"summoning_sick"`, `"rested"`, `"not_your_turn"`, `"field_full"`.
  - `Game::outcome(&self) -> Option<Outcome { winner: Seat, reason: EndReason }>`, with `pub enum EndReason { LifeOut, DeckOut, Concede }`.
  - `Game::new(db, decks, first, seed) -> Result<Game, Unsupported>`: `check_deck` on both decks, then `setup::new_game`.
  - `pub enum Event`, with at least `Drew { seat, uid }`, `Moved { uid, from: ZoneKind, to: ZoneKind, visible_to: [bool; 2] }`, `DonAdded { seat, n }`, `DonAttached { target, n }`, `Played { uid }`, `Rested { uid }`, `TurnStarted { seat, turn }`, `PhaseChanged(Phase)`, `GameOver(Outcome)`. Plus `Event::describe(&self, g: &Game, viewer: Seat) -> String` in plain English, never naming a card the viewer doesn't know.
  - `testing::Scenario`, a builder for rules tests:
    - `Scenario::new(db: Arc<CardDb>, leaders: [&str; 2])`
    - `.turn(n, seat)`, `.hand(seat, &[&str])`, `.deck(seat, &[&str])` (top first), `.life(seat, &[&str])` (top first), `.field(seat, &[&str])` (active, not summoning-sick), `.trash(seat, &[&str])`, `.don(seat, active, rested, deck)`
    - `.build() -> Game`, at the turn player's main phase, skipping coverage checks
    - `testing::uid(g: &Game, seat, ZoneKind, id: &str) -> Uid`, which returns the first match

- [ ] **Step 1: Write failing tests** with `test_db` vanilla cards (no effects). Check every number against `data/rules/comprehensive_rules.txt`; if the rules say otherwise, the rules win and the test changes, with a note in the ledger.
  - `turn.rs`:
    - **Mulligan:**
      - `mulligan_first_player_decides_first`: options are `[Button StartingHandKeep, Button StartingHandMulligan]`, actor is `first`.
      - `mulligan_redraws_five_once`.
    - **Opening turns:**
      - `life_placed_after_mulligans`: 5 life cards for a 5-life leader.
      - `first_player_no_draw_turn_one`.
      - `don_phase_gives_one_then_two`: the first player's first turn gets 1 DON!!, every later turn gets 2, and never more than the 10 in the DON!! deck.
    - **Refresh:** `refresh_returns_attached_don_and_untaps`.
    - `end_turn_passes_turn`.
  - `main_phase.rs`:
    - **Deploy:**
      - `deploy_needs_cost_in_active_don`: `Deploy(uid)` is offered only with enough active DON!!, and rests that many.
      - `why_not_deploy_not_enough_don` returns rule `"not_enough_don"`.
      - `deploy_sixth_character_asks_swap`: phase `DeploySwap`, options are `Pick` of each of the 5 characters, and the picked one goes to trash.
      - `summoning_sick_cannot_attack`.
    - `attach_don_moves_one_active_don`: `AttachDon(target)` once per DON!!.
    - `events_describe_hides_unknown_cards`: an opponent's `Drew` describes as "drew a card".
    - **Deck out:**
      - `deck_out_loses` per the Comprehensive Rules wording (test the exact moment the rules give).
      - `deck_out_during_effect_ends_at_rule_check`: write it now as `#[ignore]`; Task 7 un-ignores it.
  - Un-ignore the extended loop in `tests/seat_copy.rs`, using a uniform-random choice over `decision().options`.
- [ ] **Step 2: Run** `cargo test -p optcg_core -q`. Expected: the new tests fail.
- [ ] **Step 3: Implement** `actions.rs`, `phase.rs`, `events.rs`, `whynot.rs`, `rules/turn.rs`, `rules/main.rs`, `rules/checks.rs` (win/loss rule checks) and `testing.rs`. Effects don't exist yet: cards behave as vanilla.
- [ ] **Step 4: Run** the same command. Expected: all pass (the deck-out-during-effect test ignored).
- [ ] **Step 5: Ledger.**

### Task 5: Battle

**Files:**
- Create: `engine/crates/core/src/rules/battle.rs`, `engine/crates/core/src/rules/life.rs`, `engine/crates/core/src/keywords.rs`
- Modify: `engine/crates/cards/src/v3.rs`, which adds `Proc.passive: bool` and `Effect.blocker: bool`
- Test: `engine/crates/core/tests/battle.rs`

**Interfaces:**
- Consumes: Tasks 3–4.
- Produces:
  - `keywords::has_blocker(g: &Game, uid) -> bool`. In this task it's unconditional passives only; Task 8 adds conditions.
  - The battle flow, as phases: `Attack(uid)` → `AttackTarget` (`Pick` target) → `BeforeBlocker` (when-attacking effects, from Task 6) → `Blocker` (`Pick` blocker or `Button NoBlocker`) → `Counter` (`Pick` hand card with a counter value, repeatable, then `Button ResolveAttack`) → damage → for each life card taken, `LifeTrigger` (`Button Trigger` / `Button NoTrigger`) when the card has a trigger.
  - Readers for tests and the translator: `Game::power(uid) -> i32`, `Game::cost(uid) -> i8` and `Game::hand_counter(uid) -> i32`.
    - `power` is the current power the sim's `CardPower(go, CardOwnersTurn(go))` reports: attached DON!! add +1000 each only on the owner's turn.
    - `hand_counter` is the counter value as the sim's `CardsCounterAmount` reports it.
  - `Game::attacker()` and `Game::defender()`, each `-> Option<Uid>`.

- [ ] **Step 1: Write failing tests** (`test_db`; numbers checked against the rules file):
  - **Targets:**
    - `attack_targets_leader_or_rested_characters`: with no `Rush` and nothing rested, the only `AttackTarget` option is the opposing leader.
    - `no_attack_offered_without_target` (D002): the sim offers it, we don't.
  - **Blocking:**
    - `blocker_redirects_and_rests`.
    - `no_blocker_button_always_offered`.
  - **Counters:**
    - `counter_adds_hand_counter_and_trashes_card`.
    - `resolve_attack_compares_power`: attacker ≥ defender KOs a character or deals 1 damage to a leader.
  - **Damage:**
    - `leader_damage_moves_top_life_to_hand`.
    - `life_trigger_prompt_only_for_trigger_cards`.
    - `zero_life_damage_loses`.
  - `don_power_only_on_owners_turn`: a character with 2 DON!! shows power + 2000 on its owner's turn and base power on the other turn.
- [ ] **Step 2: Run.** Expected: failures.
- [ ] **Step 3: Implement** `battle.rs`, `life.rs` and `keywords.rs`, plus the two typed fields in `v3.rs` (Global Constraints: a typed field means implemented).
- [ ] **Step 4: Run.** Expected: all pass.
- [ ] **Step 5: Ledger.**

### Task 6: Effect queue, triggers, step flow, targeting and prompts

**Files:**
- Create: `engine/crates/core/src/effects/{mod.rs,queue.rs,procs.rs,steps.rs,targets.rs,prompts.rs}`
- Modify: `engine/crates/cards/src/v3.rs` (the fields below)
- Test: `engine/crates/core/tests/{effect_flow.rs,cards_simple.rs}`

**Interfaces:**
- Consumes: Tasks 3–5. Reference for behaviour:
  - `~/Work/optcg-recon/notes/effects-engine.md` §1–2
  - the 1.45a `GameplayLogicScript.cs`, at `QueueUpV3ActionDetailed`, `CheckPendingActions`, `StartUsingV3Action`, `DoV3ActionStep`, `CanUseV3ActionStep`, `SetupPendingActionTargets`, `CheckCardIsViableTargetV3` and `V3NextStep`
- Typed fields added in this task:
  - `Proc`: `on_play`, `activate_main`, `on_attack`, `on_opponent_attack`, `on_ko`, `trigger`, `counter`, `my_leader_attacks`, `my_leader_attacked`, `your_turn`, `opponent_turn`, `once_per_turn`, `hand_x_or_less`, `available_don`, `leader_name_required: Vec<String>`, `leader_category_required: Vec<u16>`
  - `Details`: `required`, `no_cancel`, `confirm_action`, `end_after_step`, `full_targets_required`, `has_previous_targets`, `hand_x_or_less`, `hand_x_or_more`, `opp_hand_x_or_more`, `available_don`, `board_less_than_cost_x`, `top_deck_count_or_more`, `top_deck_has_category`
  - `Target`: `target_count`, `hand_card`, `deployed_character`, `leader`, `trash_card`, `top_deck_card`, `friendly_only`, `enemy_only`, `auto_self`, `auto_all_matching_targets`, `cost_or_less`, `cost_or_more`, `cost_zero`, `original_cost_or_less`, `combined_cost_x_or_less`, `only_categories`, `only_colors`, `only_names`, `not_names`, `only_types`, `no_duplicate_names`, `second_cost_or_less_check_prev_target`
  - `Effect`: `draw_cards`, `trash_card`, `choices: Vec<Choice { button_text, jump_to_step }>`
- Produces:
  - **The queue.** It holds `pending: Vec<PendingEffect>` and `active: Option<ActiveEffect>`. An effect queued while another one resolves waits until that one ends, including its "Then" steps. With more than one pending, the turn player picks the order (sim `action_choices`, offered as `Pick(1_000_000 + i)`).
  - **Prompts as decisions:**
    - picking targets is `Pick(uid)`, then a confirm `Button` (`SelectFriendlyTargets` / `SelectEnemyCharacters` / `SelectTargets`, choice 0)
    - `V3Choice` choice n for `effect.choices`
    - `Cancel` where the sim offers it on an unpaid optional effect. Choose the button kind the way the sim does; `effects-engine.md` §2 and `SetupPendingActionTargets` show how.
  - `Event::EffectStarted { uid, action: u8 }` and `Event::EffectEnded { uid }`.

- [ ] **Step 1: Write failing tests.**
  - `effect_flow.rs`, with `test_db` synthetic V3 cards:
    - `on_play_queues_after_current_effect_finishes`: an effect that plays a card with On Play resolves its own "Then" step first.
    - `two_pending_turn_player_orders`.
    - `required_step_unmet_ends_action`.
    - `up_to_targets_allow_zero`.
    - `once_per_turn_blocks_second_use`.
    - `cancel_unpaid_optional_returns_to_main`, with the main-phase options unchanged.
  - `cards_simple.rs`, with `real_db()` and `Scenario`; each test cites the card's line in `data/card_text.jsonl`:
    - `card_op16_051_draws_2_only_with_5_or_less_in_hand`, checked at hands of 5 and 6.
    - `card_op17_052_adds_blue_cost0_event_from_trash`, offering only OP17-055 and OP17-056 from a trash that also holds a non-event.
    - `card_op17_045_kyo_on_play_draws_1`.
    - `card_op17_040_newgate_on_play_draws_1`.
- [ ] **Step 2: Run.** Expected: failures.
- [ ] **Step 3: Implement** the `effects/` files and the typed fields. The step loop follows the sim's order: check step conditions, set up targets or a prompt, run the effect, move to the next step, or end on `end_after_step` or an unmet `required`.
- [ ] **Step 4: Run.** Expected: all pass.
- [ ] **Step 5: Ledger**, listing each sim behaviour adopted and any rule that differs, as a new provisional D-entry.

### Task 7: Effect actions (zone moves, looks at the top deck, plays, DON!! costs, choices)

**Files:**
- Create: `engine/crates/core/src/effects/{actions.rs,topdeck.rs,deploy.rs,costs.rs,order.rs}`
- Modify: `engine/crates/cards/src/v3.rs`
- Test: `engine/crates/core/tests/{effect_order.rs,cards_buggy.rs,cards_rocks.rs}`

**Interfaces:**
- Consumes: Task 6.
- Typed `Effect` fields added: `send_to_hand`, `send_to_deck_bottom`, `deploy_character`, `don_tap` (rest N DON!! as a cost), `buff_power`, `buff_combat_power`, `silence` (negate), `rest_self`, `trash_self`, `start_top_deck`, `start_top_deck_from_trash`, `top_deck_to_deck_bottom`, `top_deck_to_deck_top`, `reveal_top_deck_to_opponent`, `force_opponent`, `gain_unblockable`, `cant_attack`, `field_cant_attack`, `cant_play_any_characters_to_field`.
- Produces:
  - `effects::order::FLAG_ORDER: &[&str]`, the order in which effect flags in one step run, taken from 1.45a `DoV3ActionStep`.
  - **The deck-bottom ordering prompt** (D003). Options are `Pick(uid)` ("this one goes next to the bottom") for each remaining card, plus `Button FinalizeTopDeck` ("keep the rest as laid out").
  - `deploy::play_from_effect`, which reuses Task 4's swap prompt when the field is full.
  - **Knowledge updates.** Every look or reveal updates `Knowledge` in the same step:
    - cards a player looks at (a top-deck look): identity known to that player
    - cards placed back on top or bottom: identity and position known to the player who placed them
    - a revealed card (Mr.3's pick, Rocks's revealed top card): identity known to both
    - its hand entry keeps that knowledge until it leaves the hand

- [ ] **Step 1: Write failing tests.**
  - **`effect_order.rs`:**
    - `flag_order_matches_sim`: `FLAG_ORDER` lists the implemented flags in the order they appear in 1.45a `DoV3ActionStep`. Write the expected list in the test from the decompiled file, with line numbers in a comment.
    - `two_flags_one_step_run_in_sim_order`: a synthetic step with `draw_cards` and `trash_card` draws first.
    - `effect_deploy_into_full_field_asks_for_swap` (Review Focus 3).
    - `deck_out_during_effect_ends_at_rule_check` (Review Focus 2; un-ignore it from Task 4).
    - `revealed_pick_known_to_opponent`: after OP09-056 reveals a card into hand, `view(opponent).opp_known_hand` contains it.
    - `looked_cards_known_only_to_looker`: after OP17-050 looks at 2, the looker's seat copy keeps those 2 in place, and the opponent's seat copy re-deals them.
  - **`cards_buggy.rs`**, one test per card behaviour, named `card_<id>_<behaviour>`:
    - **EB05-021 (Alvida):** draws 2; plays up to 1 {Cross Guild} Character of cost ≤ 8 from hand; then no Character can be played this turn. When attacking: negate up to 1 opposing Character this turn (`silenced` true).
    - **ST25-003 (Crocodile & Mihawk):** draw 2, trash 1, then play up to 1 {Cross Guild} Character of cost ≤ 4.
    - **OP09-056 (Mr.3):** look at 4; reveal up to 1 {Cross Guild} or "Baroque Works"-type card other than Mr.3 into hand; then the ordering prompt for the rest to the bottom.
    - **OP09-057 (Cross Guild event):** the same look and order. Its Trigger activates the [Main] effect.
    - **OP09-042 (Buggy leader):** offered only with ≥5 active DON!! and a card in hand (D001). It rests 5 DON!!, trashes 1, and plays up to 1 {Cross Guild} Character from hand.
    - **OP09-051 (Buggy):** puts up to 1 opposing Character on the deck bottom, then puts itself on the bottom unless you have 5 Characters of cost ≥ 5.
    - **OP16-056 (Mr.3):** trash itself: draw 2, and up to 1 opposing Character of cost ≤ 9 can't attack until the end of the opponent's next End Phase.
    - **OP06-058 (Gravity Blade Raging Tiger):** up to 2 Characters of cost ≤ 6 to the bottom, in a chosen order. Its Trigger is up to 1 of cost ≤ 5.
    - **OP09-048 (Mihawk):** On Play draw 2, trash 1.
    - **P-084 (Buggy):** On Play plays up to 1 {Cross Guild} Character of cost ≤ 6 from hand.
  - **`cards_rocks.rs`:**
    - **OP17-039 (Rocks leader):** when attacking, may trash 1; reveal the top card; draw 2 if its type includes "Rocks Pirates".
    - **OP08-051 (Buckin):** Your Turn, On Play: up to 1 [Edward Weevil] +2000 this turn.
    - **OP17-050 (Streusen):** look at 2, reorder, top or bottom, then draw 1.
    - **OP17-054 (Stussy):** On Play: up to 1 opposing Character of base cost ≤ 6 can't attack until the end of the opponent's next End Phase. Activate: rest 3 DON!! and this card: the same lock on any opposing Character.
    - **OP17-046 (Gloriosa):** On Play: up to 1 Character of cost ≤ 5 to the owner's deck bottom.
    - **EB05-028 (Boa Hancock):** the opponent trashes 4, only if they hold ≥ 9.
    - **OP17-049 (Linlin):** On Play: Linlin's opponent chooses one: Linlin's owner draws 2, or the opponent trashes 2 from their own hand. The choice prompt goes to the opponent. On Opponent's Attack, Once Per Turn: trash 1, and up to 1 of your Leader/Characters gets +1000 this battle.
    - **OP17-048 (Shiki):** Rush: Character. When Attacking or On Opponent's Attack, Once Per Turn: trash 1 "Rocks Pirates" card, and up to 1 opposing Character −3000 this turn.
    - **OP17-118 (Rocks character):** On Play draw 1 and play up to 2 {Rocks Pirates} cards with different names and total cost ≤ 9.
    - **OP17-055 (event):** Main: rest 1 DON!!, and up to 1 [Rocks.D.Xebec] gains Unblockable this turn. Counter: +2000 this battle to a "Rocks Pirates" Leader/Character.
    - **OP17-056 (event):** Main: rest 5 DON!!, and return up to 1 Character of cost ≤ 6 to its owner's hand. Counter: the same +2000.
- [ ] **Step 2: Run.** Expected: failures.
- [ ] **Step 3: Implement** the `effects/` files and fields. Where the sim's data does something the card text forbids, add a hand-written fix under `engine/crates/core/src/effects/fixes.rs`, keyed by card id, plus a `card_fix` D-entry.
- [ ] **Step 4: Run.** Expected: all pass.
- [ ] **Step 5: Ledger**, with the new D-entries.

### Task 8: Passives, conditions, replacement ("instead") effects and turn history

**Files:**
- Create: `engine/crates/core/src/effects/{passives.rs,replace.rs,history.rs}`
- Modify: `engine/crates/core/src/keywords.rs`, `engine/crates/cards/src/v3.rs`
- Test: `engine/crates/core/tests/{passives.rs,cards_passive.rs}`

**Interfaces:**
- Consumes: Tasks 5–7.
- Typed fields added:
  - `Proc`: `active`, `rested`, `ally_base_cost_or_more`, `ally_cost_count`, `field_is_only_counterless`, `my_hand_trashed`, `only_opp_actions`, and the replacement flags `pre_ally_bounce`, `pre_ally_category`, `pre_ally_deck_bottom`, `pre_ally_ko_effect_only`, `pre_ally_send_to_bottom_life`, `pre_ally_send_to_top_life`, `pre_ally_trash`, `pre_bounce`, `pre_deck_bottom`, `pre_ko_effect_only`, `pre_send_to_bottom_life`, `pre_send_to_top_life`, `pre_trash`.
  - `Effect`: `blocker` (conditional now), `rush_characters`, `passive_cost_change`, `passive_power_change`, `passive_cant_attack`, `hand_cost_change`, `hand_counter_change`, `opponent_can_only_attack_my_name`.
- Produces:
  - **Passives.** They're evaluated on demand from the current table; nothing is cached across actions. Their results feed `Game::power`, `Game::cost`, `Game::hand_counter`, `keywords::has_blocker` and attack legality.
  - **`history`** is per-turn flags such as "a card in this player's hand was trashed by an effect this turn". They're cleared at turn start.
  - **`replace`.** When a Character would leave the field by an opponent's effect, the eligible "instead" effects are offered as an optional prompt to its owner before the removal.

- [ ] **Step 1: Write failing tests.**
  - **`passives.rs`** (synthetic): `passive_recomputed_after_condition_change`. A conditional +cost turns off when the condition stops holding.
  - **`cards_passive.rs`** (real cards):
    - **ST25-001 (Alvida):** +1 cost with ≥2 Characters of base cost ≥5. On Play, with a [Buggy] leader: draw 3, trash 2.
    - **ST25-002 (Cabaji):** Blocker and +1 cost with ≥2 Characters of base cost ≥5. +5000 on the opponent's turn.
    - **ST25-005 (Mohji):** the same Blocker/+1 cost condition. On K.O., with a [Buggy] leader and ≤3 cards in hand: draw 1.
    - **OP09-048 (Mihawk):** Blocker. **OP17-046 (Gloriosa):** Blocker.
    - **ST33-004 (Borsalino):** −3 cost in hand only during a turn in which a card in your hand was trashed by an effect (not by a counter or the normal rules).
    - **OP17-118 (Rocks character):** +2000 counter in hand only if all your Characters lack a counter.
    - **P-084 (Buggy):** can't attack. With a [Buggy] leader, Characters of cost 3 or 4 can't attack.
    - **OP17-044 (Captain John):**
      - with a "Rocks Pirates" leader and John rested, the opponent's attack targets are only John;
      - Activate: rest John, draw 1, trash 1.
    - **OP17-045 (Kyo):** when a Character of yours would be removed by an opponent's effect, an optional prompt: trash 2 from hand instead. The character stays.
    - **ST25-003 (Crocodile & Mihawk):** Once Per Turn, the same for a {Cross Guild} Character, trash 1 instead.
    - **OP17-040 (Newgate):** Once Per Turn, when a "Rocks Pirates" leader attacks or is attacked: trash 1, leader +3000 this battle.
    - `coverage_rocks_buggy_complete`: `check_deck` is `Ok` for `decks/rocks.txt` and `decks/buggy_user.txt`.
    - `coverage_refuses_luffy`: `check_deck` is `Err` for `decks/luffy_rg.txt`, with a non-empty settings list for at least one card.
- [ ] **Step 2: Run.** Expected: failures.
- [ ] **Step 3: Implement.**
- [ ] **Step 4: Run** `cargo test --workspace -q`. Expected: all pass.
- [ ] **Step 5: Ledger.**

### Task 9: The translator (sim tables, sim actions, sim log lines)

**Files:**
- Create: `engine/crates/simfmt/{Cargo.toml,src/lib.rs,src/export.rs,src/import.rs,src/actions.rs,src/seat_rules.rs,src/log.rs,src/version.rs}`
- Test: `engine/crates/simfmt/tests/{export.rs,actions.rs,version.rs,log.rs}`

**Interfaces:**
- Consumes: `optcg_core` (all of the above). Format reference:
  - `bridge/StateWriter.cs`, `bridge/GameAction.cs`, `bridge/ActionEnumerator.cs` and `bridge/GameDriver.cs`
  - `python/optcg_ai/reveals.py` (RZ1 format and the reveal lines)
  - `python/optcg_ai/imitation.py::correct_old_power`
- Produces (crate `optcg_simfmt`):
  - **Export and import:**
    - `pub fn export_state(g: &Game) -> Value`. It has exactly StateWriter's keys: `turn`, `turn_player`, `actor`, `phase`, `counter_amount`, `power_on_owners_turn` (always `true`), `effect` (`{card, step, targets}` or null), `attacker`, `defender`, `shown`, `action_choices` and `players`.
      - Each player has `leader`, `characters`, `stage`, `hand` (each card with `counter`), `life`, `trash`, `deck`, `don_deck`, `don_active` and `don_rested`.
      - Each card has `uid`, `id`, `power`, `cost`, `rested`, `face_up`, `don`, `sick` and `silenced`.
    - `pub fn import_start(db: Arc<CardDb>, table: &Value, first: Seat, seed: u64) -> Result<Game, ImportError>`, for a mulligan-phase table: the recorded uids, deck order, hands and DON!!.
    - `pub fn resync_hidden(g: &mut Game, table: &Value) -> Result<(), ImportError>`. It sets the deck and life order of both seats to the table's, which must be a permutation of the same uids.
  - **Actions:**
    - `pub fn to_sim_action(g: &Game, a: &Action) -> Value`, using the bridge's keys (`kind`, `button`, `choice`, `card`, `target`). Effect-order picks use handle `1_000_000 + i`.
    - `pub fn from_sim_action(g: &Game, v: &Value) -> Result<Action, TranslateError>`. `TranslateError::UnknownButton(String)` is one of its variants.
  - **Seat rules:**
    - `pub struct SeatRules { pub ai: bool, .. }`
    - `filter(&self, g: &Game, options: &[Action]) -> Vec<Action>`. For an AI seat it drops `Pick`s at the deck-bottom ordering prompt (D003) and abilities just cancelled.
    - `observe(&mut self, a: &Action, cancelled: bool)`. A cancelled ability isn't re-offered until a non-ability, non-cancel action, as in `GameDriver.TrackCancelledAbility`.
    - `auto(&self, options: &[Action]) -> Option<Action>`. For an AI seat it returns the single option, which the bridge plays without sending.
  - **Record versions:** `pub enum RecordVersion { V1, V2, V3 }`.
    - `state_version(state: &Value) -> RecordVersion`: V1 lacks `power_on_owners_turn`, V2 has it without hand `counter`, V3 has both.
    - `normalize(state: &Value, v: RecordVersion) -> Value`: applies `correct_old_power` for V1, drops `effect.targets` for V1, and drops hand `counter` for V1 and V2.
  - **Log lines:** `pub fn log_lines(g: &Game, events: &[Event], seq: &mut u32) -> Vec<String>`.
    - It writes RZ1 move records `RZ1|seq|owner|cardId|oz|os|dz|ds|vp|ve|tapped|powDelta|costDelta`. Owner 1 is seat 0; zones are 0 deck, 1 hand, 2 characters, 3 life, 6 trash, 7 stage, 8 leader, plus DON!! records as the sim writes them.
    - It also writes the English lines RevealTracker reads ("[You]/[Opponent] … reveal …" with `link="ID"` markup) and "Attach N Don to X" lines.
    - `RZ1|CHK` lines are optional and not compared.

- [ ] **Step 1: Write failing tests**, using `real_db()` and the 24 unique saved games (dedupe `runs/*/human_games/*.json` by file hash):
  - **`export.rs`:**
    - `import_then_export_first_table_matches`: for each game, export after `import_start(moves[0].state)` equals `normalize(moves[0].state)` on every key.
    - `export_keys_exact`: the key sets equal StateWriter's.
  - **`actions.rs`:**
    - `every_recorded_action_round_trips`: every action in every recorded decision goes `from_sim_action` → `to_sim_action` back to itself, given the engine state at that decision. Until Task 11 provides replayed states, build the round trip against a state rebuilt by the replay helper and mark the test `#[ignore]`; Task 11 un-ignores it.
    - `button_names_exact`: every `ButtonKind::sim_name` appears verbatim in the sim's `ButtonChoiceType.cs`.
  - **`version.rs`:**
    - `versions_detected`: 1000000–05 are V1, 1000006–11 are V2, 1000012 and later are V3.
    - `normalize_v1_power_matches_correct_old_power` (Review Focus 4): for 20 V1 states, compare against the output of `python/optcg_ai/imitation.py::correct_old_power`. Generate a fixture JSON once with a small Python one-liner into `engine/crates/simfmt/tests/fixtures/v1_power.json`.
  - **`log.rs`:**
    - `rz1_format_parses_like_reveals_py`: the engine's lines for a draw, a play and a trash split into 14 fields with the right owner and zone codes.
    - `attach_line_text_matches_sim`: "[You] Attach 2 Don to Buggy [<mark><link=\"OP09-042\">OP09-042</link></mark>] (2 Total)", matching the shape in game 1000006's log.
- [ ] **Step 2: Run** `cargo test -p optcg_simfmt -q`. Expected: failures.
- [ ] **Step 3: Implement.**
- [ ] **Step 4: Run.** Expected: all pass (the round trip ignored).
- [ ] **Step 5: Ledger.**

### Task 10: Gap-free sim recordings (bridge flag + recorder)

**Files:**
- Modify: `bridge/BridgeArgs.cs`, which adds `-optcgSendForced` → `SendForced`
- Modify: `bridge/GameDriver.cs`, where the `actions.Count == 1` branch sends the decision when `SendForced`
- Modify: `python/optcg_ai/protocol.py`, which adds `forced: bool = False` to `Decision`
- Create: `engine/tools/record_sim_games.py`, `engine/tools/test_record_sim_games.py`
- Test (sim): `python/tests/sim/test_send_forced.py`

**Interfaces:**
- Consumes:
  - `optcg_ai.server.BridgeServer` and `Matchup`
  - `optcg_ai.workers.WorkerPool` and `install_decks`
  - `optcg_ai.selfplay.SelfPlayPolicy` and `AgentRegistry` (agent name `"random"` gives `RandomAgent`)
  - `optcg_ai.agents.NetAgent` and `optcg_ai.model.load_net`
  - `optcg_ai.cards.CardDB` and `load_deck`
- Produces:
  - **The bridge flag.** With `-optcgSendForced`, a single-option decision is sent with `"forced": true` and the bridge waits for the reply. Without the flag nothing changes.
  - **`RecordingPolicy(inner: Policy, out_dir: Path, cap_bytes: int)`** wraps `inner` and forwards every call, including forced decisions, so `inner`'s reveal tracking still sees every log line.
    - It writes `out_dir/<game>.json.gz` at `end_game`. The file has the saved-game keys (`game`, `human_seat: null`, `first`, `decks`, `winner`, `reason`, `moves`) plus `"source": "sim-1.45a-recorder"` and `"agents"`.
    - Each move is `{by, step, actor, state, log, actions, chosen, forced}`, with `by` equal to the agent name.
    - Aborted games are not written.
    - Once `out_dir` reaches `cap_bytes`, it writes nothing more and logs it once.
  - **`main(argv)`** takes `--games 1000 --random-share 0.5 --workers 4 --out engine/recordings --cap-gb 1 --rocks-ckpt runs/rocks_v3/checkpoints/rocks@latest.pt --buggy-ckpt runs/rocks_v3/checkpoints/buggy_user@latest.pt`.
    - Seats alternate every game, and `first` alternates every two games.
    - The first `random_share × games` are `("random","random")`, the rest are the two nets.
    - Workers launch with `extra_args=["-optcgMaxDecisions", "1500", "-optcgSendForced"]`.
    - It refuses to start if `pgrep -f OPTCGSim` finds a process.

- [ ] **Step 1: Write failing Python tests** in `engine/tools/test_record_sim_games.py`, with fake `Decision` and `GameEnd` objects and a stub inner policy:
  - `writes_gz_with_all_moves_including_forced`.
  - `inner_sees_forced_decisions`.
  - `aborted_game_not_written`.
  - `stops_at_cap`.
  - `matchups_alternate_seats_and_first`.
  - In `python/tests/test_protocol.py`, add `decision_forced_defaults_false`: decoding a decision without `forced` gives `False`.
- [ ] **Step 2: Run** `cd python && uv run pytest ../engine/tools tests/test_protocol.py -q`. Expected: the new tests fail.
- [ ] **Step 3: Implement** the Python side and the bridge flag.
- [ ] **Step 4: Run** the same command. Expected: pass. Then run the full unit suite, `cd python && uv run pytest -q`. Expected: the same pass count as before plus the new tests; record both numbers in the ledger.
- [ ] **Step 5: Sim test.**
  1. Write `python/tests/sim/test_send_forced.py::forced_decisions_are_sent`: 2 games with the flag, using the sim conftest harness; some decisions have `forced` true with one action; sent decisions equal `GameEnd.decisions + GameEnd.forced`.
  2. Add `no_flag_unchanged`: without the flag, no decision is forced.
  3. Run `pgrep -f OPTCGSim`, which must be empty, then `scripts/make_sim_copy.sh`, then `cd python && uv run pytest tests/sim/test_send_forced.py -m sim -q`. Expected: pass.
  4. Run the existing sim suite `uv run pytest tests/sim -m sim -q`. Expected: the same results as recorded in the last ledger (31 passed, 2 skipped).
- [ ] **Step 6: Record.** Run `uv run python ../engine/tools/record_sim_games.py --games 1000` in the background (it takes about 20–40 minutes at ~3,000 games/h). Expected: about 1,000 `.json.gz` files, `du -sh engine/recordings` under 1 GB, and no aborted games beyond a handful (note the count).
- [ ] **Step 7: Ledger.**

### Task 11: The replay test runner

**Files:**
- Create: `engine/crates/conform/{Cargo.toml,src/lib.rs,src/load.rs,src/replay.rs,src/gaps.rs,src/differences.rs,src/report.rs,src/main.rs}`
- Test: `engine/crates/conform/tests/{load.rs,replay.rs,differences.rs}`

**Interfaces:**
- Consumes: `optcg_simfmt::*`, `optcg_core::*`, `optcg_cards::*`.
- Produces:
  - **Loading:** `pub fn load_games(paths: &[PathBuf]) -> Vec<RecordedGame>`.
    - It reads `.json` and `.json.gz` files and dedupes by content hash.
    - `RecordedGame { source, first: Seat, decks: [String; 2], human_seat: Option<Seat>, moves: Vec<RecordedMove> }`.
    - `RecordedMove { by, step, actor: Seat, state: Value, log: Vec<String>, actions: Vec<Value>, chosen: usize, forced: bool }`.
  - **Replaying:** `pub fn replay(db: Arc<CardDb>, g: &RecordedGame, diffs: &Differences) -> GameReport`. For each recorded move:
    1. **Fill the gap.** When the move's `step` skips numbers, or the engine's current decision isn't the recorded one, apply AI-seat `SeatRules::auto` moves. Then apply moves parsed by `gaps::from_log(&g, &move.log)` (the "Attach N Don to X" lines and their RZ1 DON records). Only then search: `gaps::search(&g, &target_state, max_depth = 6)`, breadth-first over legal actions, comparing normalised exported tables.
    2. **Compare the options.** The multiset of `to_sim_action` over `SeatRules::filter(options)` must equal the recorded `actions`.
    3. **Compare the table.** `normalize(export_state)` must equal `normalize(state)`.
    4. **Compare reveals.** RevealTracker-equivalent known-in-hand from the engine's log lines must equal that from the recorded lines. Port `reveals.py` to `conform::reveals` and test the port against the Python on recorded logs.
    5. **Apply the pick.** Use `from_sim_action(actions[chosen])`. After shuffles, `resync_hidden` with the next recorded table.

    Any mismatch is first checked against `diffs`. A matching difference is counted under its id, and the kinds `left_rules` and `picked_no_effect` behave as the spec says. An unmatched one becomes `GameReport.failure` and that game stops.
  - **`GameReport`:** `{ source, decisions: u32, matched: u32, excused: BTreeMap<String, u32>, not_compared: u32, left_rules: Option<(u32, String)>, failure: Option<Mismatch> }`, where `Mismatch { decision: u32, step: u32, what: MismatchKind, expected: Value, got: Value }` and `MismatchKind { Options, Table, Reveals, Translate, Gap, Panic }`.
  - **Differences:** `Differences::load(json: &Path) -> Result<Differences, DiffError>`.
    - `differences::MATCHERS: &[(&str, fn(&MatchCtx) -> bool)]`, one Rust matcher per id.
    - Loading fails unless the JSON ids, the `MATCHERS` ids and the `## Dxxx` headings in `differences.md` are the same set.
  - **The binary** `optcg-conform --games <glob>... --diffs engine/docs/known_differences.json --out engine/reports/conform-<YYYY-MM-DD-HHMM>`.
    - It writes `.md` (plain-language summary first, then a per-game table, then each failure's first mismatch side by side) and `.json`.
    - It exits with 1 if any game has an unexplained failure.

- [ ] **Step 1: Write failing tests.**
  - **`load.rs`:**
    - `dedupes_copied_saved_games`: 36 files give 24 games.
    - `reads_gz`: a temp gz copy of 1000006 loads with 154 moves.
  - **`differences.rs`:**
    - `ids_agree_across_three_places`.
    - `missing_matcher_fails_load`.
  - **`replay.rs`:**
    - `first_saved_game_first_decision_matches`.
    - `gap_filled_from_attach_lines`: game 1000006 steps 9→11 is bridged by the parsed "Attach 2 Don to Buggy".
    - `excused_difference_counted_not_failed`: inject D002 on a doctored record.
    - `unknown_sim_button_is_reported_not_panicking` (Review Focus 5): a doctored record with button `"TopDeckToBottom"` gives `failure.what == Translate` and the run continues.
    - `panic_in_engine_is_caught_per_game`: use `std::panic::catch_unwind`, which gives `MismatchKind::Panic`.
  - Un-ignore `every_recorded_action_round_trips` in simfmt.
- [ ] **Step 2: Run** `cargo test -p optcg_conform -q`. Expected: failures.
- [ ] **Step 3: Implement.**
- [ ] **Step 4: Run** `cargo test --workspace -q`. Expected: all pass.
- [ ] **Step 5: Ledger.**

### Task 12: Random bot, saved games, bench and the command-line tool

**Files:**
- Create: `engine/crates/core/src/{bot.rs,save.rs}`
- Create: `engine/crates/cli/{Cargo.toml,src/main.rs}` (binary `optcg`)
- Test: `engine/crates/core/tests/{bot.rs,save.rs}`, `engine/crates/cli/tests/cli.rs`

**Interfaces:**
- Consumes: Tasks 3–9.
- Produces:
  - `bot::RandomBot::new(seed: u64)` and `choose(&mut self, view: &SeatView, options: &[Action]) -> usize`. It sees only its own view.
  - `save::SavedGame { engine_version: String, cards_version: String, seed: u64, first: Seat, decks: [String; 2], choices: Vec<u32> }` (deck file text and option indices).
    - `SavedGame::replay(&self, db: Arc<CardDb>) -> Result<Game, ReplayError>`.
    - `ReplayError::VersionMismatch` is raised when `cards_version` differs.
    - JSON serde.
  - `optcg` subcommands:
    - `bots --games N --seed S --decks rocks,buggy_user [--save-dir DIR]`. It plays N games with a 1,500-decision cap. A capped game counts as a hang, and it exits with 1 if any game hangs or panics. It prints games/s.
    - `bench --seconds 10`. It measures steps/s (random play), `full_copy`/s and `seat_copy`/s on mid-game positions, and writes `engine/reports/bench-<stamp>.md`.
    - `coverage --deck PATH`. It prints "playable" or the missing settings per card.
    - `replay --file SAVED.json`. It replays and prints the outcome.

- [ ] **Step 1: Write failing tests.**
  - `bot_games_end`: 200 seeded bot games all reach `outcome()` within 1,500 decisions.
  - `saved_game_replays_identically`: play a seeded bot game, save it, replay it, and the final `export_state` is equal.
  - `replay_refuses_other_cards_version`.
  - `cli_coverage_luffy_lists_missing`: run `optcg coverage --deck ../decks/luffy_rg.txt`; stdout contains "missing" and at least one `proc.` or `effect.` setting.
- [ ] **Step 2: Run.** Expected: failures.
- [ ] **Step 3: Implement.**
- [ ] **Step 4: Run** `cargo test --workspace -q`, then `cargo run --release -p optcg -- bots --games 10000 --seed 1 --decks rocks,buggy_user`. Expected: exit 0 with no hangs, and games/s printed.
- [ ] **Step 5: Run** `cargo run --release -p optcg -- bench --seconds 10`. Expected: a report with three numbers. Copy them to the ledger and the shared notes folder for the main chat: `~/Library/Application Support/Claude/side-session-notes/local_07c61be0-0a7b-49de-8078-0926c2538b53/rust-engine-speed.md`.
- [ ] **Step 6: Ledger.**

### Task 13: E1 acceptance (replay everything, fix test-first, report to Zach)

**Files:**
- Modify: whatever the mismatches point at (each fix adds a failing test first)
- Modify: `engine/docs/differences.md`, `engine/docs/known_differences.json`
- Create: `engine/README.md` (build, test, conform, bots, bench, coverage, disk clean-up)
- Create: `engine/reports/E1-<stamp>.md` (for Zach)
- Modify: `docs/roadmap.md` (one line: the engine, its spec and plan, E1 status)

- [ ] **Step 1: Run the full replay.** `cd engine && cargo run --release -p optcg_conform -- --games '../runs/*/human_games/*.json' 'recordings/*.json.gz' --diffs docs/known_differences.json --out reports/conform-<stamp>`. Expected at first: some failures.
- [ ] **Step 2: Work through the failures.** For each one, take the most common first mismatch kind first:
  1. Find the cause in the sim's behaviour and the rules text.
  2. Decide engine bug vs. rule difference:
     - **Engine bug:** write a failing unit or card test that reproduces it in `optcg_core`, fix it, and run `cargo test --workspace -q`.
     - **Deliberate rule difference** (the rules and the sim disagree): add a provisional D-entry with its source in both files and its matcher. Never add an entry just to make a game pass.
     - **A sim button or phase the engine has no name for** (`Translate` failures): add the `ButtonKind` or `Phase` variant with its exact sim spelling, its behaviour, and a test for that prompt.
  3. Rerun Step 1.
  4. Keep a tally per round in the ledger.
- [ ] **Step 3: Check that it's done.** The replay command exits 0 for all 24 saved games and all recorded games, with zero unexplained failures. `optcg bots --games 10000` exits 0. The seat-copy tests pass. Bench numbers are recorded. `optcg coverage` refuses `luffy_rg.txt`.
- [ ] **Step 4: Check disk.** `du -sh engine` must be under 10 GB. If over, `cargo clean -p` the largest debug artefacts and note it.
- [ ] **Step 5: Write `engine/reports/E1-<stamp>.md` for Zach**, in plain language:
  - what was replayed and how much matched
  - every D-entry with a one-line explanation, marked "provisional, needs your OK"
  - speed figures
  - what the coverage refusal looks like
  - what E2 (his test board) needs from him
- [ ] **Step 6: Update `docs/roadmap.md`** with one line and the ledger. Tell Zach that E1 is done, link the report, and ask him to review the D-entries.

---

## Later milestones (outline; each gets its own plan when E1 is accepted)

- **E2: Zach's short test.** A Bevy app crate `engine/crates/app` (Bevy pinned to the latest stable at the start). It's a plain board drawn from `SeatView`:
  - clickable `decision().options` with labels
  - the event log and `why_not` text
  - the show-everything toggle (test games only)
  - Zach vs `RandomBot`, either deck and seat, choice of first player

  Done when Zach plays and signs off. Every bug he finds becomes a failing test plus a replay case.
- **E3: Look-ahead support.** A `engine/crates/py` crate built with pyo3 + maturin, with these calls:
  - `Game.new` and `Game.from_sim_table(table, known)`, which needs a mid-game import at counter and block decisions plus the seat's known cards from RevealTracker
  - `legal_actions`, `apply` and `seat_copy(seat, seed)`
  - `full_copy_for_judge_and_tests`
  - `step_many(games, actions)` and `outcome`

  Includes the "nothing hidden survives" test for imported tables and speed through Python. The main chat owns the look-ahead method.
- **E4: AI on the engine.** An `engine/crates/worker` binary speaking `protocol.py` to `BridgeServer`:
  - a backend switch in `workers.py` and the scripts
  - the app as a human-seat worker for `play.py`
  - the side-by-side check (1,000 games per engine, within 2 standard errors, with differences tallied)
- **E5: The rest of the app.** Replays with the toggle, step back and retry (same deck, life and draw order), and the AI's view of your spot.
- **E6: The judge.** Its own design.
- **Ongoing card batches:** Luffy and Robin, then the meta decks, then the old effect format. Each batch is recorded with sim games for its decks.
