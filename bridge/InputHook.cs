using System;
using UnityEngine;

namespace OptcgBridge
{
    /// <summary>
    /// Gates the sim's two input entry points; the patcher inserts a call to these at the start of
    /// GameplayLogicScript.HandleMouseClickCard(GameObject) and ChoiceButtonScript.ImClicked(), returning early on
    /// false. Only the UI reaches those methods, so everything arriving here is a person's input (or a scripted
    /// stand-in's), except the bridge's own calls, which it makes inside Bridge() and which always pass.
    /// In human-seat mode, input is recorded while the person's decision is open and dropped otherwise: solo mode
    /// would let a click during the AI's turn act for the AI.
    /// </summary>
    public static class InputHook
    {
        static int bridgeDepth;
        internal static HumanRecorder Recorder;

        public static bool AllowCard(GameObject go)
        {
            if (bridgeDepth > 0 || Recorder == null)
                return true;
            return Recorder.OnCard(go);
        }

        public static bool AllowButton(ChoiceButtonScript b)
        {
            if (bridgeDepth > 0 || Recorder == null)
                return true;
            return Recorder.OnButton(b);
        }

        /// <summary>Scope for the bridge's own clicks (AI moves, legal-action probes): they pass and aren't recorded.</summary>
        internal static IDisposable Bridge()
        {
            bridgeDepth++;
            return new Scope();
        }

        sealed class Scope : IDisposable
        {
            bool done;
            public void Dispose()
            {
                if (!done)
                    bridgeDepth--;
                done = true;
            }
        }
    }
}
