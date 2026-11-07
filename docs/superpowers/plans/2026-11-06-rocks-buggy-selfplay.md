# Rocks vs Buggy Self-Play Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** Train a Rocks player and a Buggy player against each other through OPTCGSim's own rules engine, on Zach's Mac, and report when the matchup is done.

**Architecture:**
- A C# bridge (`OptcgBridge.dll`) is loaded into a patched, headless copy of OPTCGSim. At every real decision it sends the full game state, the legal actions and the new log lines over local TCP. Then it executes the action Python picks.
- Python applies the information rules, encodes the state for a per-deck policy/value network, and trains both players with PPO self-play.
- Up to 4 sim copies run at once. One training process serves them all.

**Tech Stack:**
- C# netstandard2.1, compiled against the sim's own `Managed/*.dll`, including the bundled `Newtonsoft.Json`.
- Mono.Cecil 0.11.6 (patcher, net10.0).
- Python 3.12 via `uv`; PyTorch, NumPy, TensorBoard, pytest.

**Spec:** `docs/superpowers/specs/2026-11-06-rocks-buggy-selfplay-design.md`. Background: `~/Work/optcg-recon/RECON.md`, `~/Work/optcg-recon/notes/decisions-and-logs.md` (the decision catalog), `~/Work/optcg-spike/SPIKE.md` and the spike's `SpikeBot/Plugin.cs` and `SpikePatcher/Program.cs`, which work and are the starting point for Tasks 1 and 3.

## Global Constraints

- **Read-only inputs.**
  - Never write to `~/Downloads/1.44a_Mac/` or `~/Library/Application Support/com.Batsu.OPTCGSim/`.
  - Read Zach's decks from there, and copy them in.
  - The patcher reads the original `Assembly-CSharp.dll`, never a patched one.
- **The sim copy.**
  - Lives at `sim/OPTCGSim.app` (gitignored).
  - Bundle ID `com.Batsu.OPTCGSim.ai`, data folder `~/Library/Application Support/com.Batsu.OPTCGSim.ai/`.
  - Always launched with `-logFile <path under runs/>`, never the shared `~/Library/Logs/Batsu/OPTCGSim/Player.log`.
- **Nothing leaves the Mac.** The patched copy must turn these into no-ops: `RecordWinAnalytic`, `LogMatchToAPI`, `SaveMyLogLines`, `TattleOnMyself`, `CheckForFlaggedPlayerName`.
- **Information rules, enforced in Python before encoding.**
  - The actor never sees the opponent's hand, except known cards: entered hand from a public zone, or revealed, and not seen leaving since.
  - The actor never sees any deck order, or any face-down life, including its own.
  - Both decklists are visible as counts.
- **Decks.**
  - Rocks (this milestone): `decks/rocks.txt`, a copy of `~/Work/optcg-recon/decks/eb05-meta/02 Rocks Blue OP17-039.txt`.
  - Buggy: `decks/buggy_user.txt`, a copy of Zach's `Buggy.txt`.
  - Staged for later milestones: `decks/luffy_rg.txt` (from `01 Luffy RG OP13-001.txt`) and `decks/robin_gy.txt` (from `11 Robin GY EB05-010.txt`).
  - Sim deck names on install: the file stem (`rocks`, `buggy_user`, `luffy_rg`, `robin_gy`).
- **Expected matchup win rates** (meta deck vs Buggy, TCG Match Making chart), each with a ±5-point band:
  - `rocks` 0.453
  - `luffy_rg` 0.608
  - `robin_gy` 0.587
- **Done criteria**, defaults in `TrainConfig`, all configurable:
  - each player's win rate against its own checkpoint from `plateau_lookback` updates ago is at most 0.55, on 2 consecutive evaluations, and
  - the meta deck's rolling self-play win rate is within ±0.05 of its expected rate.
- **Bridge args:**
  - `-optcgPort <int>` turns the bridge on; without it the copy runs normally and the bridge stays idle.
  - `-optcgWorker <int>`
  - `-optcgDumpCards <path>`
  - `-optcgMaxDecisions <int>` (default 3000)
  - `-optcgStallFrames <int>` (default 600)
  - `-optcgDebugNoActions` (test only)
- **Engine prefs**, forced at every game start: `bAutoDraw=true`, `bAutoNoBlock=true`, `bAutoNoTrigger=true`, `bConfirmEnd=false`, `bConfirmCounter=false`, `bConfirmDon=false`.
- **Run artifacts** go in `runs/<run>/` (gitignored): `checkpoints/`, `tb/`, `sim_logs/`, `metrics.csv`, `events.log`, `DONE.json`.

## Review Focus

1. **A decision the bridge can't enumerate.** Examples: free-text name entry (`DeclareString`), drag ordering, or an unhandled state. The game must end as a counted `stall:<state>:<buttons>` abort with a state dump. A worker must never hang, and training must continue. Task 4 tests this with `-optcgDebugNoActions`.
2. **Hidden-information leaks.**
   - Two states that differ only in the opponent's unknown hand, deck order, or either side's face-down life must encode to identical tensors.
   - A card that left the hand must stop being "known".
   - Tested in Tasks 5 and 6.
