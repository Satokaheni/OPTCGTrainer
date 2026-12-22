using System.Collections.Generic;
using System.Linq;
using UnityEngine;
using UnityEngine.UI;

namespace OptcgBridge
{
    /// <summary>
    /// The exact legal actions for the current decision, computed from the engine's own checks.
    /// Precedence mirrors GameplayLogicScript.HandleMouseClickCard. An empty list means "no input needed yet".
    /// </summary>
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

        /// <param name="aiPicksPutBacks">At a put-back, offer the order (one pick per unplaced card, PutBack.cs).
        /// False for a person's seat: they drag the cards, and the order is read back from the log afterwards.</param>
        public static List<GameAction> Enumerate(GameplayLogicScript gls, bool aiPicksPutBacks = true)
        {
            var me = gls.CurrentPlayer();
            var buttons = ActiveButtons(gls).Select(GameAction.ForButton).ToList();

            var choices = Live(Engine.List(Engine.ActionChoices, gls));
            if (choices.Count > 0)
                return choices.Select(GameAction.Click).ToList();

            if (gls.e_CurrentState == GameplayState.EndTurnEqualDon)
                return buttons.Concat(OwnDon(me).Where(d => Engine.ReturnableDon(gls, d)).Select(GameAction.Click)).ToList();

            if (gls.acaActive != null)
            {
                if (Engine.Flag(Engine.OfferingDownside, gls))
                    return buttons;
                if (PutBack.Arranging(gls))
                {
                    var unplaced = aiPicksPutBacks ? PutBack.Unplaced(gls) : new List<GameObject>();
                    return buttons.Concat(unplaced.Count >= 2 ? unplaced.Select(GameAction.Click) : Enumerable.Empty<GameAction>()).ToList();
                }
                var targets = TargetCandidates(gls).Where(go => Engine.ViableTarget(gls, gls.acaActive, go));
                return buttons.Concat(targets.Select(GameAction.Click)).ToList();
            }

            switch (gls.e_CurrentState)
            {
                case GameplayState.PlayerTurn_Action:
                    return MainPhase(gls, me);
                case GameplayState.Attack_SelectingTarget:
                {
                    var targets = AttackTargets(gls, Engine.Object(Engine.Attacker, gls)).Select(GameAction.Click).ToList();
                    // Once an attack is declared the AI commits; Cancel would only let it loop.
                    return targets.Count > 0 ? targets : buttons;
                }
                case GameplayState.Attack_HandlingConfusion:
                    return buttons.Concat(Live(me.Lgo_MyHand).Select(GameAction.Click))
                                  .Concat(AttackTargets(gls, Engine.Object(Engine.Attacker, gls)).Select(GameAction.Click)).ToList();
                case GameplayState.Attack_WaitOnBlocker:
                    // The window is open only once the engine shows NoBlocker; before that it is still resolving.
                    if (!buttons.Any(b => b.Button == nameof(ButtonChoiceType.NoBlocker)))
                        return new List<GameAction>();
                    return buttons.Concat(Live(me.Lgo_MyDeploy).Where(go => Engine.CanBlock(gls, go)).Select(GameAction.Click)).ToList();
                case GameplayState.Attack_WaitOnCounters:
                    if (!buttons.Any(b => b.Button == nameof(ButtonChoiceType.ResolveAttack)))
                        return new List<GameAction>();
                    return buttons.Concat(Live(me.Lgo_MyHand).Where(go => CanCounter(gls, me, go)).Select(GameAction.Click)).ToList();
                case GameplayState.Action_SelectingDeploySwap:
                    return buttons.Concat(Live(me.Lgo_MyDeploy).Select(GameAction.Click)).ToList();
                case GameplayState.Action_AttachingDon:
                    return buttons.Concat(Live(me.Lgo_MyLeader).Concat(Live(me.Lgo_MyDeploy)).Select(GameAction.Click)).ToList();
                default:
                    return buttons;
            }
        }

