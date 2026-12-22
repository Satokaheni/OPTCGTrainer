# Teach the net the search: design

Date: 2026-12-06. Status: approved by Zach 2026-12-06 ("Approve"). Training still needs his separate go. Amended 2026-12-06 after the first learning-rate probe: Zach added the β = 0 arm ("Add the forced-wins arm").

## Why

- **The net has stopped improving.** rocks@600 plateaued under PPO self-play: from about update 300 on, each 100 updates gave little or no measurable gain.
- **The search finds moves the net misses.** The play-time look-ahead overrules the net at 2.6% of searched decisions. That alone takes the hunter from 21.2% wins to 3.0%, and the regular Buggy net from 13.8% to 1.8%. But a search game is about 400 times slower than a plain-net game.
- **The way forward is to teach the net the search.** This is expert iteration, the AlphaZero loop: the search improves on the net, the net learns the search's choices, and a search on the better net goes further.
- **This test comes before building that loop.** It answers one question: can a copy of rocks@600, taught from recorded search games, play better with no search at all?
- **Zach's choices (2026-12-06).** He chose this test over switching the look-ahead on in his games ("Teach-the-net test"). He chose teaching the search's scores over copying its pick ("Yes, scores").

## Goals

- Build **B**: a copy of rocks@600 fine-tuned toward the search's scores on recorded search decisions.
- Build **A**, a control: a copy fine-tuned on the search's picks, on the same decisions.
- Measure plain rocks@600, A and B with no search, against the hunter and against the regular Buggy net. Use fresh deals, paired game by game.
- Write a report that gives the verdict against the bar below. The bar is fixed before any test game is played.

## Non-goals

- The expert-iteration loop itself. This test plays no new search games and runs one round only.
- Anything in Zach's games. Phase D stays held, and Rocks keeps playing rocks@600.
- Sim training, PPO changes, and Luffy or Robin.
- Any change to `python/optcg_ai/lookahead/` or its knobs.

## Anti-goals (failures even if everything runs)

- Zach's hidden cards, or Rocks's own, reach a training input. The AI never sees his hand, deck order or face-down life, including in training data.
- The push strength gets chosen on the deals that decide the verdict.
- A taught net beats the hunter by getting worse against the regular Buggy net, and that gets reported as a win.
- An existing checkpoint, run folder or record gets overwritten, renamed or edited.

## Constraints

- **Before any training:**
  - Zach gives his explicit go.
  - The full Python suite passes, and so does the sim suite. Run `pgrep -f OPTCGSim` before using the sim. Message the Rust session (`local_0042c944-7fd6-45eb-9f9d-baa5e140e1ab`) before taking the sim and again when freeing it.
- **Long runs:** any run over 30 minutes is reported to Zach first, with a reminder to keep the lid open and the charger plugged in.
- **Git:** no git commands in optcg-ai, no commits, no pushes.
- **Python:** commands run from `python/` with `uv run --no-sync`. Never `uv sync`.
- **Seeds:** come from SeedStream.
- **Fixed nets:**
  - rocks_v3 `rocks@600` is the starting point and the baseline.
  - The opponents are the hunter, `runs/hunter_v2/checkpoints/buggy_user@150.pt`, and the regular Buggy net, `runs/rocks_v3/checkpoints/buggy_user@600.pt`.
- **Read-only:** the look-ahead runs under `runs/lookahead/engine/`.
- **Where new code goes:** a new module outside `lookahead/`. Nothing in `lookahead/` changes.

## Approaches considered

