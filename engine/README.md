# The Rust rules engine

This folder holds our own rules engine for the One Piece Card Game. It replaces the OPTCGSim fan simulator for the AI work. It plays by the official Comprehensive Rules, and it reads each card's effects from the sim's effect data in `data/cards_dump.jsonl`.

The first milestone (E1) covers the Rocks and Buggy decks. The engine replays Zach's 24 saved games and 1,000 recorded sim games. Every difference from the sim is either explained by a listed entry or reported as a failure.

Three rules hold everywhere:

- The engine refuses any card it can't play exactly. A deck with such a card doesn't load.
- A seat sees only its own view. A seat copy of a game holds no hidden card from the real game.
- Where the sim breaks an official rule, the engine follows the rule, and the difference gets an entry in `docs/differences.md`.

## The crates

The workspace in `crates/` has seven crates.

| Crate | Folder | What it does |
|---|---|---|
| `optcg_cards` | `crates/cards` | Loads the card data and the official card text. Reads deck files (`load_deck`, `parse_deck`). Refuses cards the engine can't play (`check_deck`). |
| `optcg_core` | `crates/core` | The rules: game state, turns, battles, the effect interpreter, views, seat copies, the random bot and saved games. |
| `optcg_simfmt` | `crates/simfmt` | Translates between the engine and the sim's formats: its state tables, its action JSON and its log lines. |
| `optcg_conform` | `crates/conform` | The replay test. It replays recorded sim games through the engine and compares every decision. |
| `optcg_play` | `crates/play` | The test board's logic with no screen: a game against the random bot, what Zach may see, the log, playtest files and cases. It is the only code that reads `Game` for the board. |
| `optcg_app` | `crates/app` | The Bevy window, `optcg-app`. It draws what `optcg_play` hands it. The only crate that uses Bevy. |
| `optcg` | `crates/cli` | The command-line tool: `bots`, `bench`, `coverage`, `replay` and `playtest`. |

`tools/record_sim_games.py` records new sim games through the Python `optcg_ai` server.

## Build and test

Run every command in this section from `engine/`.

```sh
cargo build --workspace --exclude optcg_app --locked
cargo test --workspace --exclude optcg_app -q
cargo clippy --workspace --all-targets --exclude optcg_app -- -D warnings
```

The test board, `optcg_app`, builds and tests only with `--release`. Use `nice` so that training on this Mac keeps its CPU:

```sh
nice -n 10 cargo build --release -p optcg_app
nice -n 10 cargo test --release -p optcg_app -q
nice -n 10 cargo clippy --release -p optcg_app --all-targets -- -D warnings
```

Why: Bevy is big. Building it both ways would leave two Bevy builds on disk, so only the release one exists. The other crates don't use Bevy, so the first three commands never build it.

The tests read the real card data, the decks in `../decks/` and Zach's saved games in `../runs/*/human_games/`. A few tests also run the project's Python through `uv`, so `python/` must be set up.

## Play the test board

The test board is a window where you play the random bot, on the Rust engine. Its title is "Rust engine – test board". Use it to check that the engine plays by the rules, and to mark any moment that looks wrong.

To start it:

```sh
./play.sh
```

`play.sh` builds the app first, at low priority, and then starts it. It works from any folder. If the build fails, it says so and stops. Flags go through to the app: `./play.sh --seed 7`.

### The start screen

The start screen asks for:

- your deck and the bot's deck. A deck the engine can't play is greyed out, with the reason
- your seat: Player 1 or Player 2
- who goes first: you, the bot or a coin flip
- the seed. The seed decides every shuffle, so the same seed and the same moves give the same game. "New seed" picks another one

Press **Start** to play. If an earlier game wasn't finished, **Continue unfinished game** appears next to it.

### The top bar

