#!/usr/bin/env python3
"""Phase 4 swarm driver: library and CLI. Python 3 standard library only; runs in the `driver` container of
docker/swarm/compose.yml (reference image: python3 and transmission-create), on the swarm's internal network.

Library (used by scenarios.py and by later units' scenario modules):
  Rpc            JSON-RPC 2.0 client for one daemon (session-id handshake, errors raised as RpcError)
  Daemon         one daemon of the swarm: add torrent (file / base64 / magnet), get, remove, session get/set,
                 wait_until(...) with a deadline, stats
  Tracker        the local tracker: stats(), wait_seeders(), event counters
  Payload        deterministic pseudo-random payload (single or multi file) + .torrent made by transmission-create,
                 SHA-256 of every file
  Swarm          the set of daemons + tracker, baseline settings, verification helpers
  transfer()     one complete seed -> leech round of one payload with verification and per-peer evidence
Scenarios live in scenarios.py (decorator `@scenario`); CLI:
  swarm.py list                      list scenarios
  swarm.py run SCENARIO [...]        run them, write /out/<scenario>.json, print one RESULT line per scenario
  swarm.py wait                      wait until every daemon and the tracker answer
"""
import base64
import hashlib
import json
import os
import random
import shutil
import socket
import subprocess
import sys
import time
import urllib.error
import urllib.request

MIB = 1024 * 1024
ROOT_DL = "/dl"          # driver-side mount point of the daemons' download volumes: /dl/<daemon>
WORK = "/work"
ANNOUNCE = "http://tracker:6969/announce"

# torrent status codes (tr_torrent_activity)
STOPPED, CHECK_WAIT, CHECK, DL_WAIT, DOWNLOAD, SEED_WAIT, SEED = range(7)


def now():
    return time.monotonic()


def log(msg):
    sys.stdout.write("%s %s\n" % (time.strftime("%H:%M:%S"), msg))
    sys.stdout.flush()


class SwarmError(Exception):
    pass


class RpcError(SwarmError):
    def __init__(self, method, err):
        super().__init__("%s: %s" % (method, err))
        self.err = err


# ------------------------------------------------------------------------------------------------ RPC
class Rpc:
    """JSON-RPC 2.0 over HTTP with the X-Transmission-Session-Id handshake (one connection per request)."""

    def __init__(self, host, port=9091, path="/transmission/rpc"):
        self.url = "http://%s:%d%s" % (host, port, path)
        self.sid = ""
        self.n = 0

    def raw(self, body, timeout=60):
        data = json.dumps(body).encode()
        for _ in range(3):
            req = urllib.request.Request(self.url, data=data, headers={"Content-Type": "application/json",
                                                                       "X-Transmission-Session-Id": self.sid})
            try:
                with urllib.request.urlopen(req, timeout=timeout) as r:
                    return json.loads(r.read())
            except urllib.error.HTTPError as e:
                if e.code == 409:
                    self.sid = e.headers.get("X-Transmission-Session-Id", "")
                    continue
                raise
        raise SwarmError("session id handshake failed at %s" % self.url)

    def call(self, method, params=None, timeout=60):
        self.n += 1
        body = {"jsonrpc": "2.0", "method": method, "id": self.n}
        if params is not None:
            body["params"] = params
        resp = self.raw(body, timeout)
        if "error" in resp:
            raise RpcError(method, resp["error"])
        return resp.get("result", {})


TORRENT_FIELDS = ["id", "hash_string", "name", "status", "percent_done", "left_until_done", "have_valid", "have_unchecked",
                  "size_when_done", "total_size", "error", "error_string", "downloaded_ever", "uploaded_ever",
                  "corrupt_ever", "rate_download", "rate_upload", "peers_connected", "is_finished", "download_dir"]


LIGHT_FIELDS = ["id", "hash_string", "status", "percent_done", "left_until_done", "have_valid", "error", "error_string",
                "downloaded_ever", "corrupt_ever", "peers_connected"]


