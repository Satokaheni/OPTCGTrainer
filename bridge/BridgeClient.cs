using System;
using System.IO;
using System.Net.Sockets;
using System.Text;
using Newtonsoft.Json;
using Newtonsoft.Json.Linq;

namespace OptcgBridge
{
    /// <summary>Blocking JSON-lines connection to the trainer. The sim's main thread waits on each reply.</summary>
    internal sealed class BridgeClient : IDisposable
    {
        readonly TcpClient tcp;
        readonly StreamReader reader;
        readonly StreamWriter writer;

        // Long on purpose: the trainer may pause for a training update, and it watches for hung workers itself.
        public BridgeClient(int port, int receiveTimeoutMs = 1800000)
        {
            tcp = new TcpClient("127.0.0.1", port) { NoDelay = true, ReceiveTimeout = receiveTimeoutMs };
            var stream = tcp.GetStream();
            reader = new StreamReader(stream, new UTF8Encoding(false));
            writer = new StreamWriter(stream, new UTF8Encoding(false)) { AutoFlush = true, NewLine = "\n" };
        }

        public void Send(JObject msg) => writer.WriteLine(msg.ToString(Formatting.None));

        public JObject Receive()
        {
            var line = reader.ReadLine();
            if (line == null)
                throw new IOException("trainer closed the connection");
            return JObject.Parse(line);
        }

        public void Dispose()
        {
            reader.Dispose();
            writer.Dispose();
            tcp.Dispose();
        }
    }
}
