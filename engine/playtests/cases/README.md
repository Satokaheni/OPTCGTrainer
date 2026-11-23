# Cases

A case keeps one moment of a test game that looked wrong, so the engine is checked against it on every run. It is one `.json` file in this folder. Other files, like this one, are skipped.

A case holds four things:

- `about`: what looked wrong, in plain words.
- `playtest`: the whole playtest file the moment came from.
- `at`: the number of moves made before the moment. A flag's `decision` is that number.
- `expect`: what the decision at that moment must offer, whoever decides. Each entry is one of:
  - `{"Offered": "label"}`: the option with this label is offered.
  - `{"NotOffered": "label"}`: no option has this label.
  - `{"AfterChoosing": {"label": "...", "log_has": "..."}}`: choosing the first option with this label makes a log line that contains `log_has`. The choice line itself, `You: label` or `Bot: label`, counts as a log line.

Labels match exactly, as the game words them.

## Making a case (Task 6)

1. Play on the test board and flag the odd moment. The game is saved in `engine/playtests/`.
2. Look at the moment with `optcg playtest --file <playtest file>`. It shows each flag's move: the options, both seats' cards and the log.
3. Copy the playtest file into a new case file here. Set `at` to the flag's move, and write `expect` as what the rules say should be true there. The case should fail before the fix.
4. Fix the engine, test first, until the case passes.

## Checking cases

`optcg playtest --check-cases` replays every case here and exits 1 if any fails. `cargo test -p optcg_play --test cases` does the same in the test run. A case whose file no longer replays, because the card data or the engine changed, fails too and says at which step.

A case replays the bot's own choices from its file. So a change to `RandomBot` makes every case fail, because the bot would choose differently.

Playtest files hold the game's seed, and with it every hidden card. Keep them in `engine/playtests/` and never in `runs/` or any training data.
