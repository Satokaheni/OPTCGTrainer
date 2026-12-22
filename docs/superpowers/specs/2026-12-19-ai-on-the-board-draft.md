# The AI on the board — draft

Status: approved by Zach on 2026-12-22 ("The design looks good"). Building waits for the engine work Zach put first: every card and the deck builder.

2026-12-19. Approved since 2026-12-22. Written while Zach was away. Nothing here is built. Where it says "decided", I chose under Zach's "make your own decisions using pstack" (2026-12-19), and Zach can change it. It is part 2 of 4; part 1 is `2026-12-19-any-deck-design.md`.

## What you would get

- You play your Blackbeard deck on your board against Rocks, and Rocks thinks ahead.
- You can give the AI any saved deck whose cards work. A deck it wasn't trained on says "not trained on this deck" and plays weaker.
- After a game, the board lists the turns where you had a certain win and didn't take it, and lets you play on from there.

## Why this comes before training

The board, the link to the AI and the missed-win check don't depend on how strong the AI is. Part 3 then makes it stronger without changing the board.

## How to connect the AI

| | What | Trade-off |
|---|---|---|
| **A. A helper program (my pick, and the independent read's)** | The board starts the Python AI we already have and talks to it. | All the tested search code is reused. The board must wait for it without freezing, and cope if it stops. |
| B. Rewrite the AI in Rust | Net and search inside the app. | One program, probably faster. But part 3 retrains the nets and may change the search, so we could port something we then replace. |
| C. Net in Rust, search rewritten | Half of each. | Most of B's work, and two versions of the search to keep the same. |

Port to Rust later, and only if measured speed calls for it.

## What has to be true

1. **The AI sees only its own side.** The board sends it what its seat can see, never the full table.
2. **The board never freezes.** The AI thinks in the background, with a clock like a ranked game's. If the helper stops or runs out of time, the AI plays its net's first choice and the game goes on.
3. **Saved games still open.** Today a saved game checks that the bot would make the same pick again. A thinking AI won't, so its moves are trusted as saved. Old games keep today's check.
4. **Rocks still plays like Rocks after the move to the new card list.** The nets load only with the card list they learned on, so their numbers are carried over card by card. Proof: on positions that use only old cards, the old and new nets give the same answers.
5. **The AI and the board use the same card list and the same engine build,** and the game doesn't start if they differ.

## The missed-win check

- The engine can already answer "can this side win this turn, whatever the other side does?". The check asks it at each of your main decisions.
- **It can't use hidden cards.** A win that only worked because of what the opponent really held isn't a miss. So it asks the question on many re-dealt hands, and reports a miss only when you won in all of them.
- It needs no training, so its answers can be trusted from the first day. When the search runs out of room, it says nothing rather than guess.

## Test first, before any board work

1. **Does Rocks' search still work when it guesses your side badly?** To think ahead, Rocks needs something to play your side. No net has ever seen Blackbeard, so until part 3 that will be a poor stand-in.
   - The test: deals Rocks has played before, with two poor stand-ins, 100 games each: one never trained, one lightly trained. The setup and the pass rule are in `runs/weak_guess/README.md`.
   - If the search still helps with both, part 2 ships with it on. If it helps with neither, part 2 ships with the net alone, and search comes with part 3.
   - **Done on 2026-12-19: the search helps with both.** The hunter won 19 of 100 without search, 4 with the untrained stand-in and 9 with the lightly trained one. So part 2 ships with the search on.
   - Not covered: the search knew the other side's real deck list, and the deck was the old Buggy one. Test it again with a guessed list, and against Blackbeard.
2. **Rocks with the carried-over net against a Blackbeard deck,** once part 1's cards work: win rate against the random bot, and seconds per decision.

## Decided while Zach was away

| Question | Decision | Why |
|---|---|---|
| May the AI know Zach's exact deck list? | No. It guesses from typical lists for that leader and from the cards it has seen. | A person across the table doesn't know it either, and the AI may use only what its seat can see. The independent read said the same. |
| Where do the typical lists come from? | The ranked replays first, then the sim's and Zach's other saved decks. Never the deck being played against it. | The daily collection now takes Blackbeard games, so real lists will build up. |
| How long may Rocks think? | A ranked clock, 15 minutes a game, with the board's bot speed as a faster setting. | The search already has this clock, and it is what Zach faces online. |
| Where do missed wins show? | A line on the end screen with the count, which opens the replay at each one. | The replay already plays on from any move, so a missed win can be tried at once. |

The search test above is done. Building waits for Zach's approval of this design, and for the engine work, which Zach put first: every card and the deck builder.

## What will probably go wrong

- The search plays badly against Blackbeard until part 3, because it imagines your side wrongly.
- Old assumptions surface: the code names its two sides "Rocks" and "Buggy" throughout.
- The helper is left running after the board closes.
