using System;
using System.Linq;
using UnityEngine;

namespace OptcgBridge
{
    /// <summary>Performs one action the way a player's clicks would.</summary>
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
                case "deploy":
                    Engine.ClickCard(gls, a.Card);
                    Press(gls, ButtonChoiceType.Deploy);
                    break;
                case "ability":
                    Engine.ClickCard(gls, a.Card);
                    Press(gls, ButtonChoiceType.CardAction, a.Choice);
                    break;
                case "attack":
                    Engine.ClickCard(gls, a.Card);
                    Press(gls, ButtonChoiceType.Attack);
                    break;
                case "attach":
                {
                    var don = gls.CurrentPlayer().Lgo_MyDonCostArea
                        .FirstOrDefault(d => d != null && d.activeInHierarchy && !Engine.Card(d).bTapped)
                        ?? throw new InvalidOperationException("no active DON to attach");
                    Engine.ClickCard(gls, don);
                    Engine.ClickCard(gls, a.Target);
                    break;
                }
                case "end_turn":
                    Press(gls, ButtonChoiceType.EndTurn);
                    break;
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
