# The Rust rules engine

This folder holds our own rules engine for the One Piece Card Game. It replaces the OPTCGSim fan simulator for the AI work. It plays by the official Comprehensive Rules, and it reads each card's effects from the sim's effect data in `data/cards_dump.jsonl`.

The first milestone (E1) covers the Rocks and Buggy decks. The engine replays Zach's 24 saved games and 1,000 recorded sim games. Every difference from the sim is either explained by a listed entry or reported as a failure.

Three rules hold everywhere:

- The engine refuses any card it can't play exactly. A deck with such a card doesn't load.
- A seat sees only its own view. A seat copy of a game holds no hidden card from the real game.
- Where the sim breaks an official rule, the engine follows the rule, and the difference gets an entry in `docs/differences.md`.

## The crates

The workspace in `crates/` has eight crates.

| Crate | Folder | What it does |
|---|---|---|
| `optcg_cards` | `crates/cards` | Loads the card sets (`CardSets`), one card list per sim version, each with its tested list, and the old set's official card text. Reads deck files (`load_deck`, `parse_deck`). Refuses cards the engine can't play (`check_deck`). |
| `optcg_core` | `crates/core` | The rules: game state, turns, battles, the effect interpreter, views, seat copies, the random bot and saved games. |
| `optcg_simfmt` | `crates/simfmt` | Translates between the engine and the sim's formats: its state tables, its action JSON and its log lines. |
| `optcg_conform` | `crates/conform` | The replay test. It replays recorded sim games through the engine and compares every decision, and it decides which cards have earned a place on a set's tested list. |
| `optcg_play` | `crates/play` | The test board's logic with no screen: a game against the random bot, what Zach may see, the log, playtest files and cases. It is the only code that reads `Game` for the board. |
| `optcg_app` | `crates/app` | The Bevy window, `optcg-app`. It draws what `optcg_play` hands it. The only crate that uses Bevy. |
| `optcg_py` | `crates/py` | The Python module `optcg_engine`, for the training session's look-ahead. See "The Python module". |
| `optcg` | `crates/cli` | The command-line tool: `bots`, `bench`, `coverage`, `replay`, `playtest`, `sets`, `pieces` and `playlist`. |

`tools/record_sim_games.py` records new sim games through the Python `optcg_ai` server. With `--playlist` it records the games `optcg playlist` plans. See "Record games for a card set".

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

The page's own checks, all in `crates/app/tests/` and run with the commands above: `whole_games.rs` plays whole games by the mouse alone (`WHOLE_GAMES` sets the games of each kind and size), `window_twin.rs` is the screen's twin test (`WINDOW_TWINS`, `WINDOW_SHOTS`), `old_games.rs` opens, replays and continues saved games (`OLD_GAMES_DIR` names another folder, only read), `event_warning.rs` is the warning before an Event that would do nothing, and `frame_time.rs` times a redraw (`-- --ignored --nocapture`, on a quiet Mac). The core crate's `tests/event_warning.rs` and the play crate's `tests/event_warning.rs` hold the rest of the warning.

Why: Bevy is big. Building it both ways would leave two Bevy builds on disk, so only the release one exists. The other crates don't use Bevy, so the first three commands never build it.

The tests read the real card data, the decks in `../decks/` and Zach's saved games in `../runs/*/human_games/`. A test that needs the old card list names the set `1.44a` or makes its own root, so a newer set with a tested list doesn't change it. A few tests also run the project's Python through `uv`, so `python/` must be set up.

## The Python module

`crates/py` builds the Python module `optcg_engine`. It is thin: it converts types, lets go of the GIL for each call and turns an engine panic into a `RuntimeError`. The logic lives in `optcg_simfmt::SimGame` and `optcg_conform::Follow`.

```sh
tools/py_build.sh     # builds the wheel into target/wheels (installs maturin under target/tools once)
tools/py_test.sh      # builds, unpacks the newest wheel into target/py-test and runs crates/py/tests
```

The scripts use `../python/.venv/bin/python3.12` and never change it. `.cargo/config.toml` points `PYO3_PYTHON` at it, so every workspace command builds `crates/py` against that Python. The training session installs the wheel into its venv itself. The wheel works only beside this checkout: `CardDb.load()` reads `data/` through the checkout's path, and `Follower` reads `docs/known_differences.json` from the checkout it was built in (`CardDb.load(data_dir)` is the only override).

### The names

- `CardDb.load()` reads the repo's card data. `CardDb.load(data_dir)` reads another folder.
- `FullGame` is the real table. `FullGame.new(db, deck0, deck1, first, seed)` and `FullGame.from_sim_table(db, deck0, deck1, table, first, seed)` build one from deck texts (`NxCARDID` lines). It has `full_decision()`, `full_table()`, `full_copy()`, `apply(index)`, `winner()` and `seat_copy(seat, seed)`. It has no plain `decision` and no `copy`.
- `GuessedGame` is what `seat_copy` returns: the game as that seat can know it, with the cards it can't see dealt again from the seed the caller gives. It has `decision()`, `apply(index)`, `winner()`, `copy()` and `forced_win(attacker, node_cap, deadline_s=None)` (below). Nothing on it starts with `full_`, and it holds no table. A look-ahead plays these. `apply(index)` (and `step_many`) needs a `decision()` first: the index is into the options that call listed. `copy()` keeps the listed options.
- `GuessedGame.forced_win(attacker, node_cap, deadline_s=None)` asks whether seat `attacker` has a forced win before its turn ends. It returns `True` or `False`, or `None` when the search counted more than `node_cap` nodes or ran past `deadline_s` seconds from the call (`None` means no deadline, and 0 or less means already past). A negative `node_cap`, a seat other than 0 or 1 and a NaN or infinite `deadline_s` raise `ValueError`. It searches copies and leaves the game unchanged, with the GIL released, and it has no prune: it walks the whole tree up to the cap. At each node, in order:
  1. It counts the node. Past `node_cap` or the deadline the whole search returns `None`, so `node_cap=0` returns `None` at once.
  2. It plays the moves the bridge plays by itself. If the game is over, the node is a win when `attacker` won. A draw is not a win. A defender whose deck runs out by its next draw loses before it decides anything, so that is a win.
  3. If the turn player (as `state.turn_player` has it) isn't `attacker`, the node is a loss.
  4. If `attacker` decides, the node is a win when any option wins. End Turn is tried only when it is the only option. No options is a loss.
  5. If the other seat decides (a blocker, a counter, a [Trigger] prompt), the node is a win only when every option wins. No options is a win.

  Its results and node counts are those of the Python search in `../python/optcg_ai/lookahead/lethal.py` with `prune=False`. It skips building decision dicts and the log, so a node costs a clone, the automatic moves and one move. A shuffle inside the search uses the copy's own random state.
- `seat_view(game, seat)` returns core's `SeatView` as a dict, for tests. On a `FullGame` it is a full-information call (it lists that seat's real hand, and the name has no `full_`): for tests only, and a look-ahead must not call it.
- `Follower(db, deck0, deck1, first, start, human_seat=None)` keeps the engine in step with a live sim game. `start` is the first decision (the constructor syncs it) and `human_seat` is the person's seat. Its methods:
  - `sync(decision)` takes the sim's next decision, before its pick, and returns a `FollowStatus`. Call it once for every decision of the game, whoever picks.
  - `apply(action)` takes the pick as one of that decision's actions.
  - `status()` returns the status of the newest decision taken by the constructor, `sync` or `restart`.
  - `restart(decision)` continues a broken follow (below) and returns the status there.
  - `seat_copy(seat, seed)` returns a `GuessedGame` at the newest decision. It raises `RuntimeError` while the follow is broken or `at_decision` is false. Its log carries on from the follow's record numbers and log memory, as `FullGame.seat_copy` does.
  - `full_table()` returns the whole table, hidden cards included.
