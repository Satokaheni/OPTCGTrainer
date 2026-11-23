# Look-ahead for Rocks — design

2026-11-21. This is Rocks's next fix after the ranked-training runs. Zach chose it on 2026-11-20: "Switch to look-ahead".

- **Research behind it:** `lookahead_hidden_card_games/report.md` (22 items).
- **Engine it runs on:** `docs/superpowers/specs/2026-11-13-rust-engine-design.md` (goal 6 and milestone E3).

## Why

Rocks@600 loses by mistiming its counters. Hunters can no longer find a new weak spot to exploit.

- **Losses to the hunter:** hunter_v2@150 beat Rocks@600 (playing greedy) in 17.5% of 200 games. 14 of those losses came on the final hit, where no counter in Rocks's hand could have saved it. The median shortfall was 2,000 power.
- **Ranked moves:** copying ranked players' moves made Rocks worse. Battles where it countered and still took the hit went from 3 to 74 out of about 380.
- **Ranked results:** training on ranked results alone taught it nothing new.
- **What one look misses:** from one look at the board, the net can't work out how much DON!! Zach can still attach or how many attackers he has left. Zach: "Need to do look ahead because it also has to account for how much don i have up that I can attach to my attackers".

Zach then widened it to every decision: "should it not also think turns ahead when playing or attacking themselves? Like if they should play more control or more aggressive based on what future moves they think would lead to them winning? Similar to how the MCTS works".

## Goals

1. Rocks thinks ahead at every decision it makes, in every game it plays against Zach.
   - **On its own turn:** DON!! attaches, plays, attacks, targets and effect choices.
   - **On Zach's turn:** blocks, counters and its own effect choices.
2. It never leaves Zach a winning line this turn when some choice closes it.
3. It thinks like a ranked player on the clock: 15 minutes per game for its own-turn decisions.
4. On the engine, a tough fixed opponent beats it clearly less often than it beats plain Rocks@600, and less again the longer Rocks thinks.
5. Zach finds it harder to beat.

## Non-goals

- **No training changes.** The net stays at rocks_v3 @600. Teaching the net from the look-ahead (search moves as training targets) gets its own design, after this one shows a gain.
- **Rocks only.** Buggy, Luffy and Robin don't get look-ahead here.
- **No new opponent model.** These are later ideas:
  - a net trained on ranked players
  - weighting guesses by Zach's observed plays
  - a critic that sees both hands
- **No change** to the sim, the bridge or replay collection.
- **Not E3 itself.** E3 is the Rust session's work. This doc lists what look-ahead needs from it.

## Anti-goals (failures even if it runs)

- **Peeking.** Any look-ahead choice must not depend on:
  - Zach's real hand, deck order or face-down life
  - Rocks's own deck order or face-down life
  This includes guessed games that re-deal the real cards because their randomness came from the live game.
- Falling back to the real table when something fails.
- Shipping a look-ahead that makes Rocks weaker than plain Rocks@600.
- A game against Zach that crashes, hangs, or runs Rocks past its clock because of the look-ahead.
- Making Zach wait on forced or obvious moves.
- Rocks's look-ahead moves entering PPO training as if the net had picked them.

## Constraints (Zach's standing rules)

- **No commits.** There is no git repo for this project.
- **Read-only paths:** never write to `~/Downloads/1.44a_Mac`, `~/Downloads/1.45a_Mac`, `~/Library/Application Support/com.Batsu.OPTCGSim` or `data/replays/ranked`.
- **No network:** nothing leaves the Mac.
- **Using the sim:**
  - Run `pgrep -f OPTCGSim` first.
  - Tell the Rust session (local_0042c944-7fd6-45eb-9f9d-baa5e140e1ab) before taking the sim, and again when freeing it.
- **Long runs:** report to Zach first, and remind him to keep the lid open and the charger plugged in.
- **Training:** none without his go. Run the full Python suite and the sim suite before any training.
- **Paths:** `--ranked` and `--sparring` take absolute paths.
- **Data:** ignore OP18 games.
- **Bugs:** fix them test-first.

