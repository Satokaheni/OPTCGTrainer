# Any deck on the board — design

2026-12-19. Status: **approved by Zach, 2026-12-19** ("I approve the design"). Next: the plan.

This is part 1 of 4 of the project's new direction. Each later part gets its own design.

1. **Any deck on the board (this document):** newer card data, a deck builder, Zach's Blackbeard deck, and two board changes.
2. **The AI on the board:** Rocks and Blackbeard played by the AI, plus the first coach feature, wins you missed that turn.
3. **Training:** Blackbeard and Rocks learn by playing each other on the Rust engine.
4. **The coach:** a full review of a finished game.

The Rocks-vs-Buggy training loop (a pool of hunters) is paused.

## Why

- Zach now plays mono-black Blackbeard, and their Buggy list changed by 10 of 50 cards. Everything so far is built around Rocks against one fixed Buggy list.
- Zach, on what the site they play on is missing: it "doesn't give me a good AI to play against or replays that tell me what I did wrong to help me imrpove".
- Zach, on this part: "Lets build one match up first but also just have general functionality like I can build my own deck with any of the cards and I can play random decks against the AI not just the specific decks".
- Today the engine can play 318 of the 2,850 cards we have text for, and none of Zach's Blackbeard list. The board has no deck builder.

## Goals

1. Zach builds a legal deck from the card list inside the board app, saves it, and plays it.
2. Either side can play any saved deck whose cards all work, or a random one of them.
3. Zach's Blackbeard list and their current Buggy list work completely.
4. Cards behave as they do in the newest sim.
5. Every card in the newest sim works in the end, so Zach can build any deck. Until then, a card that doesn't work yet is easy to spot, and using it in a deck moves it to the front of the line.
6. The two board changes below.

## Non-goals

- **No trained AI yet.** The other side is still today's random bot. The AI comes in part 2.
- No training, and no change to the nets.
- No online play, accounts, card prices or deck sharing.
- Waiting for every card before parts 2 to 4 start. Every card is in scope, but the waves run beside them. See "Cards, in waves".

## Anti-goals (a failure even if it works)

- **Old work breaks.** rocks@600, B90 and the other nets only load with the card list they were trained on, and the installed Python package reads `data/` from this checkout. New card data must not change what they read. The patched 1.45b sim copy in `sim/`, which the Python code starts, stays as it is too.
- **A card quietly does the wrong thing.** If the engine can't run part of a card, the card is refused, never half-played.
- **A saved game or training deck changes.** The deck builder never overwrites `decks/rocks.txt`, `decks/buggy_user.txt`, `decks/luffy_rg.txt` or `decks/robin_gy.txt`, and old game files still open, continue and replay. A saved game is tied to the card list it was played with, so the board keeps the old list for old files.
- **A hidden card leaks,** as in every earlier board design.
- **The reference site shows through.** No name, logo, image, font or code from it goes in the repo.

## Decided by Zach

- **The sim is the source for cards.** "You can just go with the sim it's most recent version is good without any bugs really". So there is no check of each card against its official text, and no "not checked" mark.
- **One matchup is trained first,** but the board is for any deck.
- **The repeat question goes** (see "Board changes", 1).
- **The Activate button comes off the card** (see "Board changes", 2). This replaces part 4 of the board redesign, approved 2026-12-06.

## Approaches

| | What | Trade-off | |
|---|---|---|---|
| **A. The sim as referee** | Build the missing effect pieces from the sim's data. A wave of cards counts as working when recorded sim games that use them replay in our engine with no unexplained difference. | Automatic, and it tests exactly what Zach asked for. It needs sim time for each wave. | **Chosen.** It follows from Zach's choice of the sim, and it is how the first 30 cards' games were tested. |
| B. Check each card by hand against its official text | What we did for the first 30 cards. | Most faithful to the rules, but far too slow for thousands of cards. | Dropped by Zach's choice. |
| C. Copy the sim's card code | Move the sim's effect code into Rust. | It brings the sim's structure and its bugs, and a public repo can't hold it. | Dropped. |

