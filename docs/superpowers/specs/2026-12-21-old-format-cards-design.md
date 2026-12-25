<!-- Engineering design, written by a worker on 2026-12-21, read and agreed by the lead. Open for Zach: section 4 (cards whose data differs from the text) and the recordings. -->
# The sim's older card format: how our engine can play it

Read only. `G` = `decompiled-1.46b/GameplayLogicScript.cs`, engine = `wt-next5/engine`. "Old" = `cardActions`, "new" = `actionV3s`. Scripts beside this file in `legacy-design-py/` (`python3 -I`); `tr.py` is a rough translator for all 100 cards. "Read" means seen in the code, "seen" means seen in a real game log. Nothing was built, tested or recorded.

## In short

1. **Translate** each old action into the sim's newer JSON at load, then run it through our own `v3::convert`. The sim's author did the same by hand: 46 of the 100 cards share an ability's words with a newer card we can copy from.
2. **60 of the 100 need no new engine piece** (63 with wave 6). 18 settings of the newer format and 6 settings of our own do the rest.
3. **Today's recorder can't play old cards at all** (part 1.5). This comes first: Phase 4's Step 0 as written would give 60 games that prove nothing.
4. **The replay needs a new way to compare**, because the sim pays when the target is picked and the translation pays first (as CR 8-3-1 says).
5. **First wave: 38 cards**, no new piece. About 120 games give roughly 22 of them a place, about 60 more bring it to about 32. Both need Zach's yes, and the recorder must be repaired first.

## 1. What the old format is

### 1.1 The data
A card has a list of `CardAction { actionDescEng, actionTrigger, actionEffect }` (`CardAction.cs`), two flat structs of 147 and 283 settings. There are **no steps and no targets**: one action is one pick loop, and what a setting means depends on the others in the same action. No card has both formats. 478 cards: 100 Standard (136 actions, 118 settings), 378 others (518 actions, 246 settings), 280 settings in all. The 136 actions have 114 different combinations, 107 of them used once.

`python3 -I count.py` prints every setting with both counts. The Standard ones (count in the 100 / in the 378):

| Kind | Settings |
|---|---|
| When | OnPlay 37/110, ActivateMain 22/84, Passive 20/83, Trigger 20/91, OnAttack 14/55, Counter 8/24, OnBlock 3/4, OnKO 3/24, EndOfTurn 2/9, OpponentAttack 1/11, PreKO 1/1, LifeReachesZero 1/0, OncePerTurn 12/32, YourTurn 2/18, OpponentTurn 2/7 |
| If | DonX 9/71, DonCount 8/4, LeaderColorCountOrMore 6/0, RequiresLeaderType 4/41, MyPowerXOrMore 4/0, HandX 3/3, LifeLessThan 2/3, FieldHasCategory 2/0; once each: RequiresLeader, CharacterCount, OtherAllyPowerXOrMore, LeaderHasZeroPower, PlayerRestedCharacterCount, ZeroDon, TrashCount, NameInYourField, OpponentLifeOrLess |
| Price | TrashX 12/37, SelfTap 5/23, DonTap 5/22, DonMinus 4/44, SelfTapCharacters 3/3, ReturnTrashX 3/3, SelfTapCostOrMore 2/0, TrashSelf 2/4; once each: TrashCategories, SelfTapNotNames, BottomDeckAlly, BottomDeckStage, TakeLife, DeployCharacterAsCost |
| Filter | CostOrLess 21/94, OnlyCategories 18/61, OnlyTypes 6/16, PowerOrLess 5/2, ExtraTargets 5/11, NotNames 4/17, OnlyRested 4/15, OnlyColors 3/17, LowLifeThreshold 2/6; once each: CostOrMore, OnlyNames, OnlyCategoriesOrTrigger, SecondaryTrashCount, DrawRequiresCategoryInPlay, KO2ndCostOrLess |
| Does | DrawCards 18/31, Blocker 16/41, TopDeck 11/36, HandTopDeck 10/31, BuffCombat 9/14, KOCostOrLess 7/39, BuffAny 7/10, DeployCharacter 6/28, Deploy 5/35, GainActiveDon 5/10, RestOpponentCharacter 5/28, TrashCards 5/11, KOCostOrLessOpponentLife 5/0, BuffOpponentCharacter 4/15, and 3 or fewer: BuffOpponent, KOPowerOrLess, Rush, ReturnAnyCharacter, ActivateSelf, DrawAfterTrash, NoBlocker, ActivateCharacter, ChangeOpponentCost, TopDeckTopOrBottom, SendHandToBottomAfter, PlaceAnyCharacterOnDeckBottom, BuffSelf, OpponentFieldCostChange, AddDeckToLife, and 28 used once |

