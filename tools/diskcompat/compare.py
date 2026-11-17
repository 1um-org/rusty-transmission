#!/usr/bin/env python3
"""Phase 4 U4: structural comparison of the on-disk output and of the RPC views of the stages run by
scripts/disk-compat.sh. Stdlib only.   compare.py --root target/disk-compat --out LOG --json JSON

Files: JSON files are compared decoded (number text and key order preserved), bencoded files decoded,
everything else byte for byte. Every file pair is also byte-compared. Volatile fields are normalised (type
still compared), the set depends on the pair mode:
  independent  two separate scenario runs: all times and counters of time
  same-input   the same input directory handled by both implementations (or by one, before/after): only
               what runs with the clock (activity-date, seeding/downloading seconds, seconds-active)
Views: raw RPC bodies, compared with the rpcdiff Differ (the U3 normalisation) after sorting torrents by hash.
"""
import argparse
import hashlib
import json
import os
import re
import sys

sys.path.insert(0, os.path.join(os.path.dirname(os.path.abspath(__file__)), "..", "rpcdiff"))
import rpcdiff  # noqa: E402

# ---------------------------------------------------------------------------------------------
# benc
# ---------------------------------------------------------------------------------------------
class BDict:
    def __init__(self, pairs):
        self.pairs = pairs
        self.d = dict(pairs)

    def keys(self):
        return [k for k, _ in self.pairs]


def bdec(b, i=0):
    c = b[i:i + 1]
    if c == b"i":
        j = b.index(b"e", i)
        return int(b[i + 1:j]), j + 1
    if c == b"l":
        i += 1
        out = []
        while b[i:i + 1] != b"e":
            v, i = bdec(b, i)
            out.append(v)
        return out, i + 1
    if c == b"d":
        i += 1
        pairs = []
        while b[i:i + 1] != b"e":
            k, i = bdec(b, i)
            v, i = bdec(b, i)
            pairs.append((k.decode("utf-8", "replace") if isinstance(k, bytes) else k, v))
        return BDict(pairs), i + 1
    j = b.index(b":", i)
    n = int(b[i:j])
    return b[j + 1:j + 1 + n], j + 1 + n


def bparse(b):
    v, i = bdec(b)
    if i != len(b):
        raise ValueError("trailing data")
    return v


def bshow(v, n=110):
    if isinstance(v, bytes):
        try:
            s = "b" + json.dumps(v.decode("utf-8"), ensure_ascii=False)
        except UnicodeDecodeError:
            s = "x" + v.hex()
    elif isinstance(v, BDict):
        s = "{" + ",".join(k for k in v.keys()) + "}"
    elif isinstance(v, list):
        s = "[" + ",".join(bshow(x, 30) for x in v) + "]"
    else:
        s = str(v)
    return s if len(s) <= n else s[:n - 3] + "..."


# ---------------------------------------------------------------------------------------------
# generic structural diff over (JObj | BDict | list | scalar)
# ---------------------------------------------------------------------------------------------
def kind(v):
    if isinstance(v, rpcdiff.JObj) or isinstance(v, BDict):
        return "dict"
    if isinstance(v, list):
        return "list"
    if isinstance(v, rpcdiff.Num):
        return "int" if v.is_int else "float"
    if isinstance(v, bool):
        return "bool"
    if isinstance(v, int):
        return "int"
    if isinstance(v, bytes):
        return "bytes"
    if v is None:
        return "null"
    return "str"


def show(v):
    if isinstance(v, (bytes, BDict)) or (isinstance(v, list) and any(isinstance(x, (bytes, BDict)) for x in v)):
        return bshow(v)
    return rpcdiff.abbrev(v, 110)


def sval(v):
    return v.text if isinstance(v, rpcdiff.Num) else v


