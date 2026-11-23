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

When sources disagree, the higher one in this list wins:

1. The Comprehensive Rules.
2. The official Q&A.
3. A ruling from the rulings Discord channel.
4. The sim.

Every entry names its source and date. Rules are cited as "CR" plus the section number, for example CR 8-3-1-3. The text we cite is in `data/rules/comprehensive_rules.txt`. It is Comprehensive Rules Version 1.2.1, last updated 8/28/2026, fetched 2026-11-14. See `data/rules/SOURCES.md`.

## Provisional and approved

A new entry starts as `provisional`. That means we wrote it from the rules text and the sim's code, and Zach has not looked at it yet. Zach's review changes it to `approved`. Until then the replay test still excuses it, and it is listed in each report to Zach.

All 23 entries below are provisional.

---

## D001 Buggy's leader ability offered without 5 DON!!

- **Id and kind:** `D001`, `offered_not_allowed`.
- **Status:** provisional.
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
- **Status:** provisional.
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

## D003 Ordering looked-at cards put back on the deck

- **Id and kind:** `D003`, `bridge_doesnt_list`.
- **Status:** provisional. Amended 2026-11-14 after the Task 7 review: OP17-050 added, OP06-058 moved to D013.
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

- **Kind:** `rule_fix`. **Status:** provisional. **Cards:** all (setup).
- **What the sim does.** The sim places a player's Life cards as soon as that player keeps or redraws their opening hand (`decompiled-1.45a/GameplayLogicScript.cs:23255-23262` and `:23349-23361` call `PopulateLifeDeck`). So when the second player makes their mulligan choice, the first player already has 5 Life cards and a 40-card deck.
- **What the rules say.** CR 5-2-1-6: each player draws 5, then, beginning with the first player, each player may redraw once. CR 5-2-1-7 comes after that: each player then places Life from the top of their deck. So both mulligan choices come first, then both players place Life. The engine does that.
- **Why it rarely matters.** Each player's Life comes from their own deck, and the other player's mulligan never touches it. So the cards end up the same. Only the table shown at the second player's mulligan decision differs.
- **How the replay test excuses it.** Only at the second player's mulligan decision, and only for the first player's Life and deck: the recorded table may show the first player's Life already placed. The excuse holds only if the recorded Life cards are exactly the top cards of that player's deck as the engine has it, in the CR 5-2-1-7 order. Every other field must match. At every later decision nothing is excused.

## D005 When a player with an empty deck loses

- **Kind:** `reading`. **Status:** provisional. **Cards:** any effect that draws or moves cards out of the deck.
- **What the rules say.** CR 1-2-2: a player who meets a defeat condition loses "at the next time of rule processing". CR 9-1-2: rule processing "is immediately resolved when the corresponding event occurs, even if other actions are in the process of being carried out". CR 9-2-1-2: a player with 0 cards in their deck has met a defeat condition. Read together, a player whose deck reaches 0 loses at once, even in the middle of an effect.
- **What the official Q&A says.** Nothing about the middle of an effect. P-033 (`data/rules/qa/P.txt:109-113`) only shows a cost being paid before a draw. The OP09 entries (`data/rules/qa/OP09.txt:161-217`) only say a deck reduced to 0 loses.
- **What the sim does.** It checks for an empty deck once per frame (`decompiled-1.45a/GameplayLogicScript.cs:33627` calls `EmptyDeckCheck` at `:31136`). A step of an effect runs inside one frame.
- **What the engine does.** It checks after every move a player makes, never halfway through one step. That matches the sim in practice. It differs from the strictest reading of CR 9-1-2 only when a later part of the same step refills the deck. No Rocks or Buggy card does that.
- **How the replay test excuses it.** It excuses nothing. This entry exists so Zach can confirm the reading.

## D006 Both decks empty at the same time

- **Kind:** `rule_fix`. **Status:** provisional. **Cards:** none in particular.
- **What the sim does.** It checks seat 0's deck first and, only if that one isn't empty, seat 1's (`decompiled-1.45a/GameplayLogicScript.cs:31144-31160`, an `if` then `else if`). So if both decks are empty at once, seat 0 loses and seat 1 wins.
- **What the rules say.** CR 9-2-1: "if any player fulfils any of the defeat conditions below, all of those players lose the game." Both players lose. The engine reports that as an outcome with no winner.
- **How the replay test excuses it.** Only when both decks are empty at the same rule check: the recorded result (seat 0 loses) is excused against the engine's result (no winner). This should almost never happen.