The largest settings only the 378 have: ActivateDon 10, MillDeck 10, GainBanish 6, DoubleAttack 6, then PlayFromDeck, BuffLeader and TrashRemainingTopDeck 5 each. `Mandatory` (Kaya) only removes the way out.

### 1.2 The order the sim runs things in

| Step | Where | What |
|---|---|---|
| Offer | `CanUseCardAction` 27544-27884 | All conditions, once, when queued or pressed. **Some abilities aren't offered without a target** (27655 `ActivateCharacter`, 27663 `KOCostOrLess` when nothing is drawn), the [Trigger] question included (28097, 28720). `HandX` reads the acting player's hand (27715) |
| Queue | `QueueUpAction` 11603 | Twice only if neither once-per-turn nor `TrashSelf` |
| By itself | `ResolveAutomaticAction` 34149, test at 34166 | An action with no price, pick, look or answer runs **at once, with no question and no "which first"**. 15 actions of the 100 (`auto.py`; it also prints Chaka's, who does ask) |
| "Use this?" | 33315 | `[Cancel, UseOnPlay]` if it has a price and isn't [Activate: Main], [Counter] or [Trigger] |
| First effects | `DoActionFirstEffects` 32493 | **Draws first**, unless `DrawAfterTrash`; waits only for DON!! to return and Characters to rest (33335) |
| Early DON!! | `TapEarlyDon` 32483 | An Event with `DonMinus` rests its cost here |
| Prices that are picks | `DoActionToTarget` 19572 to 19862 | One card a click: trash or place own Characters, rest own Characters, play as a price, return DON!!, trash from hand, trash to deck |
| The pick | `CardIsViableTarget` 17500, `DoActionToTarget` 20117 to 20687 | With `ExtraTargets`: a power cut lands at each click (20669), a K.O. or a boost only when the last one is picked (20681) |
| **Prices that aren't picks** | `PayActionCost` 17802, called at 20715 | Only **now**: Event to the trash and its DON!! rested, then rest self, rest DON!!, take Life, trash self, Stage to the deck |
| The effect | 20747 to 22095 | Fixed order in code, not the text's: add to Life, Life placement, give DON!!, power, play the [Trigger] card, K.O., set active, counter, play from hand, return, deck bottom, [Rush], DON!!, cost, extra turn |
| End | `PostDoAction` 22136 | Queued K.O.s, then the next waiting effect |

**What is optional.** `Cancel` shows unless `ActionCanBeCancelled` (32722) says no: a forced trash or put-back, all Characters to the deck, an Event with `DonMinus`. `PlayWithNoEffect` ("pay and pick nobody") shows only for the list in 11814. So OP05-025, 027 and 028 and most plain [Main] Events **can't be used for nothing**.

**What ends it.** `Cancel` goes to `EndActiveActionEarly` (25389): free if nothing was drawn, trashed, rested, returned or picked; else the rest of the price is paid and the effect is lost (25402).

### 1.3 Where it differs from the newer format

| | Old | New (and CR 8-3-1, 8-4-1) |
|---|---|---|
| Event | In the hand, unpaid, until the pick | Trashed and paid in step 0 |
| Rest or trash self, DON!! | With the pick | Before it |
| [Trigger] card during its effect | **In the hand** (hence the "+1" at 27643 and 16556) | In the trash (D010); ours: no area |
| [Counter] Event | Adds to `iCounterAmount`, so only the attacked card gets it (21399-21442) | The player picks a card, which gets battle power |
| [Blocker] ban | Read when the attack is declared (10544-10562) | An effect that resolves |
| Negated card | `BuffSelf` (26870) and `OpponentFieldCostChange` (30062) **don't ask** whether the card is negated | Asked |

**Seen** in ranked logs (`use.py`): Bad Manners Kick Course puts the price card in the trash first (10 cards), then itself (11), and logs "Counter 3000" with no card named. Enel trashes a card **first** and adds the Life card after; his text says the reverse. Samurai rests one Character per click, then draws 2.

### 1.4 What a recording would show
`StateWriter.Effect`: `card`, **`step` always 0**, `targets` = main target and picks so far. `shown` = the looked-at cards. No `placed` or `to_top` for a put-back (`PutBack.Arranging` asks `UsesV3`). Buttons our engine has no name for (`ButtonKind` has 17): `UseOnPlay`, `PlayWithNoEffect`, `DrawNone`, `TopDeckToTop`, `TopDeckToBottom`, `AddTopLife`, `AddBottomLife`, `ReturnToHandInsteadOfKO`, `TopLifeInsteadOfKO`, `BottomLifeInsteadOfKO`.

**Games that hold an old card: none** of 1.46b's 3,626, 1.45b's 1,050 or 1.45a's 1,000. But 974 of the 4,257 ranked logs hold one of 32 Standard ones: OP01-016 548, OP05-119 351, OP04-016 291, OP05-067 206, OP01-055 101, OP05-098 56, the rest 10 or fewer. They show the order of events, not the options, so they can check a translation but not earn a place.

### 1.5 The recorder can't play them (`~/Work/optcg-ai/bridge`, read)
1. `ActionEnumerator.MainPhase` asks `Engine.CanUseV3Action`. On an old card that throws, which counts as "no": **no [Activate: Main] or [Main] is ever listed**.
2. `Engine.ViableTarget` calls only `CheckCardIsViableTargetV3`: **no target is ever listed**. A question then has only its buttons, and one with no button (Kaya's "trash 2 cards") gives an empty list, so the game would hang.
3. `CanCounter` asks `V3Actions().Any(...)`: **no [Counter] Event**.
4. A put-back lists only Finalize (the laid-out order), which is enough.

Repair, about 40 lines: for an old card use `CanUseCardAction(go, action, i)` and `CardIsViableTarget(aca, go, actor, action)`. **Careful:** asking about a hand card at a trash price *removes a waiting effect* of that card (16678-16682), so copy `acaPending` before asking and put it back after.

## 2. Two ways to build it

### 2.1 What a translation can't keep

| # | The sim does | A translation does | Can the end differ? |
|---|---|---|---|
| 1 | Pays with the pick | Pays first (rule) | No, except the order in the trash |
| 2 | Won't start some abilities without a target, or be used for nothing | Offers them (rule: "up to 1") | Yes, more is allowed |
| 3 | Runs 15 actions at once, before any "which first" | Asks (CR 8-6-1) | Yes, the player may choose |
| 4 | Counter only for the attacked card | Any own card, as the text says | Only if another card is picked, or after a redirect (D043) |
| 5 | OP05-104: draws, trashes, then places the Stage | Stage first | Only with an empty deck |
| 6 | OP05-098: trashes, then adds Life | Text's order | No |
| 7 | OP05-084, 092, 066, 101 work while negated | They don't | Yes, the sim is wrong |
| 8 | OP02-013's second half is an action of its own, run first | One ability of two steps; slot 1 stays empty so the numbers don't move | No |

None of these is a loss: each is what the rules or the text say. **No card of the 100 is impossible to translate.** Six things have no newer setting and need a piece of our own: `legacy.NoBlocker` (this battle only, with a power limit; OP01-120, OP05-016), `OnlyCategoriesOrTrigger` (OP05-002), `OtherAllyPowerXOrMore` (OP05-003; the newer `CharacterPowerXOrMore` counts the card itself), `TempGainDoubleAttack` (OP05-080), `LifeReachesZero` (OP05-098), `TakeAnotherTurn` (OP05-119).

### 2.2 The two compared

| | (a) Translate | (b) An interpreter for the old form |
|---|---|---|
| Size, my guess | Translator 600-800 lines, replay part 300-400, 24 pieces of which 18 also serve newer cards | 2,500-3,500 lines: `DoActionToTarget` alone is 2,700 in C#, the target checks 1,300, 35 counters |
| Matches a recording | Not step by step; needs the span of 2.4 | Step by step, sim faults included |
| Rules | Right by default | Every row of 2.1 needs a repair inside it |
| Board words, seat copy, "acted" steps, tested list, unpayable prices | There already | All a second time |
| The 378 others | `tr.py` already reads every setting of 178 of them | More of the same engine |
| **Can go quietly wrong** | A setting read in the wrong sense for its combination; a condition put on the ability that belongs to a step; a difference excused too widely in the replay | Two engines drift apart: an "instead", a negation or a new watcher is built in one only |
| Proven by | A pinned file, newer twins, and recorded games | Recorded games |

18 shared settings: `proc` DonXOrMore, LeaderColorCountOrMore, PowerXOrMore, OnBlock, FieldIsOnlyCategory, CharactersOrMore, LeaderPowerZero, SelfRestedCharacters, OrDonIsZero, OppLifeXOrLess; `target` CostOppLifeOrLess, CombinedPowerXOrLess, SecondCostOrLess; `effect` OpponentFieldCostChange, AllCharsEffectImmune, FieldRushCharacters, DrawIsHidden, ShuffleDeck. After wave 6, 35 newer Standard cards lack only one of these (`share.py`).

**Recommendation: (a).** It is the plan's expectation, and the code supports it.

### 2.3 The translator
- New `crates/cards/src/legacy.rs`: `translate(kind, cost, action) -> (Value, unread settings)`. The output is the sim's newer JSON; `def.rs` 216-225 passes it to `convert`. So `optcg pieces` names missing pieces by the sim's own names and ranks them with the newer cards'. A setting nobody read becomes `legacy.<name>` and refuses the card.
- **Keep the numbers:** old action `i` stays ability `i`. The recording's `choice` and the once-per-turn mark depend on it.
- **The order it writes:** Event or [Trigger] step 0 (`TrashSelf`, `DonTap`); DON!! to return; cards to trash, with rest self or DON!! in the same step (as the twin OP09-099 has it); other prices; then the text's order. Prices: `Required`, `FullTargetsRequired:[0]`, Cancel allowed. Picks: `NoCancel`. `RestSelf` brings `Active`; `ActivateSelf` brings `Rested` (27683). Where a price isn't a pick and the ability isn't [Activate: Main]: `ConfirmAction`.
- **Pin it:** `engine/cards/legacy-1.46b.json` holds each card's translation; a test compares. A second model reads each entry against the card's words and `G`. A combination that isn't in the file stays refused, even when every setting was read. That closes the first quiet risk.
- **Twins as a test:** for each ability with the same words on a newer card (`twins.py`), the two translations must be equal but for numbers and types. One known difference: newer cards ask before "add up to 1 DON!!", old ones don't.
- `ButtonText` of the choices (OP05-055, 043, 096, 111) must be keys the board has words for, or `no_prompt_shows_a_key` fails.
- `legacy_card_actions_refuse_the_card` (`cards/tests/load.rs` 179) and the `legacy.cardActions` filters (`cli/src/bundles.rs` 282, `pieces.rs` 24) change with it.

### 2.4 The replay: compare at the borders
New `conform/src/old_format.rs`, used by `follow.rs`. A **span** starts at a recorded decision whose `effect.card` is an old card and ends at the first one with another effect or none.
1. The tables must be equal before the span.
2. Inside it, sort recorded clicks by what they are (hand, own field, other field, looked at, trash, DON!!) and use them to answer the engine's questions, whatever the order. `UseOnPlay` is "yes", `PlayWithNoEffect` and `DrawNone` are "none", `Cancel` is "no", or "none" once a price was paid.
3. **For each pick the set of cards offered must be the same.** Only buttons, order and half-paid tables are not compared.
4. After it, the whole table must be equal: hands, Life, deck order, DON!!, power, cost, rested.

Four things outlast a span and each needs a narrow entry: the order in the trash of the cards this effect put there (adopt the recorded one, as D010 does); `counter_amount` in the sim against battle power on the attacked card (compare the sum until the battle ends); an ability the engine offers and the sim doesn't (only for the reasons at 27655 and 27663, recomputed from the table); and an automatic old effect that the sim ran before the engine's "which first". A fifth covers the negated passives. Take the next free numbers after wave 6's entries.

A recorded `Cancel` after part of a price stops that game as "left the rules" (as D027). Count the spans compared, so a run that skipped them all can't look clean.

## 3. Hidden cards

| Action | Cards | Who knows what | `knowledge.rs` |
|---|---|---|---|
| Look at the top, show one, rest to the bottom | OP01-016, OP02-005, OP05-015, 021, 034, 064, 076, 101 | Taken card: both. The rest: owner | `begin_look`, `end_look`, `show_cards`: there |
| Look, take one unseen | OP05-043 | Owner only | Needs `DrawIsHidden`; if forgotten the card is told to the opponent |
| Look, all back on top or bottom | OP05-055 | Owner; both see which end | There (ST12-013) |
| **Hand card to the deck, face down** | **OP05-046, OP05-054** | Owner | **The known gap: hold back** (as OP06-045, same words) |
| Draw; Life to hand; deck to Life | every draw; OP05-060; OP05-098, OP05-115 | Owner; owner; nobody | There |
| Trash to the deck bottom | OP05-079, 088, 093 | Both, with place | FULL stays |
| Trash into the deck, shuffled | OP05-080 | Both know the names, nobody the places | New with `ShuffleDeck`: keep identity, drop position |
| Field to the deck | OP05-048, 051, 056, 104, 119 | Both | There |
| Character to Life | OP05-111 face up; **OP05-096 face down** | Both | 111: `ForcedFaceUp`. 096: known, but lies face down |

**Questions that must not tell anything.** The sim asks whether or not the hand can answer: OP05-111 ("play 1 [Kotori]" as the price), OP05-002 (a {Revolutionary Army} card as the price), OP05-004, 018, 033, 075, 101, 112 (play from hand). Ask them always. An engine that skips an "unpayable" price would show the opponent that the card isn't there. Safe to skip, because public: hand size, DON!!, trash, field, Stage.

## 4. Text against data, all 100

Numbers, names and types were compared by script (`sig.py`): no difference. The rest I read.

**The data does more, or something else: hold back for Zach**

| Card | Why |
|---|---|
| OP05-031 Buffalo | Text "with a cost of 1", data "1 or less": may set a Character cut to cost 0 active (as OP07-062) |
| OP05-096 I Bid 500 Million!! | Text "to the top or bottom of their Life cards **face-up**", data without `ForceFaceUp`: it goes face down |

OP05-046 and OP05-054 are held for hidden cards (part 3). OP02-005 and OP05-112 have the same "1 or less", but no Character of 1.46b has a printed cost of 0 and they pick from deck and hand; look again with each new set.

**The data does less (a note; the translation gives the text's version unless marked †, where I would follow the data)**

| Cards | What is missing |
|---|---|
| OP03-072, OP03-097, OP04-016, OP05-018, 037, 039, 095, 114 | [Counter]: only the attacked card, not "1 of your Leader or Characters" |
| OP05-028 | Not usable without a Character of cost 2 or less |
| OP05-025, 027 | Not usable for nothing |
| OP05-094, 096, 116 | [Main]: not playable without a Character to pick |
| OP05-039 | [Trigger]: not offered without a Character of cost 5 or less |
| OP05-047 † | "Then, +1000 power" only with 3 or fewer cards in hand; the text ties only the draw to that |
| OP05-059 † | The return, too, needs a multicolored Leader; the text ties only the draw to that |
| OP05-060 † | With 1 or 2 DON!! the Life card can't be taken for nothing |
| OP05-008 | Always 2 DON!!, never just 1 |
| OP03-072 T, OP05-060, 067, 073, 078 T, 115 T, 119 † | "Up to 1" DON!! or Life card can't be declined |
| OP04-083 | Covers only the Characters on the field at that moment (the newer setting too) |

**The sim's order or timing differs, the text wins:** OP05-098, OP05-104, OP02-013 (part 2.1); OP05-016 ([Blocker] ban read at the declaration, so power gained by another [When Attacking] effect doesn't count).
**The sim is wrong while negated:** OP05-066, 084, 092, 101.
**A price that can't be paid is offered (D025's case):** OP05-026, OP05-032 with no other active Character of cost 3 or more; OP05-032 with only another Pica.

**The same (65; four have a remark above):** OP01-016, 039, 055, 120; OP02-005; OP03-044, 048, 122; OP04-077, 096; OP05-002, 003, 004, 005, 006, 007, 009, 010, 011, 013, 014, 015, 017, 020, 021, 022, 023, 024, 033, 034, 036, 041, 042, 043, 046, 048, 049, 050, 051, 052, 054, 055, 056, 061, 062, 063, 064, 068, 070, 072, 075, 076, 079, 080, 086, 088, 090, 093, 102, 103, 105, 111, 112, 113, 118.

## 5. A first wave of 38

All need no new piece, none is held back, and most have a twin.

| Group | Cards | What it proves |
|---|---|---|
| [Blocker] | OP04-077, OP05-013, 024, 052, 113 | The path from load to list |
| One pick | OP05-006, 010, 014, 023, 042, 048, 049, 051 | The span with one click |
| Look and take | OP01-016, OP02-005, OP05-015, 064, 076, 021, 034, 055 | `DrawNone`, put-back, hidden cards |
| Price, then effect | OP05-025, 027, 028, 033, 041 (Leader), 073, 105, OP01-055 | Paying before and after the pick |
| [Counter] and [Trigger] | OP03-072, OP03-097, OP04-016, OP05-037 | Counter amount, trash order, the [Trigger] card's place |
| Conditions and draws | OP03-044, OP05-050, 067, 086, 090 | Automatic effects |

Left for later: OP03-048 (no [Nami] Leader works), OP05-032 (needs wave 6's `PreKO`), and OP02-013, OP03-122, OP05-008, 018, 020, 022, 026, 039, 056, 075, 078, 079, 088, 094, 095, 101, 104, 111, 112, 115 (two parts or rarer paths; no new piece either, so they are wave two). **Then OP05-119 and OP05-098**, each one piece of our own: people play them more than almost any other old card.

**Build order:** (1) recorder repair, and 5 games to see that every kind of option is listed; (2) translator, pinned file, twins; (3) `old_format.rs`; (4) the wave.

**Tests that would catch a wrong build**
1. Each card's own words, in the style of `cards_blackbeard.rs`, and the case with nobody to pick: OP05-025 may rest himself for nothing, OP05-028 is offered without a target.
2. OP05-027 with a full field and an "instead" effect: he is trashed before the pick.
3. OP05-033 with 5 Characters: one is trashed to make room, she herself included.
4. OP04-016: price card and Event both in the trash; the boost ends with the battle; a boost on a card that isn't attacked changes nothing.
5. OP05-073 [Trigger] with 1 DON!! and with none; OP05-105 with an empty hand: not offered, and the card in question never counts as a card to trash.
6. OP05-050 with 5 and 6 cards after he is played; OP05-067 at 3 and 4 Life; OP05-086 at 9 and 10 cards in the trash.
7. OP05-041 used, then again in the same turn (no), and next turn (yes); declined at the price, it can still be used.
8. Two effects at once, one of them automatic: the order is asked.
9. `seat_copy.rs` and the view tests with the eight look cards. A swapped pair of unseen cards must give the opponent the same view.
10. The replay part: hand-made recordings where one offered card is missing, a power is off by 1000, or a hand differs after the span. Each must fail.
11. An unknown setting, and a known one in a combination that isn't pinned: refused by name.
12. 2,000 random games end.

**Games** (method of `sim2.py`: 24 places for asked cards a game, measured share that pass, 0.8 for new effects that first need repairs; a guess, not a measurement)

| Run | Decks per card | Likely in the list | Busy Mac |
|---|---|---|---|
| 20 games, a trial of recorder and replay | 13 | about 8 | 2 min |
| 120 games | 76 | about 22 of 38 | 10 min |
| then 60 games with the 16 left | 90 | about 32 of 38 | 5 min |

One run of 200 gives about 28, so two runs are better. The likely stragglers are the seven with a [Trigger] (3 uses each) and OP05-006, whose only working {Revolutionary Army} Leader is OP13-004. **All of it needs Zach's yes.** Before any run, the 974 ranked logs can check the order of events for OP01-016, OP04-016, OP05-067 and OP01-055 free of charge.

## 6. What I'm not sure of

| Question | How to settle it |
|---|---|
| That the recorder fails as in 1.5 | Read only. The 5 games after the repair, with a log line for each old question |
| Does probing `CardIsViableTarget` change anything besides `acaPending`? I found nothing else | `Progress.Signature` before and after each probe |
| "The sim is right unless it breaks a basic rule": are paying first, and an order question instead of automatic effects, covered? I say yes (CR 8-3-1, 8-6-1) | Zach, once, for the whole format |
| The three †-cards OP05-047, 059, 060: data or text? | Zach. The text needs a condition moved to one step, no new piece |
| Does the span stay narrow when a watcher of another card (a redirect, an "instead", [On K.O.]) falls inside it? | The trial's 20 games. If it fails often, end the span at the first other effect and start a new one |
| Exact place of an automatic effect among [Trigger]s in a double hit (34512) | Only in the first wave through OP05-050 and 067; watch for it in the trial |
| OP05-119: who refreshes what in the extra turn (`SecondTurn_Internal` 24598; the turn count stays), and how long "until your next turn" effects last | Its own page before building; the 351 ranked games show it |
| OP05-098: 0 Life reached in a double hit, or by a price in the opponent's turn (27975 is called from 23 places) | Its own page; 56 ranked games, and the official Q&A |
| My sizes and the share that pass | The first wave's real numbers |

**Corrections to Phase 4 of the plan:** Step 0's 60 games can't work before the recorder is repaired. "An older effect that plays a card from the deck shuffles it" concerns none of the 100. Its rule for backing out is right (25402). Its 118 settings are right, but need 24 new pieces, not 118.
