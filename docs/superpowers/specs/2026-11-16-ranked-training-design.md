# Training on ranked games (step 3) — design

2026-11-16. Step 3 of the ranked-replay work. Step 1 rebuilt boards from ranked logs (`python/optcg_ai/logboard.py`).
Step 2 turned those boards into training examples (`python/optcg_ai/logdecisions.py`, `python/optcg_ai/ranked_examples.py`;
plan and ledger in `docs/superpowers/plans/2026-11-16-ranked-examples*.md`). This step feeds the examples into training
and checks against fixed opponents whether that helped.

## Why

Self-play has stalled, and the Buggy AI is far weaker than real Buggy players:

- In rocks_v3 self-play at update 600, Rocks wins 84% of games. Real Rocks players beat Buggy in 19 of 36 ranked games.
- The update-600 networks rarely pick the move a ranked player made. Counting how often their favourite move matched,
  over the ranked decisions where the player had a real choice:

  | | main phase | attack target | block | counter | mulligan |
  |---|---|---|---|---|---|
  | Rocks | 36% | 43% | 36% | 10% | 48% |
  | Buggy | 28% | 38% | 47% | 29% | 64% |

- On ranked boards, both networks pick the eventual winner only 57% of the time.

Zach asked to "start the training on the new games". The sim can't replay ranked games, because it can't reproduce
the deck shuffle. So the examples train from the rebuilt boards.

## Goals

- Both AIs learn from ranked players' moves and ranked results, inside self-play training.
- A check against fixed opponents shows whether that made each AI stronger, separately from any harm.
- Held-back ranked games measure how much closer each AI's moves and winner guesses come to ranked play.

## Non-goals

- Rocks and Buggy are the only decks. Luffy and Robin come later.
- No change to how Zach's own games train the AIs. Buggy keeps its pull toward his games, and Rocks keeps reusing them.
- No look-ahead and no Rust engine ("Forget the rust engine for now").
- No change to how replays are collected. The skip-list fix is separate work.

## Anti-goals (a failure even if it runs)

- An AI that copies so hard it plays close to random. When Buggy fully copied his 295 moves, that is what happened.
- Ranked data swamping self-play, or a few thousand moves repeated so often that the network memorises them.
- Any hidden card reaching an example. Step 2's audit already checks this: 0 of 23,111 encodings change when the
  hidden cards are scrambled.
- Reading a strength change as the effect of ranked data when it lies within ordinary drift. The first run's
  fixed-opponent games mainly show that neither AI got weaker. See "How the first run is judged".

## Decided by Zach

- **How much to copy: B, a small pull.** Each self-play update also nudges both AIs toward ranked moves and trains
  them on ranked results. There is no copy-first phase and no copying step outside the update.
- **Whose moves: everyone's.** Both winners' and losers' moves are copied. The result trains the value either way.
- **Leave out the 121 incomplete-deck games** ("Keep them out").
- **Ignore OP18 games**, since the set isn't out.
- The design playback below was approved ("Looks right").
- **Judge the first run without a control run or extra report games** ("Accept it"). Training alone moved the
  fixed-opponent rates by −3 to +8 points per stretch, and 200 games carry about ±6 points of noise. So the first run
  can't prove ranked data made the AIs stronger. See "How the first run is judged".

## My calls (in the playback, not objected to)

- A concede counts as a loss. 142 of the 256 kept games end in a concede, and they run about as long as games played
  to the end: a median of 12 turn ends, against 13. Only 12 games end within 4 turns per player.
- Use every ranked game with a Rocks or Buggy seat, including games against other leaders. In a mirror, both seats teach.
- Start from update 600 of rocks_v3, with everything the AIs do today kept.
- The pull strength is 0.1, the same as for his games.
- Hold back 1 game in 10. It is never trained on and is used only to measure.
- Fixed-opponent check: new Rocks against a frozen Buggy@600, and new Buggy against a frozen Rocks@600, 200 games each.
  These are compared with Rocks@600 against Buggy@600. The tripwire stays on.
- The first run is 100 updates, about 4 hours with the report. I report before anything longer.
- The daily collection also turns each new day's games into examples. A run uses whatever exists when it starts.

## Approaches considered

