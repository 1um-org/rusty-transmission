"""Phase 4 U7: swarm scenarios part 2 (imported at the end of scenarios.py; names start with `u7-`).

Magnet links (ut_metadata), encryption modes, uTP-only / TCP-only, UDP / HTTP compact / HTTP non-compact trackers,
PEX, LPD, DHT, web seeds (BEP 19). Every scenario runs Rust against reference in both directions where it makes sense,
plus a reference-only (and Rust-only) control. Evidence per round: peer transport and encryption flags (`flag_str`,
`is_utp`, `is_encrypted`), where peers came from (`peers_from`), tracker announce log, web seed server counters.

Building blocks: `xfer()` (one complete round with hooks), `XPayload` (payload with web seeds / no tracker / DHT nodes,
by rewriting the .torrent outside the info dictionary: the info-hash never changes), bencode helpers.
"""
import hashlib
import json
import os
import shutil
import threading
import time
import urllib.parse
import urllib.request

from swarm import ANNOUNCE, MIB, SEED, SEED_WAIT, Payload, SwarmError, TORRENT_FIELDS, log, now, scenario

WEBSEED = "webseed:8080"
SOURCES = ["from_cache", "from_dht", "from_incoming", "from_lpd", "from_ltep", "from_pex", "from_tracker"]
EVID_FIELDS = TORRENT_FIELDS + ["peers", "peers_from", "webseeds_sending_to_us", "metadata_percent_complete", "tracker_stats"]


# ------------------------------------------------------------------------------------------------ bencode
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
        return b"d" + b"".join(bencode(k) + bencode(val) for k, val in sorted(
            (k if isinstance(k, bytes) else k.encode(), val) for k, val in v.items())) + b"e"
    raise TypeError(type(v))


class XPayload(Payload):
    """Payload whose .torrent is rewritten after transmission-create: no announce URL (`no_tracker`), `url-list` web
    seeds, DHT `nodes`. The info dictionary is untouched (checked): same info-hash as the plain torrent."""

    def __init__(self, name, files, piece_kib=None, tracker=ANNOUNCE, no_tracker=False, webseeds=(), nodes=()):
        super().__init__(name, files, piece_kib=piece_kib, tracker=tracker or ANNOUNCE)
        self.no_tracker, self.webseeds, self.nodes = no_tracker, list(webseeds), list(nodes)
        self.ih = None
        self.has_tracker = not no_tracker

    def build(self):
        if self.metainfo is not None:
            return self
        super().build()
        top, _ = bdecode(self.metainfo)
        if self.no_tracker:
            top.pop(b"announce", None)
            top.pop(b"announce-list", None)
        if self.webseeds:
            top[b"url-list"] = [w.encode() for w in self.webseeds]
        if self.nodes:
            top[b"nodes"] = [[h.encode(), p] for h, p in self.nodes]
        info_raw_before = bencode(bdecode(self.metainfo)[0][b"info"])
        self.metainfo = bencode(top)
        assert bencode(bdecode(self.metainfo)[0][b"info"]) == info_raw_before
        self.ih = hashlib.sha1(info_raw_before).hexdigest()
        with open(self.torrent_path, "wb") as f:
            f.write(self.metainfo)
        return self

    def magnet(self, with_tracker=True):
        m = "magnet:?xt=urn:btih:%s&dn=%s" % (self.ih, urllib.parse.quote(self.top))
        if with_tracker and self.has_tracker:
            m += "&tr=" + urllib.parse.quote(self.tracker, safe="")
        return m


MANY_FILES = [("d%02d/file_%04d_%s.dat" % (i % 20, i, "n" * 36), 100 + i) for i in range(420)]
PAYLOADS7 = {
    "m_tiny": lambda: XPayload("m_tiny", [("m_tiny.bin", 1000)]),
    "m_one": lambda: XPayload("m_one", [("m_one.bin", MIB)]),
    "m_multi": lambda: XPayload("m_multi", [("a/x.bin", 3000017), ("a/b/y y.bin", 1000003), ("e.dat", 0), ("naïve/ü.txt", 4567), ("z", 1)],
                                piece_kib=64),
    # 420 files with long names: the info dictionary is about 40 KB, i.e. three 16 KiB ut_metadata pieces
    "m_manyfiles": lambda: XPayload("m_manyfiles", MANY_FILES, piece_kib=16),
    "enc_a": lambda: XPayload("enc_a", [("enc_a.bin", 262144)]),
    "enc_b": lambda: XPayload("enc_b", [("enc_b.bin", 262144)]),
    "enc_c": lambda: XPayload("enc_c", [("enc_c.bin", 262144)]),
    "enc_d": lambda: XPayload("enc_d", [("enc_d.bin", 262144)]),
    "tr_udp": lambda: XPayload("tr_udp", [("tr_udp.bin", MIB)], tracker="udp://tracker:6969/announce"),
    "tr_compact": lambda: XPayload("tr_compact", [("tr_compact.bin", MIB)], tracker="http://tracker:6969/announce"),
    "tr_noncompact": lambda: XPayload("tr_noncompact", [("tr_noncompact.bin", MIB)], tracker="http://tracker:6969/announce-noncompact"),
    "tr_udp_multi": lambda: XPayload("tr_udp_multi", [("a/x.bin", 3000017), ("b/y.bin", 1000003)], piece_kib=64,
                                     tracker="udp://tracker:6969/announce"),
    "pex": lambda: XPayload("pex", [("pex.bin", 8 * MIB)]),
    "lpd": lambda: XPayload("lpd", [("lpd.bin", 4 * MIB)], no_tracker=True),
    "dht": lambda: XPayload("dht", [("dht.bin", 4 * MIB)], no_tracker=True),
    "ws_one": lambda: XPayload("ws_one", [("ws_one.bin", 6 * MIB)], webseeds=["http://%s/ws_one/" % WEBSEED]),
    "ws_multi": lambda: XPayload("ws_multi", [("a/x.bin", 5000011), ("a/b/y y.bin", 3000017), ("e.dat", 0), ("naïve/ü.txt", 4567), ("z", 1)],
                                 piece_kib=64, webseeds=["http://%s/ws_multi/" % WEBSEED]),
    "ws_mixed": lambda: XPayload("ws_mixed", [("a/x.bin", 16 * MIB), ("b/y.bin", 8 * MIB), ("c.bin", 100003)], piece_kib=64,
                                 webseeds=["http://%s/ws_mixed/" % WEBSEED]),
}


def getp(sw, spec):
    """Payload from the catalogue (cached in the Swarm)."""
    if spec not in sw.payloads:
        sw.payloads[spec] = PAYLOADS7[spec]().build()
        log("payload %s: %d file(s), %d bytes, ih %s" % (spec, len(sw.payloads[spec].files), sw.payloads[spec].total, sw.payloads[spec].ih[:12]))
    return sw.payloads[spec]


# ------------------------------------------------------------------------------------------------ http helpers
def http_json(url, timeout=10):
    with urllib.request.urlopen(url, timeout=timeout) as r:
        return json.loads(r.read())


def ws_stats():
    return http_json("http://%s/_stats" % WEBSEED)


