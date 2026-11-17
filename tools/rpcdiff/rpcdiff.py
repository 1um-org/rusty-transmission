#!/usr/bin/env python3
"""RPC differential harness (Phase 4 U3): send one request sequence to the C++ reference daemon and
to the Rust daemon, normalise volatile fields, diff the JSON structurally. Stdlib only.

Usage: rpcdiff.py run   --group NAME --corpus DIR --data DIR --ref HOST --rust HOST --out FILE [--style legacy|jsonrpc]
       rpcdiff.py (imported by report.py for the shared helpers)

One `run` executes one corpus group (one JSONL file) against a freshly started daemon pair and writes
a JSON result file: one record per request with both raw responses, the normalised-field events and
the list of differences.
"""
import argparse
import base64
import gzip
import zlib
import hashlib
import http.client
import json
import os
import re
import socket
import sys
import time

# ---------------------------------------------------------------------------------------------
# Normalisation table: canonical (snake_case) key -> reason. Only the TYPE of such a value is
# compared; the values of both sides are recorded as an example in the report.
# ---------------------------------------------------------------------------------------------
NORMALISE = {
    "session_id": "random per-daemon CSRF token",
    "activity_date": "wall-clock timestamp of the run",
    "added_date": "wall-clock timestamp of the run",
    "start_date": "wall-clock timestamp of the run",
    "done_date": "wall-clock timestamp of the run",
    "edit_date": "wall-clock timestamp of the run",
    "manual_announce_time": "wall-clock timestamp of the run",
    "last_announce_time": "wall-clock timestamp of the run",
    "last_announce_start_time": "wall-clock timestamp of the run",
    "next_announce_time": "wall-clock timestamp of the run",
    "last_scrape_time": "wall-clock timestamp of the run",
    "last_scrape_start_time": "wall-clock timestamp of the run",
    "next_scrape_time": "wall-clock timestamp of the run",
    "rate_download": "transfer rate (time dependent)",
    "rate_upload": "transfer rate (time dependent)",
    "rate_to_client": "transfer rate (time dependent)",
    "rate_to_peer": "transfer rate (time dependent)",
    "download_speed": "transfer rate (time dependent)",
    "upload_speed": "transfer rate (time dependent)",
    "piece_download_speed_kbps": "transfer rate (time dependent)",
    "piece_upload_speed_kbps": "transfer rate (time dependent)",
    "eta": "depends on rates",
    "eta_idle": "depends on rates and idle time",
    "seconds_downloading": "elapsed time",
    "seconds_seeding": "elapsed time",
    "seconds_active": "elapsed time",
    "peer_id": "random peer id",
    "download_dir_free_space": "free space of the container file system",
    "size_bytes": "free space of the container file system (free_space) / unit base",
    "total_size_fs": "capacity of the container file system",
}
# size_bytes is also the key of the `units` object (a constant): only free_space's one is volatile.
# total_size is a torrent field (constant) and the free_space capacity: handled by path below.
# size_bytes is also a key of the constant `units` object and total_size a constant torrent field:
# only the top-level (free_space response) occurrences are volatile.
NORMALISE_TOP = {
    "size_bytes": "free space of the container file system (free_space)",
    "total_size": "capacity of the container file system (free_space)",
}
NORMALISE.pop("size_bytes")
NORMALISE.pop("total_size_fs")
# keys that are volatile only inside a given parent object: (parent key, key) -> reason.
# The tracker bookkeeping depends on the announcer's randomised retry timing (announcer.cc), so two runs of the
# very same daemon differ here (see the SELF=1 noise-floor run in docs/phase4/U3-rpc.md).
_TRK = "announcer retry timing is randomised (jitter); state at the instant of the query differs between runs"
NORMALISE_SCOPED = {("tracker_stats", k): _TRK for k in (
    "announce_state", "scrape_state", "has_announced", "has_scraped", "last_announce_result", "last_scrape_result",
    "last_announce_succeeded", "last_announce_timed_out", "last_scrape_succeeded", "last_scrape_timed_out",
    "last_announce_peer_count", "seeder_count", "leecher_count", "download_count", "downloader_count")}
# in a multi-tracker tier the 'current' tracker rotates at the first announce failure (announcer.cc tr_tier::use_next_tracker)
NORMALISE_SCOPED[("tracker_stats", "is_backup")] = "tier rotates to the next tracker at the first announce failure (timing)"
if os.environ.get("RPCDIFF_NO_SCOPED"):  # evidence run: show what the scoped normalisation hides
    NORMALISE_SCOPED = {}
