# Play Buggy Against the Rocks AI Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** Zach plays his Buggy list against the latest Rocks AI in a window of the patched sim. After every game, Rocks takes a training step and Buggy learns to imitate his decisions. A "you" bot that copies him joins Rocks's self-play opponents.

**Architecture:** The windowed sim copy gets a human-seat mode:
- The bridge plays only the Rocks seat, pacing its moves about 1 second apart.
- The bridge hides what a real game hides.
- Two patched input hooks let the bridge record Zach's clicks as actions from its own legal-action list.

A new Python play session drives one game at a time and updates Rocks, Buggy and the "you" bot after each game. It shows his record and writes a report after the batch. The trainer gains an imitation term for Buggy and the "you" bot as a league opponent.

**Tech Stack:** C# (bridge, Mono.Cecil patcher), Unity 6000.0.58f2 (OPTCGSim 1.45a), Python 3 + PyTorch + asyncio, pytest (marker `sim` for tests that launch the sim, new marker `window` for tests that need a visible window).

**Spec:** `docs/superpowers/specs/2026-11-07-play-vs-rocks-ai-design.md`. Context: `docs/roadmap.md`, `README.md`, and the milestone 1 spec `docs/superpowers/specs/2026-11-06-rocks-buggy-selfplay-design.md`.

## Global Constraints

