# A fresh AI, trained on our own engine — design

2026-12-19. Status: draft, checked by a builder, waiting for Zach's approval. This is part 3 of 4; it is designed while part 1 (`2026-12-19-any-deck-design.md`) is being finished.

## Why

- Zach: "if playing on our own engine is what makes it better lets finish the engine and design the new training in parallel".
- No AI of ours has ever played or faced Blackbeard, and today's nets only load with the old card list.
- The biggest gap to the strongest card game AIs is practice. Our longest run was about 46,000 games. The top three in the 2026 Pokémon card game AI contest used billions of self-play steps, and no look-ahead while playing.

## Goals

1. An AI that plays mono-black Blackbeard and Rocks well, trained from scratch by playing itself on our engine.
2. The same AI can take any legal deck, and gets better at a deck the more it trains on it.
3. It serves both the opponent on the board and the coach.
4. Every claim that it got stronger rests on a fixed test, decided beforehand.

## Non-goals

- No look-ahead teaching in the first stage.
- No cloud computer. Training runs on Zach's Mac.
- No copying of human moves. That made the AI worse twice.
- No language model. A frozen text model for card meanings is a later option (see "Later").

## Rules that hold

- **No hidden cards, ever,** in play or in training: not the other side's hand, either deck's order, or any face-down Life.
- **The AI doesn't get the opponent's exact deck list.** Today's does, in two places: the list itself is an input, and the trimming of pointless moves reads both lists. The new one sees the opponent's leader and the cards shown so far. Move trimming may use only what the seat can see. When that can't prove a move pointless, the move stays.
- **No training starts without Zach's go.** Every run over 30 minutes is put to Zach first, with its length.
- No git. Old builds and runs are deleted when nothing uses them.
- `python/`'s current nets, code paths and installed engine package keep working until the new AI replaces them.

## Approaches

| | What | Trade-off | |
|---|---|---|---|
| **A. Self-play first, look-ahead later** | Millions of fast games against itself and older versions. Once that levels off, rounds of learning from look-ahead. | Needs the fast data path built first. | **Chosen.** One look-ahead game costs about 400 plain ones, and both independent reads picked this. |
| B. Look-ahead in the loop from the start (AlphaZero style) | Every training move comes from look-ahead. | Very slow here. A contest team dropped it for that reason. | Dropped. |
| C. Carry the old nets over | Keep the Rocks net and teach it Blackbeard. | It knows one matchup and one old Buggy list, and sees the opponent's list. | Dropped, except as a yardstick. |

## The parts

### 1. Measure the speed first

A throwaway test, a few hours of work and under 30 minutes of running, answers one question: **how many decisions a second can this Mac train on?** It times three things apart:
- the engine playing many games at once and writing positions straight into number arrays in Rust;
- the net choosing moves in large batches, on the processor and on the graphics chip;
- the net learning from those positions.

It does this for three sizes of net: 2 layers of 128, 3 of 160 and 4 of 192. It runs with nothing else busy on the Mac.

**What a "decision" means in this document:** one new position that the AI both played and learned from, counted once, however many times learning goes over it. A frozen opponent's moves don't count. The speed is for the whole loop, with today's four learning passes.

| Result, all three together | What happens |
|---|---|
| 3,000 decisions a second or more | Go on. 1 billion decisions would take 4 days or less. |
| 1,000 to 3,000 | Go on with the smallest net, and tell Zach how long each stage will take. |
| Under 1,000 | Stop and bring it to Zach, with the choices: a smaller net, longer runs, or renting a computer. |

For scale: today's path manages about 1,600 a second on four cores, for playing only, with no learning. My guess is that the net on the graphics chip is the limit. The independent read expects the processor. The test decides.

### 2. The fast game player

- A new Rust piece plays many games side by side. For each decision it fills ready-made arrays: the cards in sight, the table's numbers and the legal moves. Python only runs the net and hands back the picks.
- It builds the position from the engine's seat view, after two changes. The view gains what it lacks today: attacker and defender, cards being shown, an effect's choices and source, put-back order, and used abilities. It loses the opponent's exact remaining list, which it carries today.
- Each game has its own random stream, so a game can be played again exactly from its seed and picks.
- **It is checked against the slow path:** for thousands of recorded positions, what the new piece writes must match the Python encoding wherever the two mean the same thing.
- **Two scrambling tests prove nothing hidden gets in.** One shuffles the opponent's hidden cards among themselves. The other replaces them with cards from outside their list, which catches a leak of the list. Both times the arrays and the moves on offer must stay exactly the same.

### 3. What the AI sees

The same kind of model as today: every visible card is one item, and every legal move gets a score. What changes:

| Today | New |
|---|---|
| A memorized number per card, meaningless for cards it never met | Text and stats are already read today. New: the memorized number becomes a small extra, blanked at random in half of training, so the AI has to rely on text and stats |
| The opponent's exact remaining deck list | The opponent's leader, and the cards shown so far |
| No memory of recent events | The last 16 public events, such as plays, attacks, blocks, counters and searches |
| Some effects in force are missing | "Can't attack", "On Play off", power set for the turn, and abilities already used this turn |
| One matchup | Each side's leader, and the AI's own full list |

Its size is whichever of the three the speed test supports. It gives two outputs, as today: a score per move, and the chance to win. The chance to win must be honest, since the coach depends on it: of positions rated 70%, about 70% should be won.

### 4. The training loop