def ws_admin(**kw):
    return http_json("http://%s/_admin/set?%s" % (WEBSEED, urllib.parse.urlencode(kw)))


def ws_reset():
    urllib.request.urlopen("http://%s/_admin/reset" % WEBSEED, timeout=10).read()


# ------------------------------------------------------------------------------------------------ round
class Ctx:
    """State of one round: payload, daemons, hashes and the evidence sampled from `torrent_get`."""

    def __init__(self, sw, p, label, seeders, leechers):
        self.sw, self.p, self.label = sw, p, label
        self.seeders, self.leechers = list(seeders), list(leechers)
        self.hashes, self.seen, self.pf, self.last = {}, {}, {}, {}
        self.first_meta = {}
        self.ws_max = {}
        self.res = {"payload": label, "total_bytes": p.total, "files": len(p.files), "piece_kib": p.piece_kib,
                    "seeders": self.seeders, "leechers": self.leechers, "checks": [], "leech": {}, "info_hash": p.ih}
        self.t0 = now()
        self.trk_since = sw.tracker.stats()["uptime"]

    def check(self, name, ok, detail=""):
        self.res["checks"].append([name, bool(ok), detail])
        if not ok:
            log("CHECK FAILED %s: %s" % (name, detail))
        return ok

    def d(self, n):
        return self.sw[n]

    def sample(self, names):
        """One torrent_get with peers for each daemon in `names`; folds peers and peers_from into the evidence."""
        out = {}
        for n in names:
            if n not in self.hashes:
                continue
            t = self.d(n).get(self.hashes[n], EVID_FIELDS)
            if t is None:
                raise SwarmError("%s: torrent vanished" % n)
            out[n] = t
            self.last[n] = t
            seen = self.seen.setdefault(n, {})
            for p in t.get("peers") or []:
                r = seen.setdefault(p["address"], {"flags": [], "is_utp": False, "is_encrypted": False, "is_incoming": False,
                                                   "client_names": [], "max_to_client": 0, "max_to_peer": 0, "max_progress": 0.0,
                                                   "first_seen_s": round(now() - self.t0, 2), "samples": 0})
                r["samples"] += 1
                if p.get("flag_str") not in r["flags"]:
                    r["flags"].append(p.get("flag_str"))
                if p.get("client_name") not in r["client_names"]:
                    r["client_names"].append(p.get("client_name"))
                r["is_utp"] |= bool(p.get("is_utp"))
                r["is_encrypted"] |= bool(p.get("is_encrypted"))
                r["is_incoming"] |= bool(p.get("is_incoming"))
                r["max_to_client"] = max(r["max_to_client"], p.get("bytes_to_client") or 0)
                r["max_to_peer"] = max(r["max_to_peer"], p.get("bytes_to_peer") or 0)
                r["max_progress"] = max(r["max_progress"], p.get("progress") or 0.0)
            pf = self.pf.setdefault(n, {})
            for k, v in (t.get("peers_from") or {}).items():
                pf[k] = max(pf.get(k, 0), v)
            self.ws_max[n] = max(self.ws_max.get(n, 0), t.get("webseeds_sending_to_us") or 0)
            if t.get("metadata_percent_complete") == 1 and n not in self.first_meta:
                self.first_meta[n] = round(now() - self.t0, 2)
        return out

    def add_seeders(self, names=None):
        names = names if names is not None else self.seeders
        for n in names:
            d = self.d(n)
            self.p.install(d)
            self.hashes[n] = d.add(metainfo=self.p.metainfo)
        for n in names:
            d = self.d(n)

            def seeding():
                t = d.get(self.hashes[n])
                return t if t and t["status"] in (SEED, SEED_WAIT) and t["percent_done"] == 1 else None
            t = d.wait_until(seeding, 60 + self.p.total / MIB, "seeding after verify")
            self.check("seeder %s verified (have_valid == total)" % n, t["have_valid"] == self.p.total and t["error"] == 0,
                       "have_valid=%s total=%s error=%s %s" % (t["have_valid"], self.p.total, t["error"], t["error_string"]))
        if self.p.has_tracker and names:
            self.sw.tracker.wait_seeders(self.p.ih, len(names) if names is self.seeders else len(names), 30)

    def add_leechers(self, names=None, magnet=False):
        for n in (names if names is not None else self.leechers):
            if magnet:
                self.hashes[n] = self.d(n).add(magnet=self.p.magnet())
            else:
                self.hashes[n] = self.d(n).add(metainfo=self.p.metainfo)

    def cleanup(self):
        for n, h in list(self.hashes.items()):
            d = self.d(n)
            try:
                d.remove(h, True)
            except Exception as e:  # noqa: BLE001
                log("cleanup %s: %s" % (n, e))
        time.sleep(0.3)
        for n in self.hashes:
            d = self.d(n)
            target = os.path.join(d.dl, self.p.top)
            try:
                shutil.rmtree(target) if os.path.isdir(target) else (os.path.exists(target) and os.remove(target))
            except Exception as e:  # noqa: BLE001
                log("cleanup %s: %s" % (n, e))


def tracker_view(sw, p, since=0.0):
    """Announces for this torrent (after tracker uptime `since`) from the tracker's log, per peer address: protocols,
    events, max peers returned."""
    ih = p.ih
    out = {}
    for e in sw.tracker.stats(True).get("log", []):
        if e["ih"] != ih or e["t"] < since:
            continue
        ip = e["peer"].split(":")[0]
        r = out.setdefault(ip, {"protos": [], "events": [], "max_returned": 0, "compact": [], "announces": 0})
        r["announces"] += 1
        if e["proto"] not in r["protos"]:
            r["protos"].append(e["proto"])
        if e["event"] not in r["events"]:
            r["events"].append(e["event"])
        if e["compact"] not in r["compact"]:
            r["compact"].append(e["compact"])
        r["max_returned"] = max(r["max_returned"], e["returned"])
    return out


