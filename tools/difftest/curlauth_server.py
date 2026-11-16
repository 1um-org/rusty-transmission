#!/usr/bin/env python3
"""Tiny RPC stand-in that demands HTTP authentication (Phase 4 U9a, remote.361 / CURLAUTH_ANY).
Usage: curlauth_server.py PORT MODE LOGFILE   (MODE: none basic digest both ntlm-only)
Logs one line per request: METHOD PATH auth=<scheme|-> sid=<0|1>. Answers 401 until the accepted scheme is sent,
then 409 + session id, then 200 + an empty torrent list."""
import sys
from http.server import BaseHTTPRequestHandler, HTTPServer

port, mode, logfile = int(sys.argv[1]), sys.argv[2], sys.argv[3]
log = open(logfile, "w")


class H(BaseHTTPRequestHandler):
    protocol_version = "HTTP/1.1"

    def log_message(self, *a):
        pass

    def _handle(self):
        n = int(self.headers.get("Content-Length") or 0)
        if n:
            self.rfile.read(n)
        auth = self.headers.get("Authorization")
        scheme = auth.split()[0] if auth else "-"
        sid = 1 if self.headers.get("X-Transmission-Session-Id") else 0
        log.write("%s %s auth=%s sid=%d\n" % (self.command, self.path, scheme, sid))
        log.flush()
        ok = {"none": True, "basic": scheme == "Basic", "digest": scheme == "Digest", "both": scheme in ("Basic", "Digest"),
              "ntlm-only": scheme == "NTLM"}[mode]
        if not ok:
            self.send_response(401)
            if mode in ("basic", "both"):
                self.send_header("WWW-Authenticate", 'Basic realm="u9a"')
            if mode in ("digest", "both"):
                self.send_header("WWW-Authenticate", 'Digest realm="u9a", nonce="abcdef0123456789", qop="auth", algorithm=MD5')
            if mode == "ntlm-only":
                self.send_header("WWW-Authenticate", "NTLM")
            self.send_header("Content-Length", "0")
            self.end_headers()
            return
        if not sid:
            self.send_response(409)
            self.send_header("X-Transmission-Session-Id", "u9asession")
            body = b"409: Conflict"
        else:
            self.send_response(200)
            self.send_header("Content-Type", "application/json")
            body = b'{"arguments":{"torrents":[]},"result":"success"}'
        self.send_header("Content-Length", str(len(body)))
        self.end_headers()
        self.wfile.write(body)

    do_GET = do_POST = _handle


HTTPServer(("127.0.0.1", port), H).serve_forever()
