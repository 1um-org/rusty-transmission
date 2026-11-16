#!/usr/bin/env python3
"""Canned RPC server for the transmission-remote output differential test (Phase 4 U9a, fmt rows of remote.cc).
Usage: remote_stub.py PORT PROFILE LOGFILE      (PROFILE: typical | edge | random)
Every POST body is appended to LOGFILE (one JSON request per line, as received). Answers are fixed by PROFILE so
the C++ and the Rust transmission-remote print from identical data."""
import base64
import json
import random
import sys
from http.server import BaseHTTPRequestHandler, HTTPServer

port, profile, logfile = int(sys.argv[1]), sys.argv[2], sys.argv[3]
log = open(logfile, "w")
rnd = random.Random({"typical": 1, "edge": 2, "random": 3}[profile])

NOW = 1700000000


def sizes_for(i):
    if profile == "typical":
        return [4700000000, 1500, 123456789, 0, 999, 1000, 1023, 1024, 1048576, 52428800][i % 10]
    if profile == "edge":
        return [0, 1, 999, 1000, 1023, 1024, 1025, 999949, 999950, 1000000, 1048575, 2 ** 40, 2 ** 53, 2 ** 62, 5 * 10 ** 12,
                10 ** 15 - 1, 10 ** 15, 2 ** 63 - 1][i % 18]
    return rnd.choice([rnd.getrandbits(rnd.randint(1, 63)) for _ in range(5)])


def ratio_for(i):
    if profile == "typical":
        return [0.0, 0.5, 1.0, 1.5, 2.25, 12.34, 0.0123][i % 7]
    if profile == "edge":
        return [-1, -2, 0, 0.001, 0.005, 0.0099, 0.01, 4.995, 4.9999, 5, 5.04, 5.05, 99.94, 99.95, 99.999, 100, 100.5, 1234.567, 1e6, 1e15][i % 20]
    return rnd.choice([-1, -2, rnd.uniform(0, 10), rnd.uniform(0, 1000), 10 ** rnd.uniform(-4, 9)])


def eta_for(i):
    if profile == "typical":
        return [-1, -2, 0, 45, 3600, 90000, 86400 * 40][i % 7]
    if profile == "edge":
        return [-1, -2, 0, 1, 59, 60, 61, 3599, 3600, 3601, 86399, 86400, 86401, 86400 * 365, 86400 * 365 * 100, 2 ** 31 - 1][i % 16]
    return rnd.choice([-1, -2, rnd.randint(0, 10 ** 9)])


def speed_for(i):
    if profile == "typical":
        return [0, 1234, 56789, 1500000, 25000000][i % 5]
    if profile == "edge":
        return [0, 1, 999, 1000, 1023, 1024, 99994, 99995, 999949, 999950, 10 ** 9, 10 ** 12, 2 ** 40][i % 13]
    return rnd.choice([0, rnd.getrandbits(rnd.randint(1, 40))])


def pct_for(i):
    if profile == "typical":
        return [0, 0.12345, 0.5, 0.999, 1][i % 5]
    if profile == "edge":
        return [0, 1e-9, 0.0001, 0.00999, 0.01, 0.099999, 0.9, 0.99, 0.9999, 0.99999, 0.999999, 1][i % 12]
    return rnd.random() if rnd.random() < 0.8 else rnd.choice([0, 1])


def date_for(i):
    if profile == "random":
        return rnd.choice([0, rnd.randint(1, 2 * 10 ** 9)])
    return [0, NOW, NOW - 86400 * 400, 1, 2 ** 31 - 1, 951782400][i % 6]


NAMES = ["Ubuntu 22.04 desktop amd64.iso", "a", "café € 日本語.mkv", "x" * 120, "name with 'quotes' and \"dq\"", "tab\there",
         "percent%20sign {braces} {0}", "emoji \U0001F600", "-", "very.long.name." + "y" * 300]