class Daemon:
    def __init__(self, name, kind):
        self.name, self.kind = name, kind          # kind: "ref" (C++ reference) or "rs" (Rust)
        self.rpc = Rpc(name)
        self.dl = os.path.join(ROOT_DL, name)      # where the driver sees the daemon's /dl
        self.ip = None

    def __repr__(self):
        return "%s(%s)" % (self.name, self.kind)

    def resolve(self):
        self.ip = socket.gethostbyname(self.name)
        return self.ip

    def call(self, method, params=None, timeout=60):
        return self.rpc.call(method, params, timeout)

    # session
    def session_get(self, fields=None):
        return self.call("session_get", {"fields": fields} if fields else None)

    def session_set(self, **kw):
        return self.call("session_set", kw)

    # torrents
    def add(self, metainfo=None, filename=None, magnet=None, download_dir="/dl", paused=False, **extra):
        """Add a torrent from raw .torrent bytes (`metainfo`), a path readable by the daemon (`filename`) or a magnet
        link. Returns the info-hash string. Duplicates return the existing hash."""
        p = {"download_dir": download_dir, "paused": paused}
        p.update(extra)
        if metainfo is not None:
            p["metainfo"] = base64.b64encode(metainfo).decode()
        elif filename is not None:
            p["filename"] = filename
        elif magnet is not None:
            p["filename"] = magnet
        else:
            raise ValueError("nothing to add")
        res = self.call("torrent_add", p)
        t = res.get("torrent_added") or res.get("torrent_duplicate")
        if not t:
            raise SwarmError("%s torrent_add returned %r" % (self.name, res))
        return t["hash_string"]

    def get(self, ih, fields=None):
        res = self.call("torrent_get", {"ids": [ih], "fields": fields or TORRENT_FIELDS, "format": "objects"})
        ts = res.get("torrents", [])
        return ts[0] if ts else None

    def get_all(self, fields=None):
        return self.call("torrent_get", {"fields": fields or TORRENT_FIELDS, "format": "objects"}).get("torrents", [])

    def remove(self, ih, delete=True):
        return self.call("torrent_remove", {"ids": [ih], "delete_local_data": delete})

    def action(self, method, ih):   # torrent_start, torrent_stop, torrent_verify, torrent_reannounce, ...
        return self.call(method, {"ids": [ih]})

    def stats(self):
        return self.call("session_stats")

    def wait_until(self, pred, deadline, what, poll=0.25):
        """Poll pred() until it returns a truthy value or `deadline` (seconds) passes; the value is returned."""
        end = now() + deadline
        last = None
        while True:
            last = pred()
            if last:
                return last
            if now() > end:
                raise SwarmError("%s: timeout after %ss waiting for %s" % (self.name, deadline, what))
            time.sleep(poll)

    def wait_ready(self, deadline=60):
        end = now() + deadline
        while True:
            try:
                return self.session_get(["version"]).get("version")
            except Exception as e:  # noqa: BLE001 - any failure means "not ready yet"
                if now() > end:
                    raise SwarmError("%s not ready after %ss: %s" % (self.name, deadline, e))
                time.sleep(0.5)

    def clear(self):
        """Remove every torrent (with data) and empty the download directory."""
        for t in self.get_all(["id", "hash_string"]):
            self.remove(t["hash_string"], True)
        for e in os.listdir(self.dl):
            p = os.path.join(self.dl, e)
            shutil.rmtree(p) if os.path.isdir(p) and not os.path.islink(p) else os.remove(p)


# ------------------------------------------------------------------------------------------------ tracker
class Tracker:
    def __init__(self, hostport="tracker:6969"):
        self.base = "http://%s" % hostport

    def stats(self, with_log=False):
        with urllib.request.urlopen(self.base + "/stats" + ("?log=1" if with_log else ""), timeout=10) as r:
            return json.loads(r.read())

    def admin(self, **kw):
        q = "&".join("%s=%s" % (k, v) for k, v in kw.items())
        with urllib.request.urlopen(self.base + "/admin/set?" + q, timeout=10) as r:
            return json.loads(r.read())

    def swarm(self, ih):
        return self.stats()["swarms"].get(ih, {"seeders": 0, "leechers": 0, "completed": 0, "events": {}, "peers": []})

    def wait_ready(self, deadline=30):
        end = now() + deadline
        while True:
            try:
                return self.stats()
            except Exception as e:  # noqa: BLE001
                if now() > end:
                    raise SwarmError("tracker not ready: %s" % e)
                time.sleep(0.5)

    def wait_seeders(self, ih, n, deadline=30):
        end = now() + deadline
        while self.swarm(ih)["seeders"] < n:
            if now() > end:
                raise SwarmError("tracker: %d seeder(s) for %s not registered after %ss (%r)" % (n, ih[:12], deadline, self.swarm(ih)))
            time.sleep(0.25)


# ------------------------------------------------------------------------------------------------ payloads
def _rng(label):
    return random.Random(int.from_bytes(hashlib.sha256(label.encode()).digest()[:8], "big"))


