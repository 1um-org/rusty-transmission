"""Phase 4 U8: swarm scenarios part 3 (move, rename, verify, remove, queueing, speed limits, watch directory, blocklist).

Every scenario runs the same steps twice, once with a Rust daemon (rs1) and once with the C++ reference daemon (ref1) as the
daemon under test (DUT); the other side of every transfer is always the reference daemon ref2 (the peer). Each run is one
round of the scenario's result (`payload` = "<scenario>[<dut>]"). A round's `obs` is the dict of observations that must be
identical for both implementations (file listings, states, error messages, queue positions, ...); a final round
"<scenario>[compare]" checks them key by key. `info` holds numbers that are only reported (rates, timings).

Needs docker/swarm/compose.u8.yml (scripts/swarm.sh loads it for u8-* scenarios): the daemons' /cfg is mounted in the driver
at /cfgs/<daemon>, and u8-watch* restarts a daemon through the RPC session_close (restart: always).
"""
import http.server
import json
import os
import shutil
import socket
import threading
import time

from swarm import (CHECK, CHECK_WAIT, DL_WAIT, DOWNLOAD, MIB, SEED, SEED_WAIT, STOPPED, Payload, Rpc, RpcError, SwarmError,
                   TORRENT_FIELDS, file_sha256, log, now, scenario)

SNAME = {STOPPED: "stopped", CHECK_WAIT: "check_wait", CHECK: "check", DL_WAIT: "download_wait", DOWNLOAD: "download",
         SEED_WAIT: "seed_wait", SEED: "seed"}
CFG_ROOT = "/cfgs"

PAYLOADS = {
    # directory torrent, 4 files (nested dirs, non-ASCII name), 256 KiB pieces, about 15 MiB
    "mv": lambda: Payload("u8mv", [("a/one.bin", 6 * MIB + 123), ("a/b/two.bin", 5 * MIB + 7), ("three.bin", 4 * MIB),
                                   ("e/ünï.bin", 70001)], piece_kib=256),
    # verify: two files, 256 KiB pieces
    "vf": lambda: Payload("u8vf", [("v/a.bin", 8 * MIB), ("v/b.bin", 3 * MIB + 11)], piece_kib=256),
    # queue: three single-file torrents
    "q1": lambda: Payload("u8q1", [("u8q1.bin", 6 * MIB)]),
    "q2": lambda: Payload("u8q2", [("u8q2.bin", 6 * MIB)]),
    "q3": lambda: Payload("u8q3", [("u8q3.bin", 6 * MIB)]),
    # speed limits: one large single file that no limited transfer can finish
    "speed": lambda: Payload("u8speed", [("u8speed.bin", 160 * MIB)]),
    # watch / blocklist payloads
    "w1": lambda: Payload("u8w1", [("w1/a.bin", 1 * MIB + 5), ("w1/b.bin", 300001)]),
    "w2": lambda: Payload("u8w2", [("u8w2.bin", 500000)]),
    "w3": lambda: Payload("u8w3", [("u8w3.bin", 700000)]),
    "w4": lambda: Payload("u8w4", [("u8w4.bin", 400000)]),
    "bl": lambda: Payload("u8bl", [("u8bl.bin", 12 * MIB)]),
}


# ------------------------------------------------------------------------------------------------ helpers
def tree(base):
    """Sorted listing of everything below `base` (directories with a trailing slash), [] if it does not exist."""
    out = []
    for dp, dns, fns in os.walk(base):
        rel = os.path.relpath(dp, base)
        for n in dns:
            out.append(os.path.normpath(os.path.join(rel, n)) + "/")
        for n in fns:
            out.append(os.path.normpath(os.path.join(rel, n)))
    return sorted(out)


def ren_path(rel, ren):
    for o, n in ren:
        if rel == o or rel.startswith(o + "/"):
            rel = n + rel[len(o):]
    return rel


def verify_files(P, root, top=None, ren=()):
    """SHA-256 of every file of payload P below root/top (names changed by the rename list `ren`), no extra files."""
    top = top or P.top
    problems, expected = [], set()
    for rel, size in P.files:
        path = os.path.join(root, top) if P.single else os.path.join(root, top, ren_path(rel, ren))
        expected.add(os.path.normpath(path))
        if not os.path.isfile(path):
            problems.append("missing %s" % path)
        elif os.path.getsize(path) != size:
            problems.append("size %s: %d != %d" % (path, os.path.getsize(path), size))
        elif file_sha256(path) != P.sha[rel]:
            problems.append("sha256 mismatch %s" % path)
    base = os.path.join(root, top)
    found = set()
    if os.path.isdir(base):
        for d, _, fs in os.walk(base):
            found |= {os.path.normpath(os.path.join(d, f)) for f in fs}
    elif os.path.exists(base):
        found.add(os.path.normpath(base))
    for extra in sorted(found - expected):
        problems.append("unexpected file %s" % extra)
    return problems


def install_at(P, d, sub):
    """Copy payload P into <d's /dl>/<sub>/ (like a user placing the data there)."""
    dst = os.path.join(d.dl, sub)
    os.makedirs(dst, exist_ok=True)
    src = os.path.join(P.dir, P.top)
    if os.path.isdir(src):
        shutil.copytree(src, os.path.join(dst, P.top))
    else:
        shutil.copy2(src, os.path.join(dst, P.top))


def tget(d, ih, fields):
    t = d.get(ih, fields)
    if t is None:
        raise SwarmError("%s: torrent %s vanished" % (d.name, ih[:12]))
    return t


class Case:
    """One run of a scenario body with one DUT: checks, observations (compared), info (reported)."""

    def __init__(self, sw, name, dut, peer):
        self.dut, self.peer = sw[dut], sw[peer]
        self.name = name
        self.res = {"payload": "%s[%s]" % (name, dut), "total_bytes": 0, "seeders": [], "leechers": [], "checks": [],
                    "obs": {}, "info": {}, "dut": dut, "kind": self.dut.kind}
        self.sw = sw

    def check(self, name, ok, detail=""):
        self.res["checks"].append([name, bool(ok), detail])
        if not ok:
            log("CHECK FAILED [%s] %s: %s" % (self.dut.name, name, detail))
        return bool(ok)

    def obs(self, key, value):
        self.res["obs"][key] = value
        log("[%s] obs %s = %s" % (self.dut.name, key, json.dumps(value, ensure_ascii=False)[:300]))

    def info(self, key, value):
        self.res["info"][key] = value
        log("[%s] info %s = %s" % (self.dut.name, key, json.dumps(value, ensure_ascii=False)[:300]))

    def say(self, msg):
        log("[%s] %s" % (self.dut.name, msg))

    # ---- common steps
    def seed(self, d, P, subdir=None, wait=60):
        """Put P's data in d's /dl (or /dl/<subdir>), add the torrent, wait until it is seeding with all data valid."""
        if subdir:
            install_at(P, d, subdir)
        else:
            P.install(d)
        ih = d.add(metainfo=P.metainfo, download_dir="/dl/" + subdir if subdir else "/dl")

        def seeding():
            t = d.get(ih)
            return t if t and t["status"] in (SEED, SEED_WAIT) and t["percent_done"] == 1 else None
        t = d.wait_until(seeding, wait, "seeding after verify")
        self.check("%s seeds %s with all data valid" % (d.name, P.name), t["have_valid"] == P.total and t["error"] == 0,
                   "have_valid=%s total=%s error=%s %s" % (t["have_valid"], P.total, t["error"], t["error_string"]))
        return ih

    def peer_seed(self, P, limit_kbps=None):
        ih = self.seed(self.peer, P)
        if limit_kbps:
            self.peer.session_set(speed_limit_up=limit_kbps, speed_limit_up_enabled=True)
        self.sw.tracker.wait_seeders(ih, 1, 30)
        return ih

    def wait_have(self, d, ih, lo, hi=None, deadline=90):
        def pred():
            t = tget(d, ih, ["have_valid", "percent_done", "error", "error_string", "size_when_done"])
            if t["error"]:
                raise SwarmError("%s: torrent error %s %s" % (d.name, t["error"], t["error_string"]))
            if hi is not None and t["have_valid"] > hi:
                raise SwarmError("%s: have_valid %d already above %d (transfer too fast for the test)" % (d.name, t["have_valid"], hi))
            return t if t["have_valid"] >= lo else None
        return d.wait_until(pred, deadline, "have_valid >= %d" % lo, poll=0.2)

    def wait_complete(self, d, ih, deadline=120):
        def pred():
            t = tget(d, ih, ["percent_done", "left_until_done", "error", "error_string", "status"])
            if t["error"]:
                raise SwarmError("%s: torrent error %s %s" % (d.name, t["error"], t["error_string"]))
            return t if t["percent_done"] == 1 and t["left_until_done"] == 0 else None
        return d.wait_until(pred, deadline, "complete", poll=0.25)

    def wait_settled(self, d, ih, deadline=40):
        """Until the torrent is neither waiting for a check nor checking."""
        def pred():
            t = tget(d, ih, ["status", "error", "percent_done", "left_until_done", "have_valid"])
            return t if t["status"] not in (CHECK_WAIT, CHECK) else None
        return d.wait_until(pred, deadline, "check finished", poll=0.25)

    def peer_leech(self, P, deadline=120, top=None, ren=()):
        """The peer downloads P (original names) from whoever has it; verified against the source."""
        pih = self.peer.add(metainfo=P.metainfo)
        self.wait_complete(self.peer, pih, deadline)
        probs = verify_files(P, self.peer.dl)
        self.check("peer downloaded %s intact" % P.name, not probs, "; ".join(probs[:4]))
        return pih

    def reset(self):
        for d in (self.dut, self.peer):
            d.clear()
        time.sleep(0.5)


