#!/usr/bin/env python3
"""Mini mainline DHT (BEP 5) for the Phase 4 swarm (U7): NODES virtual DHT nodes in one process, one UDP socket each
(ports BASE+1 .. BASE+NODES), answering KRPC ping, find_node, get_peers and announce_peer, plus a JSON stats page on
TCP BASE. Python 3 standard library only.

Why it exists: libtransmission only announces to or searches the DHT once its routing table holds at least 4 good and
more than 8 good+dubious nodes (upstream tr-dht.cc swarm_status() / on_announce_timer(): `Broken` below that, and it
does not announce while Broken). The swarm has four daemons, so a DHT made of daemons alone can never become usable. The
lab supplies the missing nodes: it is the bootstrap list (`dht.bootstrap` in each daemon's config directory) and the
place where announced peers are stored. The daemons are real DHT nodes too: the lab hands out the daemons it has seen
in its find_node / get_peers answers, so the daemons also query each other.

  GET /stats   JSON: nodes, daemons seen (id, ip, port), query counters, stored peers per info-hash, last events
Environment: DHT_BASE (7000), DHT_NODES (12).
"""
import hashlib
import json
import os
import select
import socket
import struct
import sys
import threading
import time
from http.server import BaseHTTPRequestHandler, ThreadingHTTPServer

BASE = int(os.environ.get("DHT_BASE", "7000"))
NODES = int(os.environ.get("DHT_NODES", "12"))
SECRET = os.urandom(8)
LOCK = threading.Lock()
STORE = {}      # info_hash -> {(ip, port): time}
DAEMONS = {}    # (ip, port) -> node id of real DHT nodes that queried us
COUNT = {"ping": 0, "find_node": 0, "get_peers": 0, "get_peers_with_values": 0, "announce_peer": 0, "announce_bad_token": 0,
         "unknown": 0, "parse_error": 0, "handler_error": 0}
EVENTS = []


def log(msg):
    sys.stdout.write("%s %s\n" % (time.strftime("%H:%M:%S", time.gmtime()), msg))
    sys.stdout.flush()
    with LOCK:
        EVENTS.append("%s %s" % (time.strftime("%H:%M:%S", time.gmtime()), msg))
        del EVENTS[:-200]


def bdecode(b, i=0):
    c = b[i:i + 1]
    if c == b"i":
        j = b.index(b"e", i)
        return int(b[i + 1:j]), j + 1
    if c == b"l":
        i += 1
        out = []
        while b[i:i + 1] != b"e":
            v, i = bdecode(b, i)
            out.append(v)
        return out, i + 1
    if c == b"d":
        i += 1
        out = {}
        while b[i:i + 1] != b"e":
            k, i = bdecode(b, i)
            out[k], i = bdecode(b, i)
        return out, i + 1
    j = b.index(b":", i)
    n = int(b[i:j])
    if n < 0 or j + 1 + n > len(b):  # HK12-B2: a negative length moved the cursor back (hang)
        raise ValueError("bad string length")
    return b[j + 1:j + 1 + n], j + 1 + n


def bencode(v):
    if isinstance(v, int):
        return b"i%de" % v
    if isinstance(v, str):
        v = v.encode()
    if isinstance(v, bytes):
        return b"%d:%s" % (len(v), v)
    if isinstance(v, list):
        return b"l" + b"".join(bencode(x) for x in v) + b"e"
    if isinstance(v, dict):
        return b"d" + b"".join(bencode(k) + bencode(x) for k, x in sorted(
            (k if isinstance(k, bytes) else k.encode(), x) for k, x in v.items())) + b"e"
    raise TypeError(type(v))


def xor(a, b):
    return int.from_bytes(a, "big") ^ int.from_bytes(b, "big")


