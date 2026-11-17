#!/usr/bin/env python3
"""Phase 4 U6 soak driver (python3 stdlib; reuses the frozen copy of tools/swarm/swarm.py for RPC and payloads).

Workload against four daemons (ref1 ref2 = C++ reference, rs1 rs2 = Rust): about 40 torrents of mixed sizes, two anchor
daemons per torrent (one reference, one Rust) seed it from the start; worker threads run cycles for SOAK_SECONDS:
  leech      a daemon adds a torrent it does not hold, downloads it (sometimes stopped/restarted or removed mid-way),
             the files are checked (sizes, SHA-256 of all or a random sample, no .part leftovers)
  remove     a non-anchor copy is removed with delete-local-data (leftover files are counted)
  readd      remove keeping the data, add again (the daemon verifies the existing data and seeds)
  verify     torrent_verify of a complete torrent, must end complete
  stopstart  torrent_stop, torrent_start, must seed again
  reannounce torrent_reannounce
plus a poller thread (torrent_get / session_stats every 3 s per daemon like a UI, sometimes peers/files/trackers),
a speed-limit thread (limits and alt-speed changes, read back), a log scanner (error/warning lines, panics).
A daemon that stops answering is recorded as DEAD with the last lines of its log and is NOT restarted (a crashed Rust
daemon is a finding). Counters: /soak/counters.json (rewritten every 10 s), log: /soak/driver.log (and stdout).
At the end (or on SIGTERM) the driver stops the daemons with the RPC session_close and writes /soak/DONE.
"""
import hashlib
import http.client
import json
import os
import random
import signal
import socket
import sys
import threading
import time
import traceback
import urllib.error

sys.path.insert(0, "/soak-bin/lib")
import swarm as S  # noqa: E402
from panic_pattern import PANIC_RE  # noqa: E402

MIB = 1024 * 1024
OUT = "/soak"
SECONDS = int(os.environ.get("SOAK_SECONDS", "28740"))
NTORRENTS = int(os.environ.get("SOAK_NTORRENTS", "40"))
WORKERS = int(os.environ.get("SOAK_WORKERS", "3"))
POLL_S = float(os.environ.get("SOAK_POLL_S", "3"))
MAXHELD = 28                       # most torrents one daemon holds
DAEMONS = {"ref1": "ref", "ref2": "ref", "rs1": "rs", "rs2": "rs"}
ANCHOR_REF = ["ref1", "ref2"]
ANCHOR_RS = ["rs1", "rs2"]

stop = threading.Event()
lock = threading.RLock()
tl = threading.local()
T0 = time.time()
rng_main = random.Random()

# ---------------------------------------------------------------------------------------------- logging, counters
_logf = open(os.path.join(OUT, "driver.log"), "a", buffering=1)


def log(msg):
    line = "%s %s\n" % (time.strftime("%Y-%m-%dT%H:%M:%SZ", time.gmtime()), msg)
    with lock:
        sys.stdout.write(line)
        sys.stdout.flush()
        _logf.write(line)


def new_counters():
    return {"downloads_ok": 0, "downloads_failed": 0, "dl_bytes_ok": 0, "dl_secs_ok": 0.0, "aborted_midway": 0,
            "midway_stop_start": 0, "removes": 0, "readds": 0, "verifies_ok": 0, "verifies_failed": 0,
            "stopstarts_ok": 0, "stopstarts_failed": 0, "reannounces": 0, "speed_changes": 0, "speed_failed": 0,
            "file_check_failed": 0, "leftover_after_remove": 0, "action_errors": 0, "rpc_ok": 0, "rpc_err": 0,
            "rpc_timeouts": 0, "rpc_slow_gt2s": 0, "rpc_ms_sum": 0.0, "rpc_ms_max": 0.0, "restarts_detected": 0,
            "crashes": 0, "hangs": 0, "peers_utp_seen": 0, "peers_tcp_seen": 0, "peers_encrypted_seen": 0, "peers_plain_seen": 0, "log_err_lines": 0, "log_warn_lines": 0, "log_panic_lines": 0}


C = {d: new_counters() for d in DAEMONS}
DEAD = {}                  # name -> {time, why, log_tail}
HUNG = {}
EVENTS = []                # recent notable events (kept short)
LOGMSGS = {d: {} for d in DAEMONS}      # normalised log message -> count
STATE = {"phase": "init", "torrents": 0, "start_utc": time.strftime("%Y-%m-%dT%H:%M:%SZ", time.gmtime(T0)),
         "planned_seconds": SECONDS, "finished": False}


