# Card text, battle marks, and learning from Zach's games

Design agreed with Zach on 2026-11-07, after his first play batch. It changes milestone 2 (`2026-11-07-play-vs-rocks-ai-design.md`) and the network from milestone 1 (`2026-11-06-rocks-buggy-selfplay-design.md`). Both AIs are then trained again from scratch.

## Intent

Zach beat the Rocks AI 6-0 (3 going first, 3 going second). Both ways his games trained the AIs made them worse:

- **Rocks** took one PPO step after each game. It lost every game, so each step pushed down every move it made, good ones included. Afterwards the self-play Buggy beat it 47.5% of the time, up from about 11%.
- **Buggy** copied his 295 decisions (19 small steps, starting from an optimizer with no saved state) and fell from about 11% to 0% against Rocks. His saved decisions were checked and are correct: read from his side, hidden info kept, and each pick is the card he used. The damage came from the direction of the copy, not its size:

| Buggy (200 games each vs Rocks at update 127) | Wins |
| --- | --- |
| Before copying | ~11% |
| Random change of the same size as the copy | 7% |
| A quarter of the way along the copy | 9% |
| Halfway | 2% |
| Full copy | 0% |

  The copy made Buggy close to random instead of more like him. The chance it gave its favourite move on his decisions fell from 73% to 46%.

The root cause is what the network can see. For each card it gets type, colour, cost, power, counter and ten keyword flags (Blocker, Rush, On Play, ...), plus a learned per-card vector. It never sees what a card does. Two things in his games show this:

- **Alvida (EB05-021), the Buggy deck's key card.** Self-play Buggy avoids it. Where Zach took Alvida from a search (6 of 6) or played it (9 of 10), Buggy gave it 3-4%; a random pick would be 19%. At counter discards it would throw Alvida away about 17% of the time; Zach never did (0 of 11).
- **Charlotte Linlin's (OP17-049) "+1000 during this battle".** When Zach attacked a Rocks character, Rocks gave the boost to its leader, which wasn't in the battle (2 of 2 uses). The network gets the attacker's and defender's power as two numbers, but nothing marks which card is in the battle.

Zach, in his words: "The AI needs to read the card text. The card text of the on play and everything it does is some of the most important part of each card. Without reading the card text it can never learn what each card does and why it's good." His example: attacking with Alvida, he negates Kyo (OP17-045) first, because Kyo protects every Rocks character from removal. Only then does Gravity Blade Raging Tiger (OP06-058) remove Linlin and Newgate. On battles: "it knows what's being targeted and by who so it can weigh if it's worth saving or letting go of."

## Goals

1. The AI reads every card's official English text, with name, types, effect and trigger kept apart.
2. Each card is marked if it is attacking, being attacked, or the source or target of the effect being resolved.
3. Both AIs train from scratch with these inputs, in a new run.
4. Zach's games teach the AIs without damaging them.
5. Reports separate one change from another, and they check the specific failures above.

## Non-goals

- Look-ahead search, shaped rewards, or removing pointless options. These are fixes for Rocks's misplays, and Zach decides on them after this round.
- The replay-from-mistakes milestone and the judge.
- Training the Luffy and Robin decks. The saved text covers their cards, but nothing else is done for them now.
- Training on his old OPTCGSim logs or on videos.
- A pre-trained language model.

## Anti-goals (failures even if everything runs)

- Any card text that lets a seat learn something it couldn't see: an unknown card in the opponent's hand must stay textless.
- Copying Zach makes Buggy more random or weaker, as in the first batch.
- Rocks learning from one game at a time again.
- The official text and the sim quietly disagreeing about what a card does.
- Anything leaving the Mac. The only network traffic is reading the official card list.

## Standing constraints

- No git: don't commit and don't ask about merging.
- Read-only: `~/Downloads/1.44a_Mac`, `~/Downloads/1.45a_Mac`, `~/Library/Application Support/com.Batsu.OPTCGSim`.
- The AI never sees his hand, deck order or face-down life, including in training data.
- Training runs on his Mac. Disk stays bounded.
- Halt loop: halt, fix test-first, restore the last clean checkpoint, relaunch in the background. A restart needs a code change.
- Report to Zach before any overnight self-play.
- Design questions go to him one at a time.

## Decided by Zach

- **The source of card text:** the official card list (en.onepiece-cardgame.com/cardlist) if it has the exact text, and it does for all 30 cards in both decks, with the current errata. Otherwise the sim's effect data would have been used.
- **How it's read:** a word-by-word reader the network learns along with the game, not a pre-trained language model. Text or embeddings, "whichever is easier for the neural network to make decisions".
- **Separate fields:** types are kept apart from the effect ("each card has a type but may not have an effect").
- **Battle marks:** the AI must see what is being targeted and by whom.
- **Training:** start both AIs over, rather than continuing from update 127.
- **Rocks during a play session:** it stays the same version for all the session's games. His games join its self-play training afterwards.
- **Buggy learns from him** ("since I'm beating rocks and it's not"), gently and with checks.
- **The you bot:** it stays out of Rocks's training until it wins against Rocks at least as often as Buggy does.