## Decisions Zach made

1. **Every decision**, on his turn and Rocks's (2026-11-21).
2. **The lethal check comes first**: "We can do the lethal check first."
3. **The ranked clock.** Zach: "each player gets a total of 15 minutes throughout the game to make decisions when it's their turn". It ticks only on your own turn. The sim runs no clock in his games against the AI, so Rocks keeps its own.
4. **His side inside the guessed games is played by the Buggy AI**, `buggy_user@600` (`runs/rocks_v3/checkpoints/buggy_user@600.pt`).
5. **The approach:** a search tree over Rocks's moves (B), built with the flat comparison (A) as its first step.
6. **The playback, confirmed "Looks right"** (2026-11-21):
   - the horizon runs through the end of his next turn, then the winner guess scores it
   - Rocks overrides the net only when the look-ahead is clearly better
   - the net stays @600
   - look-ahead games are marked
   - the success criteria below
7. **Hidden information (standing rule):** the AI never sees his hand, deck order or face-down life, including in training data.
8. **Always on** (2026-11-21): "It should always do lookahead". Every game Rocks plays against him uses it, and there's no switch to turn it off. The only exceptions are the few failure cases under "When something fails", and moves with only one option.

## Approaches

All three share the same parts:
- guessed games made from Rocks's view
- the Buggy AI playing Zach's side on his seat's view
- the lethal check
- the winner guess at the stopping point
- the clock

They differ in how Rocks spends its thinking time.

- **A. Flat comparison of the net's top few moves.** Every candidate move is played out in the same guessed games. Rocks's later moves come from the net.
  - Simplest to build and check. It's the closest match in the research: a card-game net went from 27% to 51% against a strong bot this way (Rubin 2026).
  - It only rethinks the move in front of it, so it won't find a multi-step line the net doesn't already see.
- **B. A search tree over Rocks's own moves (MCTS-style).** Each pass draws a fresh guessed game and walks a tree of Rocks's choices, guided by the net. Zach's moves are sampled, not branched.
  - Finds whole lines within a turn, and keeps improving with more time.
  - More moving parts, and errors in the guessed games or the winner guess are harder to see inside a tree.
- **C. Whole-turn plans, re-planned when cards are revealed.** Dropped: Zach answers every attack with blocks and counters, so a turn plan breaks after each attack.

**Zach's pick: B, with A first.** A uses every part B needs except the tree. Building it first lets each part be checked on its own:
- the winner guess on guessed games
- the leak tests
- a first strength gain

The tree is then added only if it beats A at the same thinking time.

## How it works

### Where it plugs in

- **Live games against Zach (sim).** The decision path is `play.py` → `HumanSessionPolicy` → `SelfPlayPolicy.act`. For Rocks's seat, `SelfPlayPolicy.act` passes the decision to a look-ahead agent instead of `NetAgent.choose`.
  - It's always on in `play.py`, with no switch to turn it off (Zach's decision 8).
  - It's switched on once it passes the engine tests below. Until then, `play.py` plays as it does today.
- **Engine test games.** A new Python game loop drives E3 games between any two agents (plain net, look-ahead, hunter). Every decision goes through the same `offered()` → `build_view` → `encode` path as in the sim.
- **Which Rocks.**
  - rocks_v3's `@latest` checkpoint is now @700, written by the 2026-11-20 winner-guess run, and `play.py` loads `@latest` today. Zach chose @600 as the base net.
  - So `play.py` gets a checkpoint option, and Zach's games use `runs/rocks_v3/checkpoints/rocks@600.pt`.
  - Records name the checkpoint and carry its own update (600), not `state.json`'s. Nothing is restored or deleted (my call).
- **One entry point for both.** The look-ahead agent receives:
  - a handle to the engine's copy of the game (below), which only hands out guessed games
  - the reveal tracker
  - both decklists
  - the offered moves
  - the net's own encoded input, to get the net's pick and probabilities

### Following the live game in the engine

A single sim table can't rebuild the game.

