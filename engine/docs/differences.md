# Where the engine differs from the sim

This file lists every place our Rust engine deliberately does something different from the OPTCGSim fan simulator. The engine follows the official rules. Where the sim breaks a rule, we write it down here instead of copying the sim.

Each entry has an id (`D001`, `D002`, ...). The same id is in `known_differences.json`, which the replay test reads. The replay test excuses only the differences listed there. Anything else it finds is a failure.

## What an entry is

An entry says four things:

- what the sim does,
- what the official rules say, with the rule number,
- which cards it touches,
- how the replay test excuses it.

Each entry also has a kind. The kind tells the replay test how to excuse it.

| Kind | Plain meaning | What the replay test does |
|---|---|---|
| `offered_not_allowed` | The sim lists a move the rules don't allow. | The sim's extra option in the recorded list is not held against the engine. The engine must not offer it. If the engine offers it in that situation, that is a failure. |
| `picked_no_effect` | A player picked a move the rules don't allow, and the table did not change. | Skips that move and carries on. |
| `left_rules` | A player picked a move the rules don't allow, and it changed the game. | Stops that game's replay there. Reports "left the rules at decision N because of flaw X". Counts as excused, not failed. |
| `bridge_doesnt_list` | The sim allows a choice, but our bridge never lists it, so the recordings don't contain it. | Reads the result from the next recorded table. Counts as its own excuse kind. |
| `rule_fix` | The sim gets a general rule wrong and the engine plays it right. | Excuses the mismatch in the named situation. |
| `card_fix` | The sim gets one card's effect wrong and the engine plays it right. | Excuses the mismatch for the named cards. |
| `reading` | The rules text leaves a timing or detail open, and we chose a reading. The engine matches the sim here. | Excuses nothing. The entry exists so Zach can check the reading. |

## Which source wins

When sources disagree, the higher one in this list wins (Zach, 2026-12-21). It holds for later cards and for cards already playable:

1. An official ruling: the Comprehensive Rules, the official Q&A and the errata (`data/rules/errata_2026-12-21.md`).
2. The printed card: the official card list (`data/card_text_checks.jsonl`), then `data/card_text_1.46b.jsonl`, then `data/card_text.jsonl`.
3. The sim, for what neither says and for cards without an official text. The sim's own card pictures prove nothing about a card's words.

Where the print is unclear, or the print and a ruling disagree, the card goes to Zach and nothing is decided for him. D068 and D069 name this order as their ground. Every entry names its source and date. Rules are cited as "CR" plus the section number, for example CR 8-3-1-3. The text we cite is in `data/rules/comprehensive_rules.txt`. It is Comprehensive Rules Version 1.2.1, last updated 8/28/2026, fetched 2026-11-14. See `data/rules/SOURCES.md`.

## Provisional and approved

A new entry starts as `provisional`. That means we wrote it from the rules text and the sim's code, and Zach has not looked at it yet. Zach's review changes it to `approved`. Until then the replay test still excuses it, and it is listed in each report to Zach.

26 of the 67 entries below are approved (Zach, 2026-11-23 to 2026-12-21): D005 on 2026-11-23, D014, D017 and D023 on 2026-11-24, the other 19 on 2026-11-25, and D053, D068 and D069 on 2026-12-21. The others, D024 to D067, D070 and D071, are provisional.

---

## D001 Buggy's leader ability offered without 5 DON!!

- **Id and kind:** `D001`, `offered_not_allowed`.
- **Status:** approved by Zach on 2026-11-25.
- **Cards:** OP09-042 Buggy (Leader). Text: "[Activate: Main] You may rest 5 of your DON!! cards and trash 1 card from your hand: Play up to 1 {Cross Guild} type Character card from your hand."

**What the sim does.** The sim shows the ability button when the player has fewer than 5 active DON!! in the cost area. The check that decides whether to show the button is looser than the check the sim runs when the button is pressed. The press-time check also skips the cost of the ability's first step. So the sim lets the player press it. The ability then ends without doing anything.

The bridge (`bridge/ActionEnumerator.cs`, the comment above `FirstStepRuns`) already hides this button. It only lists an ability whose first step can actually run. So the recorded option lists should not contain this ability. This entry covers the raw sim and any recording made without that filter.

**What the rules say.**

- CR 8-3-1-3: if any part of an activation cost cannot be paid, the cost cannot be paid at all.
- CR 8-4-1-3: to activate an effect, you pay all of its activation costs first.
- CR 8-3-1-5: a cost written as a number of DON!! to rest means the player selects that many active DON!! cards in their cost area and rests them. Rested DON!! cards and DON!! cards given to other cards are not in that group.
- The rules Q&A (`data/rules/qa/rules.txt:347-353`) says the same about the wording "rest N of your DON!! cards". It means resting active DON!! cards in your cost area.
- So with fewer than 5 active DON!! in the cost area, the ability cannot be activated, and it should not be offered.
- CR 8-3-1-4 lets a player decline to pay a cost written with "may". Declining means the effect after the colon does not happen. It does not let the player activate the ability without paying.
- An empty hand also makes the cost unpayable, because the cost includes "trash 1 card from your hand". D001 does not cover that case. Any mismatch there shows as a failure, which is safe.

**How the replay test excuses it.**

- If a recorded option list contains this ability while the player has fewer than 5 active DON!! in the cost area, the test counts that option as excused under D001. The engine does not offer it, and that is not a failure.
- If the player picked it and the table did not change, the test skips that move.
- The test checks the active DON!! count itself. It does not excuse the ability when the player has 5 or more active DON!! in the cost area.
- D001 never excuses the engine's list. If the engine offers this move in the named situation, the test fails, even though the sim offered it too.

**Source and date.** Comprehensive Rules v1.2.1 (last updated 8/28/2026); rules Q&A (`data/rules/qa/rules.txt:347-353`). Written 2026-11-14.

---

## D002 Attack offered with no target it can reach

- **Id and kind:** `D002`, `offered_not_allowed`.
- **Status:** approved by Zach on 2026-11-25.
- **Scope:** D002 is limited to a situation, not to cards. The excuse applies to any attacker in the situation below, whatever its card id.
- **Situation ("no reachable target"):** on the recorded table, all of these are true.
  - The opponent has no rested Character that the attacker may attack. A rule or a card effect on the table can bar a Character, for example "cannot attack Characters with a cost of X or less".
  - The attacker may not attack the opponent's Leader. For example, it has [Rush: Character] and it was played this turn.
  - If the recording lists the sim's attack targets for that attacker, that list is empty too. A recording that does not list them skips this check.
- **Cards:** the cards known to trigger the situation today. The excuse is situation-based, so this list does not limit it. Today the list is OP17-048 Shiki. It has [Rush: Character], so on the turn it is played it can attack only Characters. The same applies to any later card with [Rush: Character]. More ids are added when later batches bring them in.

**What the sim does.** The sim shows the Attack button even when the attacker has no target it can reach. The example in the bridge is a just-played [Rush: Character] card when the opponent has no rested Character. Pressing the button opens target selection, and that attack cancels straight back to the main screen. Nothing changes on the table.

The bridge (`bridge/ActionEnumerator.cs`, the comment on the Attack button) already hides this. It lists Attack only when `AttackTargets` finds at least one target. So the recorded options should not contain it. This entry covers the raw sim and any recording made without that filter.

**What the rules say.**

- CR 7-1: the turn player rests an attacker to attack the opponent's Leader or a rested Character.
- CR 7-1-1-2: the target is the opponent's Leader or one of their rested Characters.
- CR 3-7-4: "Played cards cannot attack on the turn in which they are played unless otherwise specified." So a just-played card cannot attack at all, unless a keyword says otherwise.
- CR 10-1-6-1: [Rush: Character] is that exception. It allows a Character to attack the opponent's Characters on the turn it was played. The exception covers Characters and nothing else, so under CR 3-7-4 the Leader stays out of reach.
- A card that was just played with [Rush: Character] cannot reach the Leader. If no opposing Character is rested, it has no legal target.
- Our reading: with no legal target, the attack cannot be made, so the move is not offered. CR 7-1-1-1 puts the declaration (resting the attacker) before choosing the target, and no rule says what happens if no target exists. We read CR 7-1 as saying the attack needs a target. This is the part of D002 most worth Zach's check.

**How the replay test excuses it.**

- The excuse is tied to the situation above. It is not tied to a card id. A card in the `cards` list gets no excuse outside the situation, and a card not in the list is excused inside it.
- If a recorded option list has an Attack for an attacker in that situation, the test counts that option as excused under D002. The engine does not offer it.
- If the player picked it and the table did not change, the test skips that move.
- "No reachable target" is judged on the recorded table, using the situation defined above. The test does not use the engine's code to decide it.
- D002 never excuses the engine's list. If the engine offers this move in the named situation, the test fails, even though the sim offered it too.

**Source and date.** Comprehensive Rules v1.2.1 (last updated 8/28/2026). Written 2026-11-14.

---

- **Update 2026-11-14 (Task 8).** The no-target case is now reachable in the engine: OP17-048 Shiki ([Rush: Character]) played when no opposing Character is rested gets no Attack. The sim offers Attack there (`FindPossibleCardActions`, `decompiled-1.45a/GameplayLogicScript.cs:8384`); the bridge filters it out.
- **Update 2026-12-21 (wave 6, review M1).** A Character may also attack active Characters when an effect of its owner's own card said so earlier in the turn (Hibari, Koby, an Event's [Main] ...). The matcher reads the recorded decisions of the turn up to this one for such an effect; a marker that only lies in the trash or the hand marks nothing. With one, D002 excuses nothing: the missing attack is the engine's fault.

## D003 Ordering looked-at cards put back on the deck

- **Id and kind:** `D003`, `bridge_doesnt_list`.
- **Status:** approved by Zach on 2026-11-25. Amended 2026-11-14 after the Task 7 review: OP17-050 added, OP06-058 moved to D013.
- **Cards:**
  - OP09-056 Mr.3(Galdino). "[On Play] Look at 4 cards from the top of your deck; reveal up to 1 ... and add it to your hand. Then, place the rest at the bottom of your deck in any order."
  - OP09-057 Cross Guild. Same wording, as an Event.
  - OP17-050 Streusen. "[On Play] Look at 2 cards from the top of your deck, reorganize them in any order and place them at the top or bottom of your deck. Then, draw 1 card."

**What the sim does.** Zach confirmed that the sim lets a player arrange these cards before pressing Finalize. The order is not shown in the combat log. The sim's prompts are `TopDeckToDeckBottom` and `TopDeckToDeckTop` (`decompiled-1.45a/GameplayLogicScript.cs:31871` and `:31879`).

**What the bridge does.** Since 2026-11-14 the bridge lists an AI seat's ordering: at a put-back with 2 or more cards unplaced it lists one click per unplaced card, next to the Finalize button (`bridge/PutBack.cs`; plan `docs/superpowers/plans/2026-11-14-putback-ordering.md`). A click places that card next, and Finalize keeps the rest as laid out. A person's seat is still never listed: the bridge lists only Finalize there, and Zach's drag-to-reorder is not a listed action. Recordings made before that change list neither seat. So in them every put-back has the cards in the order the sim laid them out, and the AIs always keep that order.

**What the rules say.**

- Each card's text says "in any order" or "reorganize them in any order", so the player gets to choose the order.
- CR 3-1-7: when several cards are placed in an area at the same time, the owner of the cards decides the order, unless a card says otherwise.
- CR 11-3-2: "Cards remain in their original areas while being looked at." The looked-at cards are still in the deck.
- CR 3-2-3: "When multiple cards in a deck are moved simultaneously, they should be moved one by one". It is about cards that are already in the deck, which is why it fits these cards.

**What the engine does.** It offers the ordering to the player: `Pick(card)` places that card next, and `Finalize` keeps the rest as laid out. The laid-out order is the order the cards were looked at. With fewer than 2 cards left, no Pick is offered. As in the sim, a Pick doesn't move the card in the deck: it moves it in `shown`, to just after the cards already placed, and the whole group is placed at Finalize (`V3FinalizeTopDeck`). While the cards are arranged the exported table carries `placed` and `to_top`, as the bridge's does, and the replay compares them only when the recorded table has them. The sim keeps the put-back open with one card left and asks for Finalize; the engine finishes at once unless the game is told to wait (the replay tells it). In the app, Zach gets the choice. For a recorded game, the replay offers the picks only where the bridge lists them: an AI seat in a recording that lists a put-back click for that seat. Anywhere else the translator answers the way the bridge does (keep the order as laid out).

**How the replay test excuses it.** The excuse has four limits. All four must hold.

- **Card and step.** It applies only at the put-back step of OP09-056, OP09-057 and OP17-050 (bottom for the two OP09 cards; top or bottom for OP17-050).
- **Seat.** It applies only to the seat whose ordering pick is not in the recording. That is a person's seat, which is never listed: in Zach's saved games it is Zach's own seat. It is also either seat in a recording made before 2026-11-14. It is not an AI seat in a later recording, whose picks the bridge lists.
- **What is read from the recording.** Only the ORDER among the cards that step just placed is read from the next recorded table. Which cards went back, how many, where (top or bottom), and every other deck position must still match the engine. Any other difference is a failure.
- **No change, no excuse.** If the recorded order equals the laid-out order, nothing is excused and nothing is counted.

When the excuse does apply, the test counts the case as its own excuse kind, "the bridge doesn't list it". It is not counted as a failure.

**Source and date.** Comprehensive Rules v1.2.1 (last updated 8/28/2026); Zach's confirmation of the sim's behaviour (date not recorded). Written 2026-11-14, amended 2026-11-14.

## D004 Life cards placed right after each player's own mulligan

- **Kind:** `rule_fix`. **Status:** approved by Zach on 2026-11-25; widened 2026-12-21 for passives that count Life (ST10-003, OP13-004), and that part is provisional. **Cards:** all (setup).
- **What the sim does.** The sim places a player's Life cards as soon as that player keeps or redraws their opening hand (`decompiled-1.45a/GameplayLogicScript.cs:23255-23262` and `:23349-23361` call `PopulateLifeDeck`). So when the second player makes their mulligan choice, the first player already has 5 Life cards and a 40-card deck.
- **What the rules say.** CR 5-2-1-6: each player draws 5, then, beginning with the first player, each player may redraw once. CR 5-2-1-7 comes after that: each player then places Life from the top of their deck. So both mulligan choices come first, then both players place Life. The engine does that.
- **Why it rarely matters.** Each player's Life comes from their own deck, and the other player's mulligan never touches it. So the cards end up the same. Only the table shown at the second player's mulligan decision differs.
- **How the replay test excuses it.** Only at the second player's mulligan decision, and only for the first player's Life and deck: the recorded table may show the first player's Life already placed. The excuse holds only if the recorded Life cards are exactly the top cards of that player's deck as the engine has it, in the CR 5-2-1-7 order. Every other field must match. At every later decision nothing is excused.
- **Widened 2026-12-21 for passives that count Life (900 recorded games). This part is new and provisional: Zach approved only the entry before it, and has not looked at it.** A Leader or Character whose passive counts the owner's Life shows its power or cost with the 5 or 4 Life the sim has placed, and the engine's, with none yet, differs by exactly what the passive gives. ST10-003 Kid and OP13-004 Sabo ("4 or more Life: -1000", `LifeXOrMore`) did it in 95 of the 900 games. The matcher now puts those gifts into the engine's table (`life_gift` in `differences.rs`: a passive whose only conditions are Life, the owner's turn, and DON!! given, and whose steps change power or cost) and still asks for equal tables; a passive it doesn't read, or any other difference of power or cost, still fails. Both Life conditions of the engine's data are read, `LifeXOrMore` and `LifeXOrLess` (EB04-001, ST09-001, OP12-100 and others, wave 5), in `life_condition`. A negated card has none of its passives, and a cost that shows only in a hand (EB04-061) is not in a table.

## D005 When a player with an empty deck loses