def reset_all(sw):
    sw.clear()
    sw.baseline(utp=False, alt_speed_enabled=False, download_queue_enabled=False, download_queue_size=5,
                seed_queue_enabled=False, seed_queue_size=10, blocklist_enabled=False, queue_stalled_enabled=False,
                incomplete_dir_enabled=False, speed_limit_down=100, speed_limit_up=100, alt_speed_down=50, alt_speed_up=50)
    time.sleep(0.5)


def run_pair(sw, name, body, duts=("rs1", "ref1"), peer="ref2"):
    """Run `body(case)` for every DUT (Rust first), then a comparison round of the observations."""
    rounds = []
    for dut in duts:
        t0 = now()
        c = Case(sw, name, dut, peer)
        c.say("=== %s" % name)
        try:
            reset_all(sw)
            body(c)
        except Exception as e:  # noqa: BLE001 - any failure is a failed round with its text
            c.check("case completed", False, "%s: %s" % (type(e).__name__, e))
        finally:
            try:
                c.reset()
            except Exception as e:  # noqa: BLE001
                log("cleanup after %s[%s]: %s" % (name, dut, e))
        c.res["secs"] = round(now() - t0, 1)
        c.res["ok"] = bool(c.res["checks"]) and all(x[1] for x in c.res["checks"])
        rounds.append(c.res)
    if len(rounds) == 2:
        a, b = rounds
        cmp = {"payload": "%s[compare]" % name, "total_bytes": 0, "seeders": [], "leechers": [], "checks": [], "obs": {}}
        keys = sorted(set(a["obs"]) | set(b["obs"]))
        for k in keys:
            va, vb = a["obs"].get(k, "<missing>"), b["obs"].get(k, "<missing>")
            ok = va == vb
            cmp["checks"].append(["obs %s: %s == %s" % (k, a["dut"], b["dut"]), ok,
                                  "" if ok else "%s: %s  |  %s: %s" % (a["dut"], json.dumps(va, ensure_ascii=False),
                                                                      b["dut"], json.dumps(vb, ensure_ascii=False))])
            if not ok:
                log("OBS DIFFERS %s: %s=%s %s=%s" % (k, a["dut"], json.dumps(va, ensure_ascii=False), b["dut"], json.dumps(vb, ensure_ascii=False)))
        for k in sorted(a.get("rates", {})):
            ra, rb = a["rates"][k]["ratio"], b.get("rates", {}).get(k, {}).get("ratio")
            aa, ab = a["rates"][k].get("aligned"), b.get("rates", {}).get(k, {}).get("aligned")
            ok = rb is not None and abs(ra - rb) <= 0.05 and aa is True and ab is True
            cmp["checks"].append(["rate %s: |%s - %s| <= 0.05 (measured/limit), both aligned" % (k, a["dut"], b["dut"]), ok,
                                  "%s vs %s  aligned %s/%s%s" % (ra, rb, aa, ab, "" if aa and ab else "  FALLBACK: not comparable")])
        if not keys and not a.get("rates"):
            cmp["checks"].append(["observations present", False, "no observations recorded"])
        cmp["ok"] = all(x[1] for x in cmp["checks"])
        rounds.append(cmp)
    return rounds


def state(t):
    return {"status": SNAME.get(t["status"], t["status"]), "error": t["error"], "percent_done": t["percent_done"],
            "download_dir": t.get("download_dir")}


# ================================================================================================ move
def body_move(c):
    sw, d, peer = c.sw, c.dut, c.peer
    P = sw.payload(PAYLOADS["mv"]())

    def set_location(ih, new, move):
        d.call("torrent_set_location", {"ids": [ih], "location": new, "move": move})
        d.wait_until(lambda: tget(d, ih, ["download_dir"])["download_dir"] == new, 30, "download_dir == %s" % new)

    # A: seeding, move=true; the torrent keeps seeding from the new place (real peer leeches from it)
    c.say("A: seeding, move=true")
    ih = c.seed(d, P)
    set_location(ih, "/dl/moved-a", True)
    time.sleep(2)
    c.wait_settled(d, ih)
    t = tget(d, ih, TORRENT_FIELDS)
    probs = verify_files(P, os.path.join(d.dl, "moved-a"))
    c.check("A: data at the new location, sha256 equal", not probs, "; ".join(probs[:4]))
    c.obs("A.outside_new", [x for x in tree(d.dl) if x != "moved-a/" and not x.startswith("moved-a/")])
    c.obs("A.new_listing", tree(os.path.join(d.dl, "moved-a")))
    c.obs("A.state", state(t))
    c.sw.tracker.wait_seeders(ih, 1, 30)
    c.peer_leech(P)
    up = tget(d, ih, ["uploaded_ever"])["uploaded_ever"]
    c.check("A: DUT uploaded to the peer after the move", up > 0, "uploaded_ever=%s" % up)
    c.reset()

    # B: seeding, move=false, the user has put the data in the new place
    c.say("B: seeding, move=false, data placed by hand")
    ih = c.seed(d, P)
    shutil.copytree(os.path.join(d.dl, P.top), os.path.join(d.dl, "moved-b", P.top))
    set_location(ih, "/dl/moved-b", False)
    time.sleep(2)
    t = c.wait_settled(d, ih)
    t = tget(d, ih, TORRENT_FIELDS)
    c.obs("B.state", state(t))
    c.obs("B.have_valid_eq_total", t["have_valid"] == P.total)
    c.obs("B.old_listing", tree(os.path.join(d.dl, P.top)))
    c.obs("B.new_listing", tree(os.path.join(d.dl, "moved-b")))
    c.peer_leech(P)
    c.reset()

    # B2: seeding, move=false to a place without data
    c.say("B2: seeding, move=false, empty new location")
    ih = c.seed(d, P)
    set_location(ih, "/dl/moved-b2", False)
    time.sleep(3)
    t = c.wait_settled(d, ih)
    time.sleep(2)
    t = tget(d, ih, TORRENT_FIELDS)
    c.obs("B2.state", state(t))
    c.obs("B2.have_valid", t["have_valid"])
    c.obs("B2.old_listing", tree(os.path.join(d.dl, P.top)))
    c.obs("B2.new_listing", tree(os.path.join(d.dl, "moved-b2")))
    c.reset()

    # C: downloading, move=true; D: downloading, move=false
    for label, move in (("C", True), ("D", False)):
        c.say("%s: downloading, move=%s" % (label, move))
        c.peer_seed(P, 1000)
        ih = d.add(metainfo=P.metainfo)
        c.wait_have(d, ih, 3 * MIB, hi=int(P.total * 0.7))
        sub = "moved-" + label.lower()
        set_location(ih, "/dl/" + sub, move)
        t = tget(d, ih, ["have_valid", "status", "percent_done"])
        c.obs("%s.have_valid_after_move_bucket" % label, "kept" if t["have_valid"] >= 2 * MIB else "dropped")
        c.info("%s.have_valid_right_after" % label, t["have_valid"])
        c.wait_complete(d, ih, 150)
        time.sleep(2)
        t = tget(d, ih, TORRENT_FIELDS)
        probs = verify_files(P, os.path.join(d.dl, sub))
        if move:
            c.check("%s: data complete at the new location, sha256 equal" % label, not probs, "; ".join(probs[:4]))
        else:
            c.obs("%s.new_location_files_complete_and_equal" % label, not probs)
            c.info("%s.problems" % label, probs[:4])
        c.obs("%s.state" % label, state(t))
        c.obs("%s.new_listing" % label, tree(os.path.join(d.dl, sub)))
        c.obs("%s.outside_new" % label, [x for x in tree(d.dl) if x != sub + "/" and not x.startswith(sub + "/")])
        c.info("%s.downloaded_ever" % label, t["downloaded_ever"])
        c.reset()


