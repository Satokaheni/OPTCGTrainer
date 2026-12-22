using System;

namespace OptcgBridge
{
    /// <summary>Bridge settings read from the sim's command line (-optcg* flags).</summary>
    public sealed class BridgeArgs
    {
        /// <summary>Trainer port. When absent the bridge stays idle and the sim runs normally.</summary>
        public int? Port;
        public int Worker;
        public string DumpCardsPath;
        /// <summary>Where to write the sim's deck rules, right after the card dump (see RulesDumper).</summary>
        public string DumpRulesPath;
        /// <summary>A folder of deck files (*.txt) to run through the sim's own deck check, once the cards are loaded;
        /// the answers go to answers.json in the same folder (see DeckChecker).</summary>
        public string CheckDecksPath;
        public int MaxDecisions = 3000;
        public int StallFrames = 600;
        /// <summary>Test hook: report no legal actions so the stall path can be exercised.</summary>
        public bool DebugNoActions;
        /// <summary>The seat a person plays through the UI; the bridge only acts for the other seat.</summary>
        public int? HumanSeat;
        /// <summary>Test only: a scripted stand-in plays the human seat with random legal actions, one input per frame.</summary>
        public int? ScriptedHumanSeed;
        /// <summary>Test only: frames the scripted human waits between the inputs of one action.</summary>
        public int ScriptedHumanPause;
        /// <summary>Test only: share of the stand-in's actions that start with a stray input (a click on any card,
        /// or a shown button the bridge didn't list), as a person's would.</summary>
        public float ScriptedHumanNoise;
        /// <summary>Test only: one screenshot per turn and a view.log of where each seat's hand is drawn.</summary>
        public string ScreenshotDir;
        /// <summary>Test only: each decision's state includes what the human-seat window shows.</summary>
        public bool DebugView;
        /// <summary>Human-seat mode: wait at least this long after the last move (either seat's) before each AI move,
        /// so a person can follow the AI's turn.</summary>
        public int AiDelayMs;
        /// <summary>Test only: concede for the human seat once this turn is reached (as if Concede were clicked).</summary>
        public int DebugConcedeAtTurn;
        /// <summary>Test only: request a concede while waiting between games (as if clicked then).</summary>
        public bool DebugConcedeWhileWaiting;
        /// <summary>Test only: once per sim process, request a concede the first time an answer from the trainer has
        /// been awaited for 30 frames (as if Concede were clicked while Rocks was thinking).</summary>
        public bool DebugConcedeWhileThinking;
        /// <summary>Send single-option decisions to the trainer too (marked forced) and play its reply, instead of
        /// playing them unseen, so a recorder sees every move of the game.</summary>
        public bool SendForced;
        /// <summary>Recorder only: each decision's state lists every DON!! card by itself (see StateWriter.DonCards).
        /// Off by default, because a reader that doesn't know the field takes it for a difference.</summary>
        public bool DonCards;

        public static BridgeArgs Parse(string[] argv)
        {
            var a = new BridgeArgs();
            for (int i = 0; i < argv.Length; i++)
            {
                string next = i + 1 < argv.Length ? argv[i + 1] : null;
                switch (argv[i])
                {
                    case "-optcgDonCards": a.DonCards = true; break;
                    case "-optcgPort": a.Port = int.Parse(next); i++; break;
                    case "-optcgWorker": a.Worker = int.Parse(next); i++; break;
                    case "-optcgDumpCards": a.DumpCardsPath = next; i++; break;
                    case "-optcgDumpRules": a.DumpRulesPath = next; i++; break;
                    case "-optcgCheckDecks": a.CheckDecksPath = next; i++; break;
                    case "-optcgMaxDecisions": a.MaxDecisions = int.Parse(next); i++; break;
                    case "-optcgStallFrames": a.StallFrames = int.Parse(next); i++; break;
                    case "-optcgDebugNoActions": a.DebugNoActions = true; break;
                    case "-optcgHumanSeat": a.HumanSeat = int.Parse(next); i++; break;
                    case "-optcgScriptedHuman": a.ScriptedHumanSeed = int.Parse(next); i++; break;
                    case "-optcgScriptedHumanPause": a.ScriptedHumanPause = int.Parse(next); i++; break;
                    case "-optcgScriptedHumanNoise": a.ScriptedHumanNoise = float.Parse(next, System.Globalization.CultureInfo.InvariantCulture); i++; break;
                    case "-optcgScreenshots": a.ScreenshotDir = next; i++; break;
                    case "-optcgDebugView": a.DebugView = true; break;
                    case "-optcgAiDelayMs": a.AiDelayMs = int.Parse(next); i++; break;
                    case "-optcgDebugConcedeAtTurn": a.DebugConcedeAtTurn = int.Parse(next); i++; break;
                    case "-optcgDebugConcedeWhileWaiting": a.DebugConcedeWhileWaiting = true; break;
                    case "-optcgDebugConcedeWhileThinking": a.DebugConcedeWhileThinking = true; break;
                    case "-optcgSendForced": a.SendForced = true; break;
                }
            }
            return a;
        }

        public static BridgeArgs FromEnvironment() => Parse(Environment.GetCommandLineArgs());
    }
}
