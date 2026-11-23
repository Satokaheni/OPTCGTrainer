# Milestone 2: play Buggy against the Rocks AI

Design agreed with Zach on 2026-11-07. It builds on milestone 1 (`2026-11-06-rocks-buggy-selfplay-design.md`); the order of later milestones is in `docs/roadmap.md`.

## Intent

Self-play has stalled. In run `rocks_v1`, both players stopped improving by update ~110, while Rocks wins 88-92% of self-play games against Buggy. The matchup data (TCG Match Making, EB05) expects about 45%. An investigation on 2026-11-07 (40 recorded games) found no bridge bug behind the gap:

- Buggy's leader ability works, and the AI uses it.
- Rocks races, finishing most games by turn 5-7, and answers Buggy's plays with Kyo (OP17-045).
- A third of the AI's leader-ability activations end in Cancel.

Zach knows Buggy's combos, so his games do three jobs:

1. **Test.** If he beats the Rocks AI as Buggy, the weak link is the AI's Buggy play. If he struggles too, Rocks may be genuinely strong in this sim. He conceded both of his logged Buggy games against human Rocks players on 2026-10-26.
2. **Teach Rocks.** The Rocks AI gets a real Buggy opponent to learn from, not only its own Buggy.
3. **Teach Buggy.** Each decision Zach makes, recorded with every option he had, becomes an example the Buggy AI learns to imitate. This is how it picks up combos that self-play hasn't found. His old logs can't do this: they don't record the options or passes.

It is also the first piece of the project's original goal: practicing against an AI that learns from playing him.

## What a session looks like

1. Zach starts a play session.
2. A window of the patched sim opens on a game: his Buggy list (`decks/buggy_user.txt`) against the Rocks meta list (`decks/rocks.txt`), driven by the latest Rocks AI.
3. He plays through the sim's normal interface. Rocks moves about once per second, so he can follow each play, attack and DON!! attach.
4. When the game ends, both AIs update from it (target: under a minute). He sees the result and his running record.
5. The next game starts against the updated Rocks AI, with first and second swapped.

The first batch is 6 games, 3 going first and 3 going second. If they don't take long, he plays more.

## Decided by Zach

- **Where he plays.** For this milestone, a patched sim window. A custom visualization, possibly built in Rust, belongs with the replay milestone and is not planned now.
- **Hidden information.** Rocks's hand and life are hidden from him, as in a real game.
- **What his games train.** Both: the Rocks AI learns from playing him, and the Buggy AI learns to imitate his decisions.
- **When the AIs update.** After every game.
- **Between sessions.** His games are learned first. Self-play then runs on top of that (for example overnight), so both AIs keep improving on their own with what they learned from him.
- **Opponent.** Always the latest Rocks AI.
- **AI pace.** About 1 second per AI move.
- **Decks.** His Buggy list against the Rocks meta list: the same two decks as self-play.
- **Mulligans.** He makes his own, even when it's wrong. The AI makes its own.
- **Going first.** Alternates every game.
- **After each game.** Result and running record. The record splits wins and losses by going first and going second.
- **Watchdog.** The training watchdog, clean checkpoints and the no-fix-no-restart rule from milestone 1 also cover the post-game updates.
- **How Rocks keeps learning from him.** Each of his games is a modest training step for Rocks. A "you" bot, trained only to copy his Buggy decisions, joins Rocks's practice opponents during self-play, so Rocks keeps facing his style. Rocks changes over sessions, not visibly from one game to the next.
- **After the first batch of 6 games.** Report to him before any overnight self-play: his record against the AI and how Buggy's self-play win rate moved. Then decide together whether to run overnight, change how strongly Buggy copies him, or play more.

## Success (all three, Zach's criteria)

1. **The Buggy AI improves.** After learning from his games, Buggy's self-play win rate against Rocks shows a clear upward trend from its current ~10%. The exact target (the matchup data's ~55%) gets revisited with his own results: if he also loses most games, Rocks may be genuinely strong in this sim, and the trainer's expected rate (0.453 for Rocks) gets revised with him.
2. **The Rocks AI is a real test.** After learning from him, he finds it hard to beat, so the games are real practice.
3. **It works end to end.** He can play full games with Rocks's hidden cards hidden, and every game trains both AIs. No crashes, no broken games, and no game the AI can't finish.

## Non-goals