class Lab:
    def __init__(self):
        self.nodes = []   # (id, port, socket)
        for i in range(NODES):
            s = socket.socket(socket.AF_INET, socket.SOCK_DGRAM)
            s.bind(("0.0.0.0", BASE + 1 + i))
            self.nodes.append((hashlib.sha1(b"swarm-dhtlab-%d" % i).digest(), BASE + 1 + i, s))
        self.self_ip = None

    def own_addr(self):
        if self.self_ip is None:
            self.self_ip = socket.gethostbyname(socket.gethostname())
        return self.self_ip

    def compact_nodes(self, target, exclude):
        cands = [(nid, self.own_addr(), port) for nid, port, _ in self.nodes]
        with LOCK:
            cands += [(nid, ip, port) for (ip, port), nid in DAEMONS.items() if (ip, port) != exclude]
        cands.sort(key=lambda c: xor(c[0], target))
        out = b""
        for nid, ip, port in cands[:8]:
            out += nid + socket.inet_aton(ip) + struct.pack(">H", port)
        return out

    def token(self, ip):
        return hashlib.sha1(SECRET + ip.encode()).digest()[:8]

    def handle(self, data, addr, node_id, sock):
        try:
            msg, _ = bdecode(data)
            t, y = msg[b"t"], msg[b"y"]
        except Exception:  # noqa: BLE001
            with LOCK:
                COUNT["parse_error"] += 1
            return
        if y != b"q":
            return
        q, a = msg.get(b"q", b""), msg.get(b"a", {})
        if not isinstance(a, dict):  # HK12-B1
            with LOCK:
                COUNT["parse_error"] += 1
            return
        their_id = a.get(b"id", b"")
        if len(their_id) == 20:
            with LOCK:
                new = (addr[0], addr[1]) not in DAEMONS
                DAEMONS[(addr[0], addr[1])] = their_id
            if new:
                log("new DHT node seen: %s:%d id=%s" % (addr[0], addr[1], their_id.hex()[:8]))
        r = {"id": node_id}
        if q == b"ping":
            with LOCK:
                COUNT["ping"] += 1
        elif q == b"find_node":
            with LOCK:
                COUNT["find_node"] += 1
            r["nodes"] = self.compact_nodes(a.get(b"target", node_id), (addr[0], addr[1]))
        elif q == b"get_peers":
            ih = a.get(b"info_hash", b"")
            r["token"] = self.token(addr[0])
            with LOCK:
                COUNT["get_peers"] += 1
                vals = [socket.inet_aton(ip) + struct.pack(">H", port) for (ip, port) in STORE.get(ih, {}) if (ip, port) != (addr[0], addr[1])]
                if vals:
                    COUNT["get_peers_with_values"] += 1
            if vals:
                r["values"] = vals[:50]
                log("get_peers %s from %s:%d -> %d value(s)" % (ih.hex()[:12], addr[0], addr[1], len(vals)))
            else:
                r["nodes"] = self.compact_nodes(ih, (addr[0], addr[1]))
        elif q == b"announce_peer":
            ih = a.get(b"info_hash", b"")
            if a.get(b"token") != self.token(addr[0]):
                with LOCK:
                    COUNT["announce_bad_token"] += 1
                err = bencode({"t": t, "y": "e", "e": [203, "bad token"]})
                sock.sendto(err, addr)
                return
            port = addr[1] if a.get(b"implied_port") == 1 else a.get(b"port", addr[1])
            if not isinstance(port, int) or not 1 <= port <= 65535:  # HK12-B1
                with LOCK:
                    COUNT["parse_error"] += 1
                return
            with LOCK:
                COUNT["announce_peer"] += 1
                STORE.setdefault(ih, {})[(addr[0], port)] = time.time()
            log("announce_peer %s from %s:%d port=%d" % (ih.hex()[:12], addr[0], addr[1], port))
        else:
            with LOCK:
                COUNT["unknown"] += 1
            sock.sendto(bencode({"t": t, "y": "e", "e": [204, "method unknown"]}), addr)
            return
        sock.sendto(bencode({"t": t, "y": "r", "r": r}), addr)

    def run(self):
        socks = {s: nid for nid, _, s in self.nodes}
        while True:
            ready, _, _ = select.select(list(socks), [], [], 1.0)
            for s in ready:
                try:
                    data, addr = s.recvfrom(4096)
                except OSError:
                    continue
                try:
                    self.handle(data, addr, socks[s], s)
                except Exception:  # noqa: BLE001  HK12-B1: one bad packet must not kill the lab thread
                    with LOCK:
                        COUNT["handler_error"] += 1


class Stats(BaseHTTPRequestHandler):
    def log_message(self, *a):
        pass

    def do_GET(self):
        with LOCK:
            body = json.dumps({"nodes": NODES, "ports": [BASE + 1, BASE + NODES], "counters": dict(COUNT),
                               "daemons": {"%s:%d" % k: v.hex() for k, v in DAEMONS.items()},
                               "stored": {ih.hex(): ["%s:%d" % p for p in v] for ih, v in STORE.items()},
                               "events": list(EVENTS)}, indent=1).encode()
        self.send_response(200)
        self.send_header("Content-Type", "application/json")
        self.send_header("Content-Length", str(len(body)))
        self.end_headers()
        self.wfile.write(body)


def main():
    import signal
    signal.signal(signal.SIGTERM, lambda *a: os._exit(0))
    lab = Lab()
    httpd = ThreadingHTTPServer(("0.0.0.0", BASE), Stats)
    threading.Thread(target=httpd.serve_forever, daemon=True).start()
    log("dhtlab: %d virtual nodes on udp %d-%d, stats on tcp %d" % (NODES, BASE + 1, BASE + NODES, BASE))
    lab.run()


if __name__ == "__main__":
    main()