3. **A sim copy crashes or disconnects mid-game.** That game's partial data is dropped, the worker is relaunched, and training carries on. Task 8 kills a worker during the smoke test.
4. **Stop and resume** (Ctrl-C, the Mac sleeping, a reboot).
   - Checkpoints are written atomically: temp file, then rename.
   - `--resume` restores networks, optimizers, update counter, games played, hours, and the league.
   - Task 8 tests this.
5. **The sim updates and renames something we patch or reflect on.**
   - The patcher's `--check` and the bridge's startup `Engine.Validate()` list every missing member and fail. They never silently degrade.
   - Task 1 tests the patcher against a wrong assembly.
   - Task 3 checks `Engine.Validate()`.

---

## File structure

```
optcg-ai/
  .gitignore                     sim/ runs/ data/ python/.venv/ **/bin/ **/obj/ __pycache__/
  README.md                      setup, train, monitor, stop/resume
  decks/rocks.txt  decks/buggy_user.txt  decks/luffy_rg.txt  decks/robin_gy.txt
  scripts/make_sim_copy.sh       build bridge + patcher, copy app, set bundle id, patch, install dll, sign, install decks
  scripts/train.sh               caffeinate -i wrapper around python -m optcg_ai.train
  patcher/Patcher.csproj, patcher/Program.cs
  bridge/OptcgBridge.csproj
  bridge/Loader.cs               entry from patched Awake; parses args; adds BridgeBehaviour
  bridge/BridgeArgs.cs           command-line parsing
  bridge/Engine.cs               every reflected private member of GameplayLogicScript, validated at startup
  bridge/BridgeClient.cs         blocking JSON-lines TCP client
  bridge/BridgeBehaviour.cs      MonoBehaviour: per-frame loop, owns GameDriver
  bridge/GameDriver.cs           menus, game start, decisions, game end, aborts, card dump
  bridge/StateWriter.cs          full (omniscient) state -> JObject
  bridge/GameAction.cs           action record <-> JObject
  bridge/ActionEnumerator.cs     legal actions for the current decision
  bridge/ActionExecutor.cs       perform one action
  bridge/Progress.cs             state signature for no-op and stall detection
  python/pyproject.toml
  python/optcg_ai/protocol.py    message types, encode/decode
  python/optcg_ai/server.py      asyncio TCP server, Policy/Matchmaker protocols
  python/optcg_ai/workers.py     install decks, launch/watch sim processes
  python/optcg_ai/cards.py       card DB + static card features
  python/optcg_ai/reveals.py     known-in-hand tracker from log lines
  python/optcg_ai/infofilter.py  full state -> SeatView under the information rules
  python/optcg_ai/encode.py      SeatView + actions -> tensors; collate
  python/optcg_ai/model.py       PolicyValueNet
  python/optcg_ai/ppo.py         trajectories, GAE, PPO update
  python/optcg_ai/agents.py      RandomAgent, NetAgent (batched inference)
  python/optcg_ai/selfplay.py    SelfPlayPolicy + Matchmaker (league, eval modes)
  python/optcg_ai/train.py       TrainConfig, loop, checkpoints, eval, metrics, done check
  python/tests/...               unit tests; tests/sim/ = integration tests (pytest -m sim)
  python/tests/fixtures/         recorded decisions + scrubbed RZ1 snippets
```

## Wire formats (shared by Tasks 2 to 6)

Messages are JSON objects, one per line, each with a `"type"`.

| type | direction | fields |
| --- | --- | --- |
| `hello` | sim → py | `worker:int`, `pid:int`, `sim_version:str` |
| `config` | py → sim | `game:int`, `deck_a:str` (player 0), `deck_b:str` (player 1), `seed:int` |
| `decision` | sim → py | `game:int`, `step:int`, `actor:int` (0/1), `state:obj`, `log:[str]` (new `currentCombatLog` lines since last message, RZ1 and text), `actions:[obj]`, `last_noop:bool` |
| `act` | py → sim | `index:int` |
| `game_end` | sim → py | `game:int`, `winner:int\|null`, `turns:int`, `reason:str` (`win`, `stall:<state>:<buttons>`, `decision_cap`, `error:<msg>`), `decisions:int`, `forced:int`, `noops:int`, `log:[str]` |
| `quit` | py → sim | — |
| `error` | sim → py | `message:str` |

Only decisions with 2 or more legal actions are sent. Single-action prompts are executed by the bridge and counted in `forced`.

**`state`** is the omniscient view, so the filter must strip it:

```
{turn, turn_player, actor, phase (GameplayState name), counter_amount,
 attacker (uid|null), defender (uid|null),
 shown (cards in lgo_TopDeck, visible to actor), action_choices [uid] (lgo_ActionChoices),
 players: [P0, P1]}
```

Each P is:

```
{leader: Card, characters: [Card], stage: [Card], hand: [Card], life: [Card] (index 0 = bottom),
 trash: [Card], deck: [Card] (index 0 = bottom), don_deck, don_active, don_rested: int}
```

Each Card is:

```
{uid (deckUniqueID), id (cardID), power, cost, rested, face_up, don (attached), sick, silenced}
```

**Actions** take these shapes:

