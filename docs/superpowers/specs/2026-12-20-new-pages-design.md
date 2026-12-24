# New pages: start, Play vs AI, and the playing page

Written 2026-12-20 from Zach's words and their answers to four sketches, then checked by a reader who knew nothing of the talk. **Approved by Zach on 2026-12-20 ("Approve").**

## Why

Zach likes the deck builder and doesn't like the start page or the playing page. The start page is a settings form: small rows of decks, a seed, a seat, and almost half the window empty. The playing page should be clean and calm, close to a board Zach showed as a picture. The three pages should feel like one app, and like the start of a game.

## What Zach decided

**Start page**, a complete redesign: one page with three buttons.

1. **Deck Builder:** build a new deck or edit one.
2. **Play:** later, against other people. Not now.
3. **Play vs AI:** opens its own page.

**Play vs AI page**

- Two dropdowns, one for my deck and one for the AI's deck.
- Both at the same height, mirroring each other.
- Above each dropdown, the picture of that deck's Leader card.
- "Who goes first" is centered.

**Playing page**, similar to the picture with slight differences:

- The cards in my hand overlap a little.
- Each player's deck is directly above their trash.
- A clean look overall.
- The busy moment in the fourth sketch "feels right": a clicked card shows larger in the panel on the right with its moves, the targets it can attack are green and a click on one attacks, the question is always at the top of the panel, and the log gets shorter meanwhile.

**The deck builder** stays as it is.

## Not part of this

- Playing against other people. The button is there, grey, and says "Coming later".
- A clock, chat, profiles, sounds, animations beyond what exists.
- Any change to the rules engine, the bot, the cards or the deck builder's own page.
- Alternate card pictures. They come later, and the two Leader pictures on the Play vs AI page must be able to show them.

What would make this a failure: something Zach uses today can't be found any more, the cards get smaller than today, or the board tells something about the bot's hidden cards.

Only the layout idea comes from the other site. No name, logo, picture, font, text or code of it goes into ours.

## The pages

Points marked **(my call)** were not decided by Zach. They can strike or change any of them.

### 0. Splash page (Zach, 2026-12-20)

- The first thing the app shows: the island of scholars at dusk, its great library tree, a small town and a calm sea, as in the sketch Zach liked. Our own drawing.
- No name on it. The only words: "Click to continue", shown once loading is done. A click or any key goes on to the start page.
- While the app loads, the tree's windows light up one by one, so the tree is the loading bar. Loose pages drift slowly. Without motion settings it still works: everything lit, nothing moving.
- It fills the window at every size without stretching: a wider or taller window shows more sky or sea.

### 1. Start page

- The three buttons are large, equally big, side by side, in the middle of the window. Each has a simple drawing, its name and one short line.
- **Deck Builder** opens today's list of decks, with **New deck** and every deck to edit.
- **Play** is grey, can't be pressed and says "Coming later".
- **Play vs AI** opens page 2.
- Nothing else is on the page, except what must not be missed: a deck with unsaved work, as today **(my call)**. It is one line under the buttons.
- **Back** goes back one page: from Play vs AI and the deck builder to here, from Past games to Play vs AI, from a replay to Past games. Esc does the same on these pages. In a game, Esc never leaves the game: it only drops a selection or closes what is open.

### 2. Play vs AI

From top to bottom, all centered on the same middle line:

1. **Back**, top left.
2. Left "Your deck", right "AI deck", and between them "vs".
3. The Leader's card picture, large and whole, above each dropdown. A right click reads it large, as everywhere.
4. The two dropdowns, same size and height.
5. "Who goes first" as a line, under it **You**, **Coin flip**, **AI**, with Coin flip under the "vs". Coin flip is chosen at first.
6. **Start game.**
7. **Continue last game** and **Past games**, small.

**The dropdowns (my calls)**

