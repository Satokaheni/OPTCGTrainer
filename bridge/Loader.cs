using System;
using System.IO;
using System.Linq;
using System.Reflection;
using Newtonsoft.Json;
using Newtonsoft.Json.Linq;
using UnityEngine;

namespace OptcgBridge
{
    /// <summary>Entry point: the patcher inserts a call to Init at the top of GameplayLogicScript.Awake.</summary>
    public static class Loader
    {
        static bool started;

        public static void Init()
        {
            // Skip the first-run dev-note scene, which would otherwise replace the gameplay scene.
            PlayerPrefs.SetInt("DevNote", 1);
            if (started)
                return;
            started = true;

            var args = BridgeArgs.FromEnvironment();
            if (args.DumpCardsPath == null && args.DumpRulesPath == null && args.CheckDecksPath == null && args.Port == null)
                return;
            var go = new GameObject("OptcgBridge");
            UnityEngine.Object.DontDestroyOnLoad(go);
            if (args.DumpCardsPath != null || args.DumpRulesPath != null)
            {
                var dumper = go.AddComponent<CardDumper>();
                dumper.Path = args.DumpCardsPath;
                dumper.RulesPath = args.DumpRulesPath;
            }
            if (args.CheckDecksPath != null)
                go.AddComponent<DeckChecker>().Folder = args.CheckDecksPath;
            if (args.Port != null)
                go.AddComponent<BridgeBehaviour>().Args = args;
        }
    }

    /// <summary>
    /// Writes the sim's full card database once it is loaded, one "id\tJSON" line per card, and then, if asked,
    /// its deck rules. The first Update comes after GameplayLogicScript.Awake, which has fetched and applied the
    /// sim's small updates, so both files show the cards and rules a player would get today.
    /// </summary>
    public sealed class CardDumper : MonoBehaviour
    {
        public string Path;
        public string RulesPath;

        void Update()
        {
            if (GameObject.Find("GameplayLogic") == null)
                return;
            var db = CardDatabaseScript.Instance != null ? CardDatabaseScript.Instance : FindAnyObjectByType<CardDatabaseScript>();
            if (db == null || db.dict_Cards == null || db.dict_Cards.Count == 0)
                return;
            // Built first, so a rules problem leaves no file of either kind behind.
            JObject rules = null;
            if (RulesPath != null)
            {
                try
                {
                    rules = RulesDumper.Build(GameObject.Find("GameplayLogic").GetComponent<GameplayLogicScript>(), db);
                }
                catch (Exception e)
                {
                    Debug.LogError(e is RulesDumper.MissingMember || e is RulesDumper.EmptyPart ? e.Message : "[optcg] rules: failed: " + e);
                    Destroy(this);
                    return;
                }
            }
            if (Path != null)
            {
                WriteAtomically(Path, w =>
                {
                    foreach (var kv in db.dict_Cards.OrderBy(k => k.Key, StringComparer.Ordinal))
                        if (kv.Value != null)
                            w.WriteLine(kv.Key + "\t" + JsonUtility.ToJson(kv.Value));
                });
                Debug.Log($"[optcg] dumped {db.dict_Cards.Count} cards to {Path}");
            }
            if (rules != null)
            {
                WriteAtomically(RulesPath, w => w.Write(rules.ToString(Formatting.Indented)));
                Debug.Log($"[optcg] dumped rules to {RulesPath}");
            }
            Destroy(this);
        }

        static void WriteAtomically(string path, Action<StreamWriter> write)
        {
            var tmp = path + ".tmp";
            using (var w = new StreamWriter(tmp, append: false))
                write(w);
            if (File.Exists(path))
                File.Delete(path);
            File.Move(tmp, path);
        }
    }

    /// <summary>
    /// The sim's deck rules as data: what its own deck check (GameplayLogicScript.ValidateDeck) consults. The
    /// rules that live in private methods are found by asking those methods, so the answers are the sim's.
    /// </summary>
    public static class RulesDumper
    {
        /// <summary>A member the dump needs is gone from the sim.</summary>
        public sealed class MissingMember : Exception
        {
            public MissingMember(string names) : base("[optcg] rules: the sim no longer has " + names) { }
        }

        /// <summary>A part of the rules came out empty, which no sim version's rules do: the sim changed under the dump.</summary>
        public sealed class EmptyPart : Exception
        {
            public EmptyPart(string name) : base("[optcg] rules: " + name + " is empty") { }
        }

        const BindingFlags Any = BindingFlags.Instance | BindingFlags.Public | BindingFlags.NonPublic;