IGNORE_HEADERS = {"date", "content-length", "connection", "keep-alive", "transfer-encoding"}
VALUE_ONLY_PRESENCE_HEADERS = {"x-transmission-session-id"}


# ---------------------------------------------------------------------------------------------
# JSON with preserved number text and key order
# ---------------------------------------------------------------------------------------------
class Num:
    __slots__ = ("text", "is_int")

    def __init__(self, text, is_int):
        self.text = text
        self.is_int = is_int

    def val(self):
        try:
            return int(self.text) if self.is_int else float(self.text)
        except ValueError:
            return float("nan")

    def __repr__(self):
        return self.text


class JObj:
    __slots__ = ("pairs", "d")

    def __init__(self, pairs):
        self.pairs = pairs
        self.d = dict(pairs)

    def keys(self):
        return [k for k, _ in self.pairs]


def jparse(text):
    return json.loads(
        text,
        object_pairs_hook=JObj,
        parse_int=lambda s: Num(s, True),
        parse_float=lambda s: Num(s, False),
        parse_constant=lambda s: Num(s, False),
    )


def jdump(v):
    if isinstance(v, Num):
        return v.text
    if isinstance(v, JObj):
        return "{" + ",".join(json.dumps(k) + ":" + jdump(x) for k, x in v.pairs) + "}"
    if isinstance(v, list):
        return "[" + ",".join(jdump(x) for x in v) + "]"
    return json.dumps(v, ensure_ascii=False)


def tname(v):
    if isinstance(v, Num):
        return "int" if v.is_int else "float"
    if isinstance(v, JObj):
        return "object"
    if isinstance(v, list):
        return "array"
    if v is None:
        return "null"
    if isinstance(v, bool):
        return "bool"
    return "string"


def abbrev(v, n=160):
    s = jdump(v) if not isinstance(v, str) else json.dumps(v, ensure_ascii=False)
    return s if len(s) <= n else s[: n - 3] + "..."


# ---------------------------------------------------------------------------------------------
# legacy key names (generated by gen_corpus.py from libtransmission/api-compat.cc)
# ---------------------------------------------------------------------------------------------
class Legacy:
    def __init__(self, path):
        d = json.load(open(path))
        self.to_legacy_key = d["rpc_keys"]  # snake -> legacy (RpcKeys table)
        self.to_snake = {}
        for snake, leg in self.to_legacy_key.items():
            self.to_snake[snake] = snake
            self.to_snake[leg] = snake
        for snake, leg in d["session_keys"].items():  # settings.json style keys (snake <-> kebab)
            self.to_snake.setdefault(snake, snake)
            self.to_snake.setdefault(leg, snake)

    def canon(self, key):
        return self.to_snake.get(key, key)

    def conv_name(self, name, method):
        if name == "download_dir" and method in ("torrent_get", "torrent_set"):
            return "downloadDir"
        return self.to_legacy_key.get(name, name)

    def conv_body(self, body):
        """jsonrpc-style request (dict) -> legacy request"""
        if isinstance(body, list):
            return [self.conv_body(x) for x in body]
        if not isinstance(body, dict):
            return body
        method = body.get("method")
        out = {}
        for k, v in body.items():
            if k == "jsonrpc":
                continue
            if k == "id":
                out["tag"] = v
            elif k == "method" and isinstance(v, str):
                out["method"] = self.conv_name(v, None)
            elif k == "params":
                out["arguments"] = self.conv_params(v, method)
            else:
                out[k] = v
        return out

    def conv_params(self, p, method):
        if isinstance(p, dict):
            r = {}
            for k, v in p.items():
                nk = self.conv_name(k, method)
                if k in ("fields",) and isinstance(v, list):
                    v = [self.conv_name(x, method) if isinstance(x, str) else x for x in v]
                if k == "ids" and v == "recently_active":
                    v = "recently-active"
                r[nk] = v
            return r
        return p


# ---------------------------------------------------------------------------------------------
# fixtures: torrent hashes and templating
# ---------------------------------------------------------------------------------------------
def _bdec(b, i):
    c = b[i : i + 1]
    if c == b"i":
        j = b.index(b"e", i)
        return int(b[i + 1 : j]), j + 1
    if c == b"l":
        i += 1
        out = []
        while b[i : i + 1] != b"e":
            v, i = _bdec(b, i)
            out.append(v)
        return out, i + 1
    if c == b"d":
        i += 1
        out = {}
        while b[i : i + 1] != b"e":
            k, i = _bdec(b, i)
            s = i
            v, i = _bdec(b, i)
            out[k] = (v, s, i)
        return out, i + 1
    j = b.index(b":", i)
    n = int(b[i:j])
    return b[j + 1 : j + 1 + n], j + 1 + n