| | What it is | What the research says | Decision |
|---|---|---|---|
| **A. Copy its pick** | Cross-entropy on the search's chosen move. Reuses `imitation_update`. | Expert Iteration (Hex): the chosen-move target and the visit-share target predicted the search's move about equally well (47.0% vs 47.7% wrong), but the soft target's net was 50 ± 13 Elo stronger. SPARTA (Hanabi): cross-entropy "forces the model to select between actions with nearly identical value". On our data, the pick equals the net's own move 97.4% of the time, so A mostly teaches the net to be more certain of what it already does. | Kept as the control |
| **B. Follow its scores** | Shift the net's odds toward the moves the search scored higher, by how much higher. Shrink the shift where the search was unsure. | Gumbel AlphaZero and Grill et al.: with few play-outs per move, a target over all moves is what makes learning from search work. The prior odds help when scores are noisy and the game has hidden information. SPARTA's score-based clone beat both cross-entropy and fitting the scores directly. | **Chosen (Zach)** |
| C. Overrules only, with a pull back to the old net | Train on the ~12,700 corrections only. | Untested here. How hard the net is pulled back would decide the result. | Set aside |
| SPARTA's expected-score form of B | Maximise Σ π(a)·score(a). | It has no anchor to the old net and pushes all weight onto the top-scored move, which with ~15–30 worlds per candidate is often noise. | Not used. B uses the Gumbel form. |

**The main risk is noisy scores.** In the Gumbel paper, trusting noisy scores too much hurt. A Pokemon card-game team in a Kaggle contest dropped AlphaZero-style training because "noisy search output makes a noisy training target". The guards are:
- the shrinkage below;
- a push strength chosen on separate deals;
- a held-out split.

An independent read by a different model, given only the facts, made the same choice. It added the control A and the shrinkage formula.

## The data

**Runs.** All use seed 1, with rocks@600 searching at full budget. Together they hold 4,100 games:
- `flat_hunter_main` (1,000)
- `flat_buggy_main` (1,000)
- `flat_hunter_sampled` (500)
- `flat_hunter_k8` (500)
- `flat_hunter_clock` (100)
- `tree_hunter_main` (1,000)

Left out: `flat_hunter_q4`, `flat_hunter_q16` and `flat_hunter_k2`, whose weaker searches mostly confirm the net; `smoke`; and the baselines.

**What's in them** (counted 2026-12-06, all 4,100 games):

| Rocks decisions with a look-ahead record | Count | Used as |
|---|---|---|
| One offered move (`forced: true`) | 31,740 | Skipped: there's no choice to learn |
| The lethal check found a forced win (`lethal.forced` set) | 27,478, of which 2,865 differ from the net's pick | All of the target goes on the winning move |
| Scored by the search (`candidates` not empty) | 346,328, of which 9,850 were overruled | The scores target below |
| …of which the lethal check dropped a move (`lethal.dropped`) | 436 | Dropped moves get target 0 |
| Fallback | 0 | A decision with a fallback is skipped |

**Held out, by deal.** Every run used seed 1, so game *i* is the same deal in every run. The held-out set is therefore deals 900–999 in every run. That means games 900–999 of the three 1,000-game runs (300 games). The 500-game runs and the clock run hold none of those deals, so all their games go to training. The held-out set is used only for the held-out checks and for stopping. (My call, after the builder check: holding out the last 10% of each run would have put deals that are in training into the held-out set.)

The same deal appears in training several times, once per run. The play differs each time, so this is kept.

**Indices.** `net_pick`, `pick`, `candidates[].index`, `lethal.forced` and `lethal.dropped` are all indices into the move's full `actions` list, the same as `chosen`. They map to the offered list through `offered()` with `cuts_for(seat_decks.values())`. A decision whose pick isn't in the offered list is skipped and counted; none is expected.

**Encoding (the hidden-information gate).** Use exactly the path that live play (engine_games) and `imitation.human_trajectories` use:
- feed a `RevealTracker` every move's `log`, both seats, in step order, and sync it with every move's state (`tracker.sync(m["state"])`). Live play's `build_view` does that sync at every decision, both seats'. Skipping it at the other seat's decisions left the rebuilt tracker remembering deck cards live Rocks had forgotten (found 2026-12-06 when the net-pick check stopped the first build);
- get the moves from `offered_moves`;
- encode with `encode(build_view(m["state"], rocks_seat, tracker, seat_decks), actions, db)`.

Rocks's seat is the seat that isn't `human_seat`. All 4,100 games have every look-ahead move recorded as `by` "ai".

**A check that stops the build.** On every decision, rocks@600's top move on the rebuilt encoding must equal the record's `net_pick`, unless the two moves' logits are tied (within 1e-4).
- A probe on 623 scored decisions from 9 games matched all 623 when each decision ran through the net on its own.
- Run as one padded batch, one decision came out an exact tie.
- One real mismatch stops the build.