## D007 Cancel offered while choosing an attack target

- **Kind:** `offered_not_allowed`. **Status:** provisional. **Cards:** any attacker.
- **What the sim does.** After a player rests a card to attack, the sim offers Cancel while they pick the target. Cancel stands the attacker up again and goes back to the main phase (`decompiled-1.45a/GameplayLogicScript.cs:24563-24566`). The bridge never lists it for the AI (`bridge/ActionEnumerator.cs:66-68`): there are 0 Cancel options in the 776 recorded target picks. Only a game Zach played by hand could contain it.
- **What the rules say.** CR 7-1-1-1: resting the card is the attack declaration. No rule lets a player take an attack back.
- **How the replay test excuses it.** The engine must not offer Cancel at target selection. If a recording has the player pressing Cancel there, the test skips both that Attack decision and the Cancel. It does so only if the attacker is active again and the table equals the one before the Attack. Anything else is a failure. D007 never excuses the engine's list: if the engine offers Cancel there, the test fails.

## D008 The hit Life card is already in hand during the [Trigger] question

- **Kind:** `rule_fix`. **Status:** provisional. **Cards:** cards with a [Trigger], here OP09-057 and OP06-058.
- **What the sim does.** When a Leader takes damage, the sim moves the top Life card to its owner's hand first (`DrawLifeForCurrent`, `decompiled-1.45a/GameplayLogicScript.cs:26014`). Then it asks whether to use the [Trigger] (`BeginTriggerPhase`, `:27540`). All 10 recorded prompts show it: hand one card bigger, the card last in hand, Life one smaller, `shown` empty.
- **What the rules say.** CR 10-1-5-1: the player may activate the [Trigger] instead of adding the card to their hand. So while they decide, the card hasn't reached the hand. The engine keeps it as the top Life card until the choice.
- **How the replay test excuses it.** Only at a `Life_ActivateTrigger` decision with no effect running, and only for that one card. The recorded table may show it as the last card in hand where the engine has it as the top Life card. Every other field must match.

## D009 A counter always adds to the card being attacked

- **Kind:** `reading`. **Status:** provisional. **Cards:** every card with a Counter value.
- **What the rules say.** CR 7-1-3-1-1 lets the defending player give the boost to "their Leader or 1 Character card".
- **What the sim does.** It adds a hand card's Counter value to the battle's counter total with no target question (`DiscardCardForCounter`, `decompiled-1.45a/GameplayLogicScript.cs:9855-9866`). That total counts for the card being attacked. All 122 recorded Character counters went that way, with no prompt. Event counters, such as OP17-055 and OP17-056, do ask for a target.
- **What the engine does.** The same as the sim: a Character counter always helps the card being attacked. Boosting a card that isn't in the battle changes nothing about the battle, so the choice only matters for effects that check power later in the turn.
- **How the replay test excuses it.** It excuses nothing. This entry exists so Zach can confirm the reading.

## D010 Where a [Trigger] card is while its effect runs

- **Kind:** `rule_fix`. **Status:** provisional. **Cards:** cards with a [Trigger], here OP09-057 and OP06-058.
- **What the sim does.** It puts the card in the trash before running its [Trigger] effect. All 10 recorded uses show the card already in the trash, with Life one smaller, during every effect decision (20 recorded).
- **What the rules say.** CR 10-1-5-3: while the [Trigger] is being activated, the card "does not belong in any area". The engine holds it in no area during the effect and trashes it afterwards.
- **How the replay test excuses it.** Only during the effect decisions of a [Trigger] being used, and only for that one card. The recorded table may show it in the trash where the engine has it in no area. Every other field must match, including after the effect ends, when the engine puts it in the trash too.
- **Update 2026-11-14 (recorded games).** The [Trigger] is still being used while an effect that interrupts it asks something, such as a Kyo replacement for the [Trigger]'s removal, and at the order question between such effects. The excuse covers those decisions too: the engine still has the [Trigger] resolving with its card in no area, and the recorded table has that card last in its owner's trash. Recording 66 move 137 and recording 122 move 159 show it.