- **Mid-effect tables are refused.** The engine's importer (`engine/crates/simfmt/src/import.rs`) refuses any table with an effect resolving.
- **The rest is reset.** It leaves out what the table doesn't hold:
  - once-per-turn effects already used
  - effects that last a turn, like Stussy's "cannot attack" and Alvida's negate
  - power changes
- **How often:** in Zach's 24 saved games, 30% of Rocks's real choices (463 of 1,542) came mid-effect, including 73 counter and 72 block decisions. Both decks lean on that state.

So the look-ahead doesn't rebuild the game from each table. This is my call, replacing the first draft's "seat table".

- **The engine follows the live game from the first mulligan**, the way the replay test (`engine/crates/conform/src/replay.rs`) follows recorded sim games:
  - It starts from the first mulligan table (`import_start`).
  - It applies every move from both seats as the bridge reports them: Rocks's decisions, and Zach's through `observe_human`.
  - It takes the hidden order from the bridge's tables wherever the replay test does: after shuffles, redraws and deck placements.
  - At each of Rocks's decisions, it checks that its table still matches the sim's. This is the replay test's check, with the same `known_differences.json` excuses.
  - E1 already replays all 24 of Zach's saved games this way with no unexplained differences.
- **The followed game holds the real cards, as the sim does, but the look-ahead never sees them.**
  - The look-ahead gets only seat copies of it for Rocks's seat (`Game::seat_copy(seat, seed)` from E1).
  - In a seat copy, every card Rocks can't know is re-dealt from both decklists minus every card Rocks can account for. Hand size, deck size and life count stay the same.
  - This covers Zach's hand, deck and face-down life, and Rocks's own deck and face-down life.
  - The full table of the followed game is reachable only under an explicit name, for tests and the judge, as the engine spec already says. The look-ahead's code never calls it.
