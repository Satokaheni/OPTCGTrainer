# Your decks on the board: what works, what needs you

Written 2026-12-20, eleventh update on 2026-12-27. It is in your app now: start it with `engine/play.sh`, as always. Your saved games still open and replay. The code from before this update is kept beside this page in `.engine-before-update11.tgz`, the older ones in `.engine-before-update10.tgz` and before.

## What's new

**In the eleventh update (2026-12-27):**
- **1,410 cards with effects,** 29 more. They come from the 1,500 sim games you allowed on 2026-12-26, aimed at 43 cards: the 23 the tenth update left locked and the ones this update builds. 28 of the 43 are unlocked, and Onigashima Island (ST04-017) reached its third game as well. Every one was read against its printed card and the official answers first.
- **The Luffy and Robin decks play in full** (`decks/luffy_rg.txt` and `decks/robin_gy.txt`, 17 of 17 cards each). New among them: Luffy (OP13-001), Nami (OP14-031), Kin'emon (ST32-001) and Vander Decken IX (OP06-033); Robin (EB05-010 and EB03-055), Gloriosa (EB05-052), Nami (EB05-055), Rayleigh (OP14-108) and Marshall.D.Teach (OP16-119).
- **15 of the 43 are still locked.** None failed a game: each needs more games, or one of its steps never acted. Among them are Hedgehog Stinger (EB05-048), Luffy (OP10-118) and Sai (OP10-048). The sim sends Sai's Character to the deck, not to the hand as printed, so every game with his effect stops there.
- **Silvers Rayleigh (OP13-066), as you ruled on 2026-12-26:** the DON!! comes at the end of the turn, active. He is unlocked.
- **Ratchet (OP06-014) plays by his print:** {FILM} cards only.
- **A [Trigger] revealed by effect damage, as you ruled on 2026-12-26** ("It should happen like the sim does"):
  - The Life card goes to your hand, and the effect that dealt the damage finishes.
  - Then you're asked about the [Trigger]. If other effects are waiting, you choose the order; the [Trigger] doesn't jump ahead.
  - The tray says "Life card now in your hand".
  - Damage in battle is unchanged: you're asked at once, with the card still in your Life.
- **The AI's lines never name a card you can't see.** Two leaks are fixed:
  - When the AI answered its own [Trigger], your log named its Life card. This was on the battle path too, since before this update.
  - When the AI ordered its waiting questions, the line named the card in its hand. It now reads "Bot: Resolve the [Trigger] question of a card in its hand first".
- **An effect's price is judged when it goes off, not while it waits** (rule 8-4-1, and the official answer for OP06-086). For example, if Kuzan's [On Play] goes first, it can pay Sakazuki's "DON!! −1". Before, the engine refused Sakazuki's effect as soon as it was queued.
- **Gloriosa (EB05-052) follows the rules on effect damage** (rules 8-1-3-4-1 and 8-1-3-4-3). Where the sim does otherwise, the replay test allows for it, marked provisional.
- **Engine repair:** with a Leader that watches for K.O.s (Robin EB05-010, or OP18-041), the engine kept the attacker after the battle had ended. 129 of the new games showed it. Fixed.
- **Board:** "Play a card from your hand or trash" now shows the fitting cards of your hand too, each marked Hand or Trash, as you chose ("Show them too"). The line under the title names both places. A window that offers only one place looks as before.
- **Checked before it went in:**
  - Every test: 2,217 engine, 461 board, 50 Python.
  - All 11,326 recorded sim games of the current version (the 1,500 new ones included) and 2,074 older ones (two older sim versions and the 24 human games), with nothing unexplained.
  - 600 random games and 400 whole games played by clicks on the page, with nothing stuck. 450 games with the Luffy and Robin decks, with every table check kept.
  - Your 8 saved games. A redraw still takes 2 to 4 ms on your Mac (a smooth screen needs under 33).