@scenario("u8-move", "torrent-set-location move true/false while seeding and downloading, Rust vs reference (U8)")
def u8_move(sw):
    return run_pair(sw, "u8-move", body_move)


# ================================================================================================ rename
RENAMES = [("a/one.bin", "one-renamed.bin"), ("a/b", "bee")]


def rename(d, ih, path, name):
    r = d.call("torrent_rename_path", {"ids": [ih], "path": path, "name": name})
    return {k: r.get(k) for k in ("path", "name")}


def body_rename(c):
    sw, d, peer = c.sw, c.dut, c.peer
    P = sw.payload(PAYLOADS["mv"]())
    top2 = "u8mv-new"

    # A: complete, seeding
    c.say("A: rename on a complete torrent")
    ih = c.seed(d, P)
    c.obs("A.r_file", rename(d, ih, P.top + "/a/one.bin", "one-renamed.bin"))
    c.obs("A.listing_after_file", tree(os.path.join(d.dl, P.top)))
    c.obs("A.r_dir", rename(d, ih, P.top + "/a/b", "bee"))
    c.obs("A.listing_after_dir", tree(os.path.join(d.dl, P.top)))
    c.obs("A.r_top", rename(d, ih, P.top, top2))
    c.obs("A.listing_root", tree(d.dl))
    t = tget(d, ih, ["name", "files", "status", "error", "percent_done"])
    c.obs("A.torrent_name", t["name"])
    c.obs("A.file_names", [f["name"] for f in t["files"]])
    c.obs("A.state", {"status": SNAME[t["status"]], "error": t["error"], "percent_done": t["percent_done"]})
    for i, (path, name) in enumerate([("nope", "x"), (top2 + "/a", "b/c"), (top2 + "/a", ".."), (top2 + "/a", "e"),
                                      (top2 + "/a", ""), (top2 + "/nope", "x")]):
        try:
            r = rename(d, ih, path, name)
            c.obs("A.err%d(%s->%s)" % (i, path, name), {"ok": r})
        except RpcError as e:
            c.obs("A.err%d(%s->%s)" % (i, path, name), {"error": e.err.get("message") if isinstance(e.err, dict) else str(e.err),
                                                       "code": e.err.get("code") if isinstance(e.err, dict) else None,
                                                       "detail": (e.err.get("data") or {}).get("error_string") if isinstance(e.err, dict) else None})
    probs = verify_files(P, d.dl, top2, [("a/one.bin", "a/one-renamed.bin"), ("a/b", "a/bee")])
    c.check("A: renamed files on disk, content intact (sha256)", not probs, "; ".join(probs[:4]))
    d.action("torrent_verify", ih)
    time.sleep(1)
    t = c.wait_settled(d, ih)
    t = tget(d, ih, ["have_valid", "percent_done", "status", "error"])
    c.check("A: verify after the renames finds everything", t["have_valid"] == P.total and t["percent_done"] == 1, "have_valid=%s" % t["have_valid"])
    c.obs("A.after_verify", {"status": SNAME[t["status"]], "error": t["error"], "pd": t["percent_done"]})
    sw.tracker.wait_seeders(ih, 1, 30)
    c.peer_leech(P)
    c.reset()

    # B: renaming a partial download (file, then top dir), then it continues
    c.say("B: rename while downloading")
    c.peer_seed(P, 1000)
    ih = d.add(metainfo=P.metainfo)
    c.wait_have(d, ih, 6 * MIB, hi=int(P.total * 0.85))   # more than the 4 MiB write cache: files exist on disk
    c.obs("B.r_file", rename(d, ih, P.top + "/a/one.bin", "one-renamed.bin"))
    mid = tree(os.path.join(d.dl, P.top))
    c.info("B.mid_listing", mid)
    c.check("B: renamed partial file exists under the new name", any(x.startswith("a/one-renamed.bin") for x in mid), str(mid))
    c.check("B: no file left under the old name", not any(x.startswith("a/one.bin") for x in mid), str(mid))
    c.obs("B.r_top", rename(d, ih, P.top, top2))
    c.obs("B.root_after_top", [x for x in tree(d.dl) if "/" not in x.rstrip("/")])
    c.wait_complete(d, ih, 150)
    time.sleep(2)
    t = tget(d, ih, TORRENT_FIELDS)
    probs = verify_files(P, d.dl, top2, [("a/one.bin", "a/one-renamed.bin")])
    c.check("B: finished download under the new names, sha256 equal", not probs, "; ".join(probs[:4]))
    c.obs("B.final_listing", tree(os.path.join(d.dl, top2)))
    c.obs("B.state", state(t))
    d.action("torrent_verify", ih)
    time.sleep(1)
    c.wait_settled(d, ih)
    t = tget(d, ih, ["have_valid", "percent_done"])
    c.check("B: verify after finishing finds everything", t["have_valid"] == P.total, "have_valid=%s" % t["have_valid"])
    c.reset()

    # C: renaming before any data has arrived (added paused), then start
    c.say("C: rename before the download starts")
    c.peer_seed(P, 2000)
    ih = d.add(metainfo=P.metainfo, paused=True)
    time.sleep(1)
    c.obs("C.r_file", rename(d, ih, P.top + "/three.bin", "tres.bin"))
    c.obs("C.r_top", rename(d, ih, P.top, top2))
    d.action("torrent_start", ih)
    c.wait_complete(d, ih, 150)
    probs = verify_files(P, d.dl, top2, [("three.bin", "tres.bin")])
    c.check("C: download completed under the new names, sha256 equal", not probs, "; ".join(probs[:4]))
    c.obs("C.final_listing", tree(d.dl))


@scenario("u8-rename", "torrent-rename-path of a file and of the top dir, complete and partial, Rust vs reference (U8)")
def u8_rename(sw):
    return run_pair(sw, "u8-rename", body_rename)


# ================================================================================================ verify
def corrupt(path, offset):
    with open(path, "r+b") as f:
        f.seek(offset)
        b = f.read(1)
        f.seek(offset)
        f.write(bytes([b[0] ^ 0xFF]))


