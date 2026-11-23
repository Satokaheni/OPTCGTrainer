# Ledger — plan: docs/superpowers/plans/2026-11-16-ranked-examples.md

No git (Zach's rule): no commits, so there are no commit ranges below.

- Pre-flight:
  - Task 1 (the check) consumes Task 2's and Task 3's `find_decisions` and `Decision` fields.
  - Task 4 consumes `Decision.pos` (to feed the tracker), `state`, `actions` and `chosen`.
  - No conflicts.
- Task 1: Ruling: the check is built before Tasks 2 and 3, as in step 1, so the rules are read off his games.
  - Cost if wrong: none; the order only.
- Task 1: complete. `scripts/check_logdecisions.py` matches each saved decision to the one found at the same point of
  the log (same count of RZ1 lines), seat and kind. It compares the board (`compare()`), phase, counter amount,
  attacker, defender, the moves as multisets with uids mapped by place, and the move taken.
  - Saved decisions that were the record's last (their lines were never saved) are counted as "ends".
  - Extras are split by whose they are and whether they had one move. The bridge never asks the AI a one-move decision.
- Task 2: rules found in his games, each test-first:
  - **Counters:** each counter is logged when it is used (`Log.Counter` / `Log.UseCounter`, then the card leaving the
    hand). So each is a decision on the board before its line, with the amount the earlier ones added. ResolveAttack
    comes before `Log.CombatResult`. An event counter adds power to the defender (`Log.CombatBuff`), not to the amount.
  - **Blocks:** at the `DEFENDER|block` line, or NoBlocker at the first counter or result line. A field update of
    another defending card before it is not a block.
  - **Targets:** a rested "opponent can only attack this name" Character (Captain John) makes it the only target. A
    sick attacker without Rush ([Rush: Character]) can't target the leader. Can Attack Active reaches active Characters.
  - **Always-on effects** (Blocker, Rush, Can Attack Active, only-attack-me) are read from the card data with their
    conditions:
    - read: DON attached, your/opponent's turn, rested, leader type, ally base costs, attached DON in total;
    - any other condition leaves the moves unknown (`actions None`), never a guess;
    - Cabaji (ST25-002) gains Blocker only with 2 cost-5 Characters, which explained 5 extra blocks.
  - Mulligan: read where the seat's life goes down (keep) or its hand goes back (mulligan).
  - Trigger: after a [Trigger] life card reaches the hand, with the field updates right after it. Trigger if
    `Log.UseTrigger` follows.
- Task 2: complete. `tests/test_logdecisions.py` → 16 pass. The check on his 24 games:

  | kind | saved | ends | found | board | moves | taken | extras |
  |---|---|---|---|---|---|---|---|
  | target | 402 | 6 | 396 | 392 | 394 | 394 | 118 AI one-move |
  | block | 83 | 0 | 83 | 83 | 83 | 83 | 0 |
  | counter | 598 | 14 | 584 | 578 | 584 | 584 | 164 AI one-move |
  | mulligan | 48 | 0 | 48 | 48 | 48 | 48 | 0 |
  | trigger | 10 | 0 | 10 | 10 | 10 | 10 | 0 |

  Named differences:
  - Boards: 10 silence flags, from the two-copies case of step 1.
  - Targets: 2 sets of moves, from that same case (Captain John's silence was put on the other copy).
- Task 3: rules found in his games, each test-first. Four rules were written before their tests; each test was then
  shown to fail with its rule taken out, and to pass with it back in.
  - **Main phase:** it opens at each turn's start, even with no DON left to draw, and closes at Log.EndTurn.
  - **Where each move is read:**
    - a play: at the first DON it rests, before the swapped-out Character's `Log.TrashCard` when the field is full;
    - each DON of a drag: one decision per DON, the first at `Log.AttachDonMulti`;
    - an attack: at the attacker's rest;
    - end turn: before its end-of-turn lines (restores, the `[Pn] Hand:` printouts, buffs running out);
    - an ability: at its first line. That is the effect line naming the turn player's card that has a main-phase
      ability, after any draws, trashes or returned DON it logs first. An Event played for nothing is read at its move
      to the trash.
  - **What an effect line doesn't start:**
    - the effects of the move under way: the played card's [On Play] (only when it has one), the attacker's until
      the battle result;
    - lines that name the card they move (`Log.DrawFromTrash`, `Log.TrashCard`);
    - the turn's own draw, logged after its line.
  - A rest-DON line is always a new use. So is the ability starting over from another copy that can use it.
  - **Which copy used it:** with two copies, the one that rests or is trashed in the lines that follow. If neither
    shows, there is no label.
  - **Moves offered (the bridge's MainPhase):**
    - plays: Characters and Stages at their cost to play, which includes Borsalino's −3 after an effect trashed from
      the hand that turn. No Characters after the lock line.
    - abilities: Events' [Main] and field cards' [Activate: Main], checked for once per turn, active, available DON,
      DON cost, hand size, and the passive conditions above;
    - attacks: from turn 2, active, not sick unless it has Rush, not kept from attacking (`Log.DisableAttack` until
      `Log.RestoreAttack`), not "cannot attack" (P-084 Buggy itself, and its field rule against cost 3 to 4), with a
      reachable target;
    - attaches while any DON is active; end turn.
- Task 3: complete. `tests/test_logdecisions.py` → 42 pass. The check on his 24 games, main kind:

  | kind | saved | ends | found | board | moves | taken | extras |
  |---|---|---|---|---|---|---|---|
  | main | 1340 | 6 | 1329 | 1323 | 1329 | 1326 | 58 AI one-move, 175 his DON drags, 1 end turn |

  Named differences:
  - 4 not found and 3 taken wrong: each is a saved ability he chose and then cancelled before his real move. The log
    shows only the real move.
  - 1 end turn not found: a field update was logged before the end-of-turn lines. Starting the end-turn read at field
    updates was tried; it broke 8 others, so it was taken out.
  - 6 boards: the silence two-copies case.
  - The check's "ends" now counts a saved decision with no action line after it in the record (6 attacks whose target
    line was never saved).
- Task 3: ranked smoke run: 378 games, 0 crashes, 12 s. Across both seats:

  | kind | decisions | moves rebuilt | labelled | one move |
  |---|---|---|---|---|
  | main | 27,324 | 25,046 | 24,889 | 897 |
  | target | 9,600 | 9,560 | 9,557 | 3,574 |
  | counter | 14,029 | 14,029 | 14,013 | 861 |
  | block | 2,358 | 2,104 | 2,104 | 0 |
  | mulligan | 756 | 756 | 756 | 0 |
  | trigger | 303 | 303 | 303 | 0 |
- Task 4: `python/optcg_ai/ranked_examples.py`:
  - `game_decks`, `unreleased`, `winner`, `game_views`, `game_examples`, `audit_game`, `save_examples` /
    `load_examples`, `build`, `audit`, and a CLI with `build` and `audit`.
  - A value-only decision is encoded with no moves and label None.
  - Ruling: one reveal tracker per game serves both seats, fed the log in order up to each decision. Its
    known-in-hand and deck knowledge are per seat already.
  - Ruling: the scramble audit replaces the other hand's unrevealed cards, every deck card and every face-down life
    card, then compares the encodings. It checks the board-to-view-to-encoding path; the reveal tracker's own rules
    are checked by the unit tests, which fail when the tracker trusts the visibility flags.
    - Cost if wrong: a tracker leak would pass the audit. So Task 5 spot-checks the revealed cards it reports.
  - Test fix: the made-up draws now name their cards, as ranked draws do. Before that, trusting the flags passed the
    hidden-hand test.
- Task 4: complete. `tests/test_ranked_examples.py` → 11 pass.
  - Turning the life guard off fails the face-down life test.
  - Trusting the visibility flags fails the hidden-hand and reveal tests.
- Task 5: complete. `uv run python -m optcg_ai.ranked_examples build` (25 s):
  - 32,313 examples from 377 games, in one file, `data/replays/examples/2026-11-15.pt` (244 MB).
  - 1 game skipped for OP18 cards.
  - Labelled, by leader:

    | leader | main | target | counter | block | mulligan | trigger |
    |---|---|---|---|---|---|---|
    | Rocks (OP17-039) | 10,158 / 10,191 | 3,929 / 3,932 | 5,733 / 5,756 | 814 / 814 | 292 / 292 | — |
    | Buggy (OP09-042) | 5,664 / 5,669 | 1,795 / 1,798 | 2,983 / 2,990 | 653 / 653 | 173 / 173 | 45 / 45 |

- Task 5: hidden-information audit: `uv run python -m optcg_ai.ranked_examples audit` → 32,313 examples, 0 changed
  when every hidden card is scrambled.
- Task 5: reveal tracker spot-check (`scratchpad/revealtrace.py`): every one of the 3,072 times it learned a card in a
  hand came from one of these:
  - a reveal line both players see: Xebec's "revealed:", or "Reveal and Draw" (2,771 + 27 + 2);
  - a public zone: the trash (172) or the field (97);
  - 3 reveals logged more than 12 lines before the draw (Ivankov's "revealed:", checked by hand).
- Task 5: minor (deferred): examples are stored as many small tensors, about 7.5 KB each, so 0.65 MB per game. Packing
  them would roughly halve that, and smaller number types would cut more. The build is 25 s, so the files can also
  be rebuilt rather than kept.
- Final review: a fresh reviewer (Opus) read the code against the sim's decompile and probed the ranked logs. Its probes
  are in `scratchpad/review2/`. It found no hidden-information leak:
  - its own probes agree: tracker attribution, flags never read, moves pointing only at the seat's own or public cards;
  - the scramble audit stays at 0 changed.
- Final: fixed Important: forced NoBlocker labelled as a choice (16 of 1,467 Rocks/Buggy blocks).
  - Now read: `Log.ActionGrantUnblockable` (this turn), the attacker's passive Unblockable, and `Log.DisableRest`
    ("cannot be rested" until its owner's next turn ends), which also stops that card attacking and blocking.
  - A name with several copies leaves the moves unknown.
  - Tests that failed, then passed:
    - `test_an_attacker_granted_unblockable_leaves_the_defender_no_block_to_choose`
    - `..._always_unblockable_attacker_...`
    - `test_a_character_that_cannot_be_rested_cannot_attack_or_block_until_its_owner_s_next_turn_ends`
  - Reviewer's probes after: 0 wrong blocks, and 0 decisions offering a move that rests a card that can't be rested.
- Final: fixed Important: an ability's first step with full targets required is offered only when those targets are
  there.
  - Read: N of your hand cards, other than the card itself. Any other target spec leaves the moves unknown.
  - Karai Bari had been offered with 0 or 1 other hand cards in 66 Buggy decisions.
  - Test that failed, then passed: `test_an_ability_whose_first_step_needs_n_hand_cards_is_offered_only_with_them`.
  - The leader fixture now has the real data's target spec.
- Final: fixed (re-graded Minor → Important, because boards were wrong): an unused trigger hid the next play's DON
  rests. A pending trigger now waits only through field updates.
  - Test that failed, then passed: `test_a_trigger_left_unused_does_not_hide_the_next_play_s_don`.
  - Probe after: 0 play boards with their DON already rested.
- Final: fixed (re-graded Minor → Important, a hidden-information path): `Log.AddCharacterToLife` is out of the face-up
  keys, as the plan's ruling said. A field Character sent to life keeps its face-up flag in the sim.
  - Test that failed, then passed: `test_a_character_added_to_life_is_not_trusted_face_up`.
- Final: Ruling: games with a deck card the log never names are left out (`decks_complete`). Test that failed, then
  passed: `test_a_game_with_a_deck_card_the_log_never_names_gives_no_examples`.
  - Why: the setup shuffle names only the cards it moves, so a never-named copy stayed in its deck all game. A
    decklist without it tells the AI which cards never come up, which is deck order, against Zach's rule.
  - Filling in typical cards was considered: it would still leave the real copy out whenever the guess is wrong.
  - Cost if wrong: 121 of 377 games and 9,202 examples dropped (32%). The build takes 25 s if Zach prefers another
    choice.
  - Zach, 2026-11-16: "Keep them out". The ruling stands, so no fill is built.
- Final: minor (deferred): `Log.DisableAttack` on a card with two or more copies marks the first one.
  - 52 cases; in 11 the marked copy later attacked, so those attack labels became None.
  - About 138 main decisions have a guessed attack set.
- Final: minor (deferred): `Log.EventCounter` (old-style counter events) labels the next hand move. The event has
  already left the hand by then. 12 cases, all for other leaders' seats: no example today.
- Final: Ruling (declined by the reviewer): `Log.ChangeDefender` leaves the old defender in later counter boards.
  - Why it stands: Rocks and Buggy are only ever the attacker there, so no example has such a board.
  - Cost if wrong: counter boards of a future deck facing Teach or Doflamingo.
- Final: Ruling (declined by the reviewer): a Trigger offered for a card with no legal target (Gravity Blade) is
  labelled as read.
  - Why it stands: the sim's offer rule isn't known.
  - Cost if wrong: a few of the 37 Buggy trigger labels are forced, not chosen.
- Final: Ruling (declined by the reviewer): granted Blocker, Rush: Character and Can Attack Active
  (`Log.GrantBlocker` / `GrantRushCharacters` / `GrantAttackActive`) aren't read.
  - Why it stands: they leave out a move the player didn't use, or the label becomes None; never a wrong label.
  - Cost if wrong: a few move lists short by one option.
- Final: Ruling (declined by the reviewer): a concede counts as a loss in the result.
  - Why it stands: the END line says who won.
  - Cost if wrong: value targets from early concedes are noisy. How to weight them is part of step 3, Zach's call.
- Final build: `data/replays/examples/2026-11-15.pt`, 23,111 examples (175 MB). Audit: 23,111 examples, 0 changed.

  | leader | main | target | counter | block | mulligan | trigger |
  |---|---|---|---|---|---|---|
  | Rocks | 7,015 / 7,028 | 2,711 / 2,713 | 3,971 / 3,988 | 584 / 585 | 195 / 195 | — |
  | Buggy | 4,331 / 4,338 | 1,372 / 1,373 | 2,233 / 2,240 | 487 / 487 | 127 / 127 | 37 / 37 |

  The check on his 24 games is unchanged after the fixes.
- Final suite: the whole Python suite → 823 pass (sim tests deselected). That is 763 + 47 decision tests + 13 example tests.

## Post-run fix: where the battle's last choices sit (2026-11-18)

- Found after the first ranked training run (rocks_v3 601-610) made Rocks waste counters: "countered but still took the
  hit" in 74 of 379 battles, against 3 of 396 at update 600.
- Cause: the sim writes the battle's resolution lines before `Log.CombatResult`: an update that drops a boost from a
  battle card (an event counter's +2000 written back to 0) and the defender leaving the field when it is knocked out.
  The choice to stop countering, and the choice not to block, were read at `Log.CombatResult`, after those lines. The
  live sim shows the boost and the defender at that choice (his saved games: 5000 -> 7000 after OP17-056, counter
  amount unchanged).
- Effect on the examples: 1,369 of 10,355 "stop countering" boards had the defender short of the power the log's
  battle line records, and 1,470 had no defender at all. 1,156 copy-set examples said "stop countering" on a board that
  showed the attack not yet stopped, while the log says it was stopped.
- Fix: `_Finder._resolves` in `logdecisions.py`. In the field lines that run up to `Log.CombatResult`, a battle card's
  update that lowers its power, or the defender leaving the field, is the first line of the resolution, and both
  choices are read before it. An effect line's own update of a card it names (right after that line) belongs to the
  effect. Tests: the 5 `test_*boost*`, `*knocked_out*` and `*own_update*` tests in `test_logdecisions.py` (watched fail
  first).
- Check against every logged battle (both days): defender power + counters equals the battle line on 11,821 of 11,821
  "stop countering" boards (was 8,986 of 10,355); boards without the defender 4 (was 1,470); attacker power 99.98%
  (was 99.3%); "stop countering" while short with the log saying stopped: 0 (was 1,156).
- Rebuilt and audited: 2026-11-15 23,113 examples, 2026-11-17 43,022, changed 0. The old files are kept in
  `data/replays/examples_before_counter_fix/`. Suite 871 pass.