def xfer(sw, spec, seeders, leechers, label=None, magnet=False, expect="complete", observe=25.0, deadline=None,
         seeder_limit_kbps=None, pre_leech=None, post=None, tracker_wait=True, extra_poll=(), add_fn=None):
    """One round of payload `spec` (catalogue name). expect: "complete" (every leecher finishes, files verified) or
    "none" (no connection: after `observe` seconds no leecher has a peer, bytes or completion), "maybe" (either, see below). Hooks:
    add_fn(ctx), when given, adds the leechers itself (staggered); pre_leech(ctx) runs after the seeders are verified and before the leechers are added; post(ctx) after
    verification and may add checks. Returns a result dict as swarm.transfer does."""
    p = getp(sw, spec)
    ctx = Ctx(sw, p, label or spec, seeders, leechers)
    res, check = ctx.res, ctx.check
    deadline = deadline or (90 + 2 * p.total / MIB)
    try:
        for n in seeders:
            if seeder_limit_kbps:
                sw[n].session_set(speed_limit_up=seeder_limit_kbps, speed_limit_up_enabled=True)
        ctx.add_seeders()
        if pre_leech:
            pre_leech(ctx)
        ctx.t0 = now()
        completed0 = sw.tracker.swarm(p.ih)["completed"] if p.has_tracker else 0
        (add_fn or (lambda c: c.add_leechers(magnet=magnet)))(ctx)
        names = list(seeders) + list(leechers) + [n for n in extra_poll if n not in seeders and n not in leechers]
        done, first_byte = {}, {}
        while True:
            ts = ctx.sample(names)
            for n in leechers:
                t = ts[n]
                if t["error"]:
                    raise SwarmError("%s: torrent error %s %s" % (n, t["error"], t["error_string"]))
                if t["downloaded_ever"] > 0 and n not in first_byte:
                    first_byte[n] = now() - ctx.t0
                if n not in done and t["percent_done"] == 1 and t["left_until_done"] == 0:
                    first_byte.setdefault(n, now() - ctx.t0)
                    done[n] = now() - ctx.t0
                    log("%s: %s complete in %.2fs" % (ctx.label, n, done[n]))
            elapsed = now() - ctx.t0
            if expect in ("complete", "maybe") and len(done) == len(leechers):
                break
            if expect in ("none", "maybe") and elapsed >= observe:
                # BUG-62: a "maybe" pair that has started to connect when the window closes (a peer seen on either side, or bytes
                # received) is waited for until it completes: cutting it off judged it as "no connection" and then failed the
                # "did not connect" checks on a pair that was in fact connecting (TCP fallback after a late uTP timeout).
                started = expect == "maybe" and any(
                    n not in done and (ctx.seen.get(n) or ts[n]["downloaded_ever"] > 0) for n in leechers) or (
                    expect == "maybe" and any(ctx.seen.get(n) for n in seeders))
                if not started:
                    break
            if elapsed > deadline:
                raise SwarmError("deadline %.0fs exceeded: %s" % (deadline, {n: {k: ctx.last[n].get(k) for k in (
                    "percent_done", "have_valid", "downloaded_ever", "peers_connected")} for n in leechers if n not in done}))
            time.sleep(0.2)
        # verdict ("maybe": the pair may or may not connect within `observe`; judged as complete if it did, as none if not)
        if expect == "maybe":
            expect = "complete" if len(done) == len(leechers) else "none"
            res["maybe_outcome"] = "connected" if expect == "complete" else "no connection"
        if expect == "complete":
            for n in leechers:
                t = sw[n].get(ctx.hashes[n], TORRENT_FIELDS)
                probs = p.verify_on(sw[n])
                check("%s files identical to source (sha256)" % n, not probs, "; ".join(probs[:5]))
                check("%s percent_done 1, have_valid == total, error 0, corrupt 0" % n,
                      t["percent_done"] == 1 and t["have_valid"] == p.total and t["error"] == 0 and t["corrupt_ever"] == 0,
                      "percent_done=%s have_valid=%s total=%s error=%s %r corrupt_ever=%s" % (
                          t["percent_done"], t["have_valid"], p.total, t["error"], t["error_string"], t["corrupt_ever"]))
                secs = done[n]
                xf = max(secs - first_byte[n], 0.0)
                res["leech"][n] = {"secs": round(secs, 3), "mib_per_s": round(p.total / MIB / secs, 2) if secs > 0 else None,
                                   "first_byte_s": round(first_byte[n], 3), "xfer_s": round(xf, 3),
                                   "xfer_mib_per_s": round(p.total / MIB / xf, 2) if xf > 0.2 else None,
                                   "downloaded_ever": t["downloaded_ever"]}
        else:
            for n in leechers:
                t = ctx.last[n]
                check("%s did not connect (no peers, no bytes, not complete)" % n,
                      not ctx.seen.get(n) and t["downloaded_ever"] == 0 and t["percent_done"] < 1,
                      "peers seen %r downloaded_ever=%s percent_done=%s" % (list(ctx.seen.get(n, {})), t["downloaded_ever"], t["percent_done"]))
            for n in seeders:
                check("%s saw no peer connection" % n, not ctx.seen.get(n), "peers seen %r" % list(ctx.seen.get(n, {})))
        if expect == "complete" and p.has_tracker and leechers:
            # 'completed' is announced about 0.5 s after completion; removing the torrent first would replace it with 'stopped'
            end = now() + 10
            while sw.tracker.swarm(p.ih)["completed"] < completed0 + len(leechers) and now() < end:
                time.sleep(0.25)
        res["peers_seen"] = ctx.seen
        res["peers_from"] = ctx.pf
        res["webseed_peak_connections"] = ctx.ws_max
        if magnet:
            res["metadata_s"] = ctx.first_meta
        res["from_seeders"] = {}
        for n in leechers:
            res["from_seeders"][n] = {s: ctx.seen.get(n, {}).get(sw[s].ip, {}).get("max_to_client", 0) for s in seeders}
        if p.has_tracker:
            res["tracker_view"] = tracker_view(sw, p, ctx.trk_since)
        if post:
            post(ctx)
    except Exception as e:  # noqa: BLE001
        check("round completed", False, "%s: %s" % (type(e).__name__, e))
        try:
            res["peers_seen"] = ctx.seen
            res["peers_from"] = ctx.pf
        except Exception:  # noqa: BLE001
            pass
    finally:
        ctx.cleanup()
        for n in seeders:
            if seeder_limit_kbps:
                try:
                    sw[n].session_set(speed_limit_up_enabled=False)
                except Exception:  # noqa: BLE001
                    pass
    res["ok"] = all(c[1] for c in res["checks"]) and bool(res["checks"])
    log_evidence(res)
    return res


def log_evidence(res):
    """One EVIDENCE line per round in the driver log (the machine-readable JSON is not committed)."""
    ev = {k: res[k] for k in ("peers_from", "encrypted", "transport", "webseed_server", "webseed_peak_sending_to_us", "metadata_s",
                              "tracker_stats", "lpd", "dht", "dht_ready_announce_s", "l_added_s", "from_seeders", "maybe_outcome") if k in res}
    ev["peers"] = {n: {a: {"flags": v["flags"], "utp": v["is_utp"], "enc": v["is_encrypted"], "incoming": v["is_incoming"],
                           "to_client": v["max_to_client"], "to_peer": v["max_to_peer"], "first_s": v["first_seen_s"]}
                       for a, v in vv.items()} for n, vv in res.get("peers_seen", {}).items()}
    if "tracker_view" in res:
        ev["tracker_view"] = res["tracker_view"]
    log("EVIDENCE %s :: %s" % (res["payload"], json.dumps(ev, sort_keys=True)))


def peer_of(ctx, who, other):
    """Evidence record of `who`'s connection to daemon `other` (by IP), or {}."""
    return ctx.seen.get(who, {}).get(ctx.sw[other].ip, {})


