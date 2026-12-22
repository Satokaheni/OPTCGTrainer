# Rust engine E3: look-ahead support — Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** Give the training session's look-ahead a Python module, `optcg_engine`, that follows Zach's live sim game in the engine and hands out seeded seat copies of it, plus new engine games, batch stepping and speed figures.

**Architecture:** First the latent hand-card leak is fixed in core, because seat copies are what it threatens. Then the replay test's machinery becomes an incremental `Follow` in `optcg_conform` that takes one decision at a time, and the replay test itself is rewritten to run on it. A `SimGame` in `optcg_simfmt` wraps a `Game` with the sim's format: decision dicts, the bridge's automatic moves and the log lines since the last call. A thin pyo3 crate, `engine/crates/py`, exposes `Follow` and `SimGame` to Python as `Follower`, `FullGame` and `GuessedGame`.

**Tech Stack:** Rust 2024 workspace (`engine/`), pyo3 (abi3, Python 3.12) and maturin from crates.io, pytest from the training venv (read only).

**Spec:**
- `docs/superpowers/specs/2026-11-13-rust-engine-design.md` (E3 row of Milestones, "Plugging into training", "Who knows what"), approved by Zach on 2026-11-14.
- `docs/superpowers/specs/2026-11-21-lookahead-design.md`, section "What it needs from the engine (E3)". This is the binding list. It replaces the engine spec's E3 line about rebuilding from sim tables.
- The names agreed with the training session (E2 ledger, 2026-11-21) and the hidden-info rule (E2 ledger, 2026-11-22). The training side's Phase B (`docs/superpowers/plans/2026-11-21-lookahead.md`, "Phase B") is written against these names.

## Global Constraints

- **No git.** Never run any git command, for any reason. `~/Work/optcg-ai` is a shared repo with other sessions' work. Every worker brief says so. There are no commit steps.
- **Never run `cargo fmt`** in any form. Format only the lines you write, by hand, in the style around them.
- **Files:** change only files under `engine/` and this plan's ledger. `python/`, `bridge/` and `runs/` don't change. Never write to `~/Downloads/1.44a_Mac`, `~/Downloads/1.45a_Mac`, `~/Downloads/1.45b_Mac` or `~/Library/Application Support/com.Batsu.OPTCGSim`. Never edit `engine/playtests/`.
- **Never install anything into `python/.venv`.** The training session installs the wheel there itself with `uv pip install`. The engine side's Python tests run the venv's interpreter and pytest read-only, with the wheel unpacked under `engine/target/`.
- **Network:** crates.io only (pyo3, maturin and their dependencies). List every crate added in the README and the ledger. Nothing else leaves the Mac.
- **Sim:** don't start it. Run `pgrep -f OPTCGSim` before any test that calls Python through `optcg_ai`, and skip those if a sim is running.
- **Disk:** `engine/` stays under 10 GB. Check `du -sh engine` after each build. Past 9.5 GB, stop and tell the lead.
- **Commands** run from `engine/`, always with `nice -n 10`. Build the app only with `--release`.
- **Hidden information:** the look-ahead's normal calls never reach a full table or a full copy. `GuessedGame` has no name starting with `full_` and no table. `FullGame` has no plain `decision` and no `copy`. Seat-copy seeds come only from the caller.
- **Agreed Python names (keep them exactly):** module `optcg_engine`; `CardDb.load()`; `Follower(db, deck0, deck1, first, start)` with `sync(decision)`, `apply(action)`, `restart(decision)`, `seat_copy(seat, seed)` and `full_table()`; `GuessedGame` with `decision()`, `apply(index)`, `winner()` and `copy()`; `FullGame` with `new(db, deck0, deck1, first, seed)`, `from_sim_table(db, deck0, deck1, table, first, seed)`, `full_decision()`, `full_table()`, `full_copy()`, `apply(index)`, `winner()` and `seat_copy(seat, seed)`; `step_many` and `bench`; the errors `DeckRefused`, `TableRefused` and `IllegalMove`. Deck arguments are deck texts (`NxCARDID` lines), not names.
- **Additions this plan makes to the agreed names (ruling R1, below):** `Follower(..., human_seat=None)` as a keyword, `FollowStatus.at_decision`, and a module function `seat_view(game, seat)`. The lead tells the training session before Task 5 starts.
- **Decision dicts** have exactly the keys `state`, `actions`, `actor` and `log`: the table as `optcg_simfmt::export_state` writes it, the actions in the sim's action format after that seat's option rules and in the sim's order, the actor's seat index, and the sim's log lines since the last call. `None` once the game is over. Both seats of a `FullGame` or `GuessedGame` use the AI-seat rules.
- **The repo will be public** (training session, 2026-11-27). Nothing under `engine/` may name the ranked replay site, hold Zach's email or name a player. No file under `engine/` holds an absolute home path: use paths relative to `engine/`. Today `engine/` has none of these, and the final check (Task 8) greps for all of them.
- **Writing:** code comments are short, and only where the why isn't obvious. Docs and reports to Zach use plain language. Zach uses they/them.
- **Workers** never dispatch subagents.