## D011 The order question lists effects that can't go first

- **Kind:** `offered_not_allowed`. **Status:** provisional. **Cards:** any two or more effects waiting at once.
- **What the sim does.** When a player has two or more effects waiting, the bridge lists every waiting effect as a choice (`bridge/ActionEnumerator.cs`, the action-choice cards). The sim then refuses a pick while another waiting effect has a lower stack number, or while a [Trigger] effect waits, so that pick does nothing (`decompiled-1.45a/GameplayLogicScript.cs:21207`, `InvalidV3ActionChoice`).
- **What the rules say.** CR 8-6-1 and 8-6-1-1: the turn player's effects resolve first, in order, and [Trigger] effects come first. An effect that must wait can't be picked now.
- **What the engine does.** It offers only the picks that are allowed. It numbers them with the same indices the bridge uses (`1000000 + i`).
- **How the replay test excuses it.** At an order question, the recorded list may have extra picks that the engine doesn't offer. The excuse holds only if each extra pick is one the sim would refuse there (a lower stack number or a [Trigger] is waiting). Every pick the engine offers must be in the recording. D011 never excuses the engine's list: if the engine offers a pick the rules forbid, the test fails.

## D012 A [When Attacking] effect after its attacker has left the field

- **Kind:** `rule_fix`. **Status:** provisional. **Cards:** none in Rocks or Buggy reach this today.
- **What the sim does.** It still resolves a waiting [When Attacking] effect after the attacking card has left the field. Its clean-up step (`ClearInvalidV3`, `decompiled-1.45a/GameplayLogicScript.cs:33236`) drops On Play, opponent's-attack and Leader-attack effects of a card that left, but not On Attack effects.
- **What the rules say.** CR 8-1-3-1-3: an effect of a card that has left the area it works from is not activated.
- **What the engine does.** It drops the waiting [When Attacking] effect.
- **How the replay test excuses it.** Only when the recording resolves a [When Attacking] effect whose attacker is no longer on the field: the recorded effect decisions and their results are excused, and the replay of that game stops there as `left_rules`. Nothing else is excused.

## D013 Who orders the Characters Gravity Blade puts on the deck bottom

- **Kind:** `rule_fix`. **Status:** provisional. **Cards:** OP06-058 Gravity Blade Raging Tiger ("Place up to 2 Characters with a cost of 6 or less at the bottom of the owner's deck in any order").
- **What the sim does.** It has no ordering step for this card. It sends the chosen Characters to the bottom in the order the resolving player clicked them (`decompiled-1.45a/GameplayLogicScript.cs:2466-2525`, `SendToDeckBottom`).
- **What the rules say.** CR 3-1-7: the owner of the cards decides their order. The official Q&A for OP06-058 (`data/rules/qa/OP06.txt`) says the owner decides even when the opponent used the Event, and the opponent may not know the order. CR 3-1-8: the other player can't confirm the order of cards going from an open area into a secret area.
- **What the engine does.** When 2 or more of the chosen Characters belong to the player who didn't use the card, that player orders them (`Pick` or `Finalize`). The other player then knows which cards they are but not their order. The order laid out first is the order the sim uses. When nothing waits for a replacement, it is the resolving player's pick order. When a replacement for the removal (Kyo, Crocodile & Mihawk) is declined, the removals happen last-queued first (`ResolvePendingDeckBottoms`, `decompiled-1.45a/GameplayLogicScript.cs:13635`), so the first-picked card is lowest. The owner orders them on both paths.
- **How the replay test excuses it.** Only at this card's ordering decision, which the recordings never contain: the test answers it with the order the next recorded table shows among the cards just placed (see the update below) and does not compare it. Every table after it must match.
- **Update 2026-11-14 (recorded games).** The test now answers the ordering decision with the order the next recorded table shows (it places the card highest in the recorded deck first, then Finalize), not always with Finalize. Every table after it must still match. The reason: when a replacement for the removal is declined, the sim moves the waiting Characters in the reverse of the pick order (`ResolvePendingDeckBottoms`, `decompiled-1.45a/GameplayLogicScript.cs:13635`, walks its save queue from the end). Recording 322 move 136: Don Marlon ends under Boa Hancock. Any order is the owner's to choose, so the engine is held to an order it could have been given. Recording 147 moves 106-110 is the declined-replacement case: the owner is asked, and the recorded order is the laid-out one.

