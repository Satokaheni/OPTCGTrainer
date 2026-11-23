using System.Collections.Generic;
using System.Linq;
using Newtonsoft.Json.Linq;
using TMPro;
using UnityEngine;
using UnityEngine.UI;

namespace OptcgBridge
{
    /// <summary>
    /// Human-seat mode: draws the board the way a real game shows it to the person on `seat`. Solo mode is
    /// built for one person playing both sides, so it draws both hands face up. This only changes what is drawn
    /// (sprites, the hover preview, which buttons show), never the engine's own state, so the rules and the
    /// AI's view are untouched.
    /// Hidden: the other seat's hand, both decks, face-down life, and the other seat's search results.
    /// Removed: turn restart/back/forward and save-state (they would rewrite a recorded game), the bug-report
    /// and OPBounty buttons (online), Cancel Match (multiplayer-only, it throws in solo), and the life peek
    /// buttons.
    /// </summary>
    internal sealed class HiddenView : MonoBehaviour
    {
        public static HiddenView Instance { get; private set; }
        GameplayLogicScript gls;
        int seat;
        GameObject opBountyButton;
        int framesToOpBountyLookup;
        readonly HashSet<int> reportedLogLines = new HashSet<int>();

        public void Init(GameplayLogicScript gls, int seat)
        {
            this.gls = gls;
            this.seat = seat;
            Instance = this;
        }

        void LateUpdate()
        {
            if (gls != null && gls.Lps_Players != null && gls.Lps_Players.Count == 2)
                Apply();
        }

        void OnDestroy()
        {
            if (Instance == this)
                Instance = null;
        }

        /// <summary>True when the person on `seat` may not see this card's face right now.</summary>
        public bool Hidden(GameObject go)
        {
            var cls = go != null ? go.GetComponent<CardLogicScript>() : null;
            if (cls == null || cls.myCard.cardDef == null || cls.myCard.cardDef.cardID == "Don")
                return false;
            for (int i = 0; i < gls.Lps_Players.Count; i++)
            {
                var p = gls.Lps_Players[i];
                if (In(p.Lgo_MyLeader, go) || In(p.Lgo_MyDeploy, go) || In(p.Lgo_MyStage, go) || In(p.Lgo_MyTrash, go))
                    return false;
            }
            var top = Engine.List(Engine.TopDeck, gls);
            if (In(top, go))
            {
                int owner = gls.acaActive != null ? gls.acaActive.iPlayerID : gls.gsv_CurrentGame.iPlayerAction;
                return owner != seat;  // a search's cards are seen by whoever is resolving it
            }
            for (int i = 0; i < gls.Lps_Players.Count; i++)
            {
                var p = gls.Lps_Players[i];
                if (In(p.Lgo_MyHand, go))
                    return i != seat;
                if (In(p.Lgo_MyDeck, go))
                    return true;
                if (In(p.Lgo_MyLifeDeck, go))
                    return !(cls.myCard.bFaceUp || cls.myCard.bForcedFaceUp);
            }
            return false;
        }

        public void Apply()
        {
            foreach (var go in Candidates())
                if (Hidden(go))
                    ShowBack(go);
            BlockPreview();
            foreach (var go in Blocked().Values)
                if (go != null && go.activeSelf)
                    go.SetActive(false);
            foreach (var b in ChoiceButtons())
                if ((b.myType == ButtonChoiceType.PeekOppLife || b.myType == ButtonChoiceType.PeekMyLife) && b.gameObject.activeSelf)
                    b.gameObject.SetActive(false);
        }

        void BlockPreview()
        {
            var focused = gls.go_FocusedObject;
            if (focused != null && Hidden(focused) && gls.img_CardPreview != null)
                gls.img_CardPreview.enabled = false;
        }

        void ShowBack(GameObject go)
        {
            var img = go.GetComponent<Image>();
            if (img == null)
                return;
            var lib = gls.sc_ImageLibrary;
            bool mine = gls.FindCardOwner(go) == gls.Lps_Players[0];
            var back = (mine ? lib.CardBackMine : lib.CardBackOpponent) ?? lib.CardBackRegular;
            if (img.sprite != back)
                img.sprite = back;
            // Child 6 is the id/name text the sim shows when a card image is missing (CardLogicScript.SetFaceUp).
            if (go.transform.childCount > 6 && go.transform.GetChild(6).gameObject.activeSelf)
                go.transform.GetChild(6).gameObject.SetActive(false);
        }

        bool IsBack(Sprite s)
        {
            var lib = gls.sc_ImageLibrary;
            return s == lib.CardBackRegular || s == lib.CardBackOpponent || s == lib.CardBackMine || s == lib.CardBackDon;
        }

