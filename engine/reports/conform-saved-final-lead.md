# Replay test report conform-saved-final-lead

## Summary

We replayed 24 games recorded from the sim through the Rust engine. At every decision the engine had to offer the same options and reach the same table as the recording.

- 24 played all the way through with every difference explained by an entry in `differences.md`.
- No game stopped at a difference nothing explains.
- 3562 of the 3562 decisions reached matched in full. 0 engine moves were found by searching and could not be compared with anything the sim recorded.
- Known differences were used 1884 times (the last section counts them by entry).

## Games

| Game | Decisions reached | Matched | Excused | Not compared | Result |
|---|---|---|---|---|---|
| 1000000 | 73 of 73 | 73 | 37 | 0 | ok |
| 1000001 | 85 of 85 | 85 | 32 | 0 | ok |
| 1000002 | 103 of 103 | 103 | 32 | 0 | ok |
| 1000003 | 127 of 127 | 127 | 104 | 0 | ok |
| 1000004 | 82 of 82 | 82 | 12 | 0 | ok |
| 1000005 | 130 of 130 | 130 | 75 | 0 | ok |
| 1000006 | 154 of 154 | 154 | 114 | 0 | ok |
| 1000007 | 187 of 187 | 187 | 95 | 0 | ok |
| 1000008 | 139 of 139 | 139 | 53 | 0 | ok |
| 1000009 | 114 of 114 | 114 | 15 | 0 | ok |
| 1000010 | 123 of 123 | 123 | 69 | 0 | ok |
| 1000011 | 112 of 112 | 112 | 7 | 0 | ok |
| 1000012 | 119 of 119 | 119 | 48 | 0 | ok |
| 1000013 | 187 of 187 | 187 | 125 | 0 | ok |
| 1000014 | 192 of 192 | 192 | 106 | 0 | ok |
| 1000015 | 186 of 186 | 186 | 96 | 0 | ok |
| 1000016 | 211 of 211 | 211 | 148 | 0 | ok |
| 1000017 | 254 of 254 | 254 | 220 | 0 | ok |
| 1000018 | 128 of 128 | 128 | 46 | 0 | ok |
| 1000019 | 193 of 193 | 193 | 117 | 0 | ok |
| 1000020 | 122 of 122 | 122 | 31 | 0 | ok |
| 1000021 | 146 of 146 | 146 | 90 | 0 | ok |
| 1000022 | 177 of 177 | 177 | 93 | 0 | ok |
| 1000023 | 218 of 218 | 218 | 119 | 0 | ok |

## Why games failed

No game failed.

## First difference in each failed game

None.

## Known differences used

| Id | What | Kind | Status | Times used |
|---|---|---|---|---|
| D001 | Buggy's leader ability offered without 5 DON!! to pay for it | offered_not_allowed | provisional | 0 |
| D002 | Attack offered when the attacker has no target it can reach | offered_not_allowed | provisional | 0 |
| D003 | Ordering looked-at cards put back on the deck | bridge_doesnt_list | provisional | 90 |
| D004 | Life cards placed right after each player's own mulligan instead of after both | rule_fix | provisional | 24 |
| D005 | A player whose deck reaches 0 loses at the rule check after each move, not halfway through a step | reading | provisional | excuses nothing (a reading for Zach to confirm) |
| D006 | Both decks empty at once: the sim makes seat 0 lose, the rules make both players lose | rule_fix | provisional | 0 |
| D007 | Cancel offered while choosing an attack target | offered_not_allowed | provisional | 0 |
| D008 | The hit Life card is already in hand during the [Trigger] question | rule_fix | provisional | 10 |
| D009 | A Character counter always adds to the card being attacked | reading | provisional | excuses nothing (a reading for Zach to confirm) |
| D010 | A [Trigger] card is in the trash while its effect runs, instead of in no area | rule_fix | provisional | 20 |
| D011 | The order question lists effects that can't go first | offered_not_allowed | provisional | 0 |
| D012 | A [When Attacking] effect still resolves after its attacker left the field | rule_fix | provisional | 0 |
| D013 | The owner, not the resolving player, orders the Characters Gravity Blade puts on the deck bottom | rule_fix | provisional | 14 |
| D014 | A can't-attack lock ends at the end of the locked card's owner's turn | reading | provisional | excuses nothing (a reading for Zach to confirm) |
| D015 | The sim keeps the sick mark on cards that left the field | rule_fix | provisional | 1723 |
| D016 | A replacement offered that can't be carried out (Kyo with fewer than 2 cards in hand) | offered_not_allowed | provisional | 0 |
| D017 | The remover is the controller of the removing effect, including a step handed to the opponent | reading | provisional | excuses nothing (a reading for Zach to confirm) |
| D018 | A second replacement asked for a removal already replaced | offered_not_allowed | provisional | 0 |
| D019 | A battle's power boosts end before the [Trigger] question instead of at the end of the battle | rule_fix | provisional | 3 |
| D020 | A second replacement carried out for a removal already replaced | left_rules | provisional | 0 |
| D021 | A decision recorded after a player's deck has run out | picked_no_effect | provisional | 0 |
| D022 | The battle ends while a replacement for a [Trigger]'s removal still waits | rule_fix | provisional | 0 |
| D023 | A just-played Character stays marked sick until its owner's next turn starts, as in the sim | reading | provisional | excuses nothing (a reading for Zach to confirm) |