**In the tenth update (2026-12-26):**
- **1,381 cards with effects,** 59 more. They come from the 2,400 sim games you allowed on 2026-12-25, which were aimed at 82 cards. 59 of the 82 are unlocked. Every one was read against its printed card and the official answers first.
- **23 of the 82 are still locked:** they were used, but in fewer than the 3 games a card needs, or one of their abilities never went off. Among them are Hedgehog Stinger (EB05-048), Sai (OP10-048) and Luffy (OP10-118).
- **Four cards now play as printed, as you asked before they unlock:**
  - **Mr.5(Gem) (ST38-013)** K.O.s only when your opponent has 2 or more Characters with a base cost of 4 or more. He is unlocked.
  - **Gum-Gum Storm (OP15-095)** can give its +3000 to a {Straw Hat Crew} Leader too. It is unlocked.
  - **Sai (OP10-048)** returns the Character to its owner's hand, not to the bottom of the deck. Still locked: the sim sends it to the deck, so every game with his effect stops there.
  - **Luffy (OP10-118)** is protected only from your opponent's effects, as Thatch is. Still locked: 2 of the 3 games he needs.
- **Hedgehog Stinger (EB05-048) and Slam Gibson (OP12-117), [Counter]:** the +3000 must go to your Leader, as printed. There is no "Done choosing" any more. Slam Gibson is unlocked.
- **Hedgehog Stinger's [Main], as you ruled on 2026-12-25:** it stops only the Characters that are cost 0 at the moment it's played (D085).
- **Where the sim asks Mr.5's K.O. though the print gives none:** in 29 games the player picked nothing and the table stayed as our engine has it, so those games count on (D086, provisional). The other games with that question count only up to it.
- **Engine repair:** after Zoro (OP09-076) returned one DON!!, the board showed the last DON!! of that kind as already chosen, so you couldn't return it. Fixed.
- **Board repairs:**
  - A question with 4 buttons (for example, choosing which of four [End of Your Turn] effects goes first) hid the last one. The buttons now have a scrollbar beside them, shown only when they don't fit.
  - "Play a card from your hand or trash" (Koala ST35-004): when the fitting card was in your hand, the Play button did nothing. It plays now.
- **Three sim games our replay test couldn't explain** are explained. In each one, our engine follows the print and the official answers (D044 and D049 widened, and one wrong check of ours on Limejuice). D049 rests on one game, so it is marked provisional.
- **Checked before it went in:** every test (2,087 engine, 471 board, 50 and 180 Python). All 9,826 recorded sim games and 2,074 older ones (two older sim versions and the 24 human games), with nothing unexplained. 3,000 games checked for a hidden card being shown. 1,200 random games (600 with the 59 new cards, 600 with the 64 Events that can warn), with nothing stuck. 800 whole games played by clicks on the page, with the new list and the old one, with nothing stuck. Your 8 saved games and 150 older saves. A redraw still takes 2 to 4 ms on your Mac (a smooth screen needs under 33).

**In the ninth update (2026-12-25):**
- **1,322 cards with effects,** 170 more. These come from the 2,400 sim games you allowed, together with the games we already had.
  - 87 of wave 7's 131 cards are unlocked.
  - The other 83 are older cards that were close. Gum-Gum Jet Gatling (OP03-072) is one: its [Trigger] reached its third game.
  - Every one was read against its printed card and the official answers first.
- **Still locked from those games:**
  - 61 cards were used, but in fewer than the 3 games a card needs.
  - 14 were in games, but one of their abilities never went off.
  - OP09-039 and OP09-041 stay locked for their own reasons.
  - Usopp (OP10-081) still waits.