# ------------------------------------------------------------------------------------------------ magnet links
def magnet_matrix(sw, seeders, leechers, payloads, label):
    sw.baseline(utp=False)
    out = []
    for spec in payloads:
        def post(ctx, leechers=leechers):
            for n in leechers:
                t = ctx.last[n]
                ctx.check("%s metadata complete (metadata_percent_complete 1) and name %r" % (n, ctx.p.top),
                          t.get("metadata_percent_complete") == 1 and t["name"] == ctx.p.top,
                          "metadata_percent_complete=%s name=%r" % (t.get("metadata_percent_complete"), t["name"]))
                ctx.check("%s learned the file list through ut_metadata (total_size)" % n, t["total_size"] == ctx.p.total,
                          "total_size=%s want %s" % (t["total_size"], ctx.p.total))
            ctx.check("peer source of the magnet leecher: tracker", all(ctx.pf.get(n, {}).get("from_tracker", 0) > 0 for n in leechers),
                      "peers_from %r" % ctx.pf)
        out.append(xfer(sw, spec, seeders, leechers, label="%s %s (magnet)" % (label, spec), magnet=True, post=post))
    return out


@scenario("u7-magnet-rs-to-ref", "U7 magnet: Rust seeds, reference leecher has only the magnet link (ut_metadata, TCP)")
def u7_magnet_rs_to_ref(sw):
    return magnet_matrix(sw, ["rs1"], ["ref1"], ["m_tiny", "m_one", "m_multi", "m_manyfiles"], "rs1>ref1")


@scenario("u7-magnet-ref-to-rs", "U7 magnet: reference seeds, Rust leecher has only the magnet link (ut_metadata, TCP)")
def u7_magnet_ref_to_rs(sw):
    return magnet_matrix(sw, ["ref1"], ["rs1"], ["m_tiny", "m_one", "m_multi", "m_manyfiles"], "ref1>rs1")


@scenario("u7-magnet-ref-to-ref", "U7 magnet control: reference seeds, reference leecher with only the magnet link")
def u7_magnet_ref_to_ref(sw):
    return magnet_matrix(sw, ["ref1"], ["ref2"], ["m_tiny", "m_one", "m_multi", "m_manyfiles"], "ref1>ref2")


@scenario("u7-magnet-rs-to-rs", "U7 magnet control: Rust seeds, Rust leecher with only the magnet link")
def u7_magnet_rs_to_rs(sw):
    return magnet_matrix(sw, ["rs1"], ["rs2"], ["m_tiny", "m_one", "m_multi", "m_manyfiles"], "rs1>rs2")


# ------------------------------------------------------------------------------------------------ paired cells
def run_cells(sw, pairs, cells, apply, expect_connect, post, tag, observe=20.0, initiator="leecher"):
    # expect_connect(cell) is True, False or "maybe" (the outcome is recorded and judged either way)
    """For every cell (a combination of settings) run one round per pair, the pairs concurrently (their daemons and
    payloads are disjoint). pairs: [(seeder, leecher, payload name)]. apply(sw, seeder, leecher, cell) sets the
    settings; expect_connect(cell) says whether the pair must connect; post(ctx, seeder, leecher, cell) adds checks."""
    for _, _, spec in pairs:
        getp(sw, spec)
    # the leecher must be the one that connects: without this the seeder sometimes learns the leecher from its own
    # periodic announce first and dials out itself (which of the two modes initiates changes the outcome). The tracker
    # hands the seeders no peers at all (allow=<ip>: with an empty list).
    # initiator="seeder" turns it round: the leecher is handed nothing, the seeder learns the leecher from its announce
    # (forced right after the leecher is added with torrent_reannounce) and dials out.
    who = [(s if initiator == "leecher" else l) for s, l, _ in pairs]
    sw.tracker.admin(allow=urllib.parse.quote(";".join("%s:" % sw[n].resolve() for n in who), safe=""))
    results = []
    for cell in cells:
        out = {}

        def one(pair, cell=cell):
            s, l, spec = pair
            try:
                apply(sw, s, l, cell)
                want = expect_connect(cell)
                out[pair] = xfer(sw, spec, [s], [l], label="%s %s>%s %s" % (tag, s, l, "/".join(cell)),
                                 expect="maybe" if want == "maybe" else "complete" if want else "none", observe=observe,
                                 add_fn=None if initiator == "leecher" else (lambda ctx, s=s, l=l: seeder_dials(ctx, s, l)),
                                 post=(lambda ctx, s=s, l=l, cell=cell: post(ctx, s, l, cell, initiator)) if want else None)
            except Exception as e:  # noqa: BLE001
                out[pair] = {"payload": "%s %s>%s %s" % (tag, s, l, "/".join(cell)), "ok": False, "total_bytes": 0, "seeders": [s],
                             "leechers": [l], "leech": {}, "checks": [["cell", False, "%s: %s" % (type(e).__name__, e)]]}
        ths = [threading.Thread(target=one, args=(pr,)) for pr in pairs]
        for t in ths:
            t.start()
        for t in ths:
            t.join()
        results += [out[pr] for pr in pairs]
    sw.tracker.admin(allow="")
    return results


def seeder_dials(ctx, s, l):
    ctx.add_leechers([l])
    time.sleep(1.5)
    ctx.d(s).action("torrent_reannounce", ctx.hashes[s])


def set_checked(d, **kw):
    d.session_set(**kw)
    got = d.session_get(list(kw))
    if any(got.get(k) != v for k, v in kw.items()):
        raise SwarmError("%s: settings not applied: wanted %r got %r" % (d.name, kw, got))


# ------------------------------------------------------------------------------------------------ encryption modes
MODES = ["required", "preferred", "allowed"]   # RPC names; "allowed" is the settings.json "tolerated" (encryption 0)
ENC_CELLS = [(a, b) for a in MODES for b in MODES]     # (seeder mode, leecher mode)


def enc_expect(cell, initiator):
    """is_encrypted of a connection that is made, as observed with the reference daemon on both sides (the control
    scenarios re-check this rule on every run): the connection is encrypted unless the initiator is in mode allowed
    (tolerated), which starts in plaintext and the responder (preferred or allowed) accepts that."""
    init = cell[1] if initiator == "leecher" else cell[0]
    return init != "allowed"


def enc_apply(sw, s, l, cell):
    set_checked(sw[s], encryption=cell[0])
    set_checked(sw[l], encryption=cell[1])


def enc_connects(cell, initiator):
    # Observed with the reference (u7-enc-control): the only pair that cannot connect is an initiator in mode allowed
    # (tolerated: plaintext first, no retry) against a responder in mode required (rejects plaintext).
    # cell = (seeder mode, leecher mode); the initiator is the leecher or the seeder.
    init, resp = (cell[1], cell[0]) if initiator == "leecher" else (cell[0], cell[1])
    return not (init == "allowed" and resp == "required")


def enc_post(ctx, s, l, cell, initiator="leecher"):
    lv, sv = peer_of(ctx, l, s), peer_of(ctx, s, l)
    ctx.check("%s sees %s as a peer" % (l, s), bool(lv), "peers %r" % list(ctx.seen.get(l, {})))
    ctx.check("%s sees %s as a peer" % (s, l), bool(sv), "peers %r" % list(ctx.seen.get(s, {})))
    ctx.res["encrypted"] = {"leecher_view": lv.get("is_encrypted"), "seeder_view": sv.get("is_encrypted"),
                            "leecher_flags": lv.get("flags"), "seeder_flags": sv.get("flags")}
    li = initiator == "leecher"
    ctx.check("the %s initiated the connection" % initiator,
              lv.get("is_incoming") is (not li) and sv.get("is_incoming") is li, "leecher view incoming=%s, seeder view incoming=%s" % (lv.get("is_incoming"), sv.get("is_incoming")))
    ctx.check("both ends agree on encryption", lv.get("is_encrypted") == sv.get("is_encrypted"),
              "leecher %s seeder %s" % (lv.get("is_encrypted"), sv.get("is_encrypted")))
    if "required" in cell:
        ctx.check("a required side only talks encrypted", lv.get("is_encrypted") is True, "is_encrypted=%s" % lv.get("is_encrypted"))
    want = enc_expect(cell, initiator)
    ctx.check("is_encrypted == %s (reference behaviour for this pair of modes)" % want, lv.get("is_encrypted") == want,
              "is_encrypted=%s" % lv.get("is_encrypted"))


