# Our own game engine (Rust) and play app (Bevy)

Design agreed with Zach on 2026-11-13. It sits beside the existing pipeline (milestones in `docs/roadmap.md`) and doesn't replace anything until the switch-over test in milestone E4 passes.

## Why

Today the AI trains and plays inside a patched copy of OPTCGSim. That works, but the sim decides what's possible:

- **No rewind.** The sim can't save a game mid-turn and go back. That blocks "replay from your mistakes" (roadmap milestone 3) and real look-ahead for the AI.
- **Solo play takes tricks.** To play the AI in the sim window, the bridge has to hide the AI's whole deck and hand (`HiddenView`) and gate the mouse (`InputHook`).
- **Little control.** Every rule fix is a patch to a Unity app, and the sim keeps offering moves that don't work. Examples: an Attack with no target, Buggy's leader ability with too few DON!!, Alvida's play prompt where only pass works. The bridge has grown checks for each one.

Zach's reasons, in his words: "we can have replay ability and teaching abilities within the game itself and we can have easier solo play ability without having to hide the entire deck just so the agent can play it and we have more control over things too".

There is no rush. Zach keeps using the sim for play and training while this is built.

**Success:** Zach plays the new engine against a simple bot and trusts it. Then his current AIs play on it and win at the same rates as in the sim. Only then does training move over, and the teaching features get built on top.

## Goals

1. **A rules engine in Rust** in a new `engine/` folder that follows the official rules.
2. **Cards come from data, not code.**
   - The engine reads each card's effects from the sim's effect data (`data/cards_dump.jsonl`) and does what each setting does in the sim, unless the official rules say otherwise.
   - Each card is checked against its official text (`data/card_text.jsonl`).
   - Where the sim's data is wrong for a card, that card gets a hand-written fix.
