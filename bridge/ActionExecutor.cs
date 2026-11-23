using System;
using System.Collections.Generic;
using System.Linq;
using UnityEngine;

namespace OptcgBridge
{
    /// <summary>Performs one action the way a player's clicks would.</summary>
    internal static class ActionExecutor
    {
        public static void Execute(GameplayLogicScript gls, GameAction a)
        {
            foreach (var input in Steps(gls, a))
                input();
        }

        /// <summary>The same inputs as Execute, one call per click or button press, so a stand-in for a
        /// person can spread them over frames. Each input looks up its button or DON card when it runs.</summary>
        public static IEnumerable<Action> Steps(GameplayLogicScript gls, GameAction a)
        {
            switch (a.Kind)
            {
                case "button":
                    return new Action[] { () => a.ButtonObj.ImClicked() };
                case "click":
                    if (PutBack.Arranging(gls) && PutBack.Cards(gls).Contains(a.Card))
                        return new Action[] { () => PutBack.Place(gls, a.Card) };
                    return new Action[] { () => Engine.ClickCard(gls, a.Card) };
                case "deploy":
                    return new Action[] { () => Engine.ClickCard(gls, a.Card), () => Press(gls, ButtonChoiceType.Deploy) };
                case "ability":
                    return new Action[] { () => Engine.ClickCard(gls, a.Card), () => Press(gls, ButtonChoiceType.CardAction, a.Choice) };
                case "attack":
                    return new Action[] { () => Engine.ClickCard(gls, a.Card), () => Press(gls, ButtonChoiceType.Attack) };
                case "attach":
                    return new Action[]
                    {
                        () => Engine.ClickCard(gls, gls.CurrentPlayer().Lgo_MyDonCostArea
                            .FirstOrDefault(d => d != null && d.activeInHierarchy && !Engine.Card(d).bTapped)
                            ?? throw new InvalidOperationException("no active DON to attach")),
                        () => Engine.ClickCard(gls, a.Target),
                    };
                case "end_turn":
                    return new Action[] { () => Press(gls, ButtonChoiceType.EndTurn) };
                default:
                    throw new ArgumentException("unknown action kind " + a.Kind);
            }
        }

        static void Press(GameplayLogicScript gls, ButtonChoiceType type, int choice = int.MinValue)
        {
            var b = ActionEnumerator.ActiveButtons(gls)
                .FirstOrDefault(x => x.myType == type && (choice == int.MinValue || x.iChoiceInt == choice))
                ?? throw new InvalidOperationException($"button {type}/{choice} not offered in {gls.e_CurrentState}");
            b.ImClicked();
        }
    }
}
