using System;
using System.Collections.Concurrent;
using System.IO;
using System.Net.Sockets;
using System.Text;
using System.Threading;
using Newtonsoft.Json;
using Newtonsoft.Json.Linq;

namespace OptcgBridge
{
    /// <summary>JSON-lines connection to the trainer. A background thread reads lines, so the sim can wait for a
    /// message without blocking its main thread (TryReceive) or block for one (Receive).</summary>
    internal sealed class BridgeClient : IDisposable
    {
        readonly TcpClient tcp;
        readonly StreamReader reader;
        readonly StreamWriter writer;
        readonly BlockingCollection<string> lines = new BlockingCollection<string>();
        readonly int receiveTimeoutMs;

        // Long on purpose: the trainer may pause for a training update, and it watches for hung workers itself.
        public BridgeClient(int port, int receiveTimeoutMs = 1800000)
        {
            this.receiveTimeoutMs = receiveTimeoutMs;
            tcp = new TcpClient("127.0.0.1", port) { NoDelay = true };
            var stream = tcp.GetStream();
            reader = new StreamReader(stream, new UTF8Encoding(false));
            writer = new StreamWriter(stream, new UTF8Encoding(false)) { AutoFlush = true, NewLine = "\n" };
            new Thread(ReadLoop) { IsBackground = true, Name = "optcg-bridge-reader" }.Start();
        }

        void ReadLoop()
        {
            try
            {
                string line;
                while ((line = reader.ReadLine()) != null)
                    lines.Add(line);
            }
            catch (Exception)
            {
                // the connection closed or was disposed
            }
            finally
            {
                lines.CompleteAdding();
            }
        }

        public void Send(JObject msg) => writer.WriteLine(msg.ToString(Formatting.None));

        /// <summary>How long Receive waits for a message before giving up; callers that poll with TryReceive apply
        /// the same limit themselves.</summary>
        public int ReceiveTimeoutMs => receiveTimeoutMs;

        public JObject Receive()
        {
            if (!lines.TryTake(out var line, receiveTimeoutMs))
                throw new IOException(lines.IsCompleted ? "trainer closed the connection" : "no message from the trainer");
            return JObject.Parse(line);
        }

        /// <summary>A message if one has arrived; false (keep running frames) if not.</summary>
        public bool TryReceive(out JObject msg)
        {
            if (lines.TryTake(out var line))
            {
                msg = JObject.Parse(line);
                return true;
            }
            if (lines.IsCompleted)
                throw new IOException("trainer closed the connection");
            msg = null;
            return false;
        }

        public void Dispose()
        {
            tcp.Dispose();
            reader.Dispose();
            writer.Dispose();
        }
    }
}