## Rulings made while planning

- **R1. Three small additions to the agreed names.** (1) `Follower` needs the person's seat: the replay test's option rules differ by seat (`SeatRules::new(ai)`), and the agreed signature can't say which seat is Zach's. It's a keyword with a default, so the agreed positional call still works. (2) `FollowStatus.at_decision` is false when the sim asks something the engine skips under an entry (a "recorded-only" decision, such as D016's prompt). Then there's no engine decision to copy, and `seat_copy` refuses. None of Zach's 24 saved games has one (D016, D018, D020 and D021 are 0 there). (3) `seat_view(game, seat)` returns the engine's own view, so "a seat copy's view equals the game's view" can be tested through Python without `optcg_ai`. Cost if wrong: the training session adjusts one constructor call and ignores two names.
- **R2. The follower is the replay test, run one decision at a time.** The look-ahead design asks for this. Today's replay reads later recorded moves in several places (listed in Task 2). Live, those moves haven't arrived. So the follow defers each such judgment to the sync that brings the move it needs. The acceptance test is strict: all three replay sets give the same report bodies when driven through the follow. Cost if wrong: Task 2 is the plan's largest task.
- **R3. The Python layer is thin.** The logic lives in `optcg_simfmt::SimGame` and `optcg_conform::Follow`, tested with `cargo test`. `crates/py` only converts types, releases the GIL and turns panics into Python errors. pytest covers the Python surface.
- **R4. A person's put-back on the new bridge (E2 carry-over) needs a sim game Zach plays.** No recording made after 2026-11-14 has a person's seat. Task 7 replays one once it exists. Until then, a person's put-back is followed the way the replay handles old recordings: its order is read from the next table.

## Review Focus

1. **A Rocks decision in the middle of an effect** (30% of Rocks's choices in Zach's games, including 73 counter and 72 block decisions) gets a seat copy at that exact decision, with the record's actor and actions. Test in Task 5: `test_all_24_saved_games_stay_followed_and_copyable`.
2. **A seat copy taken at the other seat's put-back or [Trigger] prompt** hides the cards it can't see. Two games that differ only in those cards give equal copies. Test in Task 3: `seat_copies_at_a_put_back_and_a_trigger_prompt_hide_the_real_cards`.
3. **Used from a worker thread**, with long calls releasing the GIL, because the look-ahead runs off the bridge's event loop. Tests in Task 4: `test_games_work_from_a_worker_thread`; Task 6: `test_long_calls_release_the_gil`.
4. **A deck or table the engine refuses** raises a named error, never a panic or a silent fallback. The cases are a card that isn't text-checked, a table holding a card outside the decks, and a mid-effect table. Tests in Task 4: `test_deck_refused_names_the_cards`, `test_a_table_card_outside_the_decks_is_refused`, `test_a_mid_effect_table_is_refused`.
5. **A bad index, or a move on a finished game,** raises `IllegalMove`. Test in Task 4: `test_bad_indices_and_finished_games_raise_illegal_move`.

---

### Task 1: The hand-card leak

**Files:**
- Modify: `engine/crates/core/src/state.rs` (`Game::move_card` / `Game::land`, ~289-336)
- Test: `engine/crates/core/src/state.rs` (its `#[cfg(test)]` module, next to the knowledge tests at ~630-695)

**Interfaces:**
- Consumes: `Knowledge`, `CardState.known`, `ZoneKind::is_open`.
- Produces: no new public API. `move_card` gains the rule below, so seat copies, views and the board follow from it.

