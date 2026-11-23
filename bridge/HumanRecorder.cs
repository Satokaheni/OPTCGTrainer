using System.Collections.Generic;
using Newtonsoft.Json.Linq;
using UnityEngine;

namespace OptcgBridge
{
    /// <summary>
    /// Records the person's decisions as actions from the bridge's own legal-action list, so they can be imitated.
    /// A decision opens when it is their turn to act, they aren't half-way through an action and the bridge's
    /// enumerator finds actions. Their input then completes one listed action, read from the engine's own state:
    ///   a card that is a listed "click"                 -> click c
    ///   Deploy / CardAction k / Attack                  -> deploy / ability k / attack of the card the engine has
    ///                                                      selected (go_PendingChoice)
    ///   a card while exactly one DON is picked up       -> attach c
    ///   EndTurn                                         -> end_turn
    ///   any other listed button                         -> that button
    /// Anything else (selecting cards, a shown button the bridge doesn't list such as Cancel after Attack or an
    /// ability that can't run, several DON at once) passes through to the engine unrecorded, as the person meant
    /// it; if the game moves on without a listed action, the driver drops that decision's example.
    /// </summary>
    internal sealed class HumanRecorder
    {
        static readonly HashSet<ButtonChoiceType> Viewing = new HashSet<ButtonChoiceType>
        {
            ButtonChoiceType.ShowFullDeck, ButtonChoiceType.ShowOnlyValid,
        };

        readonly GameplayLogicScript gls;
        readonly int seat;
        List<GameAction> actions;

        public JObject State { get; private set; }
        public JArray Log { get; private set; }
        public int Step { get; private set; }
        public bool IsOpen => actions != null;
        public IReadOnlyList<GameAction> Actions => actions;
        /// <summary>Index of the completed action, once the input so far completes one.</summary>
        public int? Chosen { get; private set; }
        /// <summary>Button presses this game that matched no listed action (passed through, not recorded).</summary>
        public int OffList { get; set; }

        public HumanRecorder(GameplayLogicScript gls, int seat)
        {
            this.gls = gls;
            this.seat = seat;
        }

        public void Open(int step, List<GameAction> legal, JObject state, JArray log)
        {
            actions = legal;
            Step = step;
            State = state;
            Log = log;
            Chosen = null;
        }

        /// <summary>The chosen action didn't take: the decision is still open.</summary>
        public void Unchoose() => Chosen = null;

        public void Close()
        {
            actions = null;
            Chosen = null;
        }

        bool Mine => IsOpen && !Chosen.HasValue && gls.gsv_CurrentGame.iPlayerAction == seat;

        /// <summary>A card click from the UI. False drops it (not the person's decision right now).</summary>
        public bool OnCard(GameObject go)
        {
            Note($"card{Engine.Uid(go)}{(Mine ? "" : "(dropped)")}");
            if (!Mine)
                return false;
            int dons = Engine.List(Engine.DonToAttach, gls)?.Count ?? 0;
            if (dons > 0)
            {
                // The target of a DON already picked up. One DON is the listed attach; several at once aren't one
                // listed action, so that example is dropped.
                int attach = dons == 1 ? Find(a => a.Kind == "attach" && a.Target == go) : -1;
                if (attach >= 0)
                    Chosen = attach;
                return true;
            }
            int click = Find(a => a.Kind == "click" && a.Card == go);
            if (click >= 0)
                Chosen = click;
            return true;  // otherwise a selection or a DON pickup: the engine decides what it means
        }

        /// <summary>A button press from the UI. False drops it.</summary>
        public bool OnButton(ChoiceButtonScript b)
        {
            Note($"{b.myType}{(Mine ? "" : "(dropped)")}");
            if (b.myType == ButtonChoiceType.PeekOppLife || b.myType == ButtonChoiceType.PeekMyLife)
                return false;
            if (!Mine)
                return false;
            if (Viewing.Contains(b.myType))
                return true;
            var selected = Engine.Object(Engine.PendingChoice, gls);
            int index;
            switch (b.myType)
            {
                case ButtonChoiceType.Deploy:
                    index = Find(a => a.Kind == "deploy" && a.Card == selected);
                    break;
                case ButtonChoiceType.CardAction:
                    index = Find(a => a.Kind == "ability" && a.Card == selected && a.Choice == b.iChoiceInt);
                    break;
                case ButtonChoiceType.Attack:
                    index = Find(a => a.Kind == "attack" && a.Card == selected);
                    break;
                case ButtonChoiceType.EndTurn:
                    index = Find(a => a.Kind == "end_turn");
                    break;
                default:
                    index = Find(a => a.Kind == "button" && a.Button == b.myType.ToString() && a.Choice == b.iChoiceInt);
                    break;
            }
            if (index >= 0)
                Chosen = index;
            else
            {
                OffList++;
                Debug.Log($"[optcg] human pressed unlisted {b.myType}/{b.iChoiceInt} in {gls.e_CurrentState}; passed through");
            }
            return true;
        }

        static void Note(string what)
        {
            var q = GameDriver.lastHumanInputs;
            q.Enqueue(what);
            while (q.Count > 12)
                q.Dequeue();
        }

        int Find(System.Func<GameAction, bool> match)
        {
            for (int i = 0; i < actions.Count; i++)
                if (match(actions[i]))
                    return i;
            return -1;
        }
    }
}