- `FollowStatus` has `ok`, `excused` (entry ids of `docs/known_differences.json` used in this call), `difference` (the reason in text, or `None`), `left_rules` (the entry id when the game left the rules, or `None`; `difference` then reads `the game left the rules: D0xx`) and `at_decision` (false when the sim asks something the engine skips or the follow is still judging it, so there is nothing to copy). A look-ahead searches only when `ok` and `at_decision` are both true.
- Errors, all `ValueError`s except where noted: `DeckRefused` (its `.cards` maps each refused card id to the settings it lacks), `TableRefused` (an effect is resolving or waiting, the table can't be imported, or a seat's cards in it aren't exactly its deck) and `IllegalMove` (a bad index, an action that isn't one of the decision's, or a move on a finished game). A broken follow and a borrow conflict raise `RuntimeError`. No class is `unsendable`, so a game can move to a worker thread.
- `step_many(games, indices)` applies `indices[i]` to `games[i]` (each a `GuessedGame` with a `decision()` listed) with the GIL released. A bad index raises `IllegalMove` that starts `game i:`, and the games before `i` keep their moves. A game listed twice, or one in use on another thread, raises `RuntimeError`. A list of unequal length raises `ValueError`.
- `bench(game, seat, seconds=1.0, seed=1)` times a `FullGame` with the GIL released and returns a dict with `seat_copies_per_s`, `steps_per_s` and `decisions_per_s`. A finished game raises `IllegalMove`. The first takes a quarter of `seconds`. The other two come from random playouts of seat copies, timing `apply` and `decision` apart. `decisions_per_s` includes building the decision (the table's dict, in Rust) and freeing the result, but not turning it into Python objects. Copy seeds and moves come from a stream seeded with `seed`, never from the game, and the game itself isn't changed.

A decision is a dict with the keys `state`, `actions`, `actor` and `log`, as `SimGame::decision` makes it.

One object must not be used from two threads at once: each thread uses its own games (`seat_copy` and `copy` make them). A call from a second thread while another is inside the same object raises `RuntimeError` (`Already borrowed` or `Already mutably borrowed`). The object is not harmed, but the call did nothing.

### Following a live game, breaks and restarts

The follow compares the engine to the sim at each decision. It breaks (`ok` is false) at a difference `docs/known_differences.json` doesn't excuse, at an entry that says the game left the rules, and after an engine panic. What a caller does:

- While the follow is broken, `sync` keeps returning `ok=False`, `apply` raises `RuntimeError` (skip it) and `seat_copy` raises `RuntimeError`. Only `restart` ends it.
- `restart(d)` takes a table with these properties: the phase is the first player's mulligan (`Start_WaitOnMulliganChoice`), the main phase (`PlayerTurn_Action`), the attack target (`Attack_SelectingTarget`), the block step (`Attack_WaitOnBlocker`) or the counter step (`Attack_WaitOnCounters`), and `effect` is empty, and `shown` and `action_choices` are empty.
- It refuses every other table with `TableRefused` and changes nothing (the status stays as it was). That includes a table with an effect resolving, a block step whose `action_choices` hold waiting effects, `Life_ActivateTrigger` (a [Trigger] prompt), `Action_SelectingDeploySwap`, and the second player's mulligan. The saved games hold many such tables with no effect resolving, so a caller must expect the refusal and try at a later decision. On `TableRefused`, keep syncing and try again at the next decision.
- `restart(d)` takes the place of `sync(d)` for that decision: it may follow a `sync(d)` that reported the break, or replace it. Then `apply(d)`'s pick as usual and go on with `sync` for the decisions after it. Calling `sync(d)` after `restart(d)` breaks the follow again, because no pick was applied for the decision it just took.
- An `apply` that raises `IllegalMove` (an action dict that isn't one of the decision's) leaves the pick unapplied, so the next `sync` breaks the follow.
- A restart mid-turn starts the once-per-turn state fresh, so the follow can break again on an ability the sim already used.

### Hidden information

- A `GuessedGame` holds no real hidden card of the seat copy's opponent. The cards the seat doesn't know trade places at random in the copy, each uid together with its card, so a uid still names its real card but tells nothing about where that card really is (`crates/core/src/copy.rs`).
- `FullGame`, `Follower.full_table()` and `seat_view` on a `FullGame` give real hidden cards. Only tests use them.
- `FollowStatus` text (`difference`) and `Follower` error text come from the full sim table and can quote real hidden cards (for example `players[1].hand[0].id (OP17-040)`). Keep them out of the look-ahead's search and features: log them, and never feed them to a guess.
- A known gap, not exposed today: after a hand card goes face down (back in a deck, or on top of the Life cards with no reveal: P-048, EB05-053, ST29-007, OP08-117), the uids the other seat still knows can say which card left. The engine keeps what the other seat knew of the hand, minus one copy of each identity, and picks the cards that stay known in hand order. With the hand X(a), X(b), Y(c), Z(d), where the other seat knows a, b and c: if a leaves, b stays known, and if any other card leaves, a stays known. A look-ahead that compared uids across seat copies could learn that the card put face down was an X. No card in the current decks moves a hand card face down (the cards that do are in `cards/held-back.txt`), and `build_view` ignores uids, so nothing is exposed. This needs a fix before they are let go.

Crates added for this module, all from crates.io: `pyo3` 0.30.1 (pinned with `=`, feature `abi3-py312`) with `pyo3-ffi`, `pyo3-build-config`, `pyo3-macros` and `pyo3-macros-backend` (all 0.30.1) and `target-lexicon` 0.13.6, and `maturin` 1.16.0 (installed by `tools/py_build.sh` with `cargo install --locked`, under `target/tools`, not part of the workspace).

## Play the test board

The test board is a window where you play the random bot, on the Rust engine. Its title is "Rust engine – test board". Use it to check that the engine plays by the rules, and to mark any moment that looks wrong.

To start it:

```sh
./play.sh
```

`play.sh` builds the app first, at low priority, and then starts it. It works from any folder. If the build fails, it says so and stops. Flags go through to the app: `./play.sh --seed 7`.

### The labels

Each player's label in the left part says who plays and which deck: "You · Blackbeard", "AI · Buggy". A name wider than the left part (230 points at the smallest window) is cut with "…". "turn 7" stands on the label of the side whose turn it is. When Random picked the deck of a game you started just now, a line under the label says "(picked at random)". **Play again** keeps the decks of the game just played, picked at random or not, and keeps that line. A game you continue, a replay and **Play from here** show the names from the game's file and never say "picked at random": the file has no field for it, and the file's format is the same as before. The file holds the real deck's name and cards, never the word Random.

### The splash page

The app opens on a picture of the island of scholars at dusk, drawn for it, with its great library tree. The picture covers the window at every size without stretching: a wider or taller window shows more sky or sea. The window opens on it at once. The card pictures load behind it, and as they do the tree's windows light up one by one (never in under about 1.5 seconds), while loose pages drift. Then the only words, "Click to continue", show near the foot. A click or any key goes on to the start page. `--screenshot` and the tests start on the start page; `--screenshot FILE --splash` shoots this one. The picture and the places of its lights are in `crates/app/assets/splash/` and are built into the program.

### The start page

The start page has three large buttons and nothing else: **Deck Builder**, **Play** and **Play vs AI**. **Play**, against other people, is grey and says "Coming later". When a run of the deck builder left a deck with unsaved work, one line under the buttons says so, with **Open it** (or **Show them**, for more than one), which opens the deck builder on it.

### Play vs AI

**Play vs AI** opens a page of its own, with **Back** at the top left. The two sides mirror each other on one middle line: "Your deck" on the left, "AI deck" on the right and "vs" between them. Over each is the Leader's whole card, with a dropdown under it. A right click on a Leader reads the card large.

- A closed dropdown shows the deck's name. Opened, each row shows the Leader's small picture and the name, and for a deck the engine can't play, why. That deck is grey and can't be chosen. The list scrolls on its own and always lies inside the window, under its button or, with too little room under it, over it. It works with the arrow keys and **Enter**, and **Esc** or a click anywhere else closes it. Only one list is open at a time.
- **Your deck** lists your decks and **Random**. **AI deck** lists Rocks and Buggy and **Random** between the two, and none of yours. The first time the app starts, your list also gets a copy of each of the AI's decks (Buggy, Luffy, Robin, and Rocks copy: a name a deck of yours or a training deck already has gets "copy" added, as the deck builder names a copy), which are yours to play, change or delete. A deleted copy doesn't come back, and a deck of yours is never touched. If the copies can't be made, one line on the start page says so.
- **Random** plays one of the decks of its own list that can be played. The pick comes from the game's seed and is made when you press **Start game**: the same seed and the same decks give the same pick, and each side picks apart from the other. The picture is a card back with a "?". The game says which deck it was once it has started (see "The labels"). With no playable deck, Random is grey.
- **Who goes first** is **You**, **Coin flip** or **AI**, with Coin flip chosen at first. You always play the lower mat. Every game gets a new seed.
- The page opens with the two decks of the newest saved game, or with your first deck and Rocks. A deck saved, changed or deleted in the deck builder is in the lists as soon as the page opens again. A deck that was renamed there keeps its pick under the new name. When a chosen deck is gone or can't be played any more, no other deck is chosen in its place: its side says "Blackbeard isn't there any more. Pick a deck." (or why it can't be played) and **Start game** is grey with that reason. With no deck of your own, the left side says "You have no deck yet." and has **Build a deck**.
- **Start game** starts the game. Under it, **Continue: Blackbeard vs Rocks** appears when an earlier game wasn't finished, and **Past games** opens the list of saved games.

### Past games

**Past games** lists every game file in `engine/playtests/`, newest first. A row is one line: the date and time (your Mac's clock, like "Sun 6 Dec 2026, 05:37"), your deck against the AI's, the result or "Unfinished", the moves ("60 moves"), the flags ("1 flag" or "3 flags", when there are some), and, for a copy, where it came from (see "Replay a past game"). **Replay** on a row opens that game. When a game can only be replayed up to some move, the row says so in orange, "replays to move 40". A file the app can't read shows a grey row with the reason, "x.json: can't be read: ...", and a game it can't deal again shows "can't be replayed: ...". Neither has a button. The list reads a file again only when it is new or has changed, so coming back is quick. With no games it says "No games yet." **Back** and **Esc** go back to Play vs AI. A replay's **Close** comes back to the list, scrolled where it was.

### The deck builder

**Deck Builder** on the start page lists every deck: your own, the training decks, and the sim's own decks (only read, opened as copies). A row shows the Leader's small picture and name, the cards (50/50), the format, and whether the deck can be played or why not. **New deck** starts one. A deck opens with the deck across the top (the Leader, the cards by kind, the cost bars) and the card list across the bottom.

- **Cards.** A click on a card in the list adds 1 copy, Shift+click fills up to 4 (4 more for a card that allows any number). In the deck a click takes 1 out and Shift+click takes them all out. A hovered card in the deck shows a small − and +. A right click reads a card large, anywhere on it. **Undo** (or Cmd+Z) takes back the last 50 changes.
- **The list** never holds a card the Leader may not use. Choosing a Leader sets the filters (its colors, and Character, Event and Stage), and the line over the search box says why the list is short ("Leader: Nami, only blue East Blue cards"). Words in the search box are looked for at the start of words, all of them, in any order. The nine filter buttons open panels of chips, several at once. Standard hides the cards it bans until **Show banned** is on.
- **Esc** goes back one step: it empties the search box, then leaves the box, then closes a panel or menu, and only then asks to leave the deck.
- **Copy list** and **Paste list** (Cmd+C and Cmd+V with no words marked in a box) use the Mac's own clipboard, so a list goes to and comes from other programs. They give the same deck back, a deck without a Leader too ("No Leader yet"), and an Unlimited deck stays Unlimited. A pasted list goes into the deck, never into a box. An empty clipboard, a picture on it or one that refuses is one plain line, and nothing changes.
- **Problems.** The band under the top bar has one chip for each card with a problem. It is two lines high and scrolls, with a thin scrollbar; when more chips are below those two lines, its end says "and 5 more". The badge in the top bar always counts them all.
- **Marks** on the cards of the deck: "Not working yet", "Doesn't fit this Leader", "Banned" and "Does nothing with this Leader". The legend under the Leader names each one in use.

**Where decks are kept.** Your decks are files `decks/mine/<name>.txt`. The training decks are `decks/*.txt`, and nothing writes them.

- **No deck is ever lost.** A save takes along the bytes the app last read from the deck's file or wrote into it. If the file is something else, gone or new, nothing is written and the screen asks: "Blackbeard was changed outside this app. Replace it, or save yours as a copy?" A rename asks the same when the file under the old name was changed outside. Whatever file a save replaces is first copied to `decks/mine/deleted/` (under a free name), unless its bytes are the ones the deck was read from. If it can't be copied, nothing is written. A rename (saving under a new name) moves the old file to `deleted/` after the new one is written, and the line says where it went; the two files are told apart by device and inode, so a name that only differs in accents or case is the same deck. **Delete** moves a deck there too, and a deck with unsaved changes keeps both: the file as it is on disk (`Blackbeard.txt`) and the changes (`Blackbeard (unsaved).txt`), or nothing is deleted; the question and the line afterwards say so. To get a deck back, move its file back by hand. Notes in a deck file (`//` and `/` lines, and DON!! lines) are kept: a save writes them back at the top, in their order, also through a rename and Save as copy. One rule splits a file into lines (CR, LF or CRLF, and a byte order mark at the start), and every line is a card, a note, one of the app's own (the format, "No Leader yet"), blank, or a line that wasn't read, so a file never gains or loses cards on a save. A saved game holds none. `.TXT` is a deck file like `.txt`.
- **Lines that weren't read.** A deck file with a byte that isn't text, or a line the reader doesn't know, opens with a line that stays: "2 lines of this deck weren't read", with **Show them**. A save keeps the original file in `deleted/` first, and says so.
- **Unsaved work.** Each run of the app keeps a deck with unsaved changes in a file of its own in `decks/mine/.unsaved/` (named with the run's process number and start time, and a counter), as soon as the deck changes. A run only ever writes and removes its own; it says it is still going by holding a lock on a file named for it, which the system lets go of however the run ends. A closed window, Cmd+Q or a crash loses nothing: the next list of decks offers every file of a run that isn't going, newest first, at most five with "and 2 more", each as "Unsaved changes to Blackbeard from 00:12" with **Open** (the file becomes this run's own) and **Throw away** (which moves it to `deleted/`). Save, Leave without saving and Undo back to the saved deck remove the file. Twice a second the app looks that the folder, its lock file and the deck's file are still there, and writes them again when they aren't (a program that cleans hidden folders can't take the changes with it); while it can't, a line says "Your changes can't be kept safe right now" with why. Unsaved work that holds nothing the deck's file doesn't is not offered and is removed, and a file that can't be read is named in a line. Nothing sweeps what a killed write can leave: a `.tmp` file beside the deck or in `.unsaved/`, or an empty file in `deleted/`; they are safe to delete by hand. A deck with lines that weren't read says so again when its unsaved work is opened.
- **Names.** A name holds letters (an accent as its own character too), digits, spaces, `-`, `_` and `'`, up to 40 characters. For another name the box offers the nearest one that is allowed, and one line says which characters were the problem.

The code is in `crates/app/src/deck_screen.rs` (the screen), and three files with no drawing in them: `deck_edit.rs` (what a click does to the list, and Undo), `deck_find.rs` (search, filters and the Leader's limits) and `printed_text.rs` (the printed text of the cards, read from `data/card_text_1.46b.jsonl` first and `data/card_text.jsonl` for the cards it lacks; seven cards whose text came with a web page's leftovers and no attribute are repaired as they are read). The files on disk are handled in `crates/play/src/decks.rs`.

### Tools

The tools are in **Tools**, a button at the foot of the right part, with **Concede** beside it. Press it and the tools take the Log's place in the panel; press it again for the Log. Nothing on the table moves, and the question stays in view. Tools start closed and stay as you left them when you start a new game or press Play again.

- **Show everything.** Shows the AI's hand, both decks' order and face-down Life. It is for test games only, and starts off. While it's off, nothing on screen depends on a card you couldn't know. The decks' order and the face-down Life show as lists of names, "Hidden cards", over the Log in the panel. They scroll on their own when they are long, and go with Show everything.
- **Play my only-choice moves.** When you have exactly one legal move, the app plays it for you after a short pause. It starts off.
- **AI speed.** Each click moves to the next speed: Step, Slow, Normal, Fast. At Step the AI waits until you press **Next AI move**. Slow waits 1.5 seconds before each AI move, Normal 0.6 seconds and Fast 0.15 seconds.
- **Log: Simple** or **Log: Full.** One button, named for what the Log shows now; a click switches. Simple shows the key events: plays, attacks, blocks, K.O.s, damage and the result. Full shows every event. Switching never loses a line. The AI's own choices, the lines that begin `Bot:` in the file, show as "AI: ..." and only with Show everything on and the log on Full.
- **Flag this moment.** Opens a box where you can type what looks wrong. Enter saves the flag, and Esc cancels it. The AI waits while the box is open, so the flag lands on the moment you saw. A flag saves the number of moves so far, so the moment can be looked at again later.
- **Back to start.** Goes to the start page. A game you leave unfinished can be continued later.
- **Seed.** The game's seed, only to read.

**Concede** gives up the game. It asks twice: the first click turns the button into "Concede? Click again", and the second click, within 3 seconds, concedes. Any other click cancels it. A "Not saved" chip, in orange, stands in the question when the last save failed, with the reason under it.

### The panel

The right part of the page holds, from the top, the AI's hand, the panel, **End turn**, and **Tools** and **Concede**. The panel is always open and has three parts, from the top: the question (see "The question"), the card you clicked (see "Moves and buttons"), and the Log, newest line at the bottom. The Log takes all the room that is left, and all of it when no card is clicked. Tools take its place while they are open.

### The table

The page has three parts side by side. The **left part** (230 points wide at the smallest window) holds the labels, each beside its own mat (see "The labels"), and your hand at the foot (see "Your hand"). The **middle** holds the two mats, the AI's over yours, with no strip between them. The **right part** (318 points wide there) holds the AI's hand, the panel, End turn, Tools and Concede (see "The panel"). The page works at 1280×800 and in every larger window, and nothing is covered or cut off. In a nearly square window the panel gets narrower before the cards get smaller.

The table is a dark navy. Each mat is tinted by its side, blue for yours and red for the AI's, with a thin edge and a soft glow in the same color.

Your mat has three rows, from the middle out, and Life is a column at the left that runs along the first two:

1. Characters, across the rest of the row beside Life.
2. Your Leader in the middle, then the Stage, then the Deck, to the right.
3. The DON!! row: the DON!! deck at its left end, under Life, then the cost area across the middle, then the Trash.

The Deck and the Trash are one column at the right edge, the Deck exactly above the Trash. The AI's mat is yours turned half a turn, as if it sat across the table: its Trash is at the top left and its Deck directly under it. An empty place for a Character, the Stage or the Trash shows as a faint dashed outline with its name; where a card lies there is none.

- Every card on the mats is one size, 83×114 at the smallest window and never smaller than 75×104 in a window of 4:3 or wider. They grow with the window.
- The cost area shows one DON!! card per DON!!, at that size, starting next to the DON!! deck. Active ones stand upright, then the rested ones lie sideways. When they don't fit side by side, each covers part of the one before it, and the last shows whole. The counts are in words over the cards, like "3 active · 2 rested".
- A DON!! that an effect holds, so it stays as it is in its owner's next Refresh Phase, is a pile of its own, with a small blue chip with two bars. With the pointer on one, the words over the cards say "Stays rested next turn" (or "Stays active next turn").
- The DON!! given to a card are tucked behind it, with their count, like **×2**, on the card's corner. Under your cards they peek out below; under the AI's, which face you from across the table, above.
- Life lies sideways up its column, the cards spread so the stack runs the column's height. The top card, the one damage takes first, shows whole at the column's outer end. The count is on the top card. A face-up Life card shows face up on top of the stack.
- The Deck shows one card and the count. The Trash shows its newest card and the count. Click either Trash to look through it (see "Look through a trash").
- Rested Leaders and Characters are turned sideways.

At the smallest window the whole page fits without scrolling. A redraw takes under 33 ms.

### The AI's hand

The AI's hand is at the top of the right part, so you can count it and weigh how much counter it may hold. Its card backs are small, with the number over them ("6 cards"). A card you know lies face up, says "Known", stays as large as your own hand's cards, and shows its power and its counter. With up to fourteen cards the hand stays where it is, inside the right part.

### The question

The question is the top of the panel, always in the same place and a fixed height (104 points at the smallest window). It says what is asked now and how many are left, with the buttons that belong to no card: **Keep this hand**, **Mulligan**, **Don't block**, **No counter**, **Done choosing**, the button that sends the cards you selected, **Next AI move** while the AI waits for it, and at game over the result with **Play again** and **Back to start**. In a battle it also says the two powers.

- Under the words, small, are the cards an effect only shows you, like a revealed card or the Life card whose [Trigger] is resolving. A click on one shows it in the panel.
- The words are the effect step being answered, or the status line when there is no step. When a step can't be put in words, the card's own text follows it. What doesn't fit scrolls inside the question beside a scrollbar, and its buttons stay in reach.
- While the pop-up window is up the question keeps its words and has none of the moment's buttons: they are in the window.
- A warning stands here too: "Not saved", and the warning before an Event that would do nothing (see "An Event that would do nothing").

While the AI decides, nothing of its effect shows but its card in the panel: not the cards it searches or reveals. The log says what it revealed, played or searched.

### The pop-up window

A search, a pick among cards that nothing on the table shows (like a card taken from a trash), your put-back, and a Life card's [Trigger] question open a window over the mats, and so does looking through a trash (see "Look through a trash"). The AI's searches, put-backs and trash picks never open it while you play, and Show everything doesn't change that: you see only the card the AI is resolving, and the log. In a replay, Show everything on also shows the AI's windows.

- **Where.** It lies over the mats, centred, and is as big as its cards and words need, never bigger than the mats' side. The left part (the labels and your hand) and the right part (the question, the log and Tools) stay in view and take clicks. Its cards are big: 120×168 at the smallest window.
- **What it shows, from the top.** The source card small (a click reads it) beside a title like "Cross Guild's effect · the top 4 cards of your deck". Then a line saying where cards go, like "Deck → Hand up to 1 · The rest → Bottom of deck", left out when the effect's data can't say. Then the cards, which scroll on their own when there are many, and the buttons. The question says what the effect asks and what to press ("Drag the 2 cards into the order you want, then press Put on bottom").
- **Taking a card is select, then confirm.** A card you can take has the green outline. A click selects it: a pink outline and a tint. A second click unselects it. In a step that takes one card, a click on another card moves the selection to it. A card you can't take is faded, a left click on it reads it, and a right click reads any card. **Take to hand · 0/1** (the verb follows the effect) sends the selection. Nothing is taken until you confirm, so a click on the wrong card costs nothing. A search with no card you can take doesn't play itself: you see the cards, all faded, and press **None**.
- **The put-back** is in the same window. The cards that go back sit at the same size, in the order they go, left to right, then the next row. Drag a card onto another to change the order; the button sends the whole order, each placement a move of yours.
- **A Life card's [Trigger]** shows the card alone, large, with its [Trigger] text beside it. **Use [Trigger]** and **Don't use** are the two buttons.
- **Hide.** **Hide**, at the right of the title, tucks the window away. A hidden window is one button in the panel, **Show the window**, with the window's title under it. It lasts that decision only.

### Your hand

Your hand sits at the foot of the left part, in one row, its cards overlapping a little and fanned slightly. The card under the mouse comes to the front and stands straight. Its cards are 69×95 at the smallest window and shrink to 0.8 of that as the hand grows, then to 0.7 (0.6 for 14 and 15 cards); the row never reaches past the left part. Every card shows its cost and its power; with many cards the power reads in thousands ("4K"). A click on a card, anywhere on its visible part, shows it in the panel.

### Look through a trash

Click either Trash pile to look through it. It opens in the pop-up window (see "The pop-up window"), look only: the same window as a search, over the mats. Its title says whose trash it is and how many cards it holds, like "Your trash (31), oldest first". Under it are the trash's cards, every one, oldest first, in rows that wrap, scrolling on their own.

To close it, press **Close** or press Esc (the large view and a filled panel close first). To look at the other trash, press the button beside the title, which names it, like **The AI's trash (12)** in your look and **Your trash (31)** in the AI's. A click on a Trash pile opens that pile's trash when no window covers it. The scroll is kept by game and side, so an AI move while a look is open leaves it where it was, and the game's end closes it.

### Symbols on cards

A card on the mats or in either hand can carry round symbols, 26 points across, side by side in the middle of its picture. On a hand card that the next card covers in part, they sit in the middle of the part that shows. They never cover the card's power or its counter:

- A red **×**: the card can't attack, because an effect stops it. Being rested or just played doesn't count; "just played" has its own tag.
- A purple **Ø**: the card's effects are negated.
- A blue **B**: the card has [Blocker] right now, printed or given by an effect. A negated card loses it.

The panel and the large view of the card say in words what each symbol on it means. The AI's face-down cards never carry a symbol.

A card at hand size, in either hand, shows its counter in amber, like **+1000**, over its power at the bottom left. So the cards of the AI's hand that you know show their counters too.

### Moves and buttons

Every move has one button or one click, next to what it acts on.

- **A card's moves are in the panel.** Click any face-up card, yours or the AI's, and it shows in the panel under the question: the card about 120×168 points at the smallest window, with its name, power and given DON!!, and its moves as buttons under it: **Play**, **Activate**, **Give DON!!** with its − and +, and any other move with its full words. An Event reads **Play** (**Play 1** and **Play 2** with two [Main] abilities). Under them are what its symbols mean and, in grey, why it can't do anything else now. A card with no moves is shown the same way, with nothing to press, also while the AI plays and in a replay. **Read card** and a right click show it over the whole window. What doesn't fit scrolls inside the panel. While an effect resolves and no card is clicked, its card is shown. To empty the panel, click the card again, click elsewhere, or press Esc.
- **Give several DON!! at once.** Where the panel would say **Give 1 DON!! to …**, it shows a small **−** and a small **+** around one button that says **Give N DON!!**. N is from 1 to your active DON!!. Each DON!! given is saved as its own move.
- **Attack.** Click a card that can attack. Its possible targets turn green, and nothing else is green while it is selected. A click on a green target attacks at once; there is no Attack button. A click on the card again, elsewhere, or Esc drops the selection, and nothing has happened. For the engine an attack is two moves, the attacker and then its target, both sent by the one click and saved together. A game that was left between the two opens with its targets green and the question saying the attack has been declared.
- **Moves that name no card**, like **Keep this hand**, **Mulligan**, **Don't block**, **No counter** or **Done choosing**, are buttons in the question. A move whose card isn't on the screen is there too.
- **Choose single DON!! cards.** An effect that returns, rests, sets active or holds DON!! (like "DON!! −2" or "rest up to 2 of your opponent's Characters or DON!! cards") is answered on the table. Every pile of the cost area the effect may take from, yours or the AI's, has a green outline on each card, and so does the badge of a Leader or Character that holds DON!! it may take. A click on a lit pile or badge plays that kind of DON!!, one per click. A second click within a quarter of a second is not played, since a DON!! once paid can't be taken back. Chosen DON!! are pink, and the question says how many are left.
- **Pick several cards at once.** When an effect step picks two or more cards, a click on one of its cards selects it, and a second click unselects it. Selected cards have a pink outline. The button in the question sends them: it says, for example, "Trash 2 cards", and works only with a count the step takes.
- **End turn** is its own button, above Tools in the right part. While the pop-up window is up it isn't offered.

A green outline means the card has a move or is a target. A gold outline marks the card shown in the panel. While the mouse is on a move button, the card it names gets a cyan outline. If you click a button after the table has changed, for example because the AI moved first, the click is ignored. It never lands on the wrong decision.

### An Event that would do nothing

When you press **Play** on an Event whose effect can't happen now, the question warns first, in the card's own words: the price before its colon that can't be paid ("You can't trash 2 cards from the top of your deck, so Finger Pistol would do nothing."), or the condition that isn't met ("Its condition isn't met (if your Leader's type includes "Whitebeard Pirates"), so ..."). It ends "You would still pay its cost and trash it. Play it anyway?" with **Play it anyway** and **Don't play**.

- **Play it anyway** plays it: the Event is paid, trashed, and nothing happens, as the rules allow (CR 8-5; the official answers on OP01-055, OP01-089 and OP18-117). The log says so, except for an Event whose price asks for a card you don't have: it is trashed, and a lone "Don't use it" question follows.
- **Don't play** changes nothing, and nothing is saved. A click on another card, or any move, also closes the warning.
- It is the same for a [Counter] Event at the Counter Step. An Event that works has no warning.
- The warning is not a move of the game: the AI and the training never see it, and `Game::event_warning` (in `crates/core/src/effects/nothing.rs`) plays the Event on a copy of the game to read what a player would read: the log says "nothing happens", or the one thing asked is "Don't use it". A replay never warns.
- OP12-016, OP12-017 and OP12-019 get it once they can be played: giving DON!! to Rayleigh isn't built yet (`cards/held-back.txt`).

### Read a card

Right click any card that shows its face to see it large over the whole window. **Read card** in the panel does it for any card. A right click works on every face-up card: one with moves, one you select in a step that picks several, one in a put-back, and the cards you can only look at, like the cards in a trash, face-up Life and the AI's cards you know. A right click on a card only reads it: it never changes the selection, fills the panel or opens or closes the trash look, even on the top card of a Trash pile. Only a left click presses a button or acts on the board: a right or middle click on End turn, an option button, a spot button or any other button does nothing. In a step that picks several, a card that can't join the selection is read by a left click too. The card's picture is 300 by 419 points at the smallest window, and grows with it. Beside it are its name, kind and id, its numbers, colors and types, what each symbol on it means, its effect and [Trigger], and, for a card on the board, in grey why it can't act now. A left click anywhere or Esc closes it; a right click doesn't. It closes by itself if the card leaves the board, for example when you turn Show everything off while a card of the AI's hand is open. A card back, a face-down Life card and a deck never open it, and a right click on them does nothing. While it is open it covers the whole window, the **Tools** button too, so close it (Esc or a click) before you open the menu to press **Flag this moment**.

If you click a button after the board has changed, for example because the AI moved first, the click is ignored. It never lands on the wrong decision.

### Effects that ask you to choose

While an effect asks you to choose cards, the question's first line says which effect it is, which step, and what this choice does, for example "Buggy's effect, step 1 of 2: trash 1 card from your hand." The buttons name the action too: **Trash Buggy**, **Play Alvida**, **Add Kyo to your hand**, **Stop Mohji from attacking**, **Give Kyo −3000 power**. When the field is full, a played card makes you trash a Character first, and its button says **Trash … to make room**.

The words come from the card's effect data. When the board can't put a step in words, the line says "choose" with the count, the buttons keep **Choose …**, and the card's text shows under the line. A card you can't know stays **Choose a card**.

When the only move left is **Done choosing**, because no card can be chosen, the board plays it for you at once, whether or not **Play my only-choice moves** is on. It is saved as a normal move, and the log says so, for example "Crocodile & Mihawk's effect: no card can be chosen." The AI's choices are never played for it. The exception is a search or pick that opens the pop-up window: it waits there so you see the cards, and **None** plays it, with the same log line.

### A question the board doesn't ask twice

Yamato (EB05-046) says "you may trash 1 card from your hand: ... your Leader's base power becomes 7000 during this turn". Once you have used it, asking again at the next attack would only make you pay a card for nothing. So the board doesn't ask. It answers "no" for you, as a normal saved move, and the log says "Yamato's effect wasn't used again: it would change nothing." (ruling R73). All of these must hold:

1. The question is the first of an effect the game raised ([On Play], [When Attacking], [On Your Opponent's Attack] and the like), and it is yours. An effect you started with **Activate** or as a Counter is never answered for you, and neither is a [Trigger] you pressed or a replacement ("instead") effect.
2. You used the same effect of a card with the same number earlier this turn: you answered its first question with anything but no. A second Yamato counts as the first, even when the first has left the field. The board notes this as it plays the moves, so it comes out the same when a game is continued, replayed or played from a move.
3. The price is plain: cards from your hand trashed, your DON!! rested or returned, or the card itself rested. The board reads this off the game, not off the card's data, and compares the table after the price with the table after saying no, not with the table before the question. An effect that waits behind and needs no answer changes both tables alike, so it brings no question. An effect the price itself sets off (another card that waits for a hand card trashed by your Leader, say) changes only one, so the board asks. A price in steps is judged step by step: when a later step can't be paid, the steps before it still count. A price that takes a card off your field, or moves any card but from your hand to your trash, counts as doing something, so Trafalgar Law and Crocodile (OP16-045), which return a Character, are always asked. What a plain price changes never brings the question: one more card in the trash may raise Burgess's power, and the board still doesn't ask.
4. Using it would do nothing beyond paying its price, alone or with the repeats that wait behind it. On copies of your own view of the game (never the real game, which would let "it changed something" tell you what is in a deck), for every way of paying and every way of answering, the table after the whole effect is the table after only its price. "The table" is the cards in every zone, the state of each card in play, the power, cost, counter and [Blocker] of every card you can see, and the DON!! counts. After a whole use, when your next question is another repeat, that one must do nothing beyond its price either, from the table the first use left. So two Yamatos with 8 cards in the trash are both asked, because using one makes 9 and nothing happens but using both makes 10 and the Leader becomes 7000. After a "no" to the first, the second alone does nothing and isn't asked. With 7 cards in the trash, or with the Leader at 7000 already, neither is asked. An effect that draws, looks at a deck or puts cards back always counts as doing something. After 200 tried moves the board gives up and asks. The answer is worked out once for each decision.

When the game asks which of your waiting effects goes first, and every one of them would be skipped at its own question, the board takes the first by itself: "Yamato's effect goes first: the order doesn't matter, none would be used again." Each skipped effect still has its line. Each pick is played on a copy, and the effect picked must come to its own question and be skipped there: an effect that ends by itself doesn't count as skipped. When one of them would be asked, also because using two of them together turns the effect on, or when **Ask me again** is on for one of them, the order question stays.

The AI's questions are never answered for it. A log line depends on the game only: a "no" you give yourself after **Ask me again** reads as the board's own "no", live, in the file, in a continued game and in a replay. The order is the exception: after **Ask me again** the effect is asked and may be used, so the effect you pick first is your own line, "You: Resolve Yamato's effect first", also in a continued game, which keeps it from the file. Files that say "You: Don't use it" or "You: Resolve … first" in such places still replay against the board's words (`rewordings.rs`).

**Ask me again.** A card of yours whose effect you used this turn, and that can come up again this turn, has an **Ask me again** button in the panel, after its moves. It isn't offered for an [On Play] effect, for a [Once Per Turn] effect that is used up, or for a card that has left the field. It works while the AI decides, because an AI move leaves the card you selected selected while it is still on the table. After you press it the board asks at that card's next question this turn, once. It isn't saved, so a continued game starts without it, and it ends with the turn.

The board asks once too often rather than once too few: a second question is sometimes asked though using the effect would do nothing, for example when a later step could draw or look.

### Attacks

From the moment an attack is declared until the battle ends, an arrow runs from the attacking card to the attacked card: blue for your attacks, orange for the AI's, a little see-through so the cards under it stay readable. It passes under the pop-up window, never takes a click, and follows the cards when the window changes size. Only the idea of an arrow comes from the sim; its look is our own.

When the AI attacks and none of your Characters can block, the only move would be **Don't block**. The board plays it for you at once, whether or not **Play my only-choice moves** is on, and the log says "You have no Blocker that can block." When one of your Characters can block, you still choose.

### Playtest files

The app saves the game after every move, in `engine/playtests/`. The file is named `<start time>-<your deck>-vs-<bot deck>.json`. It holds the seed, every choice, your flags and the log.

A game that began as a copy of an older game, from a replay, has one more field, `copied_from`: the older file's name, the move it was cut at, and `flag`, which is true for a copy kept to hold a flag and false for a game played on from that move. A game that isn't a copy doesn't have the field, so its file is the same as before. The file format is still 1, and old files load as they were. The app never changes a file it replays.

These files never go into training, and never into `runs/`. The seed gives away every hidden card in the game, so a playtest file would teach the AI the AI's hand. `engine/.gitignore` keeps them out of git.

### Continue a game

If you close the window or the app crashes, nothing is lost. Next time, Play vs AI offers **Continue: <decks>**. It resumes at the same decision, and the AI makes the same choices it would have made. Continue offers only the newest unfinished game. To go back to an older one, name its file:

```sh
./play.sh --resume playtests/<file>.json
```

### Replay a past game

**Replay** on Past games opens a saved game on the full table, at its first move, to look at and step through. Nothing in a replay plays a move or writes to the game's file, and the AI never moves by itself. A "Replay" chip stands in the left part. The **replay bar** lies flat above the mats and pushes them down a little, and never covers them:

- **|<**, **<**, **Play** (or **Pause**), **>** and **>|** go to the first move, back one, play on by itself, forward one and to the last move. A slider moves to any move, and a counter like "12 / 60" says which move is on screen out of the file's moves. At the last move, **Play** starts again from the first. The keys do the same: Left and Right go back and forward one move, Home to the first move and End to the last (not while the flag dialog is open).
- **Replay speed: Slow**, **Normal** or **Fast** is in Tools in place of the AI speed. Each click goes to the next one.
- **Show everything** is a switch in the bar, off to start with. Off, a replay shows at each move what you saw while you played it: not the AI's hand, the decks' order or face-down Life, and no window for the AI's moves. On, it shows what Show everything shows in play, and the AI's searches in the window as well.
- **The window** in a replay is for looking: it shows what was there at that move, and the cards the effect offered are outlined as they were in play, the others faded. Nothing in it can be picked, and a click on a card opens the reader. It lies over the mats below the replay bar, so the bar never covers its cards.
- **Close** goes back to Past games.

A game played under older rules may not replay all the way. The replay then stops at the last move that plays as saved, and the bar says "From move N this game was played under older rules." Words that were changed on purpose since the game was saved don't stop a replay: it shows today's words instead.

**Play from here** starts a new game from the move on screen, in a new file, with the moves so far, your flags so far and the log so far. The new game continues as any game does. Where the game is over, the bar says "The game is over here. Step back to play on." instead.

**Flag this moment** works in a replay as it does in play, but it makes a copy: a new game file cut at the move on screen, with the flag in it. The replay says "Flag saved in a new game file: <file name>". The file you are replaying isn't touched. A flag copy is kept to hold the moment, so **Continue** never offers it.

A copy says where it came from, in its Past games row and in its file (`copied_from`): "Flag copy of <file> at move <k>" or "Played on from <file> at move <k>". A new file's name is its start time, and while another file has that name the time goes up by one second.

If a game can't be replayed, Past games says "This game can't be replayed: <reason>."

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

These flags make a picture and exit. They play a test game, rocks against buggy_user unless you say otherwise, and they don't touch your saved games. A picture never writes: no unsaved work, no deck, no saved game, in any folder but the one the pictures go to (`tests/shots.rs` runs the modes and compares the folder before and after).

- `--screenshot <file.png>` saves a 1280×800 picture.
- `--size WxH`, such as `--size 1280x1000`, makes the window that size instead. It is at least 1280×800.
- `--moves N` plays N moves first. `--seed N` picks the game.
- `--show-all` turns Show everything on.
- `--tools` opens Tools.
- `--log` shows the Log (it is always open).
- `--detail <card id>` opens the large view of that card.
- `--select <card id>` selects one of your cards, on the table or in your hand, so its moves fill the panel.
- `--put-back [N]` plays on, after `--moves`, until you put N cards or more back in order (1 when N is left out).
- `--effect-step` plays on, after `--moves`, until an effect asks you to choose cards.
- `--activate` plays on, after `--moves`, until a card on your mat can be activated, and selects it.
- `--trigger` plays on, after `--moves`, until you are asked whether to use a Life card's [Trigger]. With the default decks and seed the game ends before any [Trigger] question; `--mine buggy_user --bots rocks --seed 2` reaches one.
- `--tray [N]` plays on, after `--moves`, until you decide and an effect shows you N cards or more (1 when N is left out).
- `--bot-effect` plays on, after `--moves`, until the bot decides while its effect resolves.
- `--hand N` plays on, after `--moves`, until your hand holds N cards or more. The play-on flags can be combined: the shot waits until all of them hold.
- `--bot-hand N` plays on, after `--moves`, until the bot's hand holds N cards or more.
- `--many-picks` plays on, after `--moves`, until an effect step of yours picks several cards, then selects as many as it takes.
- `--attack mine` or `--attack bot` plays on, after `--moves`, until that side has declared an attack.
- `--don N` plays on, after `--moves`, until your Cost area holds N DON!! or more, and your Leader and one of your Characters carry DON!!.
- `--drag`, with `--put-back`, drags the first put-back card past the middle of the second and holds it there.
- `--trash` opens the trash look on your trash; `--trash bot` on the bot's.
- `--trash-cards N` plays on, after `--moves`, until the trash `--trash` opens (yours without it) holds N cards or more.
- `--scroll-trash`, with `--trash`, scrolls the trash look to its end.
- `--hide` tucks the pop-up window into its bar, for a shot at a search, put-back, trash pick or [Trigger] (for example with `--tray 4`).
- `--position <name>` shoots a table built for choosing DON!! (`pay`, `pay-left`, `opponent`, `opponent-chosen`, `dons`, `held`, `badge`), in place of a played game. Wave 2's cards can't start a real game yet, so this is how they are seen on the board. It needs a build with the feature: `cargo build --release -p optcg_app --features positions`.
- `--cost-don N` plays on, after `--moves`, until a Cost area, yours or the bot's, holds N DON!! or more with some rested, and a Leader and a Character carry DON!!.
- `--mine <deck>` and `--bots <deck>` pick the two decks, by name in `decks/mine/` or `decks/`; one of yours wins when both folders have the name. `--random-mine` and `--random-bots` take Random in their place, with `--seed` as the game's seed.
- `--start-screen` shoots the start page instead. `--vs-ai` shoots Play vs AI, with the picks of `--mine`, `--bots`, `--random-mine` and `--random-bots` made, and `--open-dropdown mine|bot` opens that side's list. `--past-games` shoots Past games.
- `--deck-builder <name>` shoots the deck builder instead of a game, on a deck of yours or a training deck (opened as a copy), on `new`, or on the list of decks with `decks`. With it: `--deck-list <file>` pastes that deck list into the deck, `--deck-paste <file>` pastes a second list over it (which asks before it replaces the deck), `--deck-search <text>` types in the search box, `--deck-leader <card number>` changes the Leader, `--deck-show-banned` shows the banned cards, `--deck-hover` shows the − and + on the deck's cards, `--deck-panel <button>` opens that filter button's panel (`color`, `type`, `cost`, `counter`, `keyword`, `archetype`, `set`, `power` or `more`) and `--deck-ask delete|leave` asks that question. `--size` works too.
- `--replay <file>` opens that saved game's replay instead of playing a game, and `--at N`, with it, goes to move N (the first move without it). `--show-all`, `--tools`, `--log`, `--hide` and `--size` work as they do in play. The file is only read. Without `--hide`, a replay at a search shows its window.

```sh
./play.sh --screenshot /tmp/board.png --moves 12 --show-all
./play.sh --screenshot /tmp/replay.png --replay playtests/<file>.json --at 20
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

The replay test is the `optcg_conform` binary. It replays each game on the card set the run names with `--set`, else the set the game's file names, else the current set, and writes a report to `<out>.md` and `<out>.json`. The older recordings and Zach's saved games name no set, so the commands below say `--set 1.44a`. It exits 0 when every game is clean, 1 when a game has a difference no entry explains, and 2 when it can't run.

To replay the 1,000 sim games recorded on 1.45a (2026-11-14):

```sh
cargo run --release -p optcg_conform -- --games 'recordings/*.json.gz' --diffs docs/known_differences.json --set 1.44a --out reports/conform-rec --threads 8
```

To replay the 500 sim games recorded on 1.45b (2026-11-23), with the bridge that lists an AI seat's put-back order:

```sh
cargo run --release -p optcg_conform -- --games 'recordings-1.45b/*.json.gz' --diffs docs/known_differences.json --set 1.44a --out reports/conform-rec-1.45b --threads 8
```

The replay plays every recorded put-back pick. It turns on `Game::set_wait_for_finalize`, because the sim asks for Finalize even with one card left. The board and the bots leave that setting off.

To replay Zach's saved games:

```sh
cargo run --release -p optcg_conform -- --games '../runs/*/human_games/*.json' --diffs docs/known_differences.json --set 1.44a --out reports/conform-saved --threads 8
```

Quote the patterns, so that the shell doesn't expand them. The recordings take about 90 seconds on 8 threads. A game that "left the rules" stopped where the sim's player made a move the rules don't allow. An entry says so, so it counts as explained.

## Run the command-line tool

`optcg` finds `data/`, `decks/` and `engine/` in the folder it was built in. Pass `--root <folder>` to use another one. Every command reads the current card set unless `--set <name>` says another (see "Card sets and the tested list").

- `optcg bots` plays random-bot games and reports games per second. It exits 1 if a game hangs or panics.

  ```sh
  cargo run --release -p optcg -- bots --games 10000 --seed 1 --decks rocks,buggy_user
  ```

  Game `i` uses seed `seed + i`. Add `--save-dir <folder>` to save every game as `game-<seed>.json`.
- `optcg replay --file <file>` replays a game that `bots --save-dir` saved and prints its outcome.
- `optcg bench` measures steps, full copies and seat copies per second on mid-game positions. It writes `reports/bench-<stamp>.md`. Run it on a quiet machine, because other load changes the numbers.
- `optcg coverage --deck <file>` lists each card of a deck as playable or not, with what the card lacks (missing pieces, or `not tested against the sim yet`). It exits 1 and prints a `Refused:` line when the engine can't play the deck.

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

## Card sets and the tested list

Each sim version is a card set. `data/<set>/` holds its `cards.jsonl`, `rules.json` (the sim's deck rules and category names) and `source.json`. The old pair `data/cards_dump.jsonl` and `data/card_text.jsonl` is the set `1.44a`, and it is the only set with card text. A set is filed once and never rewritten: the same sim version with other cards becomes `<version>.2`, and a saved game finds its own set by the card-list hash it carries.

**Blocks.** A deck's legality is the sim's. It marks 28 cards with block 999: cards that stay legal in Standard after their block has rotated (P-999 is a test card and banned). The board shows that block as **X**, never as 999. The official list (en.onepiece-cardgame.com/news/blockicon-card.html, updated 2026-11-20) names 13 more always-allowed cards, which the sim leaves in their set's block: EB03-061, EB04-044, EB05-014, OP16-063, OP16-065, OP16-073, OP17-005, OP17-022, OP17-062, OP17-112, OP17-118, OP18-031, OP18-065. They are blocks 4 and 5, and Standard bans only block 1 today, so it makes no difference until block 4 rotates (its last legal day is March 31, 2029).

- `optcg sets` lists the sets and marks the current one: the newest set that has a tested list.
- `optcg sets add --version 1.46a --from <folder>` files a dump (`cards.jsonl` and `rules.json`) as a new set. It refuses a dump it can't load whole. The tested list of an earlier set of the same sim version carries over for the cards whose card line is the same. `scripts/update_cards.sh <version>` does the dump and this step in one go.
- `optcg sets compare [A B] [--mine <folder>]` prints the new and changed cards between two sets, with the effect pieces the engine lacks for them. Cards in `decks/mine/` come first.
- Every `optcg` command takes `--set <name>`, and `optcg-conform` does too. The default is the current set. `replay` and `playtest --file` default to the set the saved game was played with, and `playtest --check-cases` gives each case the set its file was saved with.

**The sim's older card format.** A card with `cardActions` instead of `actionV3s` (478 cards, 100 of them Standard) is translated into the newer format at load (`crates/cards/src/legacy.rs`), then read like any other card. A translation plays only when it equals the one pinned in `engine/cards/legacy-1.46b.json`, which a person has read against the card's words, and when the hash of the card's own `cardActions` (the `data` of the pin) is the pinned one too: the translator reads a setting and may drop it, so any changed setting refuses the card. A count other than 1 where the translation has no word for it is refused by name. A card whose settings the translator doesn't read, or whose translation isn't pinned, is refused (`legacy.<setting>`, `legacy.cardActions`). To pin a card: translate it (`cargo test -p optcg_cards --test legacy -- --ignored write_the_pin_file`, with `LEGACY_IDS` and `LEGACY_PIN_OUT`), read each step against the words, give every ability a newer twin where one exists (the test `every_pinned_ability_equals_its_newer_twin` holds the file to it), and test the card in its own words (`crates/core/tests/cards_legacy1.rs`). The replay of a recorded old effect is `crates/conform/src/old_format.rs`: the clicks of one effect are matched to the engine's questions by card and every offered set is compared, the tables are compared at the borders (before the price, after the span), and a boost or a trash order the sim keeps differently is excused only by D060 to D067.

**Cards that follow their printed text.** Where a card's data says more or less than its words, `engine/cards/by-text.jsonl` has one line for the card: the settings to change, the words each change stands for, and a hash of the card's data (`crates/cards/src/by_text.rs`, `definition_hash`: the non-default settings as sorted JSON, so a setting a newer sim writes with its default changes nothing). The sim's files are never changed. A card whose data hashes to something else is refused (`byText.dataChanged`), and a path that isn't there or a value that changes nothing is refused too (`byText.badPath`): a correction never adds, removes or moves an ability, step, target or button, because the recordings name them by number, except that a step may be put after the last step of an ability (`steps.+`), where no number moves. A line may also give a card the types or the attribute of its print (`card.cardCategories`, `card.strikeType`), which the card keeps the sim's own of in `CardDef::sim_card`. The card keeps the sim's own actions in `CardDef::sim_actions`; the button of a choice of targets is named from them, and the replay plays the sim's line beside ours (`CardDb::as_the_sim`). The entries are D068 (an option the words don't have), D069 (an effect the words don't allow) and D074 (the words allow more than the data does, which no recording can show, so each such card has a test in its own words, `crates/core/tests/cards_by_text2.rs`); the order of sources is in `docs/differences.md`. To add a card: write its line with a wrong hash, run `cargo test -p optcg_cards --test by_text`, which prints the right one, take the card out of `cards/held-back.txt`, and test it in its own words (`crates/core/tests/cards_by_text.rs`).

**Wave 7: twenty-two pieces, 131 cards (124 in Standard, one Leader).** `crates/cards/tests/wave7_freed.rs` holds the count. The conditions read counts and marks (`conditions_hold`, `can_use_step`); `Game::power` asks a passive for the setting before its condition and `Game::cost` asks the place first, so the circles of cost, power and cost (a hand cost that reads a power, a power that reads a cost) don't come round. A passive [Unblockable] is read at the Block Step (D077), a use of it counts only when it kept a ready [Blocker] out. [On Rest] is queued by `queue_on_rest` (an effect that rests a Character not rested already, a price, the attack), asked of the turn player in the order they choose when two wait together. `SelectOptionalReturnDon` has its own button kind. The opponent's Life trashed by `TrashOppLife` is open to both seats; `LoseBlocker` and `BuffPowerToOwnersEnd` are marks on the card (`lose_blocker`, `power_to_owners_end`). Held back: EB01-030 Loguetown and OP08-050 Namule (a hand card face down in the deck). Entries D077 (and the cards by their print in D068, D069 and D074).

**Wave 8a: seventeen pieces, 24 cards (22 in Standard; four Leaders, OP13-001, EB05-010, OP18-041 and ST07-001, the last held back).** `crates/cards/tests/wave8a_freed.rs` holds the list. `TargetCount` and `OverrideUITargetCount` are read as 16-bit numbers: the sim writes 999 for "any number" (ST16-002, OP06-014), which a byte couldn't hold, so those two were refused before. Of `targetOverrides` only the five fields ST32-001 needs are typed: a card passes one of a step's other descriptions or its target, and how many are taken and which cards are listed still follow the target; seven cards whose overrides hold more stay refused. "+X for each" counts the step before's picks, DON!! picks included (`ActiveEffect::prev_dons`). A Leader looks at each Character being K.O.'d, still on the field, for "your Character ... is K.O.'d" (`queue_ko_watchers`). Actions queued "at the end of this turn" wait in `Effects::end_of_turn` and are queued after the [End of Your Turn] effects, whatever became of their card and whether it was negated since. Effect damage (`DealDamage`) follows Zach's ruling of 2026-12-26 ("like the sim does", fix round 3): the Life card goes to the hand, the dealing effect ends, and its [Trigger] is a question that waits with the other effects by its number (`ButtonKind::TriggerOutOfOrder`, the sim's out-of-order question); used, the card is revealed and resolves in no area, then is trashed; refused, it stays in the hand. The damage keeps the step it came in. EB05-052 Gloriosa's "would take damage" is a replacement: an attack's damage waits in `Step::DamageWaits` (the sim's `Attack_WaitOnCounters`), an effect's as a move to save; refused, the damage is dealt (CR 8-1-3-4-1); used, the battle whose damage it was ends with no comparison, and nothing else ends. Held back: OP06-106, OP14-103, OP11-054 (hand cards face down), OP06-116 (data more than its print). OP06-014 Ratchet follows its print ({FILM} only, D068). OP13-066 Rayleigh plays as its data: Zach's answer (2026-12-26) "End of turn, active". Entries D087 to D089; fix round 1 adds D090 to D093, fix round 2 retires D091 (ruling 14: an auto effect's price is judged when it is activated), and fix round 3 retires D090 (effect damage's [Trigger] as the sim plays it). Notes, no work: EB03-044's data shows no reveal of the [Onigashima Island] it adds (less than its words); EB05-010's [Activate: Main] offers only rested Characters (`RestedOnly`), which changes nothing; OP11-054 (held back) puts both cards at one end of the deck; the K.O. watcher reads its filter on the field on every path, where the sim reads it after the discard when the card's own replacement was declined (check 1.9); "at the end of this turn" is skipped outside its owner's turn (sim 2748).

**Names by the printed card.** The sim's data spells one printed name several ways ("Mr. 2 Bon Clay (Bentham)" and "Mr. 2 Bon Kurei (Bentham)" are one name in print), and the rules say one printed name is one name. `engine/cards/printed-names.tsv` holds the printed name of each card by id (made by `tools/printed_names.py` from `data/card_text_checks.jsonl`, `card_text_1.46b.jsonl` and `card_text.jsonl`, in that order), and `crates/cards/src/names.rs` puts every card's name, and every name an ability asks for (a Leader's, "other than [X]", "a Character named [X]", the attack lock, "if you have a [X]"), under it when a set loads: the engine compares and shows the printed name. A card with no printed name keeps the sim's, put under the printed name its spelling stands for where it has one. A spelling that stands for two printed names stays as it is. `engine/cards/split-names.txt` lists every printed name the sim spells more than one way in the three sets, and a test holds it, so that a new set can't bring one unseen (D073). A game saved before this reads as it did: the replay reads the lines of both by their printed names.

`check_deck` refuses a card for either of two reasons:

- Its effect data uses a setting (a piece) the engine doesn't run yet. The refusal names the settings.
- It has effect data, and its id isn't on its set's tested list, `engine/cards/tested-<set>.txt` (`not tested against the sim yet`). A card with no effect data has no rule of its own to test, so it needs no entry.

A card earns its place from recorded sim games, and the rules for what counts are strict, so that a card on the list has really been seen to work.

- **A card is used** in a game when it was played, activated, countered with, or one of its effects started. A passive counts when it was in force at a compared decision, and a hand passive counts while the card is in a hand.
- **An ability counts** in a game only when a step after its price acted. The price is the leading steps that are marked required, that can't act (an Event trashes itself first), that look into the trash for cards the next step must take, or that only give up a card of one's own with more after it ("return this Character to your hand: ..."). An ability that is all price counts when its last step that can act did. A replacement ("instead") counts when it really replaced a move, so whoever looks at the price and says no has used nothing. A step acts when an effect that is not a price or a clean-up did something: it changed a card, a zone, a count, a power, a cost or a keyword, or it looked at at least one card. Resting or returning DON!!, trashing or resting the card itself as the price, emptying the look list, handing the next steps to the other player, putting the cards looked at back in order, choosing between buttons, and a look through an empty place never count. They are listed with a reason each as `NEVER_ACTS` in `crates/core/src/effects/order.rs`. A removal that a replacement effect kept has not acted, and one that was declined acts when it happens. An ability whose effect is its timing, a replacement with nothing else in it, counts when it replaced a move. An ability that starts and finds nothing to act on, or whose player chooses no card, does not count. An ability with no effect and no timing asks for nothing.
- **The bar** is 10 clean games for the card, 3 for each ability, and each step that has an effect acting in at least 1 clean game, so every branch of a choice is seen. The `.tested.md` names the step that is still missing and what it does.
- **A clean game** has no unexplained difference in its whole replay (a game an entry says left the rules counts as far as it was compared). Only moves the replay really played count, never the ones it tried on a copy. A use in a game's last compared move counts only when the table after it was compared, so a use in the very last move of a game counts for nothing.
- **A game counts only for its own sim.** That is the set its file names, or, for an older file with no set, the version in its `source` label (`sim-1.45b-recorder` is 1.45b). The list file must be named for the set the run replays on (`tested-<set>.txt`). A game from another sim is still replayed and checked, but it counts for no card. The same game written with other spacing, or as `.json` and `.json.gz`, is one game.
- **A game of its own deck lists** must have lists that match the cards on its first table, or the replay refuses it.
- **A card used in a game that failed** is not added in that run, whatever its other games say. Used means played, activated, countered with, or its effect resolving, up to and including the decision that failed, in the recording or in the engine's own moves, and every card the failure's text names. The same holds when the engine panicked.
- **A game whose set and `source` label name different sim versions** counts for no card, and the `.tested.md` says so.

`optcg-conform --tested-out engine/cards/tested-<set>.txt` adds the cards that cleared the bar to the list and writes `<out>.tested.md` with who is still short and why. It never removes a card. A listed card in a game that fails is printed, and the run exits 1. The replay itself needs only the pieces, not a place on the list, because that is how a card gets there.

`engine/docs/retired_recordings.json` lists recordings that the sim's own changes made unreplayable, as `[{"file": "recordings/17.json.gz", "reason": "..."}]`. The replay skips them and counts them in its report.

### Record games for a card set

`optcg pieces --set <name> [--format Standard]` ranks the pieces the engine lacks: the pieces of cards in `decks/mine/` first, then the pieces that free the most cards on their own, with the number of blocked cards that work after each one. `Standard` is the sim's Western format.

`optcg playlist --set <name> (--cards IDS | --deck FILE --deck FILE) --games N --seed K --out FILE` plans games. `--cards` takes ids separated by commas, or `@FILE` for a tested list such as `@engine/cards/tested-1.46a.txt`. Each deck takes the asked cards furthest from the bar (4 copies each, at most 12 different ones) and a Leader of their color that meets their Leader conditions: any Leader with every piece, the tested ones first. A card whose effect takes cards by name, type or kind brings enough of them to act (at least 8 cards that match, 4 copies each, such as the Edward Weevil cards for OP08-051 Buckin), and one that takes the opponent's cards brings them to the other deck of the pair, where its colors allow. The rest is cards of that color that already work, up to 50. Decks follow Unlimited, so a card is never banned. A card the engine lacks a piece for is left out and named. The same seed gives the same playlist.

```sh
cd python && uv run python ../engine/tools/record_sim_games.py --playlist engine/plans/p.json --sim 1.46a
cargo run --release -p optcg_conform -- --games 'recordings-1.46a/*.json.gz' --diffs docs/known_differences.json --set 1.46a --tested-out cards/tested-1.46a.txt --out reports/tested-1.46a --threads 8
```

The recorder plays the playlist with random bots on the sim copy of the playlist's set, refuses a playlist whose set did not come from the `--sim` version, writes to `engine/recordings-<set>/`, and stores each game's deck lists (`deck_texts`) and set (`set`) in its file, so the replay needs no deck files.

`optcg_core::import::import_table`, and the `import_start` and `import_table` functions in `optcg_simfmt` that call it, build a game from a table without calling `check_deck`. The replay test checks the decks itself. E3's `from_sim_table` must call `check_deck` before the engine plays from a sim table.

## Seed seat copies from their own stream

`Game::seat_copy(seat, seed)` re-deals every card that `seat` can't see, using `seed`. Take that seed from a random stream that has nothing to do with the game's seed. Never use `Game::rng()`, and never derive the seed from the game's seed. A copy seeded from the game's own randomness can deal the real hidden cards again. The bench, for example, keeps its own stream for copy seeds.

## The `testing` feature

Some code exists only for tests, because it skips a check that production code must never skip:

- `optcg_cards::testing`, whose `test_db` cards count as tested.
- `optcg_core::testing`, whose `Scenario` builder places any card. `optcg_play`'s `Session::around` wraps such a game in a session; the app's layout tests use both to lay out positions random games don't reach, such as ten DON!! in a Cost area, eight Life or a 50-card trash.
- `optcg_core::setup::new_game_unchecked`, which starts a game without `check_deck`.
- `optcg_conform::replay::ReplayOptions::panic_at_decision`, which makes a replay panic on purpose.
- `optcg_conform::Follow::recorded`, which shows the decisions a follow holds.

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