| kind | fields | Executor does |
| --- | --- | --- |
| `button` | `button`, `choice` | Click the matching active `go_ChoiceButton1..4` or guess button. |
| `click` | `card` | `HandleMouseClickCard(card)` |
| `deploy` | `card` | Click the hand card, then `Deploy`. |
| `ability` | `card`, `choice` | Click the card, then `CardAction` with `choice` (events in hand and Activate: Main abilities). |
| `attack` | `card`, `target` | Click the attacker, then `Attack`, then click the target. |
| `attach` | `target` | Click the first untapped DON in the cost area, then click the target. |
| `end_turn` | — | `EndTurn` |

`button` is a `ButtonChoiceType` name and `card`/`target` are uids. Main phase (`PlayerTurn_Action`) uses only the macro kinds (`deploy`, `ability`, `attack`, `attach`, `end_turn`). Every other state uses `button` and `click`.

---

### Task 1: Repo scaffold, patcher, sim copy, bridge loads

**Files:**
- Create:
  - `.gitignore`
  - `decks/*.txt`
  - `patcher/Patcher.csproj`
  - `patcher/Program.cs`
  - `bridge/OptcgBridge.csproj`
  - `bridge/Loader.cs`
  - `bridge/BridgeArgs.cs`
  - `scripts/make_sim_copy.sh`
  - `python/pyproject.toml`
  - `python/tests/sim/test_sim_copy.py`
  - `python/tests/conftest.py`

**Interfaces:**
- Produces:
  - `patcher` CLI:
    - `Patcher patch <origAsm> <managedDir> <bridgeDll> <outAsm>` exits 0 and prints each patched member.
    - `Patcher check <asm> <managedDir>` exits 0 if every member the patch needs exists, otherwise exits 3 and lists the missing ones.
  - `OptcgBridge.Loader.Init()`, called first thing in `GameplayLogicScript.Awake`.
  - `BridgeArgs.Parse(string[] argv) -> BridgeArgs`, with `Port` (int?), `Worker`, `DumpCardsPath`, `MaxDecisions`, `StallFrames`, and `DebugNoActions`.
  - `scripts/make_sim_copy.sh`, which can be rerun and rebuilds `sim/OPTCGSim.app` from the original.
  - The `sim_app` pytest fixture (path, or skip when `sim/` is missing).
  - `pytest -m sim` marker registered.

- [ ] **Step 1:** Write `python/tests/sim/test_sim_copy.py`:
  - `test_patcher_check_passes_on_original`: `Patcher check` on the original assembly returns 0.
  - `test_patcher_check_fails_on_wrong_assembly`: `Patcher check` on `bridge/bin/.../OptcgBridge.dll` returns 3 and its output contains `RecordWinAnalytic`.
  - `test_bridge_loads_and_dumps_cards`:
    1. Launch `sim/OPTCGSim.app/Contents/MacOS/OPTCGSim -batchmode -nographics -logFile <tmp>/p.log -optcgDumpCards <tmp>/cards.jsonl`.
    2. Wait up to 60 s for `cards.jsonl`.
    3. Assert it has at least 2,900 lines, and that a line starts with `EB04-038\t`.
    4. Kill the process.
- [ ] **Step 2:** Run `cd python && uv run pytest -m sim tests/sim/test_sim_copy.py -v`. Expected: FAIL (no patcher, no sim copy).
- [ ] **Step 3:** Port `~/Work/optcg-spike/SpikePatcher/Program.cs` to `patcher/Program.cs`.
  - Add the `patch` and `check` subcommands.
  - Inject `OptcgBridge.Loader.Init`.
  - Keep the five no-op patches.
- [ ] **Step 4:** Write `bridge/Loader.cs` and `bridge/BridgeArgs.cs`.
  - `Init` always sets PlayerPrefs `DevNote=1`.
  - If `DumpCardsPath` is set, schedule a one-shot dump of `CardDatabaseScript.Instance.dict_Cards` to that path as `id\tJsonUtility.ToJson(obj)` lines once `GameplayLogic` exists, the same as the spike's `DumpCards`.
  - Add the `BridgeBehaviour` only when `Port` is set. Stub it in this task.
- [ ] **Step 5:** Write `scripts/make_sim_copy.sh`.
  1. `dotnet build` the bridge and the patcher.
  2. `ditto` the original app to `sim/`.
  3. Set `CFBundleIdentifier` to `com.Batsu.OPTCGSim.ai`.
  4. Patch, then copy `OptcgBridge.dll` into the copy's `Managed/`.
  5. `codesign --force --deep -s -`.
  6. Copy every `decks/*.txt` to the copy's data folder.
  7. Copy `~/Work/optcg-spike/spike_logs/cards_dump.jsonl` to `data/cards_dump.jsonl`.
- [ ] **Step 6:** Run `scripts/make_sim_copy.sh && cd python && uv run pytest -m sim tests/sim/test_sim_copy.py -v`. Expected: 3 passed.
- [ ] **Step 7:** Commit: `git add -A && git commit -m "feat: patcher, bridge loader, reproducible sim copy"`

### Task 2: Python protocol and bridge server

**Files:**
- Create:
  - `python/optcg_ai/protocol.py`
  - `python/optcg_ai/server.py`
  - `python/optcg_ai/agents.py` (`RandomAgent` only)
  - `python/tests/test_protocol.py`
  - `python/tests/test_server.py`