## D014 When "can't attack until the end of your opponent's next End Phase" ends

- **Kind:** `reading`. **Status:** provisional. **Cards:** OP16-056 Mr.3, OP17-054 Stussy.
- **What the sim does.** It clears the lock at the end of the locked card's owner's own turn, whenever the lock was applied (`decompiled-1.45a/GameplayLogicScript.cs:23608`).
- **What the rules say.** The card text says the lock lasts until the end of the opponent's next End Phase. CR 6-6-1-2 and the official Q&A on OP09-093 ("until the end of your opponent's next turn") agree that, for a lock applied on your own turn, this is the end of the locked card's owner's next turn. That is what the sim does.
- **When it would differ.** Only if a lock were applied on the opponent's own turn. No Rocks or Buggy effect does that: they are all On Play or Activate: Main.
- **How the replay test excuses it.** It excuses nothing. This entry exists so Zach can confirm the reading.

## D015 The sick mark on cards that have left the field

- **Kind:** `rule_fix`. **Status:** provisional. **Cards:** any Character.
- **What the sim does.** A card keeps its "just played" (summoning sick) mark after it leaves the field. The saved games show 1,599 deck and 2,068 trash card states marked sick.
- **What the rules say.** CR 3-1-6: a card that moves to another area becomes a new card, and its previous state doesn't carry over. Being sick only means anything for a card on the field.
- **What the engine does.** It clears the mark whenever a card changes area.
- **How the replay test excuses it.** The `sick` value is compared only for cards in the Leader and Character areas. For cards anywhere else, it isn't compared. Nothing else is excused.
- **Update 2026-11-14 (recorded games).** The cards an effect is looking at (`shown`) are in the deck, so their mark isn't compared either. Recording 164 move 297: Cross Guild looks at a Buggy that left the field earlier and is still marked sick.

## D016 A replacement offered that can't be carried out

- **Kind:** `offered_not_allowed`. **Status:** provisional. **Cards:** OP17-045 Kyo ("you may trash 2 cards from your hand instead"); OP17-045 is the one in Rocks and Buggy where this can happen.
- **What the sim does.** It queues a replacement ("instead") effect whenever its card and timing match, without checking that the replacement can be done (`QueueUpPreTrashAction` and related, `decompiled-1.45a/GameplayLogicScript.cs:17672-17900`; `CanUseV3Action` 2633-2860 checks no step). So with 1 card in hand, the sim asks for Kyo's replacement, and only Cancel can finish it. With 0 cards in hand this is not checked against the sim.
- **What the rules say.** CR 8-1-3-4-5 and the official Q&A on OP17-045 (`data/rules/qa/OP17.txt:112-115`): a replacement that can't be carried out can't be used.
- **What the engine does.** It doesn't offer Kyo's replacement unless 2 cards can be trashed.
- **How the replay test excuses it.** Only at a removal by the opponent's effect of a Character Kyo covers, when the owner has fewer than 2 cards in hand: the recorded replacement prompt and the Cancel that ends it are skipped, and the table after them must equal the engine's. D016 never excuses the engine's list: if the engine offers the replacement there, the test fails.
- **Update 2026-11-14 (recorded games).** With the bridge sending its one-option decisions, the recordings also hold the order click that starts Kyo's prompt (`CreateActionChoices`, `decompiled-1.45a/GameplayLogicScript.cs:32507`, asks the player who isn't taking the turn to click even their only waiting effect). That click is skipped with the prompt. The removing effect is found before the whole run of that player's replacement prompts, so a second Kyo after a declined first one is covered too (recording 383 moves 251-253).

## D017 Who counts as the remover when an effect is handed to the opponent