- **PPO self-play,** with the existing learning code as the base.
- **Who it plays:** about 80% against its current self and 20% against older versions, picked more often the more it loses to them. Both seats, both decks and mirror matches.
- **Stage 1, one matchup:** Blackbeard (Zach's list) and Rocks. In half the games, each deck has up to 8 cards swapped for others real lists play, as far as those cards work. Otherwise the AI would simply learn Zach's 50 cards by heart.
- **Stage 2, more decks:** Zach's Buggy list, then popular lists as their cards work, then random legal decks. Stage 1's matchup stays in the mix, so it isn't forgotten.
- **A stage ends** at the first of these: it levels off, it reaches 1 billion decisions, or it reaches the time Zach approved.
- **"Levels off" means** the newest version wins under 52% of 2,000 games against its own version from 100 million decisions earlier, twice in a row, 50 million apart.
- **A hunter:** every 200 million decisions, a copy is trained for 20 million decisions only to beat the frozen AI. If it wins over 60% of 2,000 games, it joins the opponents.
- **A teaching round from look-ahead** can follow a stage that levelled off. First, 400 games of the AI with look-ahead against the AI without it, about 5 hours. The round goes ahead only if the low end of the 95% range is above 55%. Today's look-ahead deals the opponent from their real list, which breaks the rule above, so this waits until it can deal from a guessed list. Part 2 needs that same piece.
- **It can stop and go on at any point.** Everything needed is saved every 15 minutes. A crash, a full disk or a closed lid costs at most that.
- **It is a good guest on the Mac:** low priority, a limit on memory, and it pauses by itself when less than 15 GB is free.

### 5. How we know it's better

Fixed before training, and never trained on:

| Test | Measures | Limits |
|---|---|---|
| **A ladder:** a version is kept every 50 million decisions. Each new one plays 2,000 games against the versions from 50, 100 and 200 million earlier, and against the first one | Steady progress. Losing to an older version while beating a newer one shows it going in circles | Only says how it does against itself |
| **Old Rocks (B90) and new Rocks, each against the new Blackbeard,** 2,000 games on the same deals | An easy bar. The new Rocks has practiced this matchup and the old one never has | Passing proves little. Failing is serious |
| **Old Rocks and new Rocks, each against the old Buggy hunter,** 2,000 games on the same deals | A hard bar. It's the old one's home matchup | Reported, not a pass mark |
| **Win chances:** grouped by tens, the real win rate is within 5 points of the predicted one, on ladder games kept out of training | Whether it knows how it stands | The same is reported for ranked games and Zach's games, which matter more to the coach. There are too few for a pass mark yet |
| **The 16 expert positions** | Whether it finds what a strong player found | Read by hand. 16 is too few for a pass mark |
| **500 games against the random bot** | That nothing is broken: at least 99% wins | Old nets nearly pass this already |
| **Zach plays it** | The real goal | |

**When to stop early:** at 300 million decisions or later, training stops and the results go to Zach if both hold:
- the new Rocks fails the easy bar, meaning it isn't ahead of the old Rocks by more than twice the uncertainty;
- it has levelled off, as defined above.

If it fails the bar but is still improving, it goes on and is tested again every 100 million.

## What it needs from part 1

- Zach's Blackbeard and Rocks' cards working on the 1.46b list.
- A Python package built from the finished engine, installed beside the old one and not over it.
- Parts 1 and 2 of this design can be built while the deck builder is finished.

## Card text, which needs Zach's yes

The AI knows cards by their text, and our file stops before the newest set. Missing are OP18-080, which Zach's Blackbeard list runs four of, and OP18-047 and OP18-059 from the Buggy list, along with a couple of hundred others. We already have a script that reads the public official card list, about 63 pages at one a second, and sends nothing about Zach. **Approving this design approves running it once.** The result goes into a new file, so the old nets keep the one they were trained with. The word list is fixed when the net is built, so this comes first. A card the official list doesn't have yet gets its stats only, and is reported.

## Order

1. The card text, then the speed test once the Mac is quiet.
2. The fast game player and what the AI sees, with their checks.
3. The training loop, tried first on a tiny game count to prove it runs, stops and goes on.
4. **Zach's go**, with the measured speed and the expected length of stage 1.
5. Stage 1, then the tests, then Zach plays it.

## Built with pstack

Planned with superpowers, built with pstack's Feature playbook, as in part 1: **architect** for the Rust and Python interface, **benchmark-checklist** for the speed test, **interrogate** on a different model for reviews, and clean-up when each piece is done.

## Calls I made (Zach can change any)

- Self-play first, and no look-ahead until it levels off.
- Training from scratch, with no warm-up on the old look-ahead data. It is all Rocks against the old Buggy list, seen with the opponent's exact list.
- Blackbeard and Rocks first, and other decks only after that works.
- The AI doesn't know the opponent's list, and the practice decks vary by up to 8 cards so it can't learn Zach's by heart.
- The numbers for levelling off, stopping early, the hunter and the teaching round.

## Open for Zach, later

- **May training see both hands in AI-against-AI games?** Some strong card game AIs let the part that judges positions see everything while training, and never while playing. It often speeds learning up. Today's rule forbids it, so this design leaves it out.
- **Renting a computer,** if the Mac turns out too slow for many decks.

## Later

- Card meanings from a small frozen text model such as Qwen's, if cards the AI never trained on stay a weak spot.

## Left to the builder

- The array layout, the number of games side by side and the batch size.
- The learning settings. Start from today's.
- How the old net's weights move to the new card list for the yardstick.
- How the hunter is scheduled.