def torrent(i):
    n = 10 if profile != "random" else 12
    size = sizes_for(i)
    left = size // 3 if i % 3 else 0
    t = {
        "id": i + 1,
        "name": NAMES[i % len(NAMES)],
        "addedDate": date_for(i),
        "activityDate": date_for(i + 1),
        "doneDate": date_for(i + 2),
        "startDate": date_for(i + 3),
        "dateCreated": date_for(i + 4),
        "bandwidthPriority": [-1, 0, 1][i % 3],
        "comment": ["", "a comment", "café comment €", "multi\nline"][i % 4],
        "creator": ["", "Transmission/4.1.4", "mktorrent 1.1"][i % 3],
        "corruptEver": sizes_for(i + 1) // 1000,
        "desiredAvailable": left // 2,
        "downloadDir": ["/downloads", "/data/with space/", "/déjà"][i % 3],
        "downloadedEver": sizes_for(i + 2),
        "downloadLimit": [0, 100, 2500][i % 3],
        "downloadLimited": bool(i % 2),
        "error": [0, 0, 1, 2, 3][i % 5],
        "errorString": ["", "", "tracker gave an error", "local error: disk full", "cafe é"][i % 5],
        "eta": eta_for(i),
        "group": ["", "grp1", "gé"][i % 3],
        "hashString": "%040x" % (0xabcdef0123456789abcdef0123456789abcdef01 + i * 977),
        "haveUnchecked": sizes_for(i + 3) // 7,
        "haveValid": size - left,
        "honorsSessionLimits": bool(i % 2),
        "isFinished": bool((i // 2) % 2),
        "isPrivate": bool(i % 3 == 0),
        "labels": [[], ["one"], ["one", "two words", "café"]][i % 3],
        "leftUntilDone": left,
        "magnetLink": "magnet:?xt=urn:btih:%040x&dn=x&tr=http%%3A%%2F%%2Ft.example%%2Fa" % (0xabcdef0123456789abcdef0123456789abcdef01 + i * 977),
        "peersConnected": [0, 1, 25, 300][i % 4],
        "peersGettingFromUs": [0, 1, 7][i % 3],
        "peersSendingToUs": [0, 2, 19][i % 3],
        "peer-limit": [1, 50, 200][i % 3],
        "percentDone": pct_for(i),
        "pieceCount": [1, 100, 2400, 100000][i % 4],
        "pieceSize": [16384, 262144, 4194304, 1 << 24][i % 4],
        "rateDownload": speed_for(i),
        "rateUpload": speed_for(i + 4),
        "recheckProgress": [0, 0.25, 0.999, 1][i % 4],
        "secondsDownloading": [0, 59, 3600, 90061, 86400 * 400][i % 5],
        "secondsSeeding": [0, 1, 61, 3661, 86400 * 400][i % 5],
        "seedIdleMode": [0, 1, 2][i % 3],
        "seedIdleLimit": [30, 1, 1000][i % 3],
        "seedRatioMode": [0, 1, 2][i % 3],
        "seedRatioLimit": [2.0, 1.5, 0.1, 100.0][i % 4],
        "sequential_download": bool(i % 2),
        "sequential_download_from_piece": [0, 5, 100000][i % 3],
        "sizeWhenDone": size,
        "source": ["", "src", "café"][i % 3],
        "status": i % 7,
        "totalSize": size,
        "uploadedEver": sizes_for(i + 5),
        "uploadLimit": [0, 50, 1234][i % 3],
        "uploadLimited": bool((i + 1) % 2),
        "uploadRatio": ratio_for(i),
        "webseeds": [[], ["http://w.example/a"], ["http://w.example/a", "https://v.example/b"]][i % 3],
        "webseedsSendingToUs": [0, 1, 2][i % 3],
        "queuePosition": i,
        "recheckProgress": [0, 0.25, 0.999, 1][i % 4],
        "pieces": base64.b64encode(bytes((i * 37 + j * 11) & 0xFF for j in range(13))).decode(),
        "files": [{"name": "dir/file%d.%s" % (k, ext), "length": sizes_for(i + k), "bytesCompleted": sizes_for(i + k) // (1 + k % 3)}
                  for k, ext in enumerate(["bin", "txt", "mkv", "é"][: 1 + i % 4])],
        "priorities": [[-1, 0, 1][(i + k) % 3] for k in range(1 + i % 4)],
        "wanted": [bool((i + k) % 2) for k in range(1 + i % 4)],
        "peers": [{"address": ["10.0.0.%d" % (k + 1), "2001:db8::%x" % (k + 1)][k % 2], "port": 6881 + k, "clientName": ["Transmission 4.1.4", "µTorrent 3.5", "", "-WT0001-"][k % 4],
                   "flagStr": ["", "UDE", "dKIXE"][k % 3], "progress": [0, 0.5, 1, 0.999][k % 4], "rateToClient": speed_for(i + k), "rateToPeer": speed_for(i + k + 1),
                   "isUTP": bool(k % 2), "isEncrypted": bool(k % 2)} for k in range(1 + i % 5)],
        "trackerStats": [{"announceState": k % 4, "downloadCount": [-1, 0, 12345][k % 3], "hasAnnounced": bool(k % 2), "hasScraped": bool((k + 1) % 2),
                          "host": ["http://t%d.example:6969" % k, "udp://u.example:80", "https://s.example/ann"][k % 3], "id": k, "isBackup": bool(k % 2),
                          "lastAnnouncePeerCount": [0, 1, 50][k % 3], "lastAnnounceResult": ["Success", "", "Could not connect", "café"][k % 4],
                          "lastAnnounceStartTime": date_for(k), "lastAnnounceSucceeded": bool(k % 2), "lastAnnounceTime": date_for(k + 1), "lastAnnounceTimedOut": bool(k % 3 == 0),
                          "lastScrapeResult": ["", "Success", "Tracker did not respond"][k % 3], "lastScrapeStartTime": date_for(k + 2), "lastScrapeSucceeded": bool(k % 2),
                          "lastScrapeTime": date_for(k + 3), "lastScrapeTimedOut": bool(k % 4 == 1), "leecherCount": [-1, 0, 33][k % 3], "nextAnnounceTime": date_for(k + 4),
                          "nextScrapeTime": date_for(k + 5), "scrapeState": k % 4, "seederCount": [-1, 0, 1000][k % 3], "tier": k // 2} for k in range(1 + i % 4)],
    }
    return t


SESSION = {
    "alt-speed-down": 50, "alt-speed-enabled": False, "alt-speed-time-begin": 540, "alt-speed-time-day": 127, "alt-speed-time-enabled": True,
    "alt-speed-time-end": 1020, "alt-speed-up": 50, "cache-size-mib": 4, "config-dir": "/config/dir", "dht-enabled": True,
    "download-dir": "/downloads", "encryption": "preferred", "idle-seeding-limit": 30, "idle-seeding-limit-enabled": False,
    "lpd-enabled": False, "peer-limit-global": 200, "peer-port": 51413, "pex-enabled": True, "port-forwarding-enabled": True,
    "rpc-version": 18, "rpc-version-minimum": 14, "seedRatioLimit": 2.0, "seedRatioLimited": False, "sequential_download": False,
    "speed-limit-down": 100, "speed-limit-down-enabled": False, "speed-limit-up": 100, "speed-limit-up-enabled": True,
    "start-added-torrents": True, "trash-original-torrent-files": False, "utp-enabled": True, "version": "4.1.4 (abcdef)",
}
if profile == "edge":
    SESSION.update({"alt-speed-time-begin": 0, "alt-speed-time-end": 1439, "alt-speed-time-day": 1, "speed-limit-down": 2 ** 40,
                    "cache-size-mib": 0, "peer-port": 65535, "idle-seeding-limit": 2 ** 31 - 1, "seedRatioLimit": 0.001})
if profile == "random":
    SESSION.update({"alt-speed-time-begin": rnd.randint(0, 1439), "alt-speed-time-end": rnd.randint(0, 1439), "alt-speed-time-day": rnd.randint(0, 127),
                    "speed-limit-up": rnd.getrandbits(30), "seedRatioLimit": rnd.uniform(0, 100), "seedRatioLimited": True})


def stats():
    def cs(k):
        return {"downloadedBytes": sizes_for(k), "filesAdded": [0, 1, 123456][k % 3], "secondsActive": [0, 59, 3600, 90061, 86400 * 400][k % 5],
                "sessionCount": [0, 1, 12][k % 3], "uploadedBytes": sizes_for(k + 1)}
    return {"activeTorrentCount": 3, "downloadSpeed": speed_for(2), "pausedTorrentCount": 1, "torrentCount": 4, "uploadSpeed": speed_for(3),
            "cumulative-stats": cs(1), "current-stats": cs(2)}


COUNT = {"typical": 10, "edge": 18, "random": 12}[profile]
TORRENTS = [torrent(i) for i in range(COUNT)]


class H(BaseHTTPRequestHandler):
    protocol_version = "HTTP/1.1"

    def log_message(self, *a):
        pass

    def do_POST(self):
        n = int(self.headers.get("Content-Length") or 0)
        body = self.rfile.read(n)
        if not self.headers.get("X-Transmission-Session-Id"):
            self.send_response(409)
            self.send_header("X-Transmission-Session-Id", "u9asession")
            self.send_header("Content-Length", "0")
            self.end_headers()
            return
        log.write(body.decode("utf-8", "replace") + "\n")
        log.flush()
        try:
            req = json.loads(body)
        except Exception:
            req = {}
        method = req.get("method", "")
        args = req.get("arguments", {})
        out = {}
        if method == "torrent-get":
            ids = args.get("ids")
            if ids is None:
                sel = TORRENTS
            elif isinstance(ids, int):
                sel = [t for t in TORRENTS if t["id"] == ids]
            elif isinstance(ids, list):
                sel = [t for t in TORRENTS if t["id"] in ids or t["hashString"] in ids]
            else:
                sel = TORRENTS
            fields = args.get("fields", [])
            out = {"torrents": [{k: t[k] for k in fields if k in t} for t in sel]}
        elif method == "session-get":
            out = SESSION
        elif method == "session-stats":
            out = stats()
        elif method == "torrent-add":
            out = {"torrent-added": {"id": 77, "name": "added é", "hashString": "ab" * 20}}
        elif method == "group-get":
            out = {"group": [{"name": "grp1", "honorsSessionLimits": True, "speed-limit-down": 100, "speed-limit-down-enabled": True,
                              "speed-limit-up": 0, "speed-limit-up-enabled": False}, {"name": "g2", "honorsSessionLimits": False}]}
        elif method == "port-test":
            out = {"port-is-open": True}
        elif method == "blocklist-update":
            out = {"blocklist-size": 123456}
        elif method == "free-space":
            out = {"path": args.get("path", ""), "size-bytes": 123456789012, "total_size": 2 ** 40}
        resp = {"arguments": out, "result": "success"}
        if "tag" in req:
            resp["tag"] = req["tag"]
        b = json.dumps(resp).encode()
        self.send_response(200)
        self.send_header("Content-Type", "application/json")
        self.send_header("Content-Length", str(len(b)))
        self.end_headers()
        self.wfile.write(b)


HTTPServer(("127.0.0.1", port), H).serve_forever()