**Interfaces:**
- Produces:
  - Dataclasses `Hello`, `Config`, `Decision`, `Act`, `GameEnd`, `Quit`, `ErrorMsg`, with fields exactly as in Wire formats.
  - `encode(msg) -> bytes` (one line, `\n`-terminated).
  - `decode(line: bytes) -> Hello | Decision | GameEnd | ErrorMsg`, raising `ProtocolError` on unknown type or missing field.
  - `@dataclass Matchup(game: int, deck_a: str, deck_b: str, agents: tuple[str, str], mode: str)`, where `mode` is `"train"` or `"eval"`.
  - `class Matchmaker(Protocol)` with `def next_game(self, worker: int) -> Matchup | None` (`None` means send `quit`).
  - `class Policy(Protocol)`:
    - `def begin_game(self, worker: int, m: Matchup) -> None`
    - `async def act(self, worker: int, d: Decision) -> int`
    - `def end_game(self, worker: int, e: GameEnd) -> None`
    - `def abort_game(self, worker: int, game: int, reason: str) -> None`
  - `class BridgeServer(policy, matchmaker, host="127.0.0.1", port=0)`:
    - `async start() -> int` (the bound port)
    - `async stop()`
    - `stats: dict[str, int]`, with keys `decisions`, `games`, `noops`, `stalls`, `aborts`, `disconnects`, `forced`
  - `class RandomAgent(seed: int)` with `def choose(self, d: Decision) -> int`.
  - `class RandomPolicy(seed: int)`: a `Policy` where both seats use `RandomAgent` and nothing is recorded.

- [ ] **Step 1:** Tests in `test_protocol.py`:
  - Round-trip every message type.
  - Decoding `{"type":"nope"}` raises `ProtocolError`.
  - A `decision` without `actions` raises `ProtocolError`.
- [ ] **Step 2:** Tests in `test_server.py`, using a fake worker over `asyncio.open_connection`:
  - `test_full_game_flow`: send hello, receive config with the matchup's decks, send 3 decisions (each answered with `act` and an index within range), send game_end, receive `quit` when the matchmaker returns `None`. Assert `policy.end_game` was called once and `stats["games"] == 1`.
  - `test_disconnect_mid_game_aborts`: close the connection after one decision. Assert `policy.abort_game(worker, game, "disconnect")` was called and `stats["disconnects"] == 1`.
  - `test_stall_end_counts`: a game_end with `reason` `stall:X:Y` increments `stats["stalls"]` and calls `abort_game`, not `end_game`.
- [ ] **Step 3:** Run `uv run pytest tests/test_protocol.py tests/test_server.py -v`. Expected: FAIL.
- [ ] **Step 4:** Implement with `asyncio.start_server`, one task per connection, and line framing via `StreamReader.readline`.
- [ ] **Step 5:** Run the same command. Expected: all pass.
- [ ] **Step 6:** Commit: `feat: bridge wire protocol and asyncio server`

### Task 3: Bridge game loop: menus, state, buttons and raw clicks, game end

**Files:**
- Create:
  - `bridge/Engine.cs`
  - `bridge/BridgeClient.cs`
  - `bridge/BridgeBehaviour.cs`
  - `bridge/GameDriver.cs`
  - `bridge/StateWriter.cs`
  - `bridge/GameAction.cs`
  - `bridge/Progress.cs`
  - `bridge/ActionEnumerator.cs` (interim)
  - `bridge/ActionExecutor.cs` (interim)
  - `python/optcg_ai/workers.py`
  - `python/tests/sim/conftest.py`
  - `python/tests/sim/test_bridge_games.py`

**Interfaces:**
- Consumes: Task 2's `BridgeServer` and `RandomAgent`; Task 1's sim copy.
- Produces:
  - `workers.install_decks(decks: dict[str, Path], data_dir: Path) -> None`
  - `workers.launch(app: Path, port: int, worker: int, log_dir: Path, extra_args: list[str] = []) -> subprocess.Popen`
  - `class WorkerPool(app, port, log_dir, n)`, with `start()`, `restart_dead() -> list[int]`, and `stop()`.
  - Test helper `run_games(policy_factory, n_games: int, workers: int = 1, extra_args=[]) -> RunResult(ends: list[GameEnd], decisions: list[Decision], stats: dict)` in `tests/sim/conftest.py`.
    - It uses an `AlternatingMatchmaker(("rocks", "buggy_user"))` that swaps `deck_a`/`deck_b` each game.
    - It wraps the policy to capture every decision.
  - C#:
    - `Engine.Validate()` throws, listing missing members.
    - `StateWriter.Write(gls) -> JObject` (state schema above).
    - `Progress.Signature(gls) -> string`.

- [ ] **Step 1:** In `test_bridge_games.py`, write `test_random_games_complete`: `run_games(RandomPolicy, n_games=5)`. Assert:
  - 5 game_ends, all `reason == "win"`, each with `winner in (0, 1)` and `turns >= 3`;
  - every decision has 2 or more actions;
  - `state.players[actor].hand` is non-empty in at least one decision;
  - the decks alternate seats between games (`rocks` is `deck_a` in games 0, 2, 4).
