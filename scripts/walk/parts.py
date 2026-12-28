"""parts.py PORT: gives the kept list of released parts as its makers' server does, with the signature in a header."""
import http.server
import sys
from pathlib import Path

KEPT = Path(__file__).parent / "parts"
BODY, SIGNATURE = (KEPT / "index.json").read_bytes(), (KEPT / "index.json.sig").read_text().strip()


class Gives(http.server.BaseHTTPRequestHandler):
    def do_GET(self):
        good = self.path == "/index.json"
        self.send_response(200 if good else 404)
        self.send_header("content-type", "application/json")
        self.send_header("content-length", str(len(BODY) if good else 0))
        self.send_header("x-cortexkit-signature-ed25519", SIGNATURE)
        self.end_headers()
        if good:
            self.wfile.write(BODY)


http.server.ThreadingHTTPServer(("127.0.0.1", int(sys.argv[1])), Gives).serve_forever()
