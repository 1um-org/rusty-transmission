#!/usr/bin/env python3
"""Small private BitTorrent tracker for the Phase 4 test swarm. Python 3 standard library only.

HTTP (BEP 3, BEP 23) on TCP and UDP (BEP 15) on UDP, same port (default 6969), in-memory.
Every announce and scrape is logged to stdout (one line each, flushed), so `docker logs` is the audit trail.

HTTP endpoints
  /announce              compact peers when the client sends compact=1 (or nothing), dictionary peers when compact=0
  /announce-noncompact   always dictionary peers (BEP 3 form), whatever the client asked for
  /scrape                BEP 48 style scrape, one `info_hash` parameter per torrent (none = every torrent)
  /stats                 JSON: configuration, counters, every swarm with its peers and event counters
  /stats?log=1           ... plus the full announce log
  /admin/set?k=v&...     change the configuration at run time: interval, min_interval, fail (failure reason
                         returned to every announce, empty clears it), delay (seconds, delays the answer),
                         noncompact (0/1), expire (seconds after which a silent peer is dropped),
                         allow (U7: `req:ip,ip;req:ip` restricts which peers each requester IP is handed)
UDP: connect, announce, scrape, error (BEP 15).

Environment: TRACKER_PORT (6969), TRACKER_INTERVAL (20 s), TRACKER_MIN_INTERVAL (10 s), TRACKER_NONCOMPACT (0).
"""
import json
import os
import random
import socket
import socketserver
import struct
import sys
import threading
import time
import urllib.parse
from http.server import BaseHTTPRequestHandler, ThreadingHTTPServer

PORT = int(os.environ.get("TRACKER_PORT", "6969"))
CONFIG = {
    "interval": int(os.environ.get("TRACKER_INTERVAL", "20")),
    "min_interval": int(os.environ.get("TRACKER_MIN_INTERVAL", "10")),
    "noncompact": int(os.environ.get("TRACKER_NONCOMPACT", "0")),
    "fail": "",
    "delay": 0.0,
    "expire": 0,  # 0 = 3 * interval
    "allow": "",  # U7: "<requester>:<ip>,<ip>;<requester>:<ip>" = those requesters are only handed the listed peers (PEX test)
}
ALLOW = {}  # parsed CONFIG["allow"]: requester ip -> set of peer ips it may be handed
LOCK = threading.Lock()
SWARMS = {}  # info_hash (bytes) -> {"peers": {peer_id: dict}, "completed": int, "events": {...}, "announces": int}
COUNTERS = {"http_announce": 0, "http_scrape": 0, "udp_connect": 0, "udp_announce": 0, "udp_scrape": 0, "errors": 0}
ANNOUNCE_LOG = []
UDP_CONNIDS = {}  # connection id -> time issued
START = time.time()


def log(msg):
    sys.stdout.write("%s %s\n" % (time.strftime("%H:%M:%S", time.gmtime()) + ".%03d" % (int(time.time() * 1000) % 1000), msg))
    sys.stdout.flush()


# ---------------------------------------------------------------------------------------- bencode
def bencode(v):
    if isinstance(v, bool):
        v = int(v)
    if isinstance(v, int):
        return b"i%de" % v
    if isinstance(v, str):
        v = v.encode()
    if isinstance(v, bytes):
        return b"%d:%s" % (len(v), v)
    if isinstance(v, list):
        return b"l" + b"".join(bencode(x) for x in v) + b"e"
    if isinstance(v, dict):
        items = sorted(((k if isinstance(k, bytes) else k.encode()), val) for k, val in v.items())
        return b"d" + b"".join(bencode(k) + bencode(val) for k, val in items) + b"e"
    raise TypeError(type(v))


# ---------------------------------------------------------------------------------------- swarm state
def expire_seconds():
    return CONFIG["expire"] or 3 * CONFIG["interval"]


def swarm_of(ih):
    return SWARMS.setdefault(ih, {"peers": {}, "completed": 0, "announces": 0, "events": {}})