## Card text

Save the official card list once to `data/card_text.jsonl`, one line per card: card number, name, types, attribute, effect text and trigger text. Cover every card in the sim's card database (2,940), fetched slowly (about one request per second), so later decks are covered. A command refetches when new sets come out.

- The official site shows parallel-art printings with a `_p1`-style suffix and the same text; these map to the base number.
- Cards in the sim's database that the site lacks are listed in the fetch output and get no text.
- Checked in a browser: `?freewords=<card number>` returns the card. Each card is a `dl.modalCol` with `id` set to the card number, and the effect text is in `.text`.

**The cross-check against the sim (my call).** For each card in both decks, an automated comparison between the official text and the sim's own effect data (`actionV3s` / `cardActions` in `data/cards_dump.jsonl`) checks:

- the timing tags present: On Play, When Attacking, Activate: Main, Main, Counter, Trigger, On K.O., Blocker, Rush, Once Per Turn, On Your Opponent's Attack;
- the main numbers: cards drawn, cost limits, power changes.

Mismatches go into the training report for Zach and don't block anything. Alvida matches: draw 2, play a Cross Guild character with cost 8 or less, no more characters this turn, and When Attacking negate.

## Reading the text

Each card is read in separate parts:

- **name**;
- **types**, which every card has (for example Cross Guild);
- **effect**, which may be empty: a card with no effect gets an explicit "no effect" marker;
- **trigger**, which may be empty.

**Words.** The text is lower-cased and split into words and punctuation.

- Bracketed timing tags are one word each, for example `[On Play]`, `[When Attacking]`, `[Activate: Main]`, `[Once Per Turn]`, `[Counter]`, `[Trigger]`, `[On Your Opponent's Attack]`, `[Rush: Character]`.
- `{Type}` references inside the text use the same vocabulary as the card's own types. That way the AI can match Alvida's "{Cross Guild} type Character" with a card whose type is Cross Guild.
- `[Card Name]` references use the same vocabulary as card names, for example "your Leader is [Buggy]" or "your [Rocks.D.Xebec]".

**Numbers** become a number word plus their exact value on a scale that keeps their size: cost 8 is 8/10, power 3000 is 3000/10000, and "2 cards" is 2/10. So "cost 8 or less" and "cost 5 or less" stay different. A plus or minus sign is its own word.

**The reader (my call).** A small transformer over a card's words, the same width as the main network, two layers. Its output is pooled into one vector per card and added to each card token, next to the existing per-card vector, the printed stats and the zone. The per-card vector stays, so the AI can still learn quirks the text doesn't capture. Text never changes, so the reader runs once per distinct card in a batch, not once per token.

**Which cards carry text.** Every token that has a card number:

- leaders, characters and stages;
- his own hand;
- both trashes and face-up life;
- known cards in the opponent's hand;
- the deck pools (cards still to come);
- search and reveal results, and effect choices.

Hidden cards have no number and so no text, the same as now.

## Battle marks

Per-card flags on the tokens:

- **attacking**;
- **being attacked**, meaning the current attack's target;
- **source of the effect being resolved**, already known from the state's `effect.card`;
- **target of the effect being resolved**, when the engine exposes it.

The last one covers cases like Kyo's prompt: "If one of your Characters would be removed... trash 2 cards instead". The AI needs to know which character is about to go. The bridge's `StateWriter.Effect` currently sends only the source card and step. The builder checks whether the engine exposes pending targets. If it doesn't, the builder reports that back, and the first three flags ship regardless. The existing attacker/defender power scalars stay.

Negated cards already show as negated (`silenced`). Every card Alvida negated in his games (Kyo, Newgate, Linlin, Captain John) shows that way, so the AI can see when Kyo's protection is down.

## Starting over

- New run `rocks_v2`, with both players trained from random weights and no warm start. `rocks_v1` stays on disk for comparison. Zach is asked before any of it is deleted.
- His 295 decisions from the first batch are re-encoded with the new inputs and used for Buggy's pull and the you bot. Rocks's side of those games came from the old network, so it is not used for training.
- **The first run has a fixed budget (my call).** It stops after 12,400 games or 5 hours, whichever comes first, then produces the training report. It never continues on its own.
  - "Today's level" means both of these, measured in that report: the new Buggy wins at least 11% against `rocks_v1` Rocks at 127, and the new Rocks wins at least 89% against `rocks_v1` Buggy at 127.
  - If either is missed, the report says so and Zach decides whether to train on.
  - The report plays the new networks against the old ones, so `rocks_v1` checkpoints must stay loadable with the inputs they were trained on. The old encoding is kept for them.