def torrent_hash(path):
    b = open(path, "rb").read()
    d, _ = _bdec(b, 0)
    _, s, e = d[b"info"]
    return hashlib.sha1(b[s:e]).hexdigest()


class Templ:
    def __init__(self, data):
        self.tdir = os.path.join(data, "torrents")

    def sub(self, v):
        if isinstance(v, str):
            if v.startswith("@b64:"):
                return base64.b64encode(open(os.path.join(self.tdir, v[5:] + ".torrent"), "rb").read()).decode()
            if v.startswith("@hash:"):
                return torrent_hash(os.path.join(self.tdir, v[6:] + ".torrent"))
            if v.startswith("@HASH:"):
                return torrent_hash(os.path.join(self.tdir, v[6:] + ".torrent")).upper()
            if v.startswith("@file:"):
                return os.path.join("/data/torrents", v[6:] + ".torrent")
            if v.startswith("@repeat:"):
                ch, n = v[8:].rsplit(":", 1)
                return ch * int(n)
            if re.match(r"@[A-Za-z_]+:", v):
                raise ValueError("unknown template token %r" % v)
            return v
        if isinstance(v, list):
            return [self.sub(x) for x in v]
        if isinstance(v, dict):
            return {k: self.sub(x) for k, x in v.items()}
        return v

    def sub_raw(self, s):
        """raw text bodies: {{b64:name}}, {{hash:name}}"""
        while "{{" in s:
            a = s.index("{{")
            b = s.index("}}", a)
            tok = s[a + 2 : b]
            kind, _, name = tok.partition(":")
            if kind == "repeat":
                ch, n = name.rsplit(":", 1)
                rep = ch * int(n)
            elif kind == "deep_array":
                rep = "[" * int(name) + "]" * int(name)
            elif kind == "deep_object":
                rep = '{"a":' * int(name) + "1" + "}" * int(name)
            elif kind == "deep_params_array":
                rep = "[" * int(name) + "]" * int(name)
            elif kind == "ids_range":
                rep = ",".join(str(i) for i in range(1, int(name)))
            elif kind == "many_keys":
                rep = ",".join('"k%d":%d' % (i, i) for i in range(int(name)))
            elif kind in ("b64", "hash", "HASH", "file"):
                rep = str(self.sub("@%s:%s" % (kind, name)))
            else:
                raise ValueError("unknown template token {{%s}}" % tok)
            s = s[:a] + rep + s[b + 2 :]
        return s


# ---------------------------------------------------------------------------------------------
# HTTP
# ---------------------------------------------------------------------------------------------
class Daemon:
    def __init__(self, name, host, port=9091, timeout=20):
        self.name, self.host, self.port, self.timeout = name, host, port, timeout
        self.sid = ""
        self.dead = None  # reason string once unreachable

    def raw(self, method, path, body, headers, timeout=None):
        """one HTTP exchange; returns dict(status,hdr,body) or dict(err=...)"""
        t = time.time()
        try:
            c = http.client.HTTPConnection(self.host, self.port, timeout=timeout or self.timeout)
            hd = {"Connection": "close"}
            hd.update(headers)
            c.request(method, path, body=body, headers=hd)
            r = c.getresponse()
            data = r.read()
            hdr = {}
            for k, v in r.getheaders():
                hdr[k.lower()] = v
            c.close()
            enc = hdr.get("content-encoding", "").lower()
            try:
                if enc == "gzip":
                    data = gzip.decompress(data)
                elif enc == "deflate":
                    data = zlib.decompress(data)
            except (OSError, zlib.error):
                pass  # keep the raw bytes: a broken stream is itself a difference
            try:
                text = data.decode("utf-8")
            except UnicodeDecodeError:
                text = data.decode("latin-1")
            return {"status": r.status, "hdr": hdr, "body": text, "t": round(time.time() - t, 3)}
        except (ConnectionError, socket.timeout, http.client.HTTPException, OSError) as e:
            return {"err": "%s: %s" % (type(e).__name__, e), "t": round(time.time() - t, 3)}

    def rpc(self, body_bytes, path="/transmission/rpc", method="POST", headers=None, sid_mode="auto", timeout=None):
        if self.dead:
            return {"err": "daemon unreachable since an earlier request (%s)" % self.dead}
        headers = dict(headers or {})
        if sid_mode == "auto":
            headers["X-Transmission-Session-Id"] = self.sid
        elif sid_mode == "bad":
            headers["X-Transmission-Session-Id"] = "not-the-session-id"
        r = self.raw(method, path, body_bytes, headers, timeout)
        if sid_mode == "auto" and r.get("status") == 409 and "x-transmission-session-id" in r["hdr"]:
            self.sid = r["hdr"]["x-transmission-session-id"]
            headers["X-Transmission-Session-Id"] = self.sid
            r = self.raw(method, path, body_bytes, headers, timeout)
        if "err" in r and "timed out" in r["err"]:
            # no answer: a request that is never answered (the daemon is fine) or a daemon whose loop is stuck?
            probe = self.raw("POST", path, b'{"jsonrpc":"2.0","method":"session_stats","id":0}',
                             {"X-Transmission-Session-Id": self.sid}, 5)
            if "err" not in probe:
                r["err"] = "TimeoutError: request never answered (daemon still responsive)"
                return r
        if "err" in r:
            self.dead = r["err"]
        return r


