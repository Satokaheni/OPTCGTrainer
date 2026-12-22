# Fresh training, implementation plan

> **For agentic workers:** built with pstack's Feature playbook (see "How each task is built"), one task at a time. Steps use checkboxes for tracking. Ledger: `docs/superpowers/plans/2026-12-19-fresh-training-ledger.md`.

**Goal:** an AI that learns Blackbeard and Rocks from scratch by playing itself on our own engine, with proof of whether it's getting better.

**Architecture:** a new Rust crate (`engine/crates/arena`) plays many games side by side and writes what each seat may see into number arrays. A new Python package (`optcg_ai/fresh`) holds the net, the learning loop and the tests. Nothing of today's AI is changed.

**Tech stack:** Rust 2024 with pyo3 0.30.1 (already used), Python 3.12, PyTorch with MPS, pytest.

**Spec:** `docs/superpowers/specs/2026-12-19-fresh-training-design.md`, approved by Zach on 2026-12-19. The spec wins over this plan.

**Not in this plan:** stage 2's decks beyond what the settings allow, teaching rounds from look-ahead, and connecting the new AI to the board and the coach. The first two get their own plan after stage 1. The board belongs to part 2 (`2026-12-19-ai-on-the-board-draft.md`), which Zach still has to approve, and it has to be ready before Zach can play the new AI.

## Order and gates

**On hold since 2026-12-19, at Zach's word:** "we need to make sure the rust build finishes first with all the cards and everything", along with the deck builder. Tasks 2 to 8 start when the Rust session has finished plan 1 (`2026-12-19-any-deck.md`) and plan 2 (`2026-12-19-card-waves.md`). Task 1's download is done; its text cleaning is not. Also needed before Task 2: the deck files for Zach's Blackbeard, Rocks and Buggy lists, and a tested list for 1.46b that holds all their cards.

1. Task 1 (done first), then Tasks 2 and 3.
2. **Gate A, Task 3's speed:** 3,000 decisions a second or more: go on. 1,000 to 3,000: go on with the smallest net and tell Zach the stage lengths. Under 1,000: stop and bring it to Zach.
3. Tasks 4 to 8.
4. **Gate B, Zach's go** for stage 1, with the measured speed and expected length. No training before it, except the tiny trial in Task 6 (under 10 minutes).

## Global constraints

- **No hidden cards** reach the AI, in play or in training: not the other side's hand, either deck's order, or any face-down Life.
- **The opponent's deck list never reaches the new AI,** and neither does anything computed from it. Old nets used as yardsticks keep their old input.
- No git commands. Review ranges come from folder copies.
- The live `engine/` belongs to the Rust session until it says its merge is done. Until then, work in a copy in the scratchpad, made from its candidate, and tell it before anything goes into the live code.
- Never change: `data/card_text.jsonl`, `data/cards_dump.jsonl`, `data/1.46b/`, `data/replays/ranked`, `runs/` of earlier work, `python/optcg_ai/lookahead/`, or the installed `optcg_engine` package. `uv run --no-sync`, never `uv sync`.
- No new packages or crates from the network.
- Speed is measured only when nothing else heavy runs on the Mac. Ask the Rust session first.
- Any run over 30 minutes goes to Zach first. Two parallel workers at most, short output.
- Nothing starts with less than 15 GB free. Scratch copies and builds go when their task is reviewed.

## Review focus

1. A card, event or list entry the seat shouldn't know slips into the arrays through an unusual moment: a search, a Life trigger, a put-back, a card returned from hand to deck.
2. A very crowded table (long trash, many choices) is cut off instead of written in full.
3. Training picks up after a crash with slightly different state: random numbers, opponent pool, half-finished games or counters.
4. The memorized-number blanking differs between when a move was played and when it is learned from, which quietly spoils the learning.
5. A game that never ends blocks a place forever, or a bad game stops the whole run without a saved state.

Each has a named test below.

## How each task is built

Read the pstack files under `~/.claude/plugins/cache/cursor-plugins/pstack/0.15.36/` directly. A `pstack:poteto-agent` worker (sonnet) builds test-first. A reviewer on another model (opus) gets the diff and the spec, not the worker's view. Task 2 starts with **architect**. Task 3 follows **benchmark-checklist**. Task 8 ends with **interrogate** over everything.