- **Show everything.** Shows the bot's hand, both decks' order and face-down Life. It is for test games only, and starts off. While it's off, nothing on screen depends on a card you couldn't know.
- **Play my only-choice moves.** When you have exactly one legal move, the app plays it for you after a short pause. It starts off.
- **Bot speed.** Each click moves to the next speed: Step, Slow, Normal, Fast. At Step the bot waits until you press **Next bot move**. Slow waits 1.5 seconds before each bot move, Normal 0.6 seconds and Fast 0.15 seconds.
- **Log: Simple | Full.** Simple shows the key events: plays, attacks, blocks, K.O.s, damage and the result. Full shows every event. Switching never loses a line. The bot's own choices, the `Bot: …` lines, show only with Show everything on and the log on Full. The lines read plainly: a card put back in a deck says which end it went to ("You put Mohji at the bottom of your deck."), DON!! going back say whose cards they were on ("2 DON!! on your opponent's cards went back to the cost area, rested."), and a finished game has one result line.
- **Flag this moment.** Opens a box where you can type what looks wrong. Enter saves the flag, and Esc cancels it. The bot waits while the box is open, so the flag lands on the moment you saw. A flag saves the number of moves so far, so the moment can be looked at again later.
- **Concede.** Gives up the game. It asks twice: the first click turns the button into "Concede? Click again", and the second click, within 3 seconds, concedes. Any other click cancels it.
- **New game.** Goes back to the start screen. A game you leave unfinished can be continued later.

### The table

The window has three columns: the left column, the mats in the middle, and a narrow panel on the right. The panel has the Card section, which shows the picture and text of the card under the mouse, else of the card whose menu is open, and the log.

The left column holds, from the top:

1. The bot's hand (see "The bot's hand").
2. The prompt, with any cards you choose from (see "The prompt").
3. Your hand (see "Your hand").

The middle column holds the bot's mat over yours. The two mats meet in the middle, 4 points apart, and reach the bottom of the window.

Each mat is laid out like a playmat. The zones have no outlines and no names: the cards lie on the plain mat, in their places. Yours has three rows in the middle, from the center out:

1. Characters.
2. Your Leader in the middle and the Stage on its right. Nothing sits left of the Leader.
3. The DON!! row: the DON!! deck at its left end, nearer Life, then the Cost area.

On each side of them an outer column runs the mat's full height: Life on the left, and the Deck and the Trash on the right, the Deck nearer the center (beside the Characters and the Leader row) and the Trash beside the DON!! row. Both outer columns are as wide as a Life card lying sideways, so the two Leaders sit in the middle of the mats, one above the other.

The bot's mat is the same mat turned around, as if it sat across the table. Its DON!! row is at the top, its Characters are nearest the center, its Life is on the right, and its Trash is at the top left with its Deck under it. Its DON!! deck is at the right end of its DON!! row, and its Stage left of its Leader.

- Every card on the mats is one size, 77×106 at the smallest window: the Characters, the Leaders, the Stage, the Cost area's DON!!, the Deck, the DON!! deck, the Trash's top card and the Life cards. The mat cards grow with the window, as far as two mats of three rows fit its height and a full row of five Characters, all lying sideways, fits between the outer columns. When the window is taller than that needs, the mats' rows spread out to fill it.
- The Cost area shows one DON!! card per DON!!, at that size, starting next to the DON!! deck. Active ones stand upright, then the rested ones lie sideways. When they don't fit side by side, each covers part of the one before it, and the last shows whole: with ten at the smallest window, each still shows at least 34 points. The counts are in words over the cards' outer edge, like "3 active · 2 rested": at the bottom of your mat, at the top of the bot's.
- The DON!! given to a card are tucked behind it, peeking out 20 points, with their count, like **×2**, on the card's corner, as large as the card's power. Under your cards they peek out below; under the bot's, which face you from across the table, above. The Characters row and the Leader row keep a band for them.
- Life lies sideways up its column, the cards spread so the stack runs the mat's height. The top card, the one damage takes first, shows whole at the outer end: the bottom of your mat, the top of the bot's. Each card under it shows a strip, at least 12 points with eight Life. The count is on the top card. A face-up Life card shows face up on top of the stack.
- The Deck shows one card and the count. The Trash shows its newest card and the count. Click either Trash to look through it (see "Look through a trash").
- An empty zone shows nothing. The Deck, the DON!! deck and the Trash still show their count, even 0.
- Rested Leaders and Characters are turned sideways.

