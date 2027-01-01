"""Exercise DSH itself with a synthetic local streaming endpoint."""
import json
from http.server import BaseHTTPRequestHandler, ThreadingHTTPServer
from threading import Thread

from adapter import reply

requests = []


class Model(BaseHTTPRequestHandler):
    def do_POST(self):
        body = json.loads(self.rfile.read(int(self.headers["Content-Length"])))
        requests.append((self.path, body))
        self.send_response(200)
        self.send_header("Content-Type", "text/event-stream")
        self.end_headers()
        for delta, reason in [({"role": "assistant", "content": "orin-ok"}, None), ({}, "stop")]:
            chunk = {
                "id": "chatcmpl-orin", "model": "orin-local", "created": 1,
                "object": "chat.completion.chunk",
                "choices": [{"index": 0, "delta": delta, "finish_reason": reason}],
            }
            self.wfile.write(f"data: {json.dumps(chunk)}\n\n".encode())
        self.wfile.write(b"data: [DONE]\n\n")


for invalid in (" ", " /help", "x" * 4097):
    try:
        reply(invalid)
    except ValueError:
        continue
    raise AssertionError("invalid input accepted")

with ThreadingHTTPServer(("127.0.0.1", 8080), Model) as server:
    Thread(target=server.serve_forever, daemon=True).start()
    try:
        answer = reply("synthetic-probe")
    finally:
        server.shutdown()

assert answer == "orin-ok"
assert requests
for path, body in requests:
    assert path == "/v1/chat/completions"
    assert body["model"] == "orin-local"
    assert not body.get("tools") and not body.get("functions")
assert "synthetic-probe" in json.dumps(requests[0][1]["messages"])
print("DSH local turn passed with no advertised tools")