        public static JObject Build(GameplayLogicScript gls, CardDatabaseScript db)
        {
            var g = typeof(GameplayLogicScript);
            var noLimit = g.GetMethod("CardHasNoDeckLimit", Any, null, new[] { typeof(string) }, null);
            var validForLeader = g.GetMethod("CardIsValidForLeader", Any, null, new[] { typeof(string), typeof(CardDefinition) }, null);
            var style = g.GetField("eMultiStyle", Any);
            var missing = new[]
            {
                ("CardHasNoDeckLimit(string)", noLimit), ("CardIsValidForLeader(string,CardDefinition)", validForLeader),
                ("eMultiStyle", (MemberInfo)style),
            }.Where(m => m.Item2 == null).Select(m => m.Item1).ToList();
            if (missing.Count > 0)
                throw new MissingMember(string.Join(", ", missing));

            var cards = db.dict_Cards.Where(kv => kv.Value != null && kv.Value.cardDefinition != null)
                .OrderBy(kv => kv.Key, StringComparer.Ordinal).Select(kv => kv.Value.cardDefinition).ToList();

            var anyNumber = new JArray(cards.Where(c => (bool)noLimit.Invoke(gls, new object[] { c.cardID })).Select(c => c.cardID));

            // The private leader check returns true for everything under the Unlimited style, so ask it as Western.
            var leaderRefuses = new JObject();
            var before = style.GetValue(gls);
            style.SetValue(gls, MultiplayerStyle.Western);
            try
            {
                foreach (var leader in cards.Where(c => c.cardType == CardType.Leader))
                {
                    var name = leader.characterName + "[" + leader.cardID + "]";
                    var refused = cards.Where(c => c.cardType != CardType.Leader
                        && !(bool)validForLeader.Invoke(gls, new object[] { name, c })).Select(c => c.cardID).ToList();
                    if (refused.Count > 0)
                        leaderRefuses[leader.cardID] = new JArray(refused);
                }
            }
            finally
            {
                style.SetValue(gls, before);
            }

            var blocks = new JObject();
            foreach (var kv in db.dict_Sets.OrderBy(k => k.Key, StringComparer.Ordinal))
                if (kv.Value != null)
                    blocks[kv.Key] = kv.Value.blockNumber;

            var categories = new JObject();
            foreach (CardCategory c in Enum.GetValues(typeof(CardCategory)).Cast<CardCategory>().OrderBy(c => (int)c).Distinct())
                categories[((int)c).ToString()] = c.ToString();

            var formats = new JArray(gls.Formats.Where(f => f != null).Select(f => JObject.Parse(JsonUtility.ToJson(f))));

            var rules = new JObject
            {
                ["formats"] = formats,
                ["blocks"] = blocks,
                ["any_number"] = anyNumber,
                ["leader_refuses"] = leaderRefuses,
                ["categories"] = categories,
            };
            foreach (var part in rules.Properties())
                if (!part.Value.HasValues)
                    throw new EmptyPart(part.Name);
            return rules;
        }
    }

    /// <summary>
    /// Asks the sim's own deck check (GameplayLogicScript.ValidateDeck) about every *.txt deck in a folder, once the
    /// cards are loaded, as Standard (the sim's Western) and as Unlimited, and writes the answers to answers.json in
    /// that folder: {"deck.txt": {"Western": true, "Unlimited": false}}. Our own deck rules are tested against it.
    /// </summary>
    public sealed class DeckChecker : MonoBehaviour
    {
        public string Folder;

        const BindingFlags Any = BindingFlags.Instance | BindingFlags.Public | BindingFlags.NonPublic;

        void Update()
        {
            var logic = GameObject.Find("GameplayLogic");
            if (logic == null)
                return;
            var gls = logic.GetComponent<GameplayLogicScript>();
            var db = CardDatabaseScript.Instance != null ? CardDatabaseScript.Instance : FindAnyObjectByType<CardDatabaseScript>();
            if (gls == null || gls.card_Database == null || db == null || db.dict_Cards == null || db.dict_Cards.Count == 0)
                return;
            try
            {
                var answers = Check(gls);
                var path = System.IO.Path.Combine(Folder, "answers.json");
                var tmp = path + ".tmp";
                File.WriteAllText(tmp, answers.ToString(Formatting.Indented));
                if (File.Exists(path))
                    File.Delete(path);
                File.Move(tmp, path);
                Debug.Log($"[optcg] checked {answers.Count} decks, answers in {path}");
            }
            catch (Exception e)
            {
                Debug.LogError("[optcg] checkdecks: failed: " + e);
            }
            Destroy(this);
        }

        JObject Check(GameplayLogicScript gls)
        {
            var g = typeof(GameplayLogicScript);
            var validate = g.GetMethod("ValidateDeck", Any, null, new[] { typeof(string), typeof(bool) }, null);
            var style = g.GetField("eMultiStyle", Any);
            if (validate == null || style == null)
                throw new InvalidOperationException("[optcg] checkdecks: the sim no longer has " + (validate == null ? "ValidateDeck(string,bool)" : "eMultiStyle"));
            var files = Directory.GetFiles(Folder, "*.txt").OrderBy(f => f, StringComparer.Ordinal).ToList();
            var answers = new JObject();
            var before = style.GetValue(gls);
            try
            {
                foreach (var file in files)
                {
                    var answer = new JObject();
                    foreach (var s in new[] { MultiplayerStyle.Western, MultiplayerStyle.Unlimited })
                    {
                        style.SetValue(gls, s);
                        answer[s.ToString()] = (bool)validate.Invoke(gls, new object[] { file, false });
                    }
                    answers[System.IO.Path.GetFileName(file)] = answer;
                }
            }
            finally
            {
                style.SetValue(gls, before);
            }
            return answers;
        }
    }
}