## How his games train the AIs

**During a play session, Rocks and Buggy don't change at all.**

- The per-game Rocks step goes, and so does copying into Buggy after the session.
- His game record keeps what PPO needs later from Rocks's side: at each Rocks decision, the probability of the move it played and its value estimate. Only what Rocks could see is kept.
- After the batch, the you bot copies all his decisions, with each decision shown a few times. Then it is measured against the current Rocks and goes into Rocks's training only if it wins at least as often as Buggy does.

**Rocks in training (my call).** His saved games join PPO updates as extra Rocks trajectories for the 10 updates after the session that played them, next to the self-play games. They are then retired from training but kept on disk. After that, Rocks has moved too far from the version that played them for PPO to use them.

**Buggy in training.**

- Copying happens only inside self-play PPO updates, never as copy-only steps. The fresh games in the same update keep Buggy playing well: 64 games, about 4,000 Buggy decisions.
- Only his decisions with more than one option count.
- *(My call:)* The weight on the copy defaults to 0.1, not 1.0. The amount per update is about one pass over his decisions, not the current quarter of every minibatch, which works out to about 10 passes per update.
- **Tripwire (my call).** While copying is on, the watchdog stops the run with the reason "copying Zach is hurting Buggy" on either of two signals:
  - **From the first eval:** how sure Buggy is on its own self-play decisions (its average chance on its favourite move) falls more than 10 points below its best so far. This is the failure the first batch showed.
  - **From update 50:** `improve_buggy` (Buggy against its own version from 50 updates earlier) is below 0.5 by more than noise on two evals in a row. Before update 50 there is nothing to compare against.
- **After the tripwire fires (my call),** the run stays stopped and Claude reports the numbers to Zach. There is no automatic relaunch: the fix is a setting (a lower weight, or copying off), not a code change, and the checkpoints since the drop aren't clean in the sense that matters. Zach and Claude pick the restart point together.

**The you bot (my call on how it starts).** At the end of each play session it starts from the current Buggy and copies all his decisions, with each one shown a few times. It is then measured against the current Rocks, 200 games, the same way as Buggy. It plays 20% of Rocks's training games (`you_prob 0.2`), but only once admitted. In `rocks_v2` the first check comes after his next session, never at update 0 against untrained players. Starting from Buggy is safe here, because the check keeps a damaged copy out of Rocks's training.

## Reports

**After a play session:**

- his record, split by going first and second;
- how often the you bot picked his move on the new games, before training on them;
- the you bot's win rate against Rocks, and whether it was admitted.

Rocks and Buggy are unchanged, so there's no before and after for them.

**After a training run**, before he plays again and before any overnight run:

- **Self-play:** Rocks's self-play win rate against the expected 45.3%.
- **New against old,** each with a ±95% range: the new Buggy against `rocks_v1` Rocks at 127, and the new Rocks against `rocks_v1` Buggy at 127. Old against old was about 11% for Buggy.
- **Misplay counts** on a sample of self-play games, next to the same counts for `rocks_v1` and for his games:
  - DON put on a card that already attacked;
  - DON put on a character played that turn;
  - an attack into higher power;
  - a counter that couldn't stop the hit;
  - a "during this battle" boost given to a card that isn't in the battle;
  - a removal effect aimed at a Rocks character while Kyo is on the field and not negated.
- **The Alvida check:**
  - in self-play, when Alvida is on offer from a search or a play, how often Buggy takes it;
  - in self-play, how often Buggy discards Alvida;
  - on his decisions where he took Alvida, the chance Buggy gives it.

  The first two are the measure (my call): they come from games Buggy hasn't trained on. The third uses his 15 Alvida decisions, which Buggy is pulled toward about once per update, so a high number could just be memory. It is shown labelled as trained-on.
- **How sure Buggy is:** its average chance on its favourite move in self-play. It must not collapse the way the copy did.
- **The card-text cross-check** mismatches.

## Success for this round

- The new Buggy beats the old Rocks more often than the old Buggy did (11%).
- The misplay counts are lower than `rocks_v1`'s.
- In self-play, Buggy takes Alvida from searches and plays far more often, and discards it far less, than `rocks_v1` Buggy does, measured on the same kind of sample.
- Then Zach plays the next batch against the new Rocks.

The milestone's own finish line is unchanged: a plateau, and Rocks's self-play win rate within ±0.05 of 0.453.

## Left to the builder

- The tokenizer, the number scaling, the reader's exact shape and the caching.
- How the fetch is done, and its retry and backoff.
- Metric plumbing and the file layout of the report.
- Tests (test-first, as always).
- Updating the README and `docs/roadmap.md`.
