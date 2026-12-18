#!/usr/bin/env python3
"""Serve the built site for local checks: `serve-site.py [DIST] [PORT]`.

A plain static server that sends the production content security policy, `.wasm` as application/wasm and uses the gzip copy of each text
file when the browser accepts it, as the production server does. Binds to 127.0.0.1 only.
"""
import functools
import http.server
import os
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
TYPES = {".wasm": "application/wasm", ".js": "text/javascript", ".css": "text/css", ".json": "application/json", ".md": "text/markdown", ".txt": "text/plain", ".xml": "application/xml"}


CSP = (ROOT / "site" / "audit" / "csp.txt").read_text().strip()


class Handler(http.server.SimpleHTTPRequestHandler):
    extensions_map = {**http.server.SimpleHTTPRequestHandler.extensions_map, **TYPES}

    def end_headers(self):
        # The header production sends (`site/audit/csp.txt`), so a page that needs more fails here too.
        self.send_header("Content-Security-Policy", CSP)
        super().end_headers()

    def send_head(self):
        path = Path(self.translate_path(self.path))
        gz = path.with_name(path.name + ".gz")
        if path.is_file() and gz.is_file() and "gzip" in self.headers.get("Accept-Encoding", ""):
            self.send_response(200)
            self.send_header("Content-Type", self.guess_type(str(path)))
            self.send_header("Content-Encoding", "gzip")
            self.send_header("Content-Length", str(gz.stat().st_size))
            self.end_headers()
            return open(gz, "rb")
        return super().send_head()

    def send_error(self, code, message=None, explain=None):
        page = Path(self.directory) / "404.html"
        if code == 404 and page.is_file():
            body = page.read_bytes()
            self.send_response(404)
            self.send_header("Content-Type", "text/html; charset=utf-8")
            self.send_header("Content-Length", str(len(body)))
            self.end_headers()
            if self.command != "HEAD":
                self.wfile.write(body)
            return
        super().send_error(code, message, explain)


def main(argv):
    default = Path(os.environ.get("CARGO_TARGET_DIR", ROOT / "target")) / "site-out" / "dist"
    directory = str(Path(argv[1]) if len(argv) > 1 else default)
    port = int(argv[2]) if len(argv) > 2 else 8080
    handler = functools.partial(Handler, directory=directory)
    with http.server.ThreadingHTTPServer(("127.0.0.1", port), handler) as server:
        print(f"serving {directory} at http://127.0.0.1:{port}/", flush=True)
        server.serve_forever()


if __name__ == "__main__":
    main(sys.argv)
