using System;
using System.Collections.Generic;
using System.Linq;
using Newtonsoft.Json.Linq;
using UnityEngine;

namespace OptcgBridge
{
    /// <summary>
    /// Runs solo games for the trainer: menus, game start, one action per frame, game end, and the aborts
    /// (stall, decision cap) that keep a worker from ever hanging.
    /// </summary>
    internal sealed class GameDriver
    {
        readonly BridgeArgs args;
        readonly BridgeClient client;
        GameplayLogicScript gls;
        HostJoinScript menu;
        int menuStep;           // 0 = sign-in screen, 1 = main menu, 2 = solo picker shown
        JObject config;         // current game's config; null after quit
        bool inGame;
        int decisions, forced, noops, step;
        int probeFailsAtStart;
        bool lastNoop;
        int logCursor;
        string stallSignature;
        int stallFrames;

        public bool Quit { get; private set; }

        readonly ScriptedHuman scripted;
        readonly ViewCheck viewCheck;
        HumanRecorder recorder;
        JArray openActionsJson;
        JArray carriedLog;
        internal static readonly System.Collections.Generic.Queue<string> lastHumanInputs = new System.Collections.Generic.Queue<string>();
        string openSignature;
        int humanMoves, unattributed, leftoverFrames, ignoredFrames;
        bool concedeRequested;
        bool awaitingConfig;
        int waitedFrames, lastWaitedFrames;
        int? first;
        bool firstTurnStarted, firstMulliganHandedOver;
        float lastMoveTime;

        /// <summary>A decision sent to the trainer in human-seat mode whose answer hasn't arrived. The window keeps
        /// drawing while it waits; the answer is only played if the game is still where the question was asked.</summary>
        sealed class PendingAsk
        {
            public List<GameAction> Actions;
            public int Actor;
            public bool Forced;
            public string Signature;
            public int Frames;
            public System.Diagnostics.Stopwatch Waited = System.Diagnostics.Stopwatch.StartNew();
        }
        PendingAsk pending;
        int thinkFrames;
        static bool debugThinkConcedeDone;  // once per sim process

        public GameDriver(BridgeArgs args, BridgeClient client, JObject firstConfig)
        {
            this.args = args;
            this.client = client;
            config = firstConfig;
            if (args.HumanSeat.HasValue && args.ScriptedHumanSeed.HasValue)
                scripted = new ScriptedHuman(args.ScriptedHumanSeed.Value, args.ScriptedHumanPause, args.ScriptedHumanNoise);
            if (args.ScreenshotDir != null && !Application.isBatchMode)
                viewCheck = new ViewCheck(args.ScreenshotDir);
        }

