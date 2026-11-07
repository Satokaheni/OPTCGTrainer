using System;
using System.IO;
using System.Linq;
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
            if (args.DumpCardsPath == null && args.Port == null)
                return;
            var go = new GameObject("OptcgBridge");
            UnityEngine.Object.DontDestroyOnLoad(go);
            if (args.DumpCardsPath != null)
                go.AddComponent<CardDumper>().Path = args.DumpCardsPath;
            if (args.Port != null)
                go.AddComponent<BridgeBehaviour>().Args = args;
        }
    }

    /// <summary>Writes the sim's full card database once it is loaded, one "id\tJSON" line per card.</summary>
    public sealed class CardDumper : MonoBehaviour
    {
        public string Path;

        void Update()
        {
            if (GameObject.Find("GameplayLogic") == null)
                return;
            var db = CardDatabaseScript.Instance != null ? CardDatabaseScript.Instance : FindAnyObjectByType<CardDatabaseScript>();
            if (db == null || db.dict_Cards == null || db.dict_Cards.Count == 0)
                return;
            var tmp = Path + ".tmp";
            using (var w = new StreamWriter(tmp, append: false))
            {
                foreach (var kv in db.dict_Cards.OrderBy(k => k.Key, StringComparer.Ordinal))
                    if (kv.Value != null)
                        w.WriteLine(kv.Key + "\t" + JsonUtility.ToJson(kv.Value));
            }
            if (File.Exists(Path))
                File.Delete(Path);
            File.Move(tmp, Path);
            Debug.Log($"[optcg] dumped {db.dict_Cards.Count} cards to {Path}");
            Destroy(this);
        }
    }
}