- **K.O.s in the middle of an effect now follow the rules, as you chose.** When an effect K.O.s a Character and then goes on ("K.O. all other Characters. Then, ..."), the Character goes to the trash right at that step (rules 10-2-1-2 and 2-8-3).
  - A later step of the same effect no longer sees it or offers it as a target, and the trash lies in the rules' order.
  - Its [On K.O.] effects still wait until the whole effect is done (rule 8-6-3, and the official answers for Perona and Oars).
  - When a step has "would be K.O.'d, instead" effects, they are all settled before any of that step's Characters move.
  - The sim keeps the K.O.'d Characters on the field until the effect ends. The replay test allows for that difference (D083).
  - In 2 of the 7,426 sim games, Special Hollow (EB05-049) K.O.'d a Character (Perona EB03-045 in one, Oars OP06-083 in the other), and the sim then let its "+4000 power" go to that same K.O.'d card. The rules don't allow it, so those 2 games count only up to that pick (D084). You confirmed on 2026-12-25: the +4000 goes to a Character still on the board or to the Leader.
- **Thatch (OP08-045), as you ruled:** when your own effect K.O.s him, he is simply K.O.'d. Against your opponent's effects, he is trashed and you draw 1 instead, and in battle too (you kept that on 2026-12-25).
  - When he is K.O.'d in battle, he is also trashed with a draw, as the sim does.
  - His card isn't clear about battle, and no official answer covers it. Tell me if you want that changed.
- **P-115's [Trigger]** now plays only a yellow Character, as printed. It used to offer any color.
- **Engine repairs the new games showed** (rare moments):
  - An effect still waiting from a card that has since been K.O.'d no longer runs (rule 8-1-3-1-3).
  - A waiting [Trigger] no longer holds back a "would be K.O.'d instead" effect (rule 8-1-3-4).
  - When you decline Marco's (P-071) replacement, the trash now lies in the right order.
  - Koby (OP11-001, still locked) is no longer offered with 2 or fewer cards in your trash, as the official answer says.