        public void Tick()
        {
            if (gls == null && !Attach())
                return;

            if (menuStep == 0) { menu.PlayOffline(); menuStep = 1; return; }
            if (menuStep == 1) { menu.SinglePlayer(); menuStep = 2; return; }

            if (awaitingConfig)
            {
                // Between games the sim keeps drawing frames (the window stays responsive) until the trainer
                // sends the next game.
                waitedFrames++;
                if (args.DebugConcedeWhileWaiting)
                    concedeRequested = true;  // test only: as if Concede were clicked during the wait
                if (!client.TryReceive(out var next))
                    return;
                if ((string)next["type"] == "act")
                {
                    // The answer to a decision of the game that just ended: never the next game's setup.
                    Debug.Log("[optcg] dropped a late answer after the game ended");
                    return;
                }
                awaitingConfig = false;
                lastWaitedFrames = waitedFrames;
                if ((string)next["type"] == "quit")
                {
                    config = null;
                    Quit = true;
                    return;
                }
                config = next;
                if (gls.go_YouWin != null) gls.go_YouWin.SetActive(false);
                if (gls.go_YouLose != null) gls.go_YouLose.SetActive(false);
                Engine.Rematch(gls);
                return;
            }

            if (!inGame)
            {
                if (gls.e_CurrentState == GameplayState.MainMenu)
                    StartGame();
                return;
            }

            if (concedeRequested || (args.DebugConcedeAtTurn > 0 && gls.gsv_CurrentGame.iTurnNumber >= args.DebugConcedeAtTurn))
            {
                concedeRequested = false;
                if (gls.e_CurrentState != GameplayState.GameOver && args.HumanSeat.HasValue)
                {
                    EndGame("concede", 1 - args.HumanSeat.Value);
                    return;
                }
            }

            if (gls.e_CurrentState == GameplayState.GameOver)
            {
                int winner = gls.go_YouWin != null && gls.go_YouWin.activeSelf ? 0 : 1;
                EndGame("win", winner);
                return;
            }

            if (pending != null)
            {
                AwaitAnswer();
                return;
            }

            viewCheck?.Tick(gls, (int)config["game"]);

            // Solo mode always resets seat 0 to go first (CleanupMatch); the engine's StartGame reads
            // iPlayerGoesFirst when turn 1 begins, so a configured first player is set until then.
            if (first.HasValue && gls.gsv_CurrentGame.iTurnNumber == 0)
                gls.gsv_CurrentGame.iPlayerGoesFirst = first.Value;
            // The engine's solo mulligan assumes whoever goes first decides first: a keep or mulligan by the
            // first player hands the decision to the other, one by the second player starts the game. Solo mode
            // always opens the mulligan on seat 0, so when seat 1 goes first it gets the decision before anyone
            // decides; otherwise seat 0's keep would start the game before seat 1 mulliganed or was dealt life.
            if (first == 1 && !firstMulliganHandedOver && gls.e_CurrentState == GameplayState.Start_WaitOnMulliganChoice
                && gls.gsv_CurrentGame.iPlayerAction == 0
                && gls.Lps_Players.Count == 2
                && gls.Lps_Players.All(p => (p.Lgo_MyHand?.Count ?? 0) > 0 && (p.Lgo_MyLifeDeck?.Count ?? 0) == 0))
            {
                firstMulliganHandedOver = true;
                gls.gsv_CurrentGame.iPlayerAction = 1;
                return;
            }
            // StartGame only runs the turn start (PlayerTurn_Start) when seat 0 goes first; for seat 1 it waits in
            // PlayerTurn_Action for a multiplayer opponent's client that solo mode doesn't have. Start it once.
            if (first == 1 && !firstTurnStarted && gls.gsv_CurrentGame.iTurnNumber == 1
                && gls.gsv_CurrentGame.iPlayerTurn == 1 && gls.e_CurrentState == GameplayState.PlayerTurn_Action)
            {
                firstTurnStarted = true;
                gls.e_CurrentState = GameplayState.PlayerTurn_Start;
                return;
            }

            // The actor is read before enumerating: main-phase probing can trigger the engine's solo-mode
            // reaction hand-off, and actions built for one player must never be sent as the other's.
            int actor = gls.gsv_CurrentGame.iPlayerAction;
            if (args.HumanSeat.HasValue && actor == args.HumanSeat.Value)
            {
                HumanSeatTick(actor);
                return;
            }
            if (recorder != null && recorder.IsOpen)
            {
                // Play left his seat: his decision is over. An action he chose did that, so it took; with none
                // chosen, the example is dropped and its log lines carried on.
                if (recorder.Chosen.HasValue)
                    SendHumanMove();
                else
                {
                    unattributed++;
                    carriedLog = recorder.Log;
                    recorder.Close();
                    scripted?.Clear();
                }
            }
            // Pace the AI for a person watching: nothing is probed or played until the delay has passed.
            if (args.HumanSeat.HasValue && args.AiDelayMs > 0
                && (Time.realtimeSinceStartup - lastMoveTime) * 1000f < args.AiDelayMs)
                return;
            var actions = args.DebugNoActions ? new List<GameAction>() : SafeEnumerate();
            if (gls.gsv_CurrentGame.iPlayerAction != actor)
                return;
            if (cancelledAbilities.Count > 0)
                actions = actions.Where(a => a.Kind != "ability" || !cancelledAbilities.Contains(Key(a))).ToList();
            if (actions.Count == 0)
            {
                TrackStall();
                return;
            }

            if (actions.Count == 1)
            {
                // Forced moves are otherwise uncounted by the cap, so a one-option toggle loop would grow a recording forever.
                if (args.SendForced && decisions + forced > args.MaxDecisions * 4)
                {
                    EndGame("decision_cap", null);
                    return;
                }
                forced++;
                if (args.SendForced && args.HumanSeat.HasValue)
                {
                    AskWithoutBlocking(actor, actions, true);
                    return;
                }
                Perform(args.SendForced ? actions[Ask(actor, actions, true)] : actions[0]);
                // A forced action that changes nothing would repeat every frame; let the stall guard end it.
                if (lastNoop)
                    TrackStall();
                else
                    ResetStall();
                return;
            }
            ResetStall();
            if (decisions >= args.MaxDecisions)
            {
                EndGame("decision_cap", null);
                return;
            }
            decisions++;
            if (args.HumanSeat.HasValue)
            {
                AskWithoutBlocking(actor, actions, false);
                return;
            }
            Perform(actions[Ask(actor, actions, false)]);
        }