## Files

| File | Holds |
|---|---|
| `engine/crates/arena/src/lib.rs` | `Arena`: many games, threads, finished games |
| `engine/crates/arena/src/sight.rs` | What one seat may see, as numbers |
| `engine/crates/arena/src/history.rs` | The last 16 public events per seat |
| `engine/crates/arena/src/py.rs` | The Python module `optcg_arena` |
| `engine/crates/simfmt/src/sim_game.rs` | Change: `settle` and `play_move` become public |
| `engine/crates/core/src/{state,testing}.rs` | Change: a public reader for this turn's player flags; a test helper that swaps hidden cards |
| `scripts/build_arena.sh` | Builds the module into `python/native/` (not installed into the environment) |
| `python/optcg_ai/fresh/arena.py` | Loads the module, owns the arrays |
| `python/optcg_ai/fresh/batch.py` | Uneven rows to padded batches |
| `python/optcg_ai/fresh/net.py` | `FreshNet` |
| `python/optcg_ai/fresh/learn.py` | Advantages and the PPO update |
| `python/optcg_ai/fresh/decks.py` | Practice decks with swapped cards |
| `python/optcg_ai/fresh/loop.py` | The training run: play, learn, save, resume, pause |
| `python/optcg_ai/fresh/match.py` | Games between any two players, old nets included |
| `python/optcg_ai/fresh/judge.py` | The ladder, the yardsticks and the stop rules |
| `configs/fresh_stage1.json` | Every setting of stage 1 |

---

### Task 1: Card text

- [ ] `data/card_text_1.46b.jsonl` exists, from `cardtext_fetch.fetch_all` with that path. `data/card_text.jsonl` still has sha256 `85673dd2…a62029e2`.
- [ ] Test `test_fresh_cardtext.py`: OP18-080, OP18-047, OP18-059 and every card in the decks used have text; a card in `data/1.46b/cards.jsonl` without text is listed in the ledger and reads as "no text" without an error.
- [ ] `test_text_is_clean`: seven cards (OP03-032, OP04-042, OP06-026, ST32-001, ST32-003, ST32-004, ST32-005) carry web page leftovers ("Switch to Card", "CARD VIEW", "Product Information") and lack the attribute word, which the page shows as a picture. The new loader removes the leftovers and puts `<Slash>` back; the sim's data says Slash for all seven. Neither text file is edited. No other card may hold such leftovers, or "by attribute cards" without its word.

### Task 2: The arena

**Produces** (Python module `optcg_arena`):

```python
class Arena:
    def __init__(self, data_dir: str, games: int, threads: int, max_decisions: int = 1500): ...
    def card_ids(self) -> list[str]                  # index -> card id; 0 is "unknown"
    def tested_cards(self) -> list[str]              # cards the engine is proven to play
    def start(self, slot: int, deck0: str, deck1: str, first: int, seed: int, keep_log: bool = False) -> None
    def load(self, slot: int, position: dict) -> None    # a table, what each seat knows, and its event history
    def observe(self, slots: np.ndarray) -> dict[str, np.ndarray]   # one row per slot, uneven rows with offsets
    def step(self, slots: np.ndarray, choices: np.ndarray) -> None
    def finished(self) -> list[tuple[int, int | None, str, int]]    # slot, winner, reason, decisions
    def full_decision(self, slot: int) -> dict       # the old dict format; needs keep_log; only for old nets and tests
```

`observe` returns `actor`, `tok_off`, `act_off`, then per card `tok_card` (int32), `tok_zone` (int8), `tok_feat` (float32 × 30); per event `ev_kind`, `ev_mine`, `ev_card`, `ev_card2`, `ev_amount` (16 per row, kind 0 = empty); `scalars`; per move `act_kind`, `act_button`, `act_choice`, `act_src`, `act_tgt`.

**The 30 numbers per card:** today's 17 in today's order (`encode.py`), then 13 more: can't attack, On Play off, Banish, Double Attack, Blocker until the opponent's turn ends, can't be blocked, base power changed, power this turn, power this battle, abilities used, played this turn, counter value in hand, and a negation that lasts to the owner's turn end. **A card's depth in a deck is given only when the engine marks its position as known to that seat** (`known.position`). Knowing which cards went to a deck isn't knowing their order.