# ---------------------------------------------------------------------------------------------
# diff
# ---------------------------------------------------------------------------------------------
class Differ:
    def __init__(self, legacy):
        self.legacy = legacy
        self.diffs = []
        self.norm = []  # (canon key, reason, ref, rust)

    def add(self, kind, path, ref, rust):
        self.diffs.append({"kind": kind, "path": path, "ref": abbrev(ref) if ref is not None else None,
                           "rust": abbrev(rust) if rust is not None else None})

    @staticmethod
    def table_to_objects(v):
        """torrent-get format=table: first row holds keys"""
        if isinstance(v, list) and v and isinstance(v[0], list) and all(isinstance(k, str) for k in v[0]):
            keys = v[0]
            return [JObj(list(zip(keys, row))) for row in v[1:] if isinstance(row, list)], keys
        return v, None

    def walk(self, path, a, b, top=False):
        ta, tb = tname(a), tname(b)
        if ta != tb:
            self.add("type", path, a, b)
            return
        if ta == "object":
            ka, kb = a.keys(), b.keys()
            for k in ka:
                if k not in b.d:
                    self.add("missing-in-rust", (path + "." + k) if path else k, a.d[k], None)
            for k in kb:
                if k not in a.d:
                    self.add("extra-in-rust", (path + "." + k) if path else k, None, b.d[k])
            common = [k for k in ka if k in b.d]
            if [k for k in ka if k in b.d] != [k for k in kb if k in a.d] and set(ka) == set(kb):
                self.add("key-order", path or "$", ka, kb)
            for k in common:
                self.walk_key(path, k, a.d[k], b.d[k])
        elif ta == "array":
            if len(a) != len(b):
                self.add("array-length", path, "len %d" % len(a), "len %d" % len(b))
            for i, (x, y) in enumerate(zip(a, b)):
                self.walk("%s[%d]" % (path, i), x, y)
        elif ta in ("int", "float"):
            if a.text != b.text:
                if a.val() == b.val():
                    self.add("numfmt", path, a, b)
                else:
                    self.add("value", path, a, b)
        elif a != b:
            self.add("value", path, a, b)

    def walk_key(self, path, k, a, b):
        p = path + "." + k if path else k
        canon = self.legacy.canon(k)
        reason = NORMALISE.get(canon)
        if reason is None and "[" in path:
            parent = re.sub(r"\[\d+\]", "", path).split(".")[-1]
            reason = NORMALISE_SCOPED.get((self.legacy.canon(parent), canon))
        if reason is None and path in ("result", "arguments"):
            reason = NORMALISE_TOP.get(canon)
        if reason:
            self.norm.append((canon, reason, a, b))
            if tname(a) != tname(b):
                self.add("type", p, a, b)
            return
        if canon == "torrents" or k == "torrents":
            a2, ka = self.table_to_objects(a)
            b2, kb = self.table_to_objects(b)
            if ka is not None and kb is not None:
                rows_a = [r for r in a[1:] if isinstance(r, list)]
                rows_b = [r for r in b[1:] if isinstance(r, list)]
                for i, (ra_, rb_) in enumerate(zip(rows_a, rows_b)):
                    if len(ra_) != len(rb_) or len(ra_) != len(ka):
                        self.add("array-length", "%s[%d]" % (p, i), "len %d (keys %d)" % (len(ra_), len(ka)), "len %d (keys %d)" % (len(rb_), len(kb)))
            if (ka is None) != (kb is None):
                self.add("type", p, a, b)
                return
            if ka is not None and ka != kb:
                self.add("value", p + "[0]", ka, kb)
            self.walk(p, a2, b2)
            return
        self.walk(p, a, b)