- **Nine cards rest on a single sim game** (run 3, game 126, Kaido & Linlin's "K.O. all other Characters"): OP06-063, OP06-072, OP08-119, OP09-070, OP14-077, OP15-066, OP15-067, OP18-046 and ST34-001.
  - In that game the sim asks a few extra clicks for Mr. 8 & Miss Monday's replacement, whose price the hand can't pay.
  - Our engine keeps the rule that a replacement which can't be paid counts as no replacement (rule 8-1-3-4-5, and the official answers for Rockstar and Kyo).
  - The excuse for that one game is narrow, and it is marked provisional.
- **Checked before it went in:** every test (2,050 engine, 464 board, 50 and 180 Python), all 7,426 recorded sim games and 2,074 older ones (two older sim versions and the 24 human games) with nothing unexplained, 3,000 games checked for a hidden card being shown, 1,200 random games (600 with the 170 new cards, 600 with the 64 Events that can warn) with nothing stuck, 400 whole games played by clicks on the page with nothing stuck, your 8 saved games and 150 saves made by the eighth update, 1,500 games read for the K.O. order (836 K.O.s inside an effect: each card was in the trash before the effect went on, and no [On K.O.] began early), and a redraw still takes 2 to 3 ms on your Mac (a smooth screen needs under 33).

**In the eighth update (2026-12-24, late morning):**
- **The new playing page you approved.** Your hand sits in the left column, in one row. The AI's hand is at the top right. The panel on the right is always open: the question, the card you clicked with its moves as buttons, and the Log (the Tools take the Log's place while open). To attack, click your card, then one of its green targets: there is no Attack button. Windows (searches, a trash, [Trigger]) cover only the mats.
- **A warning before an Event that would do nothing:** when its price can't be paid or its condition isn't met, the question says so in the card's own words, with **Play it anyway** and **Don't play**. **Don't play** changes nothing. The three Rayleigh Events warn this way too, and you can still play them, as you decided.
- **Wave 7, 131 more cards, is built in the engine but none is playable yet.** A card unlocks only when recorded sim games prove it, and the 1,400 games you allowed are used up. The ai training session has the two ways forward with their numbers; it's your call.
- **Most word fixes promised in the seventh update are in:** "cost of 1" instead of "1 or less" on Braham (OP06-111) and Saint Mjosgard (OP05-089) (Curly Dadan is still to do, below), the DON!! cost bound on Kalgara (OP08-098) and Shirahoshi (OP11-022), "rested" in 24 texts that lacked it, and {Shandian Warrior} where the sim said "Shandora". All 33 changed texts were read against the printed cards.
- **Usopp (OP10-081)** still waits: his place is part of that same choice.
- **Checked before it went in:** every test (1,990 engine, 460 board, 50 and 180 Python), all 7,076 recorded sim games with nothing unexplained, 3,000 windows checked for a hidden card being shown, 1,200 random games (600 with the 64 Events that can warn, 600 with wave 7's cards), 400 whole games played by clicks on the new page with nothing stuck, your 8 saved games and 150 older saves, and a redraw takes 2 to 3 ms on your Mac (a smooth screen needs under 33).

**In the seventh update (2026-12-24, just after midnight):**
- **1,152 cards with effects,** 45 more. No new sim games were needed: these were proven by the games we already had once their corrections were in.
- **75 cards now play as printed where the sim's data said something else,** among them Usopp (P-136), Mr.0 (ST38-001), Uta (ST11-001), Gecko Moria (OP07-042), Stelly (OP07-006), Hack (OP10-051), Tashigi (ST06-006), I'd Never Shoot You!!!! (OP08-017), Burgess (OP09-086, in your Blackbeard deck), This Kingdom is Doomed (OP18-058), Sentomaru (OP12-104), Thunder Bagua (ST09-015), and the types of Buggy (ST25-004, in your Buggy deck), Salome and nine others. The list further down says which.
- **Names as printed.** A card that says "other than [name]" or "if you have [name]" now goes by the printed name, so Mr.2 (OP14-091), Ms. All Sunday (ST38-003) and Kid (P-067) play as their cards say.
- **Every Event can be used, whatever its price or condition,** as the official answers say: it goes to the trash, and if its price can't be paid or its condition isn't met, nothing happens. On 2026-12-23 you confirmed this for the three Rayleigh Events (OP12-016, -017, -019) too. The new playing page will warn you before you play an Event that would do nothing.
- **"Until the end of your opponent's next turn"** given during your opponent's turn now ends with that same turn, as two official answers say (the D036 line below).
- **Usopp (OP10-081)** plays as printed now (trash 2 from the deck), but stays locked: the sim trashes only 1, so its recorded games can't prove him. How to unlock him comes with the next round.
- **Checked before it went in:** every test (1,863 engine, 441 board, 50 and 180 Python), all 7,076 recorded sim games with nothing unexplained, 3,000 games that look for a hidden card being shown, and 1,200 random games with all the new cards.
- **Still to fix in the words** (the card plays right, only the text we show is off): "cost of 1" shown as "1 or less" on three cards, a missing cost bound on two, and "rested" missing on six [Trigger]s. They come with the next round of cards.

**In the sixth update (2026-12-22, early morning):**
- **1,107 cards with effects,** 210 more: 173 proven by the 1,200 new sim games (the Life cards, wave 6 and older leftovers, Going Merry and Shanks among them) and 37 of the 38 cards the sim keeps in an older format, proven by 200 sim games of their own.
- **Each of the 210 was compared with its printed text and the official answers.** Four do a little less than their card in rare moments (EB04-060, OP16-068, OP12-024, OP07-112); they get corrected later.
- **Repairs the new games showed:** among them a real engine fault, where a Leader's power from the start of the game lasted into the first turn (EB04-001).
- **An older-format Event whose price can't be paid can still be used,** as the official answers say: it goes to the trash and nothing happens.
- **Still locked:** Usopp OP10-081 (the sim trashes 1 card from the deck where his card says 2) and Gum-Gum Jet Gatling OP03-072 (its [Trigger] needs one more sim game). 44 more cards reached the bar only when all games were counted together; they come after their comparison with the print.
- **Checked before it went in:** every test (the Python ones too), all 5,026 recorded sim games and 2,050 of older sim versions with nothing unexplained, 3,000 games that look for a hidden card being shown, and 1,200 random games with all 210 new cards.

**In the fifth update (2026-12-21, evening):**
- **897 cards with effects,** 34 more: among them the Leaders Doflamingo (OP14-060) and Teach (OP16-080), Scotch, Octoballoon and This Kingdom is Doomed, which waited for your rules decision.
- **Reiju (OP07-062) and Shiryu (OP14-048) play as printed,** the first of the cards that follow your rule "the printed card wins".
- **The card window shows the official texts and corrections,** for example Special Muggy Ball's corrected words and the text of 20 promo cards that had none.
- **Your rules decision is in:** where the sim breaks a rule, ours keeps it. A Character named by a card counts even at negative power.
- **Checked before it went in:** every test, all 3,626 recorded sim games and those of two older sim versions with nothing unexplained, 3,000 games that look for a hidden card being shown, and 1,200 random games with the new cards.

**Before, in the fourth update:**
- **The start:** a splash page (the island at dusk, its library tree lighting up while the card pictures load), then a page with three buttons: **Deck Builder**, **Play** (later) and **Play vs AI**.
- **Play vs AI:** your deck and the AI's deck side by side with their Leaders. The AI's list has Rocks, Buggy and Random. On the board you still play against the simple bot.
- **Past games** has its own page, one row per game.
- **Your deck list** got copies of the AI's four decks at your first start: "Buggy copy", Luffy, Robin and "Rocks copy". They are yours: change or delete them. A deleted copy doesn't come back.
- **863 cards with effects,** each proven in recorded sim games: 158 more tonight, 435 more than yesterday afternoon. With the 309 cards without an effect that's 1,172 of 3,087.
- **37 Leaders,** at least one in every color. New tonight: Nico Robin (OP09-062), Silvers Rayleigh (OP12-001), Sabo (OP13-004), Jinbe (OP14-040), Eustass Kid (ST10-003), Monkey.D.Luffy (ST14-001), Ace & Newgate (ST22-001).
- **An orange "R"** on the board marks a card that can't be rested.
- **Blackbeard (17 of 17 cards) and Buggy (15 of 15)** are complete. Luffy (10 cards missing) and Robin (15) can't be played yet, and Luffy's deck holds Jewelry Bonney (EB05-001), which its Leader doesn't allow.

Good to know in the deck builder:

| You want to | Do this |
|---|---|
| Add a card, add up to 4 | Click, Shift+click |
| Take one out, take all out | In the deck: click, Shift+click |
| Read a card | Right click |
| Undo | Cmd+Z or **Undo** |
| Bring in a list from the sim or a website | **Paste list** or Cmd+V |

Your decks are in `decks/mine/`. Nothing is thrown away: replaced and deleted decks go to `decks/mine/deleted/`.

## Decided: the rules win

On 2026-12-21 you decided: where the sim breaks a rule of the game, our engine follows the rule. That settles every line of this table.

| | In the sim | In our engine |
|---|---|---|
| D024 | When you choose from a trash of more than 10 cards, the ones past the tenth lie face down | The whole trash is face up |
| D025, wider | A price can be paid in part: "trash 2 cards from the top of your deck" with 1 card left, "DON!! −2" with 1 DON!!, "rest this Stage" when it's rested already (Isle of Women) | Not offered, because the price can't be paid |
| D026 | Teach (OP13-053) trashes himself while attacking, and the battle goes on without an attacker | The battle ends |
| D027 | "Trash 2 cards from your hand" with 1 card in hand trashes nothing (Caribou, Zephyr) | That 1 card is trashed |
| D010, wider | A [Trigger] card already lies in the trash while its effect runs, so it counts itself | It is in no area until it is done |
| D028 | After the first DON!! of "DON!! −2" you can stop, with half the price paid and no effect | You pay all of it |
| D029 | For a few cards, you can click the opponent's DON!! when you should choose your own, and nothing happens to it | Only your own can be chosen |
| D030 | Which DON!! you pay with first depends on their order on the table | One that will stay rested next turn is used last, which is always better for you |
| D031 | An [End of Your Turn] effect still runs when its Character has left the field before | It doesn't |
| D033 | A battle ends at once when the attacked card trashes itself, though another effect still waits | The waiting effect runs first, then the battle ends |
| D036 | "Until the end of your opponent's next turn" given during your opponent's turn ends with that same turn (17 cards) | **Changed:** two official answers (ST21-015, OP01-085) say the sim is right, so ours ends it with that turn too, since the seventh update |
| D037 | Franky (OP09-072): "DON!! −2" with fewer than 4 DON!! on the field takes DON!! but does nothing | The price is paid and the effect happens |
| D038, D041 | Judge (OP06-062) and four like it: "DON!! −1, you may trash 1 card": after the DON!! you can stop, or start with too few cards in hand | One price: once begun it is paid in full, and with too few cards it isn't offered |
| D039 | P-111 Nico Robin: asked which effect goes first, though its DON!! can't be paid | Not asked |
| D040 | When a Counter Event K.O.'s your Character, its [On K.O.] effect starts one step later | It starts as soon as the Event is done (rule 8-6-3) |
| D042 | Doflamingo (OP14-060), Teach (OP16-080) and a few others: after paying to move an attack, you can still leave it where it is | Once paid, you choose a card |
| D043 | Counters used before Okama Way (EB01-038) move to the new target | They stay with the card that got them |
| D044 | A card that can't be rested can still use an ability that rests it as the price, for nothing | It can't be used |
| D045 | "+cost until the end of your opponent's next turn" ends early when another cost change ends that turn | It lasts as long as it says |
| D046 | A hit with [Banish] doesn't count for "when you deal damage" | Damage is damage, so it will count once such a card is in |
| D047 | Gum Gum Giant (OP09-078): choosing nothing ends the whole effect | You still draw 2 cards |
| D048 | A few effects start a moment after an [On Your Opponent's Attack] effect ended | They start right away |
| D025, wider again | "Place N cards from your trash at the bottom of your deck" as a price is offered with too few cards in the trash (Perona OP10-092, ST19-004, ST19-005 and four more) | Not offered |

**Text and sim disagree: decided on 2026-12-21.** You chose the printed text for all sixteen locked cards where the sim's data allows more. They stay locked until each has its correction and has been compared with sim games:
- **Leader the text asks for:** Milky (OP08-032) {Minks}, Insolent Fool!! Stand Down!! (EB03-029) [Boa Hancock], I Will Make Whitebeard the King of the Pirates (OP12-058) a {Whitebeard Pirates} Leader, Lim (EB03-037) boosts only an {ODYSSEY} Leader.
- **Only your opponent's Characters:** Shiryu (OP14-048), Mont D'Or (ST07-009), Baron Tamago & Pekoms (ST34-005), and for "a Character with a cost of 0" Brook (EB01-045), Baskerville (OP07-087), Ginrummy (OP08-086) and Chopper (P-065).
- **Only your own cards:** Glorp Web!! (OP11-019).
- **Exact choice:** Reiju (OP07-062) returns only cost 1, Stussy (EB05-006) takes only the top Life card, Limejuice (OP09-014) chooses only a [Blocker], Kawamatsu (OP06-103) takes only exactly 0 power (the official answer says so).

**The printed card wins, for every card (decided on 2026-12-21).** An official ruling comes first, then the printed card, then the sim. So these get corrected too, once the official answers for their sets are checked:
- **Thunder Bagua (ST09-015)** lays the Character face up.
- **Basil Hawkins (OP05-047), Let Us Begin the World of Violence!!! (OP05-059), Luffy (OP05-060), OP05-031, OP05-096, P-060, OP08-054, OP10-058 and Fisher Tiger (OP11-035)** play as printed once their pieces are built.
- **Orochi (OP17-066)** counts only your own Characters, because his card says "if you have". ST14-014 and EB04-045 count both players', because theirs say "if there is" and "if there are".
- **Types and attributes** as printed: OP09-068, OP09-039, OP09-040, ST08-009 and EB03-056.

All 819 playable cards nobody had compared with their text yet are compared now. What plays differently is in the list below. Two of these cards are in your own decks: Burgess (OP09-086) in Blackbeard and Buggy (ST25-004) in Buggy. None is in the AI's four decks.

**Playable, and different from the printed card: all corrected in the seventh update** except Special Muggy Ball's text and the type of EB04-042 (the sim has no number for {CP8}):
- **Special Muggy Ball (OP09-058)** plays right: your opponent chooses, as the official correction says. Only the text we show is still the old one.
- **Usopp (P-136)** can give his DON!! only to {Straw Hat Crew} Characters. The card says your {Straw Hat Crew} Leader or any one of your Characters.
- **I'd Never Shoot You!!!! (OP08-017)** can't choose a Leader for its −1000 power, though the card says it can.
- **Gecko Moria (OP07-042)** saves himself under any Leader, and even from your own effects. The card asks for a {The Seven Warlords of the Sea} Leader and an effect of your opponent's.
- **Stelly (OP07-006)** lets you keep both cards after the draw. The card says you trash one.
- **Hack (OP10-051)** also finds {Revolutionary Army} Events and Stages. The card says Characters.
- **Mr.0 (ST38-001), Leader,** looks at the current cost of the Character he K.O.s. The card says base cost.
- **Uta (ST11-001), Leader,** always takes the revealed {FILM} card. The card lets you leave it.
- **Tashigi (ST06-006)** can be used only once per turn. The card has no such limit, which matters if she's set active again.
- **Same name, spelled differently in the sim:** Mr.2 (OP14-091) can play Mr.2 OP18-049, and Ms. All Sunday (ST38-003) can play OP12-075 and P-144, though their cards say "other than" that name. Kid (P-067) doesn't protect Kid OP05-074.
- **In rare moments only:** Momonosuke (OP10-028), Garp (OP06-055), Luffy (OP06-013), Domino (EB05-025), Burgess (OP09-086), Tashigi (EB03-018), OP07-076 and Doflamingo (OP10-071).
- **Salome (OP14-106)** is {Kuja Pirates} in the sim. The official card says {Amazon Lily}.
- **Buggy (ST25-004), in your Buggy deck,** lacks the type {The Four Emperors}. No card in the game asks for that type yet, so nothing plays wrong.
- **Six more cards lack a type or have a wrong one:** OP06-078, OP10-078, OP13-039, OP17-037, OP17-069 and EB04-042. The official pictures show our text is right.

Fourteen other promo cards were compared with the publisher's text on 2026-12-21, and they match. For EB06-007, P-122, P-130 and P-151, neither official list has a text to compare. Not playable yet, for other reasons: P-038, EB05-054, OP10-081, OP10-048, OP12-069, OP10-026, OP10-027, P-115 and OP12-073.

X Calibur (OP11-020) plays exactly as printed. Only our text file held the words of another card.

**Where the rules aren't clear, so your decision doesn't settle it:**
- **Events you can't pay for: settled by the official answers** (OP01-055, OP01-089, OP18-117, OP12-016 to -019). You may always use the Event: you pay its cost and it goes to the trash. Its effect only happens if you can pay the effect's own price; otherwise nothing happens. Since the seventh update our engine allows them all, the three Rayleigh Events too, as you decided on 2026-12-23.
- **Carrot (OP08-021)** with no {Minks} Character: the sim lets you press her ability for nothing. Ours doesn't show the button. The rules say nothing about it.

**One change your decision brings:** if a card asks "if you have a [name]", a Character with that name counts even at negative power. The sim doesn't count it, and until now ours followed the sim (nine cards, among them Gaimon EB02-012).

**Coming with the next update: 32 cards** that were proven in the sim games and that play as printed, among them the Leaders Doflamingo (OP14-060) and Teach (OP16-080), and Scotch, Octoballoon and This Kingdom is Doomed. Two of them do a little less than their card in rare moments: This Kingdom is Doomed (OP18-058) can't put your own Character at the bottom of the deck, and Sentomaru's [Trigger] (OP12-104) must K.O. when it can. Both are corrected in the seventh update. Going Merry (EB02-041) and Shanks (OP17-022) were proven too, but in games that now stop earlier because of a corrected card, so they wait for the next sim games.

**Locked by name** (`engine/cards/held-back.txt`, 37 cards), because a hidden card could show or a price could be wrong. Among them OP08-054, OP10-058 and Saint Shamrock (OP18-119).

## Choices I made that you can change

- Sanji (P-095) keeps 4000 power and a +2000 counter, as on the official card picture and in the sim. The publisher's card list says 7000 and +1000; I took the picture to be the printed card.

- Play vs AI opens with the two decks of your last game. If a chosen deck is gone, nothing takes its place, and **Start game** says why.
- Cmd+Z takes back the last change to the deck, even while you type in the search box.
- Your cards stay when you change the Leader. The ones that don't fit are marked, and one click takes them out.
- One click pays a DON!!, without a second click to confirm, because "DON!! −10" would take 20 clicks. A double click pays only one. If you'd rather confirm each one, that's a small change.
- There is no filter for rarity, and sets go by their code. The sim's card list has neither rarity nor set names.

## Known, not fixed yet

- **Four questions wait for you** (sent through the ai training session). Until you answer, the engine stays as it is:
  - A Life card from effect damage leaves your hand before its [Trigger] question comes. The engine skips the question; the sim still asks. My pick: skip.
  - Whether an effect's condition is checked when it goes off or when it starts waiting. The engine and the sim check when it starts waiting; the rules say when it goes off. For a later update.
  - A [Trigger] whose price can't be paid. The sim offers it, and so does the engine; the rules say it can't be used. My pick: don't offer it.
  - Two rare moments no recorded game shows: an order question between a [Trigger]'s use and its first step (the sim's card is still in the hand, ours is in no place), and, with the sim's "skip [Trigger]" setting off, the sim asks about Life cards that have no [Trigger] (ours asks nothing).
- **The page's memory grows by about 10 MB for each new game** you play in one sitting (Play again), so 100 games would add about 1 GB. Closing the app frees it. The cause isn't found yet.
- **Small slips in the words we show** (the cards play right): Kalgara (OP08-098) and Jewelry Bonney (EB05-001) say "1" where the card says "up to 1"; Issho (OP14-021) says "Character or Stages"; Spandine (EB01-043) lists four types where the card says "a type including CP"; Namule says "the owner's deck" for your own deck; Fire Fist (OP05-019, OP15-020) says "1 of your Leaders"; Curly Dadan (OP02-005) still says "a cost of 1 or less" where the card says "a cost of 1"; Miyagi (OP08-031) says "your rested {Minks} Characters" where the card says "your {Minks} Characters". They come with the next round of cards.

## What nobody could check for you

- A game with a real mouse, on the new page too. Everything was tested by programs and looked at in pictures.
- Gum-Gum Storm (OP15-095) giving its +3000 to a {Straw Hat Crew} Leader: no sim game had such a Leader, so only the engine's tests show it.
- Quitting with Cmd+Q while a deck has unsaved changes. A crash was tested, and a closed window should behave the same.
- On the board, a Character that gained [Banish] or [Double Attack] has no sign for it. Only Blocker has one. Do you want signs for those too?

## What comes next

- **The board's next round, from your answers of 2026-12-25** (the hand-or-trash window is done):
  - The question "which effect goes first" shows one picture of each waiting card instead of buttons. Pointing at a picture lights that card on the table.
  - When the board redraws, a scrolled list of buttons jumps back to the top, and its scrollbar can vanish for one frame. This happens only with 4 or more buttons. It is fixed with the same round.
- **The cards still locked** (15 of the 43 the last sim games aimed at, and the cards that are built but not proven): the ones no game can reach stay locked for now, as you said. More sim games need your word.
- **Your alternate card pictures,** one per card, Leaders included, come after the cards.