def file_sha256(path):
    h = hashlib.sha256()
    with open(path, "rb") as f:
        for chunk in iter(lambda: f.read(MIB), b""):
            h.update(chunk)
    return h.hexdigest()


class Payload:
    """A deterministic payload and its .torrent. `files` is a list of (relative path, size); a single entry without a
    directory part makes a single-file torrent named after the file, otherwise the torrent is a directory named `name`.
    `piece_kib` forces the piece size (power of two, at least 16)."""

    def __init__(self, name, files, piece_kib=None, tracker=ANNOUNCE, private=False):
        self.name, self.files, self.piece_kib, self.tracker, self.private = name, list(files), piece_kib, tracker, private
        self.single = len(self.files) == 1 and "/" not in self.files[0][0]
        self.top = self.files[0][0] if self.single else name
        self.total = sum(s for _, s in self.files)
        self.dir = os.path.join(WORK, "payloads", name)
        self.torrent_path = os.path.join(self.dir, name + ".torrent")
        self.sha = {}
        self.metainfo = None

    def rel_paths(self):
        return [self.top] if self.single else [self.top + "/" + p for p, _ in self.files]

    def build(self):
        if self.metainfo is not None:
            return self
        shutil.rmtree(self.dir, ignore_errors=True)
        os.makedirs(self.dir)
        for rel, size in self.files:
            path = os.path.join(self.dir, self.top, rel) if not self.single else os.path.join(self.dir, rel)
            os.makedirs(os.path.dirname(path), exist_ok=True)
            rng, h, left = _rng(self.name + "/" + rel), hashlib.sha256(), size
            with open(path, "wb") as f:
                while left > 0:
                    chunk = rng.randbytes(min(left, MIB))
                    f.write(chunk)
                    h.update(chunk)
                    left -= len(chunk)
            self.sha[rel] = h.hexdigest()
        cmd = ["transmission-create", "--anonymize", "-o", self.torrent_path, "-t", self.tracker]
        if self.piece_kib:
            cmd += ["-s", str(self.piece_kib)]
        if self.private:
            cmd += ["-p"]
        cmd.append(os.path.join(self.dir, self.top))
        r = subprocess.run(cmd, capture_output=True, text=True)
        if r.returncode != 0:
            raise SwarmError("transmission-create failed: %s %s" % (r.stdout, r.stderr))
        self.metainfo = open(self.torrent_path, "rb").read()
        return self

    def install(self, daemon):
        """Copy the payload files into the daemon's download directory (the daemon then verifies and seeds)."""
        src = os.path.join(self.dir, self.top)
        dst = os.path.join(daemon.dl, self.top)
        if os.path.isdir(src):
            shutil.copytree(src, dst)
        else:
            shutil.copy2(src, dst)

    def verify_on(self, daemon):
        """SHA-256 of every file below the daemon's download dir against the source; no missing or extra files.
        Returns a list of problem strings (empty = identical)."""
        problems, expected = [], set()
        for rel, size in self.files:
            path = os.path.join(daemon.dl, self.top) if self.single else os.path.join(daemon.dl, self.top, rel)
            expected.add(os.path.normpath(path))
            if not os.path.isfile(path):
                problems.append("missing %s" % path)
            elif os.path.getsize(path) != size:
                problems.append("size %s: %d != %d" % (path, os.path.getsize(path), size))
            elif file_sha256(path) != self.sha[rel]:
                problems.append("sha256 mismatch %s" % path)
        top = os.path.join(daemon.dl, self.top)
        found = set()
        if os.path.isdir(top):
            for d, _, fs in os.walk(top):
                found |= {os.path.normpath(os.path.join(d, f)) for f in fs}
        elif os.path.exists(top):
            found.add(os.path.normpath(top))
        for extra in sorted(found - expected):
            problems.append("unexpected file %s" % extra)
        return problems


