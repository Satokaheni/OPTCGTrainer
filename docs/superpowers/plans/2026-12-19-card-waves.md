# Every card: Implementation Plan (plan 2 of 2, the card waves)

> **State, 2026-12-20:** the ranking, the guide for one piece, wave 1 and the first 300 games of Phase 1 are done and live: 220 cards proven, 269 more Standard cards have every piece. Wave 2 is being built. More recording (about 3,000 games for milestone 1, 2 hours in all) waits for Zach's okay.

> **For agentic workers:** built with pstack (Multi-phase plan, with swarm for work that shares no files), like plan 1. Steps use checkbox (`- [ ]`) syntax. No git, no commits, no PRs.

**Goal:** Every card of the newest sim works on the board, so Zach can build and play any deck they want.

**Architecture:**
- A card works when the engine has every effect piece it uses and recorded sim games have shown each of its abilities doing what the sim does (the tested list, plan 1 Task 3).
- Work goes in **waves**. A wave is a bundle of pieces that together free the most cards, then recordings aimed at those cards, then fixes until every recorded game replays clean.
- The older card format is translated into the newer one when the card list is loaded. The engine keeps one way of running effects.

**Tech Stack:** Rust, the sim bridge (C#) for words and recording, Python for the recorder.

**Spec:** `docs/superpowers/specs/2026-12-19-any-deck-design.md`, "Cards, in waves". Zach asked for every card on 2026-12-19: "ok we need to include that in our rust engine plan as well". This plan was written and started while Zach was away, on their words "make your own decisions using pstack". They can change any of it.

## Where it starts (sim 1.46b, counted 2026-12-19)

| Cards | All | Standard |
|---|---|---|
| In the list | 3,087 | 2,397 |
| No effect data, so they play already | 309 | |
| No missing piece, waiting for a recording | 592 | |
| Missing at least one piece | 2,186 | 1,648 |
| Of those, in the older format | 478 | 100 (85 from OP05) |

488 pieces are missing in all, and 230 of them are needed by one card only. The older format counts as one piece here, but it is about 118 settings for the 100 Standard cards (Phase 4).

Without the older format, half of the blocked Standard cards takes 103 pieces in the order `optcg pieces` prints today, because that order sinks pieces that only work together. Picked as bundles, 51 pieces free 830 cards. But a card only counts once it is tested, and 97 of those 830 would have no Leader that lets them act. **62 pieces make 834 of them testable.** The piece most cards lack is picking a single DON!! card (224 Standard cards), and it ranks 162nd today.

**Leaders come first.** Only 10 Leaders have every piece, and none of them is green, purple or yellow. 149 of the 592 ready cards fit no deck, and 16 more fit one whose Leader doesn't let them act. So 427 can be tested today, 545 after Phase 3's first bundle and 574 after all 62 pieces. By then 59 Leaders work, at least 12 in each color. The last 18 ready cards wait for one certain Leader (such as Boa Hancock or Kuro) in Phase 5.

## Milestones

| | Done when | Phases |
|---|---|---|
| **1** | The ready cards that have a Leader are tested (574 of 592), half of the blocked Standard cards are tested and work (824 of 1,648), and every color has Leaders that work | 1, 2, 3 |
| **2** | Every Standard card works or is on the list for Zach, the 100 older-format ones included | 4, 5 |
| **3** | Every card works or is on that list | 6 |

**The AI training build waits for this plan, through milestone 3.** Zach, 2026-12-19, about 22:57: "Ok we need to make sure the rust build finishes first with all the cards and everything Along with the ability to build your own deck and save it similar to the sim and similar to oplaytcg" (passed on by the AI training session). So this plan starts right after plan 1 and runs to the end.

## Global Constraints

Plan 1's Global Constraints hold, word for word, with 1.46b for 1.46a. In short: no git, the "Must not change" list, refused and never half-played, hidden cards stay hidden, the 23 approved differences stay, tests first, and the sim is right unless it breaks a basic rule of the game. And:

- **Recording:** one run at a time, at most 300 games (about 25 minutes on the busy Mac). A run over 30 minutes goes to Zach first.
- **One writer at a time for pieces.** Every piece touches `v3.rs`, `order.rs` and the same two condition functions. The second worker reads the sim's code for the next bundle, records, or groups differences.
- **Disk:** the recorder deletes the sim logs its own run made, only in the data folder of the `sim/<version>` copy it recorded on, once the games are saved. It never touches the training copy's folder or Zach's. Under 10 GB free, stop recording and tell Zach.
- **The board changes to a new card set only when nothing is lost.** `tested-<version>.txt` isn't written before it holds every card of the current set's list, and every card that is playable now in a deck of `decks/mine/`. A grey card in a saved deck doesn't hold it back.
- **Load:** at most two workers build at the same time on this Mac, three cores each. A recording counts as one of them.
- **A card in a deck Zach saves goes first.** Read `decks/mine/` at the start of every wave.
- **A card that can't be made to work** goes in `engine/docs/cards-not-working.md`: the card, why, and what it would take.

## How much recording

| Milestone | Cards to test | Games, about | On the busy Mac (12 a minute) | On a quiet Mac (39 a minute) |
|---|---|---|---|---|
| 1 | 1,408 | 3,400 | 4 h 45 min | 1 h 30 min |
| 2 | 832 more | 2,000 | 2 h 45 min | 50 min |
| 3 | 538 more | 1,300 | 1 h 50 min | 35 min |

It assumes 24 places for new cards in each game and 20 uses for each card: 10 clean ones, and as much again for abilities that rarely happen. A card in a deck had an effect run in 35% of 420 recorded games, so that is the share used here. The first wave's numbers replace this guess. Both speeds are measured (2026-11-23 and 2026-12-19). These are many runs of at most 300 games each, never one long one.

**Disk:** a game takes about 65 KB in `engine/`, plus a 112 KB log the sim keeps in its own data folder. The Mac had 13 GB free on 2026-12-19.

## Review Focus

1. **A card on the list that plays wrong in a branch no game reached.** The report names each step that never acted, and a card with one isn't listed. Phase 1.
2. **A new piece that changes a card that worked.** After every wave, all recordings of all earlier waves replay with the same result. Every phase.
3. **A choice nobody can read.** No button or prompt shows a key like `Choice.Draw2`. Phase 2: `no_prompt_shows_a_key`.
4. **A card that leaks a hidden card** (a pick from the opponent's hand, a hand card turned face down, a look at Life). Twelve cards that already have every piece do this, so they are held back by name until Phase 2 settles it. The seat-copy and view tests run over random games with each wave's cards. Every phase.
5. **A card that makes a game never end** (it refreshes itself, plays itself, or gives endless DON!!). 2,000 random games with each wave's cards end under the move cap. Every phase.

---

### Phase 1: Test the ready cards a Leader can carry

427 of the 592 have a working Leader that lets every step act. The others wait for theirs: 118 for Phase 3's first bundle, 29 for a later one, 18 for Phase 5.

- [x] **Step 0:** The recorder cleans up the sim's logs (Global Constraints). Test: logs that were there before the run stay, and the run's own are gone.
- [x] **Step 0b:** `playlist --cards` picks a Leader that meets the conditions of every step of the card, not only those of the ability (today it reads only `proc`), and puts in a card that raises a cost when an ability needs a high one. It prints the cards it leaves out and which Leader they wait for. Test with OP18-015 (a step that asks for a Leader type) and OP17-095 (a Character that costs 12 or more).
- [x] **Step 1: Hold back by name** the 12 cards that touch hidden cards: OP02-066, and the 11 that put a hand card back in the deck (EB02-024, EB04-025, EB06-025, OP06-045, OP07-047, OP07-056, OP09-060, OP15-048, OP16-047, OP17-053, ST22-002). Test: none of them can be on a tested list while the hold is there.
- [ ] **Step 2:** Rank the others by how often they are used together, and write playlists with `optcg playlist --cards`, at most 300 games each.
- [ ] **Step 3:** Record a first run of 250 games on 1.46b and replay it. Write the real numbers (uses for each game, games a minute, cards that earned a place) in the ledger and correct the table above.
- [ ] **Step 4:** Group the differences by cause (`--search-nodes 200 --search-depth 2` is enough for that). Fix each cause with pstack's Bug fix playbook, in the engine when the sim is right, never by widening an approved entry unless it is the same situation.
- [ ] **Step 5:** Repeat until every card has a place or a named reason why not. Add the ones that earned it to `engine/cards/tested-1.46b.txt`.
- [ ] **Step 6:** An ability random play can't reach gets a playlist with the cards it needs. Known ones: OP16-042, P-098, EB01-008, OP12-053, OP13-008 and OP13-047 started in none of 2,800 random games; OP13-017, ST25-003 and PRB02-002 rarely. OP17-080, 082, 083, 084, 087, 090, 091 and 095 need a Character that costs 12 or more, and OP10-058 one that costs 8: pair them with OP18-086 Goldberg, who gets +12 cost under any Leader. If that fails too, the reason goes in `cards-not-working.md`.

### Phase 2: What every wave needs

- [ ] **Words.** The bridge also writes the sim's own words for its keys (`Action.*`, `Choice.*`, `ButtonChoiceType.*`) into the card set as `words.json`. `step.rs` uses them where it has no sentence of its own. Tests: `no_prompt_shows_a_key` over random games with every card that has all its pieces, and the old set's words don't change.
- [x] **The ranking** (`optcg pieces --bundles`, beside the old listing). `optcg pieces` ranks bundles: each next row is the smallest set of pieces that frees the most cards for its size, and it says how many Leaders of each color then work. A card counts only when a working Leader lets each of its steps act. Test: on 1.46b the first 62 pieces or fewer make at least 824 blocked Standard cards testable without the older format, checked by loading the cards again.
- [ ] **Hidden picks.** Settle how the board and the AI see a pick from a hand the player can't see (OP02-066, OP17-038, OP18-119: their step takes either hand), what the board shows when an effect looks at a hidden card, and the known gap when a hand card goes face down (README, "Hidden information"). Tests first, then the 12 cards held back in Phase 1 are recorded and let in. 44 of the missing pieces touch a hidden place (254 cards), so `adding-a-piece.md` gets a part on it.
- [ ] **Picking a DON!! card.** Design it before Phase 3's fourth bundle. The engine only counts DON!! today (deck, active, rested, attached), while the sim's recordings offer each DON!! card. Settle: what the engine keeps, what an option is (a kind of DON!!, not a card, because two rested ones are the same), how the replay matches the sim's card to it, the seat copy, and what Zach clicks on the board. A second model reviews the design. The board part is a **Prototype** first. Any other new kind of pick goes the same way: an attached DON!! (143 cards), a Life card (6), naming a cost (6). **Draft, 2026-12-20:** the engine goes on counting and adds how many are held ("will not become active"); an option is a kind of DON!! (active, rested, held, given to a card), as an action of its own; the replay follows each DON!! card's number through the sim's log. **Checked** by a second model: the numbers can be followed through the log without a mismatch (790 recordings, 348,294 positions). The recorder gets a small addition (`don_cards` in `bridge/StateWriter.cs`), because a click on a DON!! has a number of its own and a held one shows nowhere. Open: the board's prototype.
- [x] **A piece, start to end.** Write `engine/docs/adding-a-piece.md` from how Tasks 4 to 6 did it: the typed field, the sim's line, `order::FLAGS`, the turn ends, the seat copy, the words, the card test. Every later worker starts from it.

### Phase 3: The pieces that free half of the blocked Standard cards

62 pieces, in the order `optcg pieces --bundles --format Standard --skip legacy.cardActions --set 1.46b` gives (built 2026-12-19), about ten to a wave. After three pieces every color has a Leader that works. Run the command again before each wave: a card in a deck Zach saved comes first, and the order shifts with what is built. The picks of single DON!! cards (`DonAreaCard`, `AttachedDon`) need their design in Phase 2 first; if it isn't settled, take the next bundle.

| Wave | Pieces | Standard cards with every piece / that can be shown | Leaders that work |
|---|---|---|---|
| 1 | `effect`: `AttachRestedDon`, `GainRestedDon`, `MillDeck`, `DeploySelf`, `Rest`. `details`: `LifeXOrLess`. `proc`: `DonX`. `target`: `PowerXOrLess`, `ActiveOnly`, `RestedOnly` | 269 / 224 | Black 6, Blue 6, Green 4, Purple 1, Red 5, Yellow 1 |
| 2 | `effect`: `Activate`, `DonMinus`, `GainActiveDon`, `Freeze`, `GainRush`, `Heal`. `proc`: `EndOfTurn`, `MyDonIsReturned`. `target`: `AttachedDon`, `DonAreaCard`, `StageCard` | 494 / 424 | Black 9, Blue 9, Green 8, Purple 6, Red 5, Yellow 3 |
| 3 | `effect`: `Rush`, `RevealCard`, `BuffPowerToOppEnd`. `target`: `OriginalPowerXOrLess`, `RequirePreviousTargets`, `PowerXOrMore`, `HasTrigger`, `NotSelf`, `NameOverrides`. `details`: `DonXOrMore`, `LessOrEqDon` | 665 / 574 | Black 9, Blue 10, Green 8, Purple 7, Red 7, Yellow 3 |
| 4 | `effect`: `Banish`, `SendToDeckTop`, `ChangeCostToOppEnd`, `BecomeDefenderCharacter`, `AllyFieldCostChange`, `CantRest`, `FieldPowerBuff`. `proc`: `TrashXOrMore`, `AllyCostOrMore`, `LifeXOrMore` | 733 / 663 | Black 12, Blue 12, Green 8, Purple 10, Red 10, Yellow 5 |
| 5 | `details`: `LifeXOrMore`, `OppLifeXOrLess`. `effect`: `TakeBottomLife`, `TakeTopLife`, `FlipTopLifeUp`, `ForcedFaceUp`, `SendToTopLife`. `proc`: `FacedownLife`, `LifeXOrLess`. `target`: `CostDonOrLess` | 812 / 750 | Black 13, Blue 12, Green 9, Purple 11, Red 12, Yellow 13 |
| 6 | `effect`: `DoubleAttack`, `SendToBottomLife`, `TrashTopLife`. `proc`: `NameInYourDeploy`, `PreKO`, `SelfAttachedDon`, `OnKOEffectOnly`. `details`: `CategoryInPlayCount`, `CategoryInPlayRequired`. `target`: `OriginalPowerXOrMore` | 881 / 828 | Black 13, Blue 12, Green 11, Purple 12, Red 12, Yellow 14 |

For each wave:

- [ ] **Step 1:** One worker reads the sim's code for every piece of the bundle first and writes what each does, with the line. A second model checks that text against the code before anything is built.
- [ ] **Step 2:** Build the pieces, test first, each with at least one real card's own words.
- [ ] **Step 3:** Review with **interrogate**, on a model that didn't write it, until no finding survives.
- [ ] **Step 4:** Merge. Every test, both clippy runs, all earlier recordings.
- [ ] **Step 5:** Record the cards the wave freed, replay, fix, and extend the tested list, as in Phase 1 Steps 3 to 6. Run `playlist --cards` again for every card left out earlier for want of a Leader, ready or freed. Play 2,000 random games with them on our engine.
- [ ] **Step 6:** Write in the ledger: pieces done, cards that work now out of all of them, recording time used.

### Phase 4: The older format, for the 100 Standard cards

- [ ] **Step 0: Games to compare with.** No recording holds an older-format card that Step 1 needs, and `playlist --cards` refuses cards the engine can't play. Add `playlist --cards … --blocked`, which puts asked cards in although pieces are missing, under a Leader that works. Test: without the flag it refuses as today, and a playlist made with it says so in the file. Record 60 games with the ten cards of Step 1 and replay them with `--allow-unsupported` while the cards are being built.
- [ ] **Step 1: Prototype.** Read how the sim runs `cardActions` (`CardAction.cs`, `ActionTrigger.cs`, `ActionEffect.cs`, `ActivateCardAction` and what it calls). Translate ten OP05 cards by hand into the newer form and compare with the games of Step 0. The ten cards include OP05-025 Gladius (rests itself), OP05-078 (an Event with `DonMinus`), OP05-037 (trashes a card first), OP05-098 Enel ("when your Life becomes 0") and OP05-119 Luffy ("take another turn"). Decide: translate at load time, or run the older form as it is. This plan expects the first.
- [ ] **Step 2:** The translator. The order is the sim's: `TrashX` and `DonMinus` come first; resting or trashing the card itself and paying DON!! (`SelfTap`, `TrashSelf`, `DonTap`, an Event's cost) happen in the same step as the pick, after the target is chosen. An Event with `DonMinus` rests its DON!! before the pick (`TapEarlyDon` 32483). Backing out is free only while nothing was paid, trashed or drawn; after that the rest of the cost is paid and an Event goes to the trash (`EndActiveActionEarly` 25389). "Take another turn" and "Life becomes 0" need settings of our own. An older effect that plays a card from the deck shuffles the deck itself; the newer route doesn't. A setting it doesn't know keeps the card refused and is named, as `legacy.<setting>`, so `optcg pieces` ranks those too: about 118 for the Standard cards, 52 of them for one card each.
- [ ] **Step 3:** The replay compares what the sim's table says while such an effect resolves (older cards keep their targets in another form).
- [ ] **Step 4:** The settings the 100 Standard cards use, then a wave for them.

### Phase 5: The rest of Standard

- [ ] **First wave:** the Leaders that cards still wait for, as the tool lists them. Today that is 18 ready cards and 47 freed ones. Some need a Leader from outside Standard, which comes here and not in Phase 6: OP01-062 Crocodile (`proc.YouActivateEvent`) serves four Standard cards, and OP03-021 Kuro is an older-format card that also needs `SelfTapCategories`.
- [ ] Waves as in Phase 3 down the ranking. Counted without the older format: 75% (1,236 cards) takes about 100 more pieces, 90% (1,483 cards) about 200 more, and the last 65 cards about 120. Near the end most pieces serve one card, so a wave is a group of cards, and workers take cards, not pieces.
- [ ] Each card that can't be made to work is named for Zach with its reason.

### Phase 6: Every other card

- [ ] The 378 older-format cards outside Standard, set by set from OP01, and the 160 newer-format ones.
- [ ] The sim's own test cards (P-998, P-999, P-JOK): say for each whether it is a real card. The other cards with block 999 are real, and 27 of the 28 are legal in Standard, so they belong to the earlier milestones.

## After a new sim version

- [ ] `scripts/update_cards.sh <version>`, then `optcg sets compare`. New and changed cards go to the front of the next wave.
- [ ] **The one-game rule**, test first, in `conform/src/tested.rs`: a card whose data didn't change keeps its place once one clean game on the new version shows it acting. New and changed cards need the full rule.
- [ ] Record with playlists aimed at what is still unseen after each run: about 1,000 games for milestone 1's cards and 2,000 for all of them (2 h 45 min on the busy Mac, in runs of 300).

## Closing each milestone

- [ ] One full run of every test and every recording on one final tree, the protected files' hashes, and `engine/` under 10 GB. Recordings count: about 65 KB a game.
- [ ] A last **interrogate** over the milestone.
- [ ] For Zach: how many cards work out of all of them, the list that doesn't, the choices made, and what needs them.

## Calls I made (Zach can change any)

| Call | Why |
|---|---|
| After a new sim version, one clean game is enough for an unchanged card | Testing every card in full again would take about 9 hours on the busy Mac, for each version, against under 3 |
| The first bundle is chosen for its Leaders | Without a Leader in a color, no card of that color can be played or recorded |
| The older format moves up to milestone 2 | 100 of its cards are legal in Standard, 85 from OP05 |
| Older cards are translated, not run by a second engine | One way of doing each thing, so the 23 approved differences hold for them too |
| The sim's own words are used where the board has none | Writing a sentence by hand for every choice of 3,000 cards would take far longer and go out of date |
| A card is never listed on a partly seen ability | A wrong card is worse than a grey one |

## State, 2026-12-20 about 14:10

Wave 2 and choosing single DON!! cards are live: 428 cards with effects proven (737 of 3,087 playable), 28 Leaders with every color, 25 held back. The last check: 1,506 recorded games, none stopped at a difference nothing explains; suites 810 + 461 + 385 passed, clippy clean; 150 old saved games replay. Wave 3 (171 cards) is built and in its first repair round; it needs a second review and Zach's yes for its recordings. Next: the four approved recording runs of at most 300 games.

## State, 2026-12-20 about 20:55

Third update live: wave 3 (171 cards built, reviewed twice), the repairs from the 1,200 recorded games, and 277 more proven cards: 705 cards with effects, 1,014 of 3,087 playable, 30 Leaders. Entries D036 to D041 new (D038, D039, D040, D041 from the recordings), all provisional for Zach; OP10-008, OP15-106 and OP18-058 wait for D038 to D041. Final check: 4,776 recorded games explained, 1,363 + 433 tests, clippy, twins 3,000 games each, 1,200 random board games with the new cards. Next: the cards still without proof (about 330 ready, new recordings need Zach's yes) and wave 4.

## State, 2026-12-21 about 04:20

Fourth update live: wave 4 (ten pieces, 70 cards: 25 listed, 15 waiting for Zach's word on D038 to D048, 6 held back, 24 still without proof) and what 900 more sim games proved: 863 cards with effects, 1,172 of 3,087 playable, 37 Leaders. 34 proven cards wait for Zach. Wave 5 (ten Life pieces, 91 cards) is built, reviewed (hidden Life cards confirmed over 2,000 games) and in its last round; it is then merged onto this version. New recordings need Zach's yes. Before OP05-100 Enel is freed: a replaced price must not buy its effect (CR 8-3-1-7).
