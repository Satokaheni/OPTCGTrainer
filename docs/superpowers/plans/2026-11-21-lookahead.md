# Look-ahead for Rocks Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** Rocks@600 thinks ahead at every decision in every game against Zach: it plays out guessed games (seat copies from the Rust engine) with the nets, after a lethal check, on a 15-minute own-turn clock.

**Architecture:**
- **Search code** lives in `python/optcg_ai/lookahead/`. It is written against two small protocols: a guessed game and the players. So it is built and tested first on a toy game, before the engine's Python link (E3) exists.
- **E3 is reached through one link module**, `optcg_ai/engine_link.py`, outside the look-ahead package. In live play, a follower keeps the engine's copy of Zach's game in step with the sim and hands the look-ahead only seat copies.
- **An engine game loop** (`optcg_ai/engine_games.py`) runs the measurements. `play.py` switches the look-ahead on for good only after they pass.

**Tech Stack:** Python 3 (uv, pytest, torch on CPU), the existing `optcg_ai` package, and E3 (`optcg_engine`, pyo3, built by the Rust session).

**Spec:** `docs/superpowers/specs/2026-11-21-lookahead-design.md` (approved 2026-11-21). Read it before Task 1.

## Global Constraints

- **No commits:** there is no git repo for this project, so no task has a commit step.
  - Review ranges come from the ledger's file lists, not git.
  - Before editing an existing file, copy it to the plan workspace as `<name>.before` so a reviewer can diff it.
- **Read-only paths:** never write to `~/Downloads/1.44a_Mac`, `~/Downloads/1.45a_Mac`, `~/Library/Application Support/com.Batsu.OPTCGSim` or `data/replays/ranked`.
- **No network:** nothing leaves the Mac.
- **Using the sim:**
  - Run `pgrep -f OPTCGSim` first; if it prints anything, wait.
  - Tell the Rust session `local_0042c944-7fd6-45eb-9f9d-baa5e140e1ab` before taking the sim, and again when freeing it.
- **Long runs:** any run expected to take over 30 minutes is reported to Zach first, with the expected time. Remind him to keep the lid open and the charger plugged in, then wait for his go.
- **No training.** Nothing in this plan updates a network or writes a checkpoint.
- **Fixed networks** (paths relative to the repo root):
  - Rocks: `runs/rocks_v3/checkpoints/rocks@600.pt`
  - the Buggy AI inside guessed games: `runs/rocks_v3/checkpoints/buggy_user@600.pt`
  - the hunter: `runs/hunter_v2/checkpoints/buggy_user@150.pt`
- **Hidden information:**
  - No look-ahead choice may depend on Zach's real hand, deck order or face-down life, or on Rocks's own deck order or face-down life.
  - Never fall back to the real table.