# ------------------------------------------------------------------------------------------------ swarm
class Swarm:
    def __init__(self, spec=None, tracker=None):
        spec = spec or os.environ.get("SWARM_DAEMONS", "ref1=ref,ref2=ref,rs1=rs,rs2=rs")
        self.daemons = {}
        for item in spec.split(","):
            n, k = item.split("=")
            self.daemons[n] = Daemon(n, k)
        self.tracker = Tracker(tracker or os.environ.get("SWARM_TRACKER", "tracker:6969"))
        self.payloads = {}

    def __getitem__(self, name):
        return self.daemons[name]

    def wait_ready(self):
        self.tracker.wait_ready()
        versions = {}
        for d in self.daemons.values():
            versions[d.name] = d.wait_ready()
            d.resolve()
        return versions

    def baseline(self, utp=False, **extra):
        """Per-scenario settings on every daemon, applied through RPC and read back. uTP is a scenario knob."""
        want = {"utp_enabled": utp, "tcp_enabled": True, "dht_enabled": False, "lpd_enabled": False, "pex_enabled": False,
                "port_forwarding_enabled": False, "speed_limit_up_enabled": False, "speed_limit_down_enabled": False}
        want.update(extra)
        for d in self.daemons.values():
            d.session_set(**want)
            got = d.session_get(list(want))
            bad = {k: (v, got.get(k)) for k, v in want.items() if got.get(k) != v}
            if bad:
                raise SwarmError("%s: settings not applied (wanted, got): %r" % (d.name, bad))
        return want

    def payload(self, spec):
        if spec.name not in self.payloads:
            log("payload %s: generating %d file(s), %d bytes" % (spec.name, len(spec.files), spec.total))
            self.payloads[spec.name] = spec.build()
        return self.payloads[spec.name]

    def clear(self):
        for d in self.daemons.values():
            d.clear()


# ------------------------------------------------------------------------------------------------ transfer
def _sample_peers(seen, who, torrent):
    for p in torrent.get("peers") or []:
        rec = seen.setdefault(p["address"], {"max_bytes_to_client": 0, "max_bytes_to_peer": 0, "max_rate_to_client": 0,
                                             "max_rate_to_peer": 0, "is_utp": p.get("is_utp"),
                                             "is_encrypted": p.get("is_encrypted"), "client": p.get("client_name"),
                                             "peer_id_b64": p.get("peer_id"), "client_names": [], "samples": 0})
        rec["samples"] += 1
        if p.get("client_name") not in rec["client_names"]:
            rec["client_names"].append(p.get("client_name"))
        for k, f in (("max_bytes_to_client", "bytes_to_client"), ("max_bytes_to_peer", "bytes_to_peer"),
                     ("max_rate_to_client", "rate_to_client"), ("max_rate_to_peer", "rate_to_peer")):
            rec[k] = max(rec[k], p.get(f) or 0)
        rec["is_utp"] = rec["is_utp"] or p.get("is_utp")
        rec["is_encrypted"] = rec["is_encrypted"] or p.get("is_encrypted")