def prune(sw):
    now = time.time()
    for pid in [p for p, d in sw["peers"].items() if now - d["seen"] > expire_seconds()]:
        del sw["peers"][pid]


def counts(sw):
    seeders = sum(1 for d in sw["peers"].values() if d["left"] == 0)
    return seeders, len(sw["peers"]) - seeders


def do_announce(proto, ih, peer_id, ip, port, uploaded, downloaded, left, event, numwant, compact_wanted):
    """Common announce logic. Returns (interval, seeders, leechers, [(ip, port, peer_id)])."""
    with LOCK:
        sw = swarm_of(ih)
        sw["announces"] += 1
        ev = event or "none"
        sw["events"][ev] = sw["events"].get(ev, 0) + 1
        if event == "stopped":
            sw["peers"].pop(peer_id, None)
        else:
            sw["peers"][peer_id] = {"ip": ip, "port": port, "left": left, "uploaded": uploaded, "downloaded": downloaded,
                                    "event": ev, "seen": time.time(), "proto": proto}
            if event == "completed":
                sw["completed"] += 1
        prune(sw)
        seeders, leechers = counts(sw)
        if numwant < 0 or numwant > 200:
            numwant = 50
        others = [(d["ip"], d["port"], p) for p, d in sw["peers"].items() if p != peer_id]
        if ip in ALLOW:
            others = [o for o in others if o[0] in ALLOW[ip]]
        random.shuffle(others)
        others = others[:numwant]
        entry = {"t": round(time.time() - START, 3), "proto": proto, "ih": ih.hex(), "peer": "%s:%d" % (ip, port),
                 "peer_id": peer_id.hex(), "event": ev, "left": left, "uploaded": uploaded, "downloaded": downloaded,
                 "numwant": numwant, "returned": len(others), "compact": compact_wanted}
        ANNOUNCE_LOG.append(entry)
    log("ANNOUNCE proto=%s ih=%s peer=%s:%d id=%s event=%s left=%d up=%d down=%d numwant=%d compact=%s -> peers=%d seeders=%d leechers=%d"
        % (proto, ih.hex()[:12], ip, port, peer_id[:8].decode("latin-1").replace("\n", "?"), ev, left, uploaded,
           downloaded, numwant, compact_wanted, len(others), seeders, leechers))
    return CONFIG["interval"], seeders, leechers, others


def do_scrape(proto, ihs):
    with LOCK:
        if not ihs:
            ihs = list(SWARMS)
        out = []
        for ih in ihs:
            sw = SWARMS.get(ih)
            if sw is None:
                out.append((ih, 0, 0, 0))
                continue
            prune(sw)
            s, l = counts(sw)
            out.append((ih, s, sw["completed"], l))
    log("SCRAPE proto=%s torrents=%d %s" % (proto, len(ihs), " ".join("%s:s%d/c%d/l%d" % (h.hex()[:12], s, c, l) for h, s, c, l in out)))
    return out


def stats(with_log=False):
    with LOCK:
        sw_out = {}
        for ih, sw in SWARMS.items():
            s, l = counts(sw)
            sw_out[ih.hex()] = {"seeders": s, "leechers": l, "completed": sw["completed"], "announces": sw["announces"],
                                "events": dict(sw["events"]),
                                "peers": [{"peer_id": p.hex(), "ip": d["ip"], "port": d["port"], "left": d["left"],
                                           "uploaded": d["uploaded"], "downloaded": d["downloaded"], "event": d["event"],
                                           "proto": d["proto"], "age": round(time.time() - d["seen"], 1)}
                                          for p, d in sw["peers"].items()]}
        out = {"uptime": round(time.time() - START, 1), "config": dict(CONFIG), "counters": dict(COUNTERS), "swarms": sw_out}
        if with_log:
            out["log"] = list(ANNOUNCE_LOG)
        return out


# ---------------------------------------------------------------------------------------- HTTP
def compact_peers(peers):
    out = b""
    for ip, port, _ in peers:
        try:
            out += socket.inet_aton(ip) + struct.pack(">H", port)
        except OSError:
            pass  # IPv6 peers are not served in this tracker
    return out