        bool FaceDrawn(GameObject go)
        {
            var img = go.GetComponent<Image>();
            if (img != null && img.enabled && img.sprite != null && !IsBack(img.sprite))
                return true;
            return go.transform.childCount > 6 && go.transform.GetChild(6).gameObject.activeInHierarchy
                && !string.IsNullOrEmpty(go.transform.GetChild(6).GetComponent<TMP_Text>()?.text);
        }

        IEnumerable<GameObject> Candidates()
        {
            foreach (var p in gls.Lps_Players)
                foreach (var zone in new[] { p.Lgo_MyHand, p.Lgo_MyDeck, p.Lgo_MyLifeDeck })
                    foreach (var go in Live(zone))
                        yield return go;
            foreach (var go in Live(Engine.List(Engine.TopDeck, gls)))
                yield return go;
        }

        Dictionary<string, GameObject> Blocked()
        {
            if (--framesToOpBountyLookup <= 0)
            {
                framesToOpBountyLookup = 60;
                var opb = FindAnyObjectByType<OPBManager>();
                opBountyButton = opb != null && opb.toggleButtonText != null
                    ? opb.toggleButtonText.GetComponentInParent<Button>(true)?.gameObject : null;
            }
            return new Dictionary<string, GameObject>
            {
                ["RestartTurn"] = gls.go_GameStateRestartTurn,
                ["BackTurn"] = gls.go_GameStateBackTurn,
                ["ForwardTurn"] = gls.go_GameStateForwardTurn,
                ["RestartTurnPopUp"] = gls.go_RestartTurnPopUp,
                ["SaveGameState"] = gls.go_SaveGameState,
                ["ReportBug"] = gls.go_ReportBug,
                ["CancelMatch"] = gls.go_RequestCancelBtn,  // multiplayer-only: throws in solo
                ["DownloadLog"] = gls.go_DownloadLog,  // writes the all-seeing log (Rocks's draws) to a file and clipboard
                ["OPBounty"] = opBountyButton,
            };
        }

        IEnumerable<ChoiceButtonScript> ChoiceButtons()
        {
            foreach (var go in new[] { gls.go_ChoiceButton1, gls.go_ChoiceButton2, gls.go_ChoiceButton3, gls.go_ChoiceButton4,
                                       gls.go_GuessButton, gls.go_GuessButtonLeft, gls.go_GuessButtonRight })
            {
                var b = go != null ? go.GetComponent<ChoiceButtonScript>() : null;
                if (b != null)
                    yield return b;
            }
        }

        /// <summary>Test only (-optcgDebugView): what the screen shows right now, after hiding.</summary>
        public JObject DebugView()
        {
            Apply();
            var faces = Candidates().Where(FaceDrawn).Select(Engine.Uid);
            var reveals = new List<int>();
            var previous = gls.go_FocusedObject;
            foreach (var go in Candidates().Where(Hidden).ToList())
            {
                gls.go_FocusedObject = go;
                Engine.ShowFocusedCard(gls);
                BlockPreview();
                var preview = gls.img_CardPreview;
                if (preview != null && preview.enabled && preview.sprite != null && !IsBack(preview.sprite))
                    reveals.Add(Engine.Uid(go));
            }
            gls.go_FocusedObject = previous;
            Engine.ShowFocusedCard(gls);
            BlockPreview();
            // Log lines added since the last report, by line object: the panel keeps old games' lines and drops
            // the oldest, so its text is not a growing prefix.
            var logRoot = gls.go_LogView != null ? gls.go_LogView.transform.GetChild(0).GetChild(0) : null;
            var newLines = new List<string>();
            if (logRoot != null)
                foreach (var t in logRoot.GetComponentsInChildren<TMP_Text>())
                    if (reportedLogLines.Add(t.GetInstanceID()))
                        newLines.Add(t.text);
            return new JObject
            {
                ["faces_shown"] = new JArray(faces),
                ["preview_reveals"] = new JArray(reveals),
                ["log_new"] = new JArray(newLines),
                ["buttons"] = new JArray(ChoiceButtons().Where(b => b.gameObject.activeInHierarchy).Select(b => b.myType.ToString())),
                ["menu"] = new JArray(Blocked().Where(kv => kv.Value != null && kv.Value.activeInHierarchy).Select(kv => kv.Key)),
            };
        }

        static bool In(List<GameObject> zone, GameObject go) => zone != null && zone.Contains(go);

        static IEnumerable<GameObject> Live(List<GameObject> zone) =>
            zone == null ? Enumerable.Empty<GameObject>() : zone.Where(go => go != null && go.activeInHierarchy).ToList();
    }
}