def dwalk(path, a, b, norm, out):
    """norm: set of key names whose value is only type-compared. out: list of (path, kind, a, b)"""
    ka, kb = kind(a), kind(b)
    if ka != kb:
        out.append((path, "type", show(a), show(b)))
        return
    if ka == "dict":
        keys_a, keys_b = a.keys(), b.keys()
        for k in keys_a:
            if k not in b.d:
                out.append((path + "." + k, "missing-in-B", show(a.d[k]), None))
        for k in keys_b:
            if k not in a.d:
                out.append((path + "." + k, "extra-in-B", None, show(b.d[k])))
        common = [k for k in keys_a if k in b.d]
        if [k for k in keys_a if k in b.d] != [k for k in keys_b if k in a.d]:
            out.append((path or "$", "key-order", ",".join(keys_a)[:100], ",".join(keys_b)[:100]))
        for k in common:
            p = path + "." + k
            if k in norm:
                if kind(a.d[k]) != kind(b.d[k]):
                    out.append((p, "type", show(a.d[k]), show(b.d[k])))
                continue
            dwalk(p, a.d[k], b.d[k], norm, out)
    elif ka == "list":
        if len(a) != len(b):
            out.append((path, "list-length", "len %d" % len(a), "len %d" % len(b)))
        for i, (x, y) in enumerate(zip(a, b)):
            dwalk("%s[%d]" % (path, i), x, y, norm, out)
    elif ka in ("int", "float"):
        if sval(a) != sval(b):
            same = isinstance(a, rpcdiff.Num) and isinstance(b, rpcdiff.Num) and a.val() == b.val()
            out.append((path, "numfmt" if same else "value", sval(a), sval(b)))
    elif a != b:
        out.append((path, "value", show(a), show(b)))


# volatile keys per file kind and mode
RESUME_CLOCK = {"activity-date", "seeding-time-seconds", "downloading-time-seconds"}
RESUME_ALL = RESUME_CLOCK | {"added-date", "done-date", "edit-date"}
STATS_CLOCK = {"seconds-active"}
PW_RE = re.compile(r"^\{[0-9a-f]{40}.{8}$")


def cmp_file(rel, pa, pb, mode):
    """-> (byte_identical, [diffs]) ; diffs are (path, kind, a, b)"""
    a, b = open(pa, "rb").read(), open(pb, "rb").read()
    ident = a == b
    out = []
    base = os.path.basename(rel)
    try:
        if base.endswith(".json"):
            ja, jb = rpcdiff.jparse(a.decode("utf-8")), rpcdiff.jparse(b.decode("utf-8"))
            norm = set()
            if base == "stats.json":
                norm = STATS_CLOCK
            if base == "settings.json":
                for k in ("rpc-password",):  # salted hash: random salt per save
                    if isinstance(ja.d.get(k), str) and isinstance(jb.d.get(k), str) and PW_RE.match(ja.d[k]) and PW_RE.match(jb.d[k]):
                        norm = norm | {k}
                if mode == "random-port":
                    norm = norm | {"peer-port"}
            dwalk("", ja, jb, norm, out)
        elif base.endswith(".resume") or base.endswith(".torrent") or base == "dht.dat":
            ja, jb = bparse(a), bparse(b)
            norm = set()
            if base.endswith(".resume"):
                norm = RESUME_ALL if mode == "independent" else RESUME_CLOCK
            dwalk("", ja, jb, norm, out)
            for name, v in (("A", ja), ("B", jb)):
                if isinstance(v, BDict) and v.keys() != sorted(v.keys()):
                    out.append(("$", "unsorted-keys-" + name, None, None))
        else:
            if not ident:
                out.append(("(bytes)", "bytes", "%d bytes sha1 %s" % (len(a), hashlib.sha1(a).hexdigest()[:12]),
                            "%d bytes sha1 %s" % (len(b), hashlib.sha1(b).hexdigest()[:12])))
    except Exception as e:  # undecodable: byte compare
        if not ident:
            out.append(("(parse)", "parse-error", repr(e)[:100], None))
    return ident, out


def tree(root):
    res = {}
    for d, _, fs in os.walk(root):
        for f in fs:
            p = os.path.join(d, f)
            res[os.path.relpath(p, root)] = p
    return res


def compare_trees(label, ra, rb, mode, results, data=False):
    ta, tb = tree(ra), tree(rb)
    rec = {"label": label, "A": ra, "B": rb, "mode": mode, "only_a": sorted(set(ta) - set(tb)),
           "only_b": sorted(set(tb) - set(ta)), "files": []}
    for rel in sorted(set(ta) & set(tb)):
        if rel in ("cfg/lock", "lock"):
            continue
        if data:
            ha = hashlib.sha256(open(ta[rel], "rb").read()).hexdigest()
            hb = hashlib.sha256(open(tb[rel], "rb").read()).hexdigest()
            rec["files"].append({"file": rel, "bytes_identical": ha == hb, "diffs": [] if ha == hb else [("(bytes)", "bytes", ha[:12], hb[:12])]})
            continue
        ident, diffs = cmp_file(rel, ta[rel], tb[rel], mode)
        rec["files"].append({"file": rel, "bytes_identical": ident, "diffs": diffs})
    results["trees"].append(rec)


