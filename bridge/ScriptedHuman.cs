using System;
using System.Collections.Generic;
using System.Linq;

namespace OptcgBridge
{
    /// <summary>
    /// Test-only stand-in for the person on the human seat: picks a random legal action and performs it one
    /// input per frame (plus Pause frames between inputs), through the same calls the UI makes.
    /// </summary>
    internal sealed class ScriptedHuman
    {
        readonly Random rng;
        readonly int pause;
        readonly double noise;
        readonly Queue<Action> inputs = new Queue<Action>();
        int wait;

        /// <summary>Index of the last action started, in the list it was picked from.</summary>
        public int? LastStarted { get; private set; }

        public ScriptedHuman(int seed, int pause, double noise = 0)
        {
            rng = new Random(seed);
            this.pause = pause;
            this.noise = noise;
        }

        public bool Busy => inputs.Count > 0;

        /// <summary>Drop the rest of the current action (its decision closed).</summary>
        public void Clear() => inputs.Clear();

        /// <summary>Pick one of these actions and start it. Returns the chosen index.</summary>
        public int Start(GameplayLogicScript gls, List<GameAction> actions)
        {
            inputs.Clear();
            if (noise > 0 && rng.NextDouble() < noise)
                inputs.Enqueue(StrayInput(gls, actions));
            int index = rng.Next(actions.Count);
            var steps = ActionExecutor.Steps(gls, actions[index]).ToList();
            if (actions[index].Kind == "attach")
                inputs.Enqueue(() => { foreach (var s in steps) s(); });  // a person's quick DON-then-target click
            else
                foreach (var input in steps)
                    inputs.Enqueue(input);
            LastStarted = index;
            wait = 0;
            Next();
            return index;
        }

        /// <summary>Press Cancel, as a person backs out of a half-made action.</summary>
        public void BackOut(GameplayLogicScript gls)
        {
            inputs.Clear();
            var cancel = ActionEnumerator.ActiveButtons(gls).FirstOrDefault(b => b.myType == ButtonChoiceType.Cancel);
            if (cancel != null)
                inputs.Enqueue(() => cancel.ImClicked());
            wait = 0;
            Next();
        }

        /// <summary>A click a person might make that isn't the action they go on to take: any card on the board (either
        /// side's hand, characters, leader, stage, DON), or a shown button the bridge didn't list.</summary>
        Action StrayInput(GameplayLogicScript gls, List<GameAction> actions)
        {
            var listed = new HashSet<ChoiceButtonScript>(actions.Where(a => a.ButtonObj != null).Select(a => a.ButtonObj));
            var unlisted = ActionEnumerator.ActiveButtons(gls).Where(b => !listed.Contains(b)).ToList();
            if (unlisted.Count > 0 && rng.Next(2) == 0)
            {
                var b = unlisted[rng.Next(unlisted.Count)];
                return () => b.ImClicked();
            }
            // Not the trash: clicking it opens the trash viewer, which a person closes again and the stand-in can't.
            var cards = gls.Lps_Players.SelectMany(p => new[] { p.Lgo_MyHand, p.Lgo_MyDeploy, p.Lgo_MyLeader, p.Lgo_MyStage,
                                                                  p.Lgo_MyDonCostArea })
                .Where(z => z != null).SelectMany(z => z).Where(go => go != null && go.activeInHierarchy).ToList();
            var card = cards.Count > 0 ? cards[rng.Next(cards.Count)] : null;
            return () => { if (card != null) Engine.ClickCard(gls, card); };
        }

        /// <summary>Run the next input once the pause has passed. Returns true when the action is complete.</summary>
        public bool Next()
        {
            if (inputs.Count == 0)
                return true;
            if (wait-- > 0)
                return false;
            var input = inputs.Dequeue();
            wait = pause;
            try
            {
                input();
            }
            catch (Exception e)
            {
                // A person whose click does nothing just carries on; drop the rest of this action.
                UnityEngine.Debug.LogWarning("[optcg] scripted human input failed: " + (e.InnerException ?? e).Message);
                inputs.Clear();
            }
            return inputs.Count == 0;
        }
    }
}