def bump(d, key, n=1):
    with lock:
        C[d][key] += n


def event(kind, msg):
    log("EVENT %s %s" % (kind, msg))
    with lock:
        EVENTS.append("%s %s %s" % (time.strftime("%H:%M:%SZ", time.gmtime()), kind, msg[:300]))
        del EVENTS[:-60]


def write_counters():
    with lock:
        doc = {"state": dict(STATE), "now_utc": time.strftime("%Y-%m-%dT%H:%M:%SZ", time.gmtime()),
               "elapsed_s": int(time.time() - T0), "daemons": {d: dict(C[d], kind=DAEMONS[d], dead=d in DEAD,
                                                                        hung=d in HUNG) for d in DAEMONS},
               "dead": DEAD, "hung": HUNG, "events": list(EVENTS),
               "log_messages": {d: dict(sorted(LOGMSGS[d].items(), key=lambda kv: -kv[1])[:25]) for d in DAEMONS}}
    tmp = os.path.join(OUT, "counters.json.tmp")
    with open(tmp, "w") as f:
        json.dump(doc, f, indent=1)
    os.replace(tmp, os.path.join(OUT, "counters.json"))


# ---------------------------------------------------------------------------------------------- daemons
def D(name):
    """Thread-local Daemon object (Rpc keeps per-object state)."""
    m = getattr(tl, "m", None)
    if m is None:
        m = tl.m = {}
    if name not in m:
        m[name] = S.Daemon(name, DAEMONS[name])
    return m[name]


def is_conn_error(e):
    if isinstance(e, (ConnectionError, socket.gaierror, http.client.RemoteDisconnected)):
        return True
    if isinstance(e, urllib.error.URLError):
        return not isinstance(e.reason, socket.timeout)
    return False


def is_timeout(e):
    return isinstance(e, (socket.timeout, TimeoutError)) or (isinstance(e, urllib.error.URLError) and
                                                           isinstance(e.reason, socket.timeout))


def log_tail(name, n=40):
    try:
        with open("/logs/%s.log" % name, "rb") as f:
            f.seek(0, 2)
            f.seek(max(0, f.tell() - 16384))
            return f.read().decode("utf-8", "replace").splitlines()[-n:]
    except OSError as e:
        return ["(no log: %s)" % e]


def declare_dead(name, why):
    with lock:
        if name in DEAD:
            return
        tail = log_tail(name)
        DEAD[name] = {"time": time.strftime("%Y-%m-%dT%H:%M:%SZ", time.gmtime()), "elapsed_s": int(time.time() - T0),
                      "why": why, "log_tail": tail}
        C[name]["crashes"] += 1
    event("DAEMON-DEAD", "%s (%s) %s; NOT restarted" % (name, DAEMONS[name], why))
    for line in tail:
        log("DEAD-LOG %s | %s" % (name, line))
    with open(os.path.join(OUT, "crash-%s.txt" % name), "w") as f:
        f.write("%s died at %s (%s)\n%s\n" % (name, DEAD[name]["time"], why, "\n".join(tail)))


def confirm_gone(name):
    """After a connection error: probe three times; if still nothing, the daemon is dead."""
    for _ in range(3):
        try:
            D(name).session_get(["version"])
            return False
        except Exception as e:  # noqa: BLE001
            last = e
            time.sleep(2)
    declare_dead(name, "RPC unreachable: %s: %s" % (type(last).__name__, last))
    return True


def alive(name):
    return name not in DEAD


def alive_names():
    return [d for d in DAEMONS if alive(d)]