# ---------------------------------------------------------------------------------------------
# views
# ---------------------------------------------------------------------------------------------
class IdLegacy:
    def canon(self, k):
        return k


def load_views(d):
    p = os.path.join(d, "views.json")
    if not os.path.exists(p):
        return None
    return json.load(open(p))


def prep_view(text, drop_ids=False):
    j = rpcdiff.jparse(text)
    try:
        res = j.d["result"]
        ts = res.d.get("torrents")
        if isinstance(ts, list):
            ts.sort(key=lambda t: t.d.get("hash_string", ""))
        gs = res.d.get("group")  # group_get: creation order before a restart, file (sorted) order after
        if isinstance(gs, list):
            gs.sort(key=lambda g: g.d.get("name", ""))
    except (KeyError, AttributeError):
        pass
    return j


VOLATILE_ALWAYS = {"activity_date", "start_date", "manual_announce_time", "last_announce_time", "last_announce_start_time",
                   "next_announce_time", "last_scrape_time", "last_scrape_start_time", "next_scrape_time",
                   "rate_download", "rate_upload", "rate_to_client", "rate_to_peer", "download_speed", "upload_speed",
                   "piece_download_speed_kbps", "piece_upload_speed_kbps", "eta", "eta_idle", "seconds_downloading",
                   "seconds_seeding", "seconds_active", "peer_id", "download_dir_free_space", "session_id",
                   "edit_date"}  # edit_date is not saved: set to the load time
PERSISTED_TIMES = {"added_date", "done_date"}


def diff_views(va, vb, level, keys=("session_get", "torrent_get", "group_get"), drop_id=False, extra_ignore=()):
    """level 'u3': the U3 normalisation table; 'strict': persisted times (added/done/edit) compared exactly"""
    saved = dict(rpcdiff.NORMALISE)
    try:
        if level == "strict":
            for k in list(rpcdiff.NORMALISE):
                if k not in VOLATILE_ALWAYS:
                    rpcdiff.NORMALISE.pop(k)
        for k in extra_ignore:
            rpcdiff.NORMALISE[k] = "random per start: type only"
        if drop_id:
            rpcdiff.NORMALISE["id"] = "ids are assigned in load order"
        out = {}
        for k in keys:
            d = rpcdiff.Differ(IdLegacy())
            ja, jb = prep_view(va[k]), prep_view(vb[k])
            # response envelope id: the call counters differ between runs
            d.walk("", ja, jb)
            out[k] = [(x["path"], x["kind"], x["ref"], x["rust"]) for x in d.diffs]
        return out
    finally:
        rpcdiff.NORMALISE.clear()
        rpcdiff.NORMALISE.update(saved)


def cum_stats(v):
    try:
        return json.loads(v["session_stats"])["result"]["cumulative_stats"]
    except (KeyError, TypeError, ValueError):
        return {}


def ntorrents(views):
    try:
        return len(prep_view(views["torrent_get"]).d["result"].d["torrents"])
    except (KeyError, AttributeError, TypeError):
        return None


def stats_check(label, before, after, results, same_session=False):
    """persisted counters: after >= before, session_count +1, everything else equal"""
    if not before or not after:
        return
    cb, ca = cum_stats(before), cum_stats(after)
    rows = []
    for k in sorted(set(cb) | set(ca)):
        b, a = cb.get(k), ca.get(k)
        if k == "session_count":
            ok = a is not None and b is not None and a == b + 1
            exp = "after = before + 1"
        elif k == "seconds_active":
            ok = a is not None and b is not None and a >= b
            exp = "after >= before"
        else:
            ok = a == b
            exp = "equal"
        rows.append({"key": k, "before": b, "after": a, "expect": exp, "ok": ok})
    results["stats"].append({"label": label, "rows": rows})


