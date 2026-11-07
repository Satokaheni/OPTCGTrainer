using System.Collections.Generic;
using System.Linq;
using Newtonsoft.Json.Linq;
using UnityEngine;

namespace OptcgBridge
{
    /// <summary>
    /// The full, omniscient game state as JSON (both hands, both decks, life cards). Python's information
    /// filter decides what the acting player may see; nothing is hidden here.
    /// </summary>
    internal static class StateWriter
    {
        public static JObject Write(GameplayLogicScript gls)
        {
            var g = gls.gsv_CurrentGame;
            return new JObject
            {
                ["turn"] = g.iTurnNumber,
                ["turn_player"] = g.iPlayerTurn,
                ["actor"] = g.iPlayerAction,
                ["phase"] = gls.e_CurrentState.ToString(),
                ["counter_amount"] = gls.iCounterAmount,
                ["effect"] = Effect(gls),
                ["attacker"] = UidOrNull(Engine.Object(Engine.Attacker, gls)),
                ["defender"] = UidOrNull(Engine.Object(Engine.Defender, gls)),
                ["shown"] = Cards(gls, Engine.List(Engine.TopDeck, gls), onField: false),
                ["action_choices"] = ActionChoices(gls),
                ["players"] = new JArray(Player(gls, gls.Lps_Players[0]), Player(gls, gls.Lps_Players[1])),
            };
        }

        static JObject Player(GameplayLogicScript gls, PlayerState p)
        {
            var donArea = p.Lgo_MyDonCostArea ?? new List<GameObject>();
            return new JObject
            {
                ["leader"] = p.Lgo_MyLeader != null && p.Lgo_MyLeader.Count > 0 ? Card(gls, p.Lgo_MyLeader[0], onField: true) : null,
                ["characters"] = Cards(gls, p.Lgo_MyDeploy, onField: true),
                ["stage"] = Cards(gls, p.Lgo_MyStage, onField: true),
                ["hand"] = Cards(gls, p.Lgo_MyHand, onField: false),
                ["life"] = Cards(gls, p.Lgo_MyLifeDeck, onField: false),
                ["trash"] = Cards(gls, p.Lgo_MyTrash, onField: false),
                ["deck"] = Cards(gls, p.Lgo_MyDeck, onField: false),
                ["don_deck"] = p.Lgo_MyDonDeck?.Count ?? 0,
                ["don_active"] = donArea.Count(d => d != null && !d.GetComponent<CardLogicScript>().myCard.bTapped),
                ["don_rested"] = donArea.Count(d => d != null && d.GetComponent<CardLogicScript>().myCard.bTapped),
            };
        }

        static JArray Cards(GameplayLogicScript gls, List<GameObject> zone, bool onField) =>
            new JArray((zone ?? new List<GameObject>()).Where(go => go != null).Select(go => (JToken)Card(gls, go, onField)));

        static JObject Card(GameplayLogicScript gls, GameObject go, bool onField)
        {
            var cls = go.GetComponent<CardLogicScript>();
            var c = cls.myCard;
            var def = c.cardDef;
            int power = def?.cardPower ?? 0, cost = def?.cardCost ?? 0;
            if (onField)
            {
                // Current values include buffs and DON; printed values are kept for hidden or zoned cards.
                try { power = gls.CardPower(go, bAttacking: false); } catch { }
                try { cost = gls.GetCardCost(go); } catch { }
            }
            return new JObject
            {
                ["uid"] = c.deckUniqueID,
                ["id"] = def?.cardID ?? "",
                ["power"] = power,
                ["cost"] = cost,
                ["rested"] = c.bTapped,
                ["face_up"] = c.bFaceUp || c.bForcedFaceUp,
                ["don"] = cls.lgo_AttachedDon?.Count ?? 0,
                ["sick"] = c.bSummonSick,
                ["silenced"] = c.Silenced(),
            };
        }

        static JToken UidOrNull(GameObject go) => go == null ? JValue.CreateNull() : (JToken)Engine.Uid(go);

        /// <summary>"Which pending effect first" options, as cards carrying their choice handle as uid.</summary>
        static JArray ActionChoices(GameplayLogicScript gls)
        {
            var result = new JArray();
            var choices = Engine.List(Engine.ActionChoices, gls) ?? new List<GameObject>();
            for (int i = 0; i < choices.Count; i++)
            {
                if (choices[i] == null)
                    continue;
                var card = Card(gls, choices[i], onField: false);
                card["uid"] = Engine.ActionChoiceBase + i;
                result.Add(card);
            }
            return result;
        }

        /// <summary>The effect being resolved, if any: whose card and which step. Null in plain phase decisions.</summary>
        static JToken Effect(GameplayLogicScript gls)
        {
            var aca = gls.acaActive;
            if (aca == null)
                return JValue.CreateNull();
            GameObject actor = null;
            try { actor = aca.ActorObject(); } catch { }
            return new JObject { ["card"] = UidOrNull(actor), ["step"] = aca.iActionStep };
        }
    }
}