**Zones:** today's 16 without `OPP_POOL`, plus `OPP_DECK_KNOWN` and `TRIGGER`. `MY_POOL` stays: it's the seat's own list minus what it has seen. **Scalars:** today's, plus each side's "can't play Characters" and "hand trashed by an effect" flags.

**Rules of the task**
- All legal moves are offered, in the bridge's order. The old trimming isn't used, because it needs both deck lists.
- No uid, zone order of a hidden pile, or list position reaches Python. Counted cards are sorted by card index.
- **Events come from a fixed list:** played, attacked, blocked, countered, K.O.'d, damage taken, DON!! given, effect started, card moved, card drawn, mulligan, turn started. Phase changes are left out, because a Life trigger phase tells the attacker that a hidden card has a [Trigger]. A drawn card is named only to its owner. A moved card follows the event's own `visible_to`. Whether a seat could see an effect's source is noted at the moment it starts, not after the whole move, since a card can become public later in the same move.
- Reaching `max_decisions` ends the game with no winner (reason `cap`). For learning, a cap and a draw both count 0 for both seats. Neither counts as a win in any test, and both are reported.
- A panic inside one game ends that game with reason `error` and leaves the others running. None of that game's waiting decisions are learned from.

Steps, each test written and seen failing first:

- [ ] Architect pass on the interface above. Changes go in the ledger.
- [ ] Rust `arena_plays_like_sim_game`: 300 random games with the same seed and picks through `SimGame` and `Arena` give the same moves on offer, winner and length.
- [ ] Python `test_matches_the_old_encoding`: on 5,000 positions from random games with both decks, every shared number equals `encode.encode(build_view(...))`. Expected differences, each checked by its own rule: the opponent's remaining list is gone, deck depths are stricter, the seat's own pool leaves out cards it knows are in its deck, and known hand cards come from the engine's marks and not from the old guess out of the log. Don't copy the old guess to make this pass.
- [ ] Rust `shuffling_hidden_cards_changes_nothing`: at 5,000 decisions, shuffle everything the acting seat doesn't know: the opponent's hand, both decks, all face-down Life, and the order of cards it knows by name but not by place. Arrays and moves are byte-identical.
- [ ] Rust `other_hidden_cards_change_nothing`: the same, with the opponent's unknown cards replaced by cards from outside their list. The helper replaces the game's own record of that deck list too (`decks`, `canon`), or a leak of the list would go unseen. The sample must hold at least 100 each of: search in progress, Life trigger, put-back, effect choice, counter step.
- [ ] Rust `events_hide_what_the_seat_could_not_see`: change the hidden cards **before** a move, play the same move in both copies, and compare the new events. Where the move makes a changed card public, only that card may differ. Without this, a leak already written into the history looks the same in both copies.
- [ ] Rust `planted_leaks_are_caught`: five test-only switches, each caught by a test above: a hidden card, the opponent's list, an event's card, the order of a hidden pile, and a move on offer that depends on the list.
- [ ] Rust `load_keeps_what_was_known`: a saved position loaded and written out again gives the same arrays, with known hand cards and events included.
- [ ] Rust `crowded_table_is_complete`: a table with 45 cards in each trash and 30 moves on offer loses nothing.
- [ ] Rust `replays_from_seed_and_picks`, also with 1 and 4 threads: same arrays.
- [ ] Rust `one_bad_game_does_not_stop_the_rest` and `cap_ends_a_game`.
- [ ] `scripts/build_arena.sh`, a README section, clippy clean, engine suites of the touched crates pass.

### Task 3: The speed test (Gate A)

**Produces:** `scripts/fresh_speed.py`, `runs/fresh_speed/report.md`.

- [ ] Measure apart, 5 s per setting after a 2 s warm-up, then three 20 s runs of the best setting of each kind, giving the median and range:
  - the arena with random picks: 256 and 1,024 games, 1, 2 and 4 threads;
  - the net choosing moves: sizes 2×128, 3×160 and 4×192, batches of 256 and 1,024, CPU and MPS;
  - the net learning: the same sizes, batches of 1,024 and 4,096, on MPS.