- [ ] **Step 2:** Run `uv run pytest -m sim tests/sim/test_bridge_games.py::test_random_games_complete -v`. Expected: FAIL.
- [ ] **Step 3:** Implement the bridge.
  - Port the spike's menu flow (`PlayOffline`, then `SinglePlayer`, then `SoloSelf`), deck setup, and `Rematch` into `GameDriver`.
  - Set the prefs from Global Constraints at each game start.
  - The interim enumerator returns:
    - the active `go_ChoiceButton1..4` and guess buttons, minus `BackToMain`, `Rematch`, `HostNetwork`, `HostServer`, `JoinNetwork`, `OpponentDisconnect`, `ShowFullDeck`, `PeekMyLife`, `PeekOppLife` and `ShowOnlyValid`;
    - `click` actions for active cards in both players' hand, leader, characters, stage and DON cost area, plus `lgo_TopDeck` and `lgo_ActionChoices`.
  - Before each message, read actor = `gsv_CurrentGame.iPlayerAction`.
  - Winner = `go_YouWin.activeSelf ? 0 : 1` at `GameOver`.
  - The `log` delta comes from `currentCombatLog`.
  - Send `game_end` with `reason:"decision_cap"` past `MaxDecisions`.
- [ ] **Step 4:** Run the same test. Expected: PASS. Noops will be high, which Task 4 fixes.
- [ ] **Step 5:** Commit: `feat: bridge plays full solo games driven by Python`

### Task 4: Exact legal actions and macros

**Files:**
- Modify: `bridge/ActionEnumerator.cs`, `bridge/ActionExecutor.cs`, `bridge/Engine.cs`
- Create: `python/tests/sim/test_legal_actions.py`
- Create: `python/tests/fixtures/decisions/*.json`, written by the test

**Interfaces:**
- Consumes: the Task 3 loop.
- Produces: an exact action list per state, as specified below. Also `python/tests/fixtures/decisions/` with at least 30 recorded `decision` messages that cover phases `PlayerTurn_Action`, `Attack_WaitOnCounters`, `Attack_WaitOnBlocker`, `Start_WaitOnMulliganChoice`, and at least one with `shown` non-empty. Tasks 5 and 6 use them.

| State | Actions |
| --- | --- |
| `PlayerTurn_Action` | For each own hand/leader/character/stage card: select it with `HandleMouseClickCard`, read the active buttons, then `ChoiceButtonClicked(Cancel)`. That yields the `deploy`, `ability` and attack-capable cards. Attack targets come from the engine's predicates (`CardCanAttackLeader`, rested-or-`CardCanAttackActive`, `!AttackTargetIsInvalidDueToField`, cost-X check; see notes §1.2). `attach` to own leader and each character when an untapped DON exists. Always `end_turn`. |
| `Attack_WaitOnBlocker` | `NoBlocker` plus `click` on own cards passing `CardCanBlock`. |
| `Attack_WaitOnCounters` | `ResolveAttack` plus `click` on hand cards with `CardsCounterAmount > 0`, or counter events the actor can afford. |
| `acaActive != null` | Active buttons, plus `click` on cards passing `CheckCardIsViableTargetV3(acaActive, go)` from all zones and `lgo_TopDeck`. |
| `lgo_ActionChoices.Count > 0` | `click` each. |
| `Action_SelectingDeploySwap` | Own characters. |
| `Attack_HandlingConfusion` | Own hand. |
| `EndTurnEqualDon` | DON passing `CardIsReturnableDonCard`. |
| Anything else | Active buttons only. |

- [ ] **Step 1:** Tests in `test_legal_actions.py`:
  - `test_no_noops_no_stalls`: 20 random games; `sum(e.noops) == 0`; `stats["stalls"] == 0`; all `reason == "win"`. Save a stratified sample of decisions to `fixtures/decisions/`.
  - `test_main_phase_uses_macros_only`: every decision with `phase == "PlayerTurn_Action"` has actions only of kind `deploy`, `ability`, `attack`, `attach`, `end_turn`.
  - `test_unenumerable_state_aborts_cleanly`: run with `extra_args=["-optcgDebugNoActions"]` and `n_games=1`. Expect a game_end within 120 s whose reason starts with `stall:`, after which the worker accepts the next config.
- [ ] **Step 2:** Run `uv run pytest -m sim tests/sim/test_legal_actions.py -v`. Expected: FAIL (noops > 0).
- [ ] **Step 3:** Implement the per-state enumeration above.
  - Executor macros follow the Wire formats table.
  - After each non-macro action, compare `Progress.Signature` before and after. If it's unchanged, set `last_noop` and count it.
  - Stall: no actions and an unchanged signature for `StallFrames` frames. Then send `stall:<phase>:<button types>`, `Rematch`, and continue.
  - When a noop shows up in testing, fix the enumerator for that state. Don't filter it in Python.
- [ ] **Step 4:** Run the same command. Expected: 3 passed.
- [ ] **Step 5:** Commit: `feat: exact legal actions with main-phase macros`

### Task 5: Card features, reveal tracking, information filter

