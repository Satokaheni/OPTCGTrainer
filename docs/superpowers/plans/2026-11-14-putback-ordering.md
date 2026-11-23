# Put-back ordering on the sim: Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: superpowers:executing-plans (inline, Zach's usual choice). No git: the
> project has no repo (Zach's rule), so there are no commit steps.

**Goal:** Zach's put-back orders become decisions Buggy and the you bot copy; the AI chooses its own put-back order;
the AI's inputs list the cards each side's deck is known to hold and how deep they are.

**Architecture:** A deck tracker in Python replays every structured `RZ1|` move line (they track deck counts exactly:
7,076 of 7,076 decisions in his games), keeping each deck as a list of slots, known or not. Identities come only from
what that seat saw. The encoder gets two zones and three columns (inputs version 3), and old networks are widened with
zero weights. The bridge lists one "click" per unplaced card at the put-back step for AI seats and executes it as
"place this card next"; his own drags are rebuilt from the log afterwards.

**Spec:** approved in chat on 2026-11-14 ("Yes, all three"). This plan's design notes record it.

## Design notes (facts found, decisions made)

- **Sim (1.45a):**
  - The looked-at cards are `lgo_TopDeck`. A drag runs `SwapTopDeckCard`, which swaps two entries.
  - `V3FinalizeTopDeck` places `lgo_TopDeck[0]` so it is reached first.
    - To the bottom, it moves `[0]` first with `Insert(0)`.
    - To the top, it moves the last entry first with `Add`.
  - The deck list's index 0 is the bottom, and its last index is the top.
- **Streusen OP17-050 is a Rocks card.** It looks at 2, makes a V3Choice (0 = bottom, 1 = top), then Finalizes and
  draws 1. Mr.3 OP09-056 and Cross Guild OP09-057 are Buggy cards that go to the bottom only.
- **`RZ1|seq|owner|card|oz|os|dz|ds|...` lines.**
  - The fields are origin zone and slot, then destination zone and slot. Zone 0 is the deck.
  - Removing a card at `os` comes first. Inserting it at `ds` comes after that removal.
  - Owner 1 is `[You]`, the human seat. Owner 2 is the other seat.
  - These lines are omniscient: they name every card. An identity can be taken from one only when the seat that
    gains the knowledge saw the card.
- **Shuffles:** setup emits the shuffle as deck-to-deck moves to middle slots. Neither deck has a shuffle effect.
  - Rule: any deck-to-deck move outside a put-back clears that deck's knowledge.
- **A put-back's deck-to-deck moves:**
  - They follow the owner's `Log.TopDeckToBottom` or `Log.TopDeckToTop` structured line. That line is
    `RZ1|SEM|n|owner|<base64>`.
  - The owner looked at those cards, so it knows them. The other seat does not.
- **Public moves into a deck:** a card moving into a deck from a face-up zone (characters 2, stage 7, leader 8,
  trash 6) is known to both seats. Gloriosa, Buggy OP09-051 and Gravity Blade put Characters at the bottom of the
  owner's deck.
- **His order is already in his saved games.** The moves after his Finalize give it, so his 24 past games get it too.
  - For the bottom, the order of the moves is the order he set.
  - For the top, it is that order reversed.
- **AI pick action:**
  - At an arrange step (`V3ArrangingTopDeck`), for an AI seat, the bridge lists `[FinalizeTopDeck button] +
    [click c for each unplaced card in lgo_TopDeck order]`.
  - Once fewer than 2 cards are unplaced, it lists Finalize alone.
  - Executing "click c" moves c to index `placed`, keeps the rest in order, then calls `RefreshTopDeckPositions`.
  - The state gains `"placed": k` and `"to_top": bool` at arrange steps.
  - The human seat keeps today's Finalize-only list. His drags come back from the log.
- **Inputs version 3:**
  - New zones `MY_DECK_KNOWN` and `OPP_DECK_KNOWN`.
  - New columns: 12 for place order among SHOWN cards (`(i+1)/4` for the first `placed`), 13 for depth from the top
    (`/50`, deck-known tokens), and 14 for `to_top` (SHOWN cards at an arrange step).
  - A version 2 network reads columns 0–11 and masks the new zones out. League and hunter checkpoints keep working.
- **Widening a version 2 checkpoint:**
  - Copy every weight. Give `feat_proj.weight` new zero columns and `zone_emb` new zero rows.
  - Pad the Adam moments of those two tensors with zeros.
  - Rocks and Buggy outputs are identical on any input without the new tokens or columns. That's a test.

## Tasks

### Task 1: Deck tracker (`python/optcg_ai/decks_known.py`, `tests/test_decks_known.py`)

- Produces:
  - `class DeckTracker`, with `feed(lines: list[str]) -> None`;
  - `known(owner_seat: int, viewer_seat: int) -> list[tuple[str, int]]`, giving the (card id, depth from the top)
    of each slot of `owner_seat`'s deck that `viewer_seat` knows;
  - `deck_count(owner_seat) -> int`;
  - the constructor `DeckTracker(human_seat: int, deck_counts: tuple[int, int])`, which maps owner 1 to
    `human_seat`.
- Tests:
  - A bottom put-back of 3 is known to the owner at depths c-3..c-1 in the order moved, and unknown to the other seat.
  - A top put-back's last-moved card is at depth 0.
  - Draws from the top lower the depths of top-known cards (depth 0 drawn means forgotten). Bottom-known depths fall
    as the count falls.
  - A Character sent to the bottom of its owner's deck is known to both seats.
  - A deck-to-deck move outside a put-back (a shuffle) clears the knowledge.
  - Leak guard: the opponent's put-back identities never appear for the viewer.
- Real-data check (scratchpad):
  - The tracker's deck counts equal every saved state's.
  - Every known card the tracker says is at depth 0 when a draw happens is the card drawn.

### Task 2: View and encoder, version 3 (`infofilter.py`, `encode.py`, `tests/test_encode.py`)

- `build_view(..., decks_known: list[tuple[str, int]] | None = None, opp_decks_known=...)` puts the tokens into the
  view.
- `encode` emits the `MY_DECK_KNOWN`/`OPP_DECK_KNOWN` tokens and columns 12–14.
- `F_TOK_V2 = 12`, `F_TOK = 15`, `ZONES` += the two zones.
- Callers that build views (selfplay agents, imitation, play) feed the tracker from the same logs as `RevealTracker`.
- Test: the existing hidden-information scramble tests still pass with the deck tokens on.

### Task 3: Model version 3 and widening (`model.py`, `scripts/widen_v3.py`, `tests/test_model.py`)

- `PolicyValueNet(inputs=3)`.
- For `inputs < 3`: slice columns `:F_TOK_V2` and pad-mask zone ids at or above 16.
- `widen_to_v3(blob: dict) -> dict` widens a checkpoint, including its optimizer.
- Tests:
  - A widened net gives the same logits and value as the original on fixture decisions.
  - A version 2 net runs on version 3 encodings.
  - The widened checkpoint loads and resumes in the trainer.

### Task 4: His put-backs rebuilt (`python/optcg_ai/putbacks.py`, wired next to `with_drags` in `imitation_examples`)

- Covers each of his Finalize decisions followed by its deck-to-deck moves.
- Produces his order F. For k = 0, while the rest of the cards are not already in his order: a pick decision
  (shown = F[:k] + the rest in their original order, `placed = k`, `to_top`; actions = Finalize + clicks; chosen =
  click F[k]). Then his Finalize at the last k.
- Tests on a synthetic Mr.3 and a synthetic Streusen-to-top.
- Real-data count: how many of his put-backs, and how many picks.

### Task 5: Bridge picks (`Engine.cs`, `ActionEnumerator.cs`, `ActionExecutor.cs`, `StateWriter.cs`)

- New reflection handles:
  - `V3ArrangingTopDeck` (method);
  - `bTopDeckingToTop` (field);
  - `RefreshTopDeckPositions(bool)` (method).
  - Each also goes in `Required`.
- The placed count lives in the bridge. It resets whenever the arrange step starts (a new `aca` step or a new
  `lgo_TopDeck` set).
- Build with the bridge's usual build. Install through `scripts/make_sim_copy.sh` only once the simulator is free.

### Task 6: Sim test (after training; `tests/sim/test_putback_order.py`)

- AI-vs-AI games with seeded Rocks vs Buggy until put-backs happen.
- For each AI put-back: the deck-to-deck moves after it match the order its clicks set.
- The whole sim suite and Python suite pass.

### Task 7: Next run

- Widen rocks_v3's latest and @500 checkpoints, then resume. This needs Zach's go to train.
- Report what changed.

## Review Focus

- The Streusen top put-back followed by draw 1: the drawn card leaves the deck known list.
- His Gravity Blade (owner orders 2 at the bottom): known to both, order known to him.
- A hand card the AI saw put on the bottom by its own effect: known to it.
- Mulligan or setup shuffle mid-game (none expected): it must clear, never read.
- A version 2 hunter or league net facing version 3 encodings: no crash and no change.

## Rulings made while building (2026-11-14)

- **Deck knowledge goes on the pool tokens. No new zones.**
  - Each `MY_POOL`/`OPP_POOL` card gets three columns:
    - 14: the copies its deck is known to hold, /4;
    - 15: how near the top the nearest copy is (1 − depth/50);
    - 16: how near the top the farthest copy is.
  - Why: no new tokens and no zone-embedding change, so a widened network gives exactly the same outputs until
    training moves the zero weights. New tokens would have changed attention from the first move.
  - Cost if wrong: two copies at different depths show only as nearest and farthest.
- **Column layout:**
  - `F_TOK = 17`: columns 12–13 are the put-back place and `to_top`, columns 14–16 the deck knowledge.
  - Version 2 networks read columns 0–11 (`feat_cols`).
- **`text_net` now builds version 3 by default.**
  - Old snapshots go into version 3 networks through `fit_state`, which widens on load. That covers both warm start
    and restore.
  - `python -m optcg_ai.widen --run X` widens the `@latest` resume files and keeps `@latest.v2.pt` copies.
- **The deck tracker lives inside `RevealTracker`** (`.decks`). `build_view` syncs it to each board, so every
  existing caller gets the deck knowledge.
- **Real-data checks on his 24 games:**
  - deck tracker: 23,487 known slots all match the saved deck, with 0 count disagreements;
  - DON rebuild: 213/214 exact;
  - put-backs: all 62 rebuilt. He reordered 28 of them, which gives 45 pick decisions.
- **Sim checks after training, 16:45–17:15:**
  - `test_putback_order` failed against the old bridge (0 picks), as expected.
  - After `make_sim_copy.sh` it passed: 82 picks, 66 Finalizes, 2 of them to the top. The deck order matched every
    time.
  - Sim suite: 34 pass, 2 skipped.
- **Fixture archive regenerated:** `tests/fixtures/encode_v1_feat.npz`.
  - The sim suite re-records the decision fixtures. The AI's new put-back picks change the recorded games after
    fixture 039.
  - Fixtures 000–039 come from games that play out the same, and their first 8 columns were identical to the old
    archive (40/40). So the archive was rebuilt for the new fixture set, and the old one is in the scratchpad.
  - Python suite: 732 pass.
