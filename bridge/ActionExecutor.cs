using System;

namespace OptcgBridge
{
    /// <summary>Performs one action the way a human click would. Interim version: buttons and raw clicks.</summary>
    internal static class ActionExecutor
    {
        public static void Execute(GameplayLogicScript gls, GameAction a)
        {
            switch (a.Kind)
            {
                case "button":
                    a.ButtonObj.ImClicked();
                    break;
                case "click":
                    Engine.ClickCard(gls, a.Card);
                    break;
                default:
                    throw new ArgumentException("unknown action kind " + a.Kind);
            }
        }
    }
}