- **If the followed game stops matching the sim** (a difference the list doesn't excuse), the engine restarts the follow so the look-ahead keeps running (my call, for decision 8):
  - At the next table with no effect resolving, the importer rebuilds the followed game from that table. Following carries on from there.
  - Until then, usually just the rest of one effect, Rocks plays the net's picks.
  - The restart loses what the importer leaves out (above). So guessed games after it can miss a once-per-turn use or a lasting effect, and Rocks still looks ahead on them.
  - The record says where it broke and where it restarted.
- **Engine test games are already engine games**, so they skip the following and take seat copies directly. From the seat copy on, tests and live play run the same code.

### Guessed games

- At each decision, E3 deals N guessed games: seat copies, for Rocks's seat, of the followed game or of the engine test game.
- **Seeds** come from the look-ahead's own random stream, which is seeded once per session. They never come from the game's seed (engine README, "Seed seat copies from their own stream").
- **Views inside a guessed game** are built the same way as in the live game (my call):
  - Python copies the live `RevealTracker` into the guessed game and feeds it that game's log lines from then on.
  - `build_view` and `encode` run unchanged for both seats.
  - If this turns out to be the bottleneck, view-building may move into Rust later, as long as the view tests below still pass.
- **Each player sees only its own view** of the guessed game. The Buggy AI sees its guessed hand, not Rocks's hand.

### Who plays inside a guessed game

- **Rocks's later moves:** Rocks@600, greedy, as it plays live. This is my call, and step 1 also tests sampled moves.
- **Zach's moves:** buggy_user@600, sampled from its probabilities so the guessed games cover a spread of his replies (my call).
- **Offered moves:** both filter their moves with `offered()` and the matchup's cuts, as they do live.

### Where a play-out stops and how it's scored

- **Stopping point:** Rocks's first decision after the end of Zach's next turn, or the end of the game if that comes first. From a decision on Zach's turn, his next turn is the one in progress (horizon agreed with Zach).
- **Score:** Rocks@600's winner guess (its value head) on Rocks's view at that point, or +1/−1 if the game ended.
- **Leaf check:** step 0 also scores play-outs to the end of the game, to check the winner guess on these positions.

### The lethal check (before any look-ahead)

- **Defensive (Zach's ask).** This runs at Rocks's decisions on Zach's turn: blocks, counters, and its own effect choices.
  - For each of Rocks's options, in each guessed game, it asks whether Zach can force a win in the rest of this turn.
  - It tries his remaining attackers, targets and spreads of his active DON!!, and the playable cards that add power or attackers. These play against Rocks's best defense with its blockers and counters.
  - Options that leave Zach a forced win in more guessed games than the best option are dropped before the look-ahead. A small slack is allowed, set from the step-0 noise check.
- **Offensive (my call).** On Rocks's turn, if some line wins this turn in every guessed game against Zach's best defense, Rocks plays it.
  - It's the same machinery from the other side.
  - It's an exhaustive check rather than being left to the nets because of a bug in the research: in forge-mtgx (#245), the simulated attacker never found its lethal pump.
- **How it searches.** Both checks are a small exhaustive search over the rest of the current turn. They use the engine's legal moves and no net calls.
  - The builder bounds it: a node cap, and only moves that matter to the battle.
  - If a guessed game hits the cap, its answer is "unknown" and it vetoes nothing.

### Step 1: flat look-ahead (approach A)

- **Candidates:**
  - every offered move, if there are 4 or fewer
  - otherwise the net's top 4 by probability, plus any move the lethal check needs kept
  - k = 4 is my call, and step 1 tries others.
- **Shared guessed games.** Every candidate is played out in the same guessed games (32 to start, my call), so luck cancels out of the comparison.
- **Time goes to close calls.** After each round, candidates clearly behind are dropped (sequential halving). The search stops early once one candidate is clearly ahead.
- **Override rule.** Rocks switches from the net's pick only if the best candidate beats it on both counts below. Otherwise it plays the net's pick.
  - by more than a margin (0.05 on the −1 to +1 scale to start, my call)
  - by more than 2 standard errors of the paired difference over the shared guessed games
- **Forced moves.** A decision with only one offered move takes no thinking.
- **Counters.** Each counter card is its own decision: the `Attack_WaitOnCounters` clicks, then done. Each click is searched again, and the lethal check runs at each one.

### Step 2: search tree (approach B)

- It reuses every part of step 1:
  - following the game, the guessed games and the players
  - the stopping point and score
  - the lethal check, override rule and clock
- **Each pass:**
  - deal a fresh guessed game
  - walk down a tree of Rocks's own decisions, picking a move at each node from the net's probabilities plus the scores found so far
  - let the Buggy AI's moves and the deck's draws happen as sampled in that guessed game, without branching on them
  - pass the score at the stopping point back up the tree
- **Tree nodes are keyed by what Rocks knows at that point** (its view), never by the guessed hidden cards. So it never plans as if it could see Zach's hand (research: single-observer ISMCTS, strategy fusion).
- **The root uses Gumbel AlphaZero's few-pass rule** (sequential halving over sampled top moves), so it still works with only tens of passes.
- **Tree reuse.** Between Rocks's decisions in the same turn, the tree is kept when what Rocks saw in between matches a branch. Otherwise it starts fresh.
- **It ships only if it beats step 1** at the same thinking time in the engine test. Otherwise step 1 stays.

### The clock

- **Budget:** 15 minutes per game for decisions on Rocks's own turn, counting only its thinking time.
- **What a game looks like:** across Zach's 24 saved games, Rocks plays a median of 6 turns and about 36 own-turn decisions per game. That's a median of 7 decisions per turn (p90 13, max 19).
- **How the 15 minutes are split (my call):**
  - Keep a 2-minute reserve.
  - Each own turn gets a share of what's left, weighted toward the middle and late game: early turns get about 30–60 s, deciding turns 2–3 minutes.
  - Within a turn, each decision gets a share based on how many decisions probably remain. It stops early when one candidate is clearly ahead, and unused time rolls over.
  - **Time never turns the look-ahead off** (decision 8). Once only the reserve is left, each own-turn decision still gets up to 1 s. That's about 120 decisions, more than three whole games' worth.
- **Decisions on Zach's turn** (blocks, counters, Rocks's effect choices) don't use the clock, because Zach said it ticks only on your own turn.
  - Each is capped at 30 s, with a 5-minute pool per game so his turns don't drag (my call).
  - Once the pool is spent, each still gets up to 3 s.
  - Most take a few seconds. Long thinks are for close calls and lethal danger.
- **Out of time mid-search:** play the best move so far under the override rule, which means the net's pick unless something clearly beat it.
- **Engine tests count thinking in passes, not seconds,** so results repeat exactly. The speed figure converts between the two.
- **The search runs off the bridge's event loop**, in a worker thread or process, so the bridge connection stays responsive while Rocks thinks.

### When something fails

- Rocks plays the net's pick in only two cases:
  - the look-ahead raises an error at a decision (just that decision)
  - the few decisions between a break in following and the restart
- These are the only exceptions to decision 8, apart from moves with one option. The game record notes each one, and a session report counts them.
- It never falls back to the real table.

### What each game records

- Every Rocks move in a look-ahead game adds this to the record:
  - the net's pick and the look-ahead's pick
  - each candidate's score and pass count
  - the time used
  - whether the lethal check dropped or forced anything
  - any fallback
- **The game is marked as a look-ahead game.**
  - In this stage, `imitation.human_trajectories` skips Rocks's moves from these games, so they don't reach Rocks's PPO.
  - Zach's own moves still feed Buggy and the you bot as they do today (my call).

### Engine test harness

- Python plays full E3 games between any two agents, with seats alternating.
- It saves them in the same record format as `play.py`'s games, so the `misplays.py` counts run on them unchanged.
- **One new count goes into `misplays.py`:** losses on the final hit, and how short Rocks's counters were. The hunter_v2 check measured this by hand: median 2,000 short.
- **Cores:** it runs on the Mac's 4 fast cores (M3, 16 GB): one process per game, nets on CPU (my call).

## Testing

### Step 0: before any look-ahead

- **Leak tests (these pass before anything else):**
  - Two games that differ only in what Rocks can't know give the same guessed games, move for move, for the same seed.
    - What Rocks can't know: Zach's hand, deck order and face-down life, and Rocks's own deck order and face-down life.
  - Across many seeds, a real hidden card shows up in a guessed hand no more often than the decklist odds predict.
  - Changing the live game's seed doesn't change the guessed games.
  - The look-ahead package never calls the full-table export or the full-table copy (a test over its code).
- **Following check:** all 24 of Zach's saved games are fed to the follower move by move, as the bridge would send them.
  - They stay matched to the end.
  - Every one of Rocks's decisions gets seat copies, with none refused mid-effect.
  - A break forced into a saved game (one changed move) restarts at the next table with no effect resolving, and seat copies resume from there.
- **Engine baseline:** plain Rocks@600 plays 1,000 games on the engine, seats alternating, against each of:
  - hunter_v2@150 (`runs/hunter_v2/checkpoints/buggy_user@150.pt`)
  - buggy_user@600

  Rocks plays greedy and the opponent samples, as in the look-ahead tests.
- **Sim reference, measured fresh:** the same two matchups, 1,000 games each in the sim, under the same conditions (Rocks@600 greedy, the opponent sampling, seats alternating).
  - **Why the old figures won't do:** on 2026-11-15, under these conditions over 200 games, hunter_v2@150 won 17.5% and buggy_user@600 won 10%. But those game files are gone, and the seats weren't recorded.
  - **Not the same setup:** the 24% in `runs/rocks_v3/reports/2026-11-19-1212.md` had both sides sampling.
  - **Cost and rules:** this sim run takes about an hour. It follows the sim rules (pgrep, tell the Rust session) and is reported to Zach first.
- **If engine and sim disagree by more than 2 standard errors of the difference, stop and bring it to Zach.** The engine's games may not match the sim closely enough to judge look-ahead on.
- **Leaf check.** On positions from engine games, measure how well the score at the stopping point predicts who actually wins when the game is played on, by decision type (own turn, block, counter):
  - accuracy and calibration
  - how much a candidate's score moves between different sets of guessed games
  - how often one candidate is best in most guessed games

  These set the number of guessed games, the margin, and the lethal-check slack.
- **Speed:** passes per second through Python, split into engine time, view-building time and net time.

### Steps 1 and 2

- **Unit tests:**
  - the clock split
  - the override rule
  - the lethal check, on hand-built positions:
    - a lethal exists and must be found
    - a block or counter avoids it and must be kept
    - a cap hit vetoes nothing
  - the records and the training skip
  - the two fallbacks, and that nothing else plays the plain net's pick
  - the time floors: up to 1 s per decision in the reserve, up to 3 s once the pool for Zach's turns is spent
- **Strength:** look-ahead Rocks against hunter_v2@150 on the engine, seats alternating:
  - 1,000 games at the main budget: the largest that fits one overnight run on this Mac, set from the step-0 speed figure
  - 500 games each at a quarter and a sixteenth of that budget, to see that it wins more the longer it thinks
  - 1,000 games against buggy_user@600 at the main budget, to check it didn't get worse there
  - Step 2 repeats these against step 1 at the same budget.
- **Real clock:** 100 games at the real clock. They check the time split, that it never runs out, and how long Zach would wait.
- **Misplays:** the `counter_cant_save` rate and the final-hit shortfall, against plain Rocks's numbers from step 0.
- **Then it's switched on in `play.py` for good, and Zach plays it in the sim.** Plain Rocks still plays in the measuring runs above, as the yardstick, but never in his games.

### Rough cost (my estimate, replaced by the step-0 speed figure)

- **Per pass:** about 20 net calls at roughly 0.63 ms each, plus Python view-building. That's about 10–20 ms per pass on one core.
- **Per run:** with about 36 own-turn decisions per game, 1,000 games at 128 passes per decision take about 10–20 hours on one core, or one night on the 4 fast cores. Bigger budgets cost more.
- **Long runs are reported to Zach first.**

## Success

1. **Engine tests:** hunter_v2@150 wins clearly less often against look-ahead Rocks than against plain Rocks@600.
   - "Clearly" means more than 2 standard errors apart, over 1,000 games each.
   - It should win less again at bigger budgets.
   - The test uses the hunter rather than the Buggy AI Rocks imagines. Plain Rocks already beats the Buggy AI about 90% of the time, and testing against the opponent model would flatter it.
2. **Misplays:** fewer battles where Rocks countered and still took the hit, and less shortfall on the final hit.
3. **Zach finds it harder to beat.**

## What it needs from the engine (E3)

This list goes to the Rust session after approval.

1. **Follow a live sim game.** This is the replay test's machinery, run live:
   - start from the first mulligan table
   - apply both seats' moves in the sim's action format
   - take the hidden order from the bridge's tables wherever the replay test does
   - report at each decision whether the engine's table still matches the sim's, with the `known_differences.json` excuses
   - after a break, restart the follow from a sim table with no effect resolving (the importer)
2. **Seeded seat copies** of a followed or new game for one seat, with the seed passed in by the caller.
3. **For any game, followed, guessed or new:**
   - the decision in the sim's format (table, actions, actor, phase, turn), so `offered()`, `build_view` and `encode` work unchanged
   - applying a move by index
   - the sim's log lines since the last call, for `RevealTracker`
   - game over and the winner
4. **Make a new game** from a seed, both decklists and who goes first, for engine test games.
5. **Batch stepping** across many games in one call.
6. **Speed figures through Python:** guessed games per second, steps per second, and decisions per second including the sim-format output.
7. **Full tables and full copies only under an explicit name.** The full table of a followed or new game, or a full copy of it, is reachable only under an explicit name, for tests and the judge. The look-ahead's normal calls can't reach it.
8. **Rust-side tests:**
   - Two games that differ only in what a seat can't know give equal seat copies for the same seed.
   - A seat copy's view for the seat equals the game's view for that seat (E1's test, run through Python).

## Left to the builder

- **Module layout.** My suggestion: `python/optcg_ai/lookahead/` holding the game follower, guessed games, lethal check, flat search, tree, clock and agent, plus a module for the engine game loop.
- **The lethal check's enumeration and bounds**, within the rules above.
- **Tree details:** the node key's encoding, priors, the exploration constant, and tree-reuse rules.
- **Parallelism:** threads or processes, and batching net calls across guessed games.
- **The exact clock-split curve**, within the rules above.
- **How the match check treats what a restart lost**, so one break doesn't trigger a restart at every later decision.
- **Starting knobs** (k, the number of guessed games, the margin, the lethal slack) may change after the step-0 measurements. Each change goes in the ledger with the measurement behind it.

## My calls (for Zach to check)

- Following the live game in the engine from the first mulligan, instead of rebuilding it from each table. The look-ahead gets only seat copies, and the full table sits behind an explicit name.
- When following breaks, restarting it from the next table with no effect resolving, so the look-ahead keeps running (for decision 8).
- A checkpoint option for `play.py`: rocks@600 in Zach's games, with nothing restored or deleted.
- Re-measuring the sim reference at 1,000 games per matchup, under the same conditions as the engine baseline.
- Copying the reveal tracker into guessed games, with `build_view` and `encode` unchanged.
- Inside guessed games, Rocks plays greedy and the Buggy AI plays sampled moves.
- The offensive lethal check (taking a forced win on Rocks's turn).
- k = 4 candidates, 32 guessed games, and a margin of 0.05 plus 2 standard errors.
- The clock split:
  - a 2-minute reserve
  - early turns 30–60 s, deciding turns 2–3 minutes
  - decisions on his turn capped at 30 s each, with a 5-minute pool per game
  - floors so time never turns it off: up to 1 s per decision in the reserve, up to 3 s once the pool is spent
- Keeping Rocks's moves from look-ahead games out of PPO in this stage.
- The engine baseline before any look-ahead, and stopping if engine and sim disagree.
- Test sizes: 1,000 games at the main budget, 500 at each of two lower budgets, and 100 at the real clock.

## Amendment, 2026-11-22: the sim window stays live while Rocks thinks

Zach chose "Change the bridge" over accepting a frozen window. This overrides "No change to the sim, the bridge or replay collection" for this one item. The sim and replay collection stay unchanged.

- **The problem.** The bridge waits for Rocks's answer by blocking the sim's main thread (`GameDriver.Ask`, then `BridgeClient.Receive`). During a think the window doesn't redraw and Concede can't be clicked. The Python server also reads nothing from the sim while a decision is being answered. So even a live window's Concede would sit unread, and Rocks's late answer would then be taken as the next game's setup.
- **Bridge, human-seat games only.** Rocks's decisions are sent, and the bridge then checks for the answer once per frame, the way it already waits between games. The window keeps drawing, and Zach can concede during a think. While Rocks is thinking:
  - the stall guard doesn't count frames;
  - Zach's card and button clicks stay dropped, as now;
  - the 30-minute no-answer limit still applies.
  - When the answer arrives, the game must still be where it was when the question was sent, with the same actor. If it isn't, the game ends as broken, so a move is never played on a board it wasn't chosen for.
  - A Concede during the wait ends the game as a concede.
  - While waiting for the next game, an answer that arrives late is dropped and logged, never taken as the game setup.
- **Training games keep the blocking wait.** No human seat means nothing changes: same code path, same speed.
- **Python server.** While a decision is being answered, the server also reads from the sim:
  - A game end that arrives mid-think goes straight to the policy. Its `end_game`/`abort_game` already stops a running search (Review Focus 1). The stopped decision's answer is never sent.
  - A closed connection mid-think aborts the game the same way.
  - The idle timeout doesn't run during a think, as now.
  - Training sends nothing mid-decision, so its message order is unchanged.
- **Tests.**
  - Server unit tests: a game end mid-think stops the search within 1 s, sends no answer and starts the next game; a closed connection mid-think aborts it; ordinary decisions are unchanged.
  - A sim test in human-seat mode with a slow answer: frames keep coming during the wait, a Concede during the wait ends the game as a concede, and the next game starts normally.
  - The full sim suite is the training check.