        /// <summary>
        /// Main phase: select each own card the way a player would, read the buttons the engine offers for it,
        /// then cancel. The engine's own checks decide what can be played, attacked with or activated.
        /// </summary>
        static List<GameAction> MainPhase(GameplayLogicScript gls, PlayerState me)
        {
            // Start from the unselected main-phase screen (EndTurn showing), as a player would after pressing
            // Cancel: a selected card, or a stale lone Cancel button, hides EndTurn.
            if (Engine.Object(Engine.PendingChoice, gls) != null || !ActiveButtons(gls).Any(b => b.myType == ButtonChoiceType.EndTurn))
                ActiveButtons(gls).FirstOrDefault(b => b.myType == ButtonChoiceType.Cancel)?.ImClicked();
            // The main phase is open for input only once queued effects have started and EndTurn shows;
            // in the transition frame after a play, macros and EndTurn would be refused.
            if ((gls.acaPending?.Count ?? 0) > 0 || !ActiveButtons(gls).Any(b => b.myType == ButtonChoiceType.EndTurn))
                return new List<GameAction>();
            // Main-phase moves belong to the turn player. In solo mode the engine hands iPlayerAction to the
            // other player while it reacts to an effect, still in PlayerTurn_Action; that player gets no
            // main-phase moves (otherwise, e.g., Buggy's Activate: Main fired on Rocks's turn).
            if (gls.gsv_CurrentGame.iPlayerAction != gls.gsv_CurrentGame.iPlayerTurn)
                return new List<GameAction>();
            var actions = new List<GameAction>();
            var baseline = Progress.Signature(gls);
            foreach (var card in Live(me.Lgo_MyHand).Concat(Live(me.Lgo_MyLeader)).Concat(Live(me.Lgo_MyDeploy)).Concat(Live(me.Lgo_MyStage)))
            {
                Engine.ClickCard(gls, card);
                foreach (var b in ActiveButtons(gls))
                {
                    if (b.myType == ButtonChoiceType.Deploy)
                        actions.Add(GameAction.Deploy(card));
                    // The engine shows ability buttons on a looser check than it uses when pressed, and the
                    // press-time check skips the first step's cost (Buggy's Leader with under 5 DON!!); only
                    // offer the ones that will actually do something (the dead-button bug class).
                    else if (b.myType == ButtonChoiceType.CardAction
                             && (Engine.IsOld(card)
                                 ? Engine.CanUseCardAction(gls, card, b.iChoiceInt)
                                 : Engine.CanUseV3Action(gls, card, b.iChoiceInt) && Engine.FirstStepRuns(gls, card, b.iChoiceInt)))
                        actions.Add(GameAction.Ability(card, b.iChoiceInt));
                    // The Attack button also shows when no target is reachable (a just-played [Rush: Character]
                    // with no rested opposing Character); that attack cancels straight back to this screen.
                    else if (b.myType == ButtonChoiceType.Attack && AttackTargets(gls, card).Any())
                        actions.Add(GameAction.Attack(card));
                }
                if (Progress.Signature(gls) != baseline)
                    Restore(gls, baseline);
            }
            if (Live(me.Lgo_MyDonCostArea).Any(d => !Engine.Card(d).bTapped))
                actions.AddRange(Live(me.Lgo_MyLeader).Concat(Live(me.Lgo_MyDeploy)).Select(GameAction.Attach));
            actions.Add(GameAction.EndTurn());
            return actions;
        }

        /// <summary>Main-phase probes that could not put the screen back; reported per game as probe_fails.</summary>
        public static int ProbeFailures;

        static void Restore(GameplayLogicScript gls, string baseline)
        {
            var cancel = ActiveButtons(gls).FirstOrDefault(b => b.myType == ButtonChoiceType.Cancel);
            cancel?.ImClicked();
            if (Progress.Signature(gls) != baseline)
            {
                ProbeFailures++;
                Debug.LogWarning($"[optcg] main-phase probe did not restore state: {baseline} -> {Progress.Signature(gls)}");
            }
        }

        static IEnumerable<GameObject> AttackTargets(GameplayLogicScript gls, GameObject attacker)
        {
            if (attacker == null)
                yield break;
            var opp = gls.OpponentPlayer();
            int cantAttackCost = Engine.Card(attacker).iCantAttackCostXOrLess;
            foreach (var target in Live(opp.Lgo_MyLeader).Concat(Live(opp.Lgo_MyDeploy)))
            {
                bool reachable = (gls.CardObjectIsOpponentLeader(target) && Engine.CanAttackLeader(gls, attacker))
                    || (gls.CardObjectInOpponentDeploy(target) && (Engine.CanAttackActive(gls, attacker) || Engine.Card(target).bTapped));
                if (!reachable || Engine.TargetInvalidByField(gls, target))
                    continue;
                var def = Engine.Card(target).cardDef;
                if (cantAttackCost > 0 && def.cardType == CardType.Character && def.cardCost <= cantAttackCost)
                    continue;
                yield return target;
            }
        }

        static bool CanCounter(GameplayLogicScript gls, PlayerState me, GameObject go)
        {
            if (Engine.CounterAmount(gls, me, go) > 0)
                return true;
            var cls = go.GetComponent<CardLogicScript>();
            return cls.myCard.cardDef.cardType == CardType.Event
                && Engine.AvailableDon(gls, me) >= gls.GetCardCost(go)
                && (cls.V3Actions().Any(a => a.proc.Counter)
                    || (Engine.IsOld(go) && cls.GetCardActions().Select((a, i) => (a, i)).Any(x => x.a.actionTrigger.Counter && Engine.CanUseCardAction(gls, go, x.i))));
        }

        /// <summary>Every card an effect could target. Trash is excluded: clicking it opens the trash viewer;
        /// effects that pick from trash show the candidates in lgo_TopDeck instead.</summary>
        static IEnumerable<GameObject> TargetCandidates(GameplayLogicScript gls)
        {
            var all = new List<GameObject>();
            foreach (var p in gls.Lps_Players)
            {
                all.AddRange(Live(p.Lgo_MyLeader));
                all.AddRange(Live(p.Lgo_MyDeploy));
                all.AddRange(Live(p.Lgo_MyStage));
                all.AddRange(Live(p.Lgo_MyHand));
                all.AddRange(OwnDon(p));
                all.AddRange(Live(p.Lgo_MyLifeDeck));
            }
            all.AddRange(Live(Engine.List(Engine.TopDeck, gls)));
            return all.Distinct();
        }

        static IEnumerable<GameObject> OwnDon(PlayerState p)
        {
            var dons = Live(p.Lgo_MyDonCostArea).ToList();
            foreach (var holder in Live(p.Lgo_MyLeader).Concat(Live(p.Lgo_MyDeploy)))
                dons.AddRange(Live(holder.GetComponent<CardLogicScript>().lgo_AttachedDon));
            return dons;
        }

        static List<GameObject> Live(List<GameObject> zone) =>
            zone == null ? new List<GameObject>() : zone.Where(go => go != null && go.activeInHierarchy).ToList();
    }
}