def body_verify(c):
    sw, d, peer = c.sw, c.dut, c.peer
    P = sw.payload(PAYLOADS["vf"]())
    piece = 262144
    # Both seed; then bytes of the DUT's files are damaged, torrent-verify finds the bad pieces, and the DUT re-downloads
    # them from the peer.
    for label, damage in (("A", "bytes"), ("B", "delete")):
        c.say("%s: seeding, damage = %s" % (label, damage))
        ih = c.seed(d, P)
        c.peer_seed(P)
        time.sleep(1)
        fa = os.path.join(d.dl, P.top, "v", "a.bin")
        fb = os.path.join(d.dl, P.top, "v", "b.bin")
        if damage == "bytes":
            corrupt(fa, 12345)
            corrupt(fb, 1000000)
            want_bad = 2 * piece
        else:
            os.remove(fb)
            want_bad = P.total - 8 * MIB       # all of b.bin
        # (piece boundaries: a.bin is 8 MiB = 32 pieces; b.bin starts on a piece boundary, so a bad b.bin is exactly its pieces)
        d.action("torrent_verify", ih)
        t = c.wait_settled(d, ih, 60)
        time.sleep(0.5)
        t = tget(d, ih, ["have_valid", "left_until_done", "percent_done", "status", "error", "corrupt_ever", "downloaded_ever"])
        c.check("%s: verify detected the damage (percent_done < 1)" % label, t["percent_done"] < 1, "percent_done=%s" % t["percent_done"])
        c.check("%s: bad data size as expected" % label, t["left_until_done"] == want_bad, "left_until_done=%s want %s" % (t["left_until_done"], want_bad))
        c.obs("%s.after_verify" % label, {"left_until_done": t["left_until_done"], "have_valid": t["have_valid"],
                                          "status_is_downloading_state": t["status"] in (DOWNLOAD, DL_WAIT), "error": t["error"]})
        base_dl = t["downloaded_ever"]
        try:
            d.action("torrent_reannounce", ih)
        except RpcError as e:
            c.info("%s.reannounce_error" % label, str(e))
        c.wait_complete(d, ih, 120)
        t = tget(d, ih, TORRENT_FIELDS)
        probs = verify_files(P, d.dl)
        c.check("%s: re-downloaded, final hashes equal to the source" % label, not probs, "; ".join(probs[:4]))
        c.obs("%s.final" % label, {"have_valid_eq_total": t["have_valid"] == P.total, "error": t["error"], "corrupt_ever": t["corrupt_ever"],
                                   "downloaded_since_verify": t["downloaded_ever"] - base_dl})
        c.obs("%s.final_listing" % label, tree(d.dl))
        c.reset()


@scenario("u8-verify", "damage completed data on disk, torrent-verify, bad pieces re-downloaded from a peer, Rust vs reference (U8)")
def u8_verify(sw):
    return run_pair(sw, "u8-verify", body_verify)


# ================================================================================================ remove
def peers_of(d, ih):
    return [p["address"] for p in (tget(d, ih, ["peers"])["peers"] or [])]


def body_remove(c):
    sw, d, peer = c.sw, c.dut, c.peer
    P = sw.payload(PAYLOADS["mv"]())
    cfgd = os.path.join(CFG_ROOT, d.name)

    def cfg_files(ih):
        out = []
        for sub in ("torrents", "resume"):
            p = os.path.join(cfgd, sub)
            if os.path.isdir(p):
                out += [sub + "/" + f for f in os.listdir(p) if f.startswith(ih[:16]) or ih[:16] in f]
        return sorted(out)

    for label, role, delete in (("R1", "leech", False), ("R2", "leech", True), ("R3", "seed", False), ("R4", "seed", True)):
        c.say("%s: DUT %s, remove delete_local_data=%s" % (label, "downloading" if role == "leech" else "seeding to the peer", delete))
        if role == "leech":
            pih = c.peer_seed(P, 1000)
            ih = d.add(metainfo=P.metainfo)
            c.wait_have(d, ih, 3 * MIB, hi=int(P.total * 0.7))
            watcher, wih = peer, pih
        else:
            ih = c.seed(d, P)
            sw.tracker.wait_seeders(ih, 1, 30)
            peer.session_set(speed_limit_down=1000, speed_limit_down_enabled=True)
            wih = peer.add(metainfo=P.metainfo)
            c.wait_have(peer, wih, 2 * MIB, hi=int(P.total * 0.7))
            watcher = peer
        before_cfg = cfg_files(ih)
        c.obs("%s.cfg_files_before" % label, [x.split(".")[-1] for x in before_cfg])
        seen = d.ip in peers_of(watcher, wih)
        c.check("%s: peer and DUT are connected before the removal" % label, seen, "peers of the other side: %s" % peers_of(watcher, wih))
        d.remove(ih, delete)
        time.sleep(0.5)
        left = d.get_all(["id"])
        c.obs("%s.torrents_left" % label, len(left))
        # the peer must lose the connection to the DUT
        try:
            watcher.wait_until(lambda: d.ip not in peers_of(watcher, wih), 20, "peer drops the DUT")
            dropped = True
        except SwarmError as e:
            dropped = False
            c.info("%s.drop_error" % label, str(e))
        c.obs("%s.peer_disconnected_within_20s" % label, dropped)
        c.obs("%s.dut_dl_listing" % label, sorted(set(x.replace(".part", "") for x in tree(d.dl))))
        if role == "seed" and not delete:
            probs = verify_files(P, d.dl)
            c.check("%s: data kept intact after remove without delete" % label, not probs, "; ".join(probs[:3]))
        if delete:
            c.check("%s: no payload files left after remove with delete" % label, not any(not x.endswith("/") for x in tree(d.dl)),
                    str(tree(d.dl)))
        c.obs("%s.cfg_files_after" % label, cfg_files(ih))
        # the peer no longer receives data
        b0 = tget(watcher, wih, ["downloaded_ever"])["downloaded_ever"] if role == "seed" else None
        if role == "seed":
            time.sleep(6)
            b1 = tget(watcher, wih, ["downloaded_ever"])["downloaded_ever"]
            c.obs("%s.peer_got_nothing_after_remove" % label, b1 == b0)
        c.reset()


@scenario("u8-remove", "torrent-remove with and without delete-local-data while downloading and seeding, Rust vs reference (U8)")
def u8_remove(sw):
    return run_pair(sw, "u8-remove", body_remove)


# ================================================================================================ queue
def ordered_pos(d, ihs):
    return [tget(d, ih, ["queue_position"])["queue_position"] for ih in ihs]


def snapshot(d, ihs, fields):
    """HK-21b: all torrents of ihs in ONE torrent-get (one session-thread pass: a consistent snapshot), in ihs order."""
    res = d.call("torrent_get", {"ids": list(ihs), "fields": list(fields) + ["hash_string"], "format": "objects"})
    by = {t["hash_string"]: t for t in res.get("torrents", [])}
    out = []
    for ih in ihs:
        if ih not in by:
            raise SwarmError("%s: torrent %s vanished" % (d.name, ih[:12]))
        out.append(by[ih])
    return out


def monitor(c, d, ihs, labels, deadline, want_all_done=True, trace=None):
    """Poll until every torrent in ihs is complete; returns (completion order of labels, max torrents downloading at once).
    HK-21b: one torrent-get per poll for all torrents, so the count is of one instant (no false overlap at a hand-over).
    trace (optional list): gets (time, statuses) whenever the status list changes, for logging."""
    order, max_dl, t0, last = [], 0, now(), None
    while len(order) < len(ihs):
        n = 0
        snap = snapshot(d, ihs, ["status", "percent_done", "left_until_done", "error", "error_string"])
        for t, lab in zip(snap, labels):
            if t["error"]:
                raise SwarmError("%s torrent error %s %s" % (lab, t["error"], t["error_string"]))
            if t["status"] == DOWNLOAD:
                n += 1
            if t["percent_done"] == 1 and lab not in order:
                order.append(lab)
        if trace is not None:
            st = [SNAME.get(t["status"], t["status"]) for t in snap]
            if st != last:
                trace.append((round(now() - t0, 2), st))
                last = st
        max_dl = max(max_dl, n)
        if now() - t0 > deadline:
            raise SwarmError("queue run: deadline %ss, done so far %s" % (deadline, order))
        time.sleep(0.2)
    return order, max_dl


def settle_queue(c, d, ihs, polls=5, deadline=30):
    """HK-21: wait until the download queue has settled, before a check reads which queued torrent started. Settled = the status
    list of ihs identical for `polls` consecutive polls (0.2 s apart) AND exactly one torrent downloading and all the others
    download_wait (queue size 1). It never decides the order: whatever order is stable is what the caller then reads and
    compares. A queue that does not settle within `deadline` s is read as it is (logged), so a real fault still shows."""
    t0, last, same, max_dl = now(), None, 0, 0
    while True:
        st = [t["status"] for t in snapshot(d, ihs, ["status"])]
        max_dl = max(max_dl, st.count(DOWNLOAD))
        ok = st.count(DOWNLOAD) == 1 and st.count(DL_WAIT) == len(st) - 1
        same = same + 1 if (ok and st == last) else (1 if ok else 0)
        last = st
        if same >= polls or now() - t0 > deadline:
            if same < polls:
                c.info("settle_queue", "not settled after %ss: %s" % (deadline, [SNAME.get(x, x) for x in st]))
            if max_dl > 1:   # HK-21b: the add/settle window is not in monitor; report (info only, not compared) what it saw
                c.info("settle_queue.max_downloading_seen", max_dl)
            return max_dl
        time.sleep(0.2)


