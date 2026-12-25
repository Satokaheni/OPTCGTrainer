using System;
using System.Collections.Generic;
using System.Linq;
using System.Reflection;
using UnityEngine;

namespace OptcgBridge
{
    /// <summary>
    /// Every private GameplayLogicScript member the bridge touches, in one place. A sim update that renames
    /// one of them makes Validate() fail at startup with the full list, instead of the bridge misbehaving.
    /// </summary>
    internal static class Engine
    {
        const BindingFlags Any = BindingFlags.Instance | BindingFlags.Public | BindingFlags.NonPublic;
        static readonly Type G = typeof(GameplayLogicScript);
        static readonly Type Go = typeof(GameObject);

        public static readonly FieldInfo EnemyDeck = G.GetField("s_EnemySelectedDeck", Any);
        public static readonly FieldInfo ActionChoices = G.GetField("lgo_ActionChoices", Any);
        public static readonly FieldInfo TopDeck = G.GetField("lgo_TopDeck", Any);
        public static readonly FieldInfo Attacker = G.GetField("go_Attacker", Any);
        public static readonly FieldInfo Defender = G.GetField("go_Defender", Any);
        public static readonly FieldInfo PendingChoice = G.GetField("go_PendingChoice", Any);
        public static readonly FieldInfo DonToAttach = G.GetField("lgo_DonToAttach", Any);
        public static readonly FieldInfo OfferingDownside = G.GetField("bOfferingDownside", Any);
        public static readonly FieldInfo SaveQueue = G.GetField("lgo_SaveQueue", Any);
        public static readonly FieldInfo TopDeckingToTop = G.GetField("bTopDeckingToTop", Any);
        static readonly MethodInfo ArrangingTopDeckMethod = G.GetMethod("V3ArrangingTopDeck", Any, null, new[] { typeof(ActivatedCardAction) }, null);
        static readonly MethodInfo RefreshTopDeckMethod = G.GetMethod("RefreshTopDeckPositions", Any, null, new[] { typeof(bool) }, null);
        public static readonly MethodInfo ClickCardMethod = G.GetMethod("HandleMouseClickCard", Any, null, new[] { Go }, null);
        public static readonly MethodInfo RematchMethod = G.GetMethod("Rematch", Any, null, Type.EmptyTypes, null);
        static readonly MethodInfo CanBlockMethod = G.GetMethod("CardCanBlock", Any, null, new[] { Go }, null);
        static readonly MethodInfo CounterAmountMethod = G.GetMethod("CardsCounterAmount", Any, null, new[] { typeof(PlayerState), Go }, null);
        static readonly MethodInfo ViableTargetMethod = G.GetMethod("CheckCardIsViableTargetV3", Any, null, new[] { typeof(ActivatedCardAction), Go, typeof(int) }, null);
        static readonly MethodInfo ReturnableDonMethod = G.GetMethod("CardIsReturnableDonCard", Any, null, new[] { Go }, null);
        static readonly MethodInfo CanAttackLeaderMethod = G.GetMethod("CardCanAttackLeader", Any, null, new[] { Go }, null);
        static readonly MethodInfo CanAttackActiveMethod = G.GetMethod("CardCanAttackActive", Any, null, new[] { Go }, null);
        static readonly MethodInfo TargetInvalidByFieldMethod = G.GetMethod("AttackTargetIsInvalidDueToField", Any, null, new[] { Go }, null);
        static readonly MethodInfo AvailableDonMethod = G.GetMethod("AvailableDon", Any, null, new[] { typeof(PlayerState) }, null);
        static readonly MethodInfo CanUseV3ActionMethod = G.GetMethod("CanUseV3Action", Any, null, new[] { Go, typeof(int) }, null);
        static readonly MethodInfo CanUseV3ActionStepMethod = G.GetMethod("CanUseV3ActionStep", Any, null, new[] { typeof(ActivatedCardAction) }, null);
        // The older card format (`cardActions`): its own offer and target checks, which the V3 ones throw on.
        static readonly MethodInfo CanUseCardActionMethod = G.GetMethod("CanUseCardAction", Any, null, new[] { Go, typeof(CardAction), typeof(int) }, null);
        static readonly MethodInfo CardViableTargetMethod = G.GetMethod("CardIsViableTarget", Any, null, new[] { typeof(ActivatedCardAction), Go, Go, typeof(CardAction) }, null);
        static readonly FieldInfo AcaPending = G.GetField("acaPending", Any);
        static readonly MethodInfo ShowFocusedCardMethod = G.GetMethod("ShowFocusedCard", Any, null, Type.EmptyTypes, null);