- **No git.** Zach has no repo for this project. Don't commit and don't ask about merging; no task has a commit step.
- **Nothing leaves the Mac.** The patched copy keeps every sender disabled, including 1.45a's `ReplayEvidenceJournal` and `OPBountyMatchDelivery`.
- **The Rocks AI never sees Zach's hand, deck order or face-down life.** This covers its decisions and the data it trains on, using the same info filter (`build_view`) as milestone 1.
- **Imitation uses only what Zach could see.** Imitation examples (for Buggy and the "you" bot) use `build_view` from Zach's seat.
- **Decks.** Zach plays `decks/buggy_user.txt`; the AI plays `decks/rocks.txt`.
- **Zach is always seat 0** (`deck_a`). Plan decision: the solo-mode rendering is centered on `Lps_Players[0]`.
- **AI pace.** `ai_delay_ms = 1000`: about 1 second between AI moves.
- **Batch and turn order.** A batch is 6 games (`games = 6`). Going first alternates, starting with Zach first in game 1.
- **Mulligans.** Zach makes his own; the AI makes its own.
- **Broken games.** A broken game (bridge stall, unmatched input, crash, disconnect) is dropped: not trained on and not saved, but logged, and he is told. Two broken games in a row end the session.
- **Concession.** A concession by Zach is a normal loss and is trained on.
- **Opponent.** He always faces the latest Rocks weights. The session refuses to start while `runs/<run>/halt.json` exists (milestone 1's no-fix-no-restart rule).
- **Card database.** Stays the 1.44a dump (`data/cards_dump.jsonl`), for stable card indices.
- **Training defaults (plan values, adjustable later):**

  | Setting | Value |
  | --- | --- |
  | `imitation_coef` | 1.0 |
  | `you_prob` | 0.2 |
  | `buggy_bc_steps` | 200 |
  | `you_bc_steps` | 400 |
  | `bc_batch` | 256 |
  | `measure_games` | 100 |

- **Test commands** run from `python/` with `.venv/bin/python -m pytest`. Sim tests need `-m sim` (window tests: `-m "sim and window"`) and a sim copy rebuilt with `scripts/make_sim_copy.sh` after any change under `bridge/` or `patcher/`.

## Review Focus

1. **Hidden cards leaking through the UI.** Hovering a Rocks hand card, the on-screen game log (Rocks's draws and searches), or the life/deck peek buttons can show what a real game hides. Expected: none of these reveal Rocks's hidden cards. Covered in Task 2.
2. **Zach mid-selection when the bridge probes.** He clicks a card and pauses before pressing Deploy. The main-phase probe must not cancel his selection, and the recorder must still see one `deploy`. Covered in Task 3.
3. **Passes and prompts.** No block, no counter, trigger declined, mulligan keep/redraw, and confirmation dialogs (end turn, counter, DON) must each record as one listed action. Covered in Task 3.
4. **Concession and closing the window.** Conceding is a recorded loss and is trained on. Closing the sim window mid-game is a broken game: dropped, nothing trained or saved, and the session ends cleanly. Covered in Task 8.
5. **Very short games.** A game where Rocks made only one or two decisions (Zach concedes on turn 2) must give a finite Rocks update (no NaN from normalizing one advantage). Covered in Task 8.

---

### Task 1: Risk test 1: one human seat in solo mode

**Question:** Can Zach act on seat 0 through the normal UI while the bridge plays seat 1? Does the board stay drawn from seat 0's side during both players' turns?

**Files:**
- Modify: `bridge/BridgeArgs.cs`: flags `-optcgHumanSeat <int>`, `-optcgScriptedHuman <seed>` (test only), `-optcgScreenshots <dir>` (test only).
- Modify: `bridge/GameDriver.cs`: when `actor == HumanSeat`, send nothing and perform nothing. The scripted human, when set, plays that seat instead, one input per frame.
- Modify: `bridge/ActionExecutor.cs`: add `IEnumerable<System.Action> Steps(GameplayLogicScript gls, GameAction a)`, the same inputs as `Execute` split into one call per input. `Execute` runs all steps.
- Create: `bridge/ViewCheck.cs`: `static bool Seat0AtBottom(GameplayLogicScript gls)`. True when every seat-0 hand card's `Camera.main.WorldToScreenPoint` y is below `Screen.height / 2` and every seat-1 hand card's is above. Logged once per turn as `[optcg] view turn=<n> seat0_bottom=<bool>`; with `-optcgScreenshots`, one `ScreenCapture.CaptureScreenshot` per turn.
- Modify: `python/optcg_ai/workers.py`: `launch(app, port, worker, log_dir, extra_args=None, windowed: bool = False)`. Windowed drops `-batchmode -nographics` and adds `-screen-fullscreen 0 -screen-width 1600 -screen-height 900`.
- Modify: `python/pyproject.toml` (or `pytest.ini`): register marker `window` and deselect it by default, as `sim` is.
- Test: `python/tests/sim/test_human_seat.py`

**Interfaces:**
- Produces: `BridgeArgs.HumanSeat: int?`, `BridgeArgs.ScriptedHumanSeed: int?`, `BridgeArgs.ScreenshotDir: string`, `ActionExecutor.Steps(...)`, `launch(..., windowed=...)`.

- [ ] **Step 1: Write the failing sim tests**

```python
@pytest.mark.sim
def test_bridge_never_asks_for_the_human_seat():
    result = run_games(RandomPolicy, n_games=4, workers=2,
                       extra_args=["-optcgHumanSeat", "0", "-optcgScriptedHuman", "7", "-optcgMaxDecisions", "1500"])
    assert len(result.ends) == 4 and result.aborts == []
    assert result.decisions and all(d.actor == 1 for d in result.decisions)

@pytest.mark.sim
@pytest.mark.window
def test_board_stays_on_the_human_side(tmp_path):
    run_games(RandomPolicy, n_games=2, workers=1, windowed=True, log_dir=tmp_path,
              extra_args=["-optcgHumanSeat", "0", "-optcgScriptedHuman", "7", "-optcgScreenshots", str(tmp_path)])
    views = re.findall(r"seat0_bottom=(\w+)", (tmp_path / "worker0.log").read_text())
    assert views and set(views) == {"True"}
```

`run_games` in `tests/sim/conftest.py` gains a `windowed: bool = False` passthrough to `WorkerPool` and `launch`.

- [ ] **Step 2: Run them and see them fail**

Run: `.venv/bin/python -m pytest -m "sim" tests/sim/test_human_seat.py -v` (and `-m "sim and window"` for the second).
Expected: FAIL. Decisions arrive for actor 0, and the flags are unknown.

- [ ] **Step 3: Implement the flags, the human-seat skip, `Steps`, `ViewCheck`, and windowed launch**

Rebuild with `scripts/make_sim_copy.sh`.

- [ ] **Step 4: Run both tests and the existing sim suite**

Run: `.venv/bin/python -m pytest -m sim tests/sim -q`, then `-m "sim and window" tests/sim/test_human_seat.py`.
Expected: all pass. Then look at two screenshots (one per player's turn) and confirm seat 0's hand is at the bottom.

- [ ] **Step 5: Stop point**

If `seat0_bottom` is ever False, or the engine refuses seat-0 input in solo mode, stop and report to Zach with the screenshots. The design says so. Otherwise, write a ledger entry, `Risk 1: passed — <evidence>`, in `docs/superpowers/plans/2026-11-07-play-vs-rocks-ai-ledger.md`.

---

### Task 2: Risk test 2: hide what a real game hides

**Question:** Can the windowed copy show Zach only what a real game shows, without changing engine state?

What must stay hidden: Rocks's hand, both life piles' face-down cards, both decks, Rocks's hidden draws and searches in the on-screen log, the hover preview of hidden cards, and the peek and deck-view buttons for hidden zones.

**Files:**
- Create: `bridge/HiddenView.cs`: a MonoBehaviour added in human-seat mode. In `LateUpdate` it forces card-back rendering for hidden cards. It only touches visuals: no `LiveCard` field and no engine list. It blocks the large preview for hidden cards, masks hidden seat-1 card names in the displayed log text, and deactivates `PeekOppLife`, `PeekMyLife` and the opponent `ShowFullDeck` buttons. A card stays shown when the engine marks it public (`bFaceUp || bForcedFaceUp`, or on the field or in the trash).
- Modify: `bridge/StateWriter.cs`: with `-optcgDebugView`, each decision's state includes a `"view"` object. Test only. Its fields:
  - `faces_shown`: the uids drawn face up;
  - `log_text`: the displayed log text;
  - `preview_reveals`: the uids whose hover preview would show a face, found by triggering the preview on each hidden card and closing it;
  - `buttons`: the active button types.
- Modify: `bridge/BridgeArgs.cs`: `-optcgDebugView`.
- Test: `python/tests/sim/test_hidden_view.py`

**Interfaces:**
- Consumes: Task 1's `HumanSeat` and windowed launch.
- Produces: `HiddenView` (no public API). Debug state fields `view.faces_shown` and `view.log_text`.

- [ ] **Step 1: Write the failing window test**

```python
@pytest.mark.sim
@pytest.mark.window
def test_zach_sees_only_what_a_real_game_shows():
    result = run_games(RandomPolicy, n_games=2, workers=1, windowed=True,
                       extra_args=["-optcgHumanSeat", "0", "-optcgScriptedHuman", "3", "-optcgDebugView"])
    tracker_by_game = replay_trackers(result)  # RevealTracker fed each game's logs in order
    for d in result.decisions:
        seen = build_view(d.state, 0, tracker_by_game[d.game][d.step], DECKS_BY_GAME[d.game])
        hidden = hidden_uids_for_seat0(d.state, seen)  # Rocks hand, both decks, face-down life
        assert not hidden & set(d.state["view"]["faces_shown"])
        assert not hidden & set(d.state["view"]["preview_reveals"])
        assert not mentions_hidden_cards(d.state["view"]["log_text"], d.state, seen)
        assert not {"PeekOppLife", "PeekMyLife"} & set(d.state["view"]["buttons"])
```

Helpers `replay_trackers`, `hidden_uids_for_seat0` and `mentions_hidden_cards` live in the test file. They use `optcg_ai.infofilter` and `optcg_ai.reveals`, so "hidden" means exactly what the info filter hides from seat 0.

- [ ] **Step 2: Run it and see it fail**

Run: `.venv/bin/python -m pytest -m "sim and window" tests/sim/test_hidden_view.py -v`
Expected: FAIL. Rocks's hand cards appear in `faces_shown`, because solo mode draws both hands face up.

- [ ] **Step 3: Implement `HiddenView` and the debug view fields; rebuild the copy**

- [ ] **Step 4: Run it, then check hiding didn't change the rules**

Run the window test.
Expected: PASS.

Also run `-m sim tests/sim -q`. Expected: all pass. `HiddenView` only exists in human-seat mode, so self-play behavior is unchanged.

- [ ] **Step 5: Stop point**

If a hidden zone can't be hidden without breaking the engine's index-based checks, stop and report to Zach. Otherwise, add the ledger entry `Risk 2: passed — <evidence>`.

---

### Task 3: Risk test 3: record Zach's choices as listed actions

**Question:** Can each of Zach's decisions be captured as exactly one action from the bridge's legal-action list? This includes passes, prompts and pauses mid-selection.

**Files:**
- Modify: `patcher/Program.cs`: inject `call OptcgBridge.InputHook::Card(GameObject)` (with `ldarg.1`) at the start of `GameplayLogicScript.HandleMouseClickCard(GameObject)`. Inject `call OptcgBridge.InputHook::Button(ChoiceButtonScript)` (with `ldarg.0`) at the start of `ChoiceButtonScript.ImClicked()`. Add both to `MissingMembers`.
- Create: `bridge/InputHook.cs`:
  - `public static class InputHook` with `public static void Card(GameObject go)` and `public static void Button(ChoiceButtonScript b)`.
  - `internal static bool Suppressed`. While set, inputs are ignored. Set around enumerator probes (`ActionEnumerator.MainPhase`, `Restore`) and around AI `Perform`.
  - `internal static List<HumanInput> Drain()`.
- Create: `bridge/HumanRecorder.cs`:
  - `void Open(GameplayLogicScript gls, int step, List<GameAction> actions, JObject state, JArray log)` is called when a seat-0 decision opens: the actor is the human, the list is non-empty, no card is selected (`go_PendingChoice == null`), and the signature has changed since the last open.
  - `int? Resolve(List<HumanInput> inputs)` returns the chosen index once the inputs complete one listed action, using the input-to-action rules below.
  - `bool Unmatched` is set when the inputs can't be any listed action.
- Modify: `bridge/GameDriver.cs`:
  - In human-seat mode, never enumerate while a card is selected (Zach is mid-action).
  - When `Resolve` returns, send `human_move` (Task 4's message).
  - When `Unmatched` is set, end the game with reason `human_unmatched`.
  - Don't set `bAutoNoBlock`, `bAutoNoTrigger`, `bConfirmEnd`, `bConfirmCounter` or `bConfirmDon`; keep the sim's defaults so Zach makes those calls.
- Test: `python/tests/sim/test_human_recording.py`

**Input-to-action rules:**

| Inputs | Recorded action |
| --- | --- |
| button `b` | `button` with that type and choice |
| card `c` when the list has `click c` | `click c` |
| card `c`, then `Deploy` | `deploy c` |
| card `c`, then `CardAction k` | `ability c k` |
| card `c`, then `Attack` | `attack c` |
| DON card, then card `t` | `attach t` |
| `EndTurn` (plus any confirm button) | `end_turn` |

**Interfaces:**
- Consumes: Task 1's `ActionExecutor.Steps`, scripted human, `HumanSeat`.
- Produces: the bridge sends `{"type": "human_move", "game", "step", "actor", "state", "log", "actions", "chosen"}`. It ends a game with `"reason": "human_unmatched"` when it can't map his inputs.

- [ ] **Step 1: Write the failing sim test**

The scripted human, with `-optcgScriptedHumanPause 5`, waits 5 frames between the inputs of one action. With `-optcgDebugIntent`, it adds `"intended": <index>` to each `human_move`.

```python
@pytest.mark.sim
def test_every_human_choice_is_recorded_as_the_listed_action():
    result = run_games(RecordingRandomPolicy, n_games=6, workers=2,
                       extra_args=["-optcgHumanSeat", "0", "-optcgScriptedHuman", "11",
                                   "-optcgScriptedHumanPause", "5", "-optcgDebugIntent"])
    moves = result.policy.human_moves
    assert len(result.ends) == 6 and result.aborts == []
    assert moves and all(m.chosen == m.intended for m in moves)
    kinds = {m.actions[m.chosen]["kind"] for m in moves}
    buttons = {m.actions[m.chosen].get("button") for m in moves}
    assert {"deploy", "attack", "attach", "end_turn", "click"} <= kinds
    assert {"StartingHand_Keep", "NoBlocker", "ResolveAttack"} & buttons, "passes and mulligan get recorded"
```

`RecordingRandomPolicy` plays seat 1 at random and implements `observe_human`. It needs Task 4's server support, so write Task 4's protocol pieces first if the test can't run without them.

- [ ] **Step 2: Run it and see it fail**

Run: `.venv/bin/python -m pytest -m sim tests/sim/test_human_recording.py -v`
Expected: FAIL. No `human_move` messages yet.

- [ ] **Step 3: Implement the hooks, the recorder, and the human-mode driver changes**

Rebuild the copy. `scripts/make_sim_copy.sh`'s patcher `check` must list the two new hook targets as present.

- [ ] **Step 4: Run it and the sim suite**

Run: `-m sim tests/sim -q`
Expected: all pass, including `test_sim_copy.py`. Update its upload test only if the hook injection changes what it decompiles.

- [ ] **Step 5: Stop point**

If some decision kind can't be mapped reliably, stop and report to Zach with which kind and why. Otherwise, add the ledger entry `Risk 3: passed — <evidence>`.

---

### Task 4: Protocol and server for human games

**Files:**
- Modify: `python/optcg_ai/protocol.py`:
  - `Config` gains `human_seat: int | None = None` and `first: int | None = None` (the seat that goes first).
  - New `@dataclass HumanMove(game: int, step: int, actor: int, state: dict, log: list[str], actions: list[dict], chosen: int, intended: int | None = None)`, wire type `"human_move"`.
- Modify: `python/optcg_ai/server.py`:
  - `Matchup` gains `human_seat: int | None = None` and `first: int | None = None`, passed into `Config`.
  - On `HumanMove`, call `self.policy.observe_human(worker, msg)` and send no reply.
  - `Policy` protocol gains `def observe_human(self, worker: int, m: HumanMove) -> None`.
  - `_finish` treats reason `"human_unmatched"` like any other non-win: abort.
- Modify: `bridge/GameDriver.cs`: read `human_seat` and `first` from the config (overriding `-optcgHumanSeat` when present), and make the engine start with `first` going first. Task 1 found how; record the engine member used in `Engine.Required`.
- Modify: `SelfPlayPolicy`:
  - add a no-op `observe_human`;
  - record steps for current-net seats when `mode` is `"train"` or `"human"`, so Rocks's moves in Zach's games become a trajectory.
- Test: `python/tests/test_protocol.py`, `python/tests/test_server.py`, plus a sim assertion in `test_human_recording.py`: turn 1's `turn_player` equals the config's `first`.

**Interfaces:**
- Produces: `HumanMove`, `Config.human_seat`, `Config.first`, `Matchup.human_seat`, `Matchup.first`, `Policy.observe_human`.

- [ ] **Step 1: Write failing unit tests**

```python
def test_human_move_round_trips():
    m = HumanMove(game=3, step=9, actor=0, state={"turn": 2}, log=["x"], actions=[{"kind": "end_turn"}], chosen=0)
    assert decode(encode(m)) == m

def test_config_carries_human_seat_and_first():
    c = Config(game=1, deck_a="buggy_user", deck_b="rocks", seed=5, human_seat=0, first=1)
    assert decode(encode(c)) == c

async def test_server_hands_human_moves_to_the_policy_without_replying():
    # fake worker: hello -> config; sends human_move then decision; expects exactly one Act back
    ...
    assert policy.observed == [(0, move)]
    assert replies == [Act(index=policy_choice)]
```

Write the last test in `test_server.py`'s existing fake-worker style.

- [ ] **Step 2: Run them and see them fail**

Run: `.venv/bin/python -m pytest tests/test_protocol.py tests/test_server.py -q`
Expected: FAIL (`HumanMove` undefined).

- [ ] **Step 3: Implement**

- [ ] **Step 4: Run the full unit suite and the human-recording sim test**

Expected: all pass, including the `first` assertion.

---

### Task 5: Paced AI moves

**Files:**
- Modify: `bridge/BridgeArgs.cs`: `-optcgAiDelayMs <int>` (default 0).
- Modify: `bridge/GameDriver.cs`: in human-seat mode, before each AI `Perform` (decided or forced), wait until `AiDelayMs` have passed since the previous AI action, using `Time.realtimeSinceStartup` and no blocking. Nothing waits on Zach's own turn.
- Test: `python/tests/sim/test_human_seat.py`

**Interfaces:**
- Consumes: Task 1's human-seat mode.
- Produces: `-optcgAiDelayMs`.

- [ ] **Step 1: Write the failing sim test**

```python
@pytest.mark.sim
def test_ai_moves_are_spaced_by_the_delay():
    result = run_games(TimingPolicy, n_games=1, workers=1,
                       extra_args=["-optcgHumanSeat", "0", "-optcgScriptedHuman", "5", "-optcgAiDelayMs", "300"])
    gaps = result.policy.gaps_between_consecutive_ai_decisions_s  # same turn, no human move between
    assert gaps and sorted(gaps)[len(gaps) // 2] >= 0.29
```

- [ ] **Step 2: Run it and see it fail** (median gap well under 0.29 s)

- [ ] **Step 3: Implement; rebuild the copy**

- [ ] **Step 4: Run it and `-m sim tests/sim -q`.** Expected: all pass.

---

### Task 6: Zach's game records and imitation examples

**Files:**
- Create: `python/optcg_ai/imitation.py`:
  - `@dataclass HumanGameRecord`: `game: int`, `human_seat: int`, `first: int`, `decks: dict[int, str]`, `winner: int`, `reason: str`, and `moves: list[dict]`. Each move is `{"by": "human"|"ai", "step", "actor", "state", "log", "actions", "chosen"}`. Both seats' moves are kept, in order, for the replay milestone later.
  - `class HumanGameStore(root: Path)`: `save(record: HumanGameRecord) -> Path` writes `root/<game>.json` atomically; `load_all() -> list[HumanGameRecord]` returns records sorted by game.
  - `imitation_examples(records: list[HumanGameRecord], db: CardDB, decks: dict[str, Deck]) -> list[tuple[Encoded, int]]` rebuilds Zach's view for each human move. It feeds a fresh `RevealTracker` every move's `log` in order, then encodes `build_view(state, human_seat, tracker, {seat: decks[name]})` against `actions` and labels the example with `chosen`.
  - `imitation_update(net, opt, examples, steps: int, batch: int, device) -> dict[str, float]` runs cross-entropy on `log_softmax(logits)` at the chosen index over minibatches sampled with replacement, with the same grad clip as PPO (`max_grad_norm` 0.5). It returns `{"loss_bc": mean loss, "acc": share of examples where argmax == chosen, measured after the steps}`.
- Test: `python/tests/test_imitation.py`, using the decision fixtures in `tests/fixtures/decisions/` (as `test_selfplay.fixture_decisions` does).

**Interfaces:**
- Consumes: `encode`, `build_view`, `RevealTracker`, `PolicyValueNet`, `collate`.
- Produces: `HumanGameRecord`, `HumanGameStore`, `imitation_examples`, `imitation_update`.

- [ ] **Step 1: Write failing tests**

```python
def test_store_round_trips(tmp_path):
    rec = record_from_fixtures(human_seat=0)
    HumanGameStore(tmp_path).save(rec)
    assert HumanGameStore(tmp_path).load_all() == [rec]

def test_examples_cover_only_human_moves_and_use_his_view():
    rec = record_from_fixtures(human_seat=0)
    ex = imitation_examples([rec], DB, DECKS)
    assert len(ex) == sum(m["by"] == "human" for m in rec.moves)
    assert all(0 <= label < enc.act_kind.shape[0] for enc, label in ex)
    # Rocks's hand never reaches the encoding: same tokens with Rocks's hand ids scrambled
    assert encodings_equal(ex, imitation_examples([scramble_seat_hand(rec, seat=1)], DB, DECKS))

def test_imitation_update_learns_his_choices():
    net = PolicyValueNet(DB.size, d=32, layers=1, heads=2)
    ex = imitation_examples([record_from_fixtures(human_seat=0)], DB, DECKS)
    stats = imitation_update(net, torch.optim.Adam(net.parameters(), lr=1e-3), ex, steps=300, batch=32, device="cpu")
    assert stats["acc"] >= 0.9 and math.isfinite(stats["loss_bc"])
```

- [ ] **Step 2: Run them and see them fail**

Run: `.venv/bin/python -m pytest tests/test_imitation.py -q`
Expected: FAIL (module missing).

- [ ] **Step 3: Implement `imitation.py`**

- [ ] **Step 4: Run them and the full unit suite.** Expected: all pass.

---

### Task 7: Training changes: imitation term, "you" bot, snapshot-in-use fix

**Files:**
- Modify: `python/optcg_ai/ppo.py`: `ppo_update(net, opt, trajs, cfg, device, imitation: list[tuple[Encoded, int]] | None = None, imitation_coef: float = 0.0)`. When `imitation` is set and the coefficient is above 0, each minibatch adds `imitation_coef * cross_entropy` on `min(len(imitation), cfg.minibatch // 4)` examples sampled from `imitation`. Stats gain `loss_bc`.
- Modify: `python/optcg_ai/selfplay.py`:
  - `LeagueMatchmaker(players, league_prob, rng, start_game=0, you_prob: float = 0.0)`. In a training game, with probability `you_prob`, the Buggy seat's agent becomes `"you"`; the Rocks seat stays current Rocks.
  - `SelfPlayPolicy.agents_in_use() -> set[str]` returns the agent names of games in progress.
  - `AgentRegistry.get("you")` loads through the frozen loader like any snapshot name.
- Modify: `python/optcg_ai/train.py`:
  - TrainConfig gains `human_games: str | None = None` (a directory of Task 6 records; default `runs/<run>/human_games` when it exists), `imitation_coef: float = 1.0` and `you_prob: float = 0.2`. The latter two only apply when human games exist.
  - Buggy's `ppo_update` gets `imitation_examples(...)` from those records; examples are rebuilt at start and after each session.
  - `_frozen("you")` loads `checkpoints/you@latest.pt`.
  - **Snapshot-in-use fix (roadmap known issue):** `_checkpoint` protects every snapshot in `agents_in_use()` from pruning and from `registry.forget`. They are pruned at a later checkpoint once no game uses them.
  - **Rewinds (plan ruling on the design's open point):** `--restore-to` does not re-apply Rocks's per-game steps from Zach's games played after the restored snapshot. Those steps were valid only for weights that no longer exist. Buggy and the "you" bot lose nothing, because they relearn from `human_games/`. Say so in the restore log line.
- Test: `python/tests/test_ppo.py`, `python/tests/test_selfplay.py`, `python/tests/test_train.py`

**Interfaces:**
- Consumes: Task 6's `imitation_examples` and `HumanGameStore`.
- Produces: `ppo_update(..., imitation=..., imitation_coef=...)`, `LeagueMatchmaker(..., you_prob=...)`, `SelfPlayPolicy.agents_in_use()`, TrainConfig `human_games`, `imitation_coef`, `you_prob`.

- [ ] **Step 1: Write failing tests**

```python
def test_ppo_update_adds_the_imitation_term():
    stats = ppo_update(net, opt, trajs, PPOConfig(), "cpu", imitation=examples, imitation_coef=1.0)
    assert "loss_bc" in stats and math.isfinite(stats["loss_bc"])

def test_you_bot_takes_the_buggy_seat_in_rocks_training_games():
    mm = LeagueMatchmaker(("rocks", "buggy_user"), league_prob=0.0, rng=random.Random(0), you_prob=1.0)
    games = [mm.next_game(0) for _ in range(4)]
    assert all(dict(zip((g.deck_a, g.deck_b), g.agents))["buggy_user"] == "you" for g in games)
    assert all(dict(zip((g.deck_a, g.deck_b), g.agents))["rocks"] == "rocks" for g in games)

def test_a_snapshot_in_use_survives_pruning(tmp_path):
    # a game in progress against rocks@5; checkpoints advance past the keep window
    ...
    assert (ckpts / "rocks@5.pt").exists()                 # while the game runs
    # after the game ends, the next checkpoint prunes it
    assert not (ckpts / "rocks@5.pt").exists()

def test_trainer_feeds_his_decisions_to_buggy_only(tmp_path, monkeypatch):
    # with a human_games dir holding one record, Buggy's ppo_update gets imitation examples, Rocks's gets none
    ...
```

- [ ] **Step 2: Run them and see them fail**

Run: `.venv/bin/python -m pytest tests/test_ppo.py tests/test_selfplay.py tests/test_train.py -q`
Expected: FAIL.

- [ ] **Step 3: Implement**

- [ ] **Step 4: Run the full unit suite and `-m sim tests/sim/test_train_smoke.py`.** Expected: all pass.

---

### Task 8: The play session

**Files:**
- Create: `python/optcg_ai/play.py` with `main(argv) -> int` and these pieces.
  - **`PlayConfig`:** `run: str`, `runs_dir`, `games: int = 6`, `ai_delay_ms: int = 1000`, `human_deck = "buggy_user"`, `ai_deck = "rocks"`, `buggy_bc_steps = 200`, `you_bc_steps = 400`, `bc_batch = 256`, `measure_games = 100`, `scripted_human: int | None = None` (test only), `windowed: bool = True`. CLI flags mirror the fields (`--run`, `--runs-dir`, `--games`, `--scripted-human`, ...), and `--headless` sets `windowed=False`.
  - **Loading:** load Rocks, Buggy and the "you" bot, with their optimizers, from `<player>@latest.pt`. Rocks plays as `NetAgent(net, "cpu", greedy=False)`, sampling as in training, per the design.
  - **`HumanMatchmaker.finish_game(broken: bool) -> None`** counts finished games and broken games in a row.
  - **`HumanMatchmaker(games, start_game)`:** `next_game(worker)` returns `Matchup(game, deck_a=human_deck, deck_b=ai_deck, agents=("human", "rocks"), mode="human", human_seat=0, first=<0 in game 1, then alternating>)`. It returns `None` after `games` finished games, or once `broken_in_a_row == 2`.
  - **`HumanSessionPolicy`:** wraps a `SelfPlayPolicy` for the Rocks seat. Rocks's steps are recorded with logp and value, as in a training game.
    - `observe_human` appends to the game's move list.
    - `end_game` calls `Session.after_game`.
    - `abort_game` counts a broken game: logged to `runs/<run>/play_broken.log`, with a notification.
  - **`Session.after_game(record, rocks_traj)`**, synchronous, before the next config is sent:
    1. Rocks `ppo_update` on `[rocks_traj]`. If it isn't `all_finite`, write `halt.json` through the trainer's `record_halt` path and end the session.
    2. `HumanGameStore(run/human_games).save(record)`.
    3. Buggy `imitation_update` on all his examples (`buggy_bc_steps`).
    4. The "you" bot `imitation_update` on all his examples (`you_bc_steps`). On first use it is created from `buggy_user@latest.pt`.
    5. Save `rocks@latest.pt`, `buggy_user@latest.pt` and `you@latest.pt` with optimizers.
    6. Append the game to `runs/<run>/play_record.json`.
    7. Show the result and record.
  - **The record line**, sent to the terminal and `train.notify`: `"You won going first. Record 2-1 (first 1-1, second 1-0)"`.
  - **Startup:** refuses to start while `halt.json` exists. Runs one sim copy: `launch(..., windowed=True, extra_args=["-optcgAiDelayMs", "1000"])`, plus `-optcgScriptedHuman` when testing.
  - **Stop:** Ctrl-C stops after the current game.
- Create: `scripts/play.sh`: `caffeinate -i uv run python -m optcg_ai.play "$@"`, like `train.sh`.
- Test: `python/tests/test_play.py` (unit, with fakes) and `python/tests/sim/test_play_smoke.py`

**Interfaces:**
- Consumes: Tasks 3-7.
- Produces: `python -m optcg_ai.play --run <run> [--games N]`, `play_record.json`, `human_games/`.

- [ ] **Step 1: Write failing tests**

```python
def test_first_alternates_and_the_batch_stops_at_six():
    mm = HumanMatchmaker(games=6, start_game=100)
    firsts = []
    for _ in range(6):
        firsts.append(mm.next_game(0).first)
        mm.finish_game(broken=False)
    assert firsts == [0, 1, 0, 1, 0, 1] and mm.next_game(0) is None

def test_two_broken_games_in_a_row_end_the_session():
    mm = HumanMatchmaker(games=6, start_game=0)
    mm.next_game(0); mm.finish_game(broken=True)
    mm.next_game(0); mm.finish_game(broken=True)
    assert mm.next_game(0) is None

def test_a_finished_game_trains_saves_and_updates_the_record(tmp_path):
    s = session_with_fakes(tmp_path)
    s.after_game(record(winner=0, first=0), rocks_traj(steps=40))
    assert s.rocks_updates == 1 and s.buggy_bc_calls == 1 and s.you_bc_calls == 1
    assert (tmp_path / "r" / "human_games").glob("*.json")
    assert s.record_line == "You won going first. Record 1-0 (first 1-0, second 0-0)"

def test_a_concession_is_a_trained_loss(tmp_path):
    s = session_with_fakes(tmp_path)
    s.after_game(record(winner=1, first=1, reason="win"), rocks_traj(steps=3))
    assert s.rocks_updates == 1 and "Record 0-1" in s.record_line

def test_a_broken_game_trains_and_saves_nothing(tmp_path):
    s = session_with_fakes(tmp_path)
    s.policy.abort_game(0, game=7, reason="human_unmatched")
    assert s.rocks_updates == 0 and not list((tmp_path / "r" / "human_games").glob("*.json"))

def test_a_one_step_rocks_game_updates_finitely():
    stats = ppo_update(net, opt, [Trajectory("rocks", [one_step], reward=1.0)], PPOConfig(), "cpu")
    assert all_finite(stats)

@pytest.mark.sim
def test_play_session_smoke(tmp_path):
    # headless, scripted human, 2 games on a copy of a small run: records saved, checkpoints updated, record printed
    code = play_main(["--run", "p", "--runs-dir", str(tmp_path), "--games", "2", "--scripted-human", "4", "--headless"])
    assert code == 0 and len(list((tmp_path / "p" / "human_games").glob("*.json"))) == 2
```

The closed-window case is a disconnect, which goes through `abort_game` like any broken game. Add `test_a_closed_window_ends_the_session_cleanly`: a fake worker disconnects mid-game, nothing is saved, and the session ends without an exception.

- [ ] **Step 2: Run them and see them fail**

Run: `.venv/bin/python -m pytest tests/test_play.py -q`
Expected: FAIL (module missing).

- [ ] **Step 3: Implement `play.py` and `scripts/play.sh`**

- [ ] **Step 4: Run the unit suite, then `-m sim tests/sim/test_play_smoke.py`.** Expected: all pass.

---

### Task 9: The after-batch report

**Files:**
- Modify: `python/optcg_ai/play.py`: `measure_buggy_winrate(run_dir, games: int, workers: int = 4) -> float`. It plays current Buggy against current Rocks headless (both from `@latest`, eval mode, seats alternating) and returns Buggy's win rate. It runs before the first game and after the last one in a session.
- `write_report(run_dir, record, before: float, after: float, n_decisions: int, you_acc: float) -> Path` writes `runs/<run>/sessions/<YYYY-MM-DD-HHMM>.md` and prints it. The report has his record overall and split by going first and going second, Buggy's win rate before and after, how many of his decisions were learned, and the "you" bot's accuracy on his decisions.
- Test: `python/tests/test_play.py` (report contents) and `python/tests/sim/test_play_smoke.py` (`measure_buggy_winrate` on 10 games returns a value in [0, 1]).

**Interfaces:**
- Consumes: Task 8's session.
- Produces: the session report file.

- [ ] **Step 1: Write failing tests**

```python
def test_report_shows_record_split_and_buggy_trend(tmp_path):
    p = write_report(tmp_path, record=[("win", 0), ("loss", 1), ("loss", 0)], before=0.08, after=0.14,
                     n_decisions=412, you_acc=0.71)
    text = p.read_text()
    assert "Record 1-2 (first 1-1, second 0-1)" in text
    assert "Buggy self-play win rate: 8% -> 14%" in text
    assert "412 of your decisions" in text
```

The tuples are `(result, first)`, where `first` is the seat that went first.

- [ ] **Step 2: Run them and see them fail**

- [ ] **Step 3: Implement**

- [ ] **Step 4: Run the unit suite and the smoke test.** Expected: all pass.

---

### Task 10: Docs and handover

**Files:**
- Modify: `README.md`: add a "Play against the AI" section covering:
  - `scripts/play.sh --run rocks_v1` (and `--games N`);
  - what happens after each game;
  - where records, the report and broken-game logs go;
  - that self-play afterwards uses his games (`--imitation-coef`, `--you-prob`) and resumes only after the report is reviewed with Zach.
- Modify: `docs/roadmap.md`: milestone 2 status, and remove the fixed known issue.

- [ ] **Step 1: Update both files**

- [ ] **Step 2: Run the whole unit suite, then `-m sim tests/sim -q`, then `-m "sim and window"`.** Expected: all pass. Note in the ledger anything the window tests couldn't cover, such as real mouse input.

- [ ] **Step 3: Hand over.** Tell Zach how to start the first batch of 6 games. After the batch, report and decide with him whether to run self-play overnight.