**Memory.** About 9 KB per encoded decision, so about 3.4 GB for everything. Peak memory stays under about 2 GB. The builder streams from disk shards or subsamples (their call). If they subsample, every overruled decision, every forced-win decision that differs from the net, and every decision with a shift over 0.25 logit at the middle push strength stays, and the rest are sampled. Either way, the report gives the counts used.

## The targets

For a scored decision with offered moves:

- **Start** from `z`, rocks@600's logits on the rebuilt encoding, stored with the example.
- **Shrink each candidate's score.** Candidate `c` has a paired difference `d_c` against the net's pick and that difference's standard error `s_c`. In the record these are `candidates[].diff` and `candidates[].se`. They have the same fields in the flat and tree runs.
  - `diff` is signed: the candidate minus the net's pick, on the win = +1, loss = −1 scale. The net's own pick has `diff` 0 and `se` 0.
  - The shrunk difference is
    `d'_c = d_c · d_c² / (d_c² + s_c²)`
    It keeps the sign of `d_c`, so moves the search scored worse are pushed down.
  - It is 0 for the net's own pick, and 0 whenever `d_c = 0`.
  - When `s_c = 0` and `d_c ≠ 0` (981 candidates, where the difference was identical in every world), `d'_c = d_c`.
  - An infinite `se` gives 0. None occurs in these runs.
  - The effect: a difference that sits inside its noise moves the net hardly at all.
- **Shift.** `z'_c = z_c + β · d'_c` for each candidate. Offered moves the search didn't score keep `z` unchanged.
- **The target** is `π_B = softmax(z')` over the offered moves.
  - Moves the lethal check dropped are set to 0, and the rest renormalised.
  - At a forced-win decision, `π_B` puts everything on the winning move.
- **Loss B:** `KL(π_B ‖ π_net)` over the offered moves.
- **Loss A (control):** `−log π_net(pick)` on the same decisions, with `pick` taken as the winning move at forced-win decisions.
- **Value anchor (both A and B):** an MSE term keeps the fine-tuned net's value near rocks@600's value on the same states. The test doesn't use the value, but a later search on a taught net would. The weight is the builder's call. The report gives the held-out value drift.

**β, the push strength.** Scores are on the win = +1, loss = −1 scale, and the search's own overrule margin is 0.05. There are four settings: **β = 0, 10, 30 and 90**. A 0.05 edge moves a move's log-odds by 0, 0.5, 1.5 or 4.5. The tree code's σ isn't used.

**β = 0, the forced-wins arm** (added by Zach, 2026-12-06). At β = 0 a scored decision's target is the net's own odds with the moves the lethal check dropped set to zero. Forced-win decisions keep their one-hot target. So B0 learns only the forced wins and the dropped moves, never the scores.
- **Why:** in the first 1,000-step probe (B30, lr 3e-5), the held-out loss on scored decisions rose (0.0705 → 0.0760) while the forced-win loss fell (0.997 → 0.807). It rose on training shards too. Trained on the scores alone, the held-out scores loss barely moved (0.0649 → 0.0654 in 300 steps).
- **What it tells us:** if a B beats plain, B0 shows how much of that gain the forced wins alone give.

**How much the target moves** (measured 2026-12-06 over the 346,328 scored decisions). The table gives the share of decisions whose best-scored rival is shifted up by more than each amount:

| β | > 0.25 logit | > 1 logit | > 2 logits |
|---|---|---|---|
| 0 | 0% | 0% | 0% |
| 10 | 9.9% | 2.6% | 1.0% |
| 30 | 19.4% | 7.9% | 4.0% |
| 90 | 28.8% | 16.8% | 10.8% |

- **B learns from far more than the overrules.** Even at the middle β, about a fifth of decisions carry a real push, against 2.8% overrules. That is the near-miss signal B was chosen for.
- **No loss weighting.** At about half the decisions, no rival scored above the net's pick, so the target is the net's own odds or lower on the rivals. These decisions are left unweighted. They're the anchor that holds the net near rocks@600 wherever the search agrees. (My call.)
- **Subsampling, if used,** keeps every decision whose largest |shift| at β = 30 is over 0.25 logit.

