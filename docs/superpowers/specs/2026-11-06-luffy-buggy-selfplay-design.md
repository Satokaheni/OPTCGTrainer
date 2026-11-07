# Self-play AI for OPTCGSim: milestone 1, Red/Green Luffy vs Buggy

Design agreed with Zach on 2026-11-06. Background research lives in `~/Work/optcg-recon/RECON.md` (with `notes/*.md`) and `~/Work/optcg-spike/SPIKE.md`.

## Intent

Zach plays the One Piece Card Game in OPTCGSim, a fan-made simulator, and wants to practice against an AI that gets better over time and plays the decks he'll actually meet.

Later, the same AI's judgment powers a game review of his losses: missed lethal, wrong aggression level, card X instead of Y, search picks, and mulligans.

The project trains one meta deck at a time against his Buggy list, on his Mac, and measures how long each deck takes.

## Goals for this milestone

1. **A bridge that drives the sim's own rules engine.** It runs inside a patched copy of OPTCGSim 1.44a, in solo mode, headless. At every real decision it reports:
   - the full game state;
   - the list of legal actions, built from the engine's own checks, so dead prompts like the Alvida one never appear;
   - the new log lines.

   It then executes the chosen action.
2. **A Python self-play trainer with one AI player (its own policy/value network) per deck.** The Luffy player (Red/Green Luffy OP13-001, `decks/luffy_rg.txt`) and the Buggy player (Zach's Buggy OP09-042, `decks/buggy_user.txt`) train against each other. The network architecture is deck-agnostic, so a later deck's player can start as a copy of an existing player.
3. **Information rules enforced in Python before anything reaches the network.**

   The acting side sees:
   - the board, both trashes, hand sizes, and its own hand;
   - opponent hand cards that are known: revealed or returned from a public zone, and not seen leaving since;
   - face-up life;
   - both decklists, as "rough deck knowledge".

   It never sees:
   - opponent hand cards that aren't known;
   - deck order;
   - face-down life.
4. **Progress tracking that says when the deck is done.** Done means:
   - each player's win rate, playing the other player's current version, against its own checkpoint from earlier (the plateau look-back) is at most 55% on two consecutive evaluations, and
   - the meta deck's win rate in self-play settles within ±5 points of its human matchup win rate against Buggy (Luffy: 60.8%).

   The human rates come from TCG Match Making's EB05 ranked data (5 Nov 2026), which Zach supplied; see "Deck order". Zach expected about 60/40 for Luffy, which matches. The trainer reports when both conditions hold; Zach decides when to stop.
5. **Timing.** Track wall-clock hours, games played, and games per hour.

## Deck order

Zach picked three decks that are all favored against his Buggy and that he struggles with, in this order:

1. Red/Green Luffy (OP13-001) — this milestone.
2. Rocks (OP17-039), Blue.
3. Green/Yellow Nico Robin (EB05-010).

Each deck's player starts as a copy of the Luffy player. The Buggy player keeps training against earlier opponents. Lists are in `~/Work/optcg-recon/decks/eb05-meta/` (files 01, 02 and 11).

Expected self-play win rate for each matchup comes from TCG Match Making's EB05 ranked matchup chart (5 Nov 2026, supplied by Zach), as the meta deck's win rate against OP09 Buggy:

| Matchup | Meta deck | Buggy |
| --- | --- | --- |
| OP13 Luffy vs Buggy | 60.8% | 39.2% |
| OP17-039 Rocks vs Buggy | 45.3% | 54.7% |
| EB05-010 Robin vs Buggy | 58.7% | 41.3% |

Notes on these numbers:

- Zach thought all three were favored against Buggy. The chart agrees for Luffy and Robin, but shows Rocks slightly Buggy-favored. Rocks stays in the order because Zach struggles with it in practice.
- They come from human games with mixed pilot skill. They're a sanity band (±5 points), not a target to force.

The trainer takes the deck pair and the expected rate as configuration, so moving to the next deck is a config change plus a warm start, not new code.

## Non-goals for this milestone

- Playing the AI yourself in a window, with the AI's hand hidden in the UI (milestone 2).
- The game review / judge, including mulligan judging (milestone 3). Mulligans and go-first/second are decisions the AI makes now, so its value estimates for them exist when the judge is built.
- The other nine meta decks.
- Look-ahead search (AlphaZero-style). The engine has no mid-turn save/restore, so this is deferred.
- Rule-bug patches beyond what the legal-move list naturally avoids.

## Anti-goals

- **Leaking hidden information to the network.** A model that peeks learns lines that fail in real games.
- **Touching Zach's real install or data.** The originals in `~/Downloads/1.44a_Mac` and `~/Library/Application Support/com.Batsu.OPTCGSim` are read-only to this project.
- **Sending anything to the sim's developer.** The match upload, analytics, and moderation reports stay disabled in the patched copy.
- **Silent wrong training.** Illegal or no-op actions, stuck games, or crashed workers must show up as counted, reported events, never as quietly bad data.

## Constraints

- macOS on Apple M3 with 8 cores and 16 GB. The sim runs only on Mac or Windows, so training runs on this Mac.
- Measured throughput: one headless copy ran about 380 frames per second. Four copies used most of the CPU.
- The sim's rules advance once per frame. A legal-move bot needs an estimated 10 to 20 times fewer steps per game than the random clicker did.
- OPTCGSim 1.44a: Unity 6000.0.58f2, Mono.
- BepInEx doesn't load on this build, so the bridge goes in by patching `Assembly-CSharp.dll` in a copy with Mono.Cecil, as the spike proved.
- Sim updates arrive about monthly. The patcher must fail loudly if a method it patches has changed.

## Decisions made

- One meta deck at a time, starting with Red/Green Luffy vs Buggy, both sides learned by self-play.
- One player (network) per deck, not one shared network. Zach chose this to avoid diluting what each player learns. Two refinements were agreed:
  - A new deck's player starts as a copy of an existing player.
  - The Buggy player keeps playing decks it has already faced while it learns new matchups, so it doesn't forget them.

  The Buggy player is also the judge's brain for reviewing Zach's Buggy play.
- Training runs on Zach's Mac and can be stopped and resumed at any time.
- Review comes after the AI works, because the judge uses the AI's evaluation.

## Left to the builder

- Network size and architecture details, and PPO hyperparameters (sensible defaults, configurable).
- How main-phase legality is computed: engine predicates, or select-then-read-buttons-then-cancel probing.
- Inference batching and device (CPU or MPS).
