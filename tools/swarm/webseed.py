#!/usr/bin/env python3
"""HTTP file server for BEP 19 web seeds in the Phase 4 swarm (U7). Python 3 standard library only.

Serves ROOT (default /work/payloads, the driver's payload directory) with single-range `Range:` support, HEAD, 404 and
416, percent-decoded paths (non-ASCII names). Counts bytes sent per client address and per path.

  GET /_stats                      JSON: config, per client IP: requests, ranges, bytes; per path: bytes; 404 count
  GET /_admin/set?rate=N&delay=S   rate: bytes per second per connection (0 = unlimited), delay: seconds before each reply
  GET /_admin/reset                clear the counters
Every file request is logged (one line, flushed): client, method, path, range, status, bytes.
Environment: WEBSEED_PORT (8080), WEBSEED_ROOT, WEBSEED_RATE (0).
"""
import json
import os
import re
import sys
import threading
import time
import urllib.parse
from http.server import BaseHTTPRequestHandler, ThreadingHTTPServer

PORT = int(os.environ.get("WEBSEED_PORT", "8080"))
ROOT = os.path.realpath(os.environ.get("WEBSEED_ROOT", "/work/payloads"))
CONFIG = {"rate": int(os.environ.get("WEBSEED_RATE", "0")), "delay": 0.0}
LOCK = threading.Lock()
BY_CLIENT = {}   # ip -> {"requests", "bytes"}
BY_PATH = {}     # path -> bytes
MISC = {"not_found": 0, "bad_range": 0}


def log(msg):
    sys.stdout.write("%s %s\n" % (time.strftime("%H:%M:%S", time.gmtime()), msg))
    sys.stdout.flush()


class Handler(BaseHTTPRequestHandler):
    protocol_version = "HTTP/1.1"
    server_version = "swarm-webseed/1"

    def log_message(self, fmt, *args):
        pass

    def send_plain(self, code, body, ctype="text/plain"):
        self.send_response(code)
        self.send_header("Content-Type", ctype)
        self.send_header("Content-Length", str(len(body)))
        self.end_headers()
        if self.command != "HEAD":
            self.wfile.write(body)

    def do_HEAD(self):
        self.do_GET()

    def do_GET(self):
        path, _, query = self.path.partition("?")
        path = urllib.parse.unquote(path)
        if path == "/_stats":
            with LOCK:
                out = {"config": dict(CONFIG), "clients": {k: dict(v) for k, v in BY_CLIENT.items()},
                       "paths": dict(BY_PATH), "misc": dict(MISC), "total_bytes": sum(v["bytes"] for v in BY_CLIENT.values())}
            return self.send_plain(200, json.dumps(out, indent=1).encode(), "application/json")
        if path == "/_admin/set":
            for k, v in urllib.parse.parse_qsl(query):
                CONFIG[k] = float(v) if k == "delay" else int(v)
            log("ADMIN config %s" % json.dumps(CONFIG))
            return self.send_plain(200, json.dumps(CONFIG).encode(), "application/json")
        if path == "/_admin/reset":
            with LOCK:
                BY_CLIENT.clear()
                BY_PATH.clear()
                MISC.update({"not_found": 0, "bad_range": 0})
            return self.send_plain(200, b"ok\n")
        client = self.client_address[0]
        full = os.path.realpath(os.path.join(ROOT, path.lstrip("/")))
        if CONFIG["delay"]:
            time.sleep(CONFIG["delay"])
        if not full.startswith(ROOT + os.sep) or not os.path.isfile(full):
            with LOCK:
                MISC["not_found"] += 1
            log("%s %s %s -> 404" % (client, self.command, path))
            return self.send_plain(404, b"not found\n")
        size = os.path.getsize(full)
        rng = self.headers.get("Range")
        start, end, code = 0, size - 1, 200
        if rng:
            m = re.fullmatch(r"bytes=(\d*)-(\d*)", rng.strip())
            if not m or (m.group(1) == "" and m.group(2) == ""):
                with LOCK:
                    MISC["bad_range"] += 1
                return self.send_plain(416, b"bad range\n")
            if m.group(1) == "":
                start = max(size - int(m.group(2)), 0)
            else:
                start = int(m.group(1))
                if m.group(2):
                    end = min(int(m.group(2)), size - 1)
            if start >= size or start > end:
                with LOCK:
                    MISC["bad_range"] += 1
                self.send_response(416)
                self.send_header("Content-Range", "bytes */%d" % size)
                self.send_header("Content-Length", "0")
                self.end_headers()
                log("%s %s %s range=%s -> 416" % (client, self.command, path, rng))
                return
            code = 206
        length = end - start + 1
        self.send_response(code)
        self.send_header("Content-Type", "application/octet-stream")
        self.send_header("Accept-Ranges", "bytes")
        self.send_header("Content-Length", str(length))
        if code == 206:
            self.send_header("Content-Range", "bytes %d-%d/%d" % (start, end, size))
        self.end_headers()
        sent = 0
        if self.command != "HEAD":
            try:
                with open(full, "rb") as f:
                    f.seek(start)
                    left = length
                    while left > 0:
                        rate = CONFIG["rate"]
                        chunk = f.read(min(left, 16384 if rate else 262144))
                        if not chunk:  # HK12-B6: file shrank after the size check; without this the loop spins forever
                            log("%s %s %s short read: sent %d of %d" % (client, self.command, path, sent, length))
                            break
                        self.wfile.write(chunk)
                        left -= len(chunk)
                        sent += len(chunk)
                        if rate:
                            time.sleep(len(chunk) / rate)
            except (BrokenPipeError, ConnectionResetError):
                pass
            with LOCK:
                c = BY_CLIENT.setdefault(client, {"requests": 0, "bytes": 0})
                c["requests"] += 1
                c["bytes"] += sent
                BY_PATH[path] = BY_PATH.get(path, 0) + sent
        log("%s %s %s range=%s -> %d sent=%d" % (client, self.command, path, rng, code, sent))


def main():
    import signal
    signal.signal(signal.SIGTERM, lambda *a: os._exit(0))
    httpd = ThreadingHTTPServer(("0.0.0.0", PORT), Handler)
    httpd.daemon_threads = True
    log("webseed listening on %d root=%s config=%s" % (PORT, ROOT, json.dumps(CONFIG)))
    httpd.serve_forever()


if __name__ == "__main__":
    main()