def wait_checked(d, ih, deadline=30, c=None):
    """HK-21: wait until torrent ih has left check_wait/check (its verification is done), so that the next torrent is added
    behind it. Under load the verification of an earlier torrent can end after that of a later one; the daemon then
    starts the later one first (a stable state, also in the reference), which no settle wait can undo. The caller still
    expects the first-added torrent to be the one that starts.
    HK-21b: does not return before verification was seen (check_wait/check seen at least once) or the torrent is already
    queued/downloading; a torrent that never shows a check state (a stopped one that was not verified) returns after 5 s.
    A timeout is logged through c.info (when c is given); the state is then read as it is."""
    t0, seen = now(), False
    while True:
        st = tget(d, ih, ["status"])["status"]
        if st in (CHECK_WAIT, CHECK):
            seen = True
        elif seen or st in (DOWNLOAD, DL_WAIT) or now() - t0 > 5:
            return
        if now() - t0 > deadline:
            if c is not None:
                c.info("wait_checked", "%s still checking after %ss" % (ih[:12], deadline))
            return
        time.sleep(0.1)


def body_queue(c):
    sw, d, peer = c.sw, c.dut, c.peer
    Ps = [sw.payload(PAYLOADS[k]()) for k in ("q1", "q2", "q3")]
    L = ["Q1", "Q2", "Q3"]

    def peer_all():
        for P in Ps:
            c.peer_seed(P, None)
        peer.session_set(speed_limit_up=1500, speed_limit_up_enabled=True)

    # A: download queue size 1, three torrents, completion in queue order, never two at a time
    c.say("A: download-queue-size 1")
    peer_all()
    d.session_set(download_queue_enabled=True, download_queue_size=1)
    ihs = []
    for P in Ps:
        ihs.append(d.add(metainfo=P.metainfo))
        wait_checked(d, ihs[-1], c=c)
    settle_queue(c, d, ihs)
    c.obs("A.positions_initial", ordered_pos(d, ihs))
    st = [SNAME[tget(d, ih, ["status"])["status"]] for ih in ihs]
    c.obs("A.statuses_initial", st)
    order, max_dl = monitor(c, d, ihs, L, 150)
    c.obs("A.completion_order", order)
    c.obs("A.max_downloading_at_once", max_dl)
    c.check("A: never more than one torrent downloading", max_dl <= 1, "max=%d" % max_dl)
    for P in Ps:
        probs = verify_files(P, d.dl)
        c.check("A: %s intact" % P.name, not probs, "; ".join(probs[:3]))
    c.reset()

    # B: queue-move-* on paused torrents, then start all: they run in queue order
    c.say("B: queue-move-top/up/down/bottom, then start")
    peer_all()
    d.session_set(download_queue_enabled=True, download_queue_size=1)
    ihs = [d.add(metainfo=P.metainfo, paused=True) for P in Ps]
    c.obs("B.pos0", ordered_pos(d, ihs))
    steps = [("queue_move_down", 0), ("queue_move_bottom", 1), ("queue_move_up", 1), ("queue_move_top", 2), ("queue_move_up", 2),
             ("queue_move_down", 2)]
    for i, (m, k) in enumerate(steps):
        d.call(m, {"ids": [ihs[k]]})
        c.obs("B.pos_after_%d_%s_%s" % (i + 1, m, L[k]), ordered_pos(d, ihs))
    # HK-21: verify the paused torrents first (they stay stopped) and wait for it, so that the start below does not race the
    # verifications: under load the later torrent could finish checking first and take the only download slot
    for ih in ihs:
        d.action("torrent_verify", ih)
    time.sleep(1)
    for ih in ihs:
        wait_checked(d, ih, c=c)
    d.call("torrent_start", {"ids": ihs})
    time.sleep(1)
    settle_queue(c, d, ihs)
    c.obs("B.statuses_after_start", [SNAME[tget(d, ih, ["status"])["status"]] for ih in ihs])
    expect_order = [L[i] for i in sorted(range(3), key=lambda i: ordered_pos(d, ihs)[i])]
    order, max_dl = monitor(c, d, ihs, L, 150)
    c.obs("B.completion_order", order)
    c.check("B: torrents completed in queue order", order == expect_order, "order=%s expected=%s" % (order, expect_order))
    c.obs("B.max_downloading_at_once", max_dl)
    c.reset()

    # C: queue_move_top of a waiting torrent while another downloads; the waiting one goes next
    c.say("C: queue-move-top while the first downloads")
    peer_all()
    d.session_set(download_queue_enabled=True, download_queue_size=1)
    ihs = []
    for P in Ps:
        ihs.append(d.add(metainfo=P.metainfo))
        wait_checked(d, ihs[-1], c=c)
    d.call("queue_move_top", {"ids": [ihs[2]]})
    settle_queue(c, d, ihs)
    c.obs("C.positions", ordered_pos(d, ihs))
    c.obs("C.statuses", [SNAME[tget(d, ih, ["status"])["status"]] for ih in ihs])
    order, max_dl = monitor(c, d, ihs, L, 150)
    c.obs("C.completion_order", order)
    c.obs("C.max_downloading_at_once", max_dl)
    c.reset()

    # D: torrent-start-now ignores the queue
    c.say("D: torrent-start-now")
    peer_all()
    d.session_set(download_queue_enabled=True, download_queue_size=1)
    ihs = []
    for i in (0, 1):
        ihs.append(d.add(metainfo=Ps[i].metainfo))
        wait_checked(d, ihs[-1], c=c)
    time.sleep(1)
    settle_queue(c, d, ihs)
    c.obs("D.statuses_before", [SNAME[tget(d, ih, ["status"])["status"]] for ih in ihs])
    d.call("torrent_start_now", {"ids": [ihs[1]]})
    try:
        d.wait_until(lambda: all(tget(d, ih, ["status"])["status"] == DOWNLOAD for ih in ihs), 15, "both downloading")
        both = True
    except SwarmError:
        both = False
    c.obs("D.both_downloading_after_start_now", both)
    order, max_dl = monitor(c, d, ihs, L[:2], 150)
    c.obs("D.max_downloading_at_once", max_dl)
    c.reset()

    # E: seed queue size 1: one seeds, the others wait; a queued torrent does not serve the peer
    c.say("E: seed-queue-size 1")
    d.session_set(seed_queue_enabled=True, seed_queue_size=1)
    ihs = []
    for P in Ps:
        P.install(d)
        ih = d.add(metainfo=P.metainfo)
        d.wait_until(lambda ih=ih: tget(d, ih, ["status", "percent_done"])["status"] in (SEED, SEED_WAIT), 40, "seed or seed_wait")
        ihs.append(ih)
    time.sleep(2)
    c.obs("E.positions", ordered_pos(d, ihs))
    c.obs("E.statuses", [SNAME[tget(d, ih, ["status"])["status"]] for ih in ihs])
    pih = [peer.add(metainfo=Ps[i].metainfo) for i in (0, 1)]
    sw.tracker.admin(interval=5, min_interval=5)
    try:
        c.wait_complete(peer, pih[0], 90)
        c.obs("E.running_seed_served_peer", True)
    except SwarmError as e:
        c.obs("E.running_seed_served_peer", False)
        c.info("E.serve_error", str(e))
    time.sleep(8)
    got = tget(peer, pih[1], ["downloaded_ever", "peers_connected"])
    c.obs("E.queued_seed_served_bytes", got["downloaded_ever"])
    d.action("torrent_stop", ihs[0])
    time.sleep(2)
    c.obs("E.statuses_after_stop_first", [SNAME[tget(d, ih, ["status"])["status"]] for ih in ihs])
    d.call("queue_move_top", {"ids": [ihs[2]]})
    d.action("torrent_stop", ihs[1])
    time.sleep(2)
    c.obs("E.statuses_after_movetop_third_stop_second", [SNAME[tget(d, ih, ["status"])["status"]] for ih in ihs])
    c.obs("E.positions_end", ordered_pos(d, ihs))
    sw.tracker.admin(interval=20, min_interval=10)