def style_of(body):
    if isinstance(body, dict):
        return "jsonrpc" if "jsonrpc" in body else "legacy"
    if isinstance(body, list):
        return "batch"
    return "raw"


def method_of(body):
    if isinstance(body, dict):
        m = body.get("method")
        return m if isinstance(m, str) else "(non-string method)"
    if isinstance(body, list):
        return "(batch)"
    return "(raw)"


def compare(d, ra, rb):
    """compare two transport results; fills d.diffs"""
    if "err" in ra or "err" in rb:
        if "err" in ra and "err" in rb:
            if ra["err"].split(":")[0] != rb["err"].split(":")[0] and not ra["err"].startswith("daemon unreachable"):
                d.add("transport", "", ra["err"], rb["err"])
            return
        d.add("transport", "", ra.get("err", "HTTP %s" % ra.get("status")), rb.get("err", "HTTP %s" % rb.get("status")))
        return
    if ra["status"] != rb["status"]:
        d.add("http-status", "", ra["status"], rb["status"])
    for h in sorted(set(ra["hdr"]) | set(rb["hdr"])):
        if h in IGNORE_HEADERS:
            continue
        x, y = ra["hdr"].get(h), rb["hdr"].get(h)
        if h in VALUE_ONLY_PRESENCE_HEADERS:
            if (x is None) != (y is None):
                d.add("http-header", h, x, y)
        elif x != y:
            d.add("http-header", h, x, y)
    ja = jb = None
    try:
        ja = jparse(ra["body"]) if ra["body"] else None
    except ValueError:
        ja = "<unparsable>"
    try:
        jb = jparse(rb["body"]) if rb["body"] else None
    except ValueError:
        jb = "<unparsable>"
    if ja == "<unparsable>" or jb == "<unparsable>" or ja is None or jb is None:
        ta, tb = ra["body"], rb["body"]
        for r_, name in ((ra, "a"), (rb, "b")):
            sid = r_["hdr"].get("x-transmission-session-id")
            if sid:  # 409 pages quote the session id
                if name == "a":
                    ta = ta.replace(sid, "<SESSION-ID>")
                else:
                    tb = tb.replace(sid, "<SESSION-ID>")
        if ta != tb:
            d.add("body-text", "", ta[:200], tb[:200])
        return
    if isinstance(ja, list) and isinstance(jb, list):
        # batch responses: compare element-wise (order is part of the contract)
        if len(ja) != len(jb):
            d.add("array-length", "$", "len %d" % len(ja), "len %d" % len(jb))
        for i, (x, y) in enumerate(zip(ja, jb)):
            d.walk("$[%d]" % i, x, y)
        return
    d.walk("", ja, jb)


# ---------------------------------------------------------------------------------------------
# run one group
# ---------------------------------------------------------------------------------------------
def wait_ready(dm):
    for _ in range(120):
        r = dm.raw("POST", "/transmission/rpc", b"{}", {})
        if "err" not in r:
            return True
        time.sleep(0.5)
    return False


def settle(dm, templ):
    """returns False when torrents were still checking/downloading after the 20 s budget"""
    settled = False
    for _ in range(80):
        r = dm.rpc(json.dumps({"jsonrpc": "2.0", "method": "torrent_get", "params": {"fields": ["id", "status"]}, "id": 0}).encode())
        if "err" in r:
            return True
        try:
            ts = json.loads(r["body"])["result"]["torrents"]
        except Exception:
            return True
        if not any(t.get("status") in (1, 2) for t in ts):
            settled = True
            break
        time.sleep(0.25)
    time.sleep(0.4)
    return settled