        /// <summary>Human-seat mode: sends the decision and returns, so the sim keeps drawing (and Concede keeps
        /// working) while Rocks thinks. AwaitAnswer picks the answer up on a later frame.</summary>
        void AskWithoutBlocking(int actor, List<GameAction> actions, bool isForced)
        {
            SendDecision(actor, actions, isForced);
            pending = new PendingAsk
            {
                Actions = actions, Actor = actor, Forced = isForced,
                Signature = Progress.Signature(gls),
            };
        }

        /// <summary>One frame of waiting for Rocks's answer: nothing is enumerated, paced or counted as a stall.</summary>
        void AwaitAnswer()
        {
            thinkFrames++;
            pending.Frames++;
            if (args.DebugConcedeWhileThinking && !debugThinkConcedeDone && pending.Frames >= 30)
            {
                debugThinkConcedeDone = true;
                concedeRequested = true;  // test only: as if Concede were clicked during the think
            }
            if (!client.TryReceive(out var reply))
            {
                if (pending.Waited.ElapsedMilliseconds > client.ReceiveTimeoutMs)
                    throw new System.IO.IOException("no message from the trainer");
                return;
            }
            var type = (string)reply["type"];
            if (type != "act")
                throw new InvalidOperationException($"expected an act reply to the decision, got {type ?? "a message with no type"}");
            var ask = pending;
            pending = null;
            if (Progress.Signature(gls) != ask.Signature || gls.gsv_CurrentGame.iPlayerAction != ask.Actor)
            {
                Debug.LogWarning($"[optcg] the game changed while Rocks was thinking (actor {ask.Actor} -> {gls.gsv_CurrentGame.iPlayerAction}); ending it");
                EndGame("changed_while_thinking", null);
                return;
            }
            Perform(ask.Actions[(int)reply["index"]]);
            if (ask.Forced)
            {
                // A forced action that changes nothing would repeat every frame; let the stall guard end it.
                if (lastNoop)
                    TrackStall();
                else
                    ResetStall();
            }
        }

        /// <summary>Sends the decision to the trainer and returns the index of the action it picked. A forced one
        /// (a single option) is marked so the trainer records it without counting it as a choice.</summary>
        int Ask(int actor, List<GameAction> actions, bool isForced)
        {
            SendDecision(actor, actions, isForced);
            return (int)client.Receive()["index"];
        }

        void SendDecision(int actor, List<GameAction> actions, bool isForced)
        {
            var log = TakeLog();
            OldFormat.Note(gls, actions, log);
            var msg = new JObject
            {
                ["type"] = "decision",
                ["game"] = config["game"],
                ["step"] = step++,
                ["actor"] = actor,
                ["state"] = StateWriter.Write(gls),
                ["log"] = log,
                ["actions"] = new JArray(actions.Select(a => (JToken)a.ToJson(gls))),
                ["last_noop"] = lastNoop,
            };
            if (isForced)
                msg["forced"] = true;
            client.Send(msg);
        }