- [ ] Net rows come from real positions out of the arena, not made-up sizes.
- [ ] Then the whole loop together for 4 minutes for each size: play, a throwaway PPO step with four passes, and 20% of games against a frozen copy, whose moves cost time but don't count. **Only this number is compared with the gate.** One more run at two passes is reported, as it's a choice Zach may want.
- [ ] Record the Mac's temperature state and load before each run. A run with other heavy programs doesn't count.
- [ ] Total time under 30 minutes. If it needs more, split it and tell Zach.
- [ ] The report names the chosen size, the limit (processor or graphics chip), and days for 300 million and 1 billion decisions.

The net, padding and PPO step used here are rough first forms, thrown away afterwards. Tasks 4 and 5 build the real ones test-first.

### Task 4: The net

**Produces:** `FreshNet(n_cards, d, layers, vocab, text_len)`, `forward(batch) -> (logits, value)`; `pad(rows) -> Batch`, rounding card rows up to a multiple of 16 and moves to a multiple of 8.

- A card is the sum of its text, its stats, its zone, its 30 numbers and, unless blanked, its memorized number. Events are extra items beside the cards.
- **Blanking is drawn per seat and game** (half of them), stored with every decision and used again when learning from it. In real play, a card's memorized number is used only if the card was seen in at least 10,000 training decisions.
- The word list is fixed from `card_text_1.46b.jsonl`. The card table's order comes from `Arena.card_ids()` and is saved in the checkpoint. Loading with another order maps by card id.

- [ ] `test_batch_equals_one_by_one`: same scores within 1e-4 alone or in a mixed batch.
- [ ] `test_blanked_net_ignores_the_memorized_number`: changing it changes nothing when blanked.
- [ ] `test_play_and_learn_use_the_same_blanking`: before any learning step, the stored and recomputed move chances agree within 1e-4 for every row.
- [ ] `test_unseen_card_uses_text_only`, `test_loads_with_a_longer_card_list`, `test_moves_without_a_card_score_fine`.
- [ ] `test_learns_a_tiny_set`: fits 200 positions to over 95% in under 60 s on the CPU.

### Task 5: Learning

**Produces:** `learn.advantages(values, rewards, next_values, done, lam)` and `learn.update(net, opt, rows, cfg) -> dict`. Settings start from today's: lr 3e-4, clip 0.2, 4 passes, entropy 0.01, value 0.5, λ 0.95, no discount.

- Play runs in fixed stretches, so long games count as much as short ones. A seat's last open decision waits for the next stretch, when its next value is known.
- Only decisions made by the current net are learned from and counted.
- An update stops its passes early when the new moves drift too far (approx KL over 0.03), and a non-finite number throws the update away and restores the last save.

- [ ] `test_advantages_match_the_old_gae` on whole games; `test_split_game_equals_whole_game` when a game spans three stretches.
- [ ] `test_rewards_follow_the_seat`: +1 and −1 reach the right seat when both seats are the same net, and 0 reaches both at a cap or draw. `test_error_games_are_dropped`.
- [ ] `test_past_version_rows_are_left_out`, `test_bad_update_is_undone`.

### Task 6: The run

**Produces:** `python -m optcg_ai.fresh.loop --config configs/fresh_stage1.json --run runs/fresh_s1 [--resume]`, `decks.practice_deck(name, rng) -> str`.

- **Opponents:** 80% itself, 20% older versions. Older ones are picked with weight `max(0.05, 1 − win rate against it over its last 100 games)`, at most 4 loaded at a time. A version is kept every 5 million decisions (the last 10) and every 50 million (all).
- **Matchups:** 60% Blackbeard vs Rocks, 20% each mirror match, seats and first player even.
- **Practice decks:** half are the exact lists. The others swap 1 to 8 cards for cards seen in at least 2% of ranked decks with that Leader, limited to `tested_cards()` and checked with the engine's deck rules. `data/deck_pools.json` is made from the ranked replays, holds only card ids and shares, and stays out of git. With too few cards in a pool, fewer are swapped and the log says so.
- **Saves** every 15 minutes and at a clean stop: net, optimizer, opponent pool and its records, counters, random states. Written to a new file, then renamed. The last 3 are kept. Half-finished games are dropped and dealt again.
- **Good guest:** low priority, pauses under 15 GB free or over the memory limit in the settings (default 6 GB), and goes on by itself.
- **Ends** at 1 billion decisions, at the approved time, or when `judge` says so.
- **A failed game** is logged with its decks, seed and picks. More than 1 in 1,000 stops the run.

