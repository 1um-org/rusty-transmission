#!/usr/bin/env python3
"""P6 unit UT: single-container UDP tracker (BEP 15) probe for one transmission-daemon. Python 3 standard library only.

Runs INSIDE a container (reference image or the Rust dev image), no network other than loopback, no public hosts:
  1. writes /etc/hosts entries so that fake tracker names resolve to loopback (IPv4) and to a documentation address
     2001:db8::1 (IPv6, never routable: a dual-stack name like explodie.org whose AAAA record is unusable),
  2. starts fake UDP trackers on 127.0.0.1:6969 (live, behaviour chosen by --mode) and 127.0.0.2:6969 (nobody listens),
  3. starts the daemon (-f -g /tmp/ut-cfg), adds a generated 1-file torrent whose announce-list has one tier per tracker,
  4. polls RPC `trackerStats` for --seconds, then stops the torrent (RPC torrent-stop), waits, SIGTERMs the daemon,
  5. prints a JSON-ish report: tracker request log, trackerStats samples, the daemon's WRN/ERR lines.

Usage (see tools/swarm/ut_udp.sh, which starts the containers):
  ut_udp.py --daemon /usr/local/bin/transmission-daemon --mode normal --seconds 60 [--hosts dual,dead] [--out FILE]

Modes (--mode):
  normal          answer connect, announce, scrape immediately and correctly
  slow-connect:N  delay the connect reply N seconds
  slow-announce:N delay the announce reply N seconds
  drop-connect:K  swallow the first K connect requests (no reply), answer the rest
  other-port      send every reply from a second socket (other source port)
  trailing:N      append N garbage bytes to announce and scrape replies
  conn-trailing   append 4 bytes to the connect reply (16+4 bytes: upstream ignores it, is_response_message needs == 16)
  error           answer every announce with action=3 and a message
  late-connid:S   connection ids are valid S seconds only (announce after that gets action=3 "bad connection id")
"""
import argparse
import base64
import hashlib
import json
import os
import signal
import socket
import struct
import subprocess
import sys
import threading
import time
import urllib.request

T0 = time.time()
EVENTS = []
LOCK = threading.Lock()


def ev(msg):
    line = "%7.2f %s" % (time.time() - T0, msg)
    with LOCK:
        EVENTS.append(line)
    print(line, flush=True)


# ------------------------------------------------------------------------------------------------ fake tracker
class Tracker(threading.Thread):
    def __init__(self, addr, mode, name):
        super().__init__(daemon=True)
        self.name_, self.mode = name, mode
        self.sock = socket.socket(socket.AF_INET, socket.SOCK_DGRAM)
        self.sock.setsockopt(socket.SOL_SOCKET, socket.SO_REUSEADDR, 1)
        self.sock.bind(addr)
        self.other = socket.socket(socket.AF_INET, socket.SOCK_DGRAM)
        self.other.bind((addr[0], 0))
        self.connects = 0
        self.conn_ids = {}
        kind, _, arg = mode.partition(":")
        self.kind, self.arg = kind, float(arg) if arg else 0.0

    def send(self, data, to, delay=0.0):
        sock = self.other if self.kind == "other-port" else self.sock

        def go():
            if delay:
                time.sleep(delay)
            sock.sendto(data, to)
            ev("%s reply %d bytes action=%d to %s from port %d" % (self.name_, len(data), struct.unpack(">I", data[:4])[0], to,
                                                                 sock.getsockname()[1]))
        threading.Thread(target=go, daemon=True).start()

    def run(self):
        while True:
            data, frm = self.sock.recvfrom(4096)
            if len(data) < 16:
                ev("%s short packet %d bytes" % (self.name_, len(data)))
                continue
            cid, action, tid = struct.unpack(">QII", data[:16])
            if action == 0:
                self.connects += 1
                ev("%s CONNECT #%d from %s tid=%08x" % (self.name_, self.connects, frm, tid))
                if self.kind == "drop-connect" and self.connects <= int(self.arg):
                    continue
                new = int.from_bytes(os.urandom(8), "big")
                self.conn_ids[new] = time.time()
                rep = struct.pack(">IIQ", 0, tid, new)
                if self.kind == "conn-trailing":
                    rep += b"\0\0\0\0"
                self.send(rep, frm, self.arg if self.kind == "slow-connect" else 0.0)
            elif action in (1, 2):
                ok = cid in self.conn_ids
                if ok and self.kind == "late-connid" and time.time() - self.conn_ids[cid] > self.arg:
                    ok = False
                ev("%s %s from %s tid=%08x len=%d connid_ok=%s%s" % (
                    self.name_, "ANNOUNCE" if action == 1 else "SCRAPE", frm, tid, len(data), ok,
                    (" event=%d" % struct.unpack(">I", data[80:84])[0]) if action == 1 and len(data) >= 84 else ""))
                if not ok or self.kind == "error" and action == 1:
                    self.send(struct.pack(">II", 3, tid) + b"bad connection id" if not ok else struct.pack(">II", 3, tid) + b"go away", frm)
                    continue
                if action == 1:
                    rep = struct.pack(">IIIII", 1, tid, 1800, 0, 1)
                    if self.kind == "trailing":
                        rep += b"\0" * int(self.arg)
                    self.send(rep, frm, self.arg if self.kind == "slow-announce" else 0.0)
                else:
                    n = (len(data) - 16) // 20
                    rep = struct.pack(">II", 2, tid) + struct.pack(">III", 1, 0, 0) * n
                    if self.kind == "trailing":
                        rep += b"\0" * int(self.arg)
                    self.send(rep, frm)