- **Replay from mistakes** (roadmap milestone 3). This includes the custom (Rust) visualization.
- **The game review / judge**, including mulligan judging (roadmap milestone 4).
- **Decks other than these two.**
- **Zach playing Rocks against a Buggy AI.** My call; it was not asked for.
- **Online play, or anything that sends data off the Mac.**

## Anti-goals

- The Rocks AI must never see Zach's hand, deck order or face-down life. The information rules are the same as milestone 1, and this includes the data Rocks trains on.
- Nothing leaves the Mac. The patched copy keeps all senders disabled, including the two added in 1.45a.
- His few games must not be drowned out by thousands of self-play games.
- He shouldn't wait long between games.
- No git workflow: don't commit or ask about merging.

## Facts the builder needs

- **The sim.** OPTCGSim 1.45a, as a patched copy built by `scripts/make_sim_copy.sh` (see `README.md` and `bridge/`). Solo mode ("Solo v Self") is hot-seat: one engine plays both sides and flips `gsv_CurrentGame.iPlayerAction` to whoever must act. Recon (`~/Work/optcg-recon/notes/engine-architecture.md`) expected exactly this setup to work: one human, with the bridge answering whenever the AI's seat must act. It has not been tried yet.
- **Rendering.** In solo mode, face-up/face-down rendering and some checks are index-based (centered on `Lps_Players[0]`). How each side's hand and life render with a human on one seat is untested.
- **The action enumerator.** The bridge builds legal actions for the main phase by clicking each of the actor's cards, reading the buttons, then cancelling (`bridge/ActionEnumerator.cs`). This runs inside one frame. On Zach's seat it must not disturb a selection he is in the middle of.
- **Imitation needs his decisions in the bridge's action format.** The format is `deploy`, `ability`, `attack` + target `click`, `attach`, `end_turn`, effect `click`s and `button`s. His raw UI clicks have to be matched to that list.
- **Encoding.** The Buggy AI sees a filtered view (`build_view`) encoded with the 1.44a card database (`data/cards_dump.jsonl`, kept for stable card indices). His examples must use the same view from his seat, so Buggy learns from what he could actually see.
- **Run state.** `rocks_v1` stopped at update 127; its last clean checkpoint is 125. Update 127 isn't clean only because of the bug below, not because of anything the policy did.
- **A bug to fix first.** A league snapshot can be pruned mid-game against it. The next decision then fails to load it and the game is counted as bad (2 in ~12,000 games; see `docs/roadmap.md`). Fix it before any training resumes.
- **Hardware.** Apple M3 with 16 GB RAM. One visible sim window plus the trainer is fine. Self-play's 4 headless copies don't run while he plays.

## My calls (Zach can overrule)

- **Hide everything a real game hides,** not only Rocks's hand and life: both decks, plus Zach's own face-down life.
- **His decisions stay in the imitation set for good.** During self-play, the Buggy AI keeps an imitation term on all his decisions so far, weighted so it isn't drowned out.
- **Rocks plays him the way it plays in training.** It samples its moves from its policy rather than always taking the top choice, so the games against him are valid training data for it.
- **A broken game is dropped and he keeps playing.** A broken game means a bridge stall, a click that can't be matched to a listed action, or a crash. It isn't trained on, it is logged for a fix, and he is told. Two broken games in a row end the session. The 5%-of-200 watchdog stays a self-play rule; a 6-game session is too short for it.
- **His game records are kept permanently** in the run folder. A rewind to an earlier clean checkpoint never loses what Buggy and the "you" bot learned from him. How Rocks's per-game steps are re-applied after a rewind is left to the builder.
- **Continue run `rocks_v1`** from its latest clean checkpoint instead of starting a new run.
- **Show the result and record where he's looking when the game ends.**

## Left to the builder

- How to tell which listed action Zach took from his clicks.
- How to hide cards in solo mode's rendering.
- Imitation and weighting details: loss, steps per update, how his games are weighted against self-play, and how often the "you" bot appears among Rocks's practice opponents.
- How to force who goes first.
- What the session launcher and after-game display look like, as long as they meet the decisions above.

## Risks to test first

These three decide whether a patched sim window works at all:

1. **One human seat in solo mode.** Can he act only on his own seat? Does the board stay on his side when the AI acts?
2. **Hiding cards.** Can Rocks's hand and the face-down zones be hidden without breaking the engine's index-based checks?
3. **Recording his choices.** Can each of his decisions be captured as an action from the bridge's list, including passes (no block, no counter, trigger declined)?

If any of these fails, come back to Zach before choosing another screen.