def enc_scenario(sw, pairs, tag, initiator="leecher"):
    sw.baseline(utp=False)
    return run_cells(sw, pairs, ENC_CELLS, enc_apply, lambda c: enc_connects(c, initiator), enc_post, tag, initiator=initiator)


@scenario("u7-enc-mixed", "U7 encryption: 3x3 modes (seeder x leecher), leecher dials; rs1>ref1 and ref2>rs2 concurrently; allowed-initiator vs required-responder must not connect")
def u7_enc_mixed(sw):
    return enc_scenario(sw, [("rs1", "ref1", "enc_a"), ("ref2", "rs2", "enc_b")], "enc")


@scenario("u7-enc-control", "U7 encryption control: the same 3x3 modes, leecher dials; ref1>ref2 and rs1>rs2 concurrently")
def u7_enc_control(sw):
    return enc_scenario(sw, [("ref1", "ref2", "enc_c"), ("rs1", "rs2", "enc_d")], "enc")


@scenario("u7-enc-mixed-seeddial", "U7 encryption: as u7-enc-mixed but the seeder dials out (allowed-initiator seeder vs required leecher must not connect)")
def u7_enc_mixed_sd(sw):
    return enc_scenario(sw, [("rs1", "ref1", "enc_a"), ("ref2", "rs2", "enc_b")], "enc-sd", "seeder")


@scenario("u7-enc-control-seeddial", "U7 encryption control: as u7-enc-control but the seeder dials out")
def u7_enc_control_sd(sw):
    return enc_scenario(sw, [("ref1", "ref2", "enc_c"), ("rs1", "rs2", "enc_d")], "enc-sd", "seeder")


# ------------------------------------------------------------------------------------------------ uTP-only / TCP-only
TRANSPORTS = ["tcp", "utp", "both"]
TR_CELLS = [(a, b) for a in TRANSPORTS for b in TRANSPORTS]


PREF = {"tcp": ["tcp"], "utp": ["utp"], "both": ["utp", "tcp"]}


def tr_apply(sw, s, l, cell):
    # tcp_enabled is read-only over RPC (upstream rpcimpl.cc: no setter); the transports are chosen with
    # preferred_transports (the order is the preference), which also updates utp_enabled and tcp_enabled.
    for n, m in ((s, cell[0]), (l, cell[1])):
        set_checked(sw[n], preferred_transports=PREF[m])
        got = sw[n].session_get(["tcp_enabled", "utp_enabled"])
        if (got["tcp_enabled"], got["utp_enabled"]) != (m in ("tcp", "both"), m in ("utp", "both")):
            raise SwarmError("%s: preferred_transports %r gave tcp_enabled=%s utp_enabled=%s" % (n, PREF[m], got["tcp_enabled"], got["utp_enabled"]))


# What the reference daemon does for (seeder transports, leecher transports) when the leecher dials (u7-transport-control
# re-checks every cell for the reference and for Rust). None = no connection (not even after 40 s). Notes: a "utp"
# daemon still accepts TCP (the TCP listener opened at start stays open when preferred_transports is changed at run
# time), so utp-seeder + tcp-leecher connects over TCP. "maybe": tcp-seeder + both-leecher: the leecher tries uTP first,
# the seeder never answers, and the TCP fallback comes only after the uTP connect timeout (about 30 s) or not at all
# within 90 s: the reference does either from run to run, so the outcome is recorded and, if it connects, must be TCP.
TR_EXPECT = {("tcp", "tcp"): "tcp", ("tcp", "utp"): None, ("tcp", "both"): "maybe",
             ("utp", "tcp"): "tcp", ("utp", "utp"): "utp", ("utp", "both"): "utp",
             ("both", "tcp"): "tcp", ("both", "utp"): "utp", ("both", "both"): "utp"}


def tr_connects(cell, initiator="leecher"):
    return "maybe" if TR_EXPECT[cell] == "maybe" else TR_EXPECT[cell] is not None


def tr_post(ctx, s, l, cell, initiator="leecher"):
    if ctx.res.get("maybe_outcome") == "no connection":
        return
    lv, sv = peer_of(ctx, l, s), peer_of(ctx, s, l)
    ctx.check("%s and %s see each other" % (l, s), bool(lv) and bool(sv), "leecher view %r seeder view %r" % (list(ctx.seen.get(l, {})), list(ctx.seen.get(s, {}))))
    ctx.res["transport"] = {"leecher_view": {"is_utp": lv.get("is_utp"), "flags": lv.get("flags")},
                            "seeder_view": {"is_utp": sv.get("is_utp"), "flags": sv.get("flags")}}
    ctx.check("the leecher initiated the connection (outgoing at the leecher, incoming at the seeder)",
              lv.get("is_incoming") is False and sv.get("is_incoming") is True, "leecher view incoming=%s, seeder view incoming=%s" % (lv.get("is_incoming"), sv.get("is_incoming")))
    ctx.check("both ends agree on the transport", lv.get("is_utp") == sv.get("is_utp"), "leecher %s seeder %s" % (lv.get("is_utp"), sv.get("is_utp")))
    want = TR_EXPECT[cell]
    if want == "maybe":
        want = "tcp"
    ctx.check("transport is %s (reference behaviour for this pair): is_utp=%s, T flag %s" % (want, want == "utp", "present" if want == "utp" else "absent"),
              lv.get("is_utp") is (want == "utp") and any("T" in f for f in lv.get("flags", [])) is (want == "utp"),
              "is_utp=%s flags=%r" % (lv.get("is_utp"), lv.get("flags")))
    ctx.check("flag T iff is_utp (leecher view)", lv.get("is_utp") == any("T" in f for f in lv.get("flags", [])),
              "is_utp=%s flags=%r" % (lv.get("is_utp"), lv.get("flags")))


def tr_scenario(sw, pairs, tag):
    sw.baseline(utp=False)
    return run_cells(sw, pairs, TR_CELLS, tr_apply, tr_connects, tr_post, tag, observe=50.0)


@scenario("u7-transport-mixed", "U7 transport: 3x3 (tcp, utp, both) seeder x leecher, rs1>ref1 and ref2>rs2 concurrently; same outcomes as the reference control")
def u7_transport_mixed(sw):
    return tr_scenario(sw, [("rs1", "ref1", "enc_a"), ("ref2", "rs2", "enc_b")], "transport")


