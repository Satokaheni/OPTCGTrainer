# OPTCG self-play AI

Trains AI players for the One Piece Card Game by having them play each other through OPTCGSim's own rules engine, headless, on this Mac. Milestone 1 is Rocks (OP17-039) vs Zach's Buggy list.

- Design: `docs/superpowers/specs/2026-11-06-rocks-buggy-selfplay-design.md`
- Background research: `~/Work/optcg-recon/RECON.md`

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

## Setup

```bash
scripts/make_sim_copy.sh
```

```bash
cd python && uv sync
```

Rerun `make_sim_copy.sh` after changing `bridge/` or after a sim update. Its `check` step fails loudly if the sim changed something the patch relies on.

## Train

```bash
scripts/train.sh --run rocks_v1
```

Useful flags:

- `--workers 4`: sim copies at once (4 is about this Mac's limit)
- `--games-per-update 64`
- `--eval-every 10`
- `--max-hours 8`
- `--stop-when-done`
- `--device mps`: run updates on the GPU; inference stays on CPU

Everything for a run goes in `runs/<run>/`:

- `metrics.csv`: one row per update
- `tb/`: TensorBoard charts
- `checkpoints/<player>@<update>.pt`
- `state.json`
- `sim_logs/`
- `events.log`
- `DONE.json`: written when the matchup is done

## Monitor

```bash
cd python && uv run tensorboard --logdir ../runs
```

Or read `runs/<run>/metrics.csv`. The columns that matter:

| Column | Meaning |
| --- | --- |
| `eval_meta_vs_random`, `eval_buggy_vs_random` | Each player's win rate against a random-move opponent. Should climb toward 1.0 early. |
| `selfplay_meta_winrate` | The meta deck's win rate in current-vs-current games (last 500). Expected near 0.453 for Rocks vs Buggy (TCG Match Making data). |
| `improve_meta`, `improve_buggy` | Each player compared with its own checkpoint from 50 updates earlier, against the same opponent. 0.5 means no change. |
| `done` | 1 once both improvement scores are ≤ 0.55 on two evals in a row and self-play is within ±0.05 of the expected rate. |
| `noops`, `stalls`, `aborts`, `disconnects` | Health counters. These should stay near zero. |

## Stop and resume

Stop with Ctrl-C, or let `--max-hours` / `--stop-when-done` end the run. A checkpoint is written on the way out. Continue with:

```bash
scripts/train.sh --run rocks_v1 --resume
```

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
