# Ledger — plan: docs/superpowers/plans/2026-11-15-log-board-reader.md

No git (Zach's rule): no commits, so there are no commit ranges below.

- Task 1: Ruling: Task 3's check was built before Task 2's rules.
  - Why: the turn, sickness and silence rules are read off the sim's saved states instead of guessed. Every rule
    still got its test first.
  - Cost if wrong: none; the order only.
- Task 1: complete. `uv run pytest tests/test_logboard.py` → 11 pass.
- Task 3 (first run), finding: seat 2's deck was one card too big.
  - Cause: a revealed deck card is written in place (deck slot 37 to deck slot 37), and the reader added it instead
    of putting it where its unseen card was.
  - Fixed. `test_a_deck_card_named_in_place_takes_the_place_of_its_unseen_card` failed, then passed.
- Task 2: complete. Rules found in his saved states, each test-first:
  - **Turns:** the first player is whoever draws the first `Log.DrawDon`. Turns count rounds:
    `1 + EndTurns // 2`. Before that it's turn 0, with seat 1 shown.
  - **Sick:** set on entering the characters zone, cleared when the owner's turn begins. Rush needed no exception.
  - **Silenced:** `Log.SilenceCard` / `SilenceCardToEnd` sets it on the named card, searching the other player's
    field first. `Log.RestoreSilence` or a zone change clears it. No turn-end expiry was needed.
  - **OP17-118 counter:** 2000 in hand when you have at least one Character and none has a Counter, else 0.
- Task 2: Ruling: the OP17-118 conditional counter is written in as a one-card rule. Other decks' conditional
  counters show their printed value.
  - Why: it's a Rocks card, and the sim's 2000 shows on 1,124 hand cards.
  - Cost if wrong: other decks' conditional counters (in ranked games) read low.
- Task 3: Ruling: silence on one of two identical copies goes to the first unsilenced copy, and is counted in
  `LogBoard.ambiguous`.
  - Why: the SEM line names the card only by name and id.
  - Cost if wrong: 35 of 26,223 field cards (one game) carry the flag on the wrong copy.
- Task 3 (ranked games), findings, both fixed test-first:
  - In ranked logs seat 2's deck is loaded after its first count line, so the first shuffle line waits for the count.
  - A leader with a 6-card DON deck drops 4 DON at setup with no lines.
- Task 3: complete.
  - His 24 games, 3,562 decisions: every field exact except those 35 silence flags; 0 reader problems.
  - Ranked games: 378, with 0 reader problems; 9,790 of 9,790 per-turn snapshots (hand, board, trash, life) match.
  - OP18 cards (15 ids) are missing from the card data. They appear in one ranked game (OP18 vs OP18), with no Rocks
    or Buggy.
  - Tests: `tests/test_logboard.py` → 20 pass.
- Final review: a fresh reviewer (Opus) read the reader against the sim's ReplaySync code and probed the real logs.
- Final: fixed Critical: seat 2's leader had no id until its first state line.
  - In ranked logs the leader line comes before its PLY line, which hit 371 of 378 games.
  - The PLY line now names it. `test_seat_two_s_leader_is_named_by_its_player_line` failed, then passed.
  - Ranked check "leader named": 9,790 of 9,790.
- Final: fixed Important: `Log.GrantRush` / `Log.GainRush` now clear sickness, and `Log.AnotherTurn` untaps the same
  player.
  - Tests `test_a_granted_or_gained_rush_ends_summoning_sickness` and
    `test_an_extra_turn_keeps_the_same_player_and_ends_their_characters_sickness` failed, then passed.
  - Ranked check "attacker not sick" (leader attacks by characters without printed Rush): 1,663 of 1,663.
  - Printed Rush and [Rush: Character] cards stay marked sick, as in the sim's own saved boards (Shiki attacks sick
    15 times there).
- Final: the check is stricter. Ranked games now check leader ids and attacker sickness; before, only hand, board,
  trash and life were compared.
- Final: minor (deferred): a setup shuffle line into a deck not loaded yet puts that card one slot off (6 of 756).
  The encoder doesn't read deck order.
- Final: minor (deferred): other conditional counters (OP16-118 `CharactersWithPowerHas2KCounter`,
  `ValidTargetsHaveXCounter`) show their printed value.
- Final: minor (deferred), for step 2's hidden-card review: a face-down life card can be logged face up
  (`SendDeployCardToLife_Internal`, non-forced `RevealTopLife`). 0 cases in 402 games, but it would show that life
  card to the opponent.
- Final: minor (deferred): 99 of 493 ranked silences name a card with two or more unsilenced copies on the field;
  the reader picks the first.
- Final: minor (deferred): a log with no `Log.DrawDon` would stay on turn 0 without a problem. All 378 have one.
- Final: the plan note on power and cost changes was corrected. They cover the leader and characters only.
- Final suite: `tests/test_logboard.py` → 23 pass. The whole Python suite → 763 pass (sim tests deselected).
