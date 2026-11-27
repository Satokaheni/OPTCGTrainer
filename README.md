# OPTCG Trainer

AI opponents for the One Piece Card Game, trained by self-play, plus a Rust rules engine built so they can think ahead.

The first AI plays Rocks (OP17-039) against a Buggy deck. Red/Green Luffy and Green/Yellow Robin come next. This is a fan project, not affiliated with Bandai or with the OPTCGSim simulator.

## What's in it

| Part | Folder | What it does |
|---|---|---|
| Self-play trainer | `python/optcg_ai/` | PPO with a league of past checkpoints and one policy-value network per deck. The network reads each card's official text. It learns from self-play, from games people play against it, and optionally from recorded ranked games. |
| Look-ahead | `python/optcg_ai/lookahead/` | Search at play time, in the spirit of AlphaZero but for a game with hidden cards (see below). |
| Rules engine | `engine/` | Our own engine in Rust: the official Comprehensive Rules, an effect interpreter, seat copies, a checker that replays recorded simulator games, and a test board. See [engine/README.md](engine/README.md). |
| Simulator bridge | `bridge/` | C# that runs inside the OPTCGSim fan simulator. It sends Python the game state and the exact legal moves, plays the move Python picks, and lets a person play against the AI in the sim's own window. |
| Decks | `decks/` | Rocks, Buggy, Luffy and Robin. |
| Designs and plans | `docs/` | The roadmap, plus a design and a step-by-step plan for every piece, with the decisions and review notes kept beside them. |
| Research | `lookahead_hidden_card_games/` | A survey of 22 approaches to search in hidden-information games (determinization, information-set MCTS, ReBeL, Student of Games, Gumbel AlphaZero and more) that the look-ahead design draws on. |

## How it fits together

```
OPTCGSim (a patched local copy)               Rust engine (engine/)
  └─ bridge/ (C#)                               └─ seat copies, fast play-outs
       │ state + legal moves, JSON over TCP          │ Python link (milestone E3, next)
       ▼                                             ▼
python/optcg_ai: server → policy-value nets → PPO trainer, league, play sessions
                                 └─ lookahead/: guessed games, lethal check, search
```

Training runs through the simulator today: four headless copies on one Mac. The Rust engine is taking over from it. It already plays every Rocks and Buggy card by the official rules, at about 376,000 rules steps a second on one core. It replays 1,000 recorded simulator games, and every difference from the sim is listed and explained. Its Python link is next.

## Hidden information

The AI sees only what its seat could see: never the opponent's hand, deck order or face-down Life. That holds in its inputs, in its training data and inside the look-ahead. Recorded games that show both hands are cut down to one seat's view before anything learns from them. The engine keeps the same rule: a seat copy of a game holds none of the real game's hidden cards.

## The look-ahead

On its own, the network mistimes counters. From one look at the board it can't work out how much DON!! the opponent can still attach, or how many attackers are left. So the look-ahead thinks ahead at every decision, on its own turn and the opponent's:

1. **Guessed games.** It deals many copies of the current game as its seat sees it. The cards it can't see are redrawn from the opponent's decklist, minus every card already seen.
2. **Lethal check.** When the opponent could win this turn, it first looks for a choice that stops every winning line.
3. **Step 1: flat search.** Each candidate move is played forward in the guessed games, with the trained networks playing both sides, to a stopping point where the position is scored. The move with the best average wins.
4. **Step 2: a search tree.** Gumbel AlphaZero-style search, made for a small number of simulations. It ships only if it beats step 1.
5. **A clock.** It gets 15 minutes per game for its own-turn decisions, like a ranked player.

Built so far: the guessed games, the lethal check, the clock, step 1 and the agent that runs them, all tested on a small toy game. Running them on real positions waits on the engine's Python link. Design: [docs/superpowers/specs/2026-11-21-lookahead-design.md](docs/superpowers/specs/2026-11-21-lookahead-design.md). Plan: [docs/superpowers/plans/2026-11-21-lookahead.md](docs/superpowers/plans/2026-11-21-lookahead.md).

## What you need

- macOS. Everything was built and tested on an Apple Silicon Mac.
- Python 3.12 or later, with [uv](https://docs.astral.sh/uv/).
- Rust (stable), for the engine.
- The .NET SDK, for the bridge.
- OPTCGSim 1.45b for Mac, for anything that runs through the simulator.

### Not in this repo

- **OPTCGSim itself.** It is someone else's program; get it from its own site.
- **The sim patcher.** The bridge runs in a patched copy of the sim, one that loads the bridge and sends nothing off the machine. The patcher isn't published, so `scripts/make_sim_copy.sh` won't work from a fresh clone.
- **`data/cards_dump.jsonl`**: the card and effect data, dumped from the sim by the bridge.
- **`data/card_text.jsonl`**: the official card text. Make it with `scripts/fetch_card_text.sh` (about 1 MB, one page a second from the official card list).
- **`runs/`**: checkpoints, saved games and reports.

The trainer and the engine both load the two data files, so neither runs without them. Some engine tests also replay saved games from `runs/`. For now, most of this repo is for reading: the code, the tests and the designs.

## Quick start

With the data files in `data/`. Python, from `python/`:

```bash
uv sync
uv run pytest
uv run pytest -m sim
```

The first `pytest` runs the unit tests. The second runs the real-sim tests and needs the patched sim in `sim/`.

Engine, from `engine/`:

```bash
cargo test --workspace --exclude optcg_app -q
./play.sh
```

`play.sh` builds and opens the test board, where you play the random bot on the Rust engine.

Training, play and reports, from the repo root (these need the patched sim):

```bash
scripts/train.sh --run rocks_v1 --max-hours 5
scripts/play.sh --run rocks_v1
scripts/report.sh --run rocks_v1
```

`play.sh` opens the sim's window to play Buggy against the latest Rocks AI. `report.sh` measures a run against a fixed baseline. The full guide, with every flag, the watchdog that stops bad runs, and resuming, is [docs/training-guide.md](docs/training-guide.md).

## Layout

```
bridge/        C# bridge that runs inside the sim
decks/         deck lists
docs/          roadmap.md, training-guide.md, designs (superpowers/specs/) and plans (superpowers/plans/)
engine/        Rust rules engine: crates/, docs/differences.md, reports/
python/        the AI: the optcg_ai package and its tests
scripts/       train, play, report, build the sim copy, fetch card text
lookahead_hidden_card_games/   the search survey
human_data_with_selfplay/      outline for a survey on mixing human games into self-play
```

Every piece was designed and planned in writing before it was built, then reviewed. `docs/superpowers/` holds those documents; the folder is named after the Claude Code workflow that produced them.

## Status and roadmap

Done:

- Self-play training for Rocks against Buggy, with a league and a watchdog.
- Playing against the AI in the sim's window, with those games feeding back into training.
- Reading the official card text, and learning from recorded ranked games.
- Engine milestones E1 (every Rocks and Buggy card, checked against 1,000 simulator games) and E2 (the test board).
- The look-ahead's first phase.

Next:

1. E3: the engine's Python link.
2. The look-ahead on real positions, then on in every game against a person, then the search tree.
3. Training on the engine instead of the sim.
4. Replays you can step back through and retry from any decision.
5. A game review that points out mistakes.
6. Luffy and Robin.

Details: [docs/roadmap.md](docs/roadmap.md).

## Credits

One Piece and the One Piece Card Game belong to their owners (Eiichiro Oda/Shueisha, Toei Animation, Bandai). OPTCGSim is a separate fan project by its own author. This project is not affiliated with or endorsed by any of them.
