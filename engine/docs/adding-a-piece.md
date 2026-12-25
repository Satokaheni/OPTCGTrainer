# Adding an effect piece

A piece is one setting of the sim's card data, such as `effect.KOCard` or `proc.DonX`. A card is refused until the engine has every piece it uses (`optcg pieces` lists what is missing). This is the path of one piece from the sim's code to the board. Follow it in order, test first.

## 1. Read before you write

- Find every place the sim reads the setting in `GameplayLogicScript.cs` of the newest version, and follow the calls. Write down what it does, with the line: who it acts on, in which order, what it does with nothing to act on, which log line it writes, and which effects of other cards it starts.
- `CurrentPlayer()` is the player who is acting. The turn player is something else (`iPlayerTurn`).
- Read the rule in `data/rules/comprehensive_rules.txt`. The sim is right unless it breaks a basic rule of the game; that goes to Zach.
- A second model checks the text before anything is built.

## 2. The places a piece touches

| Kind of piece | Where |
|---|---|
| Every piece | `crates/cards/src/v3.rs`: a typed field in `Proc`, `Details`, `Target` or `Effect`, filled with `s.take("SimName")`, and the conversion test there. From that moment the cards that only lacked it are no longer refused, so do this step last in a merge, never alone. |
| `effect.*` | A function in the fitting file of `crates/core/src/effects/`, and one row in `order::FLAGS`, **in the sim's order** (`DoV3ActionStep`). `tests/effect_order.rs` checks the order against the line numbers of the decompiled 1.45a. Put the name into `ACTS`, or into `NEVER_ACTS` with a reason when it only pays or tidies up. |
| `proc.*`, a condition | `conditions_hold` in `effects/passives.rs`: it serves both the start of an ability and a passive in force. |
| `proc.*`, a trigger | `effects/procs.rs` and `effects/queue.rs`: when it is queued, for whom, in which order, and when [Once Per Turn] counts. |
| `details.*` | `can_use_step` in `effects/steps.rs`. |
| `target.*` | `effects/targets.rs`: who may be chosen, and the check again when the choice is made. |
| A mark that stays on a card | `CardState` in `state.rs`. Then **all** of these: cleared when the card moves (`land`), cleared at the right turn end (`rules/turn.rs`), carried by the seat copy (`relabel`, and the lists without `..` that make the compiler ask), and read in one place only (`Game::power`, `Game::cost`, `keywords.rs`). |
| A table from the sim | `crates/simfmt`: the import when the table shows the result, the export when the sim lists something new. |
| A question to the player | `crates/play/src/step.rs`: the button, the prompt and the pop-up in plain words. No key like `Choice.Draw2` may reach the screen. |
| A DON!! to pick | `Action::PickDon(DonSpot)` names a kind of DON!! (active or rested in a cost area, held or not, or given to a card), never a card. `effects/don_pick.rs` offers each kind while one is left, returns, rests, sets active or holds it; `ActiveEffect.dons` keeps the picks beside `picked`. The replay reads a click through the table's `don_cards` (`simfmt::from_sim_action_with`). A recording without `don_cards` can't say which DON!! a click names. |
| Another new kind of thing to pick (a Life card) | Stop. It needs its own design first: the option, the replay, the seat copy and the click on the board. |

## 3. Hidden cards

Ask of every piece: does it move, show or choose a card that one player can't see? A card put on Life or back in a deck, a pick from the other hand, a look at the top card. Then:

- say who knows the card before and after (`known` on the card),
- run `seat_copy.rs` and the view tests with it,
- and if it can tell a player something they shouldn't know, put the cards that use it into `engine/cards/held-back.txt` with the reason until that is settled.

## 4. Tests

1. A test with a real card and its own words, in the style of `tests/cards_blackbeard.rs`: the text above it, what is offered and what isn't, the result, and the case in which nothing happens.
2. The edges the sim's code shows: none to take, an empty deck or DON!! deck, a full field, the effect used in the opponent's turn, the card gone before its effect ends.
3. Together with what exists: negated, replaced by an "instead" effect, two at once.
4. See each test fail first, for the right reason.

## 5. Before it counts as done

- Every older recording replays with the same result.
- 2,000 random games with the cards it frees end without a crash.
- A reviewer on another model has no finding left.
- The freed cards are recorded on the newest sim, and `optcg-conform --tested-out` lists the ones that earned a place. A card that can't be shown goes to `cards-not-working.md` with the reason.
- The copy and its `target` folder are deleted.