1. **Add the pull inside each PPO update (picked).** This is how Buggy already copies his games
   (`ppo_update`'s `imitation`). Self-play steps and ranked steps share one optimizer step, so self-play keeps the
   network honest while the pull moves it. The existing tripwire already measures this kind of harm.
2. **A separate copying step between updates.** Copy-only steps are what made Buggy close to random in the first
   play batch, and `ppo_update` refuses to copy without trajectories for that reason. Rejected.
3. **Treat ranked games as self-play trajectories** (policy gradient from the result, as Rocks does with his games).
   That rewards winners' moves and punishes losers' moves, against Zach's choice to copy everyone's. There is also no
   probability from the policy that chose the move, so PPO's ratio has nothing to rest on. Rejected.

## How it works

### The data

- Load every `data/replays/examples/*.pt` with `load_examples(path, db)` when the run starts.
- Give each example to the player whose leader it has: `OP17-039` to `rocks` and `OP09-042` to `buggy_user`.
  Examples are already one seat's own view.
- **Held back:** a game is held back when `int(sha256(example["game"]).hexdigest()[:8], 16) % 10 == 0`. Both seats
  of a mirror game go to the same side, and the split never changes on a rebuild or a new day. Held-back examples are
  never trained on.
- **Copy set:** training examples with a label and more than one move (`label is not None and moves > 1`). There are
  about 11,000 for Rocks and 6,400 for Buggy after the hold-back.
- **Value set:** every training example with at least one move offered, including forced moves and examples with no
  label, with its `result` (±1) as the target.
- Ranked training is opt-in, behind a flag. A run without the flag behaves exactly as today.

### The pull, inside `ppo_update`

- Next to the existing pull toward his games, each minibatch adds:
  - `ranked_coef` × cross-entropy of the ranked move against the moves offered, on a sample of the copy set;
  - `ranked_coef` × `vf_coef` × (value − result)², on a sample of the value set.
- `ranked_coef` defaults to 0.1, and `vf_coef` is PPO's own value weight (0.5).
- **Sample size:** each update shows about a tenth of the player's copy set (`ranked_passes` = 0.1), spread evenly
  over the update's minibatches. The value sample is the same size. That is about 1,100 ranked moves per update for
  Rocks and 640 for Buggy, so each ranked move comes up about once every 10 updates.
  - Correction to the playback: I said "about as many ranked moves as self-play moves". A self-play update has about
    5,700 moves per player (counting forced ones), so matching that would repeat each ranked move every second
    update, against the anti-goal above. The tenth keeps the promise that matters (each move about once every 10
    updates, and well under the self-play count).
- No trajectories means no update, so ranked data never trains on its own.
- Buggy keeps its pull toward his games at 0.1, and the two pulls add.
- Frozen players get no pull.

### Tripwire

- The copy tripwire (`copy_tripwire`) watches Rocks as well as Buggy whenever a pull is on for that player:
  - it stops the run if sureness drops more than 10 points below the look-back on the same decisions;
  - it stops the run if the improvement measure stays below noise on two evals in a row (`improve_meta` for Rocks,
    `improve_buggy` for Buggy).
- The stop message names which pulls were on for that player: his games, ranked games, or both.
- If the stop comes from a bug, handle it like any other halt: fix test-first, then restore the last clean checkpoint.
- If the pull itself turns out too strong, with no bug, stop and bring it to Zach. Lowering the strength or turning
  the pull off changes a setting he approved, so don't relaunch with a lower pull on my own. (My call, from his
  "report to me first" rule and his choice of B.)

### What gets measured

- **Every update:** each player's ranked move loss and ranked value loss go to `metrics.csv` and TensorBoard.
- **Every eval:** on the held-back games, for each player:
  - how often its favourite move is the ranked move, by kind;
  - how often its value has the eventual winner's sign.

  That is about 2,300 examples, so it costs seconds. The same two numbers on an equal-sized sample of training
  examples sit next to them. If training agreement climbs while held-back agreement doesn't, the network is
  memorising.
- **The report** (`scripts/report.sh --run rocks_v3 --old rocks_v3@600`) already plays new Buggy against old Rocks,
  new Rocks against old Buggy, and old against old, 200 games each, with misplays, Alvida and sureness. It gets a new
  section, "Ranked games (held back)": the agreement table above and the winner-guess rate, for new and old.
- **A baseline for "more training alone":** the six earlier rocks_v3 reports. Each one gives a "new against old
  minus old against old" figure, a stretch of training without ranked data:
  - Buggy: +8, −2, +6, −3, +8, +2;
  - Rocks: +6, 0, +5, +4, 0, +8.

  The report shows that range next to the new numbers.

### How the first run is judged

- **The main sign it's learning** comes from the held-back ranked games. Each AI should pick the ranked move more
  often, by kind, and guess the winner more often than at update 600, while agreement on training games doesn't run
  far ahead of agreement on held-back games.
- **The safety check** is the fixed-opponent games. New Rocks against Buggy@600 and new Buggy against Rocks@600 should
  not fall below what training alone has done, the low end of the six-stretch range above.
- **A strength gain** counts only beyond that range plus the noise. Anything inside it is reported as "no clear change".
- Zach decides whether to train on.

### New days

- The daily collection task (`~/.claude/scheduled-tasks/collect-ranked-replays/SKILL.md`) runs
  `uv run python -m optcg_ai.ranked_examples build` and then `audit` after its merge, so the day's examples exist
  and pass the hidden-card check. A day whose audit finds a changed encoding is left out of training until it's fixed.
- A run reads what exists when it starts. Nothing reloads mid-run.

### The run (needs Zach's go)

1. Check `pgrep -f OPTCGSim` and message the Rust session before taking the sim.
2. Remind Zach that the lid must stay open or the charger plugged in.
3. Run:
   `scripts/train.sh --run rocks_v3 --resume --max-updates 700 --sparring "$PWD/runs/hunter_v1/checkpoints/buggy_user@150.pt"`
   from the repo root, with the ranked examples on. The sparring path must be absolute, because train.sh runs from
   `python/`. The sparring partner is the same as in the last three stretches.
4. Then `scripts/report.sh --run rocks_v3 --old rocks_v3@600`.
5. Report the numbers to Zach. He decides whether to train on.

## Constraints

- No git commits ("I don't have a git repo for it").
- Hidden information: the AI never sees his hand, deck order or face-down life. Ranked examples are already per-seat
  views and passed the scramble audit. Nothing here re-encodes them.
- Read-only: `~/Downloads/1.44a_Mac`, `~/Downloads/1.45a_Mac`, `~/Library/Application Support/com.Batsu.OPTCGSim` and
  `data/replays/ranked`.
- Nothing leaves the Mac.
- Old checkpoints must still load: a run with no ranked examples behaves exactly as today.
- Before any training, run the full Python suite (823 pass today) and the sim suite.

## Left to the builder

- Flag and field names (`--ranked DIR`, `ranked_coef`, `ranked_passes`, metric column names).
- Where the loader lives (`ranked_examples.py` or `train.py`) and the test layout.
- How the held-back measure is batched.
- How the report section is laid out, as long as it shows the agreement by kind and the winner-guess rate for new
  and old.