def run_group(args):
    legacy = Legacy(os.path.join(os.path.dirname(os.path.abspath(__file__)), "requests", "legacy_keys.json"))
    templ = Templ(args.data)
    steps = [json.loads(l) for l in open(os.path.join(args.corpus, args.file)) if l.strip()]
    ref = Daemon("reference", args.ref)
    rust = Daemon("rust", args.rust)
    ok_r, ok_u = wait_ready(ref), wait_ready(rust)
    result = {"group": args.group, "style": args.style, "file": args.file, "ready": [ok_r, ok_u], "steps": []}
    if not (ok_r and ok_u):
        json.dump(result, open(args.out, "w"))
        print("daemon(s) not ready", ok_r, ok_u, file=sys.stderr)
        return 1
    # prime session ids
    ref.rpc(b"{}")
    rust.rpc(b"{}")
    settle_timeout = False
    for st in steps:
        if "op" in st:
            if st["op"] == "settle":
                if not (settle(ref, templ) & settle(rust, templ)):
                    settle_timeout = True
            elif st["op"] == "sleep":
                time.sleep(st["s"])
            elif st["op"] == "await_gone":
                # seconds until the RPC port stops accepting (process gone), both daemons polled in the same loop
                res = {}
                t0 = time.time()
                pending = [ref, rust]
                while pending and time.time() - t0 < st.get("s", 60):
                    for dm in list(pending):
                        r_ = dm.raw("POST", "/transmission/rpc", b"{}", {}, 2)
                        if "err" in r_ and "timed out" not in r_["err"]:
                            res[dm.name] = round(time.time() - t0, 2)
                            res[dm.name + "_how"] = r_["err"].split(":")[0]
                            pending.remove(dm)
                            dm.dead = dm.dead or "gone"
                    time.sleep(0.25)
                for dm in pending:
                    res[dm.name] = None
                result.setdefault("await_gone", []).append({"after": result["steps"][-1]["id"] if result["steps"] else "", "seconds": res})
            continue
        if args.skip and re.search(args.skip, st["id"]):
            result.setdefault("skipped", []).append(st["id"])
            continue
        rec = {"id": st["id"], "note": st.get("note", ""), "settle_timeout": settle_timeout}
        settle_timeout = False
        hreq = st.get("http", {})
        if "raw" in st:
            body = templ.sub_raw(st["raw"])
            sent = body
            rec["style"], rec["method"] = "raw", "(raw)"
        else:
            b = templ.sub(st["body"])
            if args.style == "legacy" and not st.get("keep_style"):
                b = legacy.conv_body(b)
            body = json.dumps(b, ensure_ascii=False)
            sent = body
            rec["style"], rec["method"] = style_of(b), method_of(b)
        rec["sent"] = sent if len(sent) < 2000 else sent[:2000] + "...[%d bytes]" % len(sent)
        hd = dict(hreq.get("headers", {}))
        meth = hreq.get("method", "POST")
        path = hreq.get("path", "/transmission/rpc")
        sid_mode = hreq.get("sid", "auto")
        bodyb = None if meth in ("GET", "HEAD", "OPTIONS") and "raw" not in st and "body" not in st else sent.encode("utf-8", "surrogateescape")
        if hreq.get("nobody"):
            bodyb = None
        ra = ref.rpc(bodyb, path, meth, hd, sid_mode, st.get("timeout"))
        rb = rust.rpc(bodyb, path, meth, hd, sid_mode, st.get("timeout"))
        d = Differ(legacy)
        compare(d, ra, rb)
        rec["ref"], rec["rust"] = ra, rb
        rec["t_end"] = time.time()
        rec["diffs"] = d.diffs
        rec["norm"] = [(c, r, abbrev(a, 60), abbrev(b, 60)) for c, r, a, b in d.norm]
        result["steps"].append(rec)
        if st.get("settle"):
            if not (settle(ref, templ) & settle(rust, templ)):
                settle_timeout = True
        elif st.get("sleep"):
            time.sleep(st["sleep"])
    result["dead"] = {"reference": ref.dead, "rust": rust.dead}
    json.dump(result, open(args.out, "w"))
    n = len(result["steps"])
    nd = sum(1 for s in result["steps"] if s["diffs"])
    print("group %s: %d requests, %d with differences, dead=%s" % (args.group, n, nd, result["dead"]))
    return 0


def main():
    ap = argparse.ArgumentParser()
    sub = ap.add_subparsers(dest="cmd", required=True)
    r = sub.add_parser("run")
    r.add_argument("--group", required=True)
    r.add_argument("--file", required=True)
    r.add_argument("--corpus", required=True)
    r.add_argument("--data", required=True)
    r.add_argument("--ref", required=True)
    r.add_argument("--rust", required=True)
    r.add_argument("--out", required=True)
    r.add_argument("--style", default="jsonrpc")
    r.add_argument("--skip", default="", help="regex of step ids to skip (used for the debug build, see U3-rpc.md)")
    a = ap.parse_args()
    if a.cmd == "run":
        sys.exit(run_group(a))


if __name__ == "__main__":
    main()