# ------------------------------------------------------------------------------------------------ torrent
def bencode(v):
    if isinstance(v, int):
        return b"i%de" % v
    if isinstance(v, str):
        v = v.encode()
    if isinstance(v, bytes):
        return b"%d:%s" % (len(v), v)
    if isinstance(v, list):
        return b"l" + b"".join(bencode(x) for x in v) + b"e"
    return b"d" + b"".join(bencode(k) + bencode(x) for k, x in sorted(v.items())) + b"e"


def make_torrent(urls):
    data = os.urandom(32768)
    info = {"name": "ut.bin", "length": len(data), "piece length": 16384,
            "pieces": hashlib.sha1(data[:16384]).digest() + hashlib.sha1(data[16384:]).digest()}
    meta = {"announce": urls[0], "announce-list": [[u] for u in urls], "info": info}
    return bencode(meta)


# ------------------------------------------------------------------------------------------------ rpc
class Rpc:
    def __init__(self, url="http://127.0.0.1:9091/transmission/rpc"):
        self.url, self.sid = url, ""

    def call(self, method, args=None):
        body = json.dumps({"method": method, "arguments": args or {}}).encode()
        for _ in range(2):
            req = urllib.request.Request(self.url, body, {"X-Transmission-Session-Id": self.sid})
            try:
                return json.load(urllib.request.urlopen(req, timeout=10))
            except urllib.error.HTTPError as e:
                if e.code == 409:
                    self.sid = e.headers["X-Transmission-Session-Id"]
                    continue
                raise


MODE_KINDS = {"normal", "slow-connect", "slow-announce", "drop-connect", "other-port", "trailing", "conn-trailing", "error",
              "late-connid"}
DEAD_TRACKER = None  # HK12-B5: kept referenced for the life of the run, so the port stays bound (silent peer)


