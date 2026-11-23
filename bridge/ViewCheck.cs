using System.IO;
using System.Linq;
using UnityEngine;

namespace OptcgBridge
{
    /// <summary>
    /// Test-only check that the board is drawn from seat 0's side: once per turn, after the board settles, logs
    /// whether seat 0's hand is in the bottom half of the screen and seat 1's in the top half, and saves a
    /// screenshot. Writes to the screenshot folder, which outlives the sim's own log.
    /// </summary>
    internal sealed class ViewCheck
    {
        const int SettleFrames = 30;
        readonly string dir;
        int lastTurn = -1, framesInTurn;

        public ViewCheck(string dir)
        {
            this.dir = dir;
            Directory.CreateDirectory(dir);
        }

        public void Tick(GameplayLogicScript gls, int game)
        {
            int turn = gls.gsv_CurrentGame.iTurnNumber;
            if (turn != lastTurn)
            {
                lastTurn = turn;
                framesInTurn = 0;
            }
            if (++framesInTurn != SettleFrames)
                return;
            var bottom = Seat0AtBottom(gls);
            if (bottom.HasValue)
                File.AppendAllText(Path.Combine(dir, "view.log"), $"[optcg] view game={game} turn={turn} seat0_bottom={bottom.Value}\n");
            ScreenCapture.CaptureScreenshot(Path.Combine(dir, $"turn{game:D3}_{turn:D2}.png"));
        }

        /// <summary>Null when either hand is empty (nothing to judge).</summary>
        public static bool? Seat0AtBottom(GameplayLogicScript gls)
        {
            var mine = Live(gls.Lps_Players[0]).Select(ScreenY).ToList();
            var theirs = Live(gls.Lps_Players[1]).Select(ScreenY).ToList();
            if (mine.Count == 0 || theirs.Count == 0)
                return null;
            float mid = Screen.height / 2f;
            return mine.All(y => y < mid) && theirs.All(y => y > mid);
        }

        static System.Collections.Generic.IEnumerable<GameObject> Live(PlayerState p) =>
            (p.Lgo_MyHand ?? new System.Collections.Generic.List<GameObject>()).Where(go => go != null && go.activeInHierarchy);

        static float ScreenY(GameObject go)
        {
            var rect = go.GetComponent<RectTransform>();
            var canvas = go.GetComponentInParent<Canvas>()?.rootCanvas;
            if (rect != null && canvas != null)
            {
                var cam = canvas.renderMode == RenderMode.ScreenSpaceOverlay ? null : canvas.worldCamera;
                return RectTransformUtility.WorldToScreenPoint(cam, rect.position).y;
            }
            return Camera.main != null ? Camera.main.WorldToScreenPoint(go.transform.position).y : float.NaN;
        }
    }
}
