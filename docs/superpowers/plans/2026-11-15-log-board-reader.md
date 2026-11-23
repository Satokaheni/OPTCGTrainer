# Log board reader: Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: superpowers:executing-plans (inline, Zach's usual choice). No git: the
> project has no repo (Zach's rule), so there are no commit steps.

**Goal:** Rebuild the board, in the bridge's state format, at any point of an OPTCGSim replay log from its `RZ1|` lines
alone, and prove it exact against Zach's 24 saved games. This is step 1 of training on the ranked replays
(`data/replays/ranked`). Step 2 turns rebuilt boards into training examples. Step 3 adds them to training.

**Architecture:** `python/optcg_ai/logboard.py` holds a `LogBoard` that is fed lines one at a time and keeps every
card by the log's own instance number, in ordered zones per seat. `state()` returns the board as the bridge writes it,
so `build_view` and `encode` take it unchanged. A check script replays each of his saved games line by line and
compares the rebuilt board with the sim's saved state at every decision.

**Spec:** approved in chat on 2026-11-15 ("Yes, start it", on: build the reader, check it against his 24 saved games;
the replays' decisions and how much to copy come after). This plan's design notes record what was found.

## Design notes (facts found in the sim's code, 1.45a `GameplayLogicScript.ReplaySync_*`)

- **Move line:** `RZ1|seq|owner|card|oz|os|dz|ds|vp|ve|rested|powDelta|costDelta|instance`.
  - Zones: 0 deck, 1 hand, 2 characters, 3 life, 4 DON deck, 5 DON area, 6 trash, 7 stage, 8 leader, 9 DON attached.
  - Zone 9's slot is `parent*100 + i`. Parent 99 is the leader; otherwise it's the character's index at that moment.
  - `vp`/`ve`: whether seat 1 / seat 2 can see the card (hand and life: face up or the owner; deck: neither).
  - `powDelta`/`costDelta`: the card's current power (attached DON left out) and cost, minus the printed values. They
    are set only for the leader and characters (`ComputePowerCostDelta`); 0 elsewhere, stage included.
  - `instance`: the sim's own number for that physical card, fixed for the whole game.
  - A line whose origin and destination are the same zone and slot is a field update (rested, power or cost changed).
- **The sim flushes the field before every `SEM`, `DEFENDER` and `END` line:** any field card whose rested flag,
  power change or cost change differs from its last line gets a field-update line first. So the board is exact at
  every recorded action.
- **`RZ1|CHK|seq|owner|deck|hand|characters|life|don deck|don area|trash|stage|leader|attached DON`** follows every
  move line: the owner's zone counts after it. The reader checks itself against each one.
- **The bridge's card fields** (`StateWriter.Card`):
  - `power`: on the field, the printed power plus effects, plus 1000 per attached DON on its owner's turn only.
    Elsewhere it's the printed power. Cost works the same way, with no DON.
  - `uid` is the sim's `deckUniqueID`, which the log doesn't carry.
  - Hand cards also carry `counter`: what using the card as a counter adds now.
  - `sick`, `silenced` and `face_up` come from the card's flags.
- **The encoder reads:** `turn`, `turn_player`, `actor`, `phase`, `counter_amount`, `effect`, `attacker`, `defender`,
  `shown`, `action_choices`, `placed`/`to_top`, and per player leader, characters, stage, hand, life, trash, deck,
  `don_deck`, `don_active`, `don_rested`. Per card it reads `uid`, `id`, `power`, `cost`, `rested`, `face_up`, `don`,
  `sick`, `silenced`, plus a hand card's `counter`.
- **His saved games:** each move's `log` holds the lines written since the previous decision, and `state` is the board
  at that decision. Over his 24 games the logs run from seq 1 to the end with no gaps.

## Rulings made while planning

- **`uid` is the log's instance number, negative for seat 2's cards** (the bridge's seat 2 uids are negative too).
  - Why: the encoder only uses uids to match cards inside one state.
  - The check compares cards by zone and position, never by uid.
- **A hand card's `counter` is its printed counter.** The bridge computes it with conditions, and the check counts
  every difference.
- **Decision fields stay neutral** (`phase` None, `actor` = turn player, no attacker, defender or effect). Step 2 fills
  them for each decision it builds.

## Tasks

### Task 1: Zones, moves and field values (`python/optcg_ai/logboard.py`, `python/tests/test_logboard.py`)

- Produces `LogBoard(db_defs: dict[str, dict])` (card id → cardDefinition, as in `data/cards_dump.jsonl`), with
  `feed(line: str) -> None`, `state() -> dict` and `problems: list[str]` (CHK disagreements and lines it couldn't
  place).
- Each move is applied in two parts. First the instance comes out of its origin zone, at `os` when it's there.
  Then it goes into the destination at `ds`. A field update rewrites rested, power change and cost change in place.
- Tests:
  - A move keeps the zone order (removal first, then insertion).
  - A field update changes rested, power and cost.
  - A field card's power counts attached DON on its owner's turn only.
  - DON attached to the leader, and to the second character, is counted on that card.
  - A character leaving the field drops its DON count.
  - A CHK line that disagrees with the zone counts is recorded in `problems`.
  - A card first seen without an id gets it when a later line names it.
  - Hand, deck, trash and life cards show printed power and cost.

### Task 2: Turn, summoning sickness, silence, face up (`logboard.py`, same tests)

- `turn` and `turn_player` follow `Log.EndTurn` and the first player (`Msg.ChoseFirst` / `Msg.ChoseSecond`), and are
  checked against his saved states.
- `sick`: a character that entered the field on its owner's turn stays sick until that player's next turn. The check
  shows whether Rush needs an exception.
- `silenced`: `Log.SilenceCard` (target in s2) sets it, `Log.RestoreSilence` (s1) clears it. Cards are matched by id
  on the field. If two copies make that ambiguous, it goes in `problems`.
- `face_up`: in hand and life, from the viewer flag of the seat that doesn't own the card. On the field, always face
  up. In the deck, always face down.
- Tests: one per rule, on synthetic lines.

### Task 3: The check (`scripts/check_logboard.py`, results in the scratchpad)

- His 24 games: feed each move's lines, then compare the rebuilt board with the saved state at every decision.
  - It prints a table: per field, matches out of decisions.
  - Fields: each zone's card ids in order; per card power, cost, rested, face_up, don, sick, silenced; hand counters;
    DON counts; turn and turn_player.
  - It also prints the first few differences of each kind.
- The 378 ranked games: each one must rebuild with no `problems`, and every per-turn snapshot must match the rebuilt
  zones. The snapshots are `[Pn] Hand: [...]`, `Board: [...]`, `Trash: [...]` and `Life: n`.
- Expected:
  - Zone contents and order are exact at every decision.
  - Every other field is exact, or each remaining difference is named with its cause.
  - Each fix starts with a failing test.

## Review Focus

- DON moving between characters, or back to the DON area when a character is K.O.'d (zone 9 parent slots shift as
  characters leave).
- Cards that change zone without a move line, if any (the CHK self-check catches them).
- Effects that change power on the other player's turn (`[Opponent's Turn]`), at the turn boundary.
- Mulligan: the whole hand goes back into the deck, and the reshuffle shows up as deck-to-deck lines.
- Seat 2's instance numbers and empty card ids early in a ranked log (a `PLY` line with an empty leader).