At the smallest window, 1280×800, the whole board fits without scrolling. The left column is 176 points wide there and grows with the window's height, but no faster than its width.

### The bot's hand

The bot's hand sits at the top of the left column, so you can count it and weigh how much counter it may hold. Over it, in big words, is how many cards it holds: "1 card" or "6 cards", with ", 2 known" when you know some. Under that is one card per card, at the size of your own hand's cards: a back for each card you don't know, then the cards you know face up, each tagged **Known**. When they don't fit side by side, each covers part of the one before it. With Show everything on, all its cards show face up. Hover a known or shown card to read it in the Card section; a back shows nothing there.

### The prompt

The prompt sits in the middle of the left column, between the two hands, and is only as tall as what it holds. Each of its lines is centered, from the top: the status line or the effect step being answered, the buttons that name no card with the hint, the bot's turn with **Next bot move**, the battle line, and the game-over banner with its two buttons.

Under the lines are the cards of the moment, two to a row, at the size of your hand's cards:

- the card resolving, yours or the bot's, first, tagged "Resolving";
- while you decide, the cards an effect shows you: search results, revealed cards and a Life card with its [Trigger], with a title such as "Cards you're looking at". While the effect step line shows, the title is left out, since the line says what the cards are for;
- while you decide, your put-back (see "Put cards back in order").

Their moves are in their menus, as your hand's are. With five cards in your hand, a search of four cards, the most these decks show, fits whole with no scrolling, with room for a fifth. When the cards need more room than the column has, they scroll up and down with the mouse wheel or a swipe, beside a scrollbar; the words and the buttons stay in view, and the cards keep their place while you click cards or the bot moves.

While the bot decides, nothing of its effect shows as cards you choose from: not the cards it searches or reveals. The log says what it revealed, played or searched. The card the bot is resolving shows in the same place as yours, so you still see which effect it is. At game over no card resolving shows.

Show everything's lists of hidden cards come next, in a box that scrolls on its own. **End turn** is the prompt's last button, right over your hand.

### Your hand

Your hand sits at the bottom of the left column, its cards at 69×95 at the smallest window. They sit side by side while they fit; then each covers part of the one before it, and the last shows whole. When a card would show less than 24 points of its width, your hand takes two rows, the first cards on the top row. With up to ten cards at the smallest window, every card shows at least 24 points, and the mouse reaches each one.

### Look through a trash

Click either Trash pile to open the trash viewer. It lies over the middle of both mats, between their outer columns, from the top of the bot's mat to the bottom of yours. Both Trash piles, both Lives, both Decks, both hands and the prompt with its buttons stay in view and can be clicked while it is open; so do the top bar and the panel on the right. Its title says whose trash it is and how many cards it holds, like "Your trash (31), oldest first", and it shows every card at hand size, oldest first, in rows that wrap, seven to a row at the smallest window, with room for more than 30 cards before it scrolls. When there are more, scroll it up and down with the mouse wheel or a swipe; a scrollbar on its right shows where you are, and the viewer keeps its place while the bot moves. Hover a card to read it in the Card section.

To close it, press **Close**, press Esc (an open card menu closes first), or click the same Trash pile again. A click on the other Trash pile switches the viewer to that trash. A new game or the end of the game closes it too. Both trashes are open to both players, so the viewer never shows a card you couldn't know.

### Symbols on cards

A card on the mats, in either hand or in the prompt can carry round symbols, 26 points across, side by side in the middle of its picture. On a hand card that the next card covers in part, they sit in the middle of the part that shows. They never cover the card's power or its counter:

- A red **×**: the card can't attack, because an effect stops it. Being rested or just played doesn't count; "just played" has its own tag.
- A purple **Ø**: the card's effects are negated.
- A blue **B**: the card has [Blocker] right now, printed or given by an effect. A negated card loses it.

The card's menu and the Card section say in words what each symbol on it means. The bot's face-down cards never carry a symbol.

A card at hand size, in either hand, in the prompt or in the trash viewer, shows its counter in amber, like **+1000**, over its power at the bottom left. So the cards of the bot's hand that you know show their counters too.

### Moves and buttons

Every move has one button, next to what it acts on.