def transfer(sw, spec, seeders, leechers, deadline=None, poll=0.2, keep=False, seeder_limit_kbps=None,
             require_all_seeders=False, light=False):
    """One round: install `spec`'s files on every seeder, let them verify and register at the tracker, add the torrent
    to every leecher, wait for completion on all of them and verify. Returns a result dict; result["ok"] is the verdict,
    result["checks"] a list of [name, ok, detail]. Daemon arguments are names ("rs1"). `light` polls without the rate
    fields and without `peers` (no per-peer evidence): used to tell a daemon problem from a polling-induced one."""
    payload = sw.payload(spec)
    S = [sw[n] for n in seeders]
    L = [sw[n] for n in leechers]
    deadline = deadline or (60 + 2 * payload.total / MIB)
    res = {"payload": spec.name, "total_bytes": payload.total, "files": len(payload.files),
           "piece_kib": spec.piece_kib, "seeders": seeders, "leechers": leechers, "checks": [], "leech": {}}

    def check(name, ok, detail=""):
        res["checks"].append([name, bool(ok), detail])
        if not ok:
            log("CHECK FAILED %s: %s" % (name, detail))
        return ok

    hashes = {}
    try:
        for d in S + L:
            if seeder_limit_kbps and d in S:
                d.session_set(speed_limit_up=seeder_limit_kbps, speed_limit_up_enabled=True)
        for d in S:
            payload.install(d)
            hashes[d.name] = d.add(metainfo=payload.metainfo)
        ih = next(iter(hashes.values()))
        res["info_hash"] = ih
        for d in S:
            def seeding(d=d):
                t = d.get(hashes[d.name])
                return t if t and t["status"] in (SEED, SEED_WAIT) and t["percent_done"] == 1 else None
            t = d.wait_until(seeding, 60 + payload.total / MIB, "seeding after verify")
            check("seeder %s verified (have_valid == total)" % d.name, t["have_valid"] == payload.total and t["error"] == 0,
                  "have_valid=%s total=%s error=%s %s" % (t["have_valid"], payload.total, t["error"], t["error_string"]))
        sw.tracker.wait_seeders(ih, len(S), 30)
        log("%s: seeders %s registered at tracker; adding to %s" % (spec.name, seeders, leechers))

        t0 = now()
        for d in L:
            hashes[d.name] = d.add(metainfo=payload.metainfo)
        done, first_byte, last_progress = {}, {}, {d.name: (-1, t0) for d in L}
        seen = {d.name: {} for d in L + S}
        samples = 0
        while len(done) < len(L):
            for d in L + S:
                t = d.get(hashes[d.name], LIGHT_FIELDS if light else TORRENT_FIELDS + ["peers"])
                if t is None:
                    raise SwarmError("%s: torrent vanished" % d.name)
                _sample_peers(seen[d.name], d.name, t)
                if d in L and d.name not in done:
                    if t["error"]:
                        raise SwarmError("%s: torrent error %s %s" % (d.name, t["error"], t["error_string"]))
                    if t["downloaded_ever"] > 0 and d.name not in first_byte:
                        first_byte[d.name] = now() - t0
                    if t["percent_done"] == 1 and t["left_until_done"] == 0:
                        first_byte.setdefault(d.name, now() - t0)
                        done[d.name] = {"secs": now() - t0, "downloaded_ever": t["downloaded_ever"]}
                        log("%s: %s complete in %.2fs" % (spec.name, d.name, done[d.name]["secs"]))
                    else:
                        if t["have_valid"] != last_progress[d.name][0]:
                            last_progress[d.name] = (t["have_valid"], now())
                        res["leech"][d.name] = {"last": {k: t.get(k) for k in ("status", "percent_done", "have_valid", "downloaded_ever",
                                                                                "peers_connected", "rate_download")}}
            samples += 1
            if now() - t0 > deadline:
                raise SwarmError("deadline %.0fs exceeded: %s" % (deadline, {d.name: res["leech"].get(d.name) for d in L if d.name not in done}))
            time.sleep(poll)
        res["samples"] = samples
        # completion evidence and verification
        for d in L:
            t = d.get(hashes[d.name], TORRENT_FIELDS)
            probs = payload.verify_on(d)
            check("%s files identical to source (sha256)" % d.name, not probs, "; ".join(probs[:5]))
            check("%s percent_done 1, have_valid == total, error 0" % d.name,
                  t["percent_done"] == 1 and t["have_valid"] == payload.total and t["error"] == 0 and t["corrupt_ever"] == 0,
                  "percent_done=%s have_valid=%s total=%s error=%s %r corrupt_ever=%s" % (
                      t["percent_done"], t["have_valid"], payload.total, t["error"], t["error_string"], t["corrupt_ever"]))
            secs = done[d.name]["secs"]
            xfer = max(secs - first_byte[d.name], 0.0)   # time after the first byte arrived (start-up latency excluded)
            res["leech"][d.name] = {"secs": round(secs, 3), "mib_per_s": round(payload.total / MIB / secs, 2) if secs > 0 else None,
                                    "first_byte_s": round(first_byte[d.name], 3), "xfer_s": round(xfer, 3),
                                    "xfer_mib_per_s": round(payload.total / MIB / xfer, 2) if xfer > 0.2 else None,
                                    "downloaded_ever": t["downloaded_ever"]}
        res["peers_seen"] = {n: {a: dict(r) for a, r in v.items()} for n, v in seen.items()}
        res["seeder_uploaded_ever"] = {d.name: d.get(hashes[d.name], ["uploaded_ever"])["uploaded_ever"] for d in S}
        # which seeder delivered to which leecher (bytes_to_client of the leecher's view of the seeder's address)
        res["from_seeders"] = {}
        for d in L:
            res["from_seeders"][d.name] = {s.name: seen[d.name].get(s.ip, {}).get("max_bytes_to_client", 0) for s in S}
        res["to_leechers"] = {s.name: {d.name: seen[s.name].get(d.ip, {}).get("max_bytes_to_peer", 0) for d in L} for s in S}
        if require_all_seeders:
            for d in L:
                for s in S:
                    check("%s received pieces from %s" % (d.name, s.name), res["from_seeders"][d.name][s.name] > 0,
                          "bytes_to_client by seeder: %r" % res["from_seeders"][d.name])
        # tracker view: 'completed' arrives shortly after completion (soft evidence, recorded, not a verdict)
        end = now() + 10
        while sw.tracker.swarm(ih)["completed"] < len(L) and now() < end:
            time.sleep(0.5)
        trk = sw.tracker.swarm(ih)
        res["tracker"] = {"completed": trk["completed"], "events": trk["events"], "seeders": trk["seeders"]}
        check("tracker saw %d completed event(s)" % len(L), trk["completed"] >= len(L), "completed=%s events=%s" % (trk["completed"], trk["events"]))
    except Exception as e:  # noqa: BLE001 - any failure is a failed round, recorded with its text
        check("round completed", False, "%s: %s" % (type(e).__name__, e))
    finally:
        if not keep:
            for d in S + L:
                try:
                    if d.name in hashes:
                        d.remove(hashes[d.name], True)
                    if seeder_limit_kbps and d in S:
                        d.session_set(speed_limit_up_enabled=False)
                    time.sleep(0.3)
                    target = os.path.join(d.dl, payload.top)
                    if os.path.isdir(target):
                        shutil.rmtree(target, ignore_errors=True)
                    elif os.path.exists(target):
                        os.remove(target)
                except Exception as e:  # noqa: BLE001
                    log("cleanup %s: %s" % (d.name, e))
    res["ok"] = all(c[1] for c in res["checks"]) and bool(res["checks"])
    return res