- **Kind:** `reading`. **Status:** approved by Zach on 2026-11-23. **Cards:** any effect that draws or moves cards out of the deck.
- **What the rules say.** CR 1-2-2: a player who meets a defeat condition loses "at the next time of rule processing". CR 9-1-2: rule processing "is immediately resolved when the corresponding event occurs, even if other actions are in the process of being carried out". CR 9-2-1-2: a player with 0 cards in their deck has met a defeat condition. Read together, a player whose deck reaches 0 loses at once, even in the middle of an effect.
- **What the official Q&A says.** Nothing about the middle of an effect. P-033 (`data/rules/qa/P.txt:109-113`) only shows a cost being paid before a draw. The OP09 entries (`data/rules/qa/OP09.txt:161-217`) only say a deck reduced to 0 loses.
- **What the sim does.** It checks for an empty deck once per frame (`decompiled-1.45a/GameplayLogicScript.cs:33627` calls `EmptyDeckCheck` at `:31136`). A step of an effect runs inside one frame.
- **What the engine does.** It checks after every move a player makes, never halfway through one step. That matches the sim in practice. It differs from the strictest reading of CR 9-1-2 only when a later part of the same step refills the deck. No Rocks or Buggy card does that.
- **How the replay test excuses it.** It excuses nothing. This entry exists so Zach can confirm the reading.

## D006 Both decks empty at the same time

- **Kind:** `rule_fix`. **Status:** approved by Zach on 2026-11-25. **Cards:** none in particular.
- **What the sim does.** It checks seat 0's deck first and, only if that one isn't empty, seat 1's (`decompiled-1.45a/GameplayLogicScript.cs:31144-31160`, an `if` then `else if`). So if both decks are empty at once, seat 0 loses and seat 1 wins.
- **What the rules say.** CR 9-2-1: "if any player fulfils any of the defeat conditions below, all of those players lose the game." Both players lose. The engine reports that as an outcome with no winner.
- **How the replay test excuses it.** Only when both decks are empty at the same rule check: the recorded result (seat 0 loses) is excused against the engine's result (no winner). This should almost never happen.

## D007 Cancel offered while choosing an attack target

- **Kind:** `offered_not_allowed`. **Status:** approved by Zach on 2026-11-25. **Cards:** any attacker.
- **What the sim does.** After a player rests a card to attack, the sim offers Cancel while they pick the target. Cancel stands the attacker up again and goes back to the main phase (`decompiled-1.45a/GameplayLogicScript.cs:24563-24566`). The bridge never lists it for the AI (`bridge/ActionEnumerator.cs:66-68`): there are 0 Cancel options in the 776 recorded target picks. Only a game Zach played by hand could contain it.
- **What the rules say.** CR 7-1-1-1: resting the card is the attack declaration. No rule lets a player take an attack back.
- **How the replay test excuses it.** The engine must not offer Cancel at target selection. If a recording has the player pressing Cancel there, the test skips both that Attack decision and the Cancel. It does so only if the attacker is active again and the table equals the one before the Attack. Anything else is a failure. D007 never excuses the engine's list: if the engine offers Cancel there, the test fails.

## D008 The hit Life card is already in hand during the [Trigger] question

- **Kind:** `rule_fix`. **Status:** approved by Zach on 2026-11-25; widened 2026-12-21 for passives that count Life (OP13-004), and that part is provisional. **Cards:** cards with a [Trigger], here OP09-057 and OP06-058.
- **Zach's ruling (2026-11-25).** "the rules say once you bring a card to hand you can no longer activate it's trigger so it displays the card for the user to see and gives them a choice". The board shows the Life card ("Life card: use its [Trigger]?") with the two choices, and the card stays the top Life card until one is picked.
- **What the sim does.** When a Leader takes damage, the sim moves the top Life card to its owner's hand first (`DrawLifeForCurrent`, `decompiled-1.45a/GameplayLogicScript.cs:26014`). Then it asks whether to use the [Trigger] (`BeginTriggerPhase`, `:27540`). All 10 recorded prompts show it: hand one card bigger, the card last in hand, Life one smaller, `shown` empty.
- **What the rules say.** CR 10-1-5-1: the player may activate the [Trigger] instead of adding the card to their hand. So while they decide, the card hasn't reached the hand. The engine keeps it as the top Life card until the choice.
- **How the replay test excuses it.** Only at a `Life_ActivateTrigger` decision with no effect running, and only for that one card. The recorded table may show it as the last card in hand where the engine has it as the top Life card. Every other field must match.
- **Widened 2026-12-21 for passives that count Life (900 recorded games). This part is new and provisional: Zach approved only the entry before it, and has not looked at it.** At the [Trigger] question the sim has one Life card fewer, so a passive that counts the hit seat's Life shows another power or cost: OP13-004 Sabo ("4 or more Life: -1000") did it in 4 of the 900 games (65, 140, 241 and 278). ST10-003 Kid's passive is [Your Turn] and the seat hit isn't on turn, so it never shows. The matcher adds the gifts of the Life count the sim has (one fewer) to the engine's table, as D004 does, and still asks for equal tables; `LifeXOrLess` is read too (wave 5): EB04-001 +2000 power at 1 or less, ST09-001 +1000 at 2 or less with a DON!!, OP12-100 +3 cost at 3 or less turn on at the sim's count and are matched whole or not at all, a recording without the gain is refused, a negated card gains nothing, and a hand-only cost (EB04-061) is not in a table; the near cases are refused.

- **Update 2026-12-21 (rec-fix 6, 1,200 games; provisional).** (1) The Life count in the condition of an ability that is no passive (OP07-106 Fuza's "[DON!! x1] [When Attacking] If you have 1 or less Life cards") shows in no table, so it no longer stops the reading of the passives that do (48 games stopped there, among them the cost of OP12-100 Sabo in one). (2) The first damage of a [Double Attack] asks its [Trigger] in the sim's state `Life_DoubleTriggering`, which the engine now names too (`Game::sim_phase_name`), and D008, D010, D019 and D022 read both names as the [Trigger] question.

## D009 A Character counter always adds to the card being attacked

- **Kind:** `reading`. **Status:** approved by Zach on 2026-11-25. **Cards:** every card with a Counter value.
- **Zach's ruling (2026-11-25).** "when you counter it only counters the card being attacked you cannot choose a different character when doing basic countering with cards. If you're doing events that's different". This replaces Zach's answer of 2026-11-24 ("No, ask which card"). From 2026-11-24 to 2026-11-25 the engine asked which card a Character counter boosts; that change was taken out.
- **What the rules say.** CR 7-1-3-1-1 (`data/rules/comprehensive_rules.txt:632-635`) says the boost goes to "their Leader or 1 Character card". Zach's ruling reads it as the card being attacked.
- **What the sim does.** It adds a hand card's Counter value to the battle's counter total with no target question (`DiscardCardForCounter`, `decompiled-1.45a/GameplayLogicScript.cs:9855-9866`). That total counts for the card being attacked. All 122 recorded Character counters went that way, with no prompt. Event counters, such as OP17-055 and OP17-056, do ask for a target.
- **What the engine does.** The same as the sim: a Character counter always helps the card being attacked, or the Blocker that took its place. Nothing is asked. Event counters ask for their own targets, as their text says.
- **How the replay test excuses it.** It excuses nothing. Zach confirmed the reading.

## D010 Where a [Trigger] card is while its effect runs

- **Kind:** `rule_fix`. **Status:** approved by Zach on 2026-11-25. **Cards:** cards with a [Trigger], here OP09-057 and OP06-058. Widened 2026-12-19 to OP09-096 My Era and OP09-086 Jesus Burgess, and 2026-12-20 to OP08-094 Imperial Flame and OP15-097, see the updates below.
- **What the sim does.** It puts the card in the trash before running its [Trigger] effect. All 10 recorded uses show the card already in the trash, with Life one smaller, during every effect decision (20 recorded).
- **What the rules say.** CR 10-1-5-3: while the [Trigger] is being activated, the card "does not belong in any area". The engine holds it in no area during the effect and trashes it afterwards.
- **Widened 2026-12-20 (wave 4).** A passive that waits for N cards in the trash (`TrashXOrMore`) turns on in the sim one card early while a [Trigger] effect runs, because the used card is in its trash. What a table shows of it is the card's own power and the cost of the Characters its target matches: OP14-086 Zala at 6 cards of the engine is 7 for the sim, so she has +1000 power and her Baroque Works Characters +2 cost there. The matcher adds exactly that to the engine's table when the recording shows exactly that, and only for a passive with no other condition than the count, not negated; any other difference stays one. Rush, [Blocker], what can't be removed and the hand cost of PRB02-014 show in the options, not in the table, and no recording has them at a [Trigger] yet.
- **How the replay test excuses it.** Only during the effect decisions of a [Trigger] being used, and only for that one card. The recorded table may show it in the trash where the engine has it in no area. Every other field must match, including after the effect ends, when the engine puts it in the trash too.
- **Update 2026-11-14 (recorded games).** The [Trigger] is still being used while an effect that interrupts it asks something, such as a Kyo replacement for the [Trigger]'s removal, and at the order question between such effects. The excuse covers those decisions too: the engine still has the [Trigger] resolving with its card in no area, and the recorded table has that card last in its owner's trash. Recording 66 move 137 and recording 122 move 159 show it.

- **Update 2026-12-19 (Zach's own games, 1.45b recordings 800 to 1049).** The approval stands. What follows from the sim trashing the card first is now excused too, and nothing more:
  - **Where the card lies in the trash, for as long as it stays there.** The sim trashes the [Trigger] card at its effect's first step, so every card the effect itself trashes (OP09-096 My Era's rest of the cards it looked at) lies after it. The engine trashes the card when the effect ends, so those cards lie before it. The recorded trash is the engine's with the [Trigger] card moved to just before the first of those cards still there. Cards that go to the trash later come after both. The excuse ends when the card leaves the trash (Zoro's price puts 3 cards from the trash on the deck, and a card can come back): from then on nothing is excused for it, and if it returns it is last in both games, so the tables must be equal. The replay learns which cards the effect trashed from the engine's own moves, since the card was used. Any other order fails: another card moved, the cards of the effect in another order, the [Trigger] card one place off. The recordings show it in 15 games (854 move 169, 828, 887 and others).
  - **The trash count while the effect runs.** The sim's trash holds the card then, so a card whose power counts the trash (+1000 for every 4 cards, OP09-086 Jesus Burgess) is higher in the recording by exactly what that one card adds. The engine, with the card in no area, counts one less. Games 808 move 139 (8000 against 7000: 12 cards against 11), 953 move 187 and 992 move 296. A power that differs by anything else fails.
  - **Only while the card's ability is in force.** The +1000 is excused for a Burgess that isn't negated and whose Leader has the {Blackbeard Pirates} type (the passive's own conditions, read from the table). For a negated Burgess, or one under another Leader, the sim's trash holds the card too, but his power doesn't count it, so a recorded power that is higher fails.
- **Update 2026-12-19 (fix round 2).** What D010 covers now, in short: during a [Trigger] effect, the card in the trash instead of in no area, and the trash count for a passive in force; after the effect, the card's place before the cards its effect trashed, only until it leaves the trash.
- **Update 2026-12-20 (the first 300 games with new cards, 1.46b; provisional, for Zach).** The same sim behaviour (the [Trigger] card is in the trash from the first step) shows in two more ways, and the rule is the same (CR 10-1-5-3: it belongs to no area while the effect runs). Games 813 move 70 and 880 move 157 (OP08-094 Imperial Flame): the effect chooses 3 cards from the trash, and the sim lists the card itself among them, so a recorded pick of it is excused when the recorded list of cards to choose from holds it, and the card is in that list where the recorded trash has it. The recorded move is another card in both games. Game 925 move 165 (OP15-097, "if you have 10 or more cards in your trash"): the trash holds 9 cards besides the card, so the sim counts 10 and goes on, and the engine counts 9 and the effect does nothing. That decision is excused only when the recorded trash with the card has N or more cards and without it fewer, N being what the step asks, the engine has ended the effect (it trashed the card) and the two tables show the same players and turn, and the replay of that game stops there as `left_rules`, since the sim's effect changes the game. Of 1.46b, OP15-097 is the only [Trigger] with a step that counts the trash. 23 [Trigger] cards choose cards from the trash, OP08-094 among them (the others, such as OP07-115, OP14-082 and OP16-101, are unrecorded and have the same shape: the sim's list has the card itself, which the same excuse covers if a recording picks it or lists it).

## D011 The order question lists effects that can't go first

- **Kind:** `offered_not_allowed`. **Status:** approved by Zach on 2026-11-25. **Cards:** any two or more effects waiting at once.
- **What the sim does.** When a player has two or more effects waiting, the bridge lists every waiting effect as a choice (`bridge/ActionEnumerator.cs`, the action-choice cards). The sim then refuses a pick while another waiting effect has a lower stack number, or while a [Trigger] effect waits, so that pick does nothing (`decompiled-1.45a/GameplayLogicScript.cs:21207`, `InvalidV3ActionChoice`).
- **What the rules say.** CR 8-6-1 and 8-6-1-1: the turn player's effects resolve first, in order, and [Trigger] effects come first. An effect that must wait can't be picked now.
- **What the engine does.** It offers only the picks that are allowed. It numbers them with the same indices the bridge uses (`1000000 + i`).
- **How the replay test excuses it.** At an order question, the recorded list may have extra picks that the engine doesn't offer. The excuse holds only if each extra pick is one the sim would refuse there (a lower stack number or a [Trigger] is waiting). Every pick the engine offers must be in the recording. D011 never excuses the engine's list: if the engine offers a pick the rules forbid, the test fails.

## D012 A [When Attacking] effect after its attacker has left the field

- **Kind:** `rule_fix`. **Status:** approved by Zach on 2026-11-25. **Cards:** none in Rocks or Buggy reach this today.
- **What the sim does.** It still resolves a waiting [When Attacking] effect after the attacking card has left the field. Its clean-up step (`ClearInvalidV3`, `decompiled-1.45a/GameplayLogicScript.cs:33236`) drops On Play, opponent's-attack and Leader-attack effects of a card that left, but not On Attack effects.
- **What the rules say.** CR 8-1-3-1-3: an effect of a card that has left the area it works from is not activated.
- **What the engine does.** It drops the waiting [When Attacking] effect.
- **How the replay test excuses it.** Only when the recording resolves a [When Attacking] effect whose attacker is no longer on the field and the engine has dropped the effect, with the card in the same area of the same player and the same players and turn in both tables: the recorded effect decisions and their results are excused, and the replay of that game stops there as `left_rules`. Nothing else is excused.

## D013 Who orders the Characters Gravity Blade puts on the deck bottom

- **Kind:** `rule_fix`. **Status:** approved by Zach on 2026-11-25. **Cards:** OP06-058 Gravity Blade Raging Tiger ("Place up to 2 Characters with a cost of 6 or less at the bottom of the owner's deck in any order").
- **What the sim does.** It has no ordering step for this card. It sends the chosen Characters to the bottom in the order the resolving player clicked them (`decompiled-1.45a/GameplayLogicScript.cs:2466-2525`, `SendToDeckBottom`).
- **What the rules say.** CR 3-1-7: the owner of the cards decides their order. The official Q&A for OP06-058 (`data/rules/qa/OP06.txt`) says the owner decides even when the opponent used the Event, and the opponent may not know the order. CR 3-1-8: the other player can't confirm the order of cards going from an open area into a secret area.
- **What the engine does.** When 2 or more of the chosen Characters belong to the player who didn't use the card, that player orders them (`Pick` or `Finalize`). The other player then knows which cards they are but not their order. The order laid out first is the order the sim uses. When nothing waits for a replacement, it is the resolving player's pick order. When a replacement for the removal (Kyo, Crocodile & Mihawk) is declined, the removals happen last-queued first (`ResolvePendingDeckBottoms`, `decompiled-1.45a/GameplayLogicScript.cs:13635`), so the first-picked card is lowest. The owner orders them on both paths.
- **How the replay test excuses it.** Only at this card's ordering decision, which the recordings never contain: the test answers it with the order the next recorded table shows among the cards just placed (see the update below) and does not compare it. Every table after it must match.
- **Update 2026-11-14 (recorded games).** The test now answers the ordering decision with the order the next recorded table shows (it places the card highest in the recorded deck first, then Finalize), not always with Finalize. Every table after it must still match. The reason: when a replacement for the removal is declined, the sim moves the waiting Characters in the reverse of the pick order (`ResolvePendingDeckBottoms`, `decompiled-1.45a/GameplayLogicScript.cs:13635`, walks its save queue from the end). Recording 322 move 136: Don Marlon ends under Boa Hancock. Any order is the owner's to choose, so the engine is held to an order it could have been given. Recording 147 moves 106-110 is the declined-replacement case: the owner is asked, and the recorded order is the laid-out one.