def start_dead_tracker(addr):
    global DEAD_TRACKER
    DEAD_TRACKER = socket.socket(socket.AF_INET, socket.SOCK_DGRAM)
    DEAD_TRACKER.bind(addr)
    return DEAD_TRACKER


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("--daemon", required=True)
    ap.add_argument("--mode", default="normal")
    ap.add_argument("--seconds", type=int, default=60)
    ap.add_argument("--after-stop", type=int, default=20)
    ap.add_argument("--hosts", default="dual,dead", help="comma list of: dual (A+AAAA live), v4 (A only, live), dead (A, silent), "
                    "dead6 (A silent + AAAA)")
    ap.add_argument("--log-level", default="debug")
    ap.add_argument("--out", default="")
    ap.add_argument("--phase", type=float, default=5.0, help="HK-27: start the daemon when time mod 10 s == PHASE (the first scrape "
                    "is aligned to the next whole 10 s, upstream announcer.cc:547-555, so results depend on the launch phase); "
                    "negative = start at once")
    a = ap.parse_args()
    if a.mode.partition(":")[0] not in MODE_KINDS:  # HK12-B4: a typo must not run the normal path
        ap.error("unknown --mode %r (kinds: %s)" % (a.mode, ", ".join(sorted(MODE_KINDS))))

    names = {"dual": "dual.test", "v4": "v4only.test", "dead": "dead.test", "dead6": "dead6.test"}
    hosts = [h for h in a.hosts.split(",") if h]
    with open("/etc/hosts", "a") as f:
        f.write("127.0.0.1 dual.test v4only.test\n2001:db8::1 dual.test\n127.0.0.2 dead.test dead6.test\n2001:db8::2 dead6.test\n")
    live = Tracker(("127.0.0.1", 6969), a.mode, "live")
    live.start()
    start_dead_tracker(("127.0.0.2", 6969))  # bound but never read: replies nothing

    cfg = "/tmp/ut-cfg"
    os.makedirs(cfg + "/", exist_ok=True)
    os.makedirs("/tmp/ut-dl", exist_ok=True)
    settings = json.load(open("/swarm/settings.json"))
    settings.update({"download-dir": "/tmp/ut-dl", "utp-enabled": False, "peer-port": 51413, "rpc-bind-address": "127.0.0.1",
                     "dht-enabled": False, "lpd-enabled": False, "pex-enabled": False})
    json.dump(settings, open(cfg + "/settings.json", "w"))

    # The daemon decides whether it may send UDP by connect()ing a UDP socket to a public address (ip-cache.cc); without a
    # route the IPv4 source address is unknown. Loopback destinations are exempt (tr-udp.cc sendto), the unroutable IPv6
    # address 2001:db8::1 is not: IPv6 datagrams are silently dropped, exactly as in a Docker container without IPv6.
    if a.phase >= 0:
        time.sleep((a.phase - time.time()) % 10.0)
        ev("daemon launch aligned to phase %.1f s of the 10 s cycle (now %.2f)" % (a.phase, time.time() % 10.0))
    log = open("/tmp/ut-daemon.log", "w")
    proc = subprocess.Popen([a.daemon, "-f", "-g", cfg, "--log-level", a.log_level], stdout=log, stderr=subprocess.STDOUT)
    rpc = Rpc()
    for _ in range(60):
        try:
            rpc.call("session-get")
            break
        except Exception:
            time.sleep(0.5)
    ev("daemon up pid=%d mode=%s hosts=%s" % (proc.pid, a.mode, hosts))
    urls = ["udp://%s:6969/announce" % names[h] for h in hosts]
    r = rpc.call("torrent-add", {"metainfo": base64.b64encode(make_torrent(urls)).decode(), "download-dir": "/tmp/ut-dl"})
    ev("torrent-add: %s" % list(r.get("arguments", {}).keys()))
    tid = (r["arguments"].get("torrent-added") or r["arguments"].get("torrent-duplicate"))["id"]

    # HK-27: the first poll must not race the initial verify (status 1/2 -> 4 within a few ms, annState 0 -> 2): wait until
    # the torrent has left the check states (at most 10 s), so the first poll row is the same on every run.
    for _ in range(100):
        st = rpc.call("torrent-get", {"ids": [tid], "fields": ["status"]})["arguments"]["torrents"][0]["status"]
        if st not in (1, 2):
            break
        time.sleep(0.1)
    else:
        ev("WARNING verify wait timed out after 10 s (status still %d), first poll may race the verify" % st)

    def sample(tag):
        r = rpc.call("torrent-get", {"ids": [tid], "fields": ["trackerStats", "status"]})
        t = r["arguments"]["torrents"][0]
        for ts in t["trackerStats"]:
            ev("%s status=%d %s annOK=%s annResult=%r annState=%d nextAnn=%s scrapeOK=%s scrapeResult=%r seeders=%d" % (
                tag, t["status"], ts["host"], ts["lastAnnounceSucceeded"], ts["lastAnnounceResult"], ts["announceState"],
                ts["nextAnnounceTime"] and ts["nextAnnounceTime"] - int(time.time()), ts["lastScrapeSucceeded"],
                ts["lastScrapeResult"], ts["seederCount"]))

    t_end = time.time() + a.seconds
    nxt = 0
    while time.time() < t_end:
        if time.time() >= nxt:
            sample("poll")
            nxt = time.time() + 10
        time.sleep(0.5)
    sample("before-stop")
    ev("RPC torrent-stop")
    rpc.call("torrent-stop", {"ids": [tid]})
    time.sleep(a.after_stop)
    sample("after-stop")
    proc.send_signal(signal.SIGTERM)
    try:
        proc.wait(20)
    except subprocess.TimeoutExpired:
        proc.kill()
    ev("daemon exited rc=%s" % proc.returncode)
    print("---- daemon log (WRN/ERR and tracker lines)")
    for line in open("/tmp/ut-daemon.log"):
        if any(k in line for k in (" WRN ", " ERR ", "Announce error", "connection", "DNS", "dual.test", "dead", "v4only", "sent req")):
            print(line.rstrip()[:260])
    if a.out:
        json.dump({"events": EVENTS}, open(a.out, "w"))


if __name__ == "__main__":
    main()
