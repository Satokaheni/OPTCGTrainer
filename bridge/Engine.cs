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

        public static readonly FieldInfo EnemyDeck = G.GetField("s_EnemySelectedDeck", Any);
        public static readonly FieldInfo ActionChoices = G.GetField("lgo_ActionChoices", Any);
        public static readonly FieldInfo TopDeck = G.GetField("lgo_TopDeck", Any);
        public static readonly FieldInfo Attacker = G.GetField("go_Attacker", Any);
        public static readonly FieldInfo Defender = G.GetField("go_Defender", Any);
        public static readonly FieldInfo PendingChoice = G.GetField("go_PendingChoice", Any);
        public static readonly FieldInfo DonToAttach = G.GetField("lgo_DonToAttach", Any);
        public static readonly MethodInfo ClickCardMethod = G.GetMethod("HandleMouseClickCard", Any, null, new[] { typeof(GameObject) }, null);
        public static readonly MethodInfo RematchMethod = G.GetMethod("Rematch", Any, null, Type.EmptyTypes, null);

        static readonly (string name, MemberInfo member)[] Required =
        {
            ("s_EnemySelectedDeck", EnemyDeck), ("lgo_ActionChoices", ActionChoices), ("lgo_TopDeck", TopDeck),
            ("go_Attacker", Attacker), ("go_Defender", Defender), ("go_PendingChoice", PendingChoice),
            ("lgo_DonToAttach", DonToAttach), ("HandleMouseClickCard(GameObject)", ClickCardMethod),
            ("Rematch()", RematchMethod),
        };

        public static void Validate()
        {
            var missing = Required.Where(r => r.member == null).Select(r => r.name).ToList();
            if (missing.Count > 0)
                throw new InvalidOperationException("OPTCGSim no longer has: " + string.Join(", ", missing));
        }

        public static List<GameObject> List(FieldInfo f, GameplayLogicScript gls) => f.GetValue(gls) as List<GameObject>;
        public static GameObject Object(FieldInfo f, GameplayLogicScript gls) => f.GetValue(gls) as GameObject;
        public static void ClickCard(GameplayLogicScript gls, GameObject go) => ClickCardMethod.Invoke(gls, new object[] { go });
        public static void Rematch(GameplayLogicScript gls) => RematchMethod.Invoke(gls, null);

        public static int Uid(GameObject go) => go.GetComponent<CardLogicScript>().myCard.deckUniqueID;
    }
}