- **A card's moves are in its menu.** Click a card to open its menu right beside it. The menu lists the card's moves, like **Attack with …** or **Add Alvida to your hand**, then what the symbols on it mean, and then, in grey, why the card can't do anything else now. A card with no moves still opens its menu, to show why. To close the menu, click the card again, click anywhere else, or press Esc. With no menu open, Esc closes the trash viewer. This works on your mat, in your hand, on the prompt's cards, and on the bot's mat when you choose a target there. A card drawn twice, like a Character on your mat whose effect is resolving, opens one menu.
- **Give several DON!! at once.** Where a menu would say **Give 1 DON!! to …**, it shows a count instead: **−** and **+** around a number, from 1 to your active DON!!, and one button, **Give N DON!!**. Each DON!! given is saved as its own move, so a continued game replays it.
- **Cards an effect shows you** sit in the prompt, and their moves are in their menus too (see "The prompt").
- **Moves that name no card**, like **Keep this hand**, **Mulligan**, **Don't block**, **No counter** or **Done choosing**, are buttons in the prompt, under its first line. A move whose card isn't on the screen sits there too.
- **Pick several cards at once.** When an effect step picks two or more cards, like Alvida's "trash 2 cards from your hand", a click on one of its cards selects it instead of opening a menu, and a second click unselects it. Selected cards have a pink outline. Once you have selected as many as the step takes, the other cards can't be selected, and the hint under the step line says so. A card that can't go with the ones already selected (for example, one with the same name when the step wants different names) can't be selected either. One button in the prompt names the action and the count, like **Trash 2 cards**, and sends them. A step that takes exactly that many works only with that many selected; one that takes "up to" works with one or more, and its **Done choosing** stays for none. Each card is saved as its own move. A step that picks one card keeps the menus.
- **End turn** is the prompt's last button, right over your hand.
- While the bot decides, the prompt says so. At Bot speed Step, **Next bot move** is there too.

A green outline means the card has a move. A gold outline marks the card whose menu is open. While the mouse is on a move button, the card it names gets a cyan outline. Hover over any card to read its official text in the Card section.

If you click a button after the board has changed, for example because the bot moved first, the click is ignored. It never lands on the wrong decision.

### Effects that ask you to choose

While an effect asks you to choose cards, the prompt's first line says which effect it is, which step, and what this choice does, for example "Buggy's effect, step 1 of 2: trash 1 card from your hand." The buttons name the action too: **Trash Buggy**, **Play Alvida**, **Add Kyo to your hand**, **Stop Mohji from attacking**, **Give Kyo −3000 power**. When the field is full, a played card makes you trash a Character first, and its button says **Trash … to make room**.

The words come from the card's effect data. When the board can't put a step in words, the line says "choose" with the count, the buttons keep **Choose …**, and the card's text shows under the line. A card you can't know stays **Choose a card**.

When the only move left is **Done choosing**, because no card can be chosen, the board plays it for you at once, whether or not **Play my only-choice moves** is on. It is saved as a normal move, and the log says so, for example "Crocodile & Mihawk's effect: no card can be chosen." The bot's choices are never played for it.

### Attacks

From the moment an attack is declared until the battle ends, an arrow runs from the attacking card to the attacked card: blue for your attacks, orange for the bot's, a little see-through so the cards under it stay readable. It passes under the menus and the trash viewer, never takes a click, and follows the cards when the window changes size. Only the idea of an arrow comes from the sim; its look is our own.

When the bot attacks and none of your Characters can block, the only move would be **Don't block**. The board plays it for you at once, whether or not **Play my only-choice moves** is on, and the log says "You have no Blocker that can block." When one of your Characters can block, you still choose.

### Put cards back in order

Some effects put cards back in your deck in an order you choose: Mr. 3, Cross Guild and Streusen, for example. The prompt then shows those cards, after the card resolving, two to a row. They read left to right, then the next row: the first goes highest in the deck, the last lowest. The words over them say which end matters: "The last card goes to the very bottom" when they go to the bottom, "The first card goes on top" when they go on top.