@scenario("u8-queue", "download-queue-size 1 with 3 torrents, queue-move-*, start-now, seed queue, Rust vs reference (U8)")
def u8_queue(sw):
    return run_pair(sw, "u8-queue", body_queue)


def body_queue_verify_race(c):
    """HK-21b: the ORIGINAL (pre-HK-21) flow of u8-queue A and B: torrents added with no verification wait, start-all while
    verification may still be pending. Invariants that hold on both daemons are asserted (queue size 1: at most one
    downloading in any single snapshot; every torrent completes; once verification is done the rest run in queue-position
    order). Which torrent starts first is racy on both (the reference flips too): recorded with c.info, never asserted."""
    d, peer = c.dut, c.peer
    Ps = [c.sw.payload(PAYLOADS[k]()) for k in ("q1", "q2", "q3")]
    L = ["Q1", "Q2", "Q3"]
    def peer_all():
        for P in Ps:
            c.peer_seed(P, None)
        peer.session_set(speed_limit_up=1500, speed_limit_up_enabled=True)

    def run(tag, ihs, trace0):
        pos = ordered_pos(d, ihs)
        trace = []
        order, max_dl = monitor(c, d, ihs, L, 150, trace=trace)
        first = next((st for _, st in trace if DOWNLOAD_N in st), None)
        c.info("%s.positions_at_start" % tag, pos)
        c.info("%s.first_snapshot_statuses" % tag, trace0)
        c.info("%s.first_download_snapshot" % tag, first)
        c.info("%s.first_started" % tag, order[0] if order else None)
        c.info("%s.status_trace" % tag, trace[:12])
        c.info("%s.max_downloading_at_once" % tag, max_dl)
        c.check("%s: at most one torrent downloading in any snapshot" % tag, max_dl <= 1, "max=%d trace=%s" % (max_dl, trace[:12]))
        c.check("%s: every torrent completed" % tag, sorted(order) == sorted(L), "order=%s" % order)
        c.obs("%s.all_completed_and_single_download" % tag, sorted(order) == sorted(L) and max_dl <= 1)   # the compared invariant
        rest = [L[i] for i in sorted(range(3), key=lambda i: pos[i]) if L[i] != order[0]]
        c.check("%s: after the first, the rest ran in queue-position order" % tag, order[1:] == rest,
                "order=%s positions=%s expected tail=%s" % (order, pos, rest))
        for P in Ps:
            probs = verify_files(P, d.dl)
            c.check("%s: %s intact" % (tag, P.name), not probs, "; ".join(probs[:3]))

    DOWNLOAD_N = SNAME[DOWNLOAD]

    # A: adds without any wait
    c.say("A: download-queue-size 1, adds with no verification wait")
    peer_all()
    d.session_set(download_queue_enabled=True, download_queue_size=1)
    ihs = [d.add(metainfo=P.metainfo) for P in Ps]
    t0 = [SNAME[t["status"]] for t in snapshot(d, ihs, ["status"])]
    run("A", ihs, t0)
    c.reset()

    # B: paused adds, queue moves, torrent-start of all right away (verification of the three may be pending)
    c.say("B: queue-move-*, then start all with no verification wait")
    peer_all()
    d.session_set(download_queue_enabled=True, download_queue_size=1)
    ihs = [d.add(metainfo=P.metainfo, paused=True) for P in Ps]
    for m, k in [("queue_move_down", 0), ("queue_move_bottom", 1), ("queue_move_up", 1), ("queue_move_top", 2),
                 ("queue_move_up", 2), ("queue_move_down", 2)]:
        d.call(m, {"ids": [ihs[k]]})
    d.call("torrent_start", {"ids": ihs})
    t0 = [SNAME[t["status"]] for t in snapshot(d, ihs, ["status"])]
    run("B", ihs, t0)
    c.reset()


@scenario("u8-queue-verify-race", "the original u8-queue add/start-all flow with no verification waits: invariants only, first-start order logged (HK-21b)")
def u8_queue_verify_race(sw):
    return run_pair(sw, "u8-queue-verify-race", body_queue_verify_race)


# ================================================================================================ speed limits
BW_TICK = 0.5   # libtransmission bandwidth period (BandwidthPeriod, 500 ms): the daemon releases the bytes of a period in a burst


def tick_aligned_rate(samples, window):
    """(rate B/s, whole ticks, edges) from [(t, bytes)] taken every few ms. Bytes arrive in bursts, one per 500 ms bandwidth
    tick, so a window of fixed length holds 12 or 13 bursts depending on its phase (+-8% of the limit). The anchors are the
    last samples before a burst (a burst starts after >= 0.15 s without growth, and the first anchor needs 0.15 s of quiet
    after samples[0] too, else sample 0 could lie inside a burst and the start burst be counted only in part): the span
    between two anchors holds whole bursts. The start is the first anchor, the end the anchor nearest to start + window; the
    span must be a whole number of ticks and at least window/BW_TICK - 1 ticks (a stall must not shorten it silently).
    None: no usable burst structure (the caller falls back and the measurement is marked not aligned)."""
    edges, prev = [], None
    last_inc = samples[0][0] if samples else None   # sample 0 counts as growth: the first edge needs 0.15 s of quiet after it
    for t, b in samples:
        if prev is not None and b > prev[1]:
            if t - last_inc >= 0.15:
                edges.append(prev)
            last_inc = t
        prev = (t, b)
    if len(edges) < 3:
        return None
    start = edges[0]
    end = min(edges[1:], key=lambda e: abs((e[0] - start[0]) - window))
    ticks = round((end[0] - start[0]) / BW_TICK)
    if ticks < window / BW_TICK - 1 or abs((end[0] - start[0]) - ticks * BW_TICK) > 0.15:
        return None
    return (end[1] - start[1]) / (end[0] - start[0]), ticks, len(edges)


def measure(d, ih, field, window, settle):
    """Rate of `field` (downloaded_ever / uploaded_ever) of torrent ih in bytes/s over `window` seconds after `settle`,
    measured over a whole number of bandwidth ticks (tick_aligned_rate); the same code for both daemons.
    Returns (rate, percent_done, rate_download, rate_upload, aligned); aligned False = plain-window fallback."""
    time.sleep(settle)
    samples = []
    t = tget(d, ih, [field, "percent_done", "rate_download", "rate_upload"])
    end = now() + window + 1.0   # one extra second: room to find an end anchor at or after the window
    while True:
        t = tget(d, ih, [field, "percent_done", "rate_download", "rate_upload"])
        tn = now()
        samples.append((tn, t[field]))
        if tn >= end:
            break
        time.sleep(0.02)
    t0, b0 = samples[0]
    plain_end = [x for x in samples if x[0] <= t0 + window][-1]
    al = tick_aligned_rate(samples, window)
    rate = al[0] if al else (plain_end[1] - b0) / (plain_end[0] - t0)
    log("[%s] measure %s: aligned=%s plain=%.0f B/s" % (d.name, field, "%.0f B/s over %d ticks (%d edges)" % al if al else "none (FALLBACK)",
                                                          (plain_end[1] - b0) / (plain_end[0] - t0)))
    return rate, t["percent_done"], t["rate_download"], t["rate_upload"], al is not None


