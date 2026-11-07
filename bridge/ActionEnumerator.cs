using System.Collections.Generic;
using System.Linq;
using UnityEngine;
using UnityEngine.UI;

namespace OptcgBridge
{
    /// <summary>Legal actions for the current decision. Interim version: visible buttons plus raw card clicks.</summary>
    internal static class ActionEnumerator
    {
        // Buttons that leave the match, open network flows, or only change the view.
        static readonly HashSet<ButtonChoiceType> Excluded = new HashSet<ButtonChoiceType>
        {
            ButtonChoiceType.BackToMain, ButtonChoiceType.Rematch, ButtonChoiceType.HostNetwork,
            ButtonChoiceType.HostServer, ButtonChoiceType.JoinNetwork, ButtonChoiceType.OpponentDisconnect,
            ButtonChoiceType.ShowFullDeck, ButtonChoiceType.PeekMyLife, ButtonChoiceType.PeekOppLife,
            ButtonChoiceType.ShowOnlyValid,
        };

        /// <summary>The choice buttons a human would see right now.</summary>
        public static List<ChoiceButtonScript> ActiveButtons(GameplayLogicScript gls)
        {
            var result = new List<ChoiceButtonScript>();
            foreach (var go in new[] { gls.go_ChoiceButton1, gls.go_ChoiceButton2, gls.go_ChoiceButton3, gls.go_ChoiceButton4,
                                       gls.go_GuessButton, gls.go_GuessButtonLeft, gls.go_GuessButtonRight })
            {
                if (go == null || !go.activeInHierarchy)
                    continue;
                var b = go.GetComponent<ChoiceButtonScript>();
                var button = go.GetComponent<Button>();
                if (b != null && (button == null || button.interactable) && !Excluded.Contains(b.myType))
                    result.Add(b);
            }
            return result;
        }

        public static List<GameAction> Enumerate(GameplayLogicScript gls)
        {
            var actions = ActiveButtons(gls).Select(GameAction.ForButton).ToList();
            var actor = gls.Lps_Players[gls.gsv_CurrentGame.iPlayerAction];
            var opponent = gls.Lps_Players[1 - gls.gsv_CurrentGame.iPlayerAction];
            var cards = new List<GameObject>();
            void Add(List<GameObject> zone)
            {
                if (zone != null)
                    cards.AddRange(zone.Where(go => go != null && go.activeInHierarchy));
            }
            Add(actor.Lgo_MyHand);
            Add(actor.Lgo_MyLeader);
            Add(actor.Lgo_MyDeploy);
            Add(actor.Lgo_MyStage);
            Add(actor.Lgo_MyDonCostArea);
            Add(opponent.Lgo_MyLeader);
            Add(opponent.Lgo_MyDeploy);
            Add(opponent.Lgo_MyStage);
            Add(Engine.List(Engine.TopDeck, gls));
            Add(Engine.List(Engine.ActionChoices, gls));
            actions.AddRange(cards.Distinct().Select(GameAction.Click));
            return actions;
        }
    }
}
