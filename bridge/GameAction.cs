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

        public JObject ToJson()
        {
            var o = new JObject { ["kind"] = Kind };
            if (Button != null) o["button"] = Button;
            if (Kind == "button" || Kind == "ability") o["choice"] = Choice;
            if (Card != null) o["card"] = Engine.Uid(Card);
            if (Target != null) o["target"] = Engine.Uid(Target);
            return o;
        }
    }
}