def body_speed(c, direction):
    sw, d, peer = c.sw, c.dut, c.peer
    P = sw.payload(PAYLOADS["speed"]())
    seeder, leecher = (peer, d) if direction == "down" else (d, peer)
    field = "downloaded_ever" if direction == "down" else "uploaded_ever"
    sk = "speed_limit_" + direction
    tl = "download" if direction == "down" else "upload"
    ih = c.seed(seeder, P)
    sw.tracker.wait_seeders(ih, 1, 30)
    # a session limit on the DUT while the other side is unlimited, so that the file lasts for all the phases
    d.session_set(**{sk: 1000, sk + "_enabled": True})
    leecher.add(metainfo=P.metainfo)
    c.wait_have(leecher, ih, 1, deadline=60)

    def reset_limits():
        d.session_set(**{sk + "_enabled": False, "alt_speed_enabled": False})
        d.call("torrent_set", {"ids": [ih], tl + "_limited": False, "group": ""})
        d.call("group_set", {"name": "u8g", sk + "_enabled": False, "honors_session_limits": True})

    def ph_session():
        d.session_set(**{sk: 1000, sk + "_enabled": True})

    def ph_torrent():
        d.call("torrent_set", {"ids": [ih], tl + "_limit": 800, tl + "_limited": True})

    def ph_alt():
        d.session_set(**{"alt_speed_" + direction: 600, "alt_speed_enabled": True})

    def ph_group():
        d.call("group_set", {"name": "u8g", sk: 700, sk + "_enabled": True, "honors_session_limits": True})
        d.call("torrent_set", {"ids": [ih], "group": "u8g"})

    def ph_min_torrent():
        d.session_set(**{sk: 900, sk + "_enabled": True})
        d.call("torrent_set", {"ids": [ih], tl + "_limit": 500, tl + "_limited": True})

    def ph_group_honors():
        d.session_set(**{sk: 400, sk + "_enabled": True})
        d.call("group_set", {"name": "u8g", sk: 700, sk + "_enabled": True, "honors_session_limits": True})
        d.call("torrent_set", {"ids": [ih], "group": "u8g"})

    def ph_group_nohonor():
        d.session_set(**{sk: 400, sk + "_enabled": True})
        d.call("group_set", {"name": "u8g", sk: 700, sk + "_enabled": True, "honors_session_limits": False})
        d.call("torrent_set", {"ids": [ih], "group": "u8g"})

    phases = [("session 1000", ph_session, 1000), ("torrent 800", ph_torrent, 800), ("alt-speed 600", ph_alt, 600),
              ("group 700", ph_group, 700), ("session 900 + torrent 500", ph_min_torrent, 500),
              ("session 400 + group 700 honoring session", ph_group_honors, 400),
              ("session 400 + group 700 not honoring session", ph_group_nohonor, 700)]
    res = {}
    for name, setup, want in phases:
        reset_limits()
        setup()
        rate, _pd, rd, ru, aligned = measure(d, ih, field, 6.0, 4.0)
        pd = tget(leecher, ih, ["percent_done"])["percent_done"]
        ratio = rate / (want * 1000)
        res[name] = {"limit_kBps": want, "measured_kBps": round(rate / 1000, 1), "ratio": round(ratio, 3), "aligned": aligned,
                     "rate_field_kBps": round((rd if direction == "down" else ru) / 1000, 1)}
        c.check("%s %s: measured %.0f kB/s within 95..105%% of the %d kB/s limit" % (direction, name, rate / 1000, want),
                0.95 <= ratio <= 1.05 and pd < 1, "ratio=%.3f percent_done=%s" % (ratio, pd))
        c.check("%s %s: measurement tick-aligned (no fallback to the plain window)" % (direction, name), aligned,
                "" if aligned else "no burst structure found: the plain-window rate (+-8%% phase artefact) was used")
        c.say("%s %s: limit %d kB/s measured %.1f kB/s (ratio %.3f)" % (direction, name, want, rate / 1000, ratio))
    c.info("rates", res)
    c.res["rates"] = res
    reset_limits()


def speed_scenario(direction):
    def run(sw):
        return run_pair(sw, "u8-speed-" + direction, lambda c: body_speed(c, direction))
    return run


scenario("u8-speed-down", "download limits on the DUT: session, per torrent, alt-speed, bandwidth group; measured rate vs limit (U8)")(
    speed_scenario("down"))
scenario("u8-speed-up", "upload limits on the DUT: session, per torrent, alt-speed, bandwidth group; measured rate vs limit (U8)")(
    speed_scenario("up"))


# ================================================================================================ watch dir
def session_identity(d):
    """RPC session id (X-Transmission-Session-Id) of the daemon process that answers now. The daemon draws a new one at
    every start, so a changed id means a new process, even when the restart is too quick to see the RPC go silent."""
    p = Rpc(d.name)            # fresh Rpc: no cached id, the handshake returns the live one
    p.call("session_get", {"fields": ["version"]})
    if not p.sid:
        raise SwarmError("%s answered without a session id" % d.name)
    return p.sid


def restart_daemon(c, d, overrides):
    """Write /cfgs/<d>/u8-overrides.json, stop the daemon through session_close; compose restarts the container.
    Success = the RPC session id changes (new process). RPC silence is recorded only as information: with restart:
    always the container can be back before a poll sees it down."""
    cfgd = os.path.join(CFG_ROOT, d.name)
    with open(os.path.join(cfgd, "u8-overrides.json"), "w") as f:
        json.dump(overrides, f)
    old = session_identity(d)
    d.call("session_close")
    t0 = now()
    went_down = False
    new = None
    while now() - t0 < 40:
        try:
            cur = session_identity(d)
        except Exception:  # noqa: BLE001 - connection refused / reset / no such host while the container restarts
            went_down = True
        else:
            if cur != old:
                new = cur
                break
        time.sleep(0.3)
    c.check("%s: daemon exits on session_close" % d.name, new is not None,
            "RPC session id unchanged after 40 s (process did not restart)")
    c.info("%s.restart_rpc_silence_seen" % d.name, went_down)
    c.say("%s: session id %s -> %s" % (d.name, old[:8], (new or "-")[:8]))
    d.wait_ready(90)
    d.resolve()
    c.say("daemon restarted in %.1fs" % (now() - t0))


def drop(d, name, content, sub="watch"):
    """Atomically place a file in the watch dir (written elsewhere on the same volume, then renamed)."""
    cfgd = os.path.join(CFG_ROOT, d.name)
    tmp = os.path.join(cfgd, ".u8tmp-" + name)
    with open(tmp, "wb") as f:
        f.write(content)
    os.rename(tmp, os.path.join(cfgd, sub, name))


