using System.Collections.Generic;
using System.Linq;
using UnityEngine;

namespace OptcgBridge
{
    /// <summary>
    /// The AI's side of a put-back (Mr.3, Cross Guild, Streusen): the looked-at cards wait in lgo_TopDeck until
    /// FinalizeTopDeck, which places lgo_TopDeck[0] so it is reached first (to the bottom it goes first and ends
    /// highest; to the top it goes last and ends on top). A person drags them into order; the AI picks the card
    /// that goes next, one at a time, and Finalize keeps the rest as laid out. The placed cards are the first
    /// Placed entries of lgo_TopDeck.
    /// </summary>
    internal static class PutBack
    {
        static ActivatedCardAction arrangement;
        static int step = -1;
        static int placed;

        /// <summary>A put-back waiting for FinalizeTopDeck. (The same sim step also lays out cards going to Life,
        /// finished by FinalizeLifeOrder instead; those keep the sim's order.)</summary>
        public static bool Arranging(GameplayLogicScript gls)
        {
            var aca = gls.acaActive;
            return aca != null && aca.UsesV3() && Engine.ArrangingTopDeck(gls, aca) && Cards(gls).Count > 0
                && ActionEnumerator.ActiveButtons(gls).Any(b => b.myType == ButtonChoiceType.FinalizeTopDeck);
        }

        /// <summary>How many of the looked-at cards the AI has placed so far in this put-back.</summary>
        public static int Placed(GameplayLogicScript gls)
        {
            var aca = gls.acaActive;
            if (!ReferenceEquals(aca, arrangement) || (aca?.iActionStep ?? -1) != step)
            {
                arrangement = aca;
                step = aca?.iActionStep ?? -1;
                placed = 0;
            }
            return placed;
        }

        /// <summary>The looked-at cards in their current order (the same list the state's "shown" is).</summary>
        public static List<GameObject> Cards(GameplayLogicScript gls) =>
            (Engine.List(Engine.TopDeck, gls) ?? new List<GameObject>()).Where(go => go != null).ToList();

        public static List<GameObject> Unplaced(GameplayLogicScript gls) => Cards(gls).Skip(Placed(gls)).ToList();

        /// <summary>Put this card next: it moves to just after the placed ones, the rest keep their order.</summary>
        public static void Place(GameplayLogicScript gls, GameObject card)
        {
            int k = Placed(gls);
            var list = Engine.List(Engine.TopDeck, gls);
            int at = list.IndexOf(card);
            if (at < k)
                throw new System.InvalidOperationException("card is already placed or not in the put-back");
            list.RemoveAt(at);
            list.Insert(k, card);
            Engine.RefreshTopDeck(gls);
            placed = k + 1;
        }

        public static bool ToTop(GameplayLogicScript gls) => Engine.Flag(Engine.TopDeckingToTop, gls);

        /// <summary>For the progress signature: a pick changes the order, nothing else.</summary>
        public static string Signature(GameplayLogicScript gls) =>
            Arranging(gls) ? Placed(gls) + ":" + string.Join(",", Cards(gls).Select(go => go.GetInstanceID())) : "";
    }
}
