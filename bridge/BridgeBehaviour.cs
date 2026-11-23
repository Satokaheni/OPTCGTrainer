using System;
using System.Diagnostics;
using Newtonsoft.Json.Linq;
using UnityEngine;
using Debug = UnityEngine.Debug;

namespace OptcgBridge
{
    /// <summary>Connects to the trainer, then drives the game one action per frame. Quits when told or on error.</summary>
    public sealed class BridgeBehaviour : MonoBehaviour
    {
        public BridgeArgs Args;
        BridgeClient client;
        GameDriver driver;

        void Start()
        {
            Application.targetFrameRate = -1;
            QualitySettings.vSyncCount = 0;
            try
            {
                client = new BridgeClient(Args.Port.Value);
                client.Send(new JObject
                {
                    ["type"] = "hello",
                    ["worker"] = Args.Worker,
                    ["pid"] = Process.GetCurrentProcess().Id,
                    ["sim_version"] = Application.version,
                    ["human_seat"] = Args.HumanSeat.HasValue ? (JToken)Args.HumanSeat.Value : JValue.CreateNull(),
                });
                var first = client.Receive();
                if ((string)first["type"] == "quit")
                {
                    Shutdown();
                    return;
                }
                driver = new GameDriver(Args, client, first);
            }
            catch (Exception e)
            {
                Debug.LogError("[optcg] bridge could not start: " + e);
                Shutdown();
            }
        }

        void Update()
        {
            // The sim resets the frame cap in its own Awake; keep it uncapped for self-play, and at 60 when a
            // person is watching a window.
            Application.targetFrameRate = Args.HumanSeat.HasValue && !Application.isBatchMode ? 60 : -1;
            if (driver == null)
                return;
            try
            {
                driver.Tick();
                if (driver.Quit)
                    Shutdown();
            }
            catch (Exception e)
            {
                Debug.LogError("[optcg] bridge failed: " + e);
                try { client?.Send(new JObject { ["type"] = "error", ["message"] = e.ToString() }); } catch { }
                Shutdown();
            }
        }

        void Shutdown()
        {
            driver = null;
            client?.Dispose();
            client = null;
            Application.Quit();
        }
    }
}