def body_watch(c):
    sw, d, peer = c.sw, c.dut, c.peer
    cfgd = os.path.join(CFG_ROOT, d.name)
    wd = os.path.join(cfgd, "watch")
    P1, P2, P3, P4 = (sw.payload(PAYLOADS[k]()) for k in ("w1", "w2", "w3", "w4"))
    shutil.rmtree(wd, ignore_errors=True)
    os.makedirs(wd)
    sw.tracker.admin(interval=5, min_interval=5)
    for label, trash in (("A", False), ("B", True)):
        c.say("%s: watch-dir enabled, trash-original-torrent-files=%s" % (label, trash))
        restart_daemon(c, d, {"watch-dir": "/cfg/watch", "watch-dir-enabled": True, "trash-original-torrent-files": trash})
        s = d.session_get(["trash_original_torrent_files"])
        c.check("%s: trash_original_torrent_files read back as %s" % (label, trash), s.get("trash_original_torrent_files") == trash, str(s))
        if label == "A":
            P, fname = P1, "p1.torrent"
            P.install(d)
            drop(d, fname, P.metainfo)
            d.wait_until(lambda: [t for t in d.get_all(["hash_string", "name"]) if t["name"] == P.top] or None, 30, "torrent from watch dir")
            ih = [t for t in d.get_all(["hash_string", "name"]) if t["name"] == P.top][0]["hash_string"]
            d.wait_until(lambda: os.path.exists(os.path.join(wd, fname + ".added")) or os.path.exists(os.path.join(wd, fname)) is False or None, 20, "rename")
            time.sleep(1)
            c.obs("A.watch_listing_after_add", tree(wd))
            c.check("A: torrent added from the watch dir is seeding the data in /dl",
                    d.wait_until(lambda: tget(d, ih, ["status", "percent_done"]) if tget(d, ih, ["status"])["status"] in (SEED, SEED_WAIT) else None, 30, "seeding")["percent_done"] == 1)
            # other files in the watch dir
            P2.install(d)
            drop(d, "notes.txt", b"not a torrent")
            drop(d, "garbage.torrent", b"this is not bencoded")
            drop(d, "UPPER.TORRENT", P2.metainfo)
            drop(d, "dup.torrent", P1.metainfo)
            d.wait_until(lambda: any(t["name"] == P2.top for t in d.get_all(["name"])) or None, 30, "UPPER.TORRENT added")
            time.sleep(12)   # lets the watch dir retry the garbage file; the duplicate must not be added twice
            c.obs("A.watch_listing_others", tree(wd))
            c.obs("A.torrent_names", sorted(t["name"] for t in d.get_all(["name"])))
            # a .magnet file: metadata comes from the peer
            peer_ih = c.peer_seed(P3)
            magnet = "magnet:?xt=urn:btih:%s&tr=%s" % (peer_ih, "http%3A%2F%2Ftracker%3A6969%2Fannounce")
            drop(d, "m3.magnet", magnet.encode())
            try:
                d.wait_until(lambda: any(t["hash_string"] == peer_ih for t in d.get_all(["hash_string"])) or None, 30, ".magnet added")
                added = True
            except SwarmError:
                added = False
            c.obs("A.magnet_added", added)
            if added:
                try:
                    c.wait_complete(d, peer_ih, 100)
                    probs = verify_files(P3, d.dl)
                    c.check("A: magnet from watch dir downloaded from the peer, sha256 equal", not probs, "; ".join(probs[:3]))
                    c.obs("A.magnet_completed", True)
                except SwarmError as e:
                    c.obs("A.magnet_completed", False)
                    c.info("A.magnet_error", str(e))
            time.sleep(1)
            c.obs("A.watch_listing_end", tree(wd))
            # real peer traffic from the torrent added through the watch dir
            sw.tracker.wait_seeders(ih, 1, 30)
            c.peer_leech(P1, 120)
        else:
            P4.install(d)
            drop(d, "p4.torrent", P4.metainfo)
            d.wait_until(lambda: any(t["name"] == P4.top for t in d.get_all(["name"])) or None, 30, "p4 added")
            d.wait_until(lambda: not os.path.exists(os.path.join(wd, "p4.torrent")) or None, 20, "p4.torrent removed")
            time.sleep(1)
            c.obs("B.watch_listing_after_trash_add", tree(wd))
            drop(d, "p4dup.torrent", P4.metainfo)
            time.sleep(8)
            c.obs("B.watch_listing_after_dup", tree(wd))
            c.obs("B.torrent_names", sorted(t["name"] for t in d.get_all(["name"])))
    sw.tracker.admin(interval=20, min_interval=10)


@scenario("u8-watch", "daemon watch-dir: .torrent/.magnet/invalid/duplicate files, .added renaming, trash-original-torrent-files; "
                      "needs a daemon restart (restart: always) (U8)")
def u8_watch(sw):
    return run_pair(sw, "u8-watch", body_watch)


# ================================================================================================ blocklist
class BlocklistServer:
    """HTTP server in the driver process that serves the blocklist text (for the RPC blocklist-update)."""
    content = b""

    def __init__(self, port=8099):
        outer = self

        class H(http.server.BaseHTTPRequestHandler):
            def do_GET(self):
                body = outer.content
                self.send_response(200)
                self.send_header("Content-Type", "text/plain")
                self.send_header("Content-Length", str(len(body)))
                self.end_headers()
                self.wfile.write(body)

            def log_message(self, *a):
                pass

        self.httpd = http.server.ThreadingHTTPServer(("0.0.0.0", port), H)
        threading.Thread(target=self.httpd.serve_forever, daemon=True).start()
        self.url = "http://%s:%d/blocklist.txt" % (socket.gethostbyname(socket.gethostname()), port)


_BL = {}


def body_blocklist(c):
    sw, d, peer = c.sw, c.dut, c.peer
    if "srv" not in _BL:
        _BL["srv"] = BlocklistServer()
    srv = _BL["srv"]
    P = sw.payload(PAYLOADS["bl"]())
    sw.tracker.admin(interval=5, min_interval=5)
    c.obs("size_initial", d.session_get(["blocklist_size"]).get("blocklist_size"))
    pih = c.peer_seed(P, 1000)
    # blocklist with the peer's address (plus an unrelated range), enabled and loaded through blocklist-update from the URL
    srv.content = ("unrelated range:192.0.2.1-192.0.2.9\nu8 peer:%s-%s\n" % (peer.ip, peer.ip)).encode()
    d.session_set(blocklist_url=srv.url, blocklist_enabled=True)
    r = d.call("blocklist_update")
    c.obs("update_result_size", r.get("blocklist_size"))
    s = d.session_get(["blocklist_size", "blocklist_enabled", "blocklist_url"])
    c.obs("session_blocklist_size", s.get("blocklist_size"))
    c.check("blocklist-size is 2 after the update", s.get("blocklist_size") == 2, str(s))
    c.say("A: blocklist enabled, peer in it")
    ih = d.add(metainfo=P.metainfo)
    maxpeers, t0 = 0, now()
    while now() - t0 < 25:
        t = tget(d, ih, ["peers_connected", "downloaded_ever", "error"])
        maxpeers = max(maxpeers, t["peers_connected"])
        time.sleep(0.4)
    pt = tget(peer, pih, ["uploaded_ever"])
    c.obs("A.max_peers_connected_25s", maxpeers)
    c.obs("A.downloaded_ever", t["downloaded_ever"])
    c.obs("A.peer_uploaded_ever", pt["uploaded_ever"])
    c.check("A: blocked peer never connected and no data flowed", maxpeers == 0 and t["downloaded_ever"] == 0,
            "max_peers=%s downloaded=%s peer_uploaded=%s" % (maxpeers, t["downloaded_ever"], pt["uploaded_ever"]))

    c.say("B: blocklist disabled")
    d.session_set(blocklist_enabled=False)
    c.obs("B.size_when_disabled", d.session_get(["blocklist_size"]).get("blocklist_size"))
    try:
        d.action("torrent_reannounce", ih)
    except RpcError as e:
        c.info("B.reannounce_error", str(e))
    try:
        c.wait_have(d, ih, 2 * MIB, hi=int(P.total * 0.8), deadline=90)
        connected = True
    except SwarmError as e:
        connected = False
        c.info("B.error", str(e))
    c.obs("B.connects_and_downloads_after_disable", connected)

    c.say("C: blocklist enabled again mid-download")
    d.session_set(blocklist_enabled=True)
    time.sleep(1)
    h0 = tget(d, ih, ["have_valid"])["have_valid"]
    time.sleep(2)
    t = tget(d, ih, ["peers_connected", "have_valid"])
    peers_after, h1 = t["peers_connected"], t["have_valid"]
    time.sleep(8)
    t2 = tget(d, ih, ["peers_connected", "have_valid"])
    c.obs("C.peers_connected_after_enable", [peers_after, t2["peers_connected"]])
    c.obs("C.progress_continues", t2["have_valid"] > h1 + 2 * MIB)
    c.info("C.have", [h0, h1, t2["have_valid"]])
    c.obs("C.size_enabled", d.session_get(["blocklist_size"]).get("blocklist_size"))

    c.say("D: update with a list that holds the peer while connected / disabled again, finishes")
    d.session_set(blocklist_enabled=False)
    try:
        d.action("torrent_reannounce", ih)
    except RpcError:
        pass
    c.wait_complete(d, ih, 180)
    probs = verify_files(P, d.dl)
    c.check("D: download completed after disabling the blocklist, sha256 equal", not probs, "; ".join(probs[:3]))
    # E: an update that adds the peer while connected drops the connection (reference: on_blocklists_changed)
    c.say("E: blocklist-update while connected, then empty list")
    srv.content = b"unrelated range:192.0.2.1-192.0.2.9\n"
    r = d.call("blocklist_update")
    c.obs("E.size_after_second_update", r.get("blocklist_size"))
    sw.tracker.admin(interval=20, min_interval=10)


@scenario("u8-blocklist", "blocklist with the peer's address: not connected / dropped; disabled: connects; blocklist-size (U8)")
def u8_blocklist(sw):
    return run_pair(sw, "u8-blocklist", body_blocklist)
