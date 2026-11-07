using Newtonsoft.Json.Linq;
using UnityEngine;

namespace OptcgBridge
{
    /// <summary>One legal action, with the live objects the executor needs. Kinds match the wire format.</summary>
    internal sealed class GameAction
    {
        public string Kind;
        public string Button;
        public int Choice = -1;
        public GameObject Card;
        public GameObject Target;
        public ChoiceButtonScript ButtonObj;

        public static GameAction ForButton(ChoiceButtonScript b) =>
            new GameAction { Kind = "button", Button = b.myType.ToString(), Choice = b.iChoiceInt, ButtonObj = b };

        public static GameAction Click(GameObject card) => new GameAction { Kind = "click", Card = card };
        public static GameAction Deploy(GameObject card) => new GameAction { Kind = "deploy", Card = card };
        public static GameAction Ability(GameObject card, int choice) => new GameAction { Kind = "ability", Card = card, Choice = choice };
        public static GameAction Attack(GameObject card) => new GameAction { Kind = "attack", Card = card };
        public static GameAction Attach(GameObject target) => new GameAction { Kind = "attach", Target = target };
        public static GameAction EndTurn() => new GameAction { Kind = "end_turn" };

        public JObject ToJson(GameplayLogicScript gls)
        {
            var o = new JObject { ["kind"] = Kind };
            if (Button != null) o["button"] = Button;
            if (Kind == "button" || Kind == "ability") o["choice"] = Choice;
            if (Card != null) o["card"] = Engine.Handle(gls, Card);
            if (Target != null) o["target"] = Engine.Handle(gls, Target);
            return o;
        }
    }
}