        static readonly (string name, MemberInfo member)[] Required =
        {
            ("s_EnemySelectedDeck", EnemyDeck), ("lgo_ActionChoices", ActionChoices), ("lgo_TopDeck", TopDeck),
            ("go_Attacker", Attacker), ("go_Defender", Defender), ("go_PendingChoice", PendingChoice),
            ("lgo_DonToAttach", DonToAttach), ("bOfferingDownside", OfferingDownside), ("lgo_SaveQueue", SaveQueue),
            ("HandleMouseClickCard(GameObject)", ClickCardMethod), ("Rematch()", RematchMethod),
            ("CardCanBlock(GameObject)", CanBlockMethod), ("CardsCounterAmount(PlayerState,GameObject)", CounterAmountMethod),
            ("CheckCardIsViableTargetV3(ActivatedCardAction,GameObject,int)", ViableTargetMethod),
            ("CardIsReturnableDonCard(GameObject)", ReturnableDonMethod), ("CardCanAttackLeader(GameObject)", CanAttackLeaderMethod),
            ("CardCanAttackActive(GameObject)", CanAttackActiveMethod),
            ("AttackTargetIsInvalidDueToField(GameObject)", TargetInvalidByFieldMethod), ("AvailableDon(PlayerState)", AvailableDonMethod),
            ("CanUseV3Action(GameObject,int)", CanUseV3ActionMethod),
            ("CanUseV3ActionStep(ActivatedCardAction)", CanUseV3ActionStepMethod),
            ("ShowFocusedCard()", ShowFocusedCardMethod),
            ("CanUseCardAction(GameObject,CardAction,int)", CanUseCardActionMethod),
            ("CardIsViableTarget(ActivatedCardAction,GameObject,GameObject,CardAction)", CardViableTargetMethod),
            ("acaPending", AcaPending),
            ("bTopDeckingToTop", TopDeckingToTop), ("V3ArrangingTopDeck(ActivatedCardAction)", ArrangingTopDeckMethod),
            ("RefreshTopDeckPositions(bool)", RefreshTopDeckMethod),
        };

        public static void Validate()
        {
            var missing = Required.Where(r => r.member == null).Select(r => r.name).ToList();
            if (missing.Count > 0)
                throw new InvalidOperationException("OPTCGSim no longer has: " + string.Join(", ", missing));
        }

        public static List<GameObject> List(FieldInfo f, GameplayLogicScript gls) => f.GetValue(gls) as List<GameObject>;
        public static GameObject Object(FieldInfo f, GameplayLogicScript gls) => f.GetValue(gls) as GameObject;
        public static bool Flag(FieldInfo f, GameplayLogicScript gls) => (bool)f.GetValue(gls);
        public static void ClickCard(GameplayLogicScript gls, GameObject go) => ClickCardMethod.Invoke(gls, new object[] { go });
        public static void Rematch(GameplayLogicScript gls) => RematchMethod.Invoke(gls, null);
        /// <summary>The engine's per-frame hover preview (img_CardPreview) for go_FocusedObject.</summary>
        public static void ShowFocusedCard(GameplayLogicScript gls) => ShowFocusedCardMethod.Invoke(gls, null);
        /// <summary>This V3 step lays looked-at cards out to be put back in order (top/bottom of deck, or life).</summary>
        public static bool ArrangingTopDeck(GameplayLogicScript gls, ActivatedCardAction aca) => (bool)ArrangingTopDeckMethod.Invoke(gls, new object[] { aca });
        public static void RefreshTopDeck(GameplayLogicScript gls) => RefreshTopDeckMethod.Invoke(gls, new object[] { false });

        // The engine only ever evaluates these on cards a player could click in context. Asked about other
        // cards they can throw; a throw means "not a legal choice", exactly as a click there would do nothing.
        public static bool CanBlock(GameplayLogicScript gls, GameObject go) => Ask(CanBlockMethod, gls, false, go);
        public static bool ViableTarget(GameplayLogicScript gls, ActivatedCardAction aca, GameObject go) =>
            aca.UsesV3() || aca.bIsTriggerChance ? Ask(ViableTargetMethod, gls, false, aca, go, -1) : ViableOldTarget(gls, aca, go);

        /// <summary>A card with `cardActions` and no V3 actions: the sim's older format, which CanUseV3Action and
        /// CheckCardIsViableTargetV3 throw on (so no ability and no target was ever listed for it).</summary>
        public static bool IsOld(GameObject card)
        {
            var cls = card.GetComponent<CardLogicScript>();
            return !cls.UsesV3() && (cls.GetCardActions()?.Count ?? 0) > 0;
        }

        /// <summary>The older format's offer check (CanUseCardAction, sim 27544), which the button press asks. It does
        /// not look at the first step as FirstStepRuns does: an old action has no steps.</summary>
        public static bool CanUseCardAction(GameplayLogicScript gls, GameObject card, int index)
        {
            var actions = card.GetComponent<CardLogicScript>().GetCardActions();
            if (index < 0 || index >= actions.Count)
                return false;
            return WithPendingKept(gls, () => Ask(CanUseCardActionMethod, gls, false, card, actions[index], index));
        }