**Files:**
- Create:
  - `python/optcg_ai/cards.py`
  - `python/optcg_ai/reveals.py`
  - `python/optcg_ai/infofilter.py`
  - `python/tests/test_cards.py`
  - `python/tests/test_reveals.py`
  - `python/tests/test_infofilter.py`
  - `python/tests/fixtures/rz1/*.txt`: RZ1 and "Reveal" lines extracted from 2 of Zach's logs, with player names replaced by `P1`/`P2` and no chat.

**Interfaces:**
- Produces:
  - `CardDB.from_dump(path: Path) -> CardDB`, with:
    - `index(card_id) -> int` (0 = unknown)
    - `size -> int`
    - `features(card_id) -> np.ndarray[F_CARD]`, where `F_CARD = 23`: type one-hot (4), colors (6), cost/10, power/10000, counter/2000, 10 keyword flags (Blocker, Rush, DoubleAttack, Banish, Trigger, OnPlay, ActivateMain, Counter-event, OnKO, WhenAttacking), read from `actionV3s`/`cardActions`.
  - `load_deck(path) -> Deck(leader: str, cards: Counter[str])`.
  - `RevealTracker`, with `feed(lines: list[str])`, `known_in_hand(seat) -> Counter[str]`, and `reset()`. Rules:
    1. Any RZ1 move into hand (zone 1) from zones 2, 6, 7 or 8 is known to the other seat.
    2. A move into hand from deck or life (0 or 3) is known if the other seat's visibility flag is 1 (`vp` for seat 0, `ve` for seat 1).
    3. A text line containing `Reveal` and `link="<ID>"` marks `<ID>` pending. The next RZ1 move of `<ID>` into a hand makes it known.
    4. Any move of `<ID>` out of a hand decrements that seat's known count, with a floor of 0.

    RZ1 owner 1 maps to seat 0 and owner 2 to seat 1.
  - `build_view(state: dict, seat: int, tracker: RevealTracker, decks: dict[int, Deck]) -> SeatView`, a dataclass with:
    - `seat`, `phase`, `turn`, `my_turn`, `counter_amount`
    - `me: SideView`, `opp: SideView`, each with leader, characters, stage (lists of `CardView`), `trash: list[str]`, `life_count`, `life_face_up: list[str]`, `hand_count`, `deck_count`, and the three DON counts
    - `my_hand: list[CardView]`
    - `opp_known_hand: Counter[str]`
    - `my_pool: Counter[str]`: my decklist minus my hand, field, trash and face-up life
    - `opp_pool: Counter[str]`: opp decklist minus opp field, trash, known hand and face-up life
    - `shown: list[CardView]`
    - `attacker` and `defender`: `CardView | None`
    - `my_leader_id`, `opp_leader_id`
    - `uid_index: dict[int, CardView]`: every uid the actor may see

- [ ] **Step 1:** Write the tests.
  - `test_cards.py`:
    - The dump has ≥ 2,900 cards.
    - EB04-038's features have the Blocker flag set.
    - OP13-001 is a Leader with colors Red and Green.
    - `load_deck("decks/rocks.txt").cards.total() == 50`.
  - `test_reveals.py`: one test per rule above, using synthetic lines like `RZ1|10|2|OP16-056|2|0|1|3|1|1|0|0|0`, plus `test_real_log_snippet_has_no_negative_counts`.
  - `test_infofilter.py`, over all recorded fixture decisions, for both seats:
    - `test_no_unknown_opp_hand_ids`: for every opp hand card not in `known_in_hand`, its uid is absent from `uid_index`.
    - `test_no_deck_or_facedown_life`: no uid from either deck or any face-down life (own included) is in `uid_index`.
    - `test_pools_count_correctly`: `my_pool.total()` equals my deck count plus face-down life count.
    - `test_every_action_card_visible`: every `card`/`target` uid in the decision's actions is in `uid_index` (the actor can see it).
- [ ] **Step 2:** Run `uv run pytest tests/test_cards.py tests/test_reveals.py tests/test_infofilter.py -v`. Expected: FAIL.
- [ ] **Step 3:** Implement.
- [ ] **Step 4:** Run the same command. Expected: all pass.
- [ ] **Step 5:** Commit: `feat: card features, reveal tracker, information filter`

### Task 6: Encoding and the policy/value network

**Files:**
- Create:
  - `python/optcg_ai/encode.py`
  - `python/optcg_ai/model.py`
  - `python/tests/test_encode.py`
  - `python/tests/test_model.py`