**The rule** (training session, at Zach's request, E2 ledger 2026-11-22). It applies when a card leaves seat s's hand for any zone but a hand. "The other seat" is the opponent of s.
- If the other seat saw it leave (the card goes to an open zone), the other seat forgets nothing else. Today's code already does this.
- Otherwise (deck top or bottom, face-down Life), take K, the multiset of identities the other seat knows among s's hand cards just before the move. After the move, the other seat knows exactly K minus one copy of each distinct identity (floor 0) among the cards left in s's hand. The moved card becomes unknown to it. The result must not depend on which card left. Seat s's own knowledge doesn't change.

- [ ] **Step 1: Write the failing tests** in `state.rs`'s test module. Build the hand with the module's helpers: P1's hand holds uids a and b (card X), c (card Y) and d (card Z). P0 knows a, b and c by identity, and not d. P1 knows all four.
  - `a_hidden_hand_leave_forgets_one_of_each_known_card`: move a to P1's deck bottom. P0 now knows exactly one of P1's hand cards: an X (b). c and d are unknown to P0, and a is unknown to P0. P1 still knows a, b, c and d.
  - `which_card_leaves_does_not_change_what_is_known`: the same with d (unknown to P0) leaving instead. The multiset P0 knows in P1's hand is `{X}` in both cases.
  - `a_face_down_life_leave_follows_the_same_rule`: the same as the first test, to face-down Life.
  - `an_open_leave_forgets_nothing_else`: move a to the trash. P0 still knows b and c.
  - `a_seat_copy_after_a_hidden_leave_redeals_the_forgotten_cards`: after the first test's move, `g.seat_copy(P0, 7)` keeps exactly one of P1's hand cards at its uid and card (b). `g.view(P0)` shows exactly one known card in P1's hand.
- [ ] **Step 2: Run them and see them fail.** `nice -n 10 cargo test -p optcg_core --lib -q leave`. Expect the first, second, third and fifth to fail (nothing is forgotten today), and the open-leave test to pass.
- [ ] **Step 3: Implement the rule** at the one point where a card leaves a hand (`move_card`, when `from == ZoneKind::Hand` and `to` is neither open nor a hand). Compute K before the card is lifted.
- [ ] **Step 4: Run them and see them pass.** Then run the standard checks: workspace tests, clippy, app release tests and clippy, and `--check-cases` (1 case, 0 failed).
- [ ] **Step 5: The three replays**, each against its `-d009out` report: `--games 'recordings/*.json.gz' --out reports/conform-rec-e3t1`, `--games '../runs/*/human_games/*.json' --out reports/conform-saved-e3t1` and `--games 'recordings-1.45b/*.json.gz' --out reports/conform-rec-1.45b-e3t1`, each with `--threads 8`. Expected: bodies equal apart from the title, because no card in the recorded decks moves a hand card face down (E2 report, "The hand-card leak").

### Task 2: The incremental follow, and the replay test on it

**Files:**
- Create: `engine/crates/conform/src/follow.rs`
- Modify: `engine/crates/conform/src/replay.rs` (`play`, `Replayer`, `run`, `pick`, `finish`), `engine/crates/conform/src/differences.rs` (`MatchCtx`, `skip_recorded`, `skip_pick`, the helpers that read later moves), `engine/crates/conform/src/lib.rs`
- Test: `engine/crates/conform/tests/follow.rs`

**Interfaces:**
- Consumes: today's replay machinery; `optcg_simfmt` (`import_start`, `import_table`, `SeatRules`, `from_sim_action`, `RecordVersion`); `optcg_cards::{parse_deck, check_deck}`.
- Produces (in `optcg_conform::follow`, re-exported from the crate root):
  - `pub struct FollowSetup { pub decks: [String; 2], pub first: Seat, pub human_seat: Option<Seat>, pub put_back_picks: [bool; 2], pub flagged: bool, pub version: RecordVersion, pub seed: u64, pub search_depth: usize, pub search_nodes: usize, pub allow_unsupported: bool }`. `decks` are deck texts. The replay driver reads them from `opts.decks_dir/<name>.txt` and copies `allow_unsupported` from `ReplayOptions`.
  - `FollowSetup::live(decks: [String; 2], first: Seat, human_seat: Option<Seat>) -> FollowSetup`: today's bridge in `play.py` games. An AI seat lists its put-back picks and a person's seat doesn't. The AI seat's one-option decisions aren't sent (`flagged: false`). The version is the newest record version, the seed is 1, and the search limits are `ReplayOptions::default()`'s.
  - `pub struct Follow` (`Send`; owns all its data).
  - `Follow::start(db: Arc<CardDb>, diffs: Arc<Differences>, setup: FollowSetup, start: &Value) -> Result<Follow, FollowError>`. It checks both decks and imports `start` (`import_start` at the first mulligan, else `import_table`). It calls `set_wait_for_finalize(true)` and syncs `start` itself.
  - `Follow::sync(&mut self, decision: &Value) -> FollowStatus`. `decision` is a decision dict, plus the recorder's optional `by`, `step`, `forced` and `last_noop`.
  - `Follow::apply(&mut self, action: &Value) -> Result<(), FollowError>`. The pick for the last synced decision, as the sim reported it. A pick the engine refuses is never an error here; the next sync judges it.
  - `Follow::restart(&mut self, decision: &Value) -> Result<(), FollowError>`. It rebuilds from that decision's table with `import_table`, turns on `set_wait_for_finalize(true)` and continues the follow from there.
  - `Follow::finish(&mut self, winner: Option<Seat>, reason: &str) -> FollowStatus`. This is the replay's end-of-game check.
  - `Follow::game(&self) -> &Game` (hidden cards included), `Follow::report(&self) -> &GameReport` and `Follow::rules(&self, seat: Seat) -> &SeatRules`.
  - `pub struct FollowStatus { pub ok: bool, pub excused: Vec<&'static str>, pub difference: Option<String>, pub left_rules: Option<&'static str>, pub at_decision: bool }`. `ok` is false from an unexcused difference until a restart. When an entry says the game left the rules, `left_rules` names it, `ok` is false, and the follow waits for a restart in the same way. The replay driver stops feeding there, as the replay stops today. `at_decision` is true when `ok` holds and the engine waits at the sim's decision (same actor and phase).
  - `pub enum FollowError { DeckRefused(BTreeMap<String, BTreeSet<String>>), TableRefused(String), Broken, Translate(String) }`, with `Display`. `Broken` is a sync or apply after an unexcused difference, before a restart.
  - `replay::replay(db, game, diffs, opts) -> GameReport` keeps its signature. It now builds a `Follow` (`put_back_picks` from `lists_put_back_picks`, `flagged` and `human_seat` from the recording, as today) and feeds the recorded moves one at a time: `sync(move)`, then `apply(move.actions[move.chosen])`, then `finish(rec.winner, rec.reason)`. A panic is still caught per game.

**The one hard rule:** the follow holds only the decisions synced so far, so nothing can read a later move. Today's replay reads later moves in these places. Each one becomes a judgment that waits for the sync that brings the move it needs:
- `pick_changed_nothing` (`later_table`, `sim_agrees_nothing_changed`), used by D001, D002 and D007, judges a pick at the sync `span` decisions later. D007 (attack, then Cancel at the target) excuses two picks. The follow keeps the game as it was before the attack, so the excuse can undo both.
- `skip_recorded`, for decisions only the sim has: the order click looks one decision on, D021 runs to the end of the game, and `prompt_span` to the end of a prompt. The follow skips them one at a time while the same entry and the same effect card hold. `at_decision` is false meanwhile.
- `pick`'s count of consumed moves, and its reads of `rec.moves[i + 1..]` and `rec.moves.get(i + 1)`: the put-back order (D003) and the ordering the next table shows. They are applied at the next sync, with that sync's table.
- `finish`, and D021's `ctx.index + 1 == ctx.rec.moves.len()` and `ctx.rec.winner`, move to `Follow::finish`.
- `lists_put_back_picks` and `flagged` scan the whole recording. They become `FollowSetup` fields, which the replay driver fills from the recording.
- `MatchCtx.rec` keeps working over the synced moves (a `RecordedGame` that grows).

- [ ] **Step 1: Write the failing tests** in `tests/follow.rs`:
  - `a_saved_game_followed_one_decision_at_a_time_matches_its_replay`: for each of the 24 saved games (`load` from `../runs/*/human_games/*.json`), drive a `Follow` by hand and compare its final `report()` with `replay()`'s for the same game, field by field.
  - `the_follow_never_holds_a_decision_it_was_not_given`: after k syncs, `follow.report().decisions` is at most k, and the follow's recorded moves number exactly k (an accessor for tests only, behind the `testing` feature).
  - `a_forced_break_restarts_at_the_next_table_with_no_effect`: in one saved game, take the first main-phase decision of a turn (decision k), and change one card id in its table. Expect `ok == false` with a `difference` at k, `Broken` from `apply` and `ok == false` from `sync` until `restart(d)` at the next decision whose table has no `effect`. From there, expect `ok` and `at_decision` at every decision to the end of that turn. If the game picked can't do this, pick another and record why in the report.
  - `restart_refuses_a_mid_effect_table`: `restart` with a table whose `effect` is set gives `TableRefused`.
  - `a_refused_deck_names_its_cards`: a deck text with a card that isn't text-checked gives `DeckRefused` naming that card.
- [ ] **Step 2: Run them and see them fail.** `nice -n 10 cargo test -p optcg_conform --test follow -q` should fail to compile (no `follow` module).
- [ ] **Step 3: Implement `Follow`**, then rewrite `replay::play` as the driver above. Keep every existing conform test unchanged and passing, D007's and D013's included.
- [ ] **Step 4: Run them and see them pass.** Then run the standard checks.
- [ ] **Step 5: The three replays**, as `-e3t2`, each against its `-e3t1` report. Expected: the same games played through, games that left the rules, matched decisions and per-entry counts, and bodies equal apart from the title. Any changed line is a bug in the follow, not a new difference.

### Task 3: `SimGame`, a game in the sim's format

**Files:**
- Create: `engine/crates/simfmt/src/sim_game.rs`
- Modify: `engine/crates/simfmt/src/lib.rs`
- Test: `engine/crates/simfmt/tests/sim_game.rs`

**Interfaces:**
- Consumes: `export_state`, `to_sim_action`, `order_like_sim`, `SeatRules`, `LogMemory`, `log_lines_tracked`; `Game::{decision, apply, outcome, full_copy, seat_copy, set_wait_for_finalize}`.
- Produces (`optcg_simfmt::SimGame`, `Clone + Send`):
  - `SimGame::new(game: Game, rules: [SeatRules; 2]) -> SimGame`. It turns on `set_wait_for_finalize(true)`.
  - `decision(&mut self) -> Option<Value>`. First it plays every move the bridge plays by itself for an AI seat (`SeatRules::auto`). Then it returns the decision dict (Global Constraints), or `None` when the game is over. `log` holds every line since the last call, the automatic moves' included.
  - `apply(&mut self, index: usize) -> Result<(), Illegal>`. `index` is into the last returned `actions`. An out-of-range index, or a call on a finished game, is an `Illegal`.
  - `winner(&self) -> Option<Seat>` (`None` for a draw or a running game), `is_over(&self) -> bool`, `table(&self) -> Value` and `game(&self) -> &Game`.
  - `copy(&self) -> SimGame`: an exact copy, with the same cards, random state, rules state and log position.
  - `seat_copy(&self, seat: Seat, seed: u64) -> SimGame`. It uses `Game::seat_copy(seat, seed)`. Both seats get AI-seat rules, and each AI seat keeps its rules state. The log starts empty.

- [ ] **Step 1: Write the failing tests** in `tests/sim_game.rs`:
  - `actions_match_a_recorded_decision`: import a main-phase table from a recording whose seats are both AIs (`import_table`). `SimGame::new(g, [SeatRules::new(true), SeatRules::new(true)]).decision()["actions"]` equals the recorded `actions` in order.
  - `the_log_is_only_the_lines_since_the_last_call`: two `decision()` calls with no `apply` between them: the second `log` is empty.
  - `a_fresh_seat_copy_has_no_log`.
  - `copy_is_exact`: a copy and the original, given the same indices for 200 moves, give equal decision dicts.
  - `a_seat_copys_later_randomness_comes_only_from_its_own_seed` (E1 carry-over): two games from the same table, with game seeds 1 and 2. `seat_copy(P0, 5)` of each, played to the end by always choosing index 0, gives the same list of decision dicts.
  - `one_option_ai_decisions_are_played_by_themselves`: no returned decision of an AI seat is one that `SeatRules::auto` would play.
  - `a_finished_game_has_no_decision_and_refuses_moves`: `decision()` is `None`, `winner()` is set (or `None` for a draw), and `apply(0)` is an `Illegal`.
  - `seat_copies_at_a_put_back_and_a_trigger_prompt_hide_the_real_cards` (Review Focus 2): with core's `testing` builders, two games equal apart from P1's hidden cards, each waiting at P1's put-back and then at P1's [Trigger] prompt. `seat_copy(P0, 9)` of each gives equal decision dicts.
- [ ] **Step 2: Run them and see them fail.** `nice -n 10 cargo test -p optcg_simfmt --test sim_game -q` should fail to compile.
- [ ] **Step 3: Implement `SimGame`.**
- [ ] **Step 4: Run them and see them pass**, then the standard checks.

### Task 4: The Python module, with `FullGame` and `GuessedGame`

**Files:**
- Create: `engine/crates/py/Cargo.toml`, `engine/crates/py/pyproject.toml`, `engine/crates/py/src/lib.rs`, `engine/crates/py/tests/conftest.py`, `engine/crates/py/tests/test_games.py`, `engine/tools/py_build.sh`, `engine/tools/py_test.sh`, `engine/.cargo/config.toml`
- Modify: `engine/Cargo.toml` (member `crates/py`), `engine/README.md`

**Interfaces:**
- Consumes: `SimGame` (Task 3), `optcg_cards::{CardDb, parse_deck, check_deck}`, `optcg_simfmt::import_table`, `Game::new`, `Game::view`.
- Produces, in module `optcg_engine`:
  - `CardDb.load() -> CardDb`, from the repo's card data.
  - `FullGame.new(db, deck0, deck1, first, seed)`. It calls `check_deck` on both decks.
  - `FullGame.from_sim_table(db, deck0, deck1, table, first, seed)`. `table` is a decision's `state`. It calls `check_deck` (E1 carry-over) and gives `TableRefused` when an effect is resolving, when the import fails, or when a seat's cards in the table aren't exactly its deck. It turns on `set_wait_for_finalize(true)`.
  - `FullGame` methods: `.full_decision()`, `.full_table()`, `.full_copy()`, `.apply(index)`, `.winner()`, `.seat_copy(seat, seed) -> GuessedGame`.
  - `GuessedGame` methods: `.decision()`, `.apply(index)`, `.winner()`, `.copy()`.
  - `seat_view(game, seat) -> dict`: core's `SeatView` for that seat, for tests (R1).
  - Errors: `DeckRefused(ValueError)` with `.cards: dict[str, list[str]]` (card id to the settings it lacks) and the same in its message; `TableRefused(ValueError)`; `IllegalMove(ValueError)`. An engine panic becomes `RuntimeError` (`catch_unwind` around every call). Python never sees a panic.
  - No class is `unsendable`.
- `.cargo/config.toml` sets `PYO3_PYTHON = { value = "../python/.venv/bin/python3.12", relative = true }` (relative to `engine/`), so every workspace command builds the crate.
- `tools/py_build.sh`: installs maturin once with `cargo install maturin --locked --root target/tools` (crates.io), then `target/tools/bin/maturin build --release -m crates/py/Cargo.toml -i ../python/.venv/bin/python3.12 --out target/wheels`.
- `tools/py_test.sh`: builds, unpacks the newest wheel into `target/py-test/`, and runs `PYTHONDONTWRITEBYTECODE=1 PYTHONPATH=target/py-test ../python/.venv/bin/python -m pytest crates/py/tests -q -p no:cacheprovider "$@"`.
- pyo3: the latest release, pinned with `=`, features `abi3-py312` (and `extension-module` only through `pyproject.toml`'s maturin settings).

- [ ] **Step 1: Write the failing tests** in `test_games.py`. `conftest.py` gives `db`, `deck_text(name)` (reads `../decks/<name>.txt`), and a recorded main-phase table and its decks from one 1.45b recording.
  - `test_a_full_game_offers_no_plain_decision`: no `decision` and no `copy` on a `FullGame`.
  - `test_a_guessed_game_offers_no_full_names`: no attribute of a `GuessedGame` starts with `full_`, and it has no table.
  - `test_a_fresh_seat_copy_has_no_log`
  - `test_copy_is_exact`
  - `test_seat_copy_ignores_the_game_seed` (E1 carry-over): `FullGame.new(db, deck0, deck1, 0, 1)` and the same with seed 2, `seat_copy(0, 5)` of each, played with index 0 to the end, give equal decision lists.
  - `test_same_view_games_give_equal_seat_copies`: `from_sim_table` on two tables that differ only in seat 1's hand gives equal seat-0 copies for the same seed, move for move. To make the second table, swap one of seat 1's hand cards with one of its deck cards that has a different card id.
  - `test_a_copys_view_matches_the_games_view`: `seat_view(g.seat_copy(0, s), 0) == seat_view(g, 0)`.
  - `test_hidden_cards_follow_decklist_odds`: over 2,000 seeds, how often a given card id shows in seat 1's guessed hand is within 3 standard errors of the decklist odds. Those odds are the hand size times that id's copies among the cards seat 0 can't account for, over the number of such cards.
  - `test_deck_refused_names_the_cards` (Review Focus 4): a deck text with a card that isn't text-checked.
  - `test_a_table_card_outside_the_decks_is_refused` (Review Focus 4)
  - `test_a_mid_effect_table_is_refused` (Review Focus 4)
  - `test_bad_indices_and_finished_games_raise_illegal_move` (Review Focus 5): indices -1 and `len(actions)`, and `apply(0)` once the game is over.
  - `test_games_work_from_a_worker_thread` (Review Focus 3): made on one thread. Seat copies, `decision`, `copy` and `apply` run on another (`asyncio.to_thread`).
- [ ] **Step 2: Run them and see them fail.** `nice -n 10 tools/py_test.sh` fails: there's no crate yet.
- [ ] **Step 3: Implement the crate and the two scripts.**
- [ ] **Step 4: Run them and see them pass:** `tools/py_test.sh` reports all passed and 0 skipped. Then run the standard checks, which now build `crates/py`.

### Task 5: `Follower` in Python

**Files:**
- Modify: `engine/crates/py/src/lib.rs`
- Test: `engine/crates/py/tests/test_follower.py`

**Interfaces:**
- Consumes: `Follow`, `FollowSetup::live`, `FollowStatus` (Task 2); `GuessedGame` (Task 4).
- Produces:
  - `Follower(db, deck0, deck1, first, start, human_seat=None)`, where `start` is the first decision dict. The constructor syncs `start` itself.
  - `.sync(decision) -> FollowStatus`, with attributes `ok`, `excused` (a list of entry ids), `difference` (a string or `None`) and `at_decision`.
  - `.apply(action: dict)`: raises `IllegalMove` only for a dict that isn't a sim action.
  - `.restart(decision)`: `TableRefused` for a mid-effect table.
  - `.seat_copy(seat, seed) -> GuessedGame`: `RuntimeError` while broken or while `at_decision` is false. The copy is `SimGame::new(follow.game().seat_copy(seat, seed), rules)`. An AI seat keeps its rules state from `follow.rules(s)`, and the person's seat gets fresh AI-seat rules.
  - `.full_table() -> dict`.
- **Before this task starts,** the lead tells the training session (`local_07c61be0-0a7b-49de-8078-0926c2538b53`) about R1's three additions.

- [ ] **Step 1: Write the failing tests:**
  - `test_all_24_saved_games_stay_followed_and_copyable` (Review Focus 1): for each distinct saved game in `../runs/*/human_games/*.json` (24, deduplicated as the replay does), build the `Follower` from its first move with its `human_seat`. Feed every move: `sync` is `ok` at each one. At each move of the AI seat, `at_decision` is true, and `seat_copy(ai_seat, seed).decision()` has the move's `actor` and `actions`. Then `apply(move["actions"][move["chosen"]])`.
  - `test_a_forced_break_then_restart_through_python`: the same scenario as Task 2's test, through Python.
  - `test_seat_copy_is_refused_while_broken`
  - `test_a_followed_games_seat_copy_hides_the_other_hand`: at one decision of a saved game, the seat copy's `decision()["state"]` puts the person's real hand only where the decklist odds would (with 200 seeds, the real hand isn't dealt back every time).
- [ ] **Step 2: Run them and see them fail** (`tools/py_test.sh -k follower`).
- [ ] **Step 3: Implement `Follower` and `FollowStatus`.**
- [ ] **Step 4: Run them and see them pass**, then `tools/py_test.sh` in full and the standard checks.

### Task 6: Batch stepping and speed through Python

**Files:**
- Modify: `engine/crates/py/src/lib.rs`
- Test: `engine/crates/py/tests/test_speed.py`
- Create: `engine/reports/E3-speed-<date>.md`

**Interfaces:**
- Produces:
  - `step_many(games: list[GuessedGame], indices: list[int]) -> None`: applies `indices[i]` to `games[i]` with the GIL released. An illegal index raises `IllegalMove` naming `i`, and the games before `i` keep their moves.
  - `bench(game: FullGame, seat: int, seconds: float = 1.0, seed: int = 1) -> dict`, with the GIL released while it measures. It returns `seat_copies_per_s`, `steps_per_s` and `decisions_per_s`. The last one includes building the decision dict, as the look-ahead uses it. Copy seeds come from its own stream seeded with `seed`, never from the game.

- [ ] **Step 1: Write the failing tests:**
  - `test_step_many_equals_one_apply_each`
  - `test_step_many_names_the_bad_game`
  - `test_long_calls_release_the_gil` (Review Focus 3): a Python ticker thread keeps ticking during a 1-second `bench` and a long `step_many`.
  - `test_bench_reports_three_positive_rates`
- [ ] **Step 2: Run them and see them fail.**
- [ ] **Step 3: Implement them.**
- [ ] **Step 4: Run them and see them pass.** Then write the speed report. Run `bench` on 20 mid-game positions from `FullGame.new` games (Rocks vs Buggy) and give the medians, the Mac's load, and the Rust-only figures from `optcg bench` for comparison.

### Task 7: A person's put-back on the new bridge (E2 carry-over)

**Files:**
- Test: `engine/crates/conform/tests/follow.rs` (one more test, once a game exists)
- Modify, only if the game shows a difference: `engine/crates/simfmt/src/seat_rules.rs` or `engine/crates/conform/src/follow.rs`

- [ ] **Step 1: Find a game.** Look for a file in `../runs/*/human_games/` made after 2026-11-14 in which the person's seat makes a put-back (Mr.3 OP09-056, Cross Guild OP09-057 or Streusen OP17-050). If there is none, the lead asks Zach for one sim game against Rocks in which they use one of those cards, and this task waits. Tasks 1-6 don't depend on it.
- [ ] **Step 2: Follow it** (`Follow` driven one decision at a time, as in Task 2). If it stays matched, add it as `a_persons_put_back_on_the_new_bridge_is_followed`, and the task is done.
- [ ] **Step 3: If it doesn't,** write the failing test on that game first, then fix the option rules or the follow so it matches, then rerun the three replays (bodies equal to `-e3t2` apart from the title).

### Task 8: Close E3

- [ ] **Step 1:** The README gets a "Python link" section: building the wheel, the scripts, the module's names and their hidden-information rules, and the crates added.
- [ ] **Step 2:** The final checks: the standard checks, `tools/py_test.sh` (0 skipped), the three replays (bodies equal to the latest), `du -sh engine`, `ls target/wheels/optcg_engine-*.whl`, and a grep over `engine/` (leaving out `target/`, `recordings*/`, `card-art/` and `playtests/`) for the replay site's name, an email address and `/Users/`, which finds nothing.
- [ ] **Step 3:** The lead tells the training session that the wheel is ready, with its path and the final names.
- [ ] **Step 4:** The E3 report (`engine/reports/E3-<date>.md`) for Zach, in plain words: what was built, the leak fix, the follow on all three replay sets, the speed figures, what's still open (Task 7 if it's waiting), and what comes next (Phase B on the training side, then E4).

## The standard checks

From `engine/`:
- `nice -n 10 cargo test --workspace --exclude optcg_app -q`
- `nice -n 10 cargo clippy --workspace --all-targets --exclude optcg_app -- -D warnings`
- `nice -n 10 cargo test --release -p optcg_app -q` and `nice -n 10 cargo clippy --release -p optcg_app --all-targets -- -D warnings`, in Tasks 1 and 8 (only those change crates the app uses)
- `nice -n 10 cargo run -q --release -p optcg -- playtest --check-cases`: 1 case, 0 failed
- Replays: `nice -n 10 cargo run -q --release -p optcg_conform -- --games '<glob>' --out reports/<name> --threads 8`, one at a time, in the foreground

## Execution

- Subagent-driven, ledger `docs/superpowers/plans/2026-11-27-rust-engine-e3-ledger.md`. Each task's reviewer runs on a different model from its worker.
- Workers: sonnet high, except Task 2 (opus high, the hardest). Reviewers: opus high for sonnet tasks, and sonnet high for Task 2.
- Order: Tasks 1 to 6 one at a time, then 8. Tasks 2 and 3 touch different crates, but they share one source tree and one build folder. A half-written `optcg_simfmt` would break Task 2's builds, so they don't run side by side. Task 7 runs whenever its game exists.