- [ ] `test_resume_keeps_everything`: save, load, then run one update on the same stored decisions with and without the stop. Weights, optimizer, random states, counters and opponent pool are identical.
- [ ] `test_kill_during_a_save`: the last good save loads.
- [ ] `test_pause_and_go_on` with a fake disk reading; `test_failed_games_are_reported`; `test_practice_decks_are_legal` on 2,000 decks; `test_exact_lists_are_half`.
- [ ] **Tiny trial, under 10 minutes:** 2×128, 200,000 decisions. It must beat the random bot in at least 90% of 500 games with each deck (old runs were at 80% to 100% after as many decisions), stop, resume, and leave no errors. Deleted afterwards.

### Task 7: The tests of strength

**Produces:** `match.play(a, b, deck_a, deck_b, games, seed) -> Result` (same deals for the same seed, each deal from both seats; moves are drawn from the net's chances with the deal's own random numbers, for every test alike), `judge.ladder`, `judge.yardsticks`, `judge.win_chance_table`, `judge.verdict`.

- **Old nets** (B90 Rocks, hunter_v2 Buggy@150) play through `full_decision` and their old encoding, with their old card list. Cards they never knew count as unknown, with stats.
- **`judge.verdict`** follows the spec to the letter:
  - *Levelled off:* under 52% of 2,000 games against the version 100 million decisions earlier, twice in a row, 50 million apart.
  - *Easy bar:* new Rocks minus old Rocks, each against the new Blackbeard on the same 2,000 deals, is above 0 by more than 2 paired standard errors.
  - *Stop early:* at 300 million or later, levelled off and the easy bar failed.
- **The hunter:** every 200 million decisions, a copy learns for 20 million against the frozen net. Over 60% of 2,000 games, it joins the opponents. Its time is part of the estimate Zach gets.
- **The random bot:** 500 games, at least 99% wins after stage 1. Less means something is broken.
- **Reading other games:** ranked games, Zach's games and the expert positions go through `Arena.load`. A position that can't be rebuilt with what the seat knew is skipped and counted.
- The old Buggy hunter's home game, ranked and Zach's win chances, and the 16 expert positions are reported only. Expert positions print the AI's three favourite moves beside the expert's, and no score.

- [ ] `test_old_net_plays_as_before`: on 200 positions from saved engine games, B90's choice through `full_decision` equals its choice through today's path.
- [ ] `test_the_right_side_gets_the_win`: B90 against the random bot wins over 90% as player a, and loses as often when the two are swapped. `test_same_net_scores_even`: a net against itself is within 4 standard errors of 50% over 2,000 drawn games.
- [ ] `test_verdict` on made-up histories: rising, flat once, flat twice, flat and failing, failing but rising.
- [ ] `test_deals_never_overlap_training`: test seeds come from their own range.

### Task 8: Ready to train (Gate B)

- [ ] Full Python suite, engine suites of the touched crates, the sim suite once (check `pgrep -f OPTCGSim` first).
- [ ] **Interrogate** over the whole change, then one round of fixes.
- [ ] A 25-minute trial of the real settings. Compare its speed with Gate A, read its memory and disk use, then delete it.
- [ ] Give Zach: the speed, how long stage 1 takes to 300 million and 1 billion decisions with tests and hunters included, what it does to the Mac meanwhile, and how to stop it.
- [ ] Clean up: scratch copies, trial runs, builds nothing uses.

## Calls I made (Zach can change any)

- Every legal move is offered. The old AI had pointless moves removed, but that needed both deck lists. The new AI has to learn this itself.
- Mirror matches are 40% of practice.
- The code lives beside today's AI and shares only small pieces, so nothing that works now can break.
