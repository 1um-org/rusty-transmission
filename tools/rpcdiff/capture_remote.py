#!/usr/bin/env python3
"""Capture the RPC requests the reference transmission-remote sends for its common options.

Runs inside the reference image with --network none: starts a daemon on 127.0.0.1:9091, a logging
proxy on 127.0.0.1:9092 and runs transmission-remote through the proxy, one invocation per entry of
COMMANDS. Every POST body that did not get a 409 is appended to requests/remote.jsonl as a raw step,
preceded by a settle op. Usage: capture_remote.py OUT.jsonl   (expects /cfg-template, /data, /content)
"""
import http.client
import http.server
import json
import os
import shutil
import subprocess
import sys
import threading
import time

OUT = sys.argv[1]
T = "/data/torrents/"
MAGNET = "magnet:?xt=urn:btih:0123456789abcdef0123456789abcdef01234567&dn=rd-magnet"

# (args...) ; the first occurrence order fixes torrent ids: multi=1 single=2 priv=3 web=4 uni=5 magnet=6 rust=7
COMMANDS = [
    ["-si"], ["-st"], ["-l"], ["-lg"],
    ["-a", T + "multi.torrent", "-w", "/dl"],
    ["--start-paused", "-a", T + "single.torrent", "-w", "/dl"],
    ["-a", T + "priv.torrent", "-w", "/dl"],
    ["-a", T + "web.torrent", "-w", "/dl2"],
    ["--start-paused", "-a", T + "uni.torrent", "-w", "/dl"],
    ["-a", MAGNET, "-w", "/dl2"],
    ["--no-start-paused", "-a", T + "rust-created.torrent", "-w", "/dl"],
    ["-a", T + "multi.torrent"],  # duplicate
    ["-a", T + "garbage.torrent"],
    ["-a", T + "nonexistent.torrent"],
    ["-l"], ["-j", "-l"],
    ["-t", "1", "-i"], ["-t", "1", "-if"], ["-t", "1", "-ip"], ["-t", "1", "-it"], ["-t", "1", "-ic"], ["-t", "1", "-pi"],
    ["-t", "1", "-f"], ["-t", "1", "-ids"], ["-t", "all", "-i"], ["-t", "1,2", "-i"], ["-t", "1-3", "-i"],
    ["-t", "active", "-l"], ["-t", "999", "-i"],
    ["-t", "1", "-d", "100"], ["-t", "1", "-D"], ["-t", "1", "-u", "50"], ["-t", "1", "-U"],
    ["-t", "1", "-pr", "10"], ["-t", "1", "-bwg", "g1"], ["-t", "1", "-nwg"], ["-lg"],
    ["-t", "1", "-Bh"], ["-t", "1", "-Bn"], ["-t", "1", "-Bl"],
    ["-t", "1", "-sr", "2"], ["-t", "1", "-srd"], ["-t", "1", "-SR"],
    ["-t", "1", "-isl", "10"], ["-t", "1", "-isld"], ["-t", "1", "-ISL"],
    ["-t", "1", "-hl"], ["-t", "1", "-HL"], ["-t", "1", "-L", "alpha,beta"], ["-t", "1", "-L", ""],
    ["-t", "1", "-td", "http://rd-t1.invalid/announce"], ["-t", "1", "-it"], ["-t", "1", "-tr", "3"],
    ["-t", "1", "-seq"], ["-t", "1", "-seq", "3"], ["-t", "1", "-SEQ"],
    ["-t", "1", "-g", "0,1"], ["-t", "1", "-G", "2"], ["-t", "1", "-g", "all"], ["-t", "1", "-G", "all"], ["-t", "1", "-g", "all"],
    ["-t", "1", "-ph", "0", "-pn", "1", "-pl", "2"], ["-t", "1", "-ph", "all"], ["-t", "1", "-pn", "all"],
    ["-t", "1", "-s"], ["-t", "1", "-S"], ["-t", "1", "-v"], ["-t", "1", "--reannounce"], ["-t", "1", "-s"],
    ["-t", "5", "-s"], ["-t", "5", "-S"],
    ["-t", "1", "--move", "/dl/moved"], ["-t", "1", "--find", "/dl"], ["-t", "1", "--rename", "a-renamed.txt", "--path", "multi/a.txt"],
    ["-t", "1", "--rename", "multi2"], ["-t", "2", "-F", "x"],
    ["-as"], ["-AS"], ["-asd", "100"], ["-asu", "50"], ["-asc"], ["-ASC"],
    ["--alt-speed-time-begin", "0900"], ["--alt-speed-time-end", "1700"], ["--alt-speed-days", "1-7"], ["--alt-speed-days", "mon,tue"],
    ["-c", "/dl/inc"], ["-C"], ["-d", "100"], ["-D"], ["-u", "50"], ["-U"], ["-e", "8"], ["-er"], ["-ep"], ["-et"],
    ["-gsr", "2"], ["-GSR"], ["-gisl", "10"], ["-GISL"], ["-p", "51414"], ["-pr", "100"], ["-x"], ["-X"], ["-Y"], ["-M"], ["-O"],
    ["--torrent-done-script", "/bin/true"], ["--no-torrent-done-script"],
    ["--torrent-done-seeding-script", "/bin/true"], ["--no-torrent-done-seeding-script"],
    ["--preferred-transports", "tcp,utp"], ["--utp"], ["--no-utp"], ["-w", "/dl2"], ["-w", "/dl"],
    ["-si"], ["-st"], ["-l"],
    ["--blocklist-update"], ["-pt"],
    ["-t", "6", "-r"], ["-t", "7", "-rad"], ["-t", "999", "-r"], ["-l"],
    ["--exit"],
]