## The parts

### 1. Newer card data

- **Version:** sim 1.46a, released 2026-12-15. The sim on this Mac is 1.45b, and our card list is older still: `data/cards_dump.jsonl` was written by 1.44a. So this is a jump from 1.44a to 1.46a.
- **Getting it:** Zach downloads the Mac build and opens it once. Nothing here downloads it or clears macOS's download warning.
- **A second patched copy:** 1.46a gets its own patched copy and its own data folder, beside the 1.45b ones. The sim also fetches small updates of its own into that data folder. They must be in the patched copy before the card list is written and before any game is recorded.
- **What we take from it:**
  - the card list with effects, which the bridge already writes out;
  - the card pictures;
  - its formats: banned cards, banned pairs, banned blocks and sets. The bridge gains this.
  - the rules it keeps in code and not in the formats: which cards allow any number of copies, and the leaders with their own limits. We copy these as a short list and check it against each new version.
- **Where it goes:** beside the old data, in a folder named for the version. The board reads the new data. The nets, the Python code and the installed package keep reading the old files until part 2 carries the nets over card by card.
- **Later sim versions** repeat the same steps with one command, which reports new cards, cards whose data changed, and effect pieces we don't have.

### 2. Cards, in waves

A card works when both are true:
- the engine has every effect piece the card uses;
- recorded sim games that use it replay in the engine with no unexplained difference.

The check against official text goes away (`verified.txt` and its two refusal reasons). The 23 differences from the sim that Zach approved in November stay, and they hold for every card, new ones included: the engine has one way of doing each thing. An entry written for named cards, like D016 for Kyo, widens when a new card meets the same situation. Any other mismatch is treated as our bug and fixed to match the sim. If matching would break a basic rule of the game, it goes to Zach.

**When sim versions disagree, the newest wins.** Our 1,500 older recordings stay as tests. One that disagrees with 1.46a because the sim itself changed is retired, with the reason written down.

**Order** (counts are from the 1.44a card list and will be redone on the new one):
1. Zach's two lists (at the end of this document). Blackbeard has 17 different cards. 12 of them need 22 missing pieces between them, 4 need none, and OP18-080 isn't in our card list yet. Buggy adds OP18-047, OP18-059 and ST25-004.
2. Cards that need no new piece: about 660, of which 318 already play.
3. The pieces that free the most cards legal in Standard. Of the 1,709 blocked cards in the newer data format, 48 pieces free half, 128 free three quarters and 261 free 90%.
4. Cards outside Standard, including sets 1–5, where 479 cards use an older data format. They need a reader of their own, which is a bigger job than one piece.

At any point, a card Zach puts in a saved deck goes to the front.

**Every card is in the plan.** On 2026-12-19 Zach asked whether the engine has all the cards "so I can make any deck I want", and then: "ok we need to include that in our rust engine plan as well". So the waves run until every card in the newest sim works, the older data format included. A card that can't be made to work is listed for Zach with the reason, never dropped quietly.

- **Milestone 1:** steps 1 and 2, and half of the blocked Standard cards.
- **Milestone 2:** every Standard card.
- **Milestone 3:** every card.

After each wave the deck builder shows how many cards work out of all of them.

**Recording:** random bots play random legal decks in the sim, so every card in a wave is seen being played and used. The builder sets how many games each card needs. Recording over 30 minutes is reported to Zach first.

### 3. Deck builder

A new screen, opened from the start screen with **Decks**.

```
 Decks   [Blackbeard        ]  Standard v          50/50 Legal   Undo  Save  Copy list  Paste list
+-----------------------------------------------------------------------------------------------+
| [Leader ]  Characters 38            Events 8          Stages 4        | Cost bars              |
| [picture]  [1 x4][1 x4][2 x2]...    [1 x4][2 x1]..    [1 x4]          | Counter +1000:21 ...   |
+-----------------------------------------------------------------------------------------------+
| Leader: Marshall D. Teach, black cards only                                                    |
| [ Search name, number, type, effect                         ]   473 cards                      |
| Color (1) | Type (3) | Cost | Counter | Keyword | Archetype | Set | Power | More    Clear (2)   |
| [card] [card] [card] [card] [card] [card] [card] [card] [card] [card] [card] [card]            |
+-----------------------------------------------------------------------------------------------+
```