class Handler(BaseHTTPRequestHandler):
    protocol_version = "HTTP/1.0"
    server_version = "swarm-tracker/1"

    def log_message(self, fmt, *args):
        pass  # announces are logged by do_announce, everything else is not interesting

    def reply(self, body, ctype="text/plain", code=200):
        self.send_response(code)
        self.send_header("Content-Type", ctype)
        self.send_header("Content-Length", str(len(body)))
        self.end_headers()
        self.wfile.write(body)

    def fail(self, reason):
        with LOCK:
            COUNTERS["errors"] += 1
        log("FAILURE-REPLY %s" % reason)
        self.reply(bencode({"failure reason": reason}))

    def do_GET(self):
        path, _, query = self.path.partition("?")
        params = {}
        for pair in query.split("&"):
            if not pair:
                continue
            k, _, v = pair.partition("=")
            params.setdefault(urllib.parse.unquote(k), []).append(urllib.parse.unquote_to_bytes(v))
        if path in ("/announce", "/announce-noncompact"):
            return self.announce(path, params)
        if path == "/scrape":
            with LOCK:
                COUNTERS["http_scrape"] += 1
            res = do_scrape("http", [h for h in params.get("info_hash", []) if len(h) == 20])
            files = {h: {"complete": s, "downloaded": c, "incomplete": l} for h, s, c, l in res}
            return self.reply(bencode({"files": files}))
        if path == "/stats":
            return self.reply(json.dumps(stats("log" in params), indent=1).encode(), "application/json")
        if path == "/admin/set":
            for k, vs in params.items():
                v = vs[0].decode()
                if k in ("interval", "min_interval", "noncompact", "expire"):
                    CONFIG[k] = int(v)
                elif k == "delay":
                    CONFIG[k] = float(v)
                elif k == "fail":
                    CONFIG[k] = v
                elif k == "allow":
                    CONFIG[k] = v
                    new = {}  # HK12-B3: build locally, swap under LOCK (announces read ALLOW under LOCK)
                    for part in filter(None, v.split(";")):
                        req, _, ips = part.partition(":")
                        new[req] = set(filter(None, ips.split(",")))
                    with LOCK:
                        ALLOW.clear()
                        ALLOW.update(new)
            log("ADMIN config %s" % json.dumps(CONFIG))
            return self.reply(json.dumps(CONFIG).encode(), "application/json")
        self.reply(b"not found\n", code=404)

    def announce(self, path, params):
        with LOCK:
            COUNTERS["http_announce"] += 1
        if CONFIG["delay"]:
            time.sleep(CONFIG["delay"])
        if CONFIG["fail"]:
            return self.fail(CONFIG["fail"])

        def one(name, default=None):
            v = params.get(name)
            return v[0] if v else default

        ih, pid = one("info_hash"), one("peer_id")
        if ih is None or len(ih) != 20:
            return self.fail("missing or malformed info_hash")
        if pid is None or len(pid) != 20:
            return self.fail("missing or malformed peer_id")
        try:
            port = int(one("port", b"0"))
            uploaded = int(one("uploaded", b"0"))
            downloaded = int(one("downloaded", b"0"))
            left = int(one("left", b"0"))
            numwant = int(one("numwant", b"50"))
        except ValueError:
            return self.fail("malformed numeric parameter")
        event = one("event", b"").decode("latin-1")
        ip = self.client_address[0]
        compact = one("compact", b"1") != b"0" and path == "/announce" and not CONFIG["noncompact"]
        interval, seeders, leechers, peers = do_announce("http", ih, pid, ip, port, uploaded, downloaded, left, event,
                                                         numwant, compact)
        resp = {"interval": interval, "min interval": CONFIG["min_interval"], "complete": seeders, "incomplete": leechers}
        if compact:
            resp["peers"] = compact_peers(peers)
        else:
            resp["peers"] = [{"peer id": p, "ip": i, "port": prt} for i, prt, p in peers]
        self.reply(bencode(resp))