@scenario("u7-transport-control", "U7 transport control: the same 3x3, ref1>ref2 and rs1>rs2 concurrently")
def u7_transport_control(sw):
    return tr_scenario(sw, [("ref1", "ref2", "enc_c"), ("rs1", "rs2", "enc_d")], "transport")


# ------------------------------------------------------------------------------------------------ trackers
TRK = {"tr_udp": ("udp", None), "tr_compact": ("http", True), "tr_noncompact": ("http", False), "tr_udp_multi": ("udp", None)}


def trk_matrix(sw, seeders, leechers, specs, label, utp=False):
    sw.baseline(utp=utp)
    out = []
    for spec in specs:
        proto, compact = TRK[spec]

        def post(ctx, leechers=leechers, seeders=seeders, proto=proto, compact=compact):
            tv = tracker_view(ctx.sw, ctx.p, ctx.trk_since)
            for n in leechers:
                v = tv.get(ctx.sw[n].ip, {})
                ctx.check("%s announced over %s only (tracker log)" % (n, proto), v.get("protos") == [proto], "tracker saw %r" % v)
                ctx.check("%s announce: started, then completed" % n, "started" in v.get("events", []) and "completed" in v.get("events", []), "events %r" % v.get("events"))
                if compact is not None:
                    ctx.check("%s announce compact=%s (tracker log)" % (n, compact), v.get("compact") == [compact], "compact %r" % v.get("compact"))
                ctx.check("%s: peer list from the tracker (peers_from.from_tracker >= 1)" % n, ctx.pf.get(n, {}).get("from_tracker", 0) >= 1, "peers_from %r" % ctx.pf.get(n))
                ts = (ctx.last[n].get("tracker_stats") or [{}])[0]
                ctx.res.setdefault("tracker_stats", {})[n] = {k: ts.get(k) for k in (
                    "announce", "scrape", "last_announce_succeeded", "last_announce_peer_count", "last_announce_result",
                    "last_scrape_succeeded", "last_scrape_result", "seeder_count", "leecher_count", "has_announced", "has_scraped")}
                ctx.check("%s tracker_stats: last announce succeeded, peer count >= 1" % n,
                          ts.get("last_announce_succeeded") is True and (ts.get("last_announce_peer_count") or 0) >= 1, "tracker_stats %r" % ts)
        out.append(xfer(sw, spec, seeders, leechers, label="%s %s" % (label, spec), post=post))
    return out


@scenario("u7-trk-rs-to-ref", "U7 trackers: Rust seeds, reference leeches; UDP (BEP 15), HTTP compact, HTTP non-compact")
def u7_trk_rs_to_ref(sw):
    return trk_matrix(sw, ["rs1"], ["ref1"], ["tr_udp", "tr_compact", "tr_noncompact", "tr_udp_multi"], "rs1>ref1")


@scenario("u7-trk-ref-to-rs", "U7 trackers: reference seeds, Rust leeches; UDP (BEP 15), HTTP compact, HTTP non-compact")
def u7_trk_ref_to_rs(sw):
    return trk_matrix(sw, ["ref1"], ["rs1"], ["tr_udp", "tr_compact", "tr_noncompact", "tr_udp_multi"], "ref1>rs1")


@scenario("u7-trk-ref-to-ref", "U7 trackers control: reference seeds, reference leeches")
def u7_trk_ref_to_ref(sw):
    return trk_matrix(sw, ["ref1"], ["ref2"], ["tr_udp", "tr_compact", "tr_noncompact", "tr_udp_multi"], "ref1>ref2")


@scenario("u7-trk-rs-to-rs", "U7 trackers control: Rust seeds, Rust leeches")
def u7_trk_rs_to_rs(sw):
    return trk_matrix(sw, ["rs1"], ["rs2"], ["tr_udp", "tr_compact", "tr_noncompact", "tr_udp_multi"], "rs1>rs2")


# ------------------------------------------------------------------------------------------------ PEX
def pex_round(sw, S, B, L, label):
    """Three peers of one torrent. The tracker hands S only B, L only B and B both: L can learn S only from B (PEX).
    B joins first and is throttled by S's upload limit so that it is still connected to S (and still leeching) when L
    arrives; B's ut_pex then tells L about S, and L connects to S."""
    ips = {n: sw[n].resolve() for n in (S, B, L)}

    def pre(ctx):
        sw.tracker.admin(allow=urllib.parse.quote("%s:%s;%s:%s;%s:%s,%s" % (ips[S], ips[B], ips[L], ips[B], ips[B], ips[S], ips[L]), safe=""))

    def add(ctx):
        ctx.add_leechers([B])
        end = now() + 60
        while True:
            t = ctx.sample([S, B])
            if peer_of(ctx, B, S) and t[B]["downloaded_ever"] > 0:
                break
            if now() > end:
                raise SwarmError("%s never started downloading from %s" % (B, S))
            time.sleep(0.2)
        log("%s: %s is downloading from %s; adding %s" % (label, B, S, L))
        ctx.res["l_added_s"] = round(now() - ctx.t0, 2)
        ctx.add_leechers([L])

    def post(ctx):
        tv = tracker_view(sw, ctx.p, ctx.trk_since)
        ctx.check("tracker never handed L more than B (L max peers returned <= 1)", tv.get(ips[L], {}).get("max_returned", 9) <= 1, "tracker view of L %r" % tv.get(ips[L]))
        ctx.check("tracker never handed S more than B", tv.get(ips[S], {}).get("max_returned", 9) <= 1, "tracker view of S %r" % tv.get(ips[S]))
        ctx.check("%s learned a peer through PEX (peers_from.from_pex >= 1)" % L, ctx.pf.get(L, {}).get("from_pex", 0) >= 1, "peers_from %r" % ctx.pf.get(L))
        ctx.check("%s is connected to %s although the tracker never told it" % (L, S), bool(peer_of(ctx, L, S)), "L's peers %r" % list(ctx.seen.get(L, {})))
        ctx.check("%s got an incoming connection from %s" % (S, L), bool(peer_of(ctx, S, L)) and peer_of(ctx, S, L).get("is_incoming"), "S's view of L %r" % peer_of(ctx, S, L))
        ctx.check("%s received data from %s" % (L, S), peer_of(ctx, L, S).get("max_to_client", 0) > 0, "L's view of S %r" % peer_of(ctx, L, S))

    try:
        return xfer(sw, "pex", [S], [B, L], label=label, seeder_limit_kbps=400, pre_leech=pre, add_fn=add, post=post, deadline=240)
    finally:
        sw.tracker.admin(allow="")


def pex_scenario(sw, roles):
    sw.baseline(utp=False, pex_enabled=True)
    return [pex_round(sw, S, B, L, "pex S=%s B=%s L=%s" % (S, B, L)) for S, B, L in roles]


@scenario("u7-pex-rs-sends", "U7 PEX: Rust is the PEX source B (S=ref1, B=rs1, L=ref2); L learns S only through B")
def u7_pex_rs_sends(sw):
    return pex_scenario(sw, [("ref1", "rs1", "ref2")])


@scenario("u7-pex-rs-receives", "U7 PEX: Rust is the PEX receiver L (S=ref1, B=ref2, L=rs1)")
def u7_pex_rs_receives(sw):
    return pex_scenario(sw, [("ref1", "ref2", "rs1")])