## D014 When "can't attack until the end of your opponent's next End Phase" ends

- **Kind:** `reading`. **Status:** approved by Zach on 2026-11-24. **Cards:** OP16-056 Mr.3, OP17-054 Stussy.
- **What the sim does.** It clears the lock at the end of the locked card's owner's own turn, whenever the lock was applied (`decompiled-1.45a/GameplayLogicScript.cs:23608`).
- **What the rules say.** The card text says the lock lasts until the end of the opponent's next End Phase. CR 6-6-1-2 and the official Q&A on OP09-093 ("until the end of your opponent's next turn") agree that, for a lock applied on your own turn, this is the end of the locked card's owner's next turn. That is what the sim does.
- **When it would differ.** Only if a lock were applied on the opponent's own turn. No Rocks or Buggy effect does that: they are all On Play or Activate: Main.
- **How the replay test excuses it.** It excuses nothing. This entry exists so Zach can confirm the reading.

## D015 The sick mark on cards that have left the field

- **Kind:** `rule_fix`. **Status:** approved by Zach on 2026-11-25. **Cards:** any Character.
- **What the sim does.** A card keeps its "just played" (summoning sick) mark after it leaves the field. The saved games show 1,599 deck and 2,068 trash card states marked sick.
- **What the rules say.** CR 3-1-6: a card that moves to another area becomes a new card, and its previous state doesn't carry over. Being sick only means anything for a card on the field.
- **What the engine does.** It clears the mark whenever a card changes area.
- **How the replay test excuses it.** The `sick` value is compared only for cards in the Leader and Character areas. For cards anywhere else, it isn't compared. Nothing else is excused.
- **Update 2026-11-14 (recorded games).** The cards an effect is looking at (`shown`) are in the deck, so their mark isn't compared either. Recording 164 move 297: Cross Guild looks at a Buggy that left the field earlier and is still marked sick.

## D016 A replacement offered that can't be carried out

- **Kind:** `offered_not_allowed`. **Status:** approved by Zach on 2026-11-25. **Cards:** OP17-045 Kyo ("you may trash 2 cards from your hand instead"); OP17-045 is the one in Rocks and Buggy where this can happen. Widened 2026-12-19 to ST25-003 Crocodile & Mihawk (1 card instead), see the update below.
- **What the sim does.** It queues a replacement ("instead") effect whenever its card and timing match, without checking that the replacement can be done (`QueueUpPreTrashAction` and related, `decompiled-1.45a/GameplayLogicScript.cs:17672-17900`; `CanUseV3Action` 2633-2860 checks no step). So with 1 card in hand, the sim asks for Kyo's replacement, and only Cancel can finish it. With 0 cards in hand this is not checked against the sim.
- **What the rules say.** CR 8-1-3-4-5 and the official Q&A on OP17-045 (`data/rules/qa/OP17.txt:112-115`): a replacement that can't be carried out can't be used.
- **What the engine does.** It doesn't offer Kyo's replacement unless 2 cards can be trashed.
- **How the replay test excuses it.** Only at a removal by the opponent's effect of a Character Kyo covers, when the owner has fewer than 2 cards in hand: the recorded replacement prompt and the Cancel that ends it are skipped, and the table after them must equal the engine's. D016 never excuses the engine's list: if the engine offers the replacement there, the test fails.
- **Update 2026-11-14 (recorded games).** With the bridge sending its one-option decisions, the recordings also hold the order click that starts Kyo's prompt (`CreateActionChoices`, `decompiled-1.45a/GameplayLogicScript.cs:32507`, asks the player who isn't taking the turn to click even their only waiting effect). That click is skipped with the prompt. The removing effect is found before the whole run of that player's replacement prompts, so a second Kyo after a declined first one is covered too (recording 383 moves 251-253).

