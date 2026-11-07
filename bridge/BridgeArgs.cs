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
        public int MaxDecisions = 3000;
        public int StallFrames = 600;
        /// <summary>Test hook: report no legal actions so the stall path can be exercised.</summary>
        public bool DebugNoActions;

        public static BridgeArgs Parse(string[] argv)
        {
            var a = new BridgeArgs();
            for (int i = 0; i < argv.Length; i++)
            {
                string next = i + 1 < argv.Length ? argv[i + 1] : null;
                switch (argv[i])
                {
                    case "-optcgPort": a.Port = int.Parse(next); i++; break;
                    case "-optcgWorker": a.Worker = int.Parse(next); i++; break;
                    case "-optcgDumpCards": a.DumpCardsPath = next; i++; break;
                    case "-optcgMaxDecisions": a.MaxDecisions = int.Parse(next); i++; break;
                    case "-optcgStallFrames": a.StallFrames = int.Parse(next); i++; break;
                    case "-optcgDebugNoActions": a.DebugNoActions = true; break;
                }
            }
            return a;
        }

        public static BridgeArgs FromEnvironment() => Parse(Environment.GetCommandLineArgs());
    }
}