@scenario("u7-pex-rs-found", "U7 PEX: Rust is the seeder S that is found only through PEX (S=rs1, B=ref1, L=ref2), and all-Rust (S=rs1, B=rs2, L=ref1)")
def u7_pex_rs_found(sw):
    return pex_scenario(sw, [("rs1", "ref1", "ref2"), ("rs1", "rs2", "ref1")])


@scenario("u7-pex-ref-sends-rs-found", "U7 PEX: reference B tells Rust L about a Rust S (S=rs1, B=ref1, L=rs2)")
def u7_pex_ref_rs_rs(sw):
    return pex_scenario(sw, [("rs1", "ref1", "rs2")])


# ------------------------------------------------------------------------------------------------ web seeds (BEP 19)
def ws_round(sw, spec, seeders, leecher, label, ws_rate=0, seeder_limit_kbps=None):
    """Leecher with a web seed in the torrent (`url-list`, served by the `webseed` service). With no seeder the web seed is
    the only source; with a seeder both must deliver (the web seed is rate limited per connection so that it cannot finish
    alone before the peer connection starts to deliver)."""
    ws_reset()
    ws_admin(rate=ws_rate)
    ip = sw[leecher].resolve()

    def post(ctx):
        st = ws_stats()
        c = st["clients"].get(ip, {"bytes": 0, "requests": 0})
        ctx.res["webseed_server"] = {"bytes_to_leecher": c["bytes"], "requests": c["requests"], "not_found": st["misc"]["not_found"],
                                     "other_clients": {k: v for k, v in st["clients"].items() if k != ip}, "rate_limit": ws_rate}
        ctx.res["webseed_peak_sending_to_us"] = ctx.ws_max.get(leecher)
        ctx.check("web seed served bytes to %s (server counter %d)" % (leecher, c["bytes"]), c["bytes"] > 0, "server stats %r" % c)
        ctx.check("the web seed server saw requests only from %s" % leecher, not [k for k in st["clients"] if k != ip], "clients %r" % list(st["clients"]))
        ctx.check("no 404 at the web seed server (URL layout right)", st["misc"]["not_found"] == 0, "not_found=%s" % st["misc"]["not_found"])
        ctx.check("%s shows webseeds_sending_to_us >= 1 at some point" % leecher, (ctx.ws_max.get(leecher) or 0) >= 1, "peak %r" % ctx.ws_max.get(leecher))
        if not seeders:
            ctx.check("web seed alone: server delivered the whole payload (%d >= %d)" % (c["bytes"], ctx.p.total), c["bytes"] >= ctx.p.total,
                      "served %d total %d" % (c["bytes"], ctx.p.total))
            ctx.check("web seed alone: no peer connection at all", not ctx.seen.get(leecher), "peers %r" % list(ctx.seen.get(leecher, {})))
            ctx.check("web seed alone: peers_from all zero", not any(ctx.pf.get(leecher, {}).values()), "peers_from %r" % ctx.pf.get(leecher))
        else:
            got = ctx.res["from_seeders"][leecher]
            ctx.check("web seed + peer: web seed delivered AND %s delivered (bytes_to_client %r)" % (seeders[0], got),
                      c["bytes"] > 0 and all(v > 0 for v in got.values()), "web %d, peers %r" % (c["bytes"], got))
            # the peer figure is the largest bytes_to_client sample (0.2 s polling), a slight undercount: allow 10 %
            ctx.check("web seed + peer: web seed bytes + peer bytes >= 90 %% of the payload (%d)" % ctx.p.total, c["bytes"] + sum(got.values()) >= 0.9 * ctx.p.total,
                      "web %d + peer %r" % (c["bytes"], got))
    try:
        return xfer(sw, spec, seeders, [leecher], label=label, post=post, seeder_limit_kbps=seeder_limit_kbps, deadline=240)
    finally:
        ws_admin(rate=0)


def ws_scenario(sw, leecher, seeder):
    sw.baseline(utp=False)
    return [ws_round(sw, "ws_one", [], leecher, "ws-alone %s ws_one (single file, 6 MiB)" % leecher),
            ws_round(sw, "ws_multi", [], leecher, "ws-alone %s ws_multi (5 files, nested, 0-byte, 1-byte, non-ASCII)" % leecher),
            ws_round(sw, "ws_mixed", [seeder], leecher, "ws+peer %s<-%s ws_mixed (24 MiB; web seed 150 kB/s per connection, peer limited to 2000 kB/s)" % (leecher, seeder),
                     ws_rate=150000, seeder_limit_kbps=2000)]


@scenario("u7-ws-rs", "U7 web seeds: Rust leecher completes from the web seed alone and from web seed + reference peer")
def u7_ws_rs(sw):
    return ws_scenario(sw, "rs1", "ref1")


@scenario("u7-ws-ref", "U7 web seeds: reference leecher completes from the web seed alone and from web seed + Rust peer")
def u7_ws_ref(sw):
    return ws_scenario(sw, "ref1", "rs1")


@scenario("u7-ws-control", "U7 web seeds control: web seed + peer for reference<-reference and Rust<-Rust")
def u7_ws_control(sw):
    sw.baseline(utp=False)
    out = []
    for lch, sd in (("ref1", "ref2"), ("rs1", "rs2")):
        out.append(ws_round(sw, "ws_mixed", [sd], lch, "ws+peer %s<-%s ws_mixed (24 MiB; web seed 150 kB/s per connection, peer limited to 2000 kB/s)" % (lch, sd),
                            ws_rate=150000, seeder_limit_kbps=2000))
    return out


# ------------------------------------------------------------------------------------------------ LPD (BEP 14, multicast on the bridge)
def lpd_matrix(sw, seeder, leecher, label):
    sw.baseline(utp=False, lpd_enabled=True)

    def post(ctx):
        pfs, pfl = ctx.pf.get(seeder, {}), ctx.pf.get(leecher, {})
        ctx.check("a peer was learned through LPD (peers_from.from_lpd >= 1 on at least one side)", pfs.get("from_lpd", 0) + pfl.get("from_lpd", 0) >= 1,
                  "seeder %r leecher %r" % (pfs, pfl))
        ctx.check("no tracker, DHT or PEX peers: only LPD (and the incoming connection that follows)",
                  all(c.get(k, 0) == 0 for c in (pfs, pfl) for k in ("from_tracker", "from_dht", "from_pex")), "seeder %r leecher %r" % (pfs, pfl))
        ctx.check("the tracker never saw this torrent (no announce at all)", ctx.p.ih not in sw.tracker.stats()["swarms"], "tracker swarms %r" % list(sw.tracker.stats()["swarms"]))
        lv = peer_of(ctx, leecher, seeder)
        ctx.check("%s is connected to %s" % (leecher, seeder), bool(lv), "peers %r" % list(ctx.seen.get(leecher, {})))
        ctx.res["lpd"] = {"seeder": pfs, "leecher": pfl, "leecher_view_flags": lv.get("flags")}
    return [xfer(sw, "lpd", [seeder], [leecher], label="%s lpd (no tracker, multicast)" % label, post=post, deadline=400)]