def view_pair(label, da, db, level, results, keys=("session_get", "torrent_get", "group_get"), drop_id=False, note="", extra_ignore=()):
    va, vb = load_views(da), load_views(db)
    if not va or not vb:
        results["views"].append({"label": label, "error": "missing views.json (%s, %s)" % (da, db)})
        return None
    diffs = diff_views(va["views"], vb["views"], level, keys, drop_id, extra_ignore)
    ntor, ntor_b = ntorrents(va["views"]), ntorrents(vb["views"])
    if ntor is None or ntor_b is None:
        results["views"].append({"label": label, "error": "torrents list missing (%s, %s)" % (ntor, ntor_b)})
        return None
    results["views"].append({"label": label, "level": level, "note": note, "n_torrents": [ntor, ntor_b], "diffs": diffs})
    return va["views"], vb["views"]


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("--root", required=True)
    ap.add_argument("--out", required=True)
    ap.add_argument("--json", required=True)
    a = ap.parse_args()
    R = a.root
    P = lambda *x: os.path.join(R, *x)  # noqa: E731
    results = {"trees": [], "views": [], "stats": [], "meta": {}}
    exists = lambda n: os.path.isdir(P(n))  # noqa: E731

    # ---- scenario logs and exits ---------------------------------------------------------------
    for n in sorted(os.listdir(R)):
        if os.path.exists(P(n, "exit.txt")):
            results["meta"][n] = {"exit": open(P(n, "exit.txt")).read().strip(),
                                  "scenario": open(P(n, "scenario.txt")).read().strip().splitlines()[-3:] if os.path.exists(P(n, "scenario.txt")) else []}

    # ---- stage A -------------------------------------------------------------------------------
    if exists("A-ref") and exists("A-rust"):
        compare_trees("A cfg: ref vs rust (independent runs of the same scenario)", P("A-ref/cfg"), P("A-rust/cfg"), "independent", results)
        compare_trees("A data (/dl): ref vs rust", P("A-ref/dl"), P("A-rust/dl"), "independent", results, data=True)
        compare_trees("A data (/dl2): ref vs rust", P("A-ref/dl2"), P("A-rust/dl2"), "independent", results, data=True)
        view_pair("A views: ref vs rust (before stop, independent runs)", P("A-ref"), P("A-rust"), "u3", results,
                  keys=("session_get", "torrent_get", "group_get", "session_stats"))
    # ---- stage B -------------------------------------------------------------------------------
    for src in ("ref", "rust"):
        if not exists("A-" + src):
            continue
        for impl in ("ref", "rust"):
            n = "B-%s-by-%s" % (src, impl)
            if not exists(n):
                continue
            compare_trees("B cfg: A-%s written, started by %s, rewritten  vs  A-%s" % (src, impl, src), P("A-" + src, "cfg"), P(n, "cfg"), "same-input", results)
            compare_trees("B data (/dl) after %s vs A-%s" % (impl, src), P("A-" + src, "dl"), P(n, "dl"), "same-input", results, data=True)
            view_pair("B views: A-%s before stop (%s) vs %s after load (U3 normalisation, ids ignored)" % (src, src, impl),
                      P("A-" + src), P(n), "u3", results, drop_id=True)
            view_pair("B views strict: A-%s before stop vs %s after load (added/done dates exact, ids ignored)" % (src, impl),
                      P("A-" + src), P(n), "strict", results, drop_id=True)
            va, vb = load_views(P("A-" + src)), load_views(P(n))
            if va and vb:
                stats_check("stats A-%s -> %s" % (src, impl), va["views"], vb["views"], results)
        if exists("B-%s-by-ref" % src) and exists("B-%s-by-rust" % src):
            compare_trees("B cfg: same input A-%s, ref-rewritten vs rust-rewritten" % src, P("B-%s-by-ref" % src, "cfg"), P("B-%s-by-rust" % src, "cfg"), "same-input", results)
            view_pair("B views: same input A-%s, ref vs rust (strict, ids exact)" % src, P("B-%s-by-ref" % src), P("B-%s-by-rust" % src), "strict", results,
                      keys=("session_get", "torrent_get", "group_get"))
    # ---- stage C: round trips --------------------------------------------------------------------
    for n, src, mid in (("C-ref-rust-ref", "ref", "B-ref-by-rust"), ("C-rust-ref-rust", "rust", "B-rust-by-ref")):
        if not exists(n):
            continue
        compare_trees("C cfg %s: round trip result vs original A-%s" % (n, src), P("A-" + src, "cfg"), P(n, "cfg"), "same-input", results)
        compare_trees("C cfg %s: round trip result vs its input (%s)" % (n, mid), P(mid, "cfg"), P(n, "cfg"), "same-input", results)
        view_pair("C views %s: vs A-%s before stop (U3 normalisation, ids ignored)" % (n, src), P("A-" + src), P(n), "u3", results, drop_id=True)
        view_pair("C views strict %s: vs A-%s before stop" % (n, src), P("A-" + src), P(n), "strict", results, drop_id=True)
        sa, sb = load_views(P("A-" + src)), load_views(P(n))
        if sa and sb:
            # two restarts: session_count + 2 expected
            cb, ca = cum_stats(sa["views"]), cum_stats(sb["views"])
            results["stats"].append({"label": "stats A-%s -> %s (two restarts)" % (src, n), "rows": [
                {"key": k, "before": cb.get(k), "after": ca.get(k), "expect": "after = before + 2" if k == "session_count" else ("after >= before" if k == "seconds_active" else "equal"),
                 "ok": (ca.get(k) is not None and cb.get(k) is not None and ca.get(k) == cb.get(k) + 2) if k == "session_count" else ((ca.get(k) is not None and cb.get(k) is not None and ca.get(k) >= cb.get(k)) if k == "seconds_active" else ca.get(k) == cb.get(k))}
                for k in sorted(cb)]})
        view_pair("C views %s vs the middle step %s (ids exact, strict)" % (n, mid), P(mid), P(n), "strict", results)
    # ---- cold cases ----------------------------------------------------------------------------
    for src in ("ref", "rust"):
        for impl in ("ref", "rust"):
            n = "cold1-%s-by-%s" % (src, impl)
            if exists(n):
                ta = P("A-%s/cfg/settings.json" % src)
                tb = P(n, "cfg/settings.json")
                if os.path.exists(ta) and os.path.exists(tb):
                    ident, diffs = cmp_file("settings.json", ta, tb, "same-input")
                    results["trees"].append({"label": "cold1 settings.json: written by %s, loaded and rewritten by %s vs the original" % (src, impl),
                                             "A": ta, "B": tb, "mode": "same-input", "only_a": [], "only_b": [],
                                             "files": [{"file": "settings.json", "bytes_identical": ident, "diffs": diffs}]})
        if exists("cold1-%s-by-ref" % src) and exists("cold1-%s-by-rust" % src):
            compare_trees("cold1-%s: files written by ref vs by rust" % src, P("cold1-%s-by-ref" % src, "cfg"), P("cold1-%s-by-rust" % src, "cfg"), "same-input", results)
            view_pair("cold1-%s views: ref vs rust (settings.json only; strict)" % src, P("cold1-%s-by-ref" % src), P("cold1-%s-by-rust" % src), "strict", results,
                      keys=("session_get", "group_get"))
            if exists("A-" + src):
                for impl in ("ref", "rust"):
                    view_pair("cold1-%s views: %s after load vs A-%s before stop (session only)" % (src, impl, src), P("A-" + src), P("cold1-%s-by-%s" % (src, impl)), "u3", results, keys=("session_get",))
    if exists("cold2-by-ref") and exists("cold2-by-rust"):
        compare_trees("cold2 (schedule on, random port on start): files by ref vs by rust (peer-port normalised)", P("cold2-by-ref/cfg"), P("cold2-by-rust/cfg"), "random-port", results)
        view_pair("cold2 views: ref vs rust (session_get; peer_port random per start, type only)", P("cold2-by-ref"), P("cold2-by-rust"), "strict", results, keys=("session_get",), extra_ignore=("peer_port",))
        for impl in ("ref", "rust"):
            p = P("cold2-by-%s/cfg/settings.json" % impl)
            if os.path.exists(p):
                s = json.load(open(p))
                results["meta"]["cold2-by-%s-peer-port" % impl] = {"peer-port": s.get("peer-port"), "in 50000..60000": 50000 <= s.get("peer-port", 0) <= 60000,
                                                                  "peer-port-random-on-start": s.get("peer-port-random-on-start"),
                                                                  "alt-speed-time-enabled": s.get("alt-speed-time-enabled"), "alt-speed-enabled": s.get("alt-speed-enabled")}
    if exists("cold3-by-ref") and exists("cold3-by-rust"):
        compare_trees("cold3 (torrents/ only, no resume): files by ref vs by rust", P("cold3-by-ref/cfg"), P("cold3-by-rust/cfg"), "independent", results)
        view_pair("cold3 views: ref vs rust (torrents loaded from torrents/ only; U3 normalisation, ids exact)", P("cold3-by-ref"), P("cold3-by-rust"), "u3", results,
                  keys=("session_get", "torrent_get", "group_get"))
        for impl in ("ref", "rust"):
            t = tree(P("cold3-by-%s/cfg" % impl))
            results["meta"]["cold3-by-%s-files" % impl] = sorted(t)
    if exists("cold4-by-ref") and exists("cold4-by-rust"):
        compare_trees("cold4 (damaged dir): files by ref vs by rust", P("cold4-by-ref/cfg"), P("cold4-by-rust/cfg"), "independent", results)
        view_pair("cold4 views: ref vs rust (damaged dir; U3 normalisation, ids exact)", P("cold4-by-ref"), P("cold4-by-rust"), "u3", results,
                  keys=("session_get", "torrent_get", "group_get"))
        for impl in ("ref", "rust"):
            results["meta"]["cold4-by-%s-files" % impl] = sorted(tree(P("cold4-by-%s/cfg" % impl)))
    write_report(results, a.out, a.json)


