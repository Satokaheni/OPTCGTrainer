using System.Collections.Generic;
using System.Linq;
using System.Text;
using UnityEngine;

namespace OptcgBridge
{
    /// <summary>A compact fingerprint of everything an action can change. Equal before and after = no-op.</summary>
    internal static class Progress
    {
        public static string Signature(GameplayLogicScript gls)
        {
            var g = gls.gsv_CurrentGame;
            var sb = new StringBuilder();
            sb.Append(gls.e_CurrentState).Append('|').Append(g.iPlayerAction).Append('|').Append(g.iTurnNumber)
              .Append('|').Append(gls.iCounterAmount).Append('|').Append(gls.sAPICombatLog?.Count)
              .Append('|').Append(gls.currentCombatLog?.Count);
            foreach (var p in gls.Lps_Players)
            {
                sb.Append('|').Append(Count(p.Lgo_MyDeck)).Append(',').Append(Count(p.Lgo_MyHand))
                  .Append(',').Append(Count(p.Lgo_MyDeploy)).Append(',').Append(Count(p.Lgo_MyLifeDeck))
                  .Append(',').Append(Count(p.Lgo_MyTrash)).Append(',').Append(Count(p.Lgo_MyStage))
                  .Append(',').Append(Count(p.Lgo_MyDonDeck)).Append(',').Append(Count(p.Lgo_MyDonCostArea))
                  .Append(',').Append(Tapped(p.Lgo_MyDonCostArea)).Append(',').Append(Tapped(p.Lgo_MyDeploy))
                  .Append(',').Append(Tapped(p.Lgo_MyLeader));
            }
            var aca = gls.acaActive;
            sb.Append("|aca:").Append(aca == null ? "-" : $"{aca.iActionStep}/{aca.iActionTargetIdx}/{aca.llTargetIDs?.Sum(l => l.Count)}");
            sb.Append("|pend:").Append(gls.acaPending?.Count);
            // Unity's == treats a destroyed object as null; C#'s ?. does not (a stale reference from the previous
            // game would otherwise read as a live selection).
            var pending = Engine.Object(Engine.PendingChoice, gls);
            sb.Append("|pc:").Append(pending != null ? pending.GetInstanceID().ToString() : "");
            sb.Append("|don:").Append(Count(Engine.List(Engine.DonToAttach, gls)));
            sb.Append("|btn:").Append(string.Join(",", ActionEnumerator.ActiveButtons(gls).Select(b => b.myType + ":" + b.iChoiceInt)));
            // after |pc: on purpose: a person's drags reorder the put-back without the game moving (GameSignature)
            sb.Append("|put:").Append(PutBack.Signature(gls));
            return sb.ToString();
        }

        static int Count(List<GameObject> l) => l?.Count ?? 0;

        static int Tapped(List<GameObject> l) =>
            l?.Count(go => go != null && go.GetComponent<CardLogicScript>().myCard.bTapped) ?? 0;
    }
}