        /// <summary>The older format's target check (CardIsViableTarget, sim 17500) for the card the active action
        /// asks about.</summary>
        public static bool ViableOldTarget(GameplayLogicScript gls, ActivatedCardAction aca, GameObject go)
        {
            var actor = aca.goActor;
            var actions = actor.GetComponent<CardLogicScript>().GetCardActions();
            if (aca.iChoiceAction < 0 || aca.iChoiceAction >= actions.Count)
                return false;
            return WithPendingKept(gls, () => Ask(CardViableTargetMethod, gls, false, aca, go, actor, actions[aca.iChoiceAction]));
        }

        /// <summary>Asking whether a hand card is a viable target at a trash price removes a waiting effect of that
        /// card (sim 16678-16682). The list is copied before and put back after.</summary>
        static bool WithPendingKept(GameplayLogicScript gls, Func<bool> ask)
        {
            var pending = AcaPending.GetValue(gls) as List<ActivatedCardAction>;
            var kept = pending == null ? null : new List<ActivatedCardAction>(pending);
            try { return ask(); }
            finally
            {
                if (pending != null)
                {
                    pending.Clear();
                    pending.AddRange(kept);
                }
            }
        }
        public static bool ReturnableDon(GameplayLogicScript gls, GameObject go) => Ask(ReturnableDonMethod, gls, false, go);
        public static bool CanAttackLeader(GameplayLogicScript gls, GameObject attacker) => Ask(CanAttackLeaderMethod, gls, false, attacker);
        public static bool CanAttackActive(GameplayLogicScript gls, GameObject attacker) => Ask(CanAttackActiveMethod, gls, false, attacker);
        public static bool TargetInvalidByField(GameplayLogicScript gls, GameObject target) => Ask(TargetInvalidByFieldMethod, gls, true, target);
        /// <summary>The check ActivateCardAction runs when an ability button is pressed (stricter than the one that shows it).</summary>
        public static bool CanUseV3Action(GameplayLogicScript gls, GameObject card, int index) => Ask(CanUseV3ActionMethod, gls, false, card, index);

        /// <summary>
        /// False when the ability would end before doing anything: its first step is Required and fails the check
        /// the engine runs when that step starts (CanUseV3ActionStep, which counts the step's DON!! cost; the
        /// button check does not). Asked on a probe activation built the way QueueUpV3ActionDetailed builds one.
        /// </summary>
        public static bool FirstStepRuns(GameplayLogicScript gls, GameObject card, int index)
        {
            var cls = card.GetComponent<CardLogicScript>();
            var first = cls.V3Actions()[index].steps[0];
            if (!first.details.Required)
                return true;  // a failed optional first step is skipped and the ability goes on
            var probe = new ActivatedCardAction
            {
                GLS = gls,
                iPlayerID = gls.Lps_Players.IndexOf(gls.FindCardOwner(card)),
                iActorID = cls.myCard.deckUniqueID,
                iActionIdx = index,
                iActionStep = 0,
                llTargetIDs = first.target.Select(_ => new List<int>()).ToList(),
                lPrevTargets = new List<int>(),
            };
            return Ask(CanUseV3ActionStepMethod, gls, false, probe);
        }
        public static int CounterAmount(GameplayLogicScript gls, PlayerState owner, GameObject go)
        {
            try { return (int)CounterAmountMethod.Invoke(gls, new object[] { owner, go }); }
            catch (TargetInvocationException) { return 0; }
        }
        public static int AvailableDon(GameplayLogicScript gls, PlayerState p) => (int)AvailableDonMethod.Invoke(gls, new object[] { p });

        /// <summary>Evaluate an engine predicate, returning <paramref name="onThrow"/> (the restrictive answer) if it throws.</summary>
        static bool Ask(MethodInfo m, GameplayLogicScript gls, bool onThrow, params object[] args)
        {
            try { return (bool)m.Invoke(gls, args); }
            catch (TargetInvocationException) { return onThrow; }
        }

        public static int Uid(GameObject go) => go.GetComponent<CardLogicScript>().myCard.deckUniqueID;

        /// <summary>Offset for "which pending effect first" options. The engine instantiates fresh card copies for
        /// them (deckUniqueID 0), so they get handles by position instead.</summary>
        public const int ActionChoiceBase = 1000000;

        /// <summary>The id the wire uses for an object: its deckUniqueID, or a choice handle for action-choice copies.</summary>
        public static int Handle(GameplayLogicScript gls, GameObject go)
        {
            var choices = List(ActionChoices, gls);
            int i = choices == null ? -1 : choices.IndexOf(go);
            return i >= 0 ? ActionChoiceBase + i : Uid(go);
        }
        public static LiveCard Card(GameObject go) => go.GetComponent<CardLogicScript>().myCard;
    }
}