- **Update 2026-12-19 (Zach's own games, recording 918 move 147).** The same situation with ST25-003 Crocodile & Mihawk, which trashes 1 card from the hand instead (OP17-045 Kyo trashes 2): its owner had 0 cards, and the sim asked for the replacement, which only Cancel could end. The entry now covers both cards, when the owner holds fewer cards than the replacement's first step asks for. The 0-cards case that the first text left unchecked is now seen in a recording.

- **Update 2026-12-21 (wave 6, check 1.7).** The entry also covers OP13-046 Vista with an empty hand (its replacement trashes 1 card with a type including "Whitebeard Pirates": with 1 card the engine asks it too, whatever the card is, since a missing question would tell the opponent what the hand holds; with 0 it asks nothing), and a removal in battle: with no effect running before the prompt, the remover is the player whose turn it is, who attacks. `PreKO` replacements now meet battle K.O.s (the seven "by an effect" ones don't).

- **Update 2026-12-21 (rec-fix 6, 8 games).** OP11-110 Fukaboshi ("If this Character would be K.O.'d, you may rest 1 of your [Fish-Man Island] or your [Shirahoshi] Leader instead"): the sim asks the replacement whatever the owner's Leader and Stage are (the step names the cards with `OnlyNames`, and the sim doesn't look for one before it asks), and Cancel ends it. The engine asks it only with an active [Shirahoshi] or [Fish-Man Island] Leader or Stage to rest. Excused when the recorded table has no such active card and the prompt ends with Cancel, at a removal by the opponent.

## D017 Who counts as the remover when an effect is handed to the opponent

- **Kind:** `reading`. **Status:** approved by Zach on 2026-11-24. **Cards:** OP17-045 Kyo, ST25-003 Crocodile & Mihawk (both protect against "your opponent's effect").
- **What the engine does.** The remover is the player who controls the removing effect. A step that ForceOpponent hands to the other player (OP17-049 Linlin's choice) stays the activating player's effect.
- **What the sim does.** The same: its bounce and deck-bottom hooks use the opposite player when `bOpponentReaction` is set (`decompiled-1.45a/GameplayLogicScript.cs:2250`, `2481`, `2490`).
- **When it matters.** No Rocks or Buggy forced step removes a Character, so no recording should show it.
- **How the replay test excuses it.** It excuses nothing. This entry exists so Zach can confirm the reading.

## D018 A second replacement for a removal that is already saved

- **Kind:** `offered_not_allowed`. **Status:** approved by Zach on 2026-11-25. **Cards:** OP17-045 Kyo and ST25-003 Crocodile & Mihawk on the same field.
- **What the sim does (by reading its code; no recording shows it).** When two replacements could save the same Character and one of them is used, the sim still keeps the other one waiting and asks for it. `RemovePendingPreKOActionsFromSavedTarget` (`decompiled-1.45a/GameplayLogicScript.cs:18176-18191`) removes only the saved card's own replacement, and `ClearInvalidV3` (`:33244`) doesn't look at the save queue.
- **What the rules say.** CR 8-1-3-4-3: once the removal has been replaced, there is nothing left to replace, so the other replacement can't be used.
- **What the engine does.** It drops the second replacement.
- **How the replay test excuses it.** Only when the recording shows a second replacement prompt for a removal the first one already replaced: that prompt and its answer are skipped, and the table after them must equal the engine's. D018 never excuses the engine's list.
- **Update 2026-11-14 (recorded games).** Seen in the recordings, so no longer code reading only. D018 now excuses only a second replacement prompt that ends with Cancel; one answered with cards is D020. The order click that starts the prompt is skipped with it. "After the first replacement ran" looks back over the whole run of that player's replacement prompts, so a third Kyo after a declined second is covered (recording 143 moves 80-86).

## D019 A battle's power boosts end before the [Trigger] question

- **Kind:** `rule_fix`. **Status:** approved by Zach on 2026-11-25. **Cards:** any effect that gives power "during this battle", here OP17-040 Edward Newgate, with any [Trigger] card.
- **What the sim does.** When an attack deals damage to a Leader, the sim clears every card's battle power (`ResetCombatPower`, `decompiled-1.45a/GameplayLogicScript.cs:27197`, called at `:27726`) before it asks about the [Trigger] (`BeginTriggerPhase`). Game 1000002 move 43 shows Rocks at 5000 at the [Trigger] question after Newgate gave it +3000 for the battle.
- **What the rules say.** CR 7-1-4-1-1-2: the [Trigger] is activated in the Damage Step. CR 7-1-5-3 and 7-1-5-4: effects that last "during this battle" end at the End of the Battle, which comes after. So the boost still applies while the [Trigger] resolves.
- **How the replay test excuses it.** Only at `Life_ActivateTrigger` decisions, and only for the cards the engine has boosted for the battle: the recorded power may be the engine's power minus exactly that boost. Every other field must match. If a [Trigger] effect picked targets by power, the options could differ too; that is not excused and would fail.

## D020 A second replacement carried out for a removal already replaced

- **Kind:** `left_rules`. **Status:** approved by Zach on 2026-11-25. **Cards:** OP17-045 Kyo and ST25-003 Crocodile & Mihawk, two replacements covering the same Character on one field.
- **What the sim does.** This is D018's case, answered. When two replacements could save the same Character and the player uses the first, the sim still asks about the second, and lets the player use it too. The player then trashes more cards from hand for a removal that was already replaced. The 1,000 recorded games show it in 26 games: 22 with a second Kyo and 4 with a second Crocodile & Mihawk. Game 22 moves 152 to 155: the first Crocodile & Mihawk trashes Borsalino to save Alvida, then the second trashes Buggy (P-084) for the same removal.
- **What the rules say.** CR 8-1-3-4-3: once a process has been replaced, the same replacement effects can't be applied to it again. The removal no longer happens, so the second replacement has nothing to replace and can't be used. The engine drops it (D018), so the player keeps the cards.
- **How the replay test excuses it.** Only at a recorded second replacement prompt in D018's situation (the same player's first replacement just ran and wasn't declined) that the recording answers with cards rather than Cancel. The replay of that game stops there and reports "left the rules", because the trashed cards change the game. The lone order click that starts the prompt, if recorded, counts as part of it. A second prompt answered with Cancel stays D018's.

## D021 A decision recorded after a player's deck has run out

- **Kind:** `picked_no_effect`. **Status:** approved by Zach on 2026-11-25. **Cards:** any effect that draws a player's last card. In the recordings: OP16-056 Mr.3 (game 0), OP16-051 Mohji & Cabaji (59), OP17-044 Captain John (111), ST25-003 Crocodile & Mihawk (164) and OP17-045 Kyo (498).
- **What the sim does.** It checks for an empty deck once per frame, before it reads the player's input (`EmptyDeckCheck`, `decompiled-1.45a/GameplayLogicScript.cs:31136`, called at `:33627`). An effect that draws the last card and then asks something reaches that question within the same frame. A person never gets to answer it: the next frame ends the game first. The bridge, though, reads the question at once, so a recording can hold one more decision after the deck is empty. 5 of the 1,000 recorded games end that way (games 0, 59, 111, 164 and 498). In each, the sim's result is the engine's: the player with no cards loses.
- **What the rules say.** CR 9-2-1-2: a player with 0 cards in their deck meets a defeat condition. CR 1-2-2 and 9-1-2: they lose at the next rule processing, which happens at once. So no player gets another decision. The engine ends the game there (D005).
- **How the replay test excuses it.** Only the recording's last decision, and only when the engine's game has already ended by deck out with the recording's winner, and the recorded table shows the loser's deck empty. That decision is skipped. Nothing else is excused, and the result is still checked.
- **Note for D005 (2026-11-14).** D005 says checking after every move "matches the sim in practice". D021 is the one place it doesn't: the bridge can record a question the sim asks within the frame.

## D022 The battle ends while a replacement for a [Trigger]'s removal still waits

- **Kind:** `rule_fix`. **Status:** approved by Zach on 2026-11-25. **Cards:** a [Trigger] that removes a Character, here OP06-058 Gravity Blade Raging Tiger, against two replacements that cover it, here two OP17-045 Kyos.
- **What the sim does.** When the first replacement is declined, the sim finishes the [Trigger] and ends the battle at once, although the second replacement is still waiting for the same removal. The second replacement is then asked in the main phase, with no attack, the [Trigger] card already in the trash, and the battle's power boosts gone. The 1,000 recorded games show it 3 times: game 122 moves 158 to 162, game 517 moves 83 to 88 and game 543 moves 125 to 130.
- **What the rules say.** CR 8-1-3-4-4: a replacement replaces part of an effect's processing while that effect is still in progress, so the [Trigger]'s effect isn't over until its removal is settled. CR 10-1-5-3: the [Trigger] card is in no area until then. CR 7-1-4-1-1-2 and 7-1-5: the [Trigger] belongs to the Damage Step, and the End of the Battle comes after it. The engine keeps the battle going until the [Trigger]'s effect, waiting replacements included, has resolved.
- **How the replay test excuses it.** Only at a decision where both the recording and the engine are asking the same replacement prompt, and the engine is still using a [Trigger]. The recorded table may show the main phase, no attacker and no defender, the [Trigger] card as the last card of its owner's trash, and each card the engine has boosted for the battle at its power without that boost. Every other field must match. Once the [Trigger]'s effect ends, the engine's battle ends too, and every table after that must match.

## D023 When a just-played Character stops being "sick"

- **Kind:** `reading`. **Status:** approved by Zach on 2026-11-24. **Cards:** every Character.
- **What the rules say.** CR 3-7-4: "Played cards cannot attack on the turn in which they are played unless otherwise specified." The rules don't say when a marker for this should be cleared.
- **What the sim does.** It keeps a Character marked "sick" through the opponent's whole turn, and clears it at the start of its owner's next turn. All 24 saved games show this; 22 of them stopped on it before the engine matched it.
- **What the engine does.** The same as the sim (decided by the lead on 2026-11-14, `core/src/rules/turn.rs`, test `summoning_sickness_ends_at_its_owners_next_turn`). It is rules-equivalent for attacking: a Character can't attack on the opponent's turn anyway, and one played on the opponent's turn (by a [Trigger]) is cleared at the start of its owner's next turn, so it can attack then.
- **What it changes.** The mark reads true on the opponent's turn, in the engine's view and in the table the AI sees, as it does in the sim. An effect that asked "was this played this turn?" on the opponent's turn would need care. No Rocks or Buggy card asks that.
- **How the replay test excuses it.** It excuses nothing. This entry exists so Zach can confirm the reading.

## D024 The trash cards past the tenth of a choice list are face down

- **Kind:** `rule_fix`. **Status:** provisional (written 2026-12-19 from the rules text, the sim's code and 8 recorded games; Zach has not looked at it yet). **Cards:** the effects that choose a card from the trash: ST27-003 Kuzan and OP17-095 Roronoa Zoro.
- **What the sim does.** When an effect asks to choose from a trash of more than 10 matching cards, the sim lays the list out in pages of 10 and turns every card past the first page face down (`decompiled-1.46b/GameplayLogicScript.cs:8820-8870`, `SetFaceUp(false)`). Its table then shows `face_up: false` for those trash cards until the question ends. In the 250 games of Zach's decks it shows in 8: game 804 move 184 (the 11th card of 11), 811 move 265, 824 move 289, 903 move 286, 932 move 273, 1017 move 354, 1024 move 128 and 1047 move 229. In every one the face-down cards are exactly the choice list's cards from the eleventh on.
- **What the rules say.** CR 3-5-2: the trash is an open area, its cards face up.
- **What the engine does.** Every card in the trash is face up.
- **How the replay test excuses it.** Only at a decision whose recorded choice list holds more than 10 cards, and only for the cards of the list from the eleventh on, which must be in the recorded trash and face down there. The engine's table is taken with exactly those cards face down. Every other field, and every other card's face, must match.

## D025 A price that can't be paid in full: cards from the top of the deck, DON!! to return

- **Kind:** `offered_not_allowed`. **Status:** provisional (written 2026-12-19 from the rules text, the sim's code and the card data; no recorded game reaches it yet, and Zach has not looked at it). **Cards:** the cards whose "you may trash N cards from the top of your deck:" is the price of what follows: EB01-051 Finger Pistol and EB04-049 Finger Pistol Yellow Lotus (also as their [Trigger]), EB04-042 Alpha, OP07-079 Rob Lucci (Leader), OP11-098 Blue Hole, OP12-090 Belo Betty, OP15-088 Pirates Docking 6 and ST35-003 Karasu. The cards that trash from the top of the deck as an effect (EB02-046 Hildon, "Then, you may trash 1 card from the top of your deck", a Character's [On Play]; EB06-024 Buggy, whose choice "you trash 3 cards" jumps to a step that ends the ability) are not in it.
- **What the sim does.** `MillDeck` trashes `Min(n, cards in the deck)` (`decompiled-1.46b/GameplayLogicScript.cs:875-879`), and neither `CanUseV3Action` nor `CanUseV3ActionStep` (2633-2860, 3739-4140) looks at the deck for it. So with 1 card in the deck, Lucci's "trash 2 cards" is offered, trashes that card, and the effect goes on. The data shows a price as a step that asks "use this?" (`ConfirmAction`), and the step after it is the trash; or the step asks and trashes; or a choice between Cancel and Mill jumps to it.
- **What the rules say.** CR 8-3-1-3: if some or all of an activation cost can't be paid, it can't be paid at all, and 8-3-1-3-1 makes the effect not activate. A cost is what stands before the colon, and the sim's data models "you may trash 2 cards from the top of your deck: ..." as one. Where the same words are the effect ("Then, you may trash 2 cards from the top of your deck", no colon) CR 8-3-1-3 doesn't apply, and the engine trashes what is there, as the sim does.
- **What the engine does.** It doesn't offer the effect when its price can't be paid: an [Activate: Main] or an Event's [Main] isn't listed, an [On Play] or [When Attacking] isn't queued, and a step that asks "use this?" in an effect already running, such as a [Trigger], is answered no by itself and the effect ends. A deck with exactly N cards can pay, and the player whose deck is then empty loses at the next check (D005), as in the sim.
- **Widened 2026-12-20 for DON!! to return.** A "DON!! -N" price is the same case. The sim asks only whether N DON!! are on the field and not of what kind (`CanUseV3ActionStep` 3903), and only a required first step is looked at when the ability is offered (the bridge's `FirstStepRuns`). So "DON!! -2" behind a "use this?" question (OP10-062, OP10-071, OP07-061), "return 8 of your active DON!!" with none active (OP16-060) and EB05-040 are offered with too few. The engine counts the DON!! the step may name (the target's active, rested or given ones) and doesn't offer, queue or ask an ability whose "DON!! -N" it can't pay. Cards: every card whose step returns DON!!.
- **Widened again 2026-12-20, after the review of wave 2.** (1) "DON!! -N, you may trash N cards from your hand:" is a price of two parts, and a price paid in one part is not paid (CR 8-3-1-3). The data shows it as a required "DON!! -N" step with full targets followed at once by a required step with full targets that trashes the owner's own cards from the hand: OP06-062 Judge, OP09-072 Franky, OP09-078 Gum Gum Giant, OP18-070 Tom and ST34-004 Linlin, and each says "DON!! -N, you may trash N cards from your hand:". The other four carry `HandXOrMore` on the DON!! step and so the sim already stops them; Judge's data lacks it, so the sim returns the DON!! and then trashes nothing. The engine doesn't offer or queue Judge with fewer than two cards in the hand, and once its DON!! is returned the trashing has no Cancel. (2) What a forced opponent returns or trashes ("your opponent returns 4 DON!!", OP02-085, OP14-065, OP15-059, OP16-074) is the opponent's, so it is no price of the owner: the owner's DON!! are never counted for it. (3) The same price on a [Counter] Event of the hand (OP09-078): the sim lists it with too few DON!! to pay.
- **Also 2026-12-20, after the second review.** A card on the field that rests itself as its price ("You may trash 1 card from your hand and rest this Stage", OP07-058 Isle of Women) and whose data asks no active card (the only such card of 1.46b; OP08-046's step is no [Activate: Main]): the sim lists it again once it is rested, and takes another card for it. CR 8-3-1-3: a rested card can't pay "rest this card". OP08-069 has the same price in its text as the five cards above ("DON!! -N: you may trash 1 card from your hand"), in another shape (the trashing step isn't required); its engine behaviour is right with 0, 1 and 2 other cards in hand, and it needs other pieces before it is played.
- **Also 2026-12-20, after the third review (OP10-039).** An Event that trashes itself in its first step, where that step asks for a type of the Leader ("If your Leader has the {ODYSSEY} type", OP10-039; the only Event of 1.46b with that shape), is skipped whole by the sim when the Leader has another type: no DON!! is rested, the Event stays in the hand and is offered again, and the later steps run. Games 1141 move 62 and 1176 move 81 show a Jinbe deck doing it (the Event in the hand before and after, 6 active DON!! before and after); the sim lists it in 1153 as well. CR 8-3-1-3: its cost is paid whatever the condition says, and a used Event is then in the trash, so the engine no longer offers it to a Leader without the type (an {ODYSSEY} Leader still gets it, and it is trashed). The replay test reads the Leader's types from the table and the card's data, the same way as for the prices above: a listed use is excused when the Leader has none of the types the first step asks for, and a recorded use ends the replay as "left the rules" (the two games above). The sim's game after that use is not the engine's, since the Event is free there.
- **Also 2026-12-20, for a look into the trash that is the price (wave 4, by shape).** "[Activate: Main] You may place 2 cards with a type including "Baroque Works" from your trash at the bottom of your deck in any order:" (ST38-012 Mr. 4 Babe) has `TrashXOrMore: 2` as its condition, which counts any 2 cards, while its price takes 2 {Baroque Works} ones. With fewer the sim starts the ability, spends [Once Per Turn] (`SetCardAbilityUsed` 770) and ends it at the step that needs them (`TopDeckCountOrMore: 2`, required). The same shape: an [Activate: Main] whose first step looks into the trash, whose next step, required with full targets and with a way out (no `NoCancel`), sends cards of the look to the bottom of the deck. Seven abilities of 1.46b have it: OP05-082, OP10-092, OP12-091 (its condition is its price), OP13-081, ST19-004, ST19-005 and ST38-012. With an empty trash OP13-081, ST19-004 and ST19-005 were offered, asked nothing and used up [Once Per Turn]; OP10-092 with 0 or 1 card was offered and used up too. CR 8-3-1-3: the price can't be paid, so the ability isn't offered. It takes the larger of `TopDeckCountOrMore` and the step's target count, and the cards the look names (a look with no target counts the whole trash). OP07-083 (`NoCancel`), an [On Play], an [On K.O.] and a replacement are other shapes: a price that can't be paid ends them with nothing lost, and they are left as they are.
- **How the replay test excuses it.** The entry counts its price itself, from the number in the card's data and the recorded table's cards, DON!! and deck, and never asks the engine's rule. (a) A recorded [Activate: Main] ability of a card of the field, an Event [Main], or a [Counter] Event of the hand in the Counter Step with no effect asking, listed where the price is short in the recorded table and in the engine's table alike (cards from the deck, DON!! to return, cards from the hand for a price that starts with "DON!! -N", or "rest this card" for a card that is rested): the engine doesn't list it. Playing a Character from the hand is never excused. (b) A pick of such a listed move that the sim opens and the player cancels at once, with the table two decisions later equal to the table now, is skipped with its Cancel (OP16-060 with too few active DON!!: games 7 at 83 and 12 at 143 of the 48). (c) A pick that does anything else with it ends the replay by "left the rules": the sim's game goes on with a price the rules don't allow. That covers EB05-040 used with **no active DON!!**: its first step trashes the Event itself, so after Cancel the table differs (the card is in the trash) although no DON!! was paid, and the sim's game goes on with the Event spent. Not excused yet, because no recording shows them: the question the sim asks for an [On Play] or [When Attacking] price it can't pay.

- **Excused for the look into the trash.** A recorded [Activate: Main] of that shape, listed where the recorded table's trash holds fewer cards of the kind the look names than the price takes (counted by this entry from the card's data and the table's trash, as for the deck and the DON!!), and the engine's table is as short. Of the 2,706 recordings of 1.46b, 27 reach a listing of such an ability that is short of its price. 11 games now end by this price (835, 954, 994, 1072, 1265, 1349, 1405, 1431, 1462, 1473, 1929); the total of games that stop rises by only 9, because games 954 and 1929 already stopped later, at D026 and D028. The other games go on as before, and the tested list is the same.

- **Update 2026-12-21 (rec-fix 6).** The "[On Play] or [When Attacking] isn't queued" case of the widening above, for a price of "DON!! -N" behind a "use this?" question, is the replay's D071; the Event of the hand whose cost is only in its first step (EB04-060) is D070.

## D026 The battle goes on after an attacker trashed itself for its own [When Attacking] effect

- **Kind:** `left_rules`. **Status:** provisional (written 2026-12-20 from three recorded games, the rules text and the sim's code; Zach has not looked at it). **Cards:** OP13-053 Marshall D. Teach, the only card of 1.46b whose [When Attacking] effect trashes a Character of its owner's that may be itself. Games 954 move 131, 972 move 172 and 1067 move 55 show it.
- **What the sim does.** When an effect trashes a Character of the effect's own player, it never marks the combat as ended, even if that Character is the attacker or the card being attacked (`TrashCard`, `decompiled-1.46b/GameplayLogicScript.cs:2204-2250`: `bEndedCombat` is set only in the branch for the opponent's Characters). Teach trashes himself for his own price, and the battle goes on without an attacker: the opponent is asked for a Blocker, counters are played, and the result is "Attack Fails" (game 954 moves 130 to 132, with the table's attacker still the trashed Teach).
- **What the rules say.** CR 7-1-1-4, 7-1-2-3 and 7-1-3-1-3: if, at the end of the Attack Step, the Block Step or the Counter Step, the attacking card or the target card has moved areas, the battle goes straight to its end. An attacker in the trash can't be blocked or countered against.
- **What the engine does.** It ends the battle when the attacker has left the field, whoever's effect moved it. The attack ends there, and the turn player is asked for the next move.
- **How the replay test excuses it.** Only at a decision where the recorded table is in a battle whose attacker is OP13-053, in the trash of its owner, whose [When Attacking] step trashes a Character of its owner's, and the engine has ended the battle with the same card in the same trash and the same players and turn in both tables. The replay of that game stops there and reports "left the rules", since the sim's battle has decisions the engine never asks. Another way for an attacker to leave, or the card being attacked leaving, is not covered here.

## D027 A step that must be done in full is not done when fewer cards are chosen than it asks for

- **Kind:** `left_rules`. **Status:** provisional (written 2026-12-20 from five recorded decisions, the rules text and the sim's code; Zach has not looked at it). **Cards:** OP12-046 Zephyr and OP11-083 Caribou, whose [On Play] says "Trash 2 cards from your hand". Games 961 move 100, 827 moves 81 and 158, 949 move 195 and 1021 move 175 show it. Other cards of 1.46b have the same shape (a required step with no Cancel that takes 2 or more cards from the hand or the deck: "Draw 2 cards and trash 2 cards from your hand", "place 2 cards from your hand at the bottom of your deck"), and the same excuse covers them. With them a hand holds fewer cards than they take only when the deck was too short to draw.
- **What the sim does.** A step the data marks required, with no Cancel, ends the whole effect when its cards are not all chosen (`V3NextStep`, `decompiled-1.46b/GameplayLogicScript.cs:17326`). With one other card in the hand the player picks it, is offered "Done choosing", and the card stays in the hand: nothing is trashed.
- **What the rules say.** CR 1-3-2: when an effect can be done in part, the player does as much of it as they can. One card in the hand is trashed.
- **What the engine does.** The same choice and the same "Done choosing", and then the chosen card is trashed. A price ("You may trash 2 cards from your hand: ...") stays all or nothing: a step with a Cancel, or one that follows the action's "use this?" question (OP17-077, OP17-078), still ends the effect when it is short.
- **How the replay test excuses it.** Only at a decision where the move before pressed a button, the effect it ended is a step of this kind (required, no Cancel, no "use this?" before it, 2 or more cards asked), fewer cards than that were chosen, they are all in the hand of the player in the recorded table and not in the engine's hand, and the two tables are the same without them. The replay of that game stops there and reports "left the rules", since the sim's game goes on without the cards.

- **Update 2026-12-21 (wave 5).** OP11-072 Charlotte Mont-d'or is the same shape: "Your opponent places 2 cards from their trash at the bottom of their deck. Then, add 1 card from the top of your Life cards to your hand." The step that places them is `Required` with no Cancel and 2 targets, and it is not a price (the colon stands after "DON!! -1, You may rest this Character"). With 1 card in their trash the engine places that one (CR 1-3-2). With 0 cards the sim ends the effect at that step; the engine goes on and takes the Life card, because the clause before "Then" can't be resolved and the one after it still can (CR 4-10-2, which decides this case; CR 8-3-1-3 does not apply, the price being the DON!! and the rest). No recording has it, so nothing is excused yet.

## D028 A price in DON!! is paid in full: the sim's Select button after the first DON!!

- **Kind:** `left_rules`. **Status:** provisional (written 2026-12-20 from the sim's code and the recorded games of that day; Zach has not looked at it). **Cards:** every card whose step is "DON!! -N", 85 in the freed ones; OP18-075 Thousand Sunny is the one whose price is required without full targets.
- **What the sim does.** After the first DON!! of "DON!! -2" there is no Cancel (`V3StepCantCancel` 32989). When no DON!! of the kinds it scans for is left (it walks the Characters and the cost area, never the Leader), or when the price is only `Required` without full targets, `PopulateV3Choice` shows a Select button (`SelectAttachedDon`, 33150-33163). Pressing it runs `V3NextStep` (17326): a required step with targets still to pick finalizes, so the effect ends with one DON!! returned, the rest of it not done and its log line not written.
- **What the rules say.** For a price ("DON!! -2" before a colon), CR 8-3-1-3: a cost that is paid in part is not paid, and the effect doesn't happen. Where the same words are the effect itself (OP16-074's "your opponent returns 1 DON!!", the only stop in the 48 games, game 16), CR 1-3-2: as much of it as can be done is done, and the engine asks for what is there.
- **What the engine does.** The player is asked for every DON!! of the price, one at a time, and the effect goes on only then. There is no Select button, and no Cancel after the first. Every DON!! on the field may be chosen, a Leader's too.
- **How the replay test excuses it.** The recording lists `SelectAttachedDon` or `SelectOptionalReturnDon` at a decision where its table and the engine's show the same effect at the same step, that step returns DON!!, and the sim's own conditions for the button hold in the recorded table: a price that is only required shows it while targets remain, and a price with full targets only when it has no way out (a DON!! was returned already, or the step says `NoCancel`) and none of the DON!! the step scans is left (the cost area's and those given to Characters, never the Leader), and something is still to be returned: fewer DON!! were picked than the step asks for. The replay of a game that presses it stops there as "left the rules".

## D029 Only a player's own DON!! can be returned or set active

- **Kind:** `left_rules`. **Status:** provisional (written 2026-12-20 from the sim's code and the 1.46b games recorded that day; Zach has not looked at it). **Cards:** OP10-062 Viola and OP10-071 Doflamingo ("DON!! -1" from "your field", whose target does not say "your own"), OP13-037 Zoro ("set up to 1 of your DON!! cards as active", the same). OP09-076 has the same data and is not freed.
- **What the sim does.** The step lights up the other player's DON!! too. A click on one counts as a pick: `AttemptAddTargetV3` 17397 counts it, calls `CheckDonReturnedActions` with the running total (so the "a DON!! was returned" abilities start) and returns nothing, because `ReturnSpecificDonCard` 17968 acts on the acting player's DON!! only. The price is paid, with nothing returned. `Activate` (1619) sets one of the acting player's DON!! active whichever was clicked.
- **What the rules say.** Each text says "your DON!!" or "your field": CR 8-3-1-3 and 6-5-5 give a player no way to return or set active the other player's.
- **What the engine does.** It offers the player's own DON!! only.
- **How the replay test excuses it.** The recording lists a click on a DON!! card of the other player's, by the recorded table's DON!! cards, at a step of "DON!! -N" or "set active" whose first target names no side and allows that DON!! (an active one only if the target doesn't say rested only, and the reverse; one given to a card only where the target takes given DON!!), with the engine at the same step of the same card. The replay of a game that presses one stops there as "left the rules".

## D030 A DON!! given to a card is one that is not held first

- **Kind:** `reading`. **Status:** provisional (written 2026-12-20; Zach has not looked at it). **Cards:** OP07-026 Jewelry Bonney, the only card of 1.46b that holds a DON!! (OP10-033 and OP15-023 also do and need other pieces).
- **What the sim does.** It gives a card the first active DON!! of the cost area, held or not (`AttachActiveDon` 10729, `PlayerState.FirstAvailableDon`), and a rested one given by an effect the first rested one (`FindRestedDon` 10656). Whether a hold is lost then depends on the order of the DON!! in the cost area.
- **What the engine does.** The engine keeps how many of the active and the rested DON!! are held, not which ones. A DON!! is given, rested or paid from the ones that are not held first, as the rules let the player choose and a player would choose. The hold ends when the DON!! is given or returned (the sim's `ResetCardEffects` 12225).
- **A hold and a pick.** When the player picks a free rested DON!! to set active, a held one wakes first (25947), as the engine's `activate_one_don` does, and stays held. It never costs the player anything: this turn one DON!! more is active either way, and in their next Refresh Phase the held DON!!, awake, loses its hold while the free one untaps, so both are active. Had the free one woken, the held one would have stayed rested through that Refresh Phase.
- **What it changes.** After OP07-026 held a DON!!, the sim may lose the hold where the engine keeps it. No other card of the freed ones holds a DON!!.
- **How the replay test excuses it.** It excuses nothing. This entry exists so Zach can confirm the reading.

## D031 An [End of Your Turn] effect of a Character that has left the field does not start

- **Kind:** `reading`. **Status:** provisional (written 2026-12-20; Zach has not looked at it). **Cards:** every [End of Your Turn] ability of a Character whose ability that needs another to leave first, such as EB01-022 Inazuma, OP18-024 and ST11-002, when an earlier [End of Your Turn] effect removes them.
- **What the sim does.** `ClearInvalidV3` (34553-34600) drops a waiting [On Play], [When Attacking] and the like once its Character has left the field, but has no case for [End of Your Turn] in the V3 data: the effect of a Character that left still starts (`CheckEndOfTurnActions` queues them all at once, 24965-24989).
- **What the rules say.** CR 8-1-3-1-3: an automatic effect doesn't activate if its card has left the area it needs to be in.
- **What the engine does.** It drops the waiting [End of Your Turn] of a Character that has left, and the waiting "a DON!! was returned" effect of one too (`drop_invalid_pending`).
- **How the replay test excuses it.** It excuses nothing. A recording that shows it stops the replay for Zach to see.

## D032 A button of an effect that has ended stays on the sim's screen

- **Kind:** `picked_no_effect`. **Status:** provisional (written 2026-12-20 from the 48 games recorded that day; Zach has not looked at it). **Cards:** every effect that ends on a question: the 311 times it began in the 48 games, the effect before it was OP08-039 (76), OP09-029 (71), OP07-021 (67), OP11-021 Jinbe (44), OP18-031 (21), OP14-022 (11), ST24-003 (10), OP18-033 (8) or ST11-002 (3). The entry doesn't name them: it reads the decisions.
- **What the sim does.** After an [End of Your Turn] effect has ended, the buttons of its last question stay on the screen: a target pick's Select button (`SelectFriendlyTargets`, and `SelectEnemyCharacters` after OP16-073 Borsalino's [End of Your Turn]: game 182 of the 1,200 of 2026-12-20, decisions 201 to 205), a choice's two buttons (`V3Choice`), or the "use this?" question's (`Cancel`, `UseV3OnPlay`). They stay in EndingTurn, and then in the next turn's PlayerTurn_Start, PlayerTurn_StartWait, PlayerTurn_Untap and PlayerTurn_DrawCard, until the Main Phase. The recorder sees an action there, so it writes a decision with no effect and those buttons as the options (20/13 to 20/16, 31/5 and 31/6, 21/30, 0/139 to 0/142). Pressing one changes nothing, and the sim says so at the next decision (`last_noop`). In the 48 games the lone Select button alone is 1,308 decisions, and every one is forced, follows a decision that listed the same button, and is followed by a decision whose `last_noop` is true.
- **What the rules say.** Nothing is decided in those phases: CR 6-2 to 6-4 run by themselves, and CR 6-6 ends the turn when no effect waits.
- **What the engine does.** It goes through the End Phase and the Refresh, Draw and DON!! Phases by itself and asks nothing there.
- **How the replay test excuses it.** It skips a recorded decision that has no effect and no waiting effect, in one of those five phases, whose every option is one of those four buttons that the decision before listed too, with the engine resolving no effect, in no battle and with no effects to order, at the Main Phase of the turn the recording is at (or of the next one, while the recording is still at the end of its turn), and the next decision saying the press changed nothing. If the press did change something, the table of the next decision that is compared shows it, as it does for every difference. The report counts each skipped decision under D032.

## D033 The battle is over as soon as the effect that took away its attacked card ends

- **Kind:** `rule_fix`. **Status:** provisional (written 2026-12-20 from a recorded game, the rules text and the sim's code; Zach has not looked at it). **Cards:** a Character of the defender's whose [On Your Opponent's Attack] effect trashes itself while it is the attacked card (ST24-002 Kid & Killer, which trashes itself to set a DON!! active), when another [On Your Opponent's Attack] effect of the same attack still waits. Game 27 of the 2026-12-20 recording (decisions 205 to 208) shows it, with two copies of the card.
- **What the sim does.** `TrashSelf` of a card that is the attacker or the attacked one sets `bEndedCombat` (`decompiled-1.46b/GameplayLogicScript.cs:1272-1280`), and the effect's end then ends the battle (`ResolveActionAndEndCombat`, 17028) at once, whatever else waits. The next waiting effect, the other copy's, is asked in the main phase with no attacker and no target in the table.
- **What the rules say.** CR 7-1-1-4: the attack's [On Your Opponent's Attack] effects all resolve in the Attack Step, and only at the end of it does the battle go to its end if the attacking card or the target has moved areas.
- **What the engine does.** It keeps the attack in the table until the waiting effects of the Attack Step have resolved, then ends the battle. The questions, the picks and the tables after the last effect are the same.
- **How the replay test excuses it.** Only at a decision where both tables ask the same step of an [On Your Opponent's Attack] card, the engine's attack still stands (before the Block Step) with its attacker or its target off the field, and the recording shows the main phase with no attacker, no target and no battle power. Everything else in the two tables, the engine's with the battle power taken out, must be equal.

- **Update 2026-12-21 (rec-fix 6, run 4 game 150, decision 99).** The same sim behaviour in the Counter Step: a Counter Event K.O.'s the attacking (or the attacked) Character, whose [On K.O.] is then asked in the main phase with no attacker and no target, while the engine's Counter Step stands with the effect on top (OP14-111 Perona, K.O.'d by EB01-010). The test excuses it when the asked card is the attack's own attacker or target, lies in the trash, has an [On K.O.], and the two tables are equal but for the phase, the attacker, the target and the battle power.

## D034 The attacked card listed as its own Blocker

- **Kind:** `picked_no_effect`. **Status:** provisional (written 2026-12-20 from a recorded game, the rules text and the sim's code; Zach has not looked at it). **Cards:** a Character with [Blocker] that is active while it is the attacked card: OP09-032 Donquixote Rosinante, whose [On Your Opponent's Attack] sets himself active. Game 235 of the 300 games recorded that day (decisions 202 to 205) shows it.
- **What the sim does.** `CardCanBlock` counts the attacked card among the Blockers (`decompiled-1.46b/GameplayLogicScript.cs:13820-13826`), so the Block Step is asked, and lists it. A click on it does nothing (`!(go_Clicked == go_Defender)`, 13836), and the sim says so at the next decision (`last_noop`).
- **What the rules say.** CR 10-1-4-1: [Blocker] can be activated when one of your **other** cards is attacked, and the [Blocker] card takes that card's place.
- **What the engine does.** It doesn't offer the attacked card. With no other Blocker it goes on to the Counter Step.
- **How the replay test excuses it.** Only a click on the attacked Character itself, in the Block Step of both tables, when the Character is active in both, its effects aren't negated, and it has a [Blocker] of its own. The press of it is skipped when the next decision says it changed nothing and shows the same table.

## D035 The defender's counter window shown to the attacker

- **Kind:** `left_rules`. **Status:** provisional (written 2026-12-20 from a recorded game, the rules text and the sim's code; Zach has not looked at it). **Cards:** a replacement effect of the attacking player that answers what a [Counter] Event of the defender would do: OP13-017 Monkey D. Dragon against OP10-040. Game 152 of the 300 games recorded that day (decisions 148 to 150) shows it.
- **What the sim does.** The defender's Event would K.O. a Character of the attacking player, who may replace that. Before the sim asks, it gives the attacking player the Counter Step's window, with "Resolve" and the counters of their own hand. A counter pressed there is discarded, and its power counts for the attacked card.
- **What the rules say.** CR 7-1-3: in the Counter Step, the player being attacked may use counters. The attacking player has none.
- **What the engine does.** It asks the attacking player at once whether to use the replacement.
- **How the replay test excuses it.** The recording shows the Counter Step's window with the attacking player to act, while the engine asks that player whether to use a replacement effect that the recording asks one decision later, with the same attacker, the same target and the same DON!! in both tables. The replay of the game stops there as "left the rules".

## D036 A gift "until the end of your opponent's next turn" made in the opponent's own turn

- **Kind:** `rule_fix`. **Status:** provisional (written 2026-12-20 from the rules text, the cards' words and the sim's code; Zach has not looked at it, and no recording has a card that does this). **Cards:** the 28 whose words say "until the end of your opponent's next **turn**" (the list `GIFT_UNTIL_NEXT_TURN`, checked against their texts by a test; wave 4 added EB02-011, EB02-041, OP08-088, OP10-093, OP11-034, OP11-077, OP13-120, ST14-004, ST14-008, ST14-011 and ST14-016, which give a cost or a "cannot be rested"): EB02-010, EB02-060, OP08-014 Wapol, OP08-095, OP08-103, OP09-013 Yasopp, OP09-068, OP09-084, OP10-099, OP11-119, OP12-101, OP13-026, ST13-007, ST13-010, ST13-014, ST22-012, ST22-015. Only OP09-013 (played by EB05-004 Baby 5's [On K.O.] in the opponent's turn) can give it in the opponent's turn today. The cards that say "until the end of your opponent's next **End Phase**" (EB03-037, OP12-009, OP16-009, OP12-012 and the others) and "until the start of your next turn" are right in the sim and unchanged: they end with the End Phase that comes first, also when given in the opponent's turn. The data has one field for both wordings, so the engine names the cards that say "turn".
- **What the sim does.** `FinalizeEndTurn` clears `cardPowerToOppTurnEnd` and `bBlockerToOppTurnEnd` of a card whose owner's turn isn't the one ending (`decompiled-1.46b/GameplayLogicScript.cs:24645, 24672, 24804, 24828`), so a gift made during the opponent's turn ends with that very turn.
- **What the rules say.** The words say the opponent's next turn. Given in the opponent's turn, "next" is the one after the running turn, as D014 reads it for the lock. CR 6-6-1-2 (effects that last until the end of a turn end then).
- **Widened 2026-12-20 for cost and "cannot be rested".** `ChangeCostToOppEnd` ends like the power and the [Blocker] (`iCostChangeToOppEnd` is cleared at the end of any turn that isn't its card's owner's, 24648), and `CantRest` at the end of its card's owner's turn (24768), so given in the owner's own turn it ends with that turn. EB02-011 Arlong and OP11-034 Hatchan say "until the end of your opponent's next turn" and can be played in the marked card's own turn (Perona's [On K.O.] plays Arlong in the opponent's turn): the mark then lasts through that player's following turn too. The cards that say "End Phase" (OP13-032, OP14-033, OP14-069, OP15-029, OP18-118, ST32-002, EB03-017) end with the running turn, as in the sim.
- **What the engine does.** A gift of one of those cards made in the turn of the card's owner's opponent waits and ends at the end of the next turn that isn't the owner's, so it lasts through the opponent's following turn. A gift made in its owner's turn ends with the opponent's next turn, as in the sim. Several gifts add up, each with its own end.
- **How the replay test excuses it.** It excuses nothing yet: no recording has such a gift. A recording that does will stop at the end of that turn with a power or a [Blocker] the sim has already ended.

## D037 A price of "DON!! -N" whose step also asks for N on the field

- **Kind:** `rule_fix`. **Status:** provisional (written 2026-12-20; Zach has not looked at it). **Cards:** OP09-072 Franky, the only card of 1.46b with `DonXOrMore` and `DonMinus` in one step ("[On Play] DON!! -2, You may trash 1 card from your hand: Draw 2 cards").
- **What the sim does.** `CanUseV3ActionStep` is asked again after every DON!! is picked (17397, 33093) and once more when the step runs (737), when the DON!! have already gone back to the DON!! deck. With 2 DON!! on the field one goes back and the effect ends; with 3 both go back and it ends, with no trash and no draw; with 4 it works.
- **What the rules say.** The text names no such limit: the price is "DON!! -2", and CR 8-3-1-3 asks only that it can be paid, with 2 DON!! on the field.
- **What the engine does.** It asks the count once, before the first DON!! goes back. With 2 or more on the field the price is paid, the card is trashed and 2 cards are drawn.
- **How the replay test excuses it.** It excuses nothing yet: the card is played from the hand, which needs 4 DON!!, so a recording reaches the difference only when another effect plays it.

## D038 The way out of the second part of a price of two parts, which the sim's data leaves open

- **Kind:** `left_rules`. **Status:** provisional (written 2026-12-20 from 19 recorded games, the rules text and the sim's code; Zach has not looked at it). **Cards:** OP06-062 Vinsmoke Judge, the one card of 1.46b whose "DON!! -1, you may trash 2 cards from your hand:" has a hand step without `NoCancel` (OP08-069, OP09-072, OP09-078, OP18-070 and ST34-004 say it in their data).
- **What the sim does.** After the DON!! of the first part is returned, the step that trashes the 2 cards lists Cancel, because only the step that returns the DON!! says it has no way out (`V3StepCantCancel` 32978-32994, `PopulateV3Choice` 33005-33008). Nineteen recorded games reach it, 10 at 146, 31 at 83, 62 at 49, 107 at 136, 123 at 190, 124 at 66, 133 at 91, 219 at 124, 270 at 49, 281 at 106 and 288 at 76 among them: 9 players pick a card and 10 press Cancel, and the sim's game goes on with the DON!! gone, nothing trashed and nothing played. (Eleven more games list it: 4 are stopped by an opening D041 first, 7 earlier by other entries.)
- **What the rules say.** CR 8-3-1-3: a cost paid in part is not paid. The text is one price of two parts, as D025 reads it, so the second part has no way out once the first is paid.
- **What the engine does.** It lists the cards to trash and no Cancel, as for the five cards above.
- **How the replay test excuses it.** The recording lists Cancel at a step that trashes the owner's own cards from the hand right after a "DON!! -N" step, whose data doesn't say `NoCancel`, with the engine at the same card and step: the missing Cancel is not held against the engine, and the engine must not offer it there. The hand cards listed with it say that it is this step and not another ability's of the same index (Judge's [Activate: Main] has a step 1 too). A recorded pick of Cancel stops that game's replay as "left the rules".

## D039 A replacement whose DON!! price can't be paid is listed in the order question

- **Kind:** `offered_not_allowed`. **Status:** provisional (written 2026-12-20 from one recorded game, the rules text and the sim's code; Zach has not looked at it). **Cards:** P-111 Nico Robin, the only replacement of 1.46b whose first step rests a DON!! and says `AvailableDon` in its data ("you may rest 1 of your DON!! cards instead"). Game 137 of the 2026-12-20 recording, decision 138, shows it.
- **What the sim does.** It queues the replacement when its card and timing match, and asks the owner which of two waiting ones goes first (`CreateActionChoices` 32507). The DON!! is looked for only when the click starts it (`CanUseV3ActionStep` 3991, `V3ActionDonToTap` 3763): with no active DON!! nothing starts, the removal goes on, and the next effect, the removed Character's [On K.O.], is asked at once. In game 137 the owner had 0 active DON!!, the order question listed two Nico Robins, and the click led straight to Franky's [On K.O.].
- **What the rules say.** CR 8-1-3-4-5: a replacement that can't be carried out can't be used, and CR 8-3-1-3: neither can a cost that can't be paid. With no active DON!! there is nothing to ask.
- **What the engine does.** It doesn't list the replacement, and asks no order question: the removal goes on.
- **How the replay test excuses it.** The recording asks an order question that lists only replacements of this kind, the owner has no active DON!! in the recorded table, and the click starts no effect of the card it clicked (the next decision's effect is another card's, or none): that one decision is skipped and counted. D039 never excuses the engine's list: if the engine offers the replacement there, the test fails.

- **Update 2026-12-21 (wave 6, check 1.7).** The same for every replacement whose price is in the open and can't be paid: DON!! to return when none is on the field (EB04-030 Kaido, EB04-031 King, OP18-068 Senor Pink), fewer than 3 cards in the trash (OP14-092 Mr.3), no Life card (ST20-002 Cracker), no active Leader or Stage named [Shirahoshi] or [Fish-Man Island] (OP11-110 Fukaboshi). Every waiting replacement listed must be one of these. A price of hand cards is D016's.

## D040 An [On K.O.] effect that the sim starts one frame after the Counter Event that K.O.'d its card

- **Kind:** `left_rules`. **Status:** provisional (written 2026-12-20 from four recorded games and the sim's code; the rules reading is Zach's to decide). **Cards:** every Character with an [On K.O.] effect that a [Counter] Event K.O.s: the recorded ones are OP06-027 Gyro, OP14-088 Miss Merry Christmas (Drophy), P-072 Ryuma and P-146 Marianne (games 276 at 112, 284 at 227, 60 at 87 and 50 at 248). In all four the K.O.'d card is the attacker's, and the Event is the defender's.
- **What the sim does** (read in 1.46b, not run). When the Event ends (`FinalizeV3Action` 17034), `ResolveAction` (14891) queues the [On K.O.] (`ResolvePendingKOs` 14829, `QueueUpOnKOActions` with `bDontResolveEarly`) and, the defender being the acting player, calls `NoBlocker` (14964), which puts ResolveAttack up. `Update` (34938) runs `CheckPendingActions` every frame; with one effect waiting it calls `StartUsingAction(0)` (34842), `CheckForV3ControlFlip` (33204) sees that the effect's owner is not the acting player, and `BeginOpponentV3Action` (33214, 11047) makes the attacker the acting player, queues the effect again and returns. That frame leaves ResolveAttack up with no effect running: it is the recorded decision (the window of D035, shown to the attacker). The next `CheckPendingActions` finds the owner acting and starts the effect (33266), whatever was pressed, and when it ends (14954) the acting turn goes back to the defender. Our bridge plays one action per frame and does not look at the pending effects in the Counter Step (`ActionEnumerator.cs`), so it acts in that frame: a Counter card (game 284, the attacker's P-096 at 227, the effect at 228) or ResolveAttack (games 50, 60 and 276: the battle ends first, and the effect is asked in the Main Phase after "Attack Fail").
- **What the rules say.** CR 7-1-3-1: in the Counter Step only the attacked player acts, so the window shown to the attacker is not a decision of the rules (as D035 says of the same window). CR 8-6-3: an effect whose timing is met by activating a card can be activated after the resolution of that card's effect, and CR 10-2-17-1: the [On K.O.] effect resolves while the card is in the trash. So the effect is asked once the Event has ended, before anything else is done in the Counter Step. Whether that is right for the engine is Zach's to decide.
- **What the engine does.** It asks the [On K.O.] effect as soon as the Event's effect has ended, in the Counter Step, and offers no decision before it.
- **How the replay test excuses it.** At a decision where the recording is in the Counter Step with no effect and shows the attacking player ResolveAttack (D035's window), the engine is in the same step with an effect running, and that effect is the [On K.O.] of a card that stood on the field at the decision before, while a [Counter] Event of the other seat was resolving, and is in a trash now, and the recording asks that card's effect at the very next decision, and both players' tables are equal in the two (an engine that carried the defender's effect out wrongly, with another Character K.O.'d or another DON!!, is not this case), the replay of that game stops and reports "left the rules". A card K.O.'d by anything else, one in the trash before, or an effect asked only later is not this case.

## D041 An [On Play] of a price of two parts that the hand can't pay

- **Kind:** `left_rules`. **Status:** provisional (written 2026-12-20 from four recorded games, the rules text and the sim's code; Zach has not looked at it). **Cards:** OP06-062 Vinsmoke Judge, whose [On Play] is "DON!! -1, you may trash 2 cards from your hand:" with no `HandXOrMore` in its data (the same words on OP08-069, OP09-072, OP09-078, OP18-070 and ST34-004 carry it, and the sim stops them). Games 94 at decision 55, 170, 221 and 293 show it, each with one card in the hand.
- **What the sim does.** It queues the [On Play] and asks for the DON!! (`CanUseV3Action` 2633-2860 and `CanUseV3ActionStep` 3739-4140 look at the hand for neither step): the DON!! is returned, and the hand step then offers Cancel and the one card there is. D025 says the engine doesn't offer or queue Judge with fewer than 2 cards in hand, and "no recording shows" the [On Play] case: these four do.
- **What the rules say.** CR 8-3-1-3 and 8-3-1-3-1: a cost that can't be paid in full is not paid, and the effect doesn't activate.
- **What the engine does.** It doesn't queue the effect: the owner is at the Main Phase with the Character played.
- **How the replay test excuses it.** At a recorded decision where an [On Play] or [When Attacking] effect stands at its "DON!! -N" step with nothing chosen yet, the next step of that ability trashes more cards from the hand than the recorded table's owner holds, and the engine runs no effect: the replay of that game stops and reports "left the rules". It stops even where the player cancels, since the later decisions are not compared in any case.

## D042 The redirect that can be declined after it was paid for

- **Kind:** `offered_not_allowed`. **Status:** provisional (written 2026-12-20 from the rules text, the cards' words and the sim's code; excuse written 2026-12-21 from the 900 games recorded then; Zach has not looked at it). **Cards:** EB01-038 Okama Way, OP14-060 Donquixote Doflamingo and OP16-080 Marshall D. Teach (ST37-012 Chaka & Pell has no choice: it picks itself).
- **What the sim does.** The step that changes the attack's target has `NoCancel` but not `FullTargetsRequired` (`V3StepCantCancel` 32978, `PopulateV3Choice` 33005), so after the price (the DON!!, the trashed card) the player may press Select with nothing chosen and the attack stays as it was. ST36-005 has the same effect with `Required` and `FullTargetsRequired`.
- **What the rules say.** The words force it: "Select your Leader or 1 of your Characters", "Change the target of that attack to this Leader or to one of your ... Character cards". CR 8-3-1-3: a price is paid for the effect, not for nothing, and CR 8-4-4-1: when the number to choose is given the player chooses as many as they can, and 0 only where the words say "up to", which these three cards do not.
- **What the engine does.** After the price the choice has no Select and no Cancel: a card must be picked. Where no card can be (Okama Way with no Character) Select alone is shown, as the sim does when nothing is left to choose.
- **How the replay test excuses it.** The recording lists the Select button (`SelectFriendlyTargets`, choice 0) at a step with `BecomeDefenderCharacter` and `NoCancel`, not `Required` and with no `FullTargetsRequired` (EB01-038 step 3, OP14-060 and OP16-080 step 1), and the engine, at the same card and step, lists only the cards to pick: the listing is not held against the engine, which must not list it where a card can be picked (Select alone, with no card to pick, is the engine's too). A recorded press of the button, with nothing chosen, stops that game's replay as "left the rules": the sim's attack stays as it was. In the 900 games recorded on 2026-12-21 the recordings list it 341 times and 331 games reach it in the replay (OP14-060 and OP16-080), 268 of which press it and stop. ST36-005's step is `Required` with `FullTargetsRequired` and is not this case.

## D043 A counter given before a redirect stays with the card it was given to

- **Kind:** `rule_fix`. **Status:** provisional (written 2026-12-20; the ruling is Zach's). **Cards:** EB01-038 Okama Way, the only redirect that can happen in the Counter Step.
- **What the sim does.** `iCounterAmount` is one total added to `go_Defender` at the damage, so after "Change the attack target" in the Counter Step the power given by earlier counters counts for the new card (D009).
- **What the rules say.** CR 7-1-3-1-1 gives the power to a card "during that battle": the card the counter was used for. A new target is a new card in the same battle, and the old one keeps what it was given. No official Q&A in our files says either.
- **What the engine does.** At the redirect the total goes to the old target's power for the battle and the new target starts with none.
- **How the replay test excuses it.** It excuses nothing yet: no recording has Okama Way. A recording that has one after a counter will show the sim's result for the new target's power at the damage.

## D044 A card that can't be rested pays an ability that rests it for nothing

- **Kind:** `offered_not_allowed`. **Status:** provisional (written 2026-12-20; no recording has a "cannot be rested" card yet). **Cards:** the nine that give it (EB02-011, EB03-017, OP11-034, OP13-032, OP14-033, OP14-069, OP15-029, OP18-118, ST32-002) and the cards they mark: every card whose price rests it, such as OP11-025 Ishilly, OP15-059 Amazon, OP11-034 Hatchan and the replacement of OP18-031 Nico Robin ("rest this Character instead").
- **What the sim does.** It hides only an [Activate: Main] with `Active` whose first step rests the card (`CanActivateAction`, CardLogicScript 411). For any other timing the step `RestSelf` is "can't be used" (`CanUseV3ActionStep` 3779), and when the step isn't `Required` it is skipped and the effect goes on: the ability is used for nothing paid.
- **What the rules say.** CR 8-3-1-3: a price that can't be paid in full can't be paid, so the ability can't be activated. A step "Then, rest this Character" that comes after steps asking for nothing (OP08-046 Shakuyaku) is an effect, not a price (CR 8-3-3 and 1-3-2: do what you can), and is only skipped; the data shows a price by a first step, a "use this?", a choice or a required price before the rest.
- **What the engine does.** An ability whose price rests its own card is not offered or queued while the card can't be rested, at every timing and as a replacement. A last step that rests the card is skipped.
- **How the replay test excuses it.** It excuses nothing yet: no recording has such a mark. The first one that does shows the sim listing or starting the ability the engine doesn't offer.

## D045 A cost gift "until the end of your opponent's next turn" is dropped at the end of its owner's turn when a cost change "during this turn" is on the card

- **Kind:** `rule_fix`. **Status:** provisional (written 2026-12-20 from the rules text and the sim's code; OP16-087 Shinobu reaches it in the live version already). **Cards:** a [Kouzuki Momonosuke] given +20 by OP16-087 Shinobu in the same turn as a cost gift to the opponent's turn end (OP08-088 Duval, OP10-093 Homing, OP13-120 Sabo, ST14-016), and a Character with a cost gift that the other player gives -5 in the owner's turn (ST14-007 Nico Robin played there by an effect).
- **What the sim does.** At the end of its owner's turn it clears the "this turn" cost change (`CheckEndOfTurnActions` 24777), and that call (`SetCardCost_Internal` 12882) also sets `iCostChangeToOppEnd` to 0 when the cost change isn't 0. The gift ends before the opponent's turn.
- **What the rules say.** CR 6-6-1-3: "during this turn" ends with the turn, and nothing else. A gift "until the end of your opponent's next turn" stays through it.
- **What the engine does.** It clears the "this turn" change and keeps the other.
- **How the replay test excuses it.** At a decision of the other player's turn where, in the owner's turn before, the owner's own OP16-087 and at least one of the owner's own cost gifts to the opponent's turn end took effect (a question answered with Cancel did not), the engine's cost of a Kouzuki Momonosuke is higher than the recorded one by the amounts of some of those gifts added up, and the tables are equal in everything else, the engine's cost is taken as the recording's. Any other cost difference is a failure: a card of another name, Shinobu's +20 kept too long (20 more), the other player's cards, a turn long before.

## D046 A hit with [Banish] queues no "when you deal damage" effect

- **Kind:** `rule_fix`. **Status:** provisional (written 2026-12-20; nothing is built for it yet). **Cards:** the cards that would read it and are not playable yet: OP03-043 Gaimon, EB06-024, P-117 and OP13-002 (`MyLeaderHit`). No card of wave 4 has such a text.
- **What the sim does.** A [Banish] hit trashes the Life card in `TrashLifeForCurrent` 27017 and returns before the code that queues the hit effects (`QueueUpHitLeaderActions` 28471, `IHitLeader`, `AnyHitLeader`), so none is queued. It queues "your opponent lost Life" once for both cards of a [Double Attack].
- **What the rules say.** CR 10-1-3-1 changes only where the card goes: the damage is dealt, so "when you deal damage" effects activate.
- **What the engine does.** Nothing yet, since no card that reads it can be played. It will queue the effect after a [Banish] hit when the first such card is built.
- **How the replay test excuses it.** It excuses nothing yet.

## D047 A Select pressed with nothing chosen ends the sim's effect, and the engine goes on to "Then, draw 2 cards"

- **Kind:** `left_rules`. **Status:** provisional (written 2026-12-21 from seven recorded games, the rules text and the sim's code; Zach need only confirm the reading of "Then"). **Cards:** OP09-078 Gum Gum Giant ("[Counter] DON!! -2, You may trash 1 card from your hand: If your Leader has the {Straw Hat Crew} type, up to 1 of your Leader or Character cards gains +4000 power during this battle. Then, draw 2 cards."). Seven games show it, n1-93 at 110, n1-133 at 101, n1-150 at 15, n1-186 at 174, n1-269 at 154, n2-213 at 102 and n3-235 at 45: the Leader is OP09-062 Nico Robin, the price is paid, and the player presses Select at the +4000 step with nothing chosen.
- **What the sim does.** The +4000 step is `Required` and `NoCancel` and has a target to choose. Select with nothing chosen runs `V3NextStep` (17326): a required step that still has targets to select ends the whole effect (`FinalizeV3Action`), so the draw of the step after it never happens. The recording has the effect over with the hand and the deck as they were.
- **What the rules say.** "Up to 1" may be 0 (CR 1-3-5-1 and 8-4-4-1), and CR 4-10-2: if the clause before "then" can't be resolved, the clause after it still can. So the 2 cards are drawn, and the engine is right; Zach need only confirm it.
- **What the engine does.** It lets the player choose nothing at an "up to" step, and goes on: the 2 cards are drawn.
- **How the replay test excuses it.** At a decision where the recording has no effect, the move before pressed a Select button at a step that is required, has no way out and asks for a target without "full targets" (a price step such as OP09-072's trash is not this case: the sim offers Select there only with no card left to pick), every later step of that card's ability only draws cards, the engine's hand holds exactly that many cards the recording's does not (they are the top cards of the recording's deck, the first drawn on top), and the two tables are equal without them, the replay of that game stops and reports "left the rules". The cards drawn in the engine are never compared with anything the sim shows.

## D048 An effect of the attacker's card that the sim starts one frame after the defender's [On Your Opponent's Attack] effect ended

- **Kind:** `left_rules`. **Status:** provisional (written 2026-12-21 from three recorded games, the rules text and the sim's code; Zach has not looked at it). **Cards:** the defender's [On Your Opponent's Attack] effect that comes first (EB01-037 Mr. 9, OP14-060 Doflamingo) and the attacker's effect that waits: OP17-012 Blenheim's [On K.O.], K.O.'d by Mr. 9 (game 251 at decision 51), and EB04-035 Hitokiri Kamazo's "when a DON!! card on your field is returned" effect, set off by the attacker's own DON!! return (games n2-169 at 59 and n3-214 at 95, after Doflamingo's redirect).
- **What the sim does.** The same window as D040, in the Block Step. An effect of the attacker's waits in the queue while the defender's effect resolves. When that one ends, `ResolveAction` (14891) in `Attack_WaitOnBlocker`, the defender acting and an effect pending, sets the state to `Attack_BeforeBlocker` (14927), and `CheckPendingActions` hands the effect to its owner one frame later (`CheckForV3ControlFlip` 33204, `BeginOpponentV3Action` 33214). The recorded decision is that frame: phase `Attack_BeforeBlocker`, no effect, the attacker to act with the button of the last question (pressed: the next decision says it changed nothing), and the effect itself is asked at the decision after, still in `Attack_BeforeBlocker`.
- **What the rules say.** As D040: CR 8-6-1 and 8-6-3 ask the waiting effects of the turn player once the effect that was resolving has ended, with nothing between; CR 7-1-2 gives the Block Step to the defender. Whether that is right for the engine is Zach's to decide.
- **What the engine does.** It asks the waiting effect at once, in the Block Step, and offers no decision before it. Its phase is `Attack_WaitOnBlocker`, or `Attack_BeforeBlocker` after a redirect (n2-169 and n3-214), so the left-over decision of the sim has no counterpart.
- **How the replay test excuses it.** At a decision where the recording is in `Attack_BeforeBlocker` with no effect and offers only buttons that the decision before offered, the engine is in the Block Step (`Attack_WaitOnBlocker`, or `Attack_BeforeBlocker` after a redirect) with an effect running, that effect is a card of the other seat than the [On Your Opponent's Attack] effect that was resolving at the decision before, and the recording asks that card's effect at the very next decision, the replay of that game stops and reports "left the rules".

## D049 A Life card turned face up as a price is not turned again when none is face down on top

- **Kind:** `rule_fix`. **Status:** provisional (written 2026-12-21 from the rules text, the Q&A and the sim's code; Zach has not looked at it). **Cards:** the nine that turn Life cards face up as their price: EB01-040 Kyros, EB02-060 Going Merry, OP08-058 Pudding, OP10-099 Kid, OP11-022 Shirahoshi, OP11-117, OP13-109 Bonney, OP13-114 and ST20-001 Katakuri. No recording has one yet.
- **What the sim does.** `FacedownLife` is read once, when the ability is queued or offered (`CanUseV3Action` 2944, `NumTopFacedownLife` 18324). Nothing asks again before the flip (`FlipLifeUp_Internal` 12559 turns the top cards up whether or not they are). Two replacements of OP13-109 queued by one effect (OP06-058, OP08-077) are both asked while the top card is face down: the first turns it up, and the second turns up a card that is up already, and saves its Character too.
- **What the rules say.** The flip is a price (CR 8-3-1: what stands before the colon, or "instead" for a replacement). A price that can't be paid can't be paid at all (CR 8-3-1-3), and a replacement that can't be carried out isn't used (CR 8-1-3-4-5). The official Q&A say it for the top card face up: OP08-058 (Pudding: not when one of the top two is face up) and P-106 (not when the top card is).
- **What the engine does.** The count of face-down cards on top is read again when the effect starts, from a step that only asks too: with fewer than the flip needs, the effect isn't offered, or ends at once. So the second Bonney is not asked and her Character goes, and an [End of Your Turn] Kid queued behind another flip does nothing.
- **How the replay test excuses it.** It excuses nothing yet: no recording has two of these at once. The first that has lists a second "use this?" for the second Bonney, which the engine doesn't, and the matcher is written then, from that table.

## D050 Carrot's ability is not offered when no {Minks} Character lets it do anything

- **Kind:** `offered_not_allowed`. **Status:** provisional (written 2026-12-21 from the rules text and the sim's code; Zach has not looked at it). **Cards:** OP08-021 Carrot ("[Activate: Main] [Once Per Turn] If you have a {Minks} type Character, rest up to 1 of your opponent's Characters ..."), the only playable [Activate: Main] whose one step isn't `Required` and waits for a type in play. No recording has her yet.
- **What the sim does.** `FirstStepRuns` hides an ability only when its first step is `Required` and can't run. Carrot's step isn't, so the sim offers her with no {Minks} Character; the step is skipped (`CanUseV3ActionStep` 3843, 737-743), nothing happens, and [Once Per Turn] stays unused (770: it is set at the first step that runs), so the same button is there again.
- **What the rules say.** Nothing: CR 8-3-1 and 8-1-3-4-5 are about prices and replacements, not about this. The engine's reason is that a button that does nothing and keeps coming back isn't a move.
- **What the engine does.** `first_step_runs` also looks at the steps after a first step that isn't required, for an ability that waits for a type in play (`CategoryInPlayRequired` on the first step): none of its steps can run, so it isn't offered. Other abilities of that shape are still offered as the sim offers them: the recordings press them (OP07-060 Itomimizu's condition, OP10-021, OP12-001, P-086 and others, 31 games). The made-up Van Augur of `cards_blackbeard.rs` is one of those and stays offered.
- **How the replay test excuses it.** The rule is Carrot's shape only (a first step that waits for a type in play and isn't `Required`). A recorded `ability` click of OP08-021 in the Main Phase while its owner has no Character with the {Minks} type: the click, and a pick that changes nothing, are skipped. D050 never excuses the engine's list: if the engine offers her there, the test fails.

- **Update 2026-12-21 (rec-fix 6, 79 games).** The recordings now show 510 presses of her ability with no {Minks} Character and no table changed, and in every one the recorder's `last_noop` is false: the recorder reads a change of the sim's own signature (`bridge/Progress.cs`, which also counts the buttons shown and the pending choice), and no table shows what changed. So the pick is skipped when the next decision has the same table, the same options and no new line; `last_noop` is no longer asked for her (D001 and D002 still ask it). The 189 presses with a {Minks} Character change the table and are not this entry.

## D051 A replacement that is declined lays a Character into the Life cards the way the move said, not always face up

- **Kind:** `rule_fix`. **Status:** provisional (written 2026-12-21 from the rules text and the sim's code; Zach has not looked at it). **Cards:** OP12-117 Slam Gibson ("... to the top or bottom of the owner's Life cards face-down"); the face-up cards (EB01-053, EB02-057, OP06-107, OP11-116) differ in nothing. ST09-015 and OP08-117 are held back.
- **What the sim does.** A move to the Life cards that waits for a replacement ("instead") effect of the Character's owner, and goes on when that is declined, ends in `EndActionEarlyV3`, which always adds the card face up (25232, 25243: `bForceFaceUp: true`).
- **What the rules say.** CR 8-1-3-4-1: a replacement may be declined, and then the move happens as it was said: Slam Gibson says face down.
- **What the engine does.** The waiting move remembers whether the card lies face up and whether both seats know it, and lays it so. A face-down Character of the field, known to both on the field, stays known to both, by name and place.
- **How the replay test excuses it.** It excuses nothing yet: no recording has a Slam Gibson against a Character that says "instead" about its move to Life. The first that has shows the card face up in the sim's table, and the matcher is written then, from that table.

## D052 An effect that waits for a K.O. of the opponent's Character still starts when another Character is saved in the same K.O.

- **Kind:** `rule_fix`. **Status:** provisional (written 2026-12-21 from the rules text and the sim's code; Zach has not looked at it). **Cards:** the seven with `OnKOEffectOnly`: EB01-057 Shirahoshi, OP09-052 Marco, OP11-024 Aladine, OP11-035 Fisher Tiger, OP11-051 Sanji, OP16-024 Inazuma, ST15-003 Kingdew. No recording has one yet.
- **What the sim does.** The K.O. queue waits for the replacement of a Character that is saved in the same K.O. (OP17-098 K.O.s two, one of them Cracker). When it goes on, it is resolved with the owner of the replacement as the effect's owner (`ResolvePendingKOs`, 14891, 17034), which is the K.O.'d card's own owner, so `OnKOEffectOnly` (27485: the effect's owner must be the other player) never fires.
- **What the rules and the cards say.** "When this Character is K.O.'d by your opponent's effect": the effect was the opponent's, whoever else was saved.
- **What the engine does.** The effect's own owner is kept with the waiting K.O. (`Save::remover`), so the effect starts.
- **How the replay test excuses it.** It excuses nothing yet: the first recording with the pair shows the sim's table without the effect, and the matcher is written then.

## D053 A Character at negative power counts as the Character a card names

- **Kind:** `rule_fix`. **Status:** approved by Zach on 2026-12-21 (the engine follows the rules wherever the sim breaks them). **Cards:** the nine whose condition names another card of the field: EB02-012 Gaimon, EB02-033 Klabautermann, OP07-030 and OP11-109 Pappag, OP08-004 Kuromarimo, OP08-109 Mont Blanc Noland, OP15-050 Bobby Funk, OP18-081 Oars, P-128 Portgas D. Ace.
- **What the sim does.** `CharacterNameIsInDeploy` (13438) skips a named Character whose power is below 0 (13459), when the card that asks has another name. Printed power 0 counts.
- **What the rules say.** CR 1-3-6-1: power may be negative, and nothing says the card then isn't there: "if you have a [Sarfunkel]" reads the field.
- **What the engine does.** It counts the Character at any power. `other_ally_named` reads the names only, for `NameInYourDeploy` and for `AllyNameNotInPlay` ("if you don't have a [name]"), which read the same field: one change, for both. No loop is possible: the check used to read a power, and a passive's condition that read it could have asked for itself; it reads none now.
- **How the replay test excuses it.** Only after the gap search has failed at a decision, and only if the same game, played from before the last pick with the sim's reading of the condition (`Game::set_sim_names`), gives the recorded decision, and the recorded table holds a Character at a recorded power below 0 whose name no other Character or Stage of its owner has at 0 or more, which a card of the same player asks for by `NameInYourDeploy` or `AllyNameNotInPlay` without having it itself. The game then stops there, as for a `left_rules` entry. No recording of 1.46b is excused by it yet (game 3043, where it once stopped, has another Rock at 3000 and replays clean); like D051 it excuses nothing until a game needs it.

## D054 Otama and Orochi look at the Characters of both players for "a Character with a cost of ..."

- **Kind:** `reading`. **Status:** provisional (written 2026-12-21 from the rules text, the Q&A and the sim's code; Zach has not looked at it). **Cards:** OP16-081 Otama ("If you have a Character with a cost of 8 or more") and OP17-066 Kurozumi Orochi ("If you have a Character with a cost of 10 or more"); OP11-095, OP17-096, OP17-098 and P-163 say "there is", so both sides are right for them.
- **What the sim does.** `CharacterCostXOrMore` (3867, `CharacterCostXOrMoreExists` 29587) is true when either player has a Character of that cost.
- **What the rules and the Q&A say.** For Otama the official Q&A says yes to a cost-8 Character only on the opponent's side (`qa/OP16.txt` 290). Orochi has the same words and no Q&A of its own.
- **What the engine does.** It follows the sim for both.
- **How the replay test excuses it.** It excuses nothing. The entry is for Zach: Orochi is the card where the answer isn't official.

## D055 The order question lists an ally's replacement beside the card's own

- **Kind:** `reading`. **Status:** provisional (written 2026-12-21 from the rules text and the sim's code; Zach has not looked at it). **Cards:** a card with an own replacement (OP13-046 Vista, OP08-045 Thatch, EB04-030 Kaido, OP12-053 Borsalino, ST25-003 Crocodile & Mihawk ...) beside one with a replacement for allies (OP17-045 Kyo, ST25-003, OP12-048 ...), the two on one owner's field. No recording has such a pair (all 3,626 of 1.46b were looked through).
- **What the sim does.** Both replacements are queued with the same stack number, and the order question lists both (`CreateActionChoices` 32507); the owner clicks the one he wants first. Whatever is declined leads to the other's question.
- **What the rules say.** CR 8-1-3-4-2: the replacement of the card itself takes precedence over the others.
- **What the engine does.** It queues the removed card's own replacement ("this Character would be removed") first, as the sim does, then the Leader's and the Characters' by place (a replacement for any of the owner's Characters is no own one, also on the removed card: two Kyo go by place, game 100), and numbers the card's own one lower, so the order question lists only it. A "no" to it leads to the ally's question, a "yes" ends the removal, so the owner loses nothing but the choice.
- **How the replay test excuses it.** D011 does, for the click on the ally's replacement that the engine's question doesn't offer: the engine's table lists both waiting effects, only its options hold the own one (end to end in `replay.rs`, Vista, Thatch and Borsalino beside Kyo, the own card left and right). The entry excuses nothing of its own; it is for Zach to check the reading.

## D060 The order of the cards an old-format effect puts in the trash

- **Kind:** `rule_fix`. **Status:** provisional (written 2026-12-21 from the sim's code and the design `reports/legacy-design.md`; Zach has not looked at it). **Cards:** the ones that put an Event or a price card in the trash: OP03-072, OP03-097, OP04-016, OP05-037, OP05-076, OP05-021, OP05-041, OP05-073, OP05-105, OP05-027, OP05-028. No recording has an old card yet.
- **What the sim does.** An old action pays what is not a pick with the pick (`PayActionCost`, called at 20715): an Event goes to the trash after the card that paid for it. In the ranked logs Bad Manners Kick Course puts the price card in the trash first (10 cards), then itself (11).
- **What the rules say.** A cost is paid before the effect (CR 8-3-1), and an Event is placed in the trash when it is activated, so the Event comes first.
- **What the engine does.** The translation (`optcg_cards::legacy`) trashes the Event in its first step and the price card in the second.
- **How the replay test excuses it.** Once, at the decision after an old-format span: when the engine's trash holds exactly the recorded cards, the engine's own trash is put in the recorded order (`Game::adopt_trash_order`), so no later decision differs either. Only the order moves. A card with another power or face-up mark, or another card, stays a difference. The entry counts each use.

## D061 An old [Counter] boost is kept in `counter_amount`, and may go to any of the player's own cards

- **Kind:** `rule_fix`. **Status:** provisional (written 2026-12-21 from the sim's code and the design `reports/legacy-design.md`; Zach has not looked at it). **Cards:** OP03-072, OP03-097, OP04-016, OP05-037. No recording has an old card yet.
- **What the sim does.** The old [Counter] adds its amount to `iCounterAmount`, which counts for the card that is attacked and for no other (21399-21442). The text says "Up to 1 of your Leader or Character cards gains +3000 power during this battle".
- **What the rules say.** The card gets the power during the battle (the card's text): any card of the player's own Leader or Characters may be chosen. The sim never asks: the attacked card gets it.
- **What the engine does.** The translation lets the player pick any own Leader or Character (as the newer twins do, such as OP02-068), which gets the power until the end of the battle. The replay answers that question with the attacked card, as the sim does.
- **How the replay test excuses it.** From the span until the recorded battle is over, the amount the Event gave the attacked card is taken out of that card's power and put into `counter_amount`, but only when the recorded `counter_amount` is exactly the engine's plus that amount (`old_format::with_old_counter`). A boost on another card, or another amount, is not excused.

## D062 An old action the engine offers and the sim doesn't start without a target or a card to pay with

- **Kind:** `rule_fix`. **Status:** provisional (written 2026-12-21 from the sim's code and the design `reports/legacy-design.md`; Zach has not looked at it). **Cards:** OP05-021, OP05-025, OP05-027, OP05-028, OP05-041, OP05-105, OP05-094, OP05-096, OP05-116. No recording has an old card yet.
- **What the sim does.** `CanUseCardAction` refuses to offer some old actions: `TrashX` needs that many cards in the hand (27640, one more for a [Trigger] card, which is still in the hand there), `ActivateCharacter` needs a Character to set active (27655), `KOCostOrLess` needs a target in reach (27663), and the [Trigger] question is not asked for the same reasons (28097, 28720).
- **What the rules say.** "Up to" and "You may" let a player use an ability and choose nothing; a price that can't be paid can't be paid at all (CR 8-3-1-3), which D025 covers for the newer cards.
- **What the engine does.** It offers the ability where the text allows it (OP05-025 may rest himself for nothing, OP05-028 may be trashed for nothing), and, since Trial 3 (2026-12-22), no longer offers an old card whose price is cards from the hand when the hand has too few (OP05-021 and OP05-041 with an empty hand, OP05-105's [Trigger] with no other card, a [Counter] Event counting itself as the sim does): the sim lists none of them (27640, 27643), and CR 8-3-1-3 agrees. Trial games 23 and 152 listed OP05-021 with an empty hand, and six more games went wrong at the move the gap filler played for it. The newer cards keep D025's way-out-only question. Since Trial 4 an Event (not its [Trigger]) is spared: it may always be used, paid and trashed, and then nothing happens (CR 8-5-2, 8-3-1-3; the official answers to OP01-055, OP01-089, OP18-117), and the log says "its price can't be paid, so nothing happens". No pinned Event has a price of more than 1 card and the sim's count holds the Event itself, so no recorded game reaches it and the entry has no matcher for it.
- **How the replay test excuses it.** For the way-out-only question of a price the engine can't pay, where the sim asked nothing (OP05-073's [On Play] after her [Trigger] with an empty hand), the span answers "Don't use it" and counts the entry. Two reasons are matched, provisionally, from recorded tables. (1) Trial 1, game 0, decision 64: OP01-055 in the hand with one untapped Character, where the sim's offer check (27743, `SelfTapCharacters`) lists nothing and the engine lists the Event: an old card whose price rests N Characters, fewer than N untapped. (2) Trial 2, games 3, 6, 8, 10 and others: OP05-028 on the field, "You may trash this Character: K.O. up to 1 of your opponent's rested Characters with a cost of 2 or less", when the opponent has no Character of cost 2 or less. The sim doesn't list it (27663, `KOCostOrLess` with `ActionCanChooseNoTarget` false, read for any Character, rested or not). By the rules the engine is right: the cost, trashing itself, can be paid, so CR 8-3-1-3 isn't met, and "up to 1" lets the player choose nobody (CR 4-8-1). No Q&A answer names the card. Both use the new `Site::EngineExtra` in `compare_with`; nothing else excuses an engine-only option. (1) is the same question as D025's for the Events whose price the engine can't count first, which Zach decides for all cards. The hand count of 27640 and the targets of 27655 are written from the first table that shows them. The matcher for an ability the sim doesn't list is written from the first recorded table that lists such an ability: a recorded options list without it, where the engine lists it and the reason of 27640, 27655 or 27663 holds in the table.

## D063 An automatic old effect runs at once in the sim and the engine asks which comes first

- **Kind:** `rule_fix`. **Status:** provisional (written 2026-12-21 from the sim's code and the design `reports/legacy-design.md`; Zach has not looked at it). **Cards:** OP05-050, OP05-067, OP05-086, OP03-044, OP05-090; any old effect that waits beside another. No recording has an old card yet.
- **What the sim does.** An old action with no price, pick, look or answer runs at once, with no question and no "which first" (34149, 34166): 15 actions of the 100 Standard cards.
- **What the rules say.** The turn player chooses the order of effects that trigger together (CR 8-6-1).
- **What the engine does.** It asks which effect comes first when two wait, as for any two effects.
- **How the replay test excuses it.** In a span (`old_format::run`) the engine's order question is answered with its first option, and the decision after the span must agree in the whole table. The entry counts each time. Which effect ran first is not checked beyond the tables agreeing, and the entry says so.

## D064 An old passive of a negated card keeps working in the sim

- **Kind:** `card_fix`. **Status:** provisional (written 2026-12-21 from the sim's code and the design `reports/legacy-design.md`; Zach has not looked at it). **Cards:** OP05-066, OP05-084, OP05-092, OP05-101. No recording has an old card yet.
- **What the sim does.** `BuffSelf` (26870) and `OpponentFieldCostChange` (30062) don't ask whether the card is negated.
- **What the rules say.** A negated card's effects don't work.
- **What the engine does.** The translation uses the newer passive, which asks.
- **How the replay test excuses it.** It excuses nothing yet: none of the first 38 cards has the shape, and the matcher is written with the first one that does.

## D065 An old effect given up after part of its price was paid

- **Kind:** `left_rules`. **Status:** provisional (written 2026-12-21 from the sim's code and the design `reports/legacy-design.md`; Zach has not looked at it). **Cards:** every old-format card that has a price of more than one part or picks. No recording has an old card yet.
- **What the sim does.** `Cancel` goes to `EndActiveActionEarly` (25389). It is free if nothing was drawn, trashed, rested, returned or picked. Otherwise the rest of the price is paid and the effect is lost (25402).
- **What the rules say.** A price that is paid in part is not paid (CR 8-3-1-3), and the effect isn't activated.
- **What the engine does.** It pays first, and the effect is not started if the player says no at the price; a price already paid by a pick can't be taken back, so the player is not offered Cancel after it.
- **How the replay test excuses it.** A recorded span (`old_format`) whose last click is a Cancel after cards were picked stops the game there as having left the rules, as D027 does for a step that can't be done in full. The span is counted in `old_spans`.

## D066 An old ability cancelled before anything was picked costs nothing in the sim

- **Kind:** `rule_fix`. **Status:** provisional (written 2026-12-21 from the sim's code and the review `reports/legacy1-review.md`; Zach has not looked at it). **Cards:** OP05-025, OP05-027, OP05-028, OP05-033, OP05-034, OP05-041, OP01-055, OP05-076, the four [Counter] Events OP03-072, OP03-097, OP04-016, OP05-037, and the [Trigger]s OP04-016, OP05-037, OP05-076, OP05-105, OP03-097. No recording has an old card yet.
- **What the sim does.** `Cancel` goes to `EndActiveActionEarly` (25389), free when nothing was drawn, trashed, rested, returned or picked (25402). The old action pays what is not a pick only with the pick (`PayActionCost`, 20715), so a player who cancels at the target has paid nothing: Gladius is still active, the Event is still in the hand.
- **What the rules say.** A cost is paid when the ability is used (CR 8-3-1). A player who doesn't want to pay doesn't activate it, which is the same game.
- **What the engine does.** The translation pays the card's own price in the first step, so the engine has rested Gladius when the target is asked, and the question has no way out but "Done choosing".
- **How the replay test excuses it.** A recorded span with no pick that ends in a Cancel undoes the activation: the engine goes back to the game as it was before the move that started it (as D007 undoes an attack), and the span is counted. It applies to an ability, a [Counter] Event and a [Trigger] question. For an ability the follow also tells the seat rules that it was cancelled, as the bridge does, so that it isn't listed again until something else happens. For a [Trigger] it goes back to the question and answers "no", which leaves the card in the hand as the sim does. An [On Play], where the card is in play, has the engine's own way out ("Don't use it"). Before the engine goes back, the cards it offers must be the cards the sim offered with the Cancel.

## D067 The engine asks whether to add "up to 1" DON!!, the old sim adds it at once

- **Kind:** `rule_fix`. **Status:** provisional (written 2026-12-21; Zach has not looked at it). **Cards:** OP03-072 [Trigger], OP05-067, OP05-073. No recording has an old card yet.
- **What the sim does.** `GainActiveDon` and `GainRestedDon` run at once, with no question (`ResolveAutomaticAction`, 34149).
- **What the rules say.** "Up to 1" lets the player add none.
- **What the engine does.** It asks, as the newer cards do (OP05-077), through `Choice.1ActiveDon` and `Choice.0ActiveDon`.
- **How the replay test excuses it.** In a span the question is answered "yes" and counted. If the recorded table shows no DON!! added, the table after the span differs and the game fails. A player who would decline can't be shown by a recording, so the sim's behaviour decides the answer.

## D068 An option the words of the card don't have

- **Kind:** `offered_not_allowed`. **Status:** approved by Zach on 2026-12-21 (these cards follow their printed text). **Ground:** Zach's order of sources above: the printed card (`data/card_text_checks.jsonl` for OP14-048, EB03-037 and P-060, `data/card_text_1.46b.jsonl` for the others) comes before the sim.
- **Cards and the extra option.**

| Card | The sim also offers | The words |
|---|---|---|
| OP07-062 Reiju | a {The Vinsmoke Family} Character of any cost | "with a cost of 1" |
| OP14-048 Shiryu | one of its owner's own Characters, Shiryu himself too | "your opponent's Characters" |
| ST34-005 Baron Tamago & Pekoms | one of its owner's own Characters | "your opponent's Characters" |
| ST07-009 Charlotte Mont-d'or | one of its owner's own Characters, after the top and after the bottom Life card | "your opponent's Characters" |
| EB05-006 Miss Buckingham Stussy | the button "take the bottom Life card" | "from the top of your Life cards" |
| P-060 Tot Musica | an [Uta] card of the opponent's as the price | "1 of your [Uta] cards" |

- **What the sim does.** Its data names no side, or no cost, or offers a second button, where the card's words allow one thing. The sim lists the extra card or button (the recordings hold them), and a player may take it.
- **What the rules say.** The card says what it says (CR 8-1-2, and CR 8-3-1-3 for a price: "your").
- **What the engine does.** The card follows its words: `engine/cards/by-text.jsonl` corrects the settings at load (`crates/cards/src/by_text.rs`), only while the card's data hashes to the line's. The button of a choice of targets keeps the sim's own name, read from the sim's data (`CardDef::sim_actions`), because the recordings name it so. The board's questions read the corrected card.
- **How the replay test excuses it.** The recording lists the extra card or button and the engine doesn't, at the very step of the card the file corrects, with the picks so far the engine's, and the extra card fails the corrected setting as the recorded table shows it (an own card where "opponent's" is said; the other side's where "your" is said; a cost other than 1; the button the file leaves out). An engine that offers such a card or button fails the replay. If the player took the extra option, the game stops there as "left the rules".

## D069 An effect the words of the card don't allow

- **Kind:** `left_rules`. **Status:** approved by Zach on 2026-12-21 (these cards follow their printed text). **Ground:** Zach's order of sources above, as D068.
- **Cards and the extra effect.**

| Card | The sim does it | The words |
|---|---|---|
| OP08-032 Milky | sets a DON!! active under any Leader | "If your Leader has the {Minks} type" |
| EB03-029 Insolent Fool!! Stand Down!! | plays an {Amazon Lily} or {Kuja Pirates} Character under any Leader | "If your Leader is [Boa Hancock]" |
| OP12-058 ...I Will Make Whitebeard the King of the Pirates | reveals the top card and may play it under any Leader | "If your Leader's type includes "Whitebeard Pirates"" |
| EB03-037 Lim | gives every Leader +1000 power | "all of your {ODYSSEY} type Leader" |

- **What the sim does.** Its data lacks the condition, or the type of the Leader's target.
- **What the rules say.** The price is paid first (CR 8-4-1-3), and what follows an "if" that isn't fulfilled isn't resolved (CR 8-3-3). So the engine rests Milky and the 4 DON!! of EB03-029 under the wrong Leader and does nothing more, as it does for every live card whose "if" follows its price.
- **What the engine does.** The corrected condition is in the card's data (`engine/cards/by-text.jsonl`). OP12-058's reveal also becomes `Required`, so that nothing asks to confirm a reveal that isn't made.
- **How the replay test excuses it.** At a decision that fails, the replay plays the same game on the sim's own cards (`CardDb::as_the_sim`) from before the last pick, with that pick. If that gives the recorded decision, the words stop a step of a card on the table (the Leader of its owner lacks the name or the type), and the engine's table is the recorded one but for what the step would have done (the open question and the cards shown; the power it would have given, by exactly that amount), the game stops there as "left the rules". Anything else fails, among them an engine that doesn't rest Milky, rests 3 DON!! and not 4, or gives another power.


## D070 An Event whose DON!! cost is only in its first step is played with too few DON!!

- **Kind:** `offered_not_allowed`. **Status:** provisional (written 2026-12-21 from 1,200 recorded games, the rules text and the sim's code; Zach has not looked at it). **Cards:** EB04-060 Gum-Gum Hawk Gatling, the only Event of 1.46b whose [Main] rests more DON!! in its first step than its cost in the data (`cardCost` 0, `DonTap` 2; OP15-021 has the opposite, 4 and 1). The printed cost is in none of our text files.
- **What the sim does.** An Event of the hand is listed with its [Main] whatever the DON!! are (`EventFindPossibleActions` 9500: only `CanActivateAction`, which asks nothing about DON!!), and the click on it is refused for DON!! only by the Event's cost in the data, which is 0 here. The first step ("rest 2 DON!!, trash this card") isn't `Required`, so with 1 active DON!! `CanUseV3ActionStep` skips it (`DoV3ActionStep_Internal` 737-743) and the steps after it run: the player takes a Life card and the Event stays in the hand, paid for with nothing (run 1 game 57, decisions 6 to 8). Of the 1,200 games, 75 listings with fewer than 2 active DON!! were pressed.
- **What the rules say.** CR 6-5-3-1: an Event is played by paying its cost. CR 8-3-1-3: a cost that can't be paid in full isn't paid at all, and the effect isn't activated.
- **What the engine does.** It reads the first step's DON!! as the Event's cost and doesn't offer the Event with fewer active DON!!.
- **How the replay test excuses it.** A recorded [Main] ability of an Event in the hand at the main phase, listed with fewer active DON!! than the first step of that [Main] rests, where the step trashes the card itself, isn't `Required`, and the data's cost is below the DON!! it rests: the engine doesn't list it. The engine listing it there fails the replay. A recorded press of it stops the game as "left the rules": the sim's game goes on with an Event played for less than its price.

## D071 The sim asks "use this?" for an effect whose "DON!! -N" the field can't pay

- **Kind:** `offered_not_allowed`. **Status:** provisional (written 2026-12-21 from 19 recorded games, the rules text and the sim's code; Zach has not looked at it). **Cards:** the twelve effects of 1.46b whose first step asks "use this?" (`ConfirmAction`) and whose second is a required "DON!! -N" with full targets: [When Attacking] of OP07-059 Foxy (N 3) and EB02-061 (2), OP11-062 ([When Attacking] and [On Your Opponent's Attack]), [On K.O.] of OP10-062, and [On Play] of OP07-061, OP07-063, OP07-072, OP09-065, OP09-072, OP09-076, OP10-071 and ST10-010. Only Foxy shows in the recordings (19 games with 1 or 2 DON!! on the field).
- **What the sim does.** `FirstStepRuns` hides an ability only when its first step is `Required` and can't run, and an [On Play] or [When Attacking] is queued without looking at its price. The question of step 0 is asked ("Cancel" and `UseV3OnPlay`); the step after it, a required "DON!! -N", is refused by `CanUseV3ActionStep` (3903: N more than the DON!! on the field, those in the cost area and those given), and the effect ends there (`EndActionEarlyV3`). Cancel or "use" changes no table: the DON!! stay, nothing is returned.
- **What the rules say.** CR 8-3-1-3 and 8-3-1-3-1: a price that can't be paid in full isn't paid, and the effect isn't activated (D025).
- **What the engine does.** It queues no such effect (D025 widened 2026-12-20): the battle goes on to the Counter Step.
- **How the replay test excuses it.** At a recorded question that asks "use this?" for step 0 of such an effect, offering Cancel and the "use" button only, to the owner of a card of the field with that effect, while the engine doesn't run that card's effect (it runs none, or the other player's effect that comes next, as in the 2 games in which the next prompt was another card's), and with fewer DON!! on the owner's field than the step returns, for every ability of the kind the phase asks (the main phase: [On Play] and [On K.O.]; a battle: [When Attacking]) that opens with "use this?" (so OP10-071's [On Your Opponent's Attack], which asks "use this?" for another price, is never taken for it): the question and its answer are skipped, and the next recorded decision is compared as any other. The engine asking the question there fails the replay.

## D072 "Play with no effect" pays the price again in the sim, each time it is pressed

- **Kind:** `left_rules`. **Status:** provisional (written 2026-12-22 from trial game 15 and the sim's code; Zach has not looked at it). **Cards:** OP05-033 Baby 5, and any old card whose full field asks which Character to trash before it plays one.
- **What the sim does.** `PlayWithNoEffect` runs `DoActionToTarget(aca, null, ...)` (30895), which pays the action's price (`PayActionCost`, 20715) and then, when the field is full and a Character must make room, asks again. Game 15 of trial 3 (decision 172): Baby 5 (① and rest) with five Characters, the hand card picked, `PlayWithNoEffect` pressed twice, then a Character picked: seat 1 has 3 rested DON!!, the engine 1.
- **What the rules say.** A cost is paid once, when the effect is activated (CR 8-3-1), and "play with no effect" is no rule of the game.
- **What the engine does.** It pays once, and asks which Character to trash.
- **How the replay test excuses it.** A span with `PlayWithNoEffect` pressed and then a pick of the same ability drops the presses, plays the rest, and stops the game only if the recorded table after the span has, for the acting seat, `presses × the ① of the card` more rested DON!! than the engine and as many fewer active. A Cancel, or a press that cost nothing, is no reason: the compare after the span judges it (near misses are tests).
