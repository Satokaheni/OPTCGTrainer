# Ranked games to training examples: Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: superpowers:executing-plans (inline, Zach's usual choice). No git: the
> project has no repo (Zach's rule), so there are no commit steps.

**Goal:** Turn every ranked replay (`data/replays/ranked`) into training examples for the Rocks and Buggy seats. Each
example is the board as that seat saw it, encoded exactly as the AI sees its own games, plus the moves the AI would be
offered there, the move the ranked player took, and who won. This is step 2 of 3. Step 3 decides how much training uses
these examples (Zach's call).

**Architecture:**
- `python/optcg_ai/logdecisions.py` walks a log with `LogBoard` (step 1). At each decision of the kinds below it gives
  the board in the bridge's state format, the moves rebuilt from the board and card data, and the move taken.
- `scripts/check_logdecisions.py` runs it over Zach's 24 saved games. Every bridge decision is saved there with its
  board, its moves and the choice, so they are a complete answer key.
- `python/optcg_ai/ranked_examples.py` turns decisions into examples (`build_view`, `offered`, `encode`) and writes one
  file per day.

**Spec:** approved in chat: "Yes, start step 2" (2026-11-16), on the 3-step outline. Also Zach, 2026-11-16: "any games
with OP18 we can ignore as that isn't out yet".

## Global constraints

- Hidden information: a seat never sees the other hand (except cards it saw revealed), any deck order, or any
  face-down life, its own included.
- Read-only: the sim folders and the ranked store. New files go in `data/replays/examples/` only.
- No training runs. Step 3 needs Zach's go.

## Design notes (facts found)

- **Decklists:** the setup shuffle lines name every card of both decks (`RZ1|seq|owner|card|0|os|0|ds|...`). A median of
  50 of 50 cards are named per deck by game end, and at least 47. A seat's decklist is every non-DON card its owner has
  in the log, leader aside. The AI's own games also give it both decklists as counts (`infofilter.py`).
- **Result:** `RZ1|END|seq|winner|reason|hash`, where winner is the seat number. It matches all 378 games: in the 220
  concedes the conceder lost, and in the 158 played-out games the winner had more life, or both were on 0.
- **Visibility flags** (`ReplaySync_ComputeVisibility`): in hand and life, the owner's flag is always 1 and the other
  flag is `bFaceUp || bForcedFaceUp`. The recording client shows its own hand face up, so its hand cards are flagged
  as seen by both players. So the reveal tracker never trusts the flags (`RevealTracker(trust_visibility_flags=False)`,
  as for his games).
- **Decision boards in his saved games:** each move's `log` holds the lines its previous decision caused. Some examples:
  - A play logs its DON rests, then `Log.Deploy`, then the card moving.
  - Choosing an attacker logs its rest. The target pick then logs `DEFENDER|redirect` or `COMBAT`, then `Log.Attack`.
  - A counter logs `Log.Counter` / `Log.UseCounter`, then the card moving.
  - A DON drag logs `Log.AttachDonMulti` (card, count, total), then one move per DON.
- **The bridge's moves** (`bridge/ActionEnumerator.cs`):
  - Main phase: per card (hand, leader, characters, stage) its Deploy, abilities and Attack. Then one attach per leader
    or character while any DON is active. Then end turn.
  - Target pick: the reachable leader and characters.
  - Block: NoBlocker plus each character that can block.
  - Counter: ResolveAttack plus each hand card with a counter, or a [Counter] Event it can pay for.

## Decision kinds

| kind | phase (no effect resolving) | moves |
|---|---|---|
| main | PlayerTurn_Action, actor = turn player | deploy, ability, attack, attach (one per DON), end_turn |
| target | Attack_SelectingTarget | click per reachable target |
| block | Attack_WaitOnBlocker | NoBlocker + click per able blocker |
| counter | Attack_WaitOnCounters | ResolveAttack + click per counter card; one decision per counter used |
| mulligan | Start_WaitOnMulliganChoice | StartingHand_Keep / StartingHand_Mulligan |
| trigger | Life_ActivateTrigger | NoTrigger / Trigger |

Left out: effect choices (targets, searches, put-backs; about 1,100 of his 3,562 decisions) and deploy swaps.

## Rulings made while planning

- **Seats:** examples only for Rocks (OP17-039) and Buggy (OP09-042) seats. Other leaders have no network.
- **OP18:** a game with any OP18 card is skipped, by Zach's word.
- **A decision whose taken move isn't among the rebuilt moves** keeps its board and result with no move label
  (`label None`), and is counted. So value targets keep every board, and move labels are only ever exact.
- **Life face up:** an example shows a life card face up only if the log flipped that card up
  (`Log.FlipLifeUp`/`Log.FlipLife`/`Log.FlipBotLifeUp`, matched by id) after it entered life.
  - Why: the sim can log a face-down life card as face up (step 1's deferred minor).
  - Cost if wrong: a few face-up life cards are shown as hidden, which is the safe side.
- **Storage:** one `torch.save` file per day, `data/replays/examples/<day>.pt`: a list of dicts `{enc, label, result,
  leader, opp_leader, kind, game, turn}`. `tok_static` is dropped and rebuilt from `tok_card` on load.

## Tasks

### Task 1: The check (`scripts/check_logdecisions.py`)

- Feeds each of his games' logs, in order, through `find_decisions`. Each saved decision of a kind above (no effect
  resolving) is matched to the decision found at the same point of the log, for the same seat.
- Uids differ: his saved uids are the sim's deck ids, and the reader's are instance numbers. So moves and boards are
  compared by card (owner, zone, position), using `compare()` from `check_logboard.py` for boards.
- Prints, per kind:
  - how many decisions were saved;
  - how many were found at the same point;
  - how many have the board exact, the moves exact (as multisets) and the taken move exact;
  - found decisions with no saved one (extra).
  - It also prints the first few differences of each kind.
- Ruling, as in step 1: the check is built first, so every rule below is read off his games. Every rule still gets its
  test first.

### Task 2: Battle, mulligan and trigger decisions (`python/optcg_ai/logdecisions.py`, `python/tests/test_logdecisions.py`)

- Produces:
  - `Decision(seat: int, kind: str, state: dict, actions: list[dict] | None, chosen: int | None, pos: int)`. `pos`:
    `lines[:pos]` were applied to the board.
  - `find_decisions(lines: list[str], defs: dict[str, dict]) -> list[Decision]`.
- The state is `LogBoard.state()` with phase, actor, attacker, defender and counter_amount set for the decision.
- Tests, one per rule, on synthetic lines:
  - A target pick is found between the attacker's rest and `Log.Attack`, and its moves are the opponent's leader plus
    rested characters. The taken move comes from `DEFENDER|redirect` / `COMBAT`.
  - A block is offered only with an active Blocker. `Log.Blocker` picks it; with no block line it's NoBlocker.
  - Each counter used is a decision, then ResolveAttack. counter_amount adds up.
  - Mulligan at setup: Keep, or Mulligan when `Log.Mulligan` follows.
  - Trigger: Trigger when `Log.UseTrigger` follows, else NoTrigger.
  - Two copies of the chosen card (by name only) make the label None, never a guess.

### Task 3: Main-phase decisions (same files)

- Rebuilt moves, in the bridge's order:
  - deploy: a hand Character or Stage costing at most the active DON, unless Characters are locked this turn.
  - ability: rules read off his games and card data, checked by Task 1's table.
  - attack: an active leader or character, not summoning sick, with a reachable target, and not on either player's
    first turn.
  - attach: one per leader or character while any DON is active.
  - end_turn.
- Taken moves:
  - `Log.Deploy` → deploy.
  - `Log.AttachDonMulti` count N → N one-DON decisions, each board one DON further on, as `dondrags.py` does for his.
  - The attacker's rest before `Log.Attack` → attack.
  - `Log.EndTurn` → end_turn.
  - An effect line whose source is the turn player's card with nothing else to explain it → that card's ability.
- Tests, one per rule.

### Task 4: Examples (`python/optcg_ai/ranked_examples.py`, `python/tests/test_ranked_examples.py`)

- Produces:
  - `game_decks(lines, defs) -> dict[int, Deck]`
  - `unreleased(lines) -> bool` (any OP18 card)
  - `game_examples(game: dict, defs, db) -> list[dict]`
  - `build(store, out_dir, defs, db) -> dict` (counts)
  - CLI: `uv run python -m optcg_ai.ranked_examples build [--store] [--out]`.
- Each example:
  - the decision's seat view, from `build_view(state, seat, tracker, decks)`, with the tracker fed `lines[:pos]`;
  - then `offered(state, actions, cuts_for(decks))`, with the label mapped through it;
  - then `encode`, and result ±1 from the END line.
- Tests (hidden information first):
  - The other hand never shows a card that wasn't revealed.
  - A drawn card stays hidden even when its flags say both players see it.
  - Face-down life is never shown, and a life card flagged face up with no flip line stays hidden.
  - Deck order never shows.
  - Decklists come from the setup lines.
  - An OP18 game gives no examples.
  - Other leaders' seats give no examples.
  - The result is +1 for the winner's seat.

### Task 5: Build them all

- Run the CLI over the store and report:
  - examples per leader and kind, and labelled vs not;
  - games skipped, and why;
  - file sizes;
  - an audit over every example: no hidden card in any view.

## Review Focus

- Two copies of one card on the field or in hand, when the log names the choice by id.
- [Counter] Events that open effect choices, and counters added by effects (counter_amount vs defender power).
- [Rush: Character] attackers, `Log.DisableAttack`, and first-turn attack rules.
- Rocks or Buggy decks in ranked games with ability cards his games never showed: their decisions must lose the label,
  never get a wrong one.
- The recording client's own seat: its hand flags say both players see it.
