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
        /// <summary>Test only (-optcgDebugView): add what the human-seat window shows, after hiding.</summary>
        public static bool IncludeView;

        /// <summary>Recorder only (-optcgDonCards): add every DON!! card by itself, see DonCards.</summary>
        public static bool IncludeDonCards;

        public static JObject Write(GameplayLogicScript gls)
        {
            var g = gls.gsv_CurrentGame;
            var state = new JObject
            {
                ["turn"] = g.iTurnNumber,
                ["turn_player"] = g.iPlayerTurn,
                ["actor"] = g.iPlayerAction,
                ["phase"] = gls.e_CurrentState.ToString(),
                ["counter_amount"] = gls.iCounterAmount,
                // Field powers follow the turn rule above (saved games from before 2026-11-08 lack this and never
                // counted DON); Python corrects the old ones when it loads them.
                ["power_on_owners_turn"] = true,
                ["effect"] = Effect(gls),
                ["attacker"] = UidOrNull(Engine.Object(Engine.Attacker, gls)),
                ["defender"] = UidOrNull(Engine.Object(Engine.Defender, gls)),
                ["shown"] = Cards(gls, Engine.List(Engine.TopDeck, gls), onField: false),
                ["action_choices"] = ActionChoices(gls),
                ["players"] = new JArray(Player(gls, gls.Lps_Players[0]), Player(gls, gls.Lps_Players[1])),
            };
            if (PutBack.Arranging(gls))
            {
                // a put-back: the first "placed" shown cards are already in order, and whether they go on top
                state["placed"] = PutBack.Placed(gls);
                state["to_top"] = PutBack.ToTop(gls);
            }
            if (IncludeDonCards)
                state["don_cards"] = new JArray(DonCards(gls.Lps_Players[0]), DonCards(gls.Lps_Players[1]));
            if (IncludeView && HiddenView.Instance != null)
                state["view"] = HiddenView.Instance.DebugView();
            return state;
        }

        static JObject Player(GameplayLogicScript gls, PlayerState p)
        {
            var donArea = p.Lgo_MyDonCostArea ?? new List<GameObject>();
            return new JObject
            {
                ["leader"] = p.Lgo_MyLeader != null && p.Lgo_MyLeader.Count > 0 ? Card(gls, p.Lgo_MyLeader[0], onField: true) : null,
                ["characters"] = Cards(gls, p.Lgo_MyDeploy, onField: true),
                ["stage"] = Cards(gls, p.Lgo_MyStage, onField: true),
                ["hand"] = HandCards(gls, p),
                ["life"] = Cards(gls, p.Lgo_MyLifeDeck, onField: false),
                ["trash"] = Cards(gls, p.Lgo_MyTrash, onField: false),
                ["deck"] = Cards(gls, p.Lgo_MyDeck, onField: false),
                ["don_deck"] = p.Lgo_MyDonDeck?.Count ?? 0,
                ["don_active"] = donArea.Count(d => d != null && !d.GetComponent<CardLogicScript>().myCard.bTapped),
                ["don_rested"] = donArea.Count(d => d != null && d.GetComponent<CardLogicScript>().myCard.bTapped),
            };
        }

        /// <summary>The player's DON!! cards in the cost area, in its order, then those given to a card: the uid a click
        /// on one carries, whether it is rested, whether it is held ("will not become active" in the next Refresh
        /// Phase), and the uid of the card that has it. The counts in "players" say nothing of which DON!! is which,
        /// and nothing else shows a held one.</summary>
        static JArray DonCards(PlayerState p)
        {
            var dons = new JArray();
            foreach (var go in (p.Lgo_MyDonCostArea ?? new List<GameObject>()).Where(go => go != null))
                dons.Add(Don(go, null));
            foreach (var holder in (p.Lgo_MyLeader ?? new List<GameObject>()).Concat(p.Lgo_MyDeploy ?? new List<GameObject>()).Where(go => go != null))
                foreach (var go in (holder.GetComponent<CardLogicScript>().lgo_AttachedDon ?? new List<GameObject>()).Where(go => go != null))
                    dons.Add(Don(go, holder));
            return dons;
        }

        static JObject Don(GameObject go, GameObject holder)
        {
            var c = go.GetComponent<CardLogicScript>().myCard;
            return new JObject
            {
                ["uid"] = c.deckUniqueID,
                ["rested"] = c.bTapped,
                ["held"] = c.bSkipNextActive,
                ["on"] = UidOrNull(holder),
            };
        }

        /// <summary>Hand cards, each with "counter": what using it as a counter adds now, as the engine computes it
        /// (conditions included; 0 for cards without one, and for events, whose counter is an effect).</summary>
        static JArray HandCards(GameplayLogicScript gls, PlayerState p)
        {
            var cards = new JArray();
            foreach (var go in (p.Lgo_MyHand ?? new List<GameObject>()).Where(go => go != null))
            {
                var card = Card(gls, go, onField: false);
                card["counter"] = Engine.CounterAmount(gls, p, go);
                cards.Add(card);
            }
            return cards;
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
                // Current values, as the engine's own effect checks take them: on the owner's turn with attached DON
                // and [Your Turn] effects, on the other turn with [Opponent's Turn] effects. Printed values are kept
                // for hidden or zoned cards.
                try { power = gls.CardPower(go, gls.CardOwnersTurn(go)); } catch { }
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

        /// <summary>The effect being resolved, if any: whose card, which step, and what it is aimed at. Targets are
        /// the engine's chosen targets for this effect (V3 cards keep them as card ids per target slot, older cards as
        /// objects), the previous step's targets, and the cards a Kyo-style "instead" effect would save (the save
        /// queue): distinct, in that order. Null in plain phase decisions. Python keeps only targets the deciding
        /// seat can see.</summary>
        static JToken Effect(GameplayLogicScript gls)
        {
            var aca = gls.acaActive;
            if (aca == null)
                return JValue.CreateNull();
            GameObject actor = null;
            try { actor = aca.ActorObject(); } catch { }
            var targets = new JArray();
            var seen = new HashSet<int>();
            void AddId(int id)
            {
                if (id != 0 && seen.Add(id))
                    targets.Add(id);
            }
            void Add(GameObject go)
            {
                if (go != null && go.GetComponent<CardLogicScript>() != null)
                    AddId(Engine.Uid(go));
            }
            foreach (var slot in aca.llTargetIDs ?? new List<List<int>>())
                foreach (var id in slot ?? new List<int>())
                    AddId(id);
            Add(aca.goMainTarget);
            foreach (var go in aca.lgoTargets ?? new List<GameObject>())
                Add(go);
            foreach (var id in aca.lPrevTargets ?? new List<int>())
                AddId(id);
            Add(aca.goSaveTarget);
            foreach (var go in Engine.List(Engine.SaveQueue, gls) ?? new List<GameObject>())
                Add(go);
            return new JObject { ["card"] = UidOrNull(actor), ["step"] = aca.iActionStep, ["targets"] = targets };
        }
    }
}
