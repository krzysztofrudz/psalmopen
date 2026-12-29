"""Serve the local prototype and bridge it to the macOS audience window."""

import argparse
import json
import subprocess
import tempfile
import threading
from functools import partial
from http.server import SimpleHTTPRequestHandler, ThreadingHTTPServer
from pathlib import Path


ROOT = Path(__file__).resolve().parent
ASSETS = {"/", "/index.html", "/workspace.css", "/workspace.js"}


class Display:
    def __init__(self, process):
        self.process = process
        self.changed = threading.Condition()
        self.state = {"screens": [], "outputs": []}
        self.responses = {}
        self.pending = set()
        self.sequence = 0
        threading.Thread(target=self.read_reports, daemon=True).start()

    def read_reports(self):
        for line in self.process.stdout:
            report = json.loads(line)
            with self.changed:
                self.state = {key: report[key] for key in self.state}
                if report.get("request") in self.pending:
                    self.responses[report["request"]] = report
                self.changed.notify_all()

    def command(self, body):
        with self.changed:
            self.sequence += 1
            request = self.sequence
            self.pending.add(request)
            try:
                payload = json.dumps({**body, "request": request})
                self.process.stdin.write(payload + "\n")
                self.process.stdin.flush()
                if self.changed.wait_for(lambda: request in self.responses, timeout=2):
                    return self.responses.pop(request)
                return {"error": "Brak odpowiedzi z okna projekcji."}
            finally:
                self.pending.remove(request)


class Handler(SimpleHTTPRequestHandler):
    def __init__(self, *args, display, **kwargs):
        self.display = display
        super().__init__(*args, directory=ROOT, **kwargs)

    def log_request(self, code="-", size="-"):
        if self.path != "/api/displays" or code != 200:
            super().log_request(code, size)

    def reply(self, body):
        data = json.dumps(body).encode()
        self.send_response(200)
        self.send_header("Content-Type", "application/json")
        self.send_header("Cache-Control", "no-store")
        self.send_header("Content-Length", str(len(data)))
        self.end_headers()
        self.wfile.write(data)

    def do_GET(self):
        path = self.path.partition("?")[0]
        if path == "/api/displays":
            self.reply(self.display.state)
        elif path in ASSETS:
            super().do_GET()
        else:
            self.send_error(404)

    def do_POST(self):
        if self.path != "/api/output":
            self.send_error(404)
            return
        if self.headers.get("Origin") != f"http://127.0.0.1:{self.server.server_port}":
            self.send_error(403)
            return
        try:
            length = int(self.headers.get("Content-Length", "0"))
            if not 0 < length <= 128 * 1024:
                raise ValueError()
            body = json.loads(self.rfile.read(length))
            if not isinstance(body, dict) or body.get("action") not in {"open", "frame", "close", "identify"} or not isinstance(body.get("session"), str):
                raise ValueError()
            self.reply(self.display.command(body))
        except ValueError:
            self.send_error(400)
        except OSError:
            self.reply({"error": "Proces projekcji jest niedostępny."})


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--port", type=int, default=8765)
    args = parser.parse_args()
    with tempfile.TemporaryDirectory(prefix="psalmopen-display-") as directory:
        binary = Path(directory) / "audience"
        subprocess.run(["swiftc", ROOT / "display.swift", "-o", binary], check=True)
        with subprocess.Popen([binary], stdin=subprocess.PIPE, stdout=subprocess.PIPE, text=True) as process:
            try:
                handler = partial(Handler, display=Display(process))
                with ThreadingHTTPServer(("127.0.0.1", args.port), handler) as server:
                    print(f"http://127.0.0.1:{args.port}/", flush=True)
                    server.serve_forever()
            finally:
                process.terminate()


if __name__ == "__main__":
    main()