**Zach chose this layout on 2026-12-19:** "I prefer the sim look more with the deck in the top and the card list on the bottom But I think the searching in oplaytcg is better than the sim. That when I select a black leader it only shows black cards or if I pick say promo nami [...] it would only show east blue cards because that's the only allowed cards for it". It replaces the first sketch, which had the cards on the left and the deck on the right. A row of filter buttons opens panels of chips, several at once, and a line says why the list is short.

- **Pick a leader first.** The card list then shows only cards that leader can use.
- **Click a card to add it;** click it in the deck to take one out. A right click reads it large, as on the board.
- **The legal badge** updates as you build and names each problem, like "5 copies of Kuzan" or "Bonney can't be in a deck with this Luffy".
- **Rules, the same as the sim's:**
  - one leader and 50 cards;
  - only the leader's colors;
  - 4 copies, except cards that allow any number;
  - the leader's own limits, like Rayleigh's "no cards that cost 5 or more";
  - the format's banned cards, banned pairs and rotated blocks.
- **Formats:** Standard (the sim's Western format) by default, and Unlimited, which allows every card, as in the sim.
- **Cards that only work with another leader,** like "if your Leader has the Blackbeard Pirates type", are legal, so they can be added. They carry a small note that they do nothing with this leader.
- **Cards that don't work yet** are grey and say so. They can still be added and saved, and that puts them at the front of the line. The deck can't be played until they work.
- **Getting decks in and out:** paste a list (`4xOP09-089` lines, the sim's format), copy a list, or pick one from the sim's own deck folder, which is only read.
- **A deck that isn't legal or finished** can be saved, with its problems shown. It can't be played.

### 4. Choosing decks for a game

- The start screen lists every saved deck for each side, and adds **Random**, which picks one of the playable ones. The game then says which it picked.
- A deck that can't be played is grey, with the reason, as today.

### 5. Board changes

1. **No repeat question.** When a card's "you may" effect was already used this turn, and using it again would change nothing except paying its cost, the board doesn't ask. Example: Yamato (EB05-046) makes the Leader's base power 7000 for the turn, so the next attack that turn brings no question.
   - This is the board answering "no" for Zach. The engine still offers the choice, so the AI and saved games don't change.
   - What the cost itself changes doesn't count. Trashing a card can raise Burgess's power, but the board still doesn't ask. Asked whether the board should ever ask about Yamato twice in one turn, Zach said "Never" (2026-12-19). A second Yamato doesn't bring the question either once the Leader is at 7000.
   - The board still asks when the effect itself would do something new: an effect that does its work again on each attack, or Yamato when the Leader isn't at 7000 yet because the trash was too small the first time.
   - To use it anyway, for example to put another card in the trash, Zach selects the card and presses **Ask me again**. The board then asks at the next chance that turn.
   - The log says when the board skipped a question.
2. **Buttons in one place.** The Activate button comes off the card. Selecting a card shows its moves as buttons in one fixed spot by **End turn**: **Activate**, **Attack**, **Give DON!!**, **Play** and so on, whichever that card can do. The menu beside the card goes away. Its other lines (Read card, what the symbols mean, why the card can't act) move to the same spot.

## Constraints

- No git commands by any agent in this project. Never `cargo fmt`.
- Read-only: `~/Downloads/1.45b_Mac`, the 1.46a folder once it is there, `~/Library/Application Support/com.Batsu.OPTCGSim`, `data/replays/ranked`, `runs/`.
- Nothing leaves the Mac. Official card text for new cards isn't needed here: the board shows the picture. The nets will need it in part 3, and fetching it is a separate question for Zach.
- Before using the sim: `pgrep -f OPTCGSim`. The Rust engine session ("Rebuild the One Piece card game engine in Rust") and the AI training session share it, so each tells the other before taking it and when done.
- The board works at 1280×800 and larger. `optcg_app` builds with `--release`, under `nice -n 10`.
- `engine/` stays under 10 GB, pictures and recordings included. It is at 9.0 GB today, 8.9 GB of it build output in `target/`. Old build output may be cleared to make room, but not `target/wheels`, `target/tools` or `target/maturin`.
- Card pictures stay on this Mac, out of git and out of training.
- Plain words on the board. Zach uses they/them. Tests come first for every behavior change.

## Known risks

- **1.46a changed how the sim resolves actions** ("BIG change to how actions auto-resolve" in its notes). The bridge that records games is a patch on the sim, so it may need work before any recording. Find this out first.
- **The sim still gets fixes.** 1.46a's notes list about 20, one of them for a card in Zach's Buggy deck. Each new version can change how a card that already works should behave, so the one-command update has to replay old recordings' cards on new ones.
- **Cards keep coming.** New sets bring new pieces. The waves order and "front of the line" keep the work on cards Zach uses.

## Calls I made (Zach can change any)

- The 23 approved differences stay and hold for new cards too. Everything else follows the newest sim.
- The AI (part 2) doesn't wait for every card. The waves run beside it.
- Standard means the sim's Western format.
- Random picks from saved decks. It doesn't invent one.
- Zach's own decks are saved in `decks/mine/`, apart from the four training decks, which open as copies.
- All of a card's moves go to the fixed spot, not only Activate and Attack.

## How it gets built

Zach's working style (`zach-mode`): superpowers plans, pstack builds. "When doing these builds can we make sure we're using our pstack skills".

| Step | Use |
|---|---|
| The plan for this design | superpowers `writing-plans` |
| Data, deck builder, deck choice, board changes, effect pieces | pstack's **Feature** playbook, with **architect** before code that other parts call |
| A replay mismatch or a board bug | pstack's **Bug fix** playbook |
| How the button spot and the deck builder look | pstack's **Prototype** playbook: try it on the real board, then show Zach screenshots |
| The card waves | pstack's **Multi-phase plan**, with **swarm** for cards that don't share code |
| Review | pstack's **interrogate**, on a different model from the one that wrote the code, until it passes |
| Before a part is called done | **no-comments**, `/deslop`, and a run of the real board |

- Workers are `poteto-agent`s, with the models in Zach's pstack settings.
- Where pstack and this project's rules disagree, the project's rules win. So there is no git, no commit and no PR step (snapshots stand in for diffs), and the "ask first" rules above still hold.

## Left to the builder

- The data folder's layout and how the engine is pointed at it.
- How to tell that using an effect again "would change nothing" (playing it on a copy of the game is fine).
- How the button spot fits at 1280×800 beside the banner, the bot's hand and End turn.
- Colors, sizes and filters in the deck builder. Screenshots go to Zach when the deck builder is done, and again after the board changes.
- How random legal decks are made for recording, and how many games each card needs.
- How the work splits into plans and tasks. The card waves can be a plan of their own.

## Zach's lists (2026-12-19)

**Blackbeard**
```
1xOP09-081
4xOP09-089
4xOP09-095
4xOP11-083
2xOP17-095
4xEB05-046
4xOP09-086
4xOP18-080
1xPRB02-015
1xOP09-084
4xOP10-082
3xST27-003
3xOP09-093
4xOP09-096
1xOP09-097
3xOP09-098
4xOP09-099
```

**Buggy**
```
1xOP09-042
4xOP09-056
4xOP18-047
4xOP16-056
4xST25-002
4xST25-004
4xST25-005
4xOP09-048
2xOP16-051
4xST25-003
4xEB05-021
4xOP09-051
2xOP18-059
4xOP09-057
2xOP06-058
```
