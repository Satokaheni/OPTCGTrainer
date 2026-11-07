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

        public GameDriver(BridgeArgs args, BridgeClient client, JObject firstConfig)
        {
            this.args = args;
            this.client = client;
            config = firstConfig;
        }

        public void Tick()
        {
            if (gls == null && !Attach())
                return;

            if (menuStep == 0) { menu.PlayOffline(); menuStep = 1; return; }
            if (menuStep == 1) { menu.SinglePlayer(); menuStep = 2; return; }

            if (!inGame)
            {
                if (gls.e_CurrentState == GameplayState.MainMenu)
                    StartGame();
                return;
            }

            if (gls.e_CurrentState == GameplayState.GameOver)
            {
                int winner = gls.go_YouWin != null && gls.go_YouWin.activeSelf ? 0 : 1;
                EndGame("win", winner);
                return;
            }

            // The actor is read before enumerating: main-phase probing can trigger the engine's solo-mode
            // reaction hand-off, and actions built for one player must never be sent as the other's.
            int actor = gls.gsv_CurrentGame.iPlayerAction;
            var actions = args.DebugNoActions ? new List<GameAction>() : SafeEnumerate();
            if (gls.gsv_CurrentGame.iPlayerAction != actor)
                return;
            if (actions.Count == 0)
            {
                TrackStall();
                return;
            }

            if (actions.Count == 1)
            {
                forced++;
                Perform(actions[0]);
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
            client.Send(new JObject
            {
                ["type"] = "decision",
                ["game"] = config["game"],
                ["step"] = step++,
                ["actor"] = actor,
                ["state"] = StateWriter.Write(gls),
                ["log"] = TakeLog(),
                ["actions"] = new JArray(actions.Select(a => (JToken)a.ToJson(gls))),
                ["last_noop"] = lastNoop,
            });
            var reply = client.Receive();
            int index = (int)reply["index"];
            Perform(actions[index]);
        }

        /// <summary>An enumeration failure is logged and treated as "no actions", so the stall guard ends
        /// the game cleanly instead of the worker dying.</summary>
        List<GameAction> SafeEnumerate()
        {
            try
            {
                return ActionEnumerator.Enumerate(gls);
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
            return true;
        }

        void StartGame()
        {
            gls.s_SelectedDeck = (string)config["deck_a"];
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
            probeFailsAtStart = ActionEnumerator.ProbeFailures;
            lastNoop = false;
            stallFrames = 0;
            stallSignature = null;
            menu.SoloSelf();
            inGame = true;
        }

        void Perform(GameAction a)
        {
            var phase = gls.e_CurrentState;
            var json = a.ToJson(gls).ToString(Newtonsoft.Json.Formatting.None);
            var before = Progress.Signature(gls);
            try
            {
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

        void TrackStall()
        {
            var sig = Progress.Signature(gls);
            if (sig != stallSignature)
            {
                stallSignature = sig;
                stallFrames = 0;
                return;
            }
            if (++stallFrames < args.StallFrames)
                return;
            var buttons = string.Join(",", ActionEnumerator.ActiveButtons(gls).Select(b => b.myType.ToString()));
            Debug.LogWarning($"[optcg] stall in {gls.e_CurrentState}; state={StateWriter.Write(gls)}");
            EndGame($"stall:{gls.e_CurrentState}:{buttons}", null);
        }

        JArray TakeLog()
        {
            var lines = gls.currentCombatLog ?? new List<string>();
            if (logCursor > lines.Count)
                logCursor = 0;
            var delta = new JArray(lines.Skip(logCursor).Select(l => (JToken)l));
            logCursor = lines.Count;
            return delta;
        }

        void EndGame(string reason, int? winner)
        {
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
                ["log"] = TakeLog(),
            });
            inGame = false;
            var next = client.Receive();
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
        }
    }
}