- **Explicit names:** no file in `python/optcg_ai/lookahead/` calls a name starting with `full_` (the engine's full-table access), names `FullGame`, or imports `optcg_engine`.
  - From `optcg_ai.engine_link` it imports only `follower`, `SeatOnly`, `TableRefused` and `DeckRefused`.
- **The E3 wheel:** after any `uv sync`, reinstall it with `uv pip install`. Never add it to `pyproject.toml`.
- **Seeds:**
  - Seat-copy seeds come from the look-ahead's own `SeedStream`, seeded once per session.
  - Never from the game's seed or its random state.
- **Starting knobs:**
  - k = 4 candidates
  - worlds dealt in blocks of 8; 32 worlds per decision at the main budget (128 passes)
  - margin 0.05, z = 2.0
  - lethal slack: 2 of 32 guessed games
  - lethal node cap: 5,000 per guessed game

  A knob changes only with a ledger line naming the measurement behind it.
- **Clock:**
  - 900 s for Rocks's own-turn decisions, with a 120 s reserve
  - decisions on Zach's turn: at most 30 s each, from a 300 s pool per game
  - floors: up to 1 s per own-turn decision once only the reserve is left, and up to 3 s per decision once the pool is spent
- **Records:**
  - Look-ahead games are marked.
  - Rocks's moves from them never reach PPO; Zach's moves still feed Buggy and the you bot.
- **Scope:** Rocks only. Buggy, Luffy and Robin get no look-ahead.
- **Bugs:** fix them test-first. Ignore OP18 games.
- **Commands** run from `/Users/zachstallbohm/Work/optcg-ai/python`.
  - Full suite: `uv run pytest -q`. It excludes sim tests.
  - Sim suite: `uv run pytest -m sim -q`.

## Review Focus

1. **Zach concedes, or the window closes, while Rocks is thinking.** The search stops within 1 s, nothing is recorded for that game, the next game starts normally, and no thread keeps running. Test in Task 7: `test_end_game_cancels_a_running_search`; Task 8: `test_abort_game_ends_the_agents_game`.
2. **The bridge connection stays alive during a 3-minute think.** Other coroutines on the event loop keep running while a search runs. Test in Task 7: `test_search_runs_off_the_event_loop`.
3. **A deck the engine refuses**, for example a card not yet text-checked: the session refuses to start and names the cards. It never quietly plays plain Rocks all game. Tests in Task 12: `test_check_decks_names_the_refused_cards`; Task 19: `test_a_refused_deck_stops_the_session_before_any_game`.
4. **Long games:** past Rocks's 6th turn, or past 19 decisions in one turn. No allowance is ever negative or larger than what's left, and the floors apply. Test in Task 5: `test_long_games_never_go_negative_and_keep_the_floor`.
5. **Zach's mulligan is the first table the session sees** (Rocks going second). Following starts from whichever seat's mulligan comes first. Test in Task 13: `test_following_starts_from_his_mulligan_when_it_comes_first`.

---

## File map

| File | Responsibility |
|---|---|
| `python/optcg_ai/lookahead/__init__.py` | empty |
| `python/optcg_ai/engine_link.py` | the only importer of `optcg_engine`, outside the package; `SeatOnly`; deck check |
| `python/optcg_ai/lookahead/protocols.py` | protocols `GuessedGame`, `SeatCopier`, `Tracker` |
| `python/optcg_ai/lookahead/guesses.py` | `SeedStream`, `Guess`, `deal`, `match_action` |
| `python/optcg_ai/lookahead/players.py` | `Players` protocol, `NetPlayers` (Rocks greedy, Buggy sampled), timing |
| `python/optcg_ai/lookahead/playout.py` | `Horizon`, `playout_many` |
| `python/optcg_ai/lookahead/lethal.py` | `forced_win`, `defensive`, `offensive` |
| `python/optcg_ai/lookahead/clock.py` | `ClockConfig`, `Clock`, `Budget` |
| `python/optcg_ai/lookahead/flat.py` | step 1: `FlatConfig`, `RootInfo`, `flat_search` |
| `python/optcg_ai/lookahead/tree.py` | step 2: `TreeConfig`, `tree_search` |
| `python/optcg_ai/lookahead/follow.py` | `GameFollower` for live games |
| `python/optcg_ai/lookahead/agent.py` | `LookaheadConfig`, `DecisionContext`, `Choice`, `LookaheadAgent` |
| `python/optcg_ai/lookahead/measure.py` | win rates, engine-vs-sim agreement, leaf check, knob rules, speed, reports |
| `python/optcg_ai/engine_games.py` | engine game loop between any two agents, records, processes, CLI |
| `python/optcg_ai/sim_reference.py` | sim reference measurement CLI |
| `python/optcg_ai/selfplay.py` (modify) | `SelfPlayPolicy` hands Rocks's decisions to a look-ahead agent and feeds the follower |
| `python/optcg_ai/play.py` (modify) | `--checkpoint`; records carry the checkpoint's update; look-ahead always on (Task 19) |
| `python/optcg_ai/imitation.py` (modify) | record fields `lookahead`, `ai_checkpoint`; training skip |
| `python/optcg_ai/misplays.py` (modify) | final-hit losses and shortfall |
| `python/tests/lookahead/` | `__init__.py`, `toy.py`, `conftest.py`, one test file per module |

Outputs go under `runs/lookahead/`:
- `engine/<run>/` for engine game records
- `sim_reference.json`
- `reports/`

---

## Phase A: everything that doesn't need E3

### Task 1: Guessed-game protocol, toy game, guesses

**Files:**
- Create: `python/optcg_ai/lookahead/__init__.py`, `python/optcg_ai/lookahead/protocols.py`, `python/optcg_ai/lookahead/guesses.py`
- Test: `python/tests/lookahead/__init__.py`, `python/tests/lookahead/toy.py`, `python/tests/lookahead/test_guesses.py`, `python/tests/lookahead/test_no_full_names.py`

**Interfaces:**
- Produces, in `protocols.py`:
  - `class GuessedGame(Protocol)`:
    - `decision() -> dict | None`. The dict has keys `state`, `actions`, `actor`, `log`; `None` once the game is over.
    - `apply(index: int) -> None`
    - `winner() -> int | None`
    - `copy() -> GuessedGame`
  - `class SeatCopier(Protocol)`: `seat_copy(seat: int, seed: int) -> GuessedGame`
  - `class Tracker(Protocol)`: `feed(lines: list[str]) -> None`
- Produces, in `guesses.py`:
  - `SeedStream(seed: int)` with `.next() -> int`, a 63-bit int from its own `random.Random`
  - `@dataclass Guess(game: GuessedGame, tracker: Tracker)` with:
    - `next_decision() -> dict | None`: feeds `d["log"]` to the tracker
    - `apply(index: int)`
    - `copy() -> Guess`: copies the game and deep-copies the tracker
  - `deal(source: SeatCopier, seat: int, seeds: list[int], tracker: Tracker) -> list[Guess]`: each guess gets a deep copy of `tracker`
  - `match_action(actions: list[dict], action: dict) -> int | None`: the index of an equal action dict
- The toy (`tests/lookahead/toy.py`): `ToyGame` implements `SeatCopier` and `GuessedGame`, plus `full_decision()`, `ToyTracker`, and `ToyGame.position(...)` for hand-built positions. Later tasks' tests use it.

**Toy game rules.** Write `toy.py` to these rules; the tests depend on them.

- **Setup:** seats 0 and 1. Each seat has `life`, a face-down list of life cards, a hand of counter cards and a deck. A card is just its counter value, 1 or 2.
- **State:** `decision()["state"]` is `{"turn", "turn_player", "phase", "effect": None, "players": [{"life", "hand_size", "deck_size"} x2], "attack_power", "defense"}`.
- **Each turn:**
  - The turn player draws 1, then has `attacks` attacks (default 2) and `don` attach tokens (default 1).
  - Attacker actions: `{"kind": "attach"}` while a token is left, which adds +1 to the next attack's power (default power 3); `{"kind": "attack"}` while attacks are left; and `{"kind": "end"}`.
  - After an attack, the defender decides one card at a time: `{"kind": "counter", "value": v}` for each distinct value in hand, then `{"kind": "done"}`.
  - The hit lands if power >= defense (default 2) + counters played.
  - A landed hit at life 0 wins the game. Otherwise the defender loses 1 life, moving the top life card into hand.
- **Log:** a played counter is logged as `"REVEAL <seat> <value>"`.
- **`seat_copy(seat, seed)`:**
  - With `random.Random(seed)`, it re-deals every card `seat` can't know: the other seat's hand, both decks' order and both face-down life piles.
  - It deals from both deck lists minus the cards `seat` has seen: its own hand and the cards revealed so far. Counts stay the same.
  - It marks the copy as a copy. All of the copy's later randomness comes from that `Random`.
- **`decision()` raises `PermissionError` on a game that isn't a copy.** `full_decision()` works on any game.
- **Two different starting seeds:** `ToyGame(seed=...)` games with the same visible state but different hidden cards are the leak test's pair.
- **`ToyGame.start(seed, first, life=2, hand=2)`** starts a game from shuffled default deck lists.
- **`ToyGame.position(turn_player, life, hands, decks, seed, don=1, attacks=2, pending_attack=False, life_cards=None)`:**
  - It starts at the turn player's first decision of the turn, after the draw.
  - Each seat gets `life[s]` face-down life cards of value 1 unless `life_cards` is given.
  - With `pending_attack=True`, one attack at power 3 is already declared and waits on the defender's first counter decision, with `attacks - 1` attacks left.
- **Test helpers:**
  - `hidden_hand(seat)` returns a seat's hand.
  - `history` lists the applied actions.
  - `play_fixed(game)` plays a copy to the end, always choosing the first action, and returns the list of `(actor, actions, chosen)`.

- [ ] **Step 1: Write the failing tests** in `test_guesses.py`:

```python
def test_games_that_differ_only_in_hidden_cards_give_the_same_guesses():
    a = ToyGame.position(turn_player=1, life=(0, 1), hands=([2, 1], [1, 1]), decks=([1, 2, 2], [2, 1, 1]), seed=1)
    b = ToyGame.position(turn_player=1, life=(0, 1), hands=([2, 1], [2, 1]), decks=([2, 2, 1], [1, 1, 1]), seed=99)
    # same deck lists and visible state; seat 0 can't see seat 1's hand or either deck's order: guesses match
    for seed in (3, 4, 5):
        assert play_fixed(a.seat_copy(0, seed)) == play_fixed(b.seat_copy(0, seed))

def test_the_live_games_seed_never_changes_the_guesses():
    a = ToyGame.position(turn_player=1, life=(1, 1), hands=([1], [2]), decks=([1, 2], [2, 1]), seed=1)
    b = ToyGame.position(turn_player=1, life=(1, 1), hands=([1], [2]), decks=([1, 2], [2, 1]), seed=2)
    assert play_fixed(a.seat_copy(0, 7)) == play_fixed(b.seat_copy(0, 7))

def test_a_real_hidden_card_shows_up_only_at_decklist_odds():
    g = ToyGame.position(turn_player=1, life=(1, 1), hands=([1], [2]), decks=([1, 1], [1, 1, 1, 2]), seed=1)
    stream = SeedStream(0)
    hits = sum(g.seat_copy(0, stream.next()).hidden_hand(1) == [2] for _ in range(2000))
    # seat 0 has seen none of seat 1's cards: P(hand == [2]) = 2/6 from seat 1's six unseen cards (hand + deck + life)
    p = 2 / 6
    assert abs(hits / 2000 - p) < 3 * (p * (1 - p) / 2000) ** 0.5

def test_a_guess_copies_the_tracker_and_feeds_it_its_own_log():
    live = ToyTracker()
    live.feed(["REVEAL 0 2"])
    g = ToyGame.position(turn_player=0, life=(1, 1), hands=([2], [1]), decks=([1], [1]), seed=1)
    guess = deal(g, 0, [5], live)[0]          # seat 1's unseen cards are all 1s, so its guessed hand is [1]
    guess.apply(match_action(guess.next_decision()["actions"], {"kind": "attack"}))
    guess.apply(match_action(guess.next_decision()["actions"], {"kind": "counter", "value": 1}))
    guess.next_decision()
    assert live.lines == ["REVEAL 0 2"]
    assert guess.tracker.lines == ["REVEAL 0 2", "REVEAL 1 1"]

def test_a_fresh_guess_starts_with_no_log():
    g = ToyGame.position(turn_player=0, life=(1, 1), hands=([2], [1]), decks=([1], [1]), seed=1)
    assert g.seat_copy(0, 1).decision()["log"] == []

def test_match_action_finds_equal_dicts_only():
    acts = [{"kind": "attack"}, {"kind": "end"}]
    assert match_action(acts, {"kind": "end"}) == 1
    assert match_action(acts, {"kind": "attach"}) is None

def test_the_real_game_refuses_plain_decision():
    with pytest.raises(PermissionError):
        ToyGame.position(turn_player=0, life=(1, 1), hands=([1], [1]), decks=([1], [1]), seed=1).decision()
```

`test_no_full_names.py`:

```python
ALLOWED_FROM_LINK = {"follower", "SeatOnly", "TableRefused", "DeckRefused"}

def test_the_lookahead_package_never_reaches_the_full_game():
    pkg = Path(optcg_ai.lookahead.__file__).parent
    nodes = [n for f in pkg.glob("*.py") for n in ast.walk(ast.parse(f.read_text()))]
    assert not [n.attr for n in nodes if isinstance(n, ast.Attribute) and n.attr.startswith("full_")]
    assert not [n for n in nodes if isinstance(n, ast.Name) and n.id == "FullGame"]
    assert not [n for n in nodes if isinstance(n, ast.Import) and any(a.name.startswith("optcg_engine") for a in n.names)]
    for n in nodes:
        if isinstance(n, ast.ImportFrom) and n.module == "optcg_engine":
            pytest.fail("the package imports optcg_engine directly")
        if isinstance(n, ast.ImportFrom) and n.module == "optcg_ai.engine_link":
            assert {a.name for a in n.names} <= ALLOWED_FROM_LINK
```

- [ ] **Step 2: Run them to see them fail**
  - Run: `uv run pytest tests/lookahead -q`
  - Expected: FAIL (ImportError: no `optcg_ai.lookahead`)
- [ ] **Step 3: Implement** the protocols, `guesses.py` and `toy.py` to the rules above.
- [ ] **Step 4: Run them to see them pass**
  - Run: `uv run pytest tests/lookahead -q`
  - Expected: all pass

### Task 2: The players inside guessed games

**Files:**
- Create: `python/optcg_ai/lookahead/players.py`
- Test: `python/tests/lookahead/test_players.py`

**Interfaces:**
- Consumes: `Guess` (Task 1); `build_view`, `offered`, `encode`, `collate`, `cuts_for`, `RevealTracker`, `CardDB`, `load_deck`, `optcg_ai.model.load`
- Produces:
  - `@dataclass Eval(keep: list[int], probs: list[float], value: float)`. `keep` is `offered()`'s indices into `d["actions"]`, and `probs` lines up with `keep`.
  - `class Players(Protocol)`:
    - `pick(items: list[tuple[Guess, dict]]) -> list[int]`: an index into each `d["actions"]`
    - `evaluate(items: list[tuple[Guess, dict]]) -> list[Eval]`: for each decision's actor
    - `score(items: list[tuple[Guess, dict]]) -> list[float]`: Rocks's value at each decision, in [-1, 1]
  - `NetPlayers(rocks_net, buggy_net, db: CardDB, decks: dict[int, Deck], rocks_seat: int, seed: int, rocks_greedy: bool = True)`
    - It builds `cuts_for(decks.values())` once.
    - It has `timing: dict[str, float]` with keys `"view"` and `"net"`, in seconds.
- Behavior:
  - Each decision's actor gets its own view: `build_view(d["state"], d["actor"], guess.tracker, decks)`, then `offered()`, then `encode`.
  - Rocks's net plays Rocks's seat, greedy (argmax over its logits); the Buggy net plays the other seat, sampled from a `torch.Generator` seeded from `seed`.
  - A single offered move makes no net call.
  - All Rocks items go in one forward pass and all Buggy items in another.

**Tests** use a recorded game as a stand-in guess. Add `RecordedGuess` to `tests/lookahead/toy.py`: it wraps one `HumanGameRecord` from `runs/rocks_v3/human_games/`, `decision()` returns the moves in order, and `apply` steps to the next.

- [ ] **Step 1: Write the failing tests**

```python
def test_rocks_picks_what_the_live_net_agent_picks(rocks600, buggy600, db, decks, record):
    players = NetPlayers(rocks600, buggy600, db, decks, rocks_seat=1 - record.human_seat, seed=0)
    items = rocks_items(record, limit=40)  # (Guess, decision) pairs at Rocks's moves, tracker fed in order
    live = [live_greedy_pick(rocks600, d, g.tracker, decks, db) for g, d in items]  # NetAgent(greedy=True) path
    assert players.pick(items) == live

def test_buggy_samples_and_repeats_for_the_same_seed(rocks600, buggy600, db, decks, record):
    items = his_items(record, limit=40)
    a = NetPlayers(rocks600, buggy600, db, decks, 1 - record.human_seat, seed=3).pick(items)
    b = NetPlayers(rocks600, buggy600, db, decks, 1 - record.human_seat, seed=3).pick(items)
    c = NetPlayers(rocks600, buggy600, db, decks, 1 - record.human_seat, seed=4).pick(items)
    assert a == b and a != c

def test_each_seat_sees_only_its_own_view(monkeypatch, rocks600, buggy600, db, decks, record):
    seen = []
    monkeypatch.setattr(players_mod, "build_view", lambda st, seat, tr, dk: seen.append(seat) or build_view(st, seat, tr, dk))
    items = rocks_items(record, 5) + his_items(record, 5)
    NetPlayers(rocks600, buggy600, db, decks, 1 - record.human_seat, seed=0).pick(items)
    assert seen == [d["actor"] for _, d in items if len(offered(d["state"], d["actions"], cuts_for(decks.values()))) > 1]

def test_score_is_rocks_value_in_range(rocks600, buggy600, db, decks, record):
    vals = NetPlayers(rocks600, buggy600, db, decks, 1 - record.human_seat, seed=0).score(rocks_items(record, 10))
    assert len(vals) == 10 and all(-1.0 <= v <= 1.0 for v in vals)

def test_a_single_option_makes_no_net_call(rocks600, buggy600, db, decks, record):
    # a decision with one offered move: timing["net"] stays 0.0 and the pick is that move's index
```

Put the fixtures in `tests/lookahead/conftest.py`:
- `rocks600` and `buggy600` load the fixed checkpoints with `optcg_ai.model.load`.
- `record` is the first saved game.
- Skip when the checkpoints are missing.

- [ ] **Step 2: Run them to see them fail**
  - Run: `uv run pytest tests/lookahead/test_players.py -q`
  - Expected: FAIL (ImportError)
- [ ] **Step 3: Implement `NetPlayers`.**
- [ ] **Step 4: Run them to see them pass**
  - Run: `uv run pytest tests/lookahead/test_players.py -q`
  - Expected: all pass

### Task 3: Play-outs to the stopping point

**Files:**
- Create: `python/optcg_ai/lookahead/playout.py`
- Test: `python/tests/lookahead/test_playout.py`

**Interfaces:**
- Consumes: `Guess`, `Players`
- Produces:
  - `class Horizon(Enum)`: `NEXT_ROCKS_TURN`, `GAME_END`
  - `class PlayoutTooLong(Exception)`, `class Cancelled(Exception)`
  - `playout_many(guesses: list[Guess], players: Players, rocks_seat: int, horizon: Horizon = Horizon.NEXT_ROCKS_TURN, max_steps: int = 1500, cancel: Callable[[], bool] = lambda: False) -> list[float]`
    - It is called after the candidate move has been applied.
    - It steps all guesses in lockstep, with one `players.pick` per step for every guess still playing.
- **Stopping rule** (the spec's horizon, as a rule on `turn_player`):
  - Track `prev = root turn_player`. On each decision with `tp = state["turn_player"]`, set a flag when `prev != rocks_seat and tp == rocks_seat`, then set `prev = tp`.
  - With `NEXT_ROCKS_TURN`, stop at the first decision where the flag is set, `actor == rocks_seat` and `tp == rocks_seat`. Score it with `players.score`.
  - A finished game scores +1 if `winner() == rocks_seat`, else -1.
  - `GAME_END` ignores the flag.
- `cancel()` is checked once per step and raises `Cancelled`. Over `max_steps` raises `PlayoutTooLong`.
- *Changed after the Phase A review (ruling R21):* `PlayoutTooLong` is gone. A guess past `max_steps`, or one whose own step raises, is marked failed (`None` in the results) and the others carry on; `flat_search` drops that world and counts it in `worlds_failed`. `Cancelled` still stops everything.

- [ ] **Step 1: Write the failing tests** (toy game, with a `ToyPlayers` in `toy.py`: pick the first action; score = a fixed number per call)

```python
def test_from_rocks_turn_it_stops_at_rocks_first_decision_after_his_next_turn():
    # Rocks = seat 0, its turn 1 -> his turn -> Rocks's turn 3: stops there, before any Rocks move on turn 3
    g = deal(ToyGame.start(seed=1, first=0), 0, [1], ToyTracker())[0]
    g.apply(match_action(g.next_decision()["actions"], {"kind": "end"}))
    seen = []
    playout_many([g], RecordingPlayers(seen), rocks_seat=0)
    assert seen[-1] == ("score", 3, 0)  # (call, turn, turn_player)

def test_from_his_turn_it_stops_when_rocks_next_turn_starts(): ...
def test_a_finished_game_scores_plus_or_minus_one(): ...        # Rocks wins -> 1.0, loses -> -1.0
def test_game_end_horizon_plays_to_the_end(): ...
def test_too_many_steps_raises(): ...                              # max_steps=3 -> PlayoutTooLong
def test_cancel_stops_it(): ...                                    # cancel=lambda: True -> Cancelled
def test_all_guesses_step_together(): ...                          # 8 guesses: picks are batched, one call per step
```

- [ ] **Step 2: Run them to see them fail**
  - Run: `uv run pytest tests/lookahead/test_playout.py -q`
  - Expected: FAIL
- [ ] **Step 3: Implement `playout_many`.**
- [ ] **Step 4: Run them to see them pass**
  - Run: `uv run pytest tests/lookahead/test_playout.py -q`
  - Expected: all pass

### Task 4: The lethal check

**Files:**
- Create: `python/optcg_ai/lookahead/lethal.py`
- Test: `python/tests/lookahead/test_lethal.py`

**Interfaces:**
- Consumes: `GuessedGame`, `Guess`, `match_action`
- Produces:
  - `forced_win(game: GuessedGame, attacker: int, node_cap: int, moves: Callable[[dict], list[int]] = attacker_moves) -> bool | None`
  - `attacker_moves(d: dict) -> list[int]`: the battle filter, used only on the attacker's side
  - `@dataclass LethalResult(kept: list[int], dropped: list[int], counts: dict[int, int], unknown: int, forced: int | None)`
  - `defensive(options: list[int], live_actions: list[dict], guesses: list[Guess], rocks_seat: int, node_cap: int, slack_games: int) -> LethalResult`
  - `offensive(options: list[int], live_actions: list[dict], guesses: list[Guess], rocks_seat: int, node_cap: int, probs: list[float]) -> int | None`
- **`forced_win` searches the rest of the current turn** (while `turn_player == attacker`) on copies of `game`:
  - At the attacker's decisions, any good move is enough: it tries `moves(d)`.
  - At the defender's decisions, every move must lose: it tries every action in `d["actions"]`, unfiltered. Pruning there could claim a win that isn't forced.
  - Win: `winner() == attacker`. The turn ending without a win: `False`. More than `node_cap` decisions visited: `None`.
- **`attacker_moves` (my starting filter; the builder may narrow it):** every action except the ones that end the turn (`"end"`, and the sim's end-turn button), plus the end-turn action itself only when nothing else is offered.
- **`defensive`:**
  - For each option, it counts the guesses where Zach has a forced win after that option. The option is matched into each guess with `match_action`. `None` counts as no forced win, and `unknown` counts the `None`s.
  - It keeps every option whose count is at most `min(counts) + slack_games`.
- **`offensive`** returns the highest-`probs` option with a forced win for Rocks in every guess, or `None`.

- [ ] **Step 1: Write the failing tests** (toy positions)

All use `don=0`, so every attack is power 3 against defense 2. The `forced_win` tests take the defender's seat copy (`seat_copy(1, ...)`), so its hand stays as built.

```python
def pos(hand1, **kw):
    return ToyGame.position(turn_player=0, life=(2, 0), hands=([], hand1), decks=([1], [1]), seed=1, don=0, **kw)

def test_a_lethal_that_exists_is_found():
    assert forced_win(pos([1]).seat_copy(1, 1), attacker=0, node_cap=5000) is True   # 3 vs 2+1 lands at life 0

def test_two_blocks_mean_no_lethal():
    assert forced_win(pos([2, 2]).seat_copy(1, 1), attacker=0, node_cap=5000) is False

def test_the_defender_must_try_every_counter():
    # one 2-counter: blocking the first attack loses to the second, so it's still lethal
    assert forced_win(pos([2]).seat_copy(1, 1), attacker=0, node_cap=5000) is True

def test_a_cap_hit_is_unknown_and_vetoes_nothing():
    assert forced_win(pos([2, 2]).seat_copy(1, 1), attacker=0, node_cap=2) is None

def test_defensive_drops_passing_when_a_counter_saves_it():
    # Rocks (seat 1) at life 0 with [2, 2], facing the first of two attacks
    live = ToyGame.position(turn_player=0, life=(2, 0), hands=([1], [2, 2]), decks=([1, 2], [1]), seed=1, don=0,
                            pending_attack=True)
    d = live.full_decision()
    opts = list(range(len(d["actions"])))
    res = defensive(opts, d["actions"], deal(live, 1, [1, 2, 3, 4], ToyTracker()), rocks_seat=1, node_cap=5000,
                    slack_games=0)
    assert [d["actions"][i]["kind"] for i in res.kept] == ["counter"]
    assert [d["actions"][i]["kind"] for i in res.dropped] == ["done"]

def test_offensive_needs_a_win_in_every_guess():
    # Rocks = seat 0 attacking with don=0; Zach (seat 1) at life 0 with a hand of 2
    # his unseen cards all 1s -> every guess is a forced win -> offensive returns the attack option
    # his unseen cards [2, 2, 1, 1] -> some guesses deal him [2, 2] and survive -> None
    ...
```

- [ ] **Step 2: Run them to see them fail**
  - Run: `uv run pytest tests/lookahead/test_lethal.py -q`
  - Expected: FAIL
- [ ] **Step 3: Implement** `forced_win` (depth-first on `game.copy()` at each branch), `defensive` and `offensive`.
- [ ] **Step 4: Run them to see them pass**
  - Run: `uv run pytest tests/lookahead/test_lethal.py -q`
  - Expected: all pass

### Task 5: The clock and budgets

**Files:**
- Create: `python/optcg_ai/lookahead/clock.py`
- Test: `python/tests/lookahead/test_clock.py`

**Interfaces:**
- Produces:
  - `@dataclass ClockConfig`:
    - `own_total=900.0`, `reserve=120.0`
    - `his_cap=30.0`, `his_pool=300.0`
    - `reserve_floor=1.0`, `pool_floor=3.0`
    - `turn_min=30.0`, `turn_max=180.0`
    - `expected_turns=6`, `expected_decisions=7`
  - `class Clock(cfg: ClockConfig = ClockConfig())`:
    - `begin_own_turn() -> None`
    - `allowance(own_turn: bool) -> float`
    - `charge(own_turn: bool, seconds: float) -> None`
    - properties `own_left`, `pool_left`
  - `class Budget`:
    - `Budget.seconds(s: float)`, `Budget.passes(n: int)`
    - `spend(n: int = 1) -> None`, `left() -> bool`, `used_passes: int`
    - A seconds budget reads `time.monotonic()`.
- **Turn budget (starting curve; the builder may reshape it within the rules):**
  - When own turn `n` begins: `clamp((own_left - reserve) * w(n) / sum(w(i) for i in n..max(n, expected_turns)), turn_min, turn_max)`, never above `own_left - reserve`.
  - The weights are `w(1)=1`, `w(2)=1.5`, `w(n>=3)=4`.
- **Decision allowance on Rocks's own turn:**
  - `turn_left / max(2, expected_decisions - k)`, where `k` is the number of decisions already made this turn. Each `charge(True, ...)` counts as one decision.
  - Once `own_left <= reserve`, it is `min(reserve_floor, own_left)`.
  - Unused time stays in `turn_left`.
- **Decision allowance on Zach's turn:** `min(his_cap, pool_left)` while the pool lasts, else `pool_floor`.

- [ ] **Step 1: Write the failing tests**

```python
def test_first_turn_gets_30_to_60_seconds():
    c = Clock(); c.begin_own_turn()
    assert 30 <= c.turn_left <= 60

def test_a_deciding_turn_gets_two_to_three_minutes():
    c = Clock()
    for _ in range(2):
        c.begin_own_turn(); c.charge(True, c.turn_left)
    c.begin_own_turn()
    assert 120 <= c.turn_left <= 180

def test_unused_time_rolls_over():
    c = Clock(); c.begin_own_turn(); a = c.allowance(True); c.charge(True, a / 4)
    assert c.allowance(True) > a  # less spent, more left for the rest of the turn

def test_the_reserve_floor_is_one_second():
    c = Clock(); c.charge(True, 900 - 120)
    c.begin_own_turn()
    assert c.allowance(True) == 1.0

def test_his_turn_caps_at_30_then_pool_then_3_seconds():
    c = Clock()
    assert c.allowance(False) == 30.0
    c.charge(False, 300.0)
    assert c.allowance(False) == 3.0

def test_long_games_never_go_negative_and_keep_the_floor():
    c = Clock()
    for turn in range(12):
        c.begin_own_turn()
        for _ in range(25):
            a = c.allowance(True)
            assert 0.0 <= a <= max(c.own_left, 0.0)
            c.charge(True, a)
    assert c.own_left >= 0.0

def test_pass_budgets_count_passes():
    b = Budget.passes(3); b.spend(); b.spend(2)
    assert not b.left() and b.used_passes == 3
```

- [ ] **Step 2: Run them to see them fail**
  - Run: `uv run pytest tests/lookahead/test_clock.py -q`
  - Expected: FAIL
- [ ] **Step 3: Implement.**
- [ ] **Step 4: Run them to see them pass**
  - Run: `uv run pytest tests/lookahead/test_clock.py -q`
  - Expected: all pass

### Task 6: Step 1, the flat look-ahead

**Files:**
- Create: `python/optcg_ai/lookahead/flat.py`
- Test: `python/tests/lookahead/test_flat.py`

**Interfaces:**
- Consumes: `Guess`, `match_action`, `Players`, `playout_many`, `Budget`
- Produces:
  - `@dataclass FlatConfig(k: int = 4, block: int = 8, margin: float = 0.05, z: float = 2.0, lethal_slack_games: int = 2, lethal_worlds: int = 32, node_cap: int = 5000)`
  - `@dataclass RootInfo(actions: list[dict], keep: list[int], probs: list[float], rocks_seat: int, own_turn: bool)`
    - `keep` holds `offered()` indices; `probs` lines up with `keep`.
    - `net_pick` is a property: the `keep` index with the highest `probs`.
  - `@dataclass CandidateStat(index: int, mean: float, diff: float, se: float, passes: int)`
    - `index` is the bridge index.
    - `diff` and `se` are the paired difference against the default move, and its standard error.
  - `@dataclass SearchResult(pick: int, default: int, candidates: list[CandidateStat], passes: int, worlds: int, worlds_mismatched: int, overrode: bool)`
  - `flat_search(root: RootInfo, deal_block: Callable[[int], list[Guess]], players: Players, budget: Budget, cfg: FlatConfig, allowed: list[int] | None = None, cancel: Callable[[], bool] = lambda: False) -> SearchResult`
- **Candidates:**
  - Start from `allowed` (the lethal check's kept options) or else `keep`.
  - Take all of them if there are 4 or fewer, else the top `k` by `probs`.
  - Add any option the lethal check kept that the cut would drop.
- **The default** is the highest-`probs` candidate. It equals the net's pick unless the lethal check dropped that.
- **Each block:**
  - Deal `cfg.block` worlds. For each world and each candidate: copy the world, apply the candidate (`match_action`), and play out. All candidates in a block share the same worlds.
  - A world where any candidate can't be matched is dropped and counted in `worlds_mismatched`.
  - Spend one pass per (candidate, world).
- **After each block:**
  - Drop candidates whose paired difference to the leader is below `-cfg.margin` and more than `z` standard errors from zero.
  - Stop when one candidate is left, when the budget is spent, or when the next block wouldn't fit the budget.
- **Override:** pick the best candidate only if its `diff` against the default is over `margin` and over `z * se`. Otherwise pick the default.

- [ ] **Step 1: Write the failing tests.** Add two helpers to `toy.py`:
  - **`ScriptedGame(n_options, world_seed)`**, a `GuessedGame`:
    - The root is a Rocks decision on its own turn with `n_options` actions `{"kind": "opt", "i": i}`.
    - Any option leads to one decision of Zach's on his turn (`[{"kind": "pass"}]`), then a Rocks decision on its next turn. That's the stopping point.
    - It records `root_choice` and `world_seed`.
  - **`ScriptedPlayers(table, world_sd, noise_sd)`** scores a stopping point as `table[root_choice] + world_effect(world_seed) + noise(world_seed, root_choice)`, clamped to [-1, 1].
    - `world_effect` is shared by every candidate in a world, so paired differences remove it.

  The tests:

```python
def test_a_clearly_better_move_overrides_the_net(): ...       # cand mean +0.3 vs default 0.0, sd 0.1, 32 worlds -> overrode
def test_a_small_edge_keeps_the_net_pick(): ...              # +0.03 edge -> pick == default
def test_a_noisy_edge_keeps_the_net_pick(): ...              # +0.2 edge, sd 1.0 over 8 worlds -> pick == default
def test_candidates_share_the_same_worlds(): ...             # every candidate's guesses are copies of the same dealt worlds
def test_only_the_top_four_are_tried(): ...                  # 7 options -> 4 candidates by probs
def test_lethal_kept_options_join_the_candidates(): ...
def test_clear_losers_are_dropped_after_a_block(): ...       # passes < k * worlds
def test_the_budget_is_never_overspent(): ...                # Budget.passes(40), block 8, k 4 -> passes <= 40
def test_a_dropped_net_pick_moves_the_default(): ...         # allowed excludes the net pick -> default = next by probs
def test_unmatched_worlds_are_counted_and_skipped(): ...
```

- [ ] **Step 2: Run them to see them fail**
  - Run: `uv run pytest tests/lookahead/test_flat.py -q`
  - Expected: FAIL
- [ ] **Step 3: Implement `flat_search`.**
- [ ] **Step 4: Run them to see them pass**
  - Run: `uv run pytest tests/lookahead/test_flat.py -q`
  - Expected: all pass

### Task 7: The look-ahead agent

**Files:**
- Create: `python/optcg_ai/lookahead/agent.py`
- Test: `python/tests/lookahead/test_agent.py`

**Interfaces:**
- Consumes: Tasks 1 to 6
- Produces:
  - `@dataclass LookaheadConfig(passes: int | None = None, flat: FlatConfig = FlatConfig(), clock: ClockConfig = ClockConfig(), rocks_sampled: bool = False, tree: bool = False)`. `passes=None` means the real clock; an int means a fixed pass budget per decision.
  - `@dataclass DecisionContext(decision: Decision, keep: list[int], enc: Encoded, tracker: RevealTracker, decks: dict[int, Deck], rocks_seat: int, source: SeatCopier | None)`. `source=None` means following is broken right now.
  - `@dataclass Choice(index: int, logp: float, value: float, info: dict)`
    - `index` points into `keep`, as `NetAgent.choose` does.
    - `logp` and `value` are the net's for that move.
  - `LookaheadAgent(rocks_net, buggy_net, db: CardDB, cfg: LookaheadConfig, seed: int, players_factory=None)`:
    - `begin_game(worker: int) -> None`: a fresh `Clock` and the game's state
    - `end_game(worker: int) -> None`: sets that game's cancel flag and drops its state
    - `decide(worker: int, ctx: DecisionContext) -> Choice`: synchronous; the engine game loop uses it
    - `async choose_decision(worker: int, ctx: DecisionContext) -> Choice`: `decide` in `asyncio.to_thread`
- **Inside `decide`:**
  1. Run the net on `ctx.enc` for `probs` and `value`.
  2. A single option returns at once, with `info["forced"] = True`.
  3. `ctx.source is None` returns the net's pick, with `info["fallback"] = "following broken"`.
  4. Otherwise:
     - Take the time allowance, or the fixed passes.
     - Deal from `ctx.source` with seeds from the agent's `SeedStream`, seeded once with `seed`.
     - Each decision gets one seed list, extended as needed. The lethal check reads its first `lethal_worlds` seeds, and `flat_search`'s `deal_block` reads the same list from the start. So the search's first worlds are the lethal check's worlds.
     - On Zach's turn, run `defensive`. On Rocks's turn, run `offensive`, which returns at once if it finds a forced line.
     - Run `flat_search` (or the tree when `cfg.tree`) and charge the clock.
  5. Any exception returns the net's pick, with `info["fallback"] = "error: <type>: <message>"`.
- **`info` keys:**
  - `net_pick`, `pick` (bridge indices)
  - `candidates`: each with `index`, `mean`, `diff`, `se`, `passes`
  - `seconds`, `passes`
  - `lethal`: `{"dropped": [...], "forced": idx | None, "unknown": n}` (*after the Phase A review:* also `unmatched`, and `skipped: "mulligan"` at the mulligan)
  - `fallback`, `forced`, `worlds_mismatched` (*after the Phase A review:* also `worlds_failed`; `fallback` can be `"no guessed game matched"`, and after the lethal check an error plays the lethal-safe default; non-finite `se`/`mean`/`diff` are stored as `None`)

- [ ] **Step 1: Write the failing tests** (the toy as the source; `ToyPlayers`; a stub net whose probs and value come from a table)

```python
def test_a_forced_move_takes_no_time(): ...
def test_broken_following_plays_the_net_pick_and_says_so(): ...
def test_an_error_plays_the_net_pick_and_records_it(): ...    # players raise -> info["fallback"].startswith("error")
def test_a_forced_win_is_taken(): ...                          # offensive finds a line -> pick is it
def test_a_lethal_leaving_option_is_never_picked(): ...        # defensive drops the net's pick -> pick != net pick
def test_the_record_has_every_field(): ...
def test_seeds_never_come_from_the_game(): ...                 # two live toys, different seeds, same view -> same info
async def test_search_runs_off_the_event_loop():
    # players sleep 0.2 s per call; while choose_decision runs, a ticker coroutine ticks at least 5 times
async def test_end_game_cancels_a_running_search():
    # start choose_decision with slow players, call end_game after 0.1 s; it returns within 1 s
```

- [ ] **Step 2: Run them to see them fail**
  - Run: `uv run pytest tests/lookahead/test_agent.py -q`
  - Expected: FAIL
- [ ] **Step 3: Implement `LookaheadAgent`.** The cancel flag is passed as `cancel` to `playout_many` and `flat_search`.
- [ ] **Step 4: Run them to see them pass**
  - Run: `uv run pytest tests/lookahead/test_agent.py -q`
  - Expected: all pass

### Task 8: Records, the training skip, and the hook in `SelfPlayPolicy`

**Files:**
- Modify:
  - `python/optcg_ai/imitation.py` (`HumanGameRecord`, `human_trajectories`)
  - `python/optcg_ai/selfplay.py` (`SelfPlayPolicy.__init__`, `begin_game`, `act`, `end_game`, `abort_game`, `observe_human`)
  - `python/optcg_ai/play.py` (`HumanSessionPolicy.act`)
- Test: `python/tests/test_imitation.py`, `python/tests/test_selfplay.py`, `python/tests/test_play.py` (add tests)

**Interfaces:**
- Consumes: `LookaheadAgent`, `DecisionContext`, `Choice`
- Produces:
  - `HumanGameRecord.lookahead: bool = False` and `HumanGameRecord.ai_checkpoint: str | None = None`. Old records load unchanged.
  - `SelfPlayPolicy(decks, db, registry, follower_factory: Callable[[Matchup, dict[int, Deck]], GameFollower] | None = None)`
  - `SelfPlayPolicy.last_lookahead: dict[int, dict]`: worker to the latest `Choice.info`
- **Behavior:**
  - When the registry agent for the acting seat has `choose_decision`, `act` builds a `DecisionContext` and awaits `choose_decision`. The context's `source` is `g.follower.source()` when there is a follower.
  - With a follower:
    - `act` and `observe_human` call `g.follower.sync({"state", "actions", "actor", "log"} of that move)` before the move and `g.follower.apply(the chosen action dict)` after it.
    - `end_game` and `abort_game` call the agent's `end_game(worker)` and drop the follower.
  - `HumanSessionPolicy.act` copies `last_lookahead` into the move dict as `"lookahead"`.
  - `human_trajectories` skips a record with `lookahead=True` entirely. `imitation_examples` (his moves) is unchanged.

- [ ] **Step 1: Write the failing tests**

```python
def test_rocks_moves_from_lookahead_games_never_reach_ppo():
    rec = make_record(lookahead=True, ai_update=600)
    assert human_trajectories([rec], db, decks, current_update=600, window=10) == []

def test_his_moves_from_lookahead_games_still_train_buggy():
    rec = make_record(lookahead=True)
    assert imitation_examples([rec], db, decks) == imitation_examples([make_record(lookahead=False)], db, decks)

def test_old_records_load_without_the_new_fields(): ...
def test_a_lookahead_agent_gets_the_decision_context(): ...     # fake agent records ctx; keep/enc match the net path
def test_the_follower_sees_every_move_from_both_seats_in_order(): ...
def test_abort_game_ends_the_agents_game(): ...                 # fake agent's end_game(worker) called; follower dropped
def test_the_move_record_carries_the_lookahead_info(): ...      # HumanSessionPolicy move dict has "lookahead"
```

- [ ] **Step 2: Run them to see them fail**
  - Run: `uv run pytest tests/test_imitation.py tests/test_selfplay.py tests/test_play.py -q`
  - Expected: the new tests FAIL, the old ones pass
- [ ] **Step 3: Implement.**
- [ ] **Step 4: Run the full suite**
  - Run: `uv run pytest -q`
  - Expected: all pass

### Task 9: The checkpoint option for `play.py`

**Files:**
- Modify: `python/optcg_ai/play.py` (`PlayConfig`, `parse_args`, `Session.__init__`, `HumanSessionPolicy.end_game`, `finish_session`), `scripts/play.sh` (the usage comment only)
- Test: `python/tests/test_play.py`

**Interfaces:**
- Produces:
  - `PlayConfig.checkpoint: str | None = None`, set by `--checkpoint PATH` (an absolute path).
  - `Session.ai_update: int` is the checkpoint blob's `"update"` (600 for rocks@600), else `state.json`'s.
  - `Session.ai_checkpoint: str` is the checkpoint file's name.
- **Behavior:**
  - With `--checkpoint`, Rocks's net loads from that file instead of `rocks@latest.pt`.
  - Records get `ai_update = Session.ai_update` and `ai_checkpoint`.
  - `finish_session` measures the you bot and Buggy against the same checkpoint.
  - Without the flag, nothing changes. Nothing is restored, deleted or overwritten.

- [ ] **Step 1: Write the failing tests**

```python
def test_the_checkpoint_option_loads_that_rocks(tmp_path): ...          # nets differ from @latest; ai_update == 600
def test_records_carry_the_checkpoints_own_update(tmp_path): ...        # state.json says 700, record says 600
def test_the_batch_measures_against_the_same_checkpoint(tmp_path, monkeypatch): ...
def test_no_checkpoint_option_keeps_todays_behavior(tmp_path): ...
```

- [ ] **Step 2: Run them to see them fail**
  - Run: `uv run pytest tests/test_play.py -q`
  - Expected: the new tests FAIL
- [ ] **Step 3: Implement**, and add this line to the `scripts/play.sh` usage comment: `scripts/play.sh --run rocks_v3 --checkpoint /Users/zachstallbohm/Work/optcg-ai/runs/rocks_v3/checkpoints/rocks@600.pt`
- [ ] **Step 4: Run the full suite**
  - Run: `uv run pytest -q`
  - Expected: all pass

### Task 10: Final-hit losses in `misplays.py`

**Files:**
- Modify: `python/optcg_ai/misplays.py`
- Test: `python/tests/test_misplays.py`

**Interfaces:**
- Produces:
  - `count_misplays` adds `"final_hit_losses"`: games Rocks lost where the last landed hit was on Rocks's leader at 0 life, after an `Attack_WaitOnCounters` decision of Rocks's in that battle.
  - `final_hit_shortfalls(records, seat_of) -> list[int]` returns one number per such loss: `attacker power - (defender power + counter_amount) + 1000`, read at Rocks's last `Attack_WaitOnCounters` decision of that battle. It's the smallest counter that would have saved it.

- [ ] **Step 1: Write the failing tests**

```python
def test_a_final_hit_loss_is_counted_with_its_shortfall():
    rec = record_with_final_battle(atk=6000, dfn=5000, counter=0, rocks_life=0, rocks_lost=True)
    assert count_misplays([rec], rocks_seat)["final_hit_losses"] == 1
    assert final_hit_shortfalls([rec], rocks_seat) == [2000]

def test_a_win_or_a_saved_hit_is_not_counted(): ...
```

- [ ] **Step 2: Run them to see them fail**
  - Run: `uv run pytest tests/test_misplays.py -q`
  - Expected: the new tests FAIL
- [ ] **Step 3: Implement.**
- [ ] **Step 4: Run them to see them pass**
  - Run: `uv run pytest tests/test_misplays.py -q`
  - Expected: all pass

### Task 11: The sim reference measurement (code only)

**Files:**
- Modify: `python/optcg_ai/play.py` (`measure_winrate`)
- Create: `python/optcg_ai/sim_reference.py`
- Test: `python/tests/test_play.py`, `python/tests/test_sim_reference.py`

**Interfaces:**
- Produces:
  - `measure_winrate(..., greedy: frozenset[str] = frozenset(), results_out: Path | None = None)`:
    - Decks named in `greedy` play with `NetAgent(greedy=True)`.
    - `results_out` gets one JSON line per finished game: `{"game", "rocks_seat", "first", "winner"}`.
  - `python -m optcg_ai.sim_reference --games 1000 --out <abs path>` runs both matchups:
    - Rocks@600 greedy against hunter_v2@150 sampling, and against buggy_user@600 sampling
    - seats alternating (`_AlternatingEval`)
    - output to `runs/lookahead/sim_reference.json`: `{matchup: {"opp_rate", "n", "se", "games": [...]}}`
  - **It refuses to start when `pgrep -f OPTCGSim` finds a sim**, and prints the message to send the Rust session.

- [ ] **Step 1: Write the failing tests** (the server and pool faked as in the existing `measure_winrate` tests)

```python
def test_greedy_decks_play_their_top_move(): ...
def test_each_game_is_written_with_its_seats(tmp_path): ...
def test_the_reference_refuses_while_a_sim_runs(monkeypatch): ...
```

- [ ] **Step 2: Run them to see them fail**
  - Run: `uv run pytest tests/test_play.py tests/test_sim_reference.py -q`
  - Expected: the new tests FAIL
- [ ] **Step 3: Implement.**
- [ ] **Step 4: Run the full suite**
  - Run: `uv run pytest -q`
  - Expected: all pass

**End of Phase A.**
- Look for the E3 wheel: `ls /Users/zachstallbohm/Work/optcg-ai/engine/target/wheels/optcg_engine-*.whl`. If it's missing, E3 isn't built yet.
- In that case, write "Phase A complete, waiting on E3" in the ledger and report to Zach, giving the Rust session's status from the "Linked sessions" note or its last message.

---

## Phase B: needs E3 (`optcg_engine` importable)

**E3's names, confirmed by the Rust session on 2026-11-21:**
- `CardDb.load()`
- **Following:**
  - `Follower(db, deck0_text, deck1_text, first, start)`, where `start` is the first mulligan decision dict
  - `.sync(decision) -> FollowStatus(ok, excused, difference)`, where `decision` is the bridge's whole dict: `state`, `actions`, `actor`, `log`
  - `.apply(action)`: the action dict as the bridge reports it
  - `.restart(decision)`
  - `.seat_copy(seat, seed) -> GuessedGame`
  - `.full_table()`
- **`GuessedGame`** (seat copies only): `.decision()`, `.apply(index)`, `.winner()`, `.copy()`. Both seats use the AI-seat rules.
- **`FullGame`:**
  - `FullGame.new(db, deck0_text, deck1_text, first, seed)`
  - `FullGame.from_sim_table(db, deck0_text, deck1_text, table, first, seed)`
  - `.full_decision()`, `.full_table()`, `.full_copy()`, `.apply(index)`, `.winner()`, `.seat_copy(seat, seed)`
- **Batches and speed:** `step_many(guessed_games, indices)`, `bench(...)`
- **Errors:**
  - `DeckRefused`: names the cards
  - `TableRefused`: an effect resolving, shared by `restart` and `from_sim_table`
  - `IllegalMove`

**Installing it.** E3 comes as a wheel in `engine/target/wheels/`. Install it with `uv pip install /Users/zachstallbohm/Work/optcg-ai/engine/target/wheels/optcg_engine-<version>.whl`; this is a local file, not a download.
- A plain `uv sync` removes it, so reinstall the wheel after any `uv sync`.
- Never add it to `pyproject.toml`: a path source would make uv fetch maturin from PyPI.

Every test that imports it starts with `pytest.importorskip("optcg_engine")`, so the suite still runs without it. Phase B's runs use `-rs` and must show 0 skipped.

### Task 12: The engine link and its contract tests

**Files:**
- Create: `python/optcg_ai/engine_link.py`
- Test: `python/tests/test_engine_link.py`

**Interfaces:**
- Produces `engine_link.py`, the only module that imports `optcg_engine`. It sits outside the look-ahead package because it names `FullGame`.
  - `available() -> bool`
  - `deck_text(name: str) -> str`: reads `REPO/decks/<name>.txt`
  - `new_game(deck0: str, deck1: str, first: int, seed: int) -> FullGame`
  - `from_sim_table(deck0: str, deck1: str, table: dict, first: int, seed: int) -> FullGame`
  - `follower(deck0: str, deck1: str, first: int, start: dict) -> Follower`
  - `check_decks(deck0: str, deck1: str) -> None`: builds a `FullGame` and lets `DeckRefused` through
  - `class SeatOnly(game_or_follower)`: exposes only `seat_copy(seat, seed)`. Every look-ahead source, live or in engine test games, is wrapped in it.
  - Re-exported: `DeckRefused`, `TableRefused`, `IllegalMove`
  - `CardDb.load()` is cached once per process.

- [ ] **Step 1: Write the failing tests**

```python
def test_a_full_game_offers_no_plain_decision():
    assert not hasattr(new_game(deck_text("rocks"), deck_text("buggy_user"), 0, 1), "decision")
def test_a_guessed_game_offers_no_full_names():
    g = new_game(deck_text("rocks"), deck_text("buggy_user"), 0, 1).seat_copy(0, 5)
    assert not [n for n in dir(g) if n.startswith("full_")]
def test_a_fresh_seat_copy_has_no_log(): ...
def test_copy_is_exact(): ...                                  # same moves under a fixed rule
def test_seat_copy_ignores_the_game_seed(): ...                # same visible start, game seeds 1 and 2 -> equal copies
def test_same_view_games_give_equal_seat_copies(): ...         # from_sim_table on two tables differing only in his hand
def test_a_copys_view_matches_the_games_view():
    # build_view(copy.decision()["state"], seat, ...) == build_view(real.full_decision()["state"], seat, ...)
def test_hidden_cards_follow_decklist_odds(): ...              # 2,000 seeds; within 3 standard errors
def test_check_decks_names_the_refused_cards(): ...            # a deck text with an unchecked card id -> DeckRefused
def test_a_mid_effect_table_is_refused(): ...                  # from_sim_table on a table with "effect" -> TableRefused
def test_seat_only_hides_everything_but_seat_copy():
    with pytest.raises(AttributeError):
        SeatOnly(new_game(deck_text("rocks"), deck_text("buggy_user"), 0, 1)).full_decision
# added after the Phase A review (ledger F10, F1, m2, m4):
def test_seat_copies_work_from_a_worker_thread(): ...          # follower made on one thread; seat_copy/decision/copy/apply on another (asyncio.to_thread)
def test_long_engine_calls_release_the_gil(): ...              # a Python ticker thread keeps ticking during a long step_many/bench call
def test_decision_log_is_only_the_lines_since_the_last_call(): ...  # a second decision() without apply returns an empty log, or document and match the toy's behavior
def test_a_seat_copy_keeps_rocks_own_known_cards(): ...        # Rocks's own put-backs stay where Rocks's tracker says (its redacted tracker matches its copy)
def test_seat_copy_decisions_compare_whole(): ...              # leak-pair tests compare full decision dicts, not just action lists
```

- [ ] **Step 2: Run them to see them fail**
  - Run: `uv run pytest tests/test_engine_link.py -q -rs`
  - Expected: FAIL (no `engine_link`)
- [ ] **Step 3: Implement `engine_link.py`.**
- [ ] **Step 4: Run them to see them pass**
  - Run: `uv run pytest tests/test_engine_link.py -q -rs`
  - Expected: all pass, 0 skipped

### Task 13: Following the live game

**Files:**
- Create: `python/optcg_ai/lookahead/follow.py`
- Test: `python/tests/lookahead/test_follow.py`

**Interfaces:**
- Consumes: `engine_link.follower`, `engine_link.SeatOnly`, `engine_link.TableRefused`
- Produces:
  - `GameFollower(deck_texts: dict[int, str], first: int)`:
    - `sync(decision: dict) -> bool`: `decision` is `{"state", "actions", "actor", "log"}`, as the bridge sent it
    - `apply(action: dict) -> None`
    - `source() -> SeatCopier | None`: a `SeatOnly` around the E3 follower
    - `breaks: list[dict]`, each `{"step", "difference", "restarted_at"}`
- **Behavior:**
  - The first `sync` builds the E3 `Follower` with that decision as `start`, whichever seat's mulligan it is.
  - Each later `sync` calls the E3 `sync`. The bridge's own automatic moves are filled in inside E3.
  - After an unexcused difference (`ok` false), `source()` returns `None` until a `sync` whose state has no `"effect"`. That sync calls `restart(decision)`, and `source()` works again.
  - A `TableRefused` restart stays broken and tries again at the next `sync`.

- [ ] **Step 1: Write the failing tests**

```python
def test_all_24_saved_games_stay_followed_to_the_end():
    for rec in saved_games():                      # runs/rocks_v3/human_games/*.json, step order, both seats
        f = follow_record(rec)
        assert f.breaks == [] and f.decisions_with_source == f.rocks_decisions

def test_every_rocks_decision_gets_matching_seat_copies():
    # at each Rocks decision: a seat copy's decision() has the same actor and the same action dicts as the record
def test_following_starts_from_his_mulligan_when_it_comes_first(): ...
def test_a_forced_break_restarts_at_the_next_table_with_no_effect():
    # change one recorded move's table; source() is None until the next no-effect table, then works
def test_a_refused_restart_tries_again_later(): ...
```

- [ ] **Step 2: Run them to see them fail**
  - Run: `uv run pytest tests/lookahead/test_follow.py -q -rs`
  - Expected: FAIL
- [ ] **Step 3: Implement `GameFollower`.**
- [ ] **Step 4: Run them to see them pass**
  - Run: `uv run pytest tests/lookahead/test_follow.py -q -rs`
  - Expected: all pass, 0 skipped
- [ ] **Step 5: If a saved game breaks, stop.** It's an engine-vs-sim difference for the Rust session, not something to excuse here. Send the Rust session the game id, the step and the difference text.

### Task 14: The lethal check on real positions

**Files:**
- Test: `python/tests/lookahead/test_lethal_engine.py`
- Fixtures: `python/tests/lookahead/fixtures/lethal_*.json` (hand-built sim-format tables)

**Interfaces:**
- Consumes: `engine_link.from_sim_table`, then `.seat_copy(seat, seed)`; `forced_win`, `defensive`, `offensive`

Build each table by editing a real table from a saved game, keeping the sim format. Name the source game and step in each fixture file.

- [ ] **Step 1: Write the tests**

```python
def test_a_real_lethal_is_found(): ...                   # his 2 active attackers + DON vs Rocks at 0 life, no counters
def test_a_real_counter_that_saves_it_is_kept(): ...     # Rocks at 0 life with a counter that blocks the only lethal line
def test_a_real_cap_hit_vetoes_nothing(): ...            # node_cap=10 -> unknown, nothing dropped
def test_rocks_takes_a_real_forced_win(): ...            # offensive on Rocks's turn
def test_lethal_cost_on_saved_games(): ...                # added after the Phase A review (F8): at every Rocks decision of the 24 saved games, time the lethal check and count unknowns; write both to the step report; add a cheap engine-specific pre-filter (e.g. life and attackers left) if the cost is high
```

- [ ] **Step 2: Run them**
  - Run: `uv run pytest tests/lookahead/test_lethal_engine.py -q -rs`
  - Expected: all pass, 0 skipped. A failure means `attacker_moves` or `forced_win` mishandles a real action kind; fix it test-first.

### Task 15: The engine game loop

**Files:**
- Create: `python/optcg_ai/engine_games.py`
- Test: `python/tests/test_engine_games.py`

**Interfaces:**
- Consumes: `engine_link.new_game`, `engine_link.SeatOnly`, `NetPlayers`' net batching, `LookaheadAgent.decide`, `HumanGameRecord`
- Produces:
  - `@dataclass AgentSpec(kind: str, checkpoint: Path, deck: str, greedy: bool = False, passes: int | None = None, k: int = 4, sampled: bool = False)`
    - `kind` is `"net"` or `"lookahead"`.
    - `k` and `sampled` set `FlatConfig.k` and `LookaheadConfig.rocks_sampled`.
  - `play_engine_games(a: AgentSpec, b: AgentSpec, games: int, seed: int, out_dir: Path, procs: int = 4) -> list[dict]`
  - CLI: `python -m optcg_ai.engine_games --a KIND:CKPT:DECK[:greedy][:passes=N][:k=N][:sampled] --b ... --games N --seed S --out <abs dir> --procs 4`
- **Behavior:**
  - Game `i`: agent a takes seat `i % 2`. The first player is drawn from `random.Random(seed + i)`, standing in for the sim's roll.
  - Every decision goes through `offered()`, then `build_view`, then `encode`, as in the sim.
  - The loop reads the real game through `full_decision()`. A look-ahead agent gets `source=SeatOnly(real)` and a `RevealTracker` fed as in `SelfPlayPolicy`.
  - Each game is saved as `out_dir/<i>.json.gz`: a `HumanGameRecord` with `human_seat` = b's seat, `ai_update=600` and `lookahead` set from a's kind.
  - One line per game goes to `out_dir/results.jsonl`: `{"game", "a_seat", "first", "winner", "fallbacks", "seconds"}`.
  - Games already on disk are skipped, so a stopped run resumes.
  - One process per game slot, with `torch.set_num_threads(1)`.

- [ ] **Step 1: Write the failing tests**

```python
def test_seats_alternate_and_first_is_seeded(tmp_path): ...     # 8 games: a_seat 0,1,0,1...; first repeats for the same seed
def test_records_feed_count_misplays_unchanged(tmp_path): ...   # count_misplays runs on the saved records
def test_a_stopped_run_resumes(tmp_path): ...
def test_a_lookahead_agent_gets_only_seat_copies(tmp_path, monkeypatch): ...  # every ctx.source is a SeatOnly
```

- [ ] **Step 2: Run them to see them fail**
  - Run: `uv run pytest tests/test_engine_games.py -q -rs`
  - Expected: FAIL
- [ ] **Step 3: Implement.**
- [ ] **Step 4: Run them to see them pass**
  - Run: `uv run pytest tests/test_engine_games.py -q -rs`
  - Expected: all pass, 0 skipped
- [ ] **Step 5: Smoke test:** 20 games of Rocks@600 greedy against hunter_v2@150 sampling, into `runs/lookahead/engine/smoke/`
  - Expected: 20 lines in `results.jsonl` and no exceptions.
  - Stalled or capped games are counted and excluded the way `measure_winrate` does, with the count reported, so the agreement gate compares the same populations (Phase A review).

### Task 16: Measurements

**Files:**
- Create: `python/optcg_ai/lookahead/measure.py`
- Test: `python/tests/lookahead/test_measure.py`

**Interfaces:**
- Produces:
  - `rate(results: list[dict], side: str) -> tuple[float, int, float]`: (rate, n, standard error), where `side` is `"a"` or `"b"`
  - `agree(p1: float, n1: int, p2: float, n2: int) -> tuple[float, float, bool]`: the difference, its SE `sqrt(p1(1-p1)/n1 + p2(1-p2)/n2)`, and whether `|diff| <= 2*SE`
  - `leaf_check(games: int, every: int, worlds: int, seed: int, out: Path) -> dict`
    - It plays plain baseline engine games against hunter_v2@150. At every `every`-th Rocks decision, it deals `worlds` seat copies.
    - Each copy is played to the stopping point (the score), then on to the end (the outcome), in the same copy.
    - For the top-2 net candidates, it also scores two disjoint sets of 32 worlds.
    - Reported by decision type (`own`, `block`, `counter`): accuracy (sign of score vs outcome), calibration in 5 bins, the SD between world sets of a candidate's mean, how often one candidate is best in most worlds, and the difference in forced-win counts between world sets.
  - `knobs_from(leaf: dict) -> dict`, with these rules:
    - worlds: the smallest of 16, 32 or 64 where the between-set SD is at most 0.05
    - margin: max(0.05, mean absolute calibration error over bins with |score| < 0.5)
    - lethal slack: the 95th percentile of the forced-win count difference, rounded up
  - `speed(games: int, passes: int, seed: int) -> dict`: passes per second, plus the time shares for engine, view building and net
  - `write_report(path: Path, title: str, sections: list[tuple[str, str]]) -> None`

- [ ] **Step 1: Write the failing tests** (synthetic inputs for `rate`, `agree` and `knobs_from`; tiny real runs for `leaf_check` and `speed`)

```python
def test_agree_uses_two_standard_errors_of_the_difference():
    assert agree(0.175, 1000, 0.15, 1000)[2] is True
    assert agree(0.25, 1000, 0.15, 1000)[2] is False

def test_knobs_follow_the_rules(): ...
def test_leaf_check_scores_and_finishes_the_same_copy(): ...   # 2 games, every=10, worlds=2
def test_speed_splits_the_time(): ...                         # shares sum to about 1
```

- [ ] **Step 2: Run them to see them fail**
  - Run: `uv run pytest tests/lookahead/test_measure.py -q -rs`
  - Expected: FAIL
- [ ] **Step 3: Implement.**
- [ ] **Step 4: Run them to see them pass**
  - Run: `uv run pytest tests/lookahead/test_measure.py -q -rs`
  - Expected: all pass, 0 skipped

---

## Phase C: measurement runs (report each long run to Zach first)

Before each run:
- Give Zach the run, the expected time and the lid and charger reminder, and wait for his go.
- Run the full suite: `uv run pytest -q`. Expected: all pass.

### Task 17: Step 0

- [ ] **Step 1: The engine baseline.** Plain Rocks@600 greedy, 1,000 games each against hunter_v2@150 sampling and against buggy_user@600 sampling.

```bash
uv run python -m optcg_ai.engine_games --a net:/Users/zachstallbohm/Work/optcg-ai/runs/rocks_v3/checkpoints/rocks@600.pt:rocks:greedy --b net:/Users/zachstallbohm/Work/optcg-ai/runs/hunter_v2/checkpoints/buggy_user@150.pt:buggy_user --games 1000 --seed 1 --out /Users/zachstallbohm/Work/optcg-ai/runs/lookahead/engine/baseline_hunter --procs 4
```

  - Run it again with `buggy_user@600` and `--out .../baseline_buggy`.
  - Expected: 1,000 lines in each `results.jsonl`.
- [ ] **Step 2: The sim reference.**
  - Run `pgrep -f OPTCGSim`; it should print nothing. Tell the Rust session, and run the sim suite: `uv run pytest -m sim -q` (expected: all pass).
  - Then run: `uv run python -m optcg_ai.sim_reference --games 1000 --out /Users/zachstallbohm/Work/optcg-ai/runs/lookahead/sim_reference.json`
  - Tell the Rust session when the sim is free.
  - Expected: both matchups have `n` of about 1,000.
- [ ] **Step 3: The agreement gate.** `agree()` for each matchup: the opponent's win rate on the engine against the sim.
  - If either disagrees, stop and bring both numbers and the SE to Zach. Phase C goes no further.
- [ ] **Step 4: The leaf check and the knobs.**
  - Run `leaf_check(games=200, every=5, worlds=8, seed=2, out=.../reports/leaf.json)`, then `knobs_from`.
  - Write a ledger line for each knob that changes, naming the number behind it.
- [ ] **Step 5: The speed figure.**
  - Run `speed(games=20, passes=128, seed=3)`.
  - Set the main budget: the largest passes per decision such that 1,000 games against the hunter fit in 10 hours on 4 processes. Ledger it.
- [ ] **Step 6: Write `runs/lookahead/reports/step0.md`:**
  - the baseline and reference rates with their SEs
  - the agreement result
  - the leaf numbers, the knobs and the speed
  - the final-hit losses and shortfalls from the baseline games
  - plain Rocks's `counter_cant_save` rate

  Send Zach a short summary.

### Task 18: Step 1 strength

- [ ] **Step 1: Look-ahead Rocks against hunter_v2@150, 1,000 games at the main budget.**
  - Use `--a lookahead:...rocks@600.pt:rocks:passes=<main>` into `runs/lookahead/engine/flat_hunter_main`.
  - This is the overnight run, so report to Zach first.
- [ ] **Step 2: 500 games each at a quarter and a sixteenth of the main budget**, into `flat_hunter_q4` and `flat_hunter_q16`.
- [ ] **Step 3: 1,000 games against buggy_user@600 at the main budget**, into `flat_buggy_main`.
- [ ] **Step 4: The two choices step 1 tries** (the spec's "step 1 also tests sampled moves" and "step 1 tries others" for k). Each is 500 games against the hunter at the main budget:
  - Rocks sampling inside guessed games (`:sampled`), into `flat_hunter_sampled`
  - `k=2` and `k=8`, into `flat_hunter_k2` and `flat_hunter_k8`

  Keep greedy and k = 4 unless another setting lowers the hunter's win rate by more than 2 SE of the difference against `flat_hunter_main`. Write a ledger line for the decision.
- [ ] **Step 5: 100 games against the hunter at the real clock** (`passes` left out), into `flat_hunter_clock`.
  - Check: no game overran the clock. `Clock` clamps `own_left` at 0, so sum the seconds charged per game from the records' `info["seconds"]` rather than reading `own_left`.
  - Report the distribution of Rocks's think time per decision on his turn.
- [ ] **Step 6: The success check**, written to `runs/lookahead/reports/step1.md`:
  - the hunter's win rate against look-ahead Rocks at the main budget, lower than the step-0 baseline by more than 2 SE of the difference
  - lower again as the budget grows, from a sixteenth to a quarter to the main budget
  - not worse against the Buggy AI than the baseline, within 2 SE
  - fewer `counter_cant_save` and a smaller final-hit shortfall than plain Rocks
  - the fallback count
- [ ] **Step 7: If the main-budget check fails, stop and bring the report to Zach.** Don't switch it on.

---

## Phase D: switch it on for good

### Task 19: Always-on look-ahead in `play.py`

Do this task only after Task 18's success check passes.

**Files:**
- Modify: `python/optcg_ai/play.py` (`Session.__init__`, `HumanSessionPolicy.end_game`)
- Test: `python/tests/test_play.py`; sim smoke test `python/tests/sim/test_play_smoke.py` (add a case)

**Interfaces:**
- Consumes:
  - `LookaheadAgent` and `LookaheadConfig(passes=None, flat=<the step-0 knobs>)`
  - `GameFollower`, `engine_link.check_decks`
  - `SelfPlayPolicy(..., follower_factory=...)`
- **Behavior:**
  - `Session` loads rocks@600 (Task 9's checkpoint) and buggy_user@600.
  - At startup it calls `check_decks` and exits with the refused cards named. This happens before any window opens.
  - Rocks is registered as a `LookaheadAgent`, and every record gets `lookahead=True`. There's no flag to turn it off.
  - The session report adds: fallbacks per game, breaks and restarts in following, and Rocks's think time on his turns and on its own.

- [ ] **Step 1: Write the failing tests**

```python
def test_every_session_game_uses_the_lookahead(tmp_path): ...         # registry agent is a LookaheadAgent; record.lookahead
def test_a_refused_deck_stops_the_session_before_any_game(tmp_path, monkeypatch): ...
def test_the_report_counts_fallbacks_and_restarts(tmp_path): ...
```

- [ ] **Step 2: Run them to see them fail**
  - Run: `uv run pytest tests/test_play.py -q`
  - Expected: the new tests FAIL
- [ ] **Step 3: Implement.**
- [ ] **Step 4: Run the full suite**
  - Run: `uv run pytest -q`
  - Expected: all pass
- [ ] **Step 5: One scripted sim game.** Follow the sim rules: pgrep, tell the Rust session.
  - Run: `uv run pytest -m sim tests/sim/test_play_smoke.py -q`
  - Expected: pass. The game record has a `lookahead` entry on every Rocks move with more than one option, no fallback (including no "no guessed game matched"), and `passes > 0` on every one of those moves.
- [ ] **Step 6: Tell Zach it's on**, with the command:

```bash
scripts/play.sh --run rocks_v3 --checkpoint /Users/zachstallbohm/Work/optcg-ai/runs/rocks_v3/checkpoints/rocks@600.pt
```

---

## Phase E: Step 2, the search tree (ships only if it beats step 1)

### Task 20: The search tree

**Files:**
- Create: `python/optcg_ai/lookahead/tree.py`
- Modify: `python/optcg_ai/lookahead/agent.py` (use `tree_search` when `cfg.tree`)
- Test: `python/tests/lookahead/test_tree.py`

**Interfaces:**
- Consumes: `Guess`, `Players.evaluate`, `playout_many`'s stopping rule, `Budget`, `defensive` and `offensive` (run at the root first, as in step 1)
- Produces:
  - `@dataclass TreeConfig(m: int = 4, c_visit: float = 50.0, c_scale: float = 1.0)`: starting values from Gumbel AlphaZero
  - `class Tree`
  - `tree_search(root: RootInfo, deal_one: Callable[[], Guess], players: Players, budget: Budget, flat_cfg: FlatConfig, cfg: TreeConfig, allowed: list[int] | None, reuse: Tree | None, cancel=...) -> tuple[SearchResult, Tree]`
- **Behavior:**
  - **At the root:** Gumbel top-m over the net's logits among the allowed moves, then sequential halving with completed Q-values.
  - **Each pass:** a fresh guess. Rocks's decisions descend by the net's priors plus the values found so far. Zach's moves and draws happen as sampled, without branching. The stopping-point score is backed up the tree.
  - **Node keys come from Rocks's view only:** `build_view` for Rocks's seat, hashed. The guessed hidden cards never enter a key.
  - **Override:** the same rule as step 1, applied to the root's completed values against the default.
  - **Tree reuse:** between Rocks's decisions in one turn, the tree is reused when the new root's key is a child of the old root. Otherwise it starts fresh.

- [ ] **Step 1: Write the failing tests** (toy game)

```python
def test_keys_ignore_the_guessed_hidden_cards(): ...    # two guesses differing only in his hand -> same node
def test_it_finds_a_two_step_line_flat_misses(): ...    # toy position: attach then attack wins; flat's net playouts don't
def test_the_override_rule_still_guards_the_net_pick(): ...
def test_the_tree_is_reused_within_a_turn_only(): ...
def test_the_budget_is_never_overspent(): ...
```

- [ ] **Step 2: Run them to see them fail**
  - Run: `uv run pytest tests/lookahead/test_tree.py -q`
  - Expected: FAIL
- [ ] **Step 3: Implement.**
- [ ] **Step 4: Run them to see them pass, then the full suite**
  - Run: `uv run pytest tests/lookahead/test_tree.py -q && uv run pytest -q`
  - Expected: all pass

### Task 21: Tree against flat, then ship or not

- [ ] **Step 1: The tree runs.** Report to Zach first.
  - 1,000 games against the hunter at the main budget, into `tree_hunter_main`.
  - 500 games each at a quarter and a sixteenth.
  - 1,000 games against buggy_user@600.
- [ ] **Step 2: Compare with Task 18's flat runs at the same budgets.** The tree ships only if the hunter wins less against it than against flat, by more than 2 SE, at the main budget, and it's no worse against the Buggy AI.
- [ ] **Step 3: If it ships:** set `LookaheadConfig.tree = True` in `Session` and add the test `test_sessions_use_the_tree_once_it_shipped`. Then run the full suite and one scripted sim game, as in Task 19 step 5.
- [ ] **Step 4: Write `runs/lookahead/reports/step2.md`** and tell Zach the result either way.