- A closed dropdown shows the deck's name. Open, each row shows the Leader's small picture, the name, and why a deck can't be played. Such a deck is grey and can't be chosen. The list scrolls, works with the arrow keys and Enter, and Esc closes it.
- **Your deck** lists your decks and **Random**. The AI's training decks are not in it.
- **AI deck** lists only the decks the AI is trained on now, Rocks and Buggy, and **Random** between those two. Zach, 2026-12-20: not your own decks, and not Luffy or Robin, which the AI was never trained on (corrected the same day: the trained nets know only Rocks against Buggy; on the board today the opponent is still the simple bot). Nothing on screen says the AI plays these decks well. Changing the AI's decks, for example to test a tech card in a matchup, is future work: the AI would have to learn the new cards first.
- **Your copies of the AI's decks** (Zach, 2026-12-20): Rocks, Buggy, Luffy and Robin (the AI's four deck files, all four by Zach's choice) are put into your deck list once, as your own decks, to play, change or delete. A copy you delete doesn't come back. A copy never replaces a deck of yours: where the name is taken it gets a free name, as a copy in the deck builder does. The AI's own files are never written.
- The AI's decks get readable names on the screen (Rocks, Buggy, Luffy, Robin). Their files keep their names.
- **Random** picks one of the decks in its own list that can be played. With it, the picture is a card back with a "?". The game says which deck it was once it has started, as today.
- The page opens with the two decks of the newest saved game. When your deck of that name isn't there (an old game may have been played with a training deck), it is your first deck that can be played. Without a saved game: your first deck, and Rocks for the AI.
- With no deck of your own, the left side says so and has **Build a deck**.
- When a chosen deck is gone or can't be played any more, nothing takes its place. The side says why, and **Start game** is grey with the reason.

**Continue and Past games (my calls)**

- **Continue last game** shows only when there is an unfinished game. It names it: "Continue: Blackbeard vs Rocks".
- **Past games** opens a page of its own with today's list: date, decks, result, moves, flags, **Replay**.

### 3. The playing page

Three parts, side by side. The two mats have no strip between them any more.

| Part | What it holds |
|---|---|
| Left, narrow | The AI's name and deck beside its mat, yours beside yours, with "turn 7" on the side whose turn it is. At the bottom your hand |
| Middle | The two mats, the AI's above yours |
| Right | The AI's hand at the top, then the panel, **End turn**, and at the bottom **Tools** and **Concede** |

**The mats**

- Your mat: Characters nearest the middle. Then the row with the Leader in the center, the Stage and the Deck. Then the DON!! row with the DON!! deck, the cost area and the Trash. Life runs along the first two rows at the left.
- The Deck and the Trash are one column at the right edge, the Deck exactly above the Trash.
- The AI's mat is yours turned half a turn, as if it sat across the table **(my call)**. So on the screen its Trash is at the top left and its Deck directly under it.
- An empty place for a Character, the Stage or the Trash shows as a faint dashed outline with its name **(my call, as in the sketch)**. Where a card lies, there is no outline and no name.
- Everything the mats show today stays: counts, rested cards sideways, given DON!! tucked under their card with ×N, held DON!!, the symbols on cards, "just played".
- The strip's height goes to the mats, so the cards get bigger: about 83×114 points at 1280×800, 75×104 today (worked out from the code, to be confirmed in the prototype). They are never smaller than today in a window of normal shape, 4:3 or wider. In a nearly square window the panel gets narrower before the cards get smaller.

**The hands**

- Your hand overlaps a little and is fanned slightly. The card under the mouse comes to the front and stands straight **(my call)**.
- With many cards they overlap more. Every card still shows its cost and enough to click. Today's rule of at least 24 points per card stays, and two rows when that isn't enough.
- The AI's hand is at the top right. Its card backs are smaller than today **(my call, as in the sketch)**, with the number. A card you know lies face up, says "Known" and stays as large as today, with its power and counter.

**The panel**, always open. From the top:

1. **The question.** What is asked now and how many are left, with the buttons that belong to no card: Keep, Mulligan, Don't block, No counter, Done choosing, Next AI move. In a battle also the two powers. Under the words, small, the cards an effect only shows you, like a revealed card or the Life card whose [Trigger] is resolving. A warning like "Not saved" stands here too. It is always in the same place. At the end of the game it shows the result, **Play again** and **Back to start**.
2. **The card you clicked**, about 120×168 points, with its name, power and given DON!!, and its moves as buttons under it: Play, Activate, Give DON!! with − and +, and so on, in today's order. Under them what its symbols mean and why it can't do other things. This replaces today's moves spot. **Every** face-up card can be clicked like this, also the AI's, one without moves, and while the AI plays or in a replay **(my call)**. Then it shows the card and what there is to say about it. **Read card** and a right click show it over the whole window, as today. What doesn't fit scrolls inside this part. While an effect resolves and no card is clicked, its card is shown here.
3. **The log**, newest line at the bottom. It takes all the room that is left, and all of it when no card is clicked.

**Attacking**

- Click a card that can attack. Its possible targets turn green, and nothing else is green while it is selected. A click on a target attacks at once. There is no Attack button.
- A click on the card again, elsewhere, or Esc drops the selection. Nothing has happened then.
- For the engine an attack is two moves, the attacker and then its target. Both are sent by the one click on the target and saved together. An old game can have been left between the two: then the targets are green, the question says that the attack has been declared, and there is no way back.
- When a card can be chosen for a question, it works as today: click it, then its button in the panel. Single DON!! are taken by one click. Choosing several cards is select, then one button.