**The same moves in training and in play.** Training targets cover exactly the moves live play offers: `offered()` with the same `cuts_for` cuts. Moves the lethal check dropped stay offered in plain play, since plain play runs no lethal check. Teaching the net to give them almost nothing is the point.

## Training

- **Setup:** start each net from rocks@600's weights and config. Use Adam. A, B0, B10, B30 and B90 all get the same learning rate and batch.
- **Stopping, the same for all five:**
  - B30's held-out KL sets the step count: the point where it stops falling.
  - A, B0, B10 and B90 then train for that same number of steps.
  - Why: A's cross-entropy and B's KL aren't on the same scale. Also, A's target is mostly the net's own pick, so its loss would keep falling as it sharpens. If each net stopped on its own loss, A could overtrain, and B against A would compare training lengths rather than targets. (My call, after the builder check.)
  - The report gives every net's held-out curves, so overfitting at B90 shows.
- **Left to the builder:** the learning rate and the rule for "stops falling", both chosen on the held-out split.
- **Seeds:** the training seed comes from SeedStream.
- **Held-out report for each net:**
  - the loss;
  - the mean KL from rocks@600;
  - top-move agreement with the search's pick at overruled decisions, at forced-win decisions that differ from the net, and at decisions that weren't overruled;
  - the value drift.
- **Saving:** save with `model.save`'s format (`config` + `state_dict`) under `runs/teach_v1/checkpoints/` as `rocks_A.pt`, `rocks_B0.pt`, `rocks_B10.pt`, `rocks_B30.pt` and `rocks_B90.pt`. Each must load in engine_games as `net:CKPT:rocks:greedy`. Nothing is written under `rocks_v3`, `hunter_v2` or `lookahead`.

## Measurement

- **How the games are played:** Rocks plays greedy and the opponents don't, as in the step-0 baselines. Each game uses `--procs 4`.
- **Tuning deals (seed 2, against the hunter only, 1,000 games each):**
  - Six Rocks: plain rocks@600, A, B0, B10, B30 and B90. About 2 minutes each.
  - β* is the B with the lowest hunter win rate. If two are within 1 SE, the smaller β wins.
  - A isn't tuned.
- **Test deals (seed 3, 4,000 games each):**
  - Plain rocks@600, A and B(β*), each against the hunter and against buggy_user@600: six runs.
  - About 8 minutes each, about 50 minutes in all. Because that's over 30 minutes, Zach hears about it before it starts.
- **Pairing:** game *i* is the same deal for every Rocks version on a seed. The analysis checks that seat and first player agree in every game. Comparisons use the paired SE, √(b + c − (b − c)²/n)/n.
- **Output folders:** under `runs/teach_v1/engine/`, one folder per run. No existing folder is reused.

## The bar (fixed before any test game)

**B(β*) has learned from the search only if both of these hold on the seed-3 deals:**
1. **Against the hunter:** the hunter wins less against B(β*) than against plain rocks@600, by more than 2 paired SE.
2. **Against buggy_user@600:** B(β*) isn't worse than plain rocks@600 by more than 2 paired SE.

The report also gives A against plain and B(β*) against A, with paired SEs. These aren't gates.

**What to expect.** The research and the independent read both point to a partial gain: the hunter at roughly 15–18%, not 3%. SPARTA's clone kept about a quarter of its search's gain in one round. A null result wouldn't be shocking.

**What happens next:**
- **If it passes:** the next step is designing the loop (search on the taught net, then new rounds of search games). That design goes to Zach.
- **If it fails:** the report shows where the teaching didn't take: held-out agreement at overruled decisions, the KL from rocks@600, and whether A did any better. Zach decides from there.

## The report

`runs/teach_v1/report.md` covers:
- the data counts;
- each net's held-out numbers;
- the tuning table;
- the test tables (rates, paired tables, z);
- the verdict against the bar;
- the files used.

The analysis script sits next to the plan's workspace, the way `step2_rates.py` does.

## Left to the builder

- The module and file layout (a new module outside `lookahead/`, with its tests).
- Streaming or subsampling.
- The learning rate, the batch, what counts as "stops falling", and the value-anchor weight.
- The format of the report's tables.