- **Kind:** `reading`. **Status:** provisional. **Cards:** OP17-045 Kyo, ST25-003 Crocodile & Mihawk (both protect against "your opponent's effect").
- **What the engine does.** The remover is the player who controls the removing effect. A step that ForceOpponent hands to the other player (OP17-049 Linlin's choice) stays the activating player's effect.
- **What the sim does.** The same: its bounce and deck-bottom hooks use the opposite player when `bOpponentReaction` is set (`decompiled-1.45a/GameplayLogicScript.cs:2250`, `2481`, `2490`).
- **When it matters.** No Rocks or Buggy forced step removes a Character, so no recording should show it.
- **How the replay test excuses it.** It excuses nothing. This entry exists so Zach can confirm the reading.

## D018 A second replacement for a removal that is already saved

- **Kind:** `offered_not_allowed`. **Status:** provisional. **Cards:** OP17-045 Kyo and ST25-003 Crocodile & Mihawk on the same field.
- **What the sim does (by reading its code; no recording shows it).** When two replacements could save the same Character and one of them is used, the sim still keeps the other one waiting and asks for it. `RemovePendingPreKOActionsFromSavedTarget` (`decompiled-1.45a/GameplayLogicScript.cs:18176-18191`) removes only the saved card's own replacement, and `ClearInvalidV3` (`:33244`) doesn't look at the save queue.
- **What the rules say.** CR 8-1-3-4-3: once the removal has been replaced, there is nothing left to replace, so the other replacement can't be used.
- **What the engine does.** It drops the second replacement.
- **How the replay test excuses it.** Only when the recording shows a second replacement prompt for a removal the first one already replaced: that prompt and its answer are skipped, and the table after them must equal the engine's. D018 never excuses the engine's list.
- **Update 2026-11-14 (recorded games).** Seen in the recordings, so no longer code reading only. D018 now excuses only a second replacement prompt that ends with Cancel; one answered with cards is D020. The order click that starts the prompt is skipped with it. "After the first replacement ran" looks back over the whole run of that player's replacement prompts, so a third Kyo after a declined second is covered (recording 143 moves 80-86).

## D019 A battle's power boosts end before the [Trigger] question

- **Kind:** `rule_fix`. **Status:** provisional. **Cards:** any effect that gives power "during this battle", here OP17-040 Edward Newgate, with any [Trigger] card.
- **What the sim does.** When an attack deals damage to a Leader, the sim clears every card's battle power (`ResetCombatPower`, `decompiled-1.45a/GameplayLogicScript.cs:27197`, called at `:27726`) before it asks about the [Trigger] (`BeginTriggerPhase`). Game 1000002 move 43 shows Rocks at 5000 at the [Trigger] question after Newgate gave it +3000 for the battle.
- **What the rules say.** CR 7-1-4-1-1-2: the [Trigger] is activated in the Damage Step. CR 7-1-5-3 and 7-1-5-4: effects that last "during this battle" end at the End of the Battle, which comes after. So the boost still applies while the [Trigger] resolves.
- **How the replay test excuses it.** Only at `Life_ActivateTrigger` decisions, and only for the cards the engine has boosted for the battle: the recorded power may be the engine's power minus exactly that boost. Every other field must match. If a [Trigger] effect picked targets by power, the options could differ too; that is not excused and would fail.

## D020 A second replacement carried out for a removal already replaced

- **Kind:** `left_rules`. **Status:** provisional. **Cards:** OP17-045 Kyo and ST25-003 Crocodile & Mihawk, two replacements covering the same Character on one field.
- **What the sim does.** This is D018's case, answered. When two replacements could save the same Character and the player uses the first, the sim still asks about the second, and lets the player use it too. The player then trashes more cards from hand for a removal that was already replaced. The 1,000 recorded games show it in 26 games: 22 with a second Kyo and 4 with a second Crocodile & Mihawk. Game 22 moves 152 to 155: the first Crocodile & Mihawk trashes Borsalino to save Alvida, then the second trashes Buggy (P-084) for the same removal.
- **What the rules say.** CR 8-1-3-4-3: once a process has been replaced, the same replacement effects can't be applied to it again. The removal no longer happens, so the second replacement has nothing to replace and can't be used. The engine drops it (D018), so the player keeps the cards.
- **How the replay test excuses it.** Only at a recorded second replacement prompt in D018's situation (the same player's first replacement just ran and wasn't declined) that the recording answers with cards rather than Cancel. The replay of that game stops there and reports "left the rules", because the trashed cards change the game. The lone order click that starts the prompt, if recorded, counts as part of it. A second prompt answered with Cancel stays D018's.

## D021 A decision recorded after a player's deck has run out

- **Kind:** `picked_no_effect`. **Status:** provisional. **Cards:** any effect that draws a player's last card. In the recordings: OP16-056 Mr.3 (game 0), OP16-051 Mohji & Cabaji (59), OP17-044 Captain John (111), ST25-003 Crocodile & Mihawk (164) and OP17-045 Kyo (498).
- **What the sim does.** It checks for an empty deck once per frame, before it reads the player's input (`EmptyDeckCheck`, `decompiled-1.45a/GameplayLogicScript.cs:31136`, called at `:33627`). An effect that draws the last card and then asks something reaches that question within the same frame. A person never gets to answer it: the next frame ends the game first. The bridge, though, reads the question at once, so a recording can hold one more decision after the deck is empty. 5 of the 1,000 recorded games end that way (games 0, 59, 111, 164 and 498). In each, the sim's result is the engine's: the player with no cards loses.
- **What the rules say.** CR 9-2-1-2: a player with 0 cards in their deck meets a defeat condition. CR 1-2-2 and 9-1-2: they lose at the next rule processing, which happens at once. So no player gets another decision. The engine ends the game there (D005).
- **How the replay test excuses it.** Only the recording's last decision, and only when the engine's game has already ended by deck out with the recording's winner, and the recorded table shows the loser's deck empty. That decision is skipped. Nothing else is excused, and the result is still checked.
- **Note for D005 (2026-11-14).** D005 says checking after every move "matches the sim in practice". D021 is the one place it doesn't: the bridge can record a question the sim asks within the frame.

## D022 The battle ends while a replacement for a [Trigger]'s removal still waits

- **Kind:** `rule_fix`. **Status:** provisional. **Cards:** a [Trigger] that removes a Character, here OP06-058 Gravity Blade Raging Tiger, against two replacements that cover it, here two OP17-045 Kyos.
- **What the sim does.** When the first replacement is declined, the sim finishes the [Trigger] and ends the battle at once, although the second replacement is still waiting for the same removal. The second replacement is then asked in the main phase, with no attack, the [Trigger] card already in the trash, and the battle's power boosts gone. The 1,000 recorded games show it 3 times: game 122 moves 158 to 162, game 517 moves 83 to 88 and game 543 moves 125 to 130.
- **What the rules say.** CR 8-1-3-4-4: a replacement replaces part of an effect's processing while that effect is still in progress, so the [Trigger]'s effect isn't over until its removal is settled. CR 10-1-5-3: the [Trigger] card is in no area until then. CR 7-1-4-1-1-2 and 7-1-5: the [Trigger] belongs to the Damage Step, and the End of the Battle comes after it. The engine keeps the battle going until the [Trigger]'s effect, waiting replacements included, has resolved.
- **How the replay test excuses it.** Only at a decision where both the recording and the engine are asking the same replacement prompt, and the engine is still using a [Trigger]. The recorded table may show the main phase, no attacker and no defender, the [Trigger] card as the last card of its owner's trash, and each card the engine has boosted for the battle at its power without that boost. Every other field must match. Once the [Trigger]'s effect ends, the engine's battle ends too, and every table after that must match.

## D023 When a just-played Character stops being "sick"

- **Kind:** `reading`. **Status:** provisional. **Cards:** every Character.
- **What the rules say.** CR 3-7-4: "Played cards cannot attack on the turn in which they are played unless otherwise specified." The rules don't say when a marker for this should be cleared.
- **What the sim does.** It keeps a Character marked "sick" through the opponent's whole turn, and clears it at the start of its owner's next turn. All 24 saved games show this; 22 of them stopped on it before the engine matched it.
- **What the engine does.** The same as the sim (decided by the lead on 2026-11-14, `core/src/rules/turn.rs`, test `summoning_sickness_ends_at_its_owners_next_turn`). It is rules-equivalent for attacking: a Character can't attack on the opponent's turn anyway, and one played on the opponent's turn (by a [Trigger]) is cleared at the start of its owner's next turn, so it can attack then.
- **What it changes.** The mark reads true on the opponent's turn, in the engine's view and in the table the AI sees, as it does in the sim. An effect that asked "was this played this turn?" on the opponent's turn would need care. No Rocks or Buggy card asks that.
- **How the replay test excuses it.** It excuses nothing. This entry exists so Zach can confirm the reading.