        /// <summary>
        /// The person's seat. The bridge never acts here and never probes while they are mid-action; it opens a
        /// decision (the legal actions, from its own enumerator) once nothing is selected, records which listed
        /// action their clicks complete, and sends it as a human_move. A scripted stand-in (tests) plays the
        /// same decisions through the same input gates.
        /// </summary>
        void HumanSeatTick(int actor)
        {
            // A person may think as long as they like while a decision of theirs is open. With none open, their
            // clicks are all dropped, so a long wait there (3x the stall limit) is a stall: the game ends as broken
            // and the next one starts. A scripted stand-in that stops making progress is a bug: same guard.
            if (scripted != null)
                TrackStall();
            else if (recorder.IsOpen)
                ResetStall();
            else
                TrackStall(args.StallFrames * 3);
            if (recorder.IsOpen)
            {
                if (recorder.Chosen.HasValue)
                {
                    // Recorded only once the game took the action: a press the engine ignored (End Turn while a
                    // DON is picked up, say) would be a wrong label kept for good.
                    if (GameSignature() != openSignature)
                    {
                        SendHumanMove();
                        return;
                    }
                    if (++ignoredFrames < 10)
                        return;
                    Debug.Log($"[optcg] human decision {recorder.Step}: the engine ignored the chosen action; not recorded");
                    ignoredFrames = 0;
                    recorder.Unchoose();
                    return;
                }
                ignoredFrames = 0;
                if (Settled() && GameSignature() != openSignature)
                {
                    // The game moved on without an action we could attribute: drop this example, reopen.
                    Debug.LogWarning($"[optcg] human decision {recorder.Step} changed the game without a listed action: {openSignature} -> {GameSignature()}");
                    unattributed++;
                    carriedLog = recorder.Log;  // its log lines still belong to the game: hand them on
                    recorder.Close();
                    scripted?.Clear();
                    return;
                }
                if (scripted != null)
                {
                    // A stand-in input that did nothing (its button never showed) leaves the decision open;
                    // like a person, pick again.
                    if (scripted.Busy)
                        scripted.Next();
                    else if (!Settled())
                        scripted.BackOut(gls);  // half-way through something (a stray DON pickup): Cancel it
                    else
                        scripted.Start(gls, recorder.Actions.ToList());
                }
                return;
            }
            if (!Settled())
            {
                // A card left selected with no decision open (an action that did nothing) would block every
                // later decision, and the gate would drop the person's own Cancel. Clear it as they would.
                if (++leftoverFrames >= 10 && (gls.acaPending?.Count ?? 0) == 0)
                {
                    leftoverFrames = 0;
                    using (InputHook.Bridge())
                        ActionEnumerator.ActiveButtons(gls).FirstOrDefault(b => b.myType == ButtonChoiceType.Cancel)?.ImClicked();
                }
                return;
            }
            leftoverFrames = 0;
            var actions = args.DebugNoActions ? new List<GameAction>() : SafeEnumerate(forPerson: true);
            if (gls.gsv_CurrentGame.iPlayerAction != actor || actions.Count == 0)
                return;
            recorder.Open(step++, actions, StateWriter.Write(gls), TakeLog());
            openActionsJson = new JArray(actions.Select(a => (JToken)a.ToJson(gls)));
            openSignature = GameSignature();
            scripted?.Start(gls, actions);
        }

        void SendHumanMove()
        {
            client.Send(new JObject
            {
                ["type"] = "human_move",
                ["game"] = config["game"],
                ["step"] = recorder.Step,
                ["actor"] = args.HumanSeat.Value,
                ["state"] = recorder.State,
                ["log"] = recorder.Log,
                ["actions"] = openActionsJson,
                ["chosen"] = recorder.Chosen.Value,
                ["intended"] = scripted?.LastStarted is int i ? (JToken)i : JValue.CreateNull(),
            });
            humanMoves++;
            lastMoveTime = Time.realtimeSinceStartup;
            recorder.Close();
            scripted?.Clear();
        }

        /// <summary>The person isn't half-way through an action of their own main phase: no card selected, no DON
        /// picked up. Selections the engine holds while it resolves something (an attacker while its target is
        /// chosen, a card whose effect is choosing targets, the AI's card while the person answers its effect) don't
        /// count.</summary>
        bool Settled()
        {
            bool mine = gls.gsv_CurrentGame.iPlayerTurn == args.HumanSeat.Value && gls.acaActive == null
                && (Engine.List(Engine.ActionChoices, gls)?.Count ?? 0) == 0;
            // A selection is judged by the screen, as ActionEnumerator.MainPhase does: selecting a card hides End
            // Turn. The engine can keep a stale go_PendingChoice with End Turn showing and nothing to cancel.
            // Picking up a DON puts the engine in Action_AttachingDon until the target is clicked; the AI's attach
            // does both clicks at once, so for the person it is still one action in progress.
            bool selecting = (gls.e_CurrentState == GameplayState.PlayerTurn_Action
                              && !ActionEnumerator.ActiveButtons(gls).Any(b => b.myType == ButtonChoiceType.EndTurn))
                || gls.e_CurrentState == GameplayState.Action_AttachingDon
                || (Engine.List(Engine.DonToAttach, gls)?.Count ?? 0) > 0;
            return !(mine && selecting);
        }

        /// <summary>The Progress signature without the selection and button parts, which change while a person
        /// is picking an action without the game moving.</summary>
        string GameSignature()
        {
            var sig = Progress.Signature(gls);
            int pc = sig.IndexOf("|pc:", StringComparison.Ordinal);
            return pc >= 0 ? sig.Substring(0, pc) : sig;
        }