**Tools (my calls)**

- **Tools** opens in the panel in place of the log. Nothing on the table moves. The question stays visible.
- It holds what today's menu holds: Show everything, Play my only-choice moves, AI speed, Log simple or full, Flag this moment, and **Back to start**. New there: the game's seed, only to read.
- With Show everything on, the hidden cards are lists over the log.
- **Concede** asks twice, as today.

**Windows over the table**

- Searches, picks from a trash, put-backs, a [Trigger], and looking through a trash stay windows with today's content and today's select-then-confirm.
- They cover the mats and your hand, not the panel **(my call)**. So the question, the log and Tools stay in view.
- **Hide** stays. A hidden window is one button in the panel, **Show the window**.

**An Event that would do nothing (Zach, 2026-12-23)**

- When you are about to play an Event whose effect can't happen now, because the price before its colon can't be paid or its condition isn't met, a short warning comes first. It names what is missing and says the card would do nothing, for example "Rayleigh isn't on your field, so this does nothing. Play it anyway?". Zach: "You can add a warning that you cannot meet the cost but you can actually still play them in real games".
- You can still play it. Then it is paid, trashed, and nothing happens, as the rules allow.
- It is the same for every Event played for nothing, for example OP08-053, OP10-039 and OP01-089 under another Leader. The three Rayleigh Events (OP12-016, -017, -019) get it once they can be played: giving DON!! to Rayleigh isn't built yet.
- The warning stands in the question part with **Play it anyway** and **Don't play** **(my call, like Concede)**. **Don't play** changes nothing and nothing is saved. The warning is not a move of the game, so the AI and the training never see it.
- The words come from the card: what can't be paid, or which condition fails **(my call)**.

**Replays** use the same page. Today's replay bar sits flat above the mats and pushes them down a little. It never covers them.

## Where things of today go

| Today | New |
|---|---|
| Deck lists with Random | The two dropdowns |
| Seat, Player 1 or 2 | Gone. You are always the lower mat. Old games of either seat still open |
| Seed and New seed | Every game gets a new seed. It can be read in Tools, and `--seed` still works |
| Start, Decks, Continue, Past games | Start game, Deck Builder, Continue last game, Past games |
| The strip between the mats | The question in the panel |
| The moves spot | The clicked card in the panel |
| The Log button and side panel | The panel, always there |
| The Tools menu on the left | Tools in the panel |
| "Bot" on buttons and labels | "AI". Lines in the log that begin with "Bot:" stay, because saved games hold them |

## Look

- Same colors, type and buttons as the deck builder: dark navy, blue for you, red for the AI.
- Green: has a move or can be chosen. Pink: chosen. Cyan: the card a button under the mouse names. Gold is no longer needed, because the clicked card is in the panel. On the table it gets the cyan outline **(my call)**.
- Plain words, sentence case, no internal names.

## What must hold

- Works at 1280×800 and every larger window, with nothing covered, cut off or out of reach. At the smallest window about 230 points go to the left, 318 to the right, and the rest to the mats.
- Nothing on the screen depends on a hidden card while Show everything is off. The swap tests of 2026-12-20 pass on the new page too.
- Every option of every decision has exactly one place, and a click always sends what it shows. A click never lands on a decision that has changed. The guard against double clicks on DON!! stays.
- Saved games of today open, continue and replay as before. The rules engine isn't touched, so recordings aren't either.
- A redraw stays under 33 ms.
- Keyboard: what works today still works.

## How to build it

1. **Start page, Play vs AI, Past games.** Small and separate. Today's start page stays in the code until they are done.
2. **The playing page as a prototype in the real app:** real cards, pictures at 1280×800 and 1600×1000 of a quiet moment, a selected card, an attack, a choice of DON!!, a search window, ten cards in hand, five Characters that all hold DON!!, and the end of a game. **Zach looks at these before it is finished.**
3. **The playing page complete,** tests first, with real clicks through whole games, then a review by another model, then live.

Each part goes live on its own, after today's update and not mixed with it.

## Left to the builder

Exact sizes and spacing, the simple drawings on the three buttons, how far the hand is fanned, how the open list of a dropdown is drawn, and how the code is split. The old rulings about the board (R21, R39, R43, R55 to R74) hold where this page doesn't say otherwise. The plan lists the ones it replaces.