class Proxy(http.server.BaseHTTPRequestHandler):
    log = []
    protocol_version = "HTTP/1.1"

    def do_POST(self):
        n = int(self.headers.get("Content-Length", 0))
        body = self.rfile.read(n)
        c = http.client.HTTPConnection("127.0.0.1", 9091, timeout=60)
        hd = {k: v for k, v in self.headers.items() if k.lower() in ("x-transmission-session-id", "content-type")}
        c.request("POST", self.path, body=body, headers=hd)
        r = c.getresponse()
        data = r.read()
        if r.status != 409:
            Proxy.log.append(body.decode("utf-8"))
        self.send_response(r.status)
        for k, v in r.getheaders():
            if k.lower() not in ("content-length", "transfer-encoding", "connection", "date", "server"):
                self.send_header(k, v)
        self.send_header("Content-Length", str(len(data)))
        self.end_headers()
        self.wfile.write(data)

    do_GET = do_POST

    def log_message(self, *a):
        pass


def main():
    shutil.copytree("/content", "/dl")
    daemon = subprocess.Popen(["/usr/local/bin/transmission-daemon", "-f", "-g", "/cfg"], stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL)
    srv = http.server.ThreadingHTTPServer(("127.0.0.1", 9092), Proxy)
    threading.Thread(target=srv.serve_forever, daemon=True).start()
    for _ in range(60):
        try:
            http.client.HTTPConnection("127.0.0.1", 9091, timeout=2).request("GET", "/transmission/rpc")
            break
        except OSError:
            time.sleep(0.5)
    else:
        sys.exit("daemon not ready")
    lines = []
    seq = 0
    silent = []
    for args in COMMANDS:
        before = len(Proxy.log)
        r = subprocess.run(["/usr/local/bin/transmission-remote", "127.0.0.1:9092"] + args, capture_output=True, text=True, timeout=60)
        new = Proxy.log[before:]
        sys.stderr.write("%-60s rc=%d requests=%d\n" % (" ".join(args)[:60], r.returncode, len(new)))
        if args != ["--exit"] and not new:
            silent.append(" ".join(args))
            continue
        lines.append({"op": "settle"})
        for body in new:
            seq += 1
            if "{{" in body:
                raise SystemExit("body contains the template marker: %s" % body[:80])
            lines.append({"id": "remote.%04d.%s" % (seq, "".join(c if c.isalnum() or c in "-_." else "_" for c in "_".join(args))[:50]),
                          "raw": body, "note": "transmission-remote " + " ".join(args)[:200]})
    lines.append({"op": "await_gone", "s": 40})
    if silent:
        sys.stderr.write("no request captured for: %s\n" % "; ".join(silent))
    with open(OUT, "w") as f:
        for l in lines:
            f.write(json.dumps(l, ensure_ascii=False) + "\n")
    try:
        daemon.terminate()
        daemon.wait(10)
    except Exception:
        daemon.kill()
    if silent:
        sys.exit(1)
    print("captured %d requests from %d invocations" % (seq, len(COMMANDS)))


main()