# ---------------------------------------------------------------------------------------- UDP (BEP 15)
class UdpHandler(socketserver.BaseRequestHandler):
    def error(self, tid, msg):
        with LOCK:
            COUNTERS["errors"] += 1
        log("UDP-ERROR-REPLY %s" % msg)
        self.sock.sendto(struct.pack(">II", 3, tid) + msg.encode(), self.client_address)

    def handle(self):
        data, self.sock = self.request
        ip, port = self.client_address[0], self.client_address[1]
        if len(data) < 16:
            log("UDP-SHORT from=%s:%d len=%d" % (ip, port, len(data)))
            return
        cid, action, tid = struct.unpack(">QII", data[:16])
        if CONFIG["delay"]:
            time.sleep(CONFIG["delay"])
        if action == 0:
            if cid != 0x41727101980:
                return self.error(tid, "bad protocol id")
            with LOCK:
                COUNTERS["udp_connect"] += 1
                new = random.getrandbits(64)
                UDP_CONNIDS[new] = time.time()
                for k in [k for k, t in UDP_CONNIDS.items() if time.time() - t > 120]:
                    del UDP_CONNIDS[k]
            log("UDP-CONNECT from=%s:%d" % (ip, port))
            return self.sock.sendto(struct.pack(">IIQ", 0, tid, new), self.client_address)
        with LOCK:
            valid = cid in UDP_CONNIDS and time.time() - UDP_CONNIDS[cid] <= 120
        if not valid:
            return self.error(tid, "invalid connection id")
        if CONFIG["fail"]:
            return self.error(tid, CONFIG["fail"])
        if action == 1:
            if len(data) < 98:
                return self.error(tid, "short announce")
            ih = data[16:36]
            pid = data[36:56]
            downloaded, left, uploaded, event, ipv4, key, numwant, aport = struct.unpack(">QQQIIIiH", data[56:98])
            ev = {0: "", 1: "completed", 2: "started", 3: "stopped"}.get(event, "")
            if ipv4:
                ip = socket.inet_ntoa(struct.pack(">I", ipv4))
            with LOCK:
                COUNTERS["udp_announce"] += 1
            interval, seeders, leechers, peers = do_announce("udp", ih, pid, ip, aport, uploaded, downloaded, left, ev,
                                                             numwant, True)
            body = struct.pack(">IIIII", 1, tid, interval, leechers, seeders) + compact_peers(peers)
            return self.sock.sendto(body, self.client_address)
        if action == 2:
            ihs = [data[i:i + 20] for i in range(16, len(data) - 19, 20)]
            with LOCK:
                COUNTERS["udp_scrape"] += 1
            body = struct.pack(">II", 2, tid)
            for _, s, c, l in do_scrape("udp", ihs):
                body += struct.pack(">III", s, c, l)
            return self.sock.sendto(body, self.client_address)
        self.error(tid, "unknown action")


class ThreadingUDP(socketserver.ThreadingMixIn, socketserver.UDPServer):
    daemon_threads = True
    allow_reuse_address = True


class TrackerHTTPServer(ThreadingHTTPServer):
    # BUG-68: socketserver's default listen backlog is 5. A session_close makes every daemon send its stop announces at once
    # (4 daemons x ~28 torrents); the overflowing SYNs are dropped and retried after 1, 3 and 7 s, so one daemon looked 8 s slow to exit.
    request_queue_size = 256
    daemon_threads = True


def main():
    import signal
    signal.signal(signal.SIGTERM, lambda *a: os._exit(0))
    udp = ThreadingUDP(("0.0.0.0", PORT), UdpHandler)
    threading.Thread(target=udp.serve_forever, daemon=True).start()
    httpd = TrackerHTTPServer(("0.0.0.0", PORT), Handler)
    log("tracker listening on tcp+udp %d config=%s" % (PORT, json.dumps(CONFIG)))
    try:
        httpd.serve_forever()
    except KeyboardInterrupt:
        pass


if __name__ == "__main__":
    main()