**Interfaces:**
- Consumes: `SeatView`, `CardDB`, and Decision `actions`.
- Produces:
  - `ZONES` (fixed order): `MY_LEADER`, `MY_CHAR`, `MY_STAGE`, `MY_HAND`, `MY_TRASH`, `MY_LIFE_UP`, `MY_POOL`, `OPP_LEADER`, `OPP_CHAR`, `OPP_STAGE`, `OPP_KNOWN_HAND`, `OPP_TRASH`, `OPP_LIFE_UP`, `OPP_POOL`, `SHOWN`.
  - `ACTION_KINDS = ["button","click","deploy","ability","attack","attach","end_turn"]`.
  - `encode(view: SeatView, actions: list[dict], db: CardDB) -> Encoded`, with tensors:
    - `tok_card` `[T]` long
    - `tok_zone` `[T]` long
    - `tok_feat` `[T, F_TOK=8]`: power/10000, cost/10, rested, don/10, sick, silenced, count/4, is_pool
    - `scalars` `[F_SCALAR]`: turn/20, my_turn, life counts/5, hand counts/10, deck counts/50, DON counts/10, counter/10000, plus a one-hot of the `GameplayState` index (46)
    - `act_kind` `[A]`, `act_button` `[A]` (`ButtonChoiceType` index, or 0), `act_choice` `[A]` clipped to 0–15
    - `act_src` `[A]`, `act_tgt` `[A]`: token index or −1
  - `collate(list[Encoded]) -> Batch` (padded, with masks).
  - `PolicyValueNet(n_cards: int, d: int = 128, layers: int = 2, heads: int = 4)`: `forward(batch) -> (logits [B, A_max], value [B])`. Padded actions get −inf logits; value is in [−1, 1].
  - Token encoder: card embedding plus a linear over `CardDB` static features, a zone embedding, and a linear over `tok_feat`, then a masked TransformerEncoder. Pooled tokens plus the scalars go into an MLP to make `h`. An action embeds its kind, button and choice, plus the src/tgt token outputs (zero when −1). Logit = MLP([h, a]). Value = tanh(MLP(h)).
  - `save(net, path)` / `load(path, n_cards) -> PolicyValueNet`.
- [ ] **Step 1:** Write the tests.
  - `test_encode.py`:
    - `test_hidden_info_invariance`: take a fixture decision, swap the ids of the opponent's unknown hand cards with other ids from their deck, and shuffle both decks and face-down life. `encode` must give tensors identical to the original.
    - `test_action_pointers_valid`: every `act_src`/`act_tgt` is −1 or less than T.
    - `test_collate_pads`: 3 decisions with different A produce `logits.shape[1] == max A`.
  - `test_model.py`:
    - Padded logits are −inf.
    - A softmax over each row's valid actions sums to 1.
    - The value is in [−1, 1].
    - Two forward passes in eval mode are identical.
    - Save then load gives identical outputs.
- [ ] **Step 2:** Run `uv run pytest tests/test_encode.py tests/test_model.py -v`. Expected: FAIL.
- [ ] **Step 3:** Implement.
- [ ] **Step 4:** Run the same command. Expected: all pass.
- [ ] **Step 5:** Commit: `feat: state/action encoding and policy-value network`

### Task 7: PPO

**Files:**
- Create: `python/optcg_ai/ppo.py`, `python/tests/test_ppo.py`

**Interfaces:**
- Produces:
  - `@dataclass Step(enc: Encoded, action: int, logp: float, value: float)`
  - `@dataclass Trajectory(player: str, steps: list[Step], reward: float)` (+1 for a win, −1 for a loss)
  - `gae(values: np.ndarray, reward: float, gamma: float, lam: float) -> tuple[np.ndarray, np.ndarray]` (advantages, returns). The reward arrives only after the last step, and the bootstrap value after the end is 0.
  - `@dataclass PPOConfig(lr=3e-4, clip=0.2, epochs=4, minibatch=1024, ent_coef=0.01, vf_coef=0.5, max_grad_norm=0.5, gamma=1.0, lam=0.95)`
  - `ppo_update(net, opt, trajs: list[Trajectory], cfg: PPOConfig, device) -> dict[str, float]`, with keys `loss_pi`, `loss_v`, `entropy`, `approx_kl`, `clip_frac`. Advantages are normalized per update.
- [ ] **Step 1:** Write the tests.
  - `test_gae_lambda_one`: values `[0.0, 0.5]`, reward 1, gamma 1, lam 1 give advantages `[1.0, 0.5]` and returns `[1.0, 1.0]`.
  - `test_gae_lambda_095`: same inputs with lam 0.95 give advantages `[0.975, 0.5]`.
  - `test_update_moves_policy_toward_rewarded_action`: on 64 copies of one fixture decision, action 0 rewarded +1 and action 1 rewarded −1. After 20 updates, softmax(action 0) is greater than its initial value plus 0.2.
  - `test_update_reports_finite_stats`.
- [ ] **Step 2:** Run `uv run pytest tests/test_ppo.py -v`. Expected: FAIL.
- [ ] **Step 3:** Implement.
- [ ] **Step 4:** Run the same command. Expected: all pass.
- [ ] **Step 5:** Commit: `feat: GAE and PPO update`

### Task 8: Self-play training loop

**Files:**
- Create:
  - `python/optcg_ai/agents.py` (add `NetAgent`)
  - `python/optcg_ai/selfplay.py`
  - `python/optcg_ai/train.py`
  - `scripts/train.sh`
  - `python/tests/test_selfplay.py`
  - `python/tests/sim/test_train_smoke.py`
  - `README.md`

