# Training guide: the simulator pipeline

The hands-on guide to training, play sessions and reports through OPTCGSim. It was written for the project's own Mac, so it speaks to the person who plays the Buggy side (Zach), and it assumes the patched sim copy in `sim/` and the data files in `data/` (see "Not in this repo" in the README). Milestone 1 is Rocks (OP17-039) against his Buggy list.

- Design: `docs/superpowers/specs/2026-11-06-rocks-buggy-selfplay-design.md`

## How it works

- `scripts/make_sim_copy.sh` copies OPTCGSim into `sim/` and patches the copy's game code.
  - The copy loads `bridge/` (C#) and never uploads anything (match logs, analytics, reports).
  - It has its own app ID, so its data lives in `~/Library/Application Support/com.Batsu.OPTCGSim.ai`, apart from the real install.
  - The original in `~/Downloads` is never modified.
- The bridge plays solo games. At each real decision it sends Python the game state and the exact legal moves, using the engine's own checks, then plays the move Python picks.
- Python (`python/optcg_ai/`) does the rest:
  - applies the information rules: no peeking at the opponent's hand, deck order or face-down life;
  - runs one network per deck;
  - trains them against each other with PPO.
- What a network sees of each card it may know about: its printed stats, a learned vector for that card, its zone and state (power, cost, rested, DON, sick, negated), whether it is attacking, being attacked, or the source or a target of the effect being resolved, and its official text. The text is read word by word, in four parts (name, types, effect, trigger): timing tags like `[On Play]` are one word each, numbers keep their exact values ("cost 8 or less" stays 8), and types and names inside the text (`{Cross Guild}`, `[Buggy]`) are the same words as the cards' own types and names. A card the seat can't identify has no text. `rocks_v1`'s networks predate this and still load and play as they were.

## Setup

```bash
scripts/make_sim_copy.sh
```

This needs `patcher/`, which isn't published.

```bash
cd python && uv sync
```

Card text comes from the official card list (en.onepiece-cardgame.com), saved once to `data/card_text.jsonl` (about 1 MB, 63 page reads a second apart). Rerun it when new sets come out:

```bash
scripts/fetch_card_text.sh
```

Rerun `make_sim_copy.sh` after changing `bridge/` or after a sim update. Its `check` step fails loudly if the sim changed something the patch relies on. It copies `~/Downloads/1.45b_Mac/OPTCGSim.app`; set `OPTCG_ORIG_APP` to build from another version (the tests read the same variable). The training card database (`data/cards_dump.jsonl`) stays the 1.44a dump, so card indices stay stable across sim versions: 1.45a adds the OP18 cards and changes no card in the Rocks or Buggy lists.

## Train

```bash
scripts/train.sh --run rocks_v1
```

Useful flags:

- `--workers 4`: sim copies at once (4 is about this Mac's limit)
- `--games-per-update 64`
- `--eval-every 10`
- `--max-hours 8`
- `--max-games 12400`: stop after this many training games
- `--stop-when-done`
- `--max-decisions 1500`: a game that runs this long is cut off and scored as a loss for whoever made most of its last 200 decisions, so dragging out a lost game never pays
- `--max-abort-rate 0.05`: the watchdog (below) stops the run when more of the last 200 games than this were cut off or aborted
- `--restore-to clean` (or an update number): rewind the run to its last clean checkpoint and continue from there
- `--device mps`: run updates on the GPU; inference stays on CPU

Everything for a run goes in `runs/<run>/`:

- `metrics.csv`: one row per update
- `tb/`: TensorBoard charts
- `checkpoints/<player>@latest.pt`: weights plus optimizer, what `--resume` loads
- `checkpoints/<player>@<update>.pt`: weights-only snapshots, used as league opponents and for the 50-update look-back. Older ones are pruned to every 50th update.
- `state.json`
- `sim_logs/`: each sim copy's debug log, deleted when the copy is recycled (every 250 games) or the run stops. A copy that crashes leaves `worker<i>.crash.log` (its last 5 MB).
- `events.log`
- `DONE.json`: written when the matchup is done

The first `rocks_v2` run (both players new, reading card text) has a fixed budget, then a report before anything longer:

```bash
scripts/train.sh --run rocks_v2 --max-games 12400 --max-hours 5
```

## Monitor

```bash
cd python && uv run tensorboard --logdir ../runs
```

Or read `runs/<run>/metrics.csv`. The columns that matter:

| Column | Meaning |
| --- | --- |
| `eval_meta_vs_random`, `eval_buggy_vs_random` | Each player's win rate against a random-move opponent. Should climb toward 1.0 early. |
| `selfplay_meta_winrate` | The meta deck's win rate in current-vs-current games (last 500). Expected near 0.453 for Rocks vs Buggy (ranked ladder data). |
| `improve_meta`, `improve_buggy` | Each player compared with its own checkpoint from 50 updates earlier, against the same opponent. 0.5 means no change. |
| `done` | 1 once both improvement scores are ≤ 0.55 on two evals in a row and self-play is within ±0.05 of the expected rate. |
| `noops`, `stalls`, `aborts`, `disconnects` | Health counters. These should stay near zero. |

### Watchdog

A run stops itself, with a checkpoint and a Mac notification, when:

- more than 5% of the last 200 games were cut off or aborted (every case so far was a bridge bug: a button that does nothing, which the policy learned to press);
- the sim no longer matches the bridge, sim copies keep crashing, or a PPO update diverges;
- copying is hurting Buggy or Rocks (exit code 6): the message starts `copying is hurting <who> (<pulls>): `. It covers Rocks when a ranked pull is on (`--ranked`), and Buggy when either pull is on (his games, ranked games); the message names the pulls. While a player's updates pull it toward those decisions, how sure it is of its own self-play moves (`buggy_sureness` / `meta_sureness` in `metrics.csv`) falls more than 10 points below the look-back snapshot's on the same decisions, or from update 50 its `improve_buggy` / `improve_meta` is below 0.5 by more than noise on two evals in a row. This halt needs no code fix but a decision, and the run stays stopped until Zach and Claude make it. If the pull itself is too strong, with no bug, the run stays stopped and Zach decides: don't relaunch with a lower pull without him. Don't restart with `--restore-to clean`: the checkpoint where it tripped counts as clean (no game was cut off), and `--resume` keeps the old best, so either would trip again. Once Zach has decided, rewind to the last eval before the falling sureness started, with less copying (or none). If it was Buggy's `buggy_sureness` (his games):

  ```bash
  scripts/train.sh --run rocks_v2 --restore-to <update> --retry-unchanged --imitation-coef 0.05
  ```

  If it was Rocks's `meta_sureness` (the ranked pull), lower or drop the ranked pull the same way, with `--ranked` as an absolute path:

  ```bash
  scripts/train.sh --run rocks_v2 --restore-to <update> --retry-unchanged --ranked-coef 0.05 --ranked "$PWD/data/replays/examples"
  ```

  The tripwire's best then counts only evals up to that update.

The reason is in the notification and in `events.log` (`stopping: ...`), including what the cut-off games kept repeating and the last clean checkpoint. A checkpoint is clean when no game was cut off since the one before it; `state.json` lists them under `clean`, and the newest is never pruned. After fixing the cause, rebuild the sim copy and rewind:

```bash
scripts/train.sh --run rocks_v1 --restore-to clean
```

That loads the clean snapshot's weights with fresh optimizers, deletes the later snapshots, moves the later `metrics.csv` rows to `metrics.rolled_back.csv`, and trains on from there with the watchdog on. The game and hour counts go back to that snapshot too, so `--max-games` and `--max-hours` count only the training the weights kept. A restore also starts a new lineage: games Zach played against a Rocks the restore threw away are no longer reused by Rocks (Buggy and the you bot still copy his decisions in them).

A restart without a fix would only break the same way, so a run that stopped itself writes `halt.json` (the reason, plus a hash of the patched sim, the bridge and the trainer source) and refuses `--resume` or `--restore-to` until one of those has changed. A halt that needed no code change (sim copies crashing because the Mac ran low on memory, say) restarts with `--retry-unchanged`. Each restart after a halt appends a line to `halts.jsonl`: when it stopped, why, where it restarted from, and which files changed.

When Claude starts the run as a background task in its session, the run ending wakes Claude, which follows the loop: read the reason, find the cause, fix it with a failing test first, rebuild the sim copy, restore to the last clean checkpoint, restart in the background. If the cause can't be found or the fix needs a decision only you can make, the run stays stopped and Claude tells you.

## Stop and resume

Stop with Ctrl-C, or let `--max-hours` / `--stop-when-done` end the run. For a run started in the background, stop the trainer's Python process (not the `caffeinate`/`uv` wrappers):

```bash
pkill -TERM -f 'bin/python3 -m optcg_ai.train --run rocks_v1'
```

Either way it finishes the update in progress (this can take a few minutes), writes a checkpoint, and shuts down the sim copies. Continue with:

```bash
scripts/train.sh --run rocks_v1 --resume
```

## Play against the AI

Play your Buggy list against the latest Rocks AI in a window of the patched sim. Stop any training run on the same run first: both write the same checkpoints.

```bash
scripts/play.sh --run rocks_v1
```

That is a batch of 6 games; `--games N` for another number. Going first alternates game by game, carrying on from your earlier sessions (`play_record.json`), so you go first in your very first game and a batch stays half first, half second.

In the window:

- You are the bottom seat. Rocks's hand, both decks and face-down life show card backs, its search results stay hidden, and its moves come about one second apart.
- Rocks only moves on its own decisions. Your clicks only count on yours: during Rocks's turn the window ignores them, so the trash viewer opens only on your own decisions.
- Concede (where Back to Main was) ends the game as a loss; it still counts and trains Rocks.
- Removed: turn restart/back/forward, save-state, Cancel Match, Download Combat Log (it would show Rocks's draws), bug-report and OPBounty.
- Take as long as you like on a decision. The window only gives up if it hears nothing for 15 minutes; that game is dropped and a new window opens for the next one.

Neither AI changes during a session: you play the same Rocks in every game of the batch. After each game you get a notification with the result and your record, e.g. "You won going first. Record 2-1 (first 1-1, second 1-0)", and the game is saved to `runs/<run>/human_games/` (every move, with the options you had, and Rocks's moves with the probability and value it gave them). The next game starts straight away.

Your games train the AIs later, in self-play (`scripts/train.sh --run <run> --resume`):
- Rocks trains on each of your games in its next 10 updates (`--human-reuse-updates`), next to its self-play games. (Learning from one game at a time pushed down every move of each loss, good ones included, and made it much weaker.)
- `--ranked DIR` adds a small pull toward ranked-replay examples (`--ranked-coef 0.1`, `--ranked-passes 0.1`) to each trained player's PPO updates; without it a run is unchanged. A frozen player gets none. The path must be absolute (`train.sh` runs from `python/`, so a repo-relative path points at the wrong folder); a missing folder, or one with no usable day for any trained player, refuses to start.
- Buggy is pulled toward your decisions with a real choice only inside its PPO updates, at weight 0.1 and about one pass over them per update (`--imitation-coef`, `--imitation-passes`), so its own games keep it playing well. (Copying on its own made it close to random: 0% against Rocks.) The tripwire above stops a run if the pull hurts. Your first 6 games (2026-11-07) were saved before the bridge reported effect targets, so on those decisions no card is marked as an effect's target; later games carry the mark.

After the batch, the "you" bot (trained only to copy you) is rebuilt from the current Buggy and copies all your decisions so far (`--you-bc-epochs 8`). It and the Buggy AI then play Rocks (`--measure-games 200` each); the you bot joins Rocks's training (20% of its games) only if it wins at least as often as the Buggy AI (`checkpoints/you_admission.json`).

A broken game (a crash, the window closed, a state where you can't act for a while, or 15 minutes with no move) is dropped: nothing saved, a line in `runs/<run>/play_broken.log` (the window's log stays in `runs/<run>/play_logs/`), and the next game uses the same first player. Two broken games in a row end the session. A click the bridge can't record (Cancel after Attack, an ability that can't run) just happens as it would in the sim; it isn't recorded and never breaks the game. Ctrl-C stops after the current game. A run with a pending `halt.json` refuses to start a session until training has been fixed and rewound (`--restore-to clean`).

After the batch it writes `runs/<run>/sessions/<date-time>.md`:

- your record, split by going first and second;
- how many of your decisions the you bot copied, and how often it picked what you picked on this session's games before training on them;
- the you bot's and the Buggy AI's win rates against Rocks, each with its ±95% range, and whether the you bot joins Rocks's training.

`runs/<run>/play_record.json` keeps every game's result across sessions.

## Training report

Before you play again, and before any overnight run, compare a run with `rocks_v1` at update 127:

```bash
scripts/report.sh --run rocks_v2
```

It plays about 800 headless games (about 20-25 minutes on 4 sim copies) and writes `runs/<run>/reports/<date-time>.md`:

- Rocks's self-play win rate against the expected 45.3%;
- the new Buggy against the old Rocks, the new Rocks against the old Buggy, and the old pair (200 games each, ±95%), with whether "today's level" is reached (new Buggy at least 11%, new Rocks at least 89%);
- the misplays you listed, counted for both players in 100 new and 100 old self-play games and in your games: DON on a card that already attacked, DON on a character played that turn, attacks into higher power, counters that couldn't stop the hit, a "during this battle" boost on a card not in the battle, removal aimed at a character while Kyo is active;
- how Buggy treats Alvida (taken when on offer, discarded or trashed), new and old, and its chance on your Alvida picks (it trains on those, so that one may be memory);
- how sure Buggy is of its own moves, new and old;
- any card whose official text disagrees with the sim's effect data.

## Next decks

Next comes Luffy, then Robin. A new deck's player starts from the Rocks player's weights; Buggy keeps its own:

```bash
scripts/train.sh --run luffy_v1 --players '{"luffy_rg": "decks/luffy_rg.txt", "buggy_user": "decks/buggy_user.txt"}' --meta luffy_rg --expected-meta-winrate 0.608 --warm-start '{"luffy_rg": "runs/rocks_v1/checkpoints/rocks@<N>.pt", "buggy_user": "runs/rocks_v1/checkpoints/buggy_user@<N>.pt"}'
```

## Tests

```bash
cd python && uv run pytest
```

```bash
cd python && uv run pytest -m sim
```

The first command runs the unit tests. The second runs the real-sim tests and needs `sim/`.