        /// <summary>An enumeration failure is logged and treated as "no actions", so the stall guard ends
        /// the game cleanly instead of the worker dying.</summary>
        List<GameAction> SafeEnumerate(bool forPerson = false)
        {
            try
            {
                using (InputHook.Bridge())  // probe clicks are the bridge's own, never a person's
                    return ActionEnumerator.Enumerate(gls, aiPicksPutBacks: !forPerson);
            }
            catch (Exception e)
            {
                if (++enumerateErrors <= 50)
                    Debug.LogError($"[optcg] enumerate failed in {gls.e_CurrentState}: {e}");
                return new List<GameAction>();
            }
        }

        static int enumerateErrors;

        bool Attach()
        {
            var go = GameObject.Find("GameplayLogic");
            if (go == null)
                return false;
            gls = go.GetComponent<GameplayLogicScript>();
            menu = gls.go_MenuManager.GetComponent<HostJoinScript>();
            Engine.Validate();
            if (args.HumanSeat.HasValue)
            {
                gls.gameObject.AddComponent<HiddenView>().Init(gls, args.HumanSeat.Value);
                recorder = new HumanRecorder(gls, args.HumanSeat.Value);
                InputHook.Recorder = recorder;
                MakeConcedeButton();
            }
            StateWriter.IncludeView = args.DebugView;
            StateWriter.IncludeDonCards = args.DonCards;
            return true;
        }

        /// <summary>The sim's own Concede is multiplayer-only, and Back to Main would tear the game down mid-match.
        /// In human-seat mode Back to Main becomes Concede: the game ends as a loss for the person.</summary>
        void MakeConcedeButton()
        {
            var button = gls.go_ReturnToMainMenu != null ? gls.go_ReturnToMainMenu.GetComponent<UnityEngine.UI.Button>() : null;
            if (button == null)
                return;
            for (int i = 0; i < button.onClick.GetPersistentEventCount(); i++)
                button.onClick.SetPersistentListenerState(i, UnityEngine.Events.UnityEventCallState.Off);
            button.onClick.AddListener(() => concedeRequested = true);
            var label = gls.go_ReturnToMainMenu.GetComponentInChildren<TMPro.TMP_Text>(true);
            if (label != null)
                label.text = "Concede";
        }

        void StartGame()
        {
            gls.s_SelectedDeck = (string)config["deck_a"];
            first = config["first"] != null && config["first"].Type != JTokenType.Null ? (int?)(int)config["first"] : null;
            firstTurnStarted = false;
            firstMulliganHandedOver = false;
            Engine.EnemyDeck.SetValue(gls, (string)config["deck_b"]);
            gls.bAutoDraw = true;
            gls.bAutoNoBlock = true;
            gls.bAutoNoTrigger = true;
            gls.bConfirmEnd = false;
            gls.bConfirmCounter = false;
            gls.bConfirmDon = false;
            UnityEngine.Random.InitState((int)config["seed"]);
            // Autosave is patched out, so the bridge is the only reader of this list; clear it per game.
            gls.currentCombatLog?.Clear();
            logCursor = 0;
            decisions = forced = noops = step = 0;
            thinkFrames = 0;
            pending = null;
            humanMoves = unattributed = 0;
            concedeRequested = false;  // a Concede click between games doesn't concede this one
            recorder?.Close();
            if (recorder != null)
                recorder.OffList = 0;
            carriedLog = null;
            probeFailsAtStart = ActionEnumerator.ProbeFailures;
            lastNoop = false;
            stallFrames = 0;
            stallSignature = null;
            justActivated = null;
            cancelledAbilities.Clear();
            menu.SoloSelf();
            inGame = true;
        }

        // An ability the AI activated and cancelled at once is not offered again until it does something other than
        // activate or cancel: the cancel puts the game back as it was, and activate, cancel, activate... was the you
        // bot's 100-cycle stall (a player that always takes its favourite move would never get out).
        string justActivated;
        readonly HashSet<string> cancelledAbilities = new HashSet<string>();

        string Key(GameAction a) => a.ToJson(gls).ToString(Newtonsoft.Json.Formatting.None);

        void TrackCancelledAbility(GameAction a, string key)
        {
            if (a.Kind == "ability")
                justActivated = key;
            else if (a.Kind == "button" && a.Button == nameof(ButtonChoiceType.Cancel))
            {
                if (justActivated != null)
                    cancelledAbilities.Add(justActivated);
                justActivated = null;
            }
            else
            {
                justActivated = null;
                cancelledAbilities.Clear();
            }
        }