def fmt_diff(d, n=130):
    p, k, x, y = d
    s = "    %-13s %s" % (k, p)
    if x is not None or y is not None:
        s += "   A=%s   B=%s" % (x, y)
    return s[:n + 60]


def write_report(results, out, jout):
    L = []
    L.append("# disk-compat (Phase 4 U4)")
    L.append("")
    L.append("## runs")
    for k, v in results["meta"].items():
        L.append("%s: %s" % (k, v))
    L.append("")
    L.append("## file comparisons (A = first side, B = second side)")
    for t in results["trees"]:
        n_id = sum(1 for f in t["files"] if f["bytes_identical"])
        n_diff = [f for f in t["files"] if f["diffs"]]
        L.append("")
        L.append("### %s  [mode %s]" % (t["label"], t["mode"]))
        L.append("files in both: %d, byte-identical: %d, with differences after normalisation: %d; only in A: %d, only in B: %d" %
                 (len(t["files"]), n_id, len(n_diff), len(t["only_a"]), len(t["only_b"])))
        for f in t["only_a"]:
            L.append("  only in A: " + f)
        for f in t["only_b"]:
            L.append("  only in B: " + f)
        nonident_ok = [f["file"] for f in t["files"] if not f["bytes_identical"] and not f["diffs"]]
        if nonident_ok:
            L.append("  not byte-identical but equal after normalisation: " + ", ".join(nonident_ok))
        for f in n_diff:
            L.append("  FILE %s (byte-identical: %s)" % (f["file"], f["bytes_identical"]))
            for d in f["diffs"][:40]:
                L.append(fmt_diff(d))
            if len(f["diffs"]) > 40:
                L.append("    ... %d more" % (len(f["diffs"]) - 40))
    L.append("")
    L.append("## RPC view comparisons")
    for v in results["views"]:
        L.append("")
        if "error" in v:
            L.append("### %s: %s" % (v["label"], v["error"]))
            continue
        tot = sum(len(x) for x in v["diffs"].values())
        L.append("### %s  [normalisation %s; torrents %s]  differences: %d" % (v["label"], v["level"], v["n_torrents"], tot))
        for k, ds in v["diffs"].items():
            for d in ds[:30]:
                L.append("  %s:" % k + fmt_diff(d).strip())
            if len(ds) > 30:
                L.append("  %s: ... %d more" % (k, len(ds) - 30))
    L.append("")
    L.append("## cumulative stats persistence")
    for s in results["stats"]:
        bad = [r for r in s["rows"] if not r["ok"]]
        L.append("%s: %s" % (s["label"], "OK" if not bad else "MISMATCH"))
        for r in s["rows"]:
            L.append("   %-18s before=%s after=%s expect %s %s" % (r["key"], r["before"], r["after"], r["expect"], "ok" if r["ok"] else "FAIL"))
    open(out, "w").write("\n".join(L) + "\n")
    json.dump(results, open(jout, "w"), indent=1, default=str)
    print("wrote", out, jout)
    tot_f = sum(1 for t in results["trees"] for f in t["files"] if f["diffs"])
    tot_v = sum(sum(len(x) for x in v["diffs"].values()) for v in results["views"] if "diffs" in v)
    print("file pairs with differences: %d; view differences: %d" % (tot_f, tot_v))


if __name__ == "__main__":
    main()
