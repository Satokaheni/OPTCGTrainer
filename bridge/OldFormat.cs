using System.Collections.Generic;
using System.Linq;
using Newtonsoft.Json.Linq;
using UnityEngine;

namespace OptcgBridge
{
    /// <summary>
    /// What the recorder says about the sim's older card format (`cardActions`). The decision already carries
    /// `state.effect.card`, `state.shown` (cards) and the buttons by the sim's own names (UseOnPlay,
    /// PlayWithNoEffect, DrawNone, TopDeckToTop, TopDeckToBottom, AddTopLife, AddBottomLife, ...), which
    /// is what the replay's span reads (conform/src/old_format.rs). This adds one log line to each decision that
    /// asks about an old effect, so that the first games can be read without the tables.
    /// </summary>
    internal static class OldFormat
    {
        /// <summary>"[optcg old] OP05-025 action 0: 2 cards offered (-150 -240); buttons Cancel", added to the log
        /// of a decision inside an old effect. The replay ignores it: it is no line of the sim's.</summary>
        public static void Note(GameplayLogicScript gls, IEnumerable<GameAction> actions, JArray log)
        {
            var aca = gls.acaActive;
            if (aca == null || aca.UsesV3() || aca.bIsTriggerChance)
                return;
            string id = "?";
            try { id = aca.ActorObject().GetComponent<CardLogicScript>().myCard.cardDef.cardID; } catch { }
            var list = actions.ToList();
            var cards = list.Where(a => a.Kind == "click" && a.Card != null).Select(a => Engine.Handle(gls, a.Card)).ToList();
            var buttons = list.Where(a => a.Kind == "button").Select(a => a.Button).ToList();
            log.Add($"[optcg old] {id} action {aca.iChoiceAction}: {cards.Count} cards offered ({string.Join(" ", cards)}); buttons {string.Join(",", buttons)}");
        }
    }
}