# ---------------------------------------------------------------------------------------------- catalog and state
def make_catalog(n):
    r = random.Random(4242)
    cat = []
    for i in range(20):
        if i % 4 == 3:
            files = [("a.bin", r.randint(0, 1 << 16)), ("sub dir/b.dat", r.randint(1, 200000)), ("üñ ï.txt", r.randint(1, 5000))]
        else:
            files = [("s%02d.bin" % i, r.randint(1000, 2 * MIB))]
        cat.append(S.Payload("s%02d" % i, files, piece_kib=r.choice([None, 16, 32, 64]), tracker=S.ANNOUNCE))
    for i in range(12):
        size = r.randint(4 * MIB, 24 * MIB)
        files = ([("m%02d.bin" % i, size)] if i % 3 else
                 [("x/one.bin", size // 2), ("x/y/two.bin", size // 3), ("three.bin", size - size // 2 - size // 3)])
        cat.append(S.Payload("m%02d" % i, files, piece_kib=r.choice([None, 64, 256, 1024]), tracker=S.ANNOUNCE))
    for i, mib in enumerate([32, 32, 48, 64, 64, 96, 128, 128]):
        size = mib * MIB + r.randint(0, 99999)
        if i in (0, 5):
            files = [("L%02d.bin" % i, size)]
        else:
            files = [("p/a.bin", size // 2), ("p/q/b.bin", size // 3), ("c.bin", size - size // 2 - size // 3)]
        cat.append(S.Payload("L%02d" % i, files, piece_kib=r.choice([None, 256, 1024, 2048]), tracker=S.ANNOUNCE))
    # interleave classes when truncating so that a shake-down with fewer torrents keeps the mix
    if n < len(cat):
        small, med, large = cat[:20], cat[20:32], cat[32:]
        # BUG-57 B10: n < 2 must not go negative, and n > 32 needs the medium class to make up the small one
        k = min(max(1, n // 5), n // 2, len(large))
        rest = n - 2 * k
        ns = min(rest, len(small))
        cat = small[:ns] + med[:k + rest - ns] + large[:k]
    return cat


PAYLOADS = {}              # name -> built Payload
HOLDS = {}                 # name -> {daemon: {"anchor": bool, "complete": bool}}
BUSY = set()               # (daemon, torrent)


def held_count(d):
    return sum(1 for t in HOLDS if d in HOLDS[t])


def torrent_class(name):
    return name[0]


# ---------------------------------------------------------------------------------------------- file checks
def check_files(d, p, rng):
    """Sizes of all files, SHA-256 of all files (total <= 24 MiB) or of one random file, no .part and no extra files."""
    dl = os.path.join(S.ROOT_DL, d.name)
    problems = []
    paths = {}
    for rel, size in p.files:
        path = os.path.join(dl, p.top) if p.single else os.path.join(dl, p.top, rel)
        paths[rel] = path
        if not os.path.isfile(path):
            problems.append("missing %s" % path)
        elif os.path.getsize(path) != size:
            problems.append("size %s: %d != %d" % (path, os.path.getsize(path), size))
    if not problems:
        rels = [r for r, _ in p.files]
        pick = rels if p.total <= 24 * MIB else [rng.choice(rels)]
        for rel in pick:
            if S.file_sha256(paths[rel]) != p.sha[rel]:
                problems.append("sha256 mismatch %s" % paths[rel])
    top = os.path.join(dl, p.top)
    expected = set(paths.values())
    if os.path.isdir(top):
        for dp, _, fs in os.walk(top):
            for f in fs:
                fp = os.path.join(dp, f)
                if fp not in expected:
                    problems.append("unexpected file %s" % fp)
    if os.path.exists(top + ".part"):
        problems.append("leftover %s.part" % top)
    return problems


def leftovers(d, p):
    dl = os.path.join(S.ROOT_DL, d.name)
    return [x for x in (p.top, p.top + ".part") if os.path.exists(os.path.join(dl, x))]


# ---------------------------------------------------------------------------------------------- waiting helpers
class Interrupted(Exception):
    pass


def wait_for(pred, deadline_s, what, poll=0.5):
    end = time.monotonic() + deadline_s
    while True:
        if stop.is_set():
            raise Interrupted()
        v = pred()
        if v:
            return v
        if time.monotonic() > end:
            raise S.SwarmError("timeout after %ds waiting for %s" % (deadline_s, what))
        time.sleep(poll)


def snap(d, ih):
    try:
        t = d.get(ih, ["status", "percent_done", "error", "error_string", "peers_connected", "rate_download",
                       "downloaded_ever", "corrupt_ever", "left_until_done"])
        return json.dumps(t)
    except Exception as e:  # noqa: BLE001
        return "snapshot failed: %s" % e


def is_complete(t):
    return t is not None and t["percent_done"] == 1 and t["left_until_done"] == 0


# ---------------------------------------------------------------------------------------------- actions
def act_leech(rng):
    with lock:
        cls = rng.choices("smL", weights=[50, 35, 15])[0]
        dn = rng.choice(alive_names())
        cands = [t for t in HOLDS if torrent_class(t) == cls and dn not in HOLDS[t] and (dn, t) not in BUSY and
                 any(h != dn and alive(h) and v["complete"] for h, v in HOLDS[t].items())]
        if held_count(dn) >= MAXHELD or not cands:
            return None
        tn = rng.choice(cands)
        BUSY.add((dn, tn))
        HOLDS[tn][dn] = {"anchor": False, "complete": False}
    tl.cur = dn
    p = PAYLOADS[tn]
    d = D(dn)
    t0 = time.monotonic()
    ih = None
    ok = False
    try:
        ih = d.add(metainfo=p.metainfo)
        deadline = 180 + 3 * p.total / MIB
        r = rng.random()
        if r < 0.10:                                  # stop and start mid-way
            wait_for(lambda: (d.get(ih) or {}).get("downloaded_ever", 0) > 0 or time.monotonic() - t0 > 6, 20, "first bytes")
            d.action("torrent_stop", ih)
            wait_for(lambda: (d.get(ih) or {}).get("status") == S.STOPPED, 30, "stopped")
            time.sleep(rng.uniform(1, 3))
            d.action("torrent_start", ih)
            bump(dn, "midway_stop_start")
        elif r < 0.17 and p.total >= 4 * MIB:         # removed mid-way
            wait_for(lambda: (d.get(ih) or {}).get("downloaded_ever", 0) > 0 or time.monotonic() - t0 > 8, 20, "first bytes")
            time.sleep(rng.uniform(0, 2))
            d.remove(ih, True)
            time.sleep(1.0)
            left = leftovers(d, p)
            if left:
                time.sleep(4)
                left = leftovers(d, p)
            if left:
                bump(dn, "leftover_after_remove")
                event("LEFTOVER", "%s %s after remove-midway: %s" % (dn, tn, left))
            bump(dn, "aborted_midway")
            log("ABORTED %s %s (removed mid-download)" % (dn, tn))
            ih = None
            with lock:
                HOLDS[tn].pop(dn, None)
            return True

        def done():
            t = d.get(ih)
            if t is None:
                raise S.SwarmError("torrent vanished")
            if t["error"]:
                raise S.SwarmError("torrent error %s: %s" % (t["error"], t["error_string"]))
            return t if is_complete(t) else None

        t = wait_for(done, deadline, "download complete (deadline %ds)" % deadline)
        secs = time.monotonic() - t0
        problems = check_files(d, p, rng)
        if t["corrupt_ever"]:
            problems.append("corrupt_ever=%d" % t["corrupt_ever"])
        if problems:
            bump(dn, "file_check_failed")
            raise S.SwarmError("file check: %s" % "; ".join(problems[:4]))
        ok = True
        with lock:
            c = C[dn]
            c["downloads_ok"] += 1
            c["dl_bytes_ok"] += p.total
            c["dl_secs_ok"] += secs
            HOLDS[tn][dn]["complete"] = True
        log("LEECH ok %s %s %.1f MiB in %.1fs (%.1f MiB/s)" % (dn, tn, p.total / MIB, secs, p.total / MIB / max(secs, 0.01)))
        return True
    except Interrupted:
        return None
    except Exception as e:  # noqa: BLE001
        if is_conn_error(e) and confirm_gone(dn):
            event("CASUALTY", "leech %s %s lost with the daemon" % (dn, tn))
        else:
            bump(dn, "downloads_failed")
            event("LEECH-FAILED", "%s %s %.1f MiB: %s: %s | %s" % (dn, tn, p.total / MIB, type(e).__name__, e,
                                                                  snap(d, ih) if ih and alive(dn) else ""))
            try:
                if ih and alive(dn):
                    d.remove(ih, True)
            except Exception:  # noqa: BLE001
                pass
        return True
    finally:
        with lock:
            if not ok:
                HOLDS[tn].pop(dn, None)
            BUSY.discard((dn, tn))


def pick_complete(rng, anchor_ok, need_other_seed=False):
    """Claim a complete held (daemon, torrent) pair."""
    with lock:
        c = []
        for tn, hs in HOLDS.items():
            for dn, v in hs.items():
                if v["complete"] and alive(dn) and (dn, tn) not in BUSY and (anchor_ok or not v["anchor"]):
                    if need_other_seed and not any(h != dn and alive(h) and v2["complete"] for h, v2 in hs.items()):
                        continue
                    c.append((dn, tn))
        if not c:
            return None
        dn, tn = rng.choice(c)
        BUSY.add((dn, tn))
        tl.cur = dn
        return dn, tn


def release(dn, tn):
    with lock:
        BUSY.discard((dn, tn))


def act_remove(rng):
    pick = pick_complete(rng, anchor_ok=False, need_other_seed=True)
    if not pick:
        return None
    dn, tn = pick
    p, d = PAYLOADS[tn], D(dn)
    try:
        ih = d.add(metainfo=p.metainfo)           # duplicate returns the existing hash
        try:
            d.remove(ih, True)
        finally:
            sync_hold(d, dn, tn, ih)              # BUG-57 B11
        bump(dn, "removes")
        time.sleep(1.0)
        left = leftovers(d, p)
        if left:
            time.sleep(4)
            left = leftovers(d, p)
        if left:
            bump(dn, "leftover_after_remove")
            event("LEFTOVER", "%s %s after remove: %s" % (dn, tn, left))
        if d.get(ih) is not None:
            raise S.SwarmError("torrent still listed after torrent_remove")
        log("REMOVE ok %s %s (with data)" % (dn, tn))
        return True
    finally:
        release(dn, tn)


def sync_hold(d, dn, tn, ih):
    """after a remove attempt: HOLDS follows what the daemon still lists (BUG-57 B11)"""
    try:
        gone = d.get(ih) is None
    except Exception:  # noqa: BLE001
        gone = True                               # unknown: do not pick this copy as a source
    if gone:
        with lock:
            HOLDS[tn].pop(dn, None)


def act_readd(rng):
    pick = pick_complete(rng, anchor_ok=False)
    if not pick:
        return None
    dn, tn = pick
    p, d = PAYLOADS[tn], D(dn)
    try:
        ih = d.add(metainfo=p.metainfo)
        try:
            d.remove(ih, False)
            time.sleep(rng.uniform(0.5, 2))
            ih = d.add(metainfo=p.metainfo)
            wait_for(lambda: is_complete(d.get(ih)) and (d.get(ih) or {}).get("status") in (S.SEED, S.SEED_WAIT),
                     60 + 2 * p.total / MIB, "seeding after re-add of kept data")
        finally:
            sync_hold(d, dn, tn, ih)              # BUG-57 B11
        bump(dn, "readds")
        log("READD ok %s %s (data kept, re-verified)" % (dn, tn))
        return True
    finally:
        release(dn, tn)


def act_verify(rng):
    pick = pick_complete(rng, anchor_ok=True)
    if not pick:
        return None
    dn, tn = pick
    p, d = PAYLOADS[tn], D(dn)
    try:
        ih = d.add(metainfo=p.metainfo)
        d.action("torrent_verify", ih)
        t0 = time.monotonic()
        seen = [False]

        def finished():
            t = d.get(ih)
            if t is None:
                raise S.SwarmError("torrent vanished during verify")
            if t["status"] in (S.CHECK_WAIT, S.CHECK):
                seen[0] = True
                return None
            return t if (seen[0] or time.monotonic() - t0 > 4) else None
        t = wait_for(finished, 120 + 2 * p.total / MIB, "verify finished", poll=0.3)
        if not is_complete(t) or t["error"] or t["have_valid"] != t["size_when_done"] and t["have_valid"] != t["total_size"]:
            bump(dn, "verifies_failed")
            event("VERIFY-FAILED", "%s %s: %s" % (dn, tn, snap(d, ih)))
        else:
            bump(dn, "verifies_ok")
            log("VERIFY ok %s %s (%.1fs)" % (dn, tn, time.monotonic() - t0))
        return True
    finally:
        release(dn, tn)


def act_stopstart(rng):
    pick = pick_complete(rng, anchor_ok=True)
    if not pick:
        return None
    dn, tn = pick
    p, d = PAYLOADS[tn], D(dn)
    try:
        ih = d.add(metainfo=p.metainfo)
        d.action("torrent_stop", ih)
        wait_for(lambda: (d.get(ih) or {}).get("status") == S.STOPPED, 30, "stopped")
        time.sleep(rng.uniform(1, 4))
        d.action("torrent_start", ih)
        wait_for(lambda: (d.get(ih) or {}).get("status") in (S.SEED, S.SEED_WAIT) and is_complete(d.get(ih)),
                 60 + 2 * p.total / MIB, "seeding after start")
        bump(dn, "stopstarts_ok")
        log("STOPSTART ok %s %s" % (dn, tn))
        return True
    except Interrupted:
        raise
    except Exception:
        bump(dn, "stopstarts_failed")
        raise
    finally:
        release(dn, tn)


def act_reannounce(rng):
    pick = pick_complete(rng, anchor_ok=True)
    if not pick:
        return None
    dn, tn = pick
    try:
        d = D(dn)
        ih = d.add(metainfo=PAYLOADS[tn].metainfo)
        d.action("torrent_reannounce", ih)
        bump(dn, "reannounces")
        return True
    finally:
        release(dn, tn)


ACTIONS = [("leech", act_leech, 52), ("remove", act_remove, 9), ("readd", act_readd, 8), ("verify", act_verify, 12),
           ("stopstart", act_stopstart, 12), ("reannounce", act_reannounce, 4)]


def worker(wid):
    rng = random.Random(wid * 7919 + int(T0))
    log("worker %d started" % wid)
    while not stop.is_set():
        if not alive_names():
            time.sleep(5)
            continue
        name, fn, _ = rng.choices(ACTIONS, weights=[a[2] for a in ACTIONS])[0]
        tl.cur = None
        try:
            r = fn(rng)
        except Interrupted:
            break
        except Exception as e:  # noqa: BLE001
            r = ("error", e)
        if isinstance(r, tuple):
            e = r[1]
            who = getattr(tl, "cur", None)
            if who and is_conn_error(e) and confirm_gone(who):
                event("CASUALTY", "%s lost with daemon %s" % (name, who))
            elif who and not alive(who):
                event("CASUALTY", "%s lost with daemon %s" % (name, who))
            else:
                if who:
                    bump(who, "action_errors")
                event("ACTION-ERROR", "%s on %s: %s: %s | %s" % (name, who, type(e).__name__, e,
                                                                 traceback.format_exc().splitlines()[-3:-1]))
        elif r is None:
            time.sleep(2)
        stop.wait(rng.uniform(1, 6))
    log("worker %d done" % wid)


# ---------------------------------------------------------------------------------------------- poller, limits, logs
UI_FIELDS = ["id", "name", "status", "percent_done", "rate_download", "rate_upload", "peers_connected", "eta", "error",
             "error_string", "total_size", "upload_ratio", "added_date", "left_until_done", "queue_position",
             "uploaded_ever", "downloaded_ever", "is_finished"]
DETAIL_FIELDS = ["id", "peers", "files", "file_stats", "trackers", "tracker_stats", "priorities", "wanted", "pieces",
                 "peers_from", "webseeds_sending_to_us"]


def poll_one(name, n, rng, st):
    d = D(name)
    t0 = time.monotonic()
    try:
        res = d.call("torrent_get", {"fields": UI_FIELDS, "format": "objects"}, timeout=20)
        ids = [t["id"] for t in res.get("torrents", [])]
        stats = d.call("session_stats", timeout=20)
        if n % 4 == 0 and ids:
            det = d.call("torrent_get", {"ids": rng.sample(ids, min(3, len(ids))), "fields": DETAIL_FIELDS,
                                          "format": "objects"}, timeout=30)
            for t in det.get("torrents", []):
                for pe in t.get("peers") or []:
                    bump(name, "peers_utp_seen" if pe.get("is_utp") else "peers_tcp_seen")
                    bump(name, "peers_encrypted_seen" if pe.get("is_encrypted") else "peers_plain_seen")
        if n % 20 == 0:
            d.session_get()
        ms = (time.monotonic() - t0) * 1000
        sa = (stats.get("current_stats") or {}).get("seconds_active")
        with lock:
            c = C[name]
            c["rpc_ok"] += 1
            c["rpc_ms_sum"] += ms
            c["rpc_ms_max"] = max(c["rpc_ms_max"], ms)
            if ms > 2000:
                c["rpc_slow_gt2s"] += 1
            if name in HUNG:
                event("HANG-RECOVERED", "%s answers again" % name)
                HUNG.pop(name)
        st["fail"] = 0
        st["timeouts"] = 0
        if sa is not None:
            if st.get("sa") is not None and sa + 5 < st["sa"]:
                bump(name, "restarts_detected")
                event("RESTART-DETECTED", "%s seconds_active went %s -> %s" % (name, st["sa"], sa))
            st["sa"] = sa
    except Exception as e:  # noqa: BLE001
        with lock:
            C[name]["rpc_err"] += 1
        if is_timeout(e):
            bump(name, "rpc_timeouts")
            st["timeouts"] = st.get("timeouts", 0) + 1
            if st["timeouts"] >= 4 and name not in HUNG:
                with lock:
                    HUNG[name] = {"since": time.strftime("%Y-%m-%dT%H:%M:%SZ", time.gmtime()), "log_tail": log_tail(name, 20)}
                    C[name]["hangs"] += 1
                event("DAEMON-HUNG", "%s: %d RPC timeouts in a row" % (name, st["timeouts"]))
        else:
            st["fail"] = st.get("fail", 0) + 1
            if st["fail"] <= 2 or st["fail"] % 50 == 0:
                log("POLL-ERROR %s: %s: %s" % (name, type(e).__name__, e))
            if is_conn_error(e) and st["fail"] >= 3:
                confirm_gone(name)


WARN_SKIP = ("no password",)


def scan_logs(offsets):
    for name in DAEMONS:
        path = "/logs/%s.log" % name
        try:
            size = os.path.getsize(path)
            off = offsets.get(name, 0)
            if size < off:      # HK-13: the soak harness truncates a log in place (copytruncate at 20 MiB): read from the start
                off = 0
            if size == off:
                continue
            with open(path, "rb") as f:
                f.seek(off)
                data = f.read(size - off)
            offsets[name] = off + len(data)
        except OSError:
            continue
        for line in data.decode("utf-8", "replace").splitlines():
            low = line.lower()
            panic = PANIC_RE.search(line) is not None   # BUG-57 B9: one shared pattern
            lvl = None
            if " ERR " in line or " err " in line[:60]:
                lvl = "log_err_lines"
            elif " WRN " in line or " wrn " in line[:60]:
                lvl = "log_warn_lines"
            if panic:
                bump(name, "log_panic_lines")
                if C[name]["log_panic_lines"] <= 10:
                    event("LOG-PANIC", "%s: %s" % (name, line[:300]))
            if lvl:
                bump(name, lvl)
                msg = line.split("] ", 1)[-1]
                parts = msg.split(" ", 2)
                key = (parts[0] + " " + (parts[2] if len(parts) > 2 else ""))[:110]
                key = "".join("#" if ch.isdigit() else ch for ch in key)
                with lock:
                    LOGMSGS[name][key] = LOGMSGS[name].get(key, 0) + 1


def poller():
    rng = random.Random(99)
    sts = {d: {} for d in DAEMONS}
    offsets = {}
    n = 0
    last_log = 0
    last_w = 0
    while not stop.is_set():
        t0 = time.time()
        for name in DAEMONS:
            if alive(name):
                poll_one(name, n, rng, sts[name])
        n += 1
        if time.time() - last_log > 20:
            scan_logs(offsets)
            last_log = time.time()
        if time.time() - last_w >= 10:
            write_counters()
            last_w = time.time()
        stop.wait(max(0.2, POLL_S - (time.time() - t0)))


LIMIT_MENU = [
    {"speed_limit_down_enabled": False, "speed_limit_up_enabled": False, "alt_speed_enabled": False},
    {"speed_limit_down": 4000, "speed_limit_down_enabled": True, "speed_limit_up_enabled": False},
    {"speed_limit_up": 3000, "speed_limit_up_enabled": True, "speed_limit_down_enabled": False},
    {"speed_limit_down": 10000, "speed_limit_down_enabled": True, "speed_limit_up": 8000, "speed_limit_up_enabled": True},
    {"alt_speed_down": 6000, "alt_speed_up": 4000, "alt_speed_enabled": True},
    {"alt_speed_enabled": False},
    {"speed_limit_down_enabled": False, "speed_limit_up_enabled": False},
]


def limits():
    rng = random.Random(1234)
    fast = os.environ.get("SOAK_LIMITS_FAST") == "1"
    while not stop.wait(rng.uniform(15, 30) if fast else rng.uniform(150, 420)):
        names = alive_names()
        if not names:
            continue
        name = rng.choice(names)
        want = dict(rng.choice(LIMIT_MENU))
        try:
            d = D(name)
            d.session_set(**want)
            got = d.session_get(list(want))
            bad = {k: (v, got.get(k)) for k, v in want.items() if got.get(k) != v}
            if bad:
                bump(name, "speed_failed")
                event("SETTING-NOT-APPLIED", "%s %r" % (name, bad))
            else:
                bump(name, "speed_changes")
                log("LIMITS %s %s" % (name, json.dumps(want)))
        except Exception as e:  # noqa: BLE001
            if is_conn_error(e) and confirm_gone(name):
                continue
            bump(name, "speed_failed")
            event("LIMITS-FAILED", "%s: %s: %s" % (name, type(e).__name__, e))


# ---------------------------------------------------------------------------------------------- setup and shutdown
def initial_seed(cat):
    pend = []
    for i, p in enumerate(cat):
        a = [ANCHOR_REF[i % 2], ANCHOR_RS[(i // 2) % 2]]
        HOLDS[p.name] = {}
        for dn in a:
            d = D(dn)
            if os.path.exists(os.path.join(d.dl, p.top)):
                raise S.SwarmError("download dir of %s not empty: %s" % (dn, p.top))
            p.install(d)
            ih = d.add(metainfo=p.metainfo)
            pend.append((dn, p, ih))
            HOLDS[p.name][dn] = {"anchor": True, "complete": False}
    end = time.monotonic() + 900
    todo = list(pend)
    while todo and time.monotonic() < end:
        nxt = []
        for dn, p, ih in todo:
            t = D(dn).get(ih)
            if t and is_complete(t) and t["status"] in (S.SEED, S.SEED_WAIT):
                HOLDS[p.name][dn]["complete"] = True
            else:
                nxt.append((dn, p, ih))
        todo = nxt
        time.sleep(1)
    if todo:
        raise S.SwarmError("anchors not seeding: %r" % [(dn, p.name) for dn, p, _ in todo][:8])


def shutdown():
    STATE["phase"] = "shutdown"
    write_counters()
    t_end = time.time() + 240
    for th in WORKER_THREADS:
        th.join(max(0.1, t_end - time.time()))
    open(os.path.join(OUT, "SAMPLE-NOW"), "w").write("%f\n" % time.time())     # the samplers take one last sample
    time.sleep(8)
    closed = {}
    for name in DAEMONS:
        if not alive(name):
            continue
        d = D(name)
        try:
            st = d.stats()
            log("FINAL-STATS %s %s" % (name, json.dumps(st)[:400]))
            closed[name] = time.time()
            log("session_close_sent %s epoch=%.3f" % (name, closed[name]))
            d.call("session_close", timeout=30)
        except Exception as e:  # noqa: BLE001
            log("session_close %s: %s: %s" % (name, type(e).__name__, e))
    # The RPC port closes about 0.8 s after session_close, but the process exits only after tr_sessionClose has flushed
    # its stop announces (up to its 15 s deadline). Do not report a daemon as stopped before it has exited: wait 25 s after
    # each session_close here; scripts/soak.sh and scripts/soak-long.sh cmd_stop then wait for the container exit (docker wait)
    # before the tracker is stopped. Exit times: FinishedAt - session_close_sent (printed by cmd_stop).
    for name, t in closed.items():
        time.sleep(max(0.0, t + 25 - time.time()))
    log("session_close sent to: %s; grace 25 s elapsed" % sorted(closed))
    STATE["phase"] = "finished"
    STATE["finished"] = True
    STATE["end_utc"] = time.strftime("%Y-%m-%dT%H:%M:%SZ", time.gmtime())
    write_counters()
    open(os.path.join(OUT, "DONE"), "w").write(STATE["end_utc"] + "\n")


WORKER_THREADS = []


def on_term(signum, frame):
    log("signal %d: stopping" % signum)
    stop.set()


def main():
    signal.signal(signal.SIGTERM, on_term)
    signal.signal(signal.SIGINT, on_term)
    log("soak driver start: %d s planned, %d torrents, %d workers" % (SECONDS, NTORRENTS, WORKERS))
    for name in DAEMONS:
        v = D(name).wait_ready(120)
        log("daemon %s (%s) ready, version %s" % (name, DAEMONS[name], v))
    tr = S.Tracker("tracker:6969")
    tr.wait_ready(60)
    STATE["phase"] = "payloads"
    write_counters()
    cat = make_catalog(NTORRENTS)
    t0 = time.time()
    for p in cat:
        PAYLOADS[p.name] = p.build()
    STATE["torrents"] = len(cat)
    log("payloads built: %d torrents, %.0f MiB total, %.0fs" % (len(cat), sum(p.total for p in cat) / MIB, time.time() - t0))
    STATE["phase"] = "seeding"
    write_counters()
    initial_seed(cat)
    log("initial seeding done (each torrent: one reference and one Rust anchor)")
    STATE["phase"] = "running"
    STATE["workload_start_utc"] = time.strftime("%Y-%m-%dT%H:%M:%SZ", time.gmtime())
    end = time.time() + SECONDS
    STATE["workload_end_utc"] = time.strftime("%Y-%m-%dT%H:%M:%SZ", time.gmtime(end))
    threads = [threading.Thread(target=poller, name="poller", daemon=True),
               threading.Thread(target=limits, name="limits", daemon=True)]
    for i in range(WORKERS):
        threads.append(threading.Thread(target=worker, args=(i,), name="worker%d" % i, daemon=True))
        WORKER_THREADS.append(threads[-1])
    for th in threads:
        th.start()
    while time.time() < end and not stop.is_set():
        stop.wait(5)
    log("workload time is up (or stopped): shutting down")
    stop.set()
    shutdown()
    with lock:
        tot = {k: sum(C[d][k] for d in DAEMONS) for k in ("downloads_ok", "downloads_failed", "crashes")}
    log("SOAK-END %s" % json.dumps(tot))


if __name__ == "__main__":
    try:
        main()
    except Exception:  # noqa: BLE001
        log("DRIVER-CRASH\n" + traceback.format_exc())
        stop.set()
        STATE["phase"] = "driver-crashed"
        write_counters()
        raise
