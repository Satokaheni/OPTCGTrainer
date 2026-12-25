# Test board redesign

**Status:** approved by Zach on 2026-12-05 ("Approve it"). Written the same day from a conversation with Zach.

**What it changes:** the look and layout of the test board, `optcg_app` (`engine/crates/app`), and what it needs from `optcg_play` (`engine/crates/play`). The board is where Zach plays the random bot on the Rust engine to check the rules, and flags moments that look wrong.

## Why

Zach plays online on a One Piece Card Game site whose board they like the look of: a dark table that fills the window, mats tinted per player, a pop-up for searches, replays of every game, and an **Activate** button on cards. They want our test board to borrow that design. The site's name stays out of everything under `engine/`, which will be a public repo. We borrow ideas of layout and look, never the site's images, logos, fonts or code.

The board is separate from the AI. The Python module the training uses depends on `optcg_core`, `optcg_cards`, `optcg_simfmt` and `optcg_conform` only, never on `optcg_play` or `optcg_app`. Zach asked about this directly: changing the board's log or layout can't change what the AI sees.

## What Zach decided

### 1. The table

- **The site's layout, all of it.** The table fills the window on a dark navy background. The bot's mat is on top, tinted red; Zach's mat is below, tinted blue. The mats sit in the middle of the window's width, leaving a margin on each side. Each mat is laid out as on the site (read from screenshots of it, which are kept outside the repo, in this session's scratchpad folder `board-ref/`):
  - **Zach's mat:** Life as a column on the left; the Characters along the top; below them the Leader in the middle, with the Stage and then the deck to its right; along the bottom, the DON!! deck at the left, the Cost area across the middle and the trash at the right.
  - **The bot's mat:** Zach's layout turned half a turn, as today: its Life on the right, its Stage and deck to the left of its Leader, its Characters along the bottom of its mat (nearest Zach), and its DON!! deck, Cost area and trash along the top.
  - **The hands sit in the margins, not on the mats:** Zach's hand fans out in the left margin, level with the bottom of their mat; the bot's hand sits in the right margin, level with the top of its mat, with any of its cards that Zach knows shown there. The player labels sit in the left margin beside each mat. **End turn** sits in the bottom right margin. The turn shows at the top.
- **Test tools go in a side menu.** Show everything, Play my only-choice moves, Bot speed, the Log's Simple/Full switch, Flag this moment, Concede and New game all move into one menu that slides out from the edge of the window. Nothing of them stays on the table.
- **The Log opens from a button and shrinks the table.** Zach was clear: open panels never cover the table. With the Log open, the table gets narrower and its cards smaller. Closing the Log gives the room back.
- **Reading a card works like the site.** Clicking a card with no moves opens it large over the table, with its text and details, and a click anywhere or Esc closes it. A card with moves opens its menu as now, and the menu gets a **Read card** item that opens the same large view. This view may cover the table, because it is a quick look and Zach said people read the card on its own. It replaces today's Card section column.
- **The prompt becomes a banner.** The current step's words ("Cross Guild's effect, step 3 of 4: add up to 1 …", "Your turn · Main phase") sit in a short banner over the middle of the table, with the buttons that name no card. *(My call: Zach saw this on the site and didn't object; the banner holds what today's prompt lines and buttons hold.)*
- **Looking through a trash opens in the pop-up, look only.** Clicking a trash shows its cards in the same window as the pop-up below, with **Close**. *(My call, from Zach's reasoning about reading a card: while you look through a trash you aren't looking at the table, so it may cover it. It replaces R53.)*
- **Show everything's hidden lists get a panel that shrinks the table, like the Log.** The deck orders and face-down Life piles are read alongside the game, so they never cover it. *(My call. It replaces where R15 put them.)*

### 2. The pop-up window

- **Four moments open it:** searching Zach's deck (looking at cards and taking some), putting the rest back in order, a Life card's [Trigger], and picking a card from a trash.
- **Other reveals stay small, in the banner.** An effect that only shows Zach a card, such as Rocks's "[When Attacking] reveal 1 card from the top of your deck" with its **Confirm the reveal** button, shows the card as a small picture in the banner with its button. Zach chose this so attacks aren't interrupted by a window.
- **What it shows:** a title naming the effect and what is looked at, with a small picture of the source card; a line saying where cards go, such as "Deck → Hand up to 1 · The rest → Bottom of deck"; the steps ("1 Choose → 2 Order the rest") with the current one lit; and the cards, large.
- **Taking cards is select then confirm.** A click selects a card and a second click unselects it. A card that can be taken has a green outline, a selected one is filled, and one that can't be taken is faded as ruling R54 has it now. **Take to hand · n/m** confirms and **None** takes nothing. The button's verb follows the effect: Take to hand, Play, Trash, and so on. *(My call.)*
- **Step 2 is in the same window.** After the pick, the cards left over stay in the window and Zach drags them into order, then presses **Put back**. The window says which end goes to the bottom first, as today's put-back does.
- **[Trigger]:** the Life card shows alone with **Use [Trigger]** and **Don't use**.
- **Trash picks:** the trash's cards show, and the ones that can't be picked are faded.
- **Hide.** A **Hide** button tucks the window into a bar at the bottom of the table, so Zach can look at their hand and the table before choosing. Clicking the bar brings the window back. The game waits while it is hidden.
- **The bot's searches never open it.** As today, Zach sees only the card the bot is resolving and the log (rulings R31 and R52 keep holding for what is hidden).

### 3. Replays

- **Games played on the board, and only those.** Every game is already saved move by move in `engine/playtests/`, which is how Continue works.
- **They open from the start screen.** A **Past games** list shows games newest first, finished or not, each with its two decks, its date, how it ended (who won, conceded, unfinished) and a **Replay** button. *(The row's contents are my call.)*
- **A replay shows the full table**, as in play: both mats with Life, DON!!, deck and trash, Zach's hand, the bot's hand, and the Log up to that move. Zach asked for this specifically. Nothing on the table makes a move.
- **The replay bar** takes the place of End turn: play/pause (steps on by itself), first, previous, next, last, a slider to jump to any move, a move counter ("112 / 279"), and **Close**.
- **Show everything is a switch on the bar.** Zach wants it configurable. *(My call: it starts off, showing what Zach saw during the game; on, it shows the bot's hand, the decks and each search's cards.)*
- **Play from here** starts a new game from the move on screen against the bot, with the same shuffles. The old game's file is never changed. *(My call: the new game is saved as its own file and shows in Past games.)*
- **The pop-up shows in replays too, look only.** At Zach's searches, put-backs, [Trigger]s and trash picks, the pop-up shows what they saw, with no buttons that act, and play/pause doesn't stop for it. With Show everything on, the bot's searches show in it as well. `optcg_play` gets a call that gives out the bot's search cards only when Show everything is on. *(My call: "as in play" and "each search's cards" ask for this.)*
- **Flagging works in a replay.** Flag this moment saves a new game file holding the game up to that move, with the flag and its note, so "Turn a flagged moment into a test" works on it unchanged. The old file is never changed. *(My call: flags are what the board is for, and a replay is where a problem is often spotted.)*
- **Games that old rules no longer replay.** A rules fix can make an old game's moves stop fitting, or quietly mean different moves. A replay checks the log it rebuilds against the log saved in the file, move by move. At the first move where they differ, or where a move no longer fits, the replay stops there with a note: "From move N this game was played under older rules." Past games marks such a game "replays to move N". *(My call. The saved log is already in every file, so no new field is needed.)*

### 4. Buttons on cards

- **Activate only.** A card on the table whose [Activate: Main] ability Zach can use right now shows an **Activate** button on it. Clicking it does what the menu's Activate item does. Every other move stays in the card's menu, and the green outline stays. *(My call: Event cards in the hand don't get the button; they play from the menu.)*

### Order

Zach chose **the table first**, then the pop-up, then replays, then the Activate button. Each part is finished, tested and shown to Zach before the next starts.

## Goals

- The board reads and feels like the site's: dark, roomy, cards large, one clear place for each thing.
- Everything the board can do today, it can still do: every move, Show everything, Play my only-choice moves, Bot speed, Simple/Full log, flagging with a note, Concede, New game, Continue, playtest files and cases, the screenshot flags, the hidden-card rules.
- Searches, put-backs, [Trigger]s and trash picks are each one clear window.
- Any game played on the board can be watched again and played on from any move.

## Non-goals

- Replaying sim games, the AI's training games or the recorded games. Zach said "just any games played on it".
- Online play, a second human player, accounts, sounds or animations beyond small transitions.
- Changing the rules engine, the bot, or anything the Python module uses.

## Anti-goals (a failure even if it works)

- **The AI is touched.** No change to `optcg_core` behavior, `optcg_simfmt`, `optcg_conform` or `crates/py`. A new read-only call in `optcg_core` is allowed, as E2 added six. All three replay reports must stay line for line the same.
- **A hidden card leaks.** The board must never show the bot's hand, deck order or face-down Life unless Show everything is on, in play or in a replay.
- **Flagging gets harder.** Flag this moment moves into the side menu but must stay quick to reach, with its note dialog working as now.
- **Something covers the table that Zach didn't agree to.** Only the large card view and the pop-up may cover it. The Log and menus push or slide in beside it.
- **The site shows through.** No name, logo, image, font file or code from the site goes into the repo.

## Constraints

- **Window:** it must work at 1280×800, the smallest window today, and larger. The layout tests run at 1280×800.
- **Build:** `optcg_app` builds and tests with `--release` only, under `nice -n 10`. Never `cargo fmt`. No git commands at all.
- **Disk:** `engine/` stays under 10 GB.
- **Data:** nothing downloads from the internet, so system fonts only. Card pictures stay in `engine/card-art/` as now.
- **Files:** the board reads `engine/playtests/` and writes new game files there as it does today. It never changes an existing game file (a replay only reads). No one hand-edits `engine/playtests/`.
- **Words:** plain language on the board, as the README asks. Zach uses they/them.
- **Rulings:** the E2 ledger's rulings R1–R54 still hold unless this design replaces them. The ones this replaces must be listed and marked replaced: at least R15 (where Show everything's lists sit), R52 (where the prompt and choices sit), R53 (the trash viewer's place), and the mat-size rulings, R43 and R51.
- **Tests:** the headless app tests (`crates/app/tests`: ui_tree, layout, logic, start_screen, art) keep passing, rewritten where the layout moves. New behavior gets tests first.
- **README:** the "Play the test board" section is rewritten to match.

## Left to the builder

- Exact colors, sizes, spacing, corner radii and how strong the tints are, within "dark navy table, red-tinted bot mat, blue-tinted mat for Zach". Screenshots go to Zach at each part's end.
- How the side menu opens (an icon at the top left is the expected place).
- How replays rebuild a position (replaying the saved moves from the start is fine at these game lengths).
- How the flow line's words are built from the effect data that the step lines use today. When an effect's data can't say where the cards go, the line is left out.
- Transitions, the Hide bar's exact look, and how play/pause paces itself.
- How to split each part into tasks.