        void Perform(GameAction a)
        {
            lastMoveTime = Time.realtimeSinceStartup;
            TrackCancelledAbility(a, Key(a));
            var phase = gls.e_CurrentState;
            var json = a.ToJson(gls).ToString(Newtonsoft.Json.Formatting.None);
            var before = Progress.Signature(gls);
            try
            {
                using (InputHook.Bridge())
                    ActionExecutor.Execute(gls, a);
            }
            catch (Exception e)
            {
                Debug.LogWarning($"[optcg] action {json} threw in {phase}: {e.InnerException ?? e}");
            }
            lastNoop = Progress.Signature(gls) == before;
            if (lastNoop)
            {
                noops++;
                if (++noopLogs <= 200)
                    Debug.LogWarning($"[optcg] noop {json} in {phase} sig={before}");
            }
        }

        static int noopLogs;

        void ResetStall()
        {
            stallFrames = 0;
            stallSignature = null;
        }

        void TrackStall(int? limit = null)
        {
            var sig = Progress.Signature(gls);
            if (sig != stallSignature)
            {
                stallSignature = sig;
                stallFrames = 0;
                return;
            }
            if (++stallFrames < (limit ?? args.StallFrames))
                return;
            var buttons = string.Join(",", ActionEnumerator.ActiveButtons(gls).Select(b => b.myType.ToString()));
            var human = recorder == null ? "" : $" human: open={recorder.IsOpen} chosen={recorder.Chosen} settled={Settled()} "
                + $"pending={(Engine.Object(Engine.PendingChoice, gls) != null)} busy={scripted?.Busy} actor={gls.gsv_CurrentGame.iPlayerAction} "
                + $"listed=[{(recorder.IsOpen ? string.Join(",", recorder.Actions.Select(a => a.ToJson(gls).ToString(Newtonsoft.Json.Formatting.None))) : "")}] "
                + $"forcing={gls.bForcingOpponentAction} oppResolving={gls.bOpponentResolving} topdeck={Engine.List(Engine.TopDeck, gls)?.Count} "
                + $"raw=[{string.Join(",", new[] { gls.go_ChoiceButton1, gls.go_ChoiceButton2, gls.go_ChoiceButton3, gls.go_ChoiceButton4 }.Where(go => go != null && go.activeInHierarchy).Select(go => go.GetComponent<ChoiceButtonScript>()?.myType.ToString()))}] "
                + $"lastInputs={string.Join(">", lastHumanInputs)}";
            Debug.LogWarning($"[optcg] stall in {gls.e_CurrentState};{human} state={StateWriter.Write(gls)}");
            EndGame($"stall:{gls.e_CurrentState}:{buttons}", null);
        }

        /// <summary>Log lines since the last message, plus any carried from a human decision that closed without
        /// a recorded action (Python's reveal trackers need every line).</summary>
        JArray TakeLog()
        {
            var lines = gls.currentCombatLog ?? new List<string>();
            if (logCursor > lines.Count)
                logCursor = 0;
            var delta = new JArray(lines.Skip(logCursor).Select(l => (JToken)l));
            logCursor = lines.Count;
            if (carriedLog == null)
                return delta;
            var all = new JArray(carriedLog.Concat(delta));
            carriedLog = null;
            return all;
        }

        void EndGame(string reason, int? winner)
        {
            pending = null;
            if (recorder != null && recorder.IsOpen)
            {
                carriedLog = recorder.Log;  // a decision still open (he conceded on it): keep its lines
                recorder.Close();
            }
            client.Send(new JObject
            {
                ["type"] = "game_end",
                ["game"] = config["game"],
                ["winner"] = winner.HasValue ? (JToken)winner.Value : JValue.CreateNull(),
                ["turns"] = gls.gsv_CurrentGame?.iTurnNumber ?? 0,
                ["reason"] = reason,
                ["decisions"] = decisions,
                ["forced"] = forced,
                ["noops"] = noops,
                ["probe_fails"] = ActionEnumerator.ProbeFailures - probeFailsAtStart,
                ["human_moves"] = humanMoves,
                ["unattributed"] = unattributed,
                ["off_list"] = recorder?.OffList ?? 0,
                ["waited_frames"] = lastWaitedFrames,
                ["think_frames"] = thinkFrames,
                ["log"] = TakeLog(),
            });
            inGame = false;
            recorder?.Close();
            awaitingConfig = true;
            waitedFrames = 0;
        }
    }
}