**Interfaces:**
- Consumes: everything above.
- Produces:
  - `NetAgent(net, device, max_batch=64, max_wait_ms=2)` with `async choose(enc) -> (action, logp, value)`. It batches across concurrent requests and samples in train mode, or takes the argmax when `greedy=True`.
  - `TrainConfig`, a dataclass, with CLI flags of the same names:
    - `run`
    - `players: dict[str,str]`, default `{"rocks": "decks/rocks.txt", "buggy_user": "decks/buggy_user.txt"}`
    - `meta`, default `"rocks"`
    - `expected_meta_winrate`, default 0.453
    - `workers=4`, `games_per_update=64`, `ppo: PPOConfig`, `league_prob=0.2`
    - `checkpoint_every=5`, `eval_every=10`, `eval_games=40`, `plateau_lookback=50`, `plateau_threshold=0.55`, `band=0.05`
    - `device="cpu"`, `seed=0`, `stop_when_done=False`, `max_hours=None`
    - `warm_start: dict[str, str]`, mapping player to checkpoint path for later decks
  - `SelfPlayPolicy` implements `Policy`:
    - It keeps a `RevealTracker` and `Deck`s per game.
    - It routes each decision by actor seat to the agent named in `Matchup.agents`: a player name means the current net, `"<player>@<update>"` a frozen past checkpoint, `"random"` a `RandomAgent`.
    - It records `Step`s only for current-net seats in train mode.
    - On `end_game` it emits `Trajectory`s with reward from the winner.
    - On `abort_game` it drops them.
  - `LeagueMatchmaker`:
    - Train mode: decks alternate seats each game; each seat is the current net, except that with probability `league_prob` one side is a random past checkpoint of that player.
    - Eval mode: a fixed schedule of `eval_games` per pairing:
      - current meta vs `random` Buggy
      - current Buggy vs `random` meta
      - current meta vs the meta player's look-back checkpoint, with Buggy current
      - current Buggy vs the Buggy player's look-back checkpoint, with meta current
  - `train.main(argv) -> int`:
    - Run `install_decks` for every configured player into the sim copy's data folder.
    - Start the server and a `WorkerPool`, then collect trajectories until there are `games_per_update` train games.
    - Inference runs on CPU. PPO updates run on `device`.
    - Run `ppo_update` per player on its own trajectories.
    - Every `checkpoint_every` updates, save atomically to `runs/<run>/checkpoints/<player>@<update>.pt`, including the optimizer and counters, plus `state.json` with the league and hours.
    - Every `eval_every` updates, run the eval schedule.
    - Log to TensorBoard and `metrics.csv`:
      - `update`, `games`, `hours`, `games_per_hour`
      - `selfplay_meta_winrate` (rolling over the last 500 train games)
      - the four eval win rates
      - noops, stalls, aborts, disconnects
      - the PPO stats per player
    - The done check uses the Global Constraints criteria. On success it writes `DONE.json` and logs `DONE criteria met`, and it exits if `stop_when_done`.
    - Each loop calls `WorkerPool.restart_dead()`.
    - `--resume` loads `state.json` and the latest checkpoints.
- [ ] **Step 1:** Write the tests.
  - `test_selfplay.py`, with fake decisions from the fixtures:
    - The matchmaker alternates seats.
    - About `league_prob` of train games include a past checkpoint (within ±0.1 over 1,000 draws).
    - The eval schedule covers all four pairings.
    - The policy records steps only for current-net seats.
    - `abort_game` discards the game's steps.
    - With expected 0.453, the done check is true on two consecutive evals at 0.52/0.53 with self-play at 0.46, and false when self-play is 0.60.
  - `tests/sim/test_train_smoke.py`:
    - Run `train.main` with `workers=2`, `games_per_update=4`, `eval_every=1`, `eval_games=2`, `checkpoint_every=1` for 2 updates. Partway through, kill one sim process.
    - Assert that checkpoints for both players exist, that `metrics.csv` has rows for updates 1 and 2, that `disconnects >= 1`, and that the run finished.
    - Then run with `--resume` for 1 more update and assert that `metrics.csv` gains update 3.
- [ ] **Step 2:** Run `uv run pytest tests/test_selfplay.py -v && uv run pytest -m sim tests/sim/test_train_smoke.py -v`. Expected: FAIL.
- [ ] **Step 3:** Implement.
- [ ] **Step 4:** Run the same commands. Expected: all pass.
- [ ] **Step 5:** Write the `README.md` sections: setup (`scripts/make_sim_copy.sh`, `uv sync`), train (`scripts/train.sh --run rocks_v1`), monitor (`uv run tensorboard --logdir runs`), and stop/resume.
- [ ] **Step 6:** Commit: `feat: self-play training loop with league, eval, checkpoints and done check`

### Task 9: Start the Rocks vs Buggy run

**Files:** none new. `runs/rocks_v1/` is produced.

- [ ] **Step 1:** Run the full suite: `cd python && uv run pytest && uv run pytest -m sim`. Expected: all pass.
- [ ] **Step 2:** Throughput check. Run `scripts/train.sh --run throughput_probe --max-hours 0.1` and read `games_per_hour` from `metrics.csv`. If it's under 1,000 with 4 workers, try 3 and 5 workers and keep the best.
- [ ] **Step 3:** Start the real run in the background: `scripts/train.sh --run rocks_v1`.
- [ ] **Step 4:** After 30 minutes, read `metrics.csv` and check that:
  - games are flowing;
  - noops and stalls are under 1% of games;
  - eval win rate against `random` is rising for both players.
- [ ] **Step 5:** Commit any config tuning: `chore: tune worker count and start rocks_v1`