Drag a card among them. While you drag, the cards reorder: as the pointer passes the middle of another card, along its row or into the next row, the dragged card takes its place and the others shift over. Letting go keeps the order shown. The pointer over a put-back card is an open hand, closed while you drag; a click on one does nothing, so these cards have no green outline. Then press **Put on bottom** (or **Put on top**), over the cards, to send the whole order. Each card's placement is saved as a move, so a continued game replays it.

### Playtest files

The app saves the game after every move, in `engine/playtests/`. The file is named `<start time>-<your deck>-vs-<bot deck>.json`. It holds the seed, every choice, your flags and the log.

These files never go into training, and never into `runs/`. The seed gives away every hidden card in the game, so a playtest file would teach the AI the bot's hand. `engine/.gitignore` keeps them out of git.

### Continue a game

If you close the window or the app crashes, nothing is lost. Next time, the start screen offers **Continue unfinished game**. It resumes at the same decision, and the bot makes the same choices it would have made. Continue offers only the newest unfinished game. To go back to an older one, name its file:

```sh
./play.sh --resume playtests/<file>.json
```

### Known limits

- When the bot takes damage, a "Life [Trigger] check" step shows only if its Life card has a [Trigger]. The sim and the engine's rules model do the same. So you can tell that the bot's Life card had a [Trigger], even when the bot doesn't use it.
- After a rules fix, an older unfinished game may no longer continue, because its saved moves were made under the old rules.

### What the test board added