@scenario("u7-lpd-rs-to-ref", "U7 LPD: Rust seeds, reference leeches; no tracker, no DHT; peers found by multicast on the bridge")
def u7_lpd_rs_to_ref(sw):
    return lpd_matrix(sw, "rs1", "ref1", "rs1>ref1")


@scenario("u7-lpd-ref-to-rs", "U7 LPD: reference seeds, Rust leeches; no tracker, no DHT")
def u7_lpd_ref_to_rs(sw):
    return lpd_matrix(sw, "ref1", "rs1", "ref1>rs1")


@scenario("u7-lpd-ref-to-ref", "U7 LPD control: reference seeds, reference leeches")
def u7_lpd_ref_to_ref(sw):
    return lpd_matrix(sw, "ref1", "ref2", "ref1>ref2")


@scenario("u7-lpd-rs-to-rs", "U7 LPD control: Rust seeds, Rust leeches")
def u7_lpd_rs_to_rs(sw):
    return lpd_matrix(sw, "rs1", "rs2", "rs1>rs2")


# ------------------------------------------------------------------------------------------------ DHT (BEP 5)
DHTLAB = "dhtlab:7000"
DHT_LAB_PORTS = list(range(7001, 7013))


def dht_stats():
    return http_json("http://%s/stats" % DHTLAB)


def dht_round(sw, S, L, label):
    """No tracker. All four daemons run DHT with `dht.bootstrap` = the 12 virtual nodes of dhtlab (libtransmission needs
    >= 9 nodes, 4 good, before it announces; see dhtlab.py). S announces the torrent (announce_peer stored by dhtlab);
    only then L is added; L must find S through get_peers (peers_from.from_dht)."""
    boot = "".join("dhtlab %d\n" % p for p in DHT_LAB_PORTS)
    for n in sw.daemons:
        with open("/cfgs/%s/dht.bootstrap" % n, "w") as f:
            f.write(boot)
    sw.baseline(utp=False, dht_enabled=False)
    for n in sw.daemons:
        set_checked(sw[n], dht_enabled=True)
    t_dht = now()

    def pre(ctx):
        sip = sw[S].resolve()
        end = now() + 150
        while True:
            st = dht_stats()
            if any(p.startswith(sip + ":") for p in st["stored"].get(ctx.p.ih, [])):
                break
            if now() > end:
                raise SwarmError("%s never announced the torrent to the DHT (lab stats: %r)" % (S, {k: st[k] for k in ("counters", "daemons")}))
            time.sleep(1)
        ctx.res["dht_ready_announce_s"] = round(now() - t_dht, 1)
        log("%s: %s announced to the DHT %.0fs after DHT start" % (label, S, now() - t_dht))
        ctx.t0 = now()

    def post(ctx):
        st = dht_stats()
        pfl, pfs = ctx.pf.get(L, {}), ctx.pf.get(S, {})
        ctx.res["dht"] = {"leecher_peers_from": pfl, "seeder_peers_from": pfs, "lab_counters": st["counters"], "lab_daemons_seen": len(st["daemons"]),
                          "lab_events_tail": st["events"][-12:]}
        ctx.check("%s learned %s through the DHT (peers_from.from_dht >= 1)" % (L, S), pfl.get("from_dht", 0) >= 1, "peers_from %r" % pfl)
        ctx.check("no tracker, LPD or PEX source at the leecher", all(pfl.get(k, 0) == 0 for k in ("from_tracker", "from_lpd", "from_pex")), "peers_from %r" % pfl)
        ctx.check("the lab stored an announce_peer from %s and answered a get_peers with values" % S,
                  st["counters"]["announce_peer"] >= 1 and st["counters"]["get_peers_with_values"] >= 1, "lab counters %r" % st["counters"])
        ctx.check("all four daemons are DHT nodes known to the lab", len(st["daemons"]) >= 4, "daemons seen %r" % list(st["daemons"]))
        ctx.check("the tracker never saw this torrent", ctx.p.ih not in sw.tracker.stats()["swarms"], "")
        ctx.check("%s is connected to %s" % (L, S), bool(peer_of(ctx, L, S)), "peers %r" % list(ctx.seen.get(L, {})))
    try:
        return xfer(sw, "dht", [S], [L], label=label, pre_leech=pre, post=post, deadline=240)
    finally:
        for n in sw.daemons:
            try:
                sw[n].session_set(dht_enabled=False)
            except Exception:  # noqa: BLE001
                pass


@scenario("u7-dht-rs-to-ref", "U7 DHT: Rust seeds, reference leeches; no tracker; DHT bootstrapped from the local dhtlab nodes")
def u7_dht_rs_to_ref(sw):
    return [dht_round(sw, "rs1", "ref1", "dht rs1>ref1")]


@scenario("u7-dht-ref-to-rs", "U7 DHT: reference seeds, Rust leeches; no tracker; local DHT lab")
def u7_dht_ref_to_rs(sw):
    return [dht_round(sw, "ref1", "rs1", "dht ref1>rs1")]


@scenario("u7-dht-ref-to-ref", "U7 DHT control: reference seeds, reference leeches; local DHT lab")
def u7_dht_ref_to_ref(sw):
    return [dht_round(sw, "ref1", "ref2", "dht ref1>ref2")]


@scenario("u7-dht-rs-to-rs", "U7 DHT control: Rust seeds, Rust leeches; local DHT lab")
def u7_dht_rs_to_rs(sw):
    return [dht_round(sw, "rs1", "rs2", "dht rs1>rs2")]


@scenario("u7-dht-daemons-only", "U7 DHT, literal variant: no lab, the daemons bootstrap from each other only (ref1>ref2, then rs1>rs2): "
                                 "libtransmission never announces with fewer than 9 nodes, so no peer is found (same for both implementations)")
def u7_dht_daemons_only(sw):
    out = []
    names = list(sw.daemons)
    for S, L in (("ref1", "ref2"), ("rs1", "rs2")):
        for n in names:
            with open("/cfgs/%s/dht.bootstrap" % n, "w") as f:
                f.write("".join("%s 51413\n" % o for o in names if o != n))
        sw.baseline(utp=False, dht_enabled=False)
        for n in names:
            set_checked(sw[n], dht_enabled=True)

        def pre(ctx):
            log("daemons-only DHT: waiting 60 s for %s to announce" % S)
            time.sleep(60)
            ctx.t0 = now()

        def post(ctx, S=S, L=L):
            pfl = ctx.pf.get(L, {})
            ctx.res["dht"] = {"leecher_peers_from": pfl, "lab_counters": dht_stats()["counters"]}
            ctx.check("%s found nothing through the DHT (from_dht == 0)" % L, pfl.get("from_dht", 0) == 0, "peers_from %r" % pfl)
            ctx.check("the lab was never contacted", sum(dht_stats()["counters"].values()) == 0, "lab counters %r" % dht_stats()["counters"])
        try:
            out.append(xfer(sw, "dht", [S], [L], label="dht-daemons-only %s>%s" % (S, L), expect="none", observe=40, pre_leech=pre, post=post))
        finally:
            for n in names:
                sw[n].session_set(dht_enabled=False)
    return out