# ------------------------------------------------------------------------------------------------ scenarios / CLI
SCENARIOS = {}


def scenario(name, doc=""):
    def deco(fn):
        SCENARIOS[name] = (fn, doc or (fn.__doc__ or "").strip())
        return fn
    return deco


def run_scenario(sw, name, out_dir):
    fn, doc = SCENARIOS[name]
    t0 = time.time()
    log("=== scenario %s: %s" % (name, doc))
    try:
        rounds = fn(sw)
    except Exception as e:  # noqa: BLE001
        rounds = [{"payload": "-", "ok": False, "checks": [["scenario", False, "%s: %s" % (type(e).__name__, e)]]}]
    ok = all(r["ok"] for r in rounds)
    summary = {"scenario": name, "doc": doc, "ok": ok, "duration_s": round(time.time() - t0, 1), "rounds": rounds}
    os.makedirs(out_dir, exist_ok=True)
    with open(os.path.join(out_dir, name + ".json"), "w") as f:
        json.dump(summary, f, indent=1, sort_keys=True)
    for r in rounds:
        for n, d in r.get("leech", {}).items():
            if "secs" in d:
                log("TIMING scenario=%s payload=%s bytes=%d seeders=%s leecher=%s secs=%.2f first_byte_s=%.2f xfer_s=%.2f mib_per_s=%s xfer_mib_per_s=%s" % (
                    name, r["payload"], r["total_bytes"], ",".join(r["seeders"]), n, d["secs"], d["first_byte_s"],
                    d["xfer_s"], d["mib_per_s"], d["xfer_mib_per_s"]))
        for c in r["checks"]:
            if not c[1]:
                log("FAIL scenario=%s payload=%s check=%s detail=%s" % (name, r["payload"], c[0], c[2]))
    log("RESULT scenario=%s status=%s rounds=%d passed=%d duration=%ss" % (
        name, "PASS" if ok else "FAIL", len(rounds), sum(1 for r in rounds if r["ok"]), summary["duration_s"]))
    return ok


def main(argv):
    sys.modules.setdefault("swarm", sys.modules["__main__"])  # scenarios.py does `from swarm import ...`: one registry
    import scenarios  # noqa: F401 - registers the scenarios
    cmd = argv[1] if len(argv) > 1 else "list"
    if cmd == "list":
        for n, (_, d) in sorted(SCENARIOS.items()):
            print("%-14s %s" % (n, d))
        return 0
    sw = Swarm()
    if cmd == "wait":
        print(json.dumps(sw.wait_ready()))
        return 0
    if cmd == "run":
        names = [a for a in argv[2:] if not a.startswith("--")]
        out = "/out"
        for a in argv[2:]:
            if a.startswith("--out="):
                out = a[6:]
        unknown = [n for n in names if n not in SCENARIOS]
        if unknown:
            print("unknown scenario(s): %s" % unknown)
            return 2
        log("daemons ready: %s" % json.dumps(sw.wait_ready()))
        all_ok = True
        for n in names:
            sw.clear()
            all_ok &= run_scenario(sw, n, out)
        return 0 if all_ok else 1
    print("usage: swarm.py list | wait | run SCENARIO... [--out=DIR]")
    return 2


if __name__ == "__main__":
    sys.exit(main(sys.argv))