- Six read-only calls in `optcg_core`, for `optcg_play`: `Game::db` (the card data), `shown_to` (the cards an effect lets a seat look at), `resolving_for` (the card whose effect a seat sees resolving), `arranging` (the cards a seat is putting back in order in a deck), `effect_step` (the card choice an effect step asks of the seat deciding it, from the card's data) and `cant_attack` (an effect stops a card attacking). [Blocker] comes from `keywords::has_blocker`, which was public already.
- Bevy, in `optcg_app` only. It took `Cargo.lock` from about 40 packages to 579.

### Card pictures

Each card box shows the card's picture. At start-up, the app copies the pictures it needs from the sim's `Data` folder into `engine/card-art/`. It only reads the sim folder and never writes to it. It copies only what `card-art/` lacks, so later starts are quick.

The pictures stay on this Mac. They are never committed, shared or used in training. To read them from another folder:

```sh
./play.sh --art-from <the sim's Data folder>
```

The default is `~/Downloads/1.45a_Mac/OPTCGSim.app/Contents/Resources/Data`. A card with no picture still plays: its box is a plain text box with the name and the cost.

### Screenshots

These flags make a picture and exit. They play a test game, rocks against buggy_user unless you say otherwise, and they don't touch your saved games.

- `--screenshot <file.png>` saves a 1280×800 picture.
- `--size WxH`, such as `--size 1280x1000`, makes the window that size instead. It is at least 1280×800.
- `--moves N` plays N moves first. `--seed N` picks the game.
- `--show-all` turns Show everything on.
- `--detail <card id>` fills the Card section with that card.
- `--select <card id>` opens the menu of one of your cards, on the table, in your hand or in the prompt.
- `--put-back [N]` plays on, after `--moves`, until you put N cards or more back in order (1 when N is left out).
- `--effect-step` plays on, after `--moves`, until an effect asks you to choose cards.
- `--tray [N]` plays on, after `--moves`, until you decide and an effect shows you N cards or more (1 when N is left out).
- `--bot-effect` plays on, after `--moves`, until the bot decides while its effect resolves.
- `--hand N` plays on, after `--moves`, until your hand holds N cards or more. The play-on flags can be combined: the shot waits until all of them hold.
- `--bot-hand N` plays on, after `--moves`, until the bot's hand holds N cards or more.
- `--many-picks` plays on, after `--moves`, until an effect step of yours picks several cards, then selects as many as it takes.
- `--attack mine` or `--attack bot` plays on, after `--moves`, until that side has declared an attack.
- `--don N` plays on, after `--moves`, until your Cost area holds N DON!! or more, and your Leader and one of your Characters carry DON!!.
- `--drag`, with `--put-back`, drags the first put-back card past the middle of the second and holds it there.
- `--trash` opens the trash viewer on your trash; `--trash bot` on the bot's.
- `--trash-cards N` plays on, after `--moves`, until the trash `--trash` opens (yours without it) holds N cards or more.
- `--scroll-trash`, with `--trash`, scrolls the trash viewer to its end.
- `--cost-don N` plays on, after `--moves`, until a Cost area, yours or the bot's, holds N DON!! or more with some rested, and a Leader and a Character carry DON!!.
- `--mine <deck>` and `--bots <deck>` pick the two decks, by name in `decks/`.
- `--start-screen` shoots the start screen instead.

```sh
./play.sh --screenshot /tmp/board.png --moves 12 --show-all
```

## Turn a flagged moment into a test

When a flag points at a rules bug, keep the moment as a case. The engine is then checked against it on every run.

1. Look at the moment. This shows the options, both seats' cards and the log, at each flag:

   ```sh
   cargo run --release -p optcg -- playtest --file playtests/<file>.json
   ```

   Add `--at N` to look at move N instead.
2. Copy the playtest file into `playtests/cases/`, and say in a few lines what the rules require at that move. `playtests/cases/README.md` explains the case file: `about`, `playtest`, `at` and `expect`.
3. Check every case:

   ```sh
   cargo run --release -p optcg -- playtest --check-cases
   ```

   It exits 1 if a case fails. A case should fail before the fix and pass after it. `cargo test -p optcg_play --test cases` runs the same check in the test suite.

## Run the replay test

The replay test is the `optcg_conform` binary. It replays each game and writes a report to `<out>.md` and `<out>.json`. It exits 0 when every game is clean, 1 when a game has a difference no entry explains, and 2 when it can't run.

To replay the 1,000 sim games recorded on 1.45a (2026-11-14):

```sh
cargo run --release -p optcg_conform -- --games 'recordings/*.json.gz' --diffs docs/known_differences.json --out reports/conform-rec --threads 8
```

To replay the 500 sim games recorded on 1.45b (2026-11-23), with the bridge that lists an AI seat's put-back order:

```sh
cargo run --release -p optcg_conform -- --games 'recordings-1.45b/*.json.gz' --diffs docs/known_differences.json --out reports/conform-rec-1.45b --threads 8
```

The replay plays every recorded put-back pick. It turns on `Game::set_wait_for_finalize`, because the sim asks for Finalize even with one card left. The board and the bots leave that setting off.

To replay Zach's saved games:

```sh
cargo run --release -p optcg_conform -- --games '../runs/*/human_games/*.json' --diffs docs/known_differences.json --out reports/conform-saved --threads 8
```

Quote the patterns, so that the shell doesn't expand them. The recordings take about 90 seconds on 8 threads. A game that "left the rules" stopped where the sim's player made a move the rules don't allow. An entry says so, so it counts as explained.

## Run the command-line tool

`optcg` finds `data/`, `decks/` and `engine/` in the folder it was built in. Pass `--root <folder>` to use another one.

- `optcg bots` plays random-bot games and reports games per second. It exits 1 if a game hangs or panics.

  ```sh
  cargo run --release -p optcg -- bots --games 10000 --seed 1 --decks rocks,buggy_user
  ```

  Game `i` uses seed `seed + i`. Add `--save-dir <folder>` to save every game as `game-<seed>.json`.
- `optcg replay --file <file>` replays a game that `bots --save-dir` saved and prints its outcome.
- `optcg bench` measures steps, full copies and seat copies per second on mid-game positions. It writes `reports/bench-<stamp>.md`. Run it on a quiet machine, because other load changes the numbers.
- `optcg coverage --deck <file>` lists each card of a deck as playable or not, with what the card lacks. It exits 1 and prints a `Refused:` line when the engine can't play the deck.

  ```sh
  cargo run --release -p optcg -- coverage --deck ../decks/luffy_rg.txt
  ```

## Add an entry to the differences list

`docs/differences.md` explains, in plain language, every place where the engine deliberately differs from the sim. `docs/known_differences.json` holds the same entries by id, and the replay test reads it. The replay test excuses only what an entry's matcher accepts. Anything else is a failure.

To add an entry:

1. Write the entry in `docs/differences.md` under a heading `## D0NN <title>`. Say what the sim does, what the rules say (with the rule number), which cards it touches, and how the replay test excuses it. Cite the source and the date.
2. Add an object with the same `id` to `docs/known_differences.json`, with its `kind`, `title`, `cards`, `source`, `date` and `"status": "provisional"`. The kinds are listed at the top of `differences.md`.
3. Unless the kind is `reading`, write a matcher in `crates/conform/src/differences.rs` and add it to `MATCHERS`. A matcher answers whether its entry explains one difference at one site, such as a table difference or a recorded question the engine never asks. Keep it as narrow as the entry's text.
4. In `crates/conform/tests/differences.rs`, add a test where the matcher excuses its case and a near-miss test where a small change makes it refuse.

`Differences::load` refuses to load when the two files list different ids, when an entry that excuses something has no matcher, or when a `reading` has one. Only Zach changes an entry's status to `approved`.

## Get a card checked against its text

`check_deck` refuses a card for any of three reasons:

- Its effect data uses a setting the engine doesn't run yet. The refusal names the settings.
- It has an effect, and its id isn't in `crates/cards/verified.txt` (`not text-checked`).
- It has no official text entry in `data/card_text.jsonl`, and its id isn't in `verified.txt` (`no official text`).

To add a card to `verified.txt`, read its official text and its official Q&A. Compare them with the card's sim effect data, step by step. Write a card test in `crates/core/tests/` that plays the text. If the data disagrees with the text, the card first needs a `card_fix` entry and the fix. Then add the id to `verified.txt`, one id per line.

`optcg_core::import::import_table`, and the `import_start` and `import_table` functions in `optcg_simfmt` that call it, build a game from a table without calling `check_deck`. The replay test checks the decks itself. E3's `from_sim_table` must call `check_deck` before the engine plays from a sim table.

## Seed seat copies from their own stream

`Game::seat_copy(seat, seed)` re-deals every card that `seat` can't see, using `seed`. Take that seed from a random stream that has nothing to do with the game's seed. Never use `Game::rng()`, and never derive the seed from the game's seed. A copy seeded from the game's own randomness can deal the real hidden cards again. The bench, for example, keeps its own stream for copy seeds.

## The `testing` feature

Some code exists only for tests, because it skips a check that production code must never skip:

- `optcg_cards::testing`, whose `test_db` cards count as text-checked.
- `optcg_core::testing`, whose `Scenario` builder places any card. `optcg_play`'s `Session::around` wraps such a game in a session; the app's layout tests use both to lay out positions random games don't reach, such as ten DON!! in a Cost area, eight Life or a 50-card trash.
- `optcg_core::setup::new_game_unchecked`, which starts a game without `check_deck`.
- `optcg_conform::replay::ReplayOptions::panic_at_decision`, which makes a replay panic on purpose.

Each sits behind a cargo feature named `testing` in its crate. Each crate's tests turn the feature on in `[dev-dependencies]`, so `cargo test` builds them and `cargo build` and `cargo run` don't. To use one in a new crate's tests, add the crate to that crate's `[dev-dependencies]` with `features = ["testing"]`. `optcg_cards::repo_path` stays outside the feature, because the tools use it for their default paths.

## Keep the disk use bounded

`engine/` must stay under 10 GB. Check it with:

```sh
du -sh engine
```

`engine/.gitignore` keeps these out of git: the build folders (`target/`, `target-*/`), the card pictures (`card-art/`), your playtest files (`playtests/*.json`) and the recordings (`recordings/`, `recordings-1.45b/`). The cases in `playtests/cases/` are kept.

Most of the space is the build folder `target/`. To free it:

- `cargo clean --release` deletes the release build.
- `cargo clean -p <crate>` deletes one crate's build output.
- `cargo clean` deletes the whole build folder. The next build starts from scratch.

If a run used its own build folder through `CARGO_TARGET_DIR`, such as `target-lane-d`, delete that folder when the run is done. Recordings in `recordings/` stay gzipped and under 1 GB. Old reports in `reports/` are small, and you can delete the ones nobody needs.