3. **Every card eventually**, added over time. The first milestone covers the 30 cards in `decks/rocks.txt` and `decks/buggy_user.txt`.
4. **Proven to play like the sim.** The proof is replaying Zach's saved games plus new games recorded from the sim. The engine must offer the same options and reach the same table at every decision, except for written-down differences.
5. **A standalone play app built with Bevy:**
   - play against a simple bot (Zach's test), and later against the AI
   - replays with a show-everything toggle
   - teaching: the AI's view of your spot, a judge after a loss, step back and retry, and the game explaining itself
6. **Copy and rewind, built for look-ahead.** Look-ahead is now a main reason for the engine. Zach chose it as Rocks's next fix: "Need to do look ahead because it also has to account for how much don i have up that I can attach to my attackers". The problem it fixes: Rocks spends its counters at 4–5 life and has about 2,000 left when 4,000–11,000 are needed. The engine must provide:
   - **A cheap copy of a whole game**, thousands per decision, each played forward without touching the original.
   - **A copy as one seat sees it.** Rocks's look-ahead must never use Zach's real hand, deck order or face-down life. The copy redraws every card that seat can't know at random from what it could know: the deck list minus the cards it has seen. Hand size, deck size and life count stay the same, and so does anything the seat does know (a card revealed from hand, the top cards it rearranged itself). Rocks's own deck order and own face-down life are hidden from it too.
   - **Seeded copies**, so a look-ahead run can be repeated exactly.
   - **A speed figure:** copies per second and steps per second, so look-ahead can be sized.

   The same copy also serves step back and retry.
7. **Plugs into training.** First it speaks the same bridge connection the sim speaks, so either backend can run. Later it gets Python bindings.

## Not in this project

- **The look-ahead method and the training changes.** Those stay in Zach's main chat. It may start with Rocks's counter and block decisions only. This engine provides what look-ahead needs (goal 6) and the Python link to reach it.
- **Online play**, accounts, anything over the network.
- **Card art in anything shared or shipped**, and any copy of OPTCGSim's screen layout. Zach's own board shows the card pictures from his sim install (decision 16).
- **A deck builder.** Decks stay `NxCARDID` text files.
- **Moving training off the sim** before the side-by-side check passes (E4).

## Must not happen (failures even if it "works")

- The engine plays a card it doesn't fully understand. A card with any unimplemented effect setting is refused when a deck is loaded, and the refusal names the missing settings. It is never played approximately.
- The AI sees Zach's hidden cards (hand, deck order, face-down life), in play or in training data.
- The existing pipeline, the sim copy or the runs (`rocks_v3`, `hunter_v1`, any other) break or change.
- A difference from the sim slips through the replay test without being written down.

## Constraints

- **Files:**
  - New code lives in `engine/`. The Python package changes only additively (a backend switch, added in E4).
  - Never write to `~/Downloads/1.44a_Mac`, `~/Downloads/1.45a_Mac` or `~/Library/Application Support/com.Batsu.OPTCGSim`.
  - No git: don't commit and don't ask about merging.
- **Running the sim:** run `pgrep -f OPTCGSim` before any sim use (recording games, side-by-side), because Zach may be playing or training.
- **Network:**
  - Rust libraries may be downloaded from crates.io without asking. This covers Bevy and its sub-libraries now and pyo3 later. List what was added afterward.
  - Reading the official Comprehensive Rules and the official Q&A from the public official site is allowed. Rulings from the Discord channel are looked up in a browser with Zach signed in.
  - Nothing else leaves the Mac. Card data and text are read from the local files.
  - The fetched rules documents are saved under `data/rules/` so they're read once.
- **Disk:**
  - Bevy's build folder is expected to be 3–6 GB. Clean build folders so `engine/` stays under 10 GB (my number).
  - Recorded sim games are stored gzipped, with a cap (see E1).
- **Speed:** measured, not assumed. Today's sim does about 3,000 games an hour on 4 workers.
- **Decompiled code:** the decompiled sim code in `~/Work/optcg-recon/decompiled/` is a reference for what each effect setting does. We write our own code from that behaviour (my call), not a line-by-line transcription.
- **Writing style:** docs and messages to Zach use plain language.

## Decisions Zach made

1. **Order:** after the engine matches the sim, Zach tests it himself before any AI touches it. Updated 2026-11-13, once look-ahead became Rocks's next fix: a short hands-on test first (a plain board against the simple bot), then look-ahead support, then the rest of the app.
2. **Teaching:** all four kinds:
   - the AI's view of his spot (what it would do, and how good it thinks each option is)
   - a judge after a loss
   - step back and retry from any decision
   - the game explaining itself (why a move isn't allowed, what an effect did)
3. **Solo play** means Zach against the AI. For his test before any AI, he plays against **a simple bot**.
4. **Replays** start by showing only what Zach saw. A toggle switches to showing everything: the AI's hand, deck order and face-down life.
5. **Cards:** all cards eventually, built over time while he keeps using the sim. We start with Rocks + Buggy to prove the rules.
6. **Card definitions:** read the sim's effect data and act on each setting the way the sim does. Check against the official text. Hand-write fixes for the cards the sim gets wrong.
7. **When the sim and the official rules disagree, the official rules win.** Every difference is written down, and the replay test excuses only those.
8. **Proof:** replay Zach's saved games and games recorded from the sim. The recorded games contain the sim's flawed moves (like using an ability without enough DON!!), so the test has to account for them. Known sim flaws are listed and excused, never copied.
9. **Current AIs:** keep the sim's way of describing the table and the options, so `rocks_v3` and `hunter_v1` work on the new engine without retraining.
10. **Training link:** the same bridge connection first, Python bindings later. Updated 2026-11-13: the Python link is needed as soon as look-ahead starts, because the network runs in Python and look-ahead scores many positions in batches.
11. **Look-ahead:** the method lives in his main chat. Since he chose it as Rocks's next fix, the engine's interface must support it from the first design (goal 6).
12. **App toolkit:** **Bevy**, chosen for its long-term support. egui and a local web page were offered and turned down.
13. **Downloads:** allowed from crates.io without asking.
14. **Switch-over:** training moves only after the replay test passes, Zach has signed off, and the same AIs win at the same rates on both engines.
15. **Where "the official rules" come from** (answered 2026-11-14):
    - **Official sources first.** Fetch from the public official site the Comprehensive Rules and the official Q&A rulings for each batch's cards. Nothing about Zach or his games is sent.
    - **The rulings Discord.** Zach pointed to a Discord channel with many rulings. It's used only where the official sources are silent.
    - **How we read it (my call).** There's no Discord tool here, and automated reading of a whole channel from a user account goes against Discord's rules. So rulings are looked up one card at a time in a browser where Zach is signed in, or Zach pastes or exports them.
    - **Ranking.** Each ruling used is cited (source, date) in `differences.md`. Official rules beat official Q&A, which beats Discord rulings, which beat the sim.
16. **Card pictures** (2026-11-14). Zach wants the board to show the card artwork, like the sim does: "copy the images from the sim folder or feel free to find them on the web". The pictures come from the sim folder, so nothing is downloaded. They're copied only into Zach's local `engine/card-art/`, never shipped or shared, and the board falls back to plain boxes without them.

## What we know going in

- **The sim's rules code** is `GameplayLogicScript.cs`, 34,242 decompiled lines. Its effect system is mapped in `~/Work/optcg-recon/notes/effects-engine.md`:
  - **Two effect formats.** The newer one ("V3") is a trigger plus steps, and each step has details, targets and an effect. The older one is a flat bag of per-card switches.
  - **Fixed order.** Several effect settings in one step run in a fixed order set by the sim's code, not the order they appear on the card.
  - **Effect queue.** A pending queue plus one active effect. Things queued during an effect wait until it finishes, including its "Then" part. "Instead" effects jump the queue.
- **Card data:**
  - 2,940 cards; 2,641 have effects. 2,162 use the newer format, and 479 use only the older one.
  - Across all cards, the effect data uses 820 different settings. 493 of them are used by 3 or fewer cards.
  - The 30 Rocks + Buggy cards are all newer-format and use 98 settings. Adding Luffy and Robin (62 cards) brings it to 147.
- **The 90 MB card file** is mostly default values. Without them it's about 2 MB.
- **Saved games:** 24 different games, 3,562 decisions. There are 36 files in `runs/*/human_games/`, but the `rocks_v1` and `rocks_v2` files are exact copies of `rocks_v3`'s 1000000–1000005.
  - Each decision stores the full table: both hands, deck order, face-down life, DON!!, power as shown.
  - It also stores the phase, every legal action, the pick and the sim's log lines.
  - All games were played on sim 1.45a. The recon notes and decompiled code are from 1.44a.
  - Games start at the mulligan.
  - **Holes in the records:**
    - The bridge plays the AI seat's single-option moves without sending them (`bridge/GameDriver.cs`), so the 301 recorded single-option decisions are all Zach's.
    - 23 of the 24 games skip step numbers (54 gaps). In each gap DON!! was attached or moved without a record, mostly when Zach attached several at once (`HumanRecorder.cs` drops those).
    - The sim's log lines still have them. For example, `[You] Attach 2 Don to Buggy [OP09-042] (2 Total)` followed by one `RZ1|…|Don|…` line per DON!! moved (Zach pointed this out).
  - **Three record versions:**
    - Games 1000000–05 lack `power_on_owners_turn` and the effect's `targets`.
    - From 1000012 on, hand cards carry `counter`.
  - **Option lists differ by seat:** the "don't re-offer a just-cancelled ability" filter and the silent single-option moves apply only to the AI seat.
  - **The log lines matter for hidden information:**
    - `reveals.py` (RevealTracker), and through it `infofilter.build_view`, reads each decision's log lines (the `RZ1` move records and the "[You]/[Opponent] … reveal" lines) to know which hidden cards became known.
    - `misplays.py`, `imitation.py` and `report.py` read them too.
  - Action kinds: `attack`, `attach`, `deploy`, `ability`, `end_turn`, `click` (a card in a prompt) and `button` (a named prompt button such as `StartingHand_Keep` or `FinalizeTopDeck`).
  - Card ids (uids) are positive for seat 0 and negative for seat 1.
- **The bridge** (`bridge/*.cs`) builds the action list and filters some sim flaws already: no attack without a target, no ability whose first required step can't run, no re-offering an ability just cancelled. The recorded options are the bridge's list, not the sim's raw one.
- **Rust** 1.99 (Homebrew) is installed. egui, serde and serde_json are already in the local cargo cache; Bevy is not.
- **The sim app** is 1.3 GB, almost all card images. Our app should be roughly 30–70 MB with all card data. That's an estimate.

## How it fits together

These are my calls unless marked otherwise. The builder may reshape the internals.

### Pieces

`engine/` is one Rust workspace with these parts:

| Part | What it does |
|---|---|
| **core** | The rules. Game state, phases, DON!!, attacks/blocks/counters, life and triggers, the effect queue, the effect interpreter, per-player views. No graphics, no network. |
| **cards** | Loads `cards_dump.jsonl` and `card_text.jsonl`. Keeps the coverage table: which settings each card uses and which are implemented. Holds the hand-written fixes. |
| **simfmt** | The translator. Turns engine states and moves into the sim's format (the same JSON the bridge sends) and back. This includes the sim's log lines (`RZ1` records and the reveal lines), because the Python side learns what is revealed from them. It reads all three record versions and applies each seat's own option rules. |
| **conform** | The replay test runner and its report. |
| **bots** | The simple bot: random legal moves from a seed. |
| **worker** | A program that connects to `BridgeServer` exactly like a sim worker does (built in E4). |
| **app** | The Bevy play app. |
| **py** | Python bindings (built in E3, for look-ahead). |

Training never loads Bevy. Only `app` depends on it.

### The core

- **The engine is a state machine that stops at every decision.** It answers what can be done now (each option with a short label), applies one choice, and reports what happened as a list of events. The events are things like "Kyo's effect: X was trashed instead of removed".
- **The game explains itself** from those events, plus a "why not" answer for moves that aren't allowed. This is built in from the start, not added later.
- **Copy and rewind.** A game state is a plain value that can be copied cheaply. The random number source lives inside the state, so a copy is a true fork.
- **Who knows what.**
  - **Tracked per seat:** for every face-down or hidden card, the engine records what each seat knows about it. Is its identity known (revealed from hand, seen in a search)? Is its position known (a card the seat put on top or bottom of its own deck, the order it rearranged)?
  - **Seat copies.** "Copy as seat S sees it" keeps everything S knows. It reshuffles the rest of the unknown cards (both players' hands, decks and face-down life) among the unknown slots, using a seed. The cards to deal come from both decklists minus every card S can account for.
  - **The test.** A seat copy's view for S must equal the real game's view for S. Nothing hidden may survive into the copy.
  - **Why this is in the first design:** it decides how hidden cards are stored, so it can't be added later.
- **Rough speed (my guess, measured in E1).** A table is a few kilobytes, so copying one should take microseconds. Stepping the rules should take a few microseconds per move. That's in the range of hundreds of thousands of steps per second per core. E1 reports the real copies-per-second and steps-per-second figures.
- **Saved games.** A game is its seed, both decks, the engine and card-data versions, and the list of choices. Replaying that list gives the same game, move for move.
- **Each seat gets a view** containing only what that seat may know. The rules are the same as today's `infofilter`: the board, both trashes, hand sizes, face-up life, decklists as counts, and revealed cards until they leave the hand.
  - The app shows Zach only his view, plus the toggle for finished games.
  - The simple bot gets only its own view.
- **Official rules win.** Every place the engine deliberately differs from the sim goes in `engine/docs/differences.md`. The checker reads a matching machine-readable list. Each entry says what the sim does, what the rules say, which cards it touches, and how the replay test excuses it.

### Cards

- **Interpreter.** The engine reads both effect formats. Each setting means what it means in the sim's code, run in the sim's fixed order.
- **Coverage.** A card is **playable** only when all three hold:
  - every setting it uses is implemented
  - it has been checked against its official text
  - its cases in the replay test pass
- **Unsupported cards are refused.** Loading a deck with an unplayable card is refused, and the refusal names the missing settings.
- **Card fixes** are short hand-written overrides for cards whose sim data is wrong. Each one is listed in `differences.md`.
- **Growing the pool.** Cards come in batches:
  1. Rocks + Buggy
  2. Luffy and Robin
  3. the 11 meta decks in `~/Work/optcg-recon/decks/eb05-meta`
  4. then by setting coverage, choosing whatever unlocks the most cards next

### Proving it matches (the replay test)

**Saved games.** For each of the 24 saved games:

1. **Load** the first recorded table into the engine: decks, deck order, hands, life.
2. **At each recorded decision, check:**
   - The engine's options, through the translator and with that seat's option rules, are the same set as the recorded options, matched by content rather than position.
   - After applying the recorded pick, the next recorded table matches.
   - The engine's log lines give RevealTracker the same known cards as the sim's lines did.
3. **Shuffles.** When the rules shuffle (a mulligan, any search that shuffles), the hidden order is taken from the record so the games stay in step. Shuffle *results* aren't compared. The engine's own shuffling gets its own tests.
4. **Gaps in the record** (unrecorded single-option moves and dropped DON!! attaches):
   - **First, the log lines.** The runner reads the missing moves from the log lines in the gap (the "Attach N Don to X" lines and their `RZ1` records), applies them, and compares the next recorded table. There are no recorded options for those moves, so options aren't compared.
   - **Only if the log doesn't say** does it search for the shortest run of legal moves that reaches the next recorded table. Searched moves count as "not compared".
   - A gap that neither the log nor a search can bridge is a failure.
5. **New recordings have no gaps.** The engine records every move, including each DON!! attach, in its own saved games.
   - For the new sim recordings, the bridge gets an option, off by default so training and play are unchanged, that also sends the AI seat's single-option moves and records each DON!! attach.
   - That option needs a sim test and a sim copy rebuild, done only after `pgrep -f OPTCGSim` shows the sim is free.

**Recorded sim games.**

- **What gets recorded:** about 1,000 Rocks-vs-Buggy games played by the current sim, saved in the same format with the full table:
  - about half random-move bots, to reach odd lines
  - about half the current AIs, to match real play
- **The recorder** is a new Python script in `engine/tools/`. It uses the existing `optcg_ai` server and bridge without changing them, and runs only after `pgrep -f OPTCGSim` shows the sim is free.
- **Storage:** gzipped, capped at 1 GB (my number). Today a game is about 2 MB as plain JSON.

**Sim flaws (Zach's point 8).**

- **The known-flaw list.** The sim sometimes offers or carries out moves the official rules don't allow, such as an ability without enough DON!!. Each such flaw goes on the known-flaw list.
- **Offered but not allowed:** the test excuses that option and counts it.
- **Picked, with no effect** (the table didn't change): the replay skips it.
- **Picked, and it changed the game** in a way the rules forbid: that game's replay stops there and is reported as "left the rules at decision N because of flaw X". It counts as excused, not failed.
- **A choice the sim allows but the bridge never lists.** Example: Mr. 3 OP09-056 and Cross Guild OP09-057 say "place the rest at the bottom of your deck in any order".
  - **In the sim:** a player can arrange those cards before pressing Finalize, and the order doesn't show in the combat log (per Zach).
  - **In the bridge:** it only lists Finalize, so today's AIs always keep the order as laid out.
  - **In the engine:** it offers the ordering, and Zach gets it in the app.
  - **For an AI seat,** the translator answers it the way the bridge does (keep the order as laid out) until the AIs can choose.
  - **In replays,** the order is read from the next recorded table (the deck list), and the case is counted as its own excuse kind: "the bridge doesn't list it".
- **Unexplained differences** are failures, and a new flaw can't be added to the list without being written up in `differences.md`.
- **Zach reviews the list.** New entries are provisional until he has seen them. The full list goes to him in E1's report and again at his E2 sign-off (my call).

**The report** lists for each game: decisions matched, differences excused (by kind), and failures with the first mismatch shown side by side.

### Plugging into training (E4)

- **Worker.** The engine's `worker` speaks the bridge's JSON-lines protocol (`python/optcg_ai/protocol.py`): hello, config, decision, act, game_end, quit.
- **Choosing the backend.** `workers.py` gets a backend choice: sim or engine. `train.py`, `selfplay.py`, `play.py` and `report.py` pass it through. The sim stays the default until the switch-over.
- **Same data as today.**
  - The worker sends the full table, the same as the sim's bridge does today.
  - Python's existing, tested `infofilter.build_view` remains what decides what the network sees.
  - Saved games keep the full table, because the judge and the replays need it.
- **Playing the AI in the app.** The app connects to `play.py`'s server as a worker with a human seat, as the sim does today. The AI answers through Python, and the app shows Zach only his own view.
- **Side-by-side check (Zach's point 14).** Fixed checkpoints (`rocks_v3@latest` vs `buggy_user@latest`, and vs `hunter_v1@150`) play 1,000 games on each engine. Win rates must agree within 2 standard errors (my bar). Game length and the misplay counts from `misplays.py` are reported too.
  - **If the bar fails,** the report counts how often each listed rule difference came up in those games.
    - A failure fully explained by deliberate rule fixes goes to Zach to decide.
    - An unexplained failure is an engine bug (my call).

### The Bevy app

- **Look.** Our own plain layout. Cards are drawn as boxes with name, cost, power, counter and attached DON!!, with the official text shown on hover or select. Since 2026-11-14 (decision 16) each box shows the card's picture, copied from Zach's sim install, with those numbers on top. The screen layout is still our own, not the sim's.
- **Bevy version.** The latest stable release at the start, pinned.
- **Starting a game:** choose your deck, the opponent's deck, your seat, and who goes first. The opponent is the simple bot in E2, or the AI from E4.
- **The board:** your view only. Legal moves are clickable, and a side panel shows the event log and "why not" answers.
- **Replays of finished games:** a timeline you can step through, and the show-everything toggle, which starts off.
- **Later teaching panels:**
  - step back and retry (E5)
  - the AI's view of your spot (E5)
  - the judge's notes (E6)
- **Test games against the simple bot** also get the show-everything toggle during the game (my call), since nothing is at stake and it helps check rules.

## Milestones

Order chosen by Zach on 2026-11-13: a short hands-on test first, then look-ahead, then the rest of the app.

| | Milestone | Done when |
|---|---|---|
| **E1** | **Faithful core, Rocks + Buggy** (the plan's first milestone). Core rules, the newer effect format, the 30 cards, knowledge tracking and seat copies, the translator, the replay test, the sim recorder with the bridge's gap-free recording option, the known-flaw list, the simple bot, a command-line runner. | All four of these hold:<br>• All 24 saved games and the ~1,000 recorded sim games replay with no unexplained differences.<br>• 10,000 bot-vs-bot games finish with no crash or hang.<br>• Seat copies pass the "nothing hidden survives" test.<br>• Copies-per-second and steps-per-second are measured and reported.<br>Any card outside Rocks + Buggy is refused with its missing settings named. |
| **E2** | **Zach's short test.** A plain Bevy board: Zach vs the simple bot, either deck and seat, clickable legal moves, the event log and "why not" answers, and the show-everything toggle in test games. Replays and teaching panels come later. | Zach plays it and signs off. Every rules bug he finds is fixed test-first and added to the replay test. |
| **E3** | **Look-ahead support.** Python bindings (pyo3) exposing a short list of calls (my call):<br>• make a game, or load a table in the sim's format along with what a seat knows<br>• legal moves, apply a move<br>• copy as a seat sees it, seeded, which is what look-ahead uses<br>• a full-table copy only under an explicit name (for the judge and tests), never as the default<br>• batch stepping<br>• results<br>Loading sim tables lets the main chat try look-ahead while training still runs on the sim, at least at counter and block decisions (my call). | The main chat can call these from Python. A seat copy built from a sim table passes the "nothing hidden survives" test. Speed is reported through Python too. |
| **E4** | **AI on the engine.** The bridge worker, the backend switch, playing the AI in the app, the side-by-side check. | The side-by-side check passes. Then training may switch (Zach decides when). |
| **E5** | **The rest of the app.**<br>• replays with the toggle<br>• step back and retry<br>• the AI's view of your spot | Zach can do all three:<br>• step through a finished game with the toggle<br>• pick any of its decisions and try another line from there against the AI. The deck order, life cards and draw order always stay the same as in the real game (Zach's rule), so it's a true "what if"<br>• see the AI's ranking of his options at any point |
| **E6** | **The judge** (roadmap milestone 4) on the engine's saved games. | Its own design. |
| **Ongoing** | More cards in the batches above (with recorded sim games for each batch's decks), and the older effect format. | Each batch: its cards are playable and their recorded games pass. |

## Left to the builder

- Rust data structures, crate names, file layout inside `engine/`, test layout.
- The exact JSON shape of the engine's own saved games (it must also export to the sim's saved-game format, so `report.py`, `imitation.py` and the judge can read it).
- Which libraries to use beyond Bevy, serde/serde_json and pyo3 (listed to Zach afterward).
- How the translator reproduces the sim's prompt order (`click` and `button` steps). The replay test is the judge of whether it's right.
- The board layout details in the app.

## My calls (for Zach to check)

- `engine/` as the folder, one Rust workspace, and only the app depends on Bevy.
- Card fixes and rule differences live in `engine/docs/differences.md` plus a machine-readable list.
- A card with any unimplemented setting is refused, never approximated.
- Shuffle results come from the record during replays; they aren't compared.
- About 1,000 recorded sim games, half random bots and half the current AIs, gzipped under a 1 GB cap.
- The bridge worker sends the full table like the sim does, and Python's `infofilter` stays the gate on what the AI sees.
- The side-by-side bar: 1,000 games per engine, win rates within 2 standard errors.
- `engine/` disk cap of 10 GB, including Bevy's build folder.
- The show-everything toggle also works during test games against the simple bot.
- We write our own code from the sim's behaviour rather than transcribing its decompiled code.
- **Sim 1.45a as the reference.**
  - 1.45a's `Assembly-CSharp.dll` gets decompiled (read only, with the local ILSpy) into `~/Work/optcg-recon/decompiled-1.45a/`, because the saved games were played on 1.45a.
  - Card data for batches after Rocks + Buggy is dumped from 1.45a.
- Replay gaps are filled from the log lines first (Zach's point). A search for the shortest legal run of moves is only the fallback, and searched moves are "not compared".
- A bridge option, off by default, makes new sim recordings gap-free.
- Choices the sim allows but the bridge never lists (ordering cards at the deck bottom): the engine offers them, an AI seat keeps the order as laid out like the bridge does, and replays read the order from the next recorded table.
- New known-flaw entries stay provisional until Zach reviews the list (E1 report, E2 sign-off). Zach agreed.
- A failed side-by-side that is fully explained by deliberate rule fixes goes to Zach; an unexplained one is an engine bug. Zach agreed.
- Python exposes the seat copy for look-ahead. The full-table copy is available only under an explicit name. Zach agreed: the AI shouldn't know his cards, "similar to how when alphazero played starcraft it didn't have full access to the map".
- Step back and retry keeps deck order, life cards and draw order the same as the real game. That's Zach's rule; there's no re-deal.
- Sim 1.45a is decompiled locally as the reference. Zach agreed.
