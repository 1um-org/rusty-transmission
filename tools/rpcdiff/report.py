#!/usr/bin/env python3
"""Merge the per-group result files of rpcdiff.py into ci-logs/rpc-diff-p4.log (+ a JSON digest). Stdlib only."""
import argparse
import collections
import json
import os
import re
import sys

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import rpcdiff  # noqa: E402


DOCUMENTED = set("""torrent_start torrent_start_now torrent_stop torrent_verify torrent_reannounce torrent_set torrent_get torrent_add
torrent_remove torrent_set_location torrent_rename_path session_set session_get session_stats blocklist_update port_test
session_close queue_move_top queue_move_up queue_move_down queue_move_bottom free_space group_set group_get""".split())


def read(path, default=""):
    try:
        return open(path).read().strip()
    except OSError:
        return default


def canon_path(legacy, path):
    parts = re.split(r"(\.|\[\d+\])", path)
    out = []
    for p in parts:
        if re.fullmatch(r"\[\d+\]", p or ""):
            out.append("[*]")
        elif p and p != ".":
            out.append(legacy.canon(p))
        elif p == ".":
            out.append(".")
        else:
            out.append(p or "")
    s = "".join(out)
    s = re.sub(r"^(result|arguments)(\.|$)", "R\\2", s)
    return s


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("--results", required=True)
    ap.add_argument("--manifest", required=True)
    ap.add_argument("--out", required=True)
    ap.add_argument("--json", required=True)
    a = ap.parse_args()
    legacy = rpcdiff.Legacy(os.path.join(os.path.dirname(os.path.abspath(a.manifest)), "legacy_keys.json"))
    manifest = json.load(open(a.manifest))
    meta = json.loads(read(os.path.join(a.results, "meta.json"), "{}") or "{}")
    L = []
    P = L.append
    P("RPC differential, Phase 4 U3")
    for k, v in meta.items():
        P("  %-16s %s" % (k, v))
    P("")

    groups = []
    missing = []
    for e in manifest:
        p = os.path.join(a.results, e["group"] + ".json")
        if os.path.exists(p):
            groups.append((e, json.load(open(p))))
        else:
            missing.append(e["group"])
            P("!! group %s: no result file" % e["group"])
    P("groups without result file: %d" % len(missing))
    P("")

    # ---------------- per-group summary ---------------------------------------------------------
    P("== groups")
    P("%-26s %-8s %8s %9s %8s  %s" % ("group", "style", "requests", "identical", "differ", "daemon state at end (reference / rust)"))
    tot_req = tot_ok = tot_diff = 0
    method_count = collections.Counter()
    method_diff = collections.Counter()
    classes = collections.OrderedDict()
    norm = collections.OrderedDict()
    digest = []
    for e, r in groups:
        steps = r["steps"]
        n = len(steps)
        nd = sum(1 for s in steps if s["diffs"])
        tot_req += n
        tot_diff += nd
        tot_ok += n - nd
        st = []
        for side in ("ref", "rust"):
            ex = read(os.path.join(a.results, "%s.%s.exit" % (e["group"], side)), "?")
            st.append(ex.replace("\n", " + "))
        P("%-26s %-8s %8d %9d %8d  %s / %s" % (e["group"], r["style"], n, n - nd, nd, st[0], st[1]))
        for s in steps:
            m = s["method"]
            if m == "(raw)":  # captured / malformed bodies: look inside when it is valid JSON
                try:
                    j = json.loads(s["sent"])
                    m = j.get("method") if isinstance(j, dict) else "(batch)" if isinstance(j, list) else "(raw)"
                    m = m if isinstance(m, str) else "(raw)"
                except ValueError:
                    m = "(raw)" if s["sent"] else "(raw)"
            if not m.startswith("("):
                m = legacy.canon(m.replace("-", "_"))
                if m not in DOCUMENTED:
                    m = "(unknown / odd method name)"
            if m == "(raw)" and s["ref"].get("status") is not None and s["sent"] == "" and s["id"].startswith(("http.", "auth.", "hostwl.", "ipwl.")):
                m = "(http-level request)"
            elif m == "(raw)":
                m = "(not valid JSON / not an object)"
            method_count[m] += 1
            if s["diffs"]:
                method_diff[m] += 1
            for c, reason, ra, rb in s["norm"]:
                ent = norm.setdefault(c, {"reason": reason, "count": 0, "example": (ra, rb, s["id"])})
                ent["count"] += 1
            for d in s["diffs"]:
                key = (d["kind"], canon_path(legacy, d["path"]))
                cl = classes.setdefault(key, {"count": 0, "reqs": set(), "groups": set(), "example": None, "methods": collections.Counter()})
                cl["count"] += 1
                cl["reqs"].add(s["id"])
                cl["groups"].add(e["group"])
                cl["methods"][m] += 1
                if cl["example"] is None:
                    cl["example"] = (s, d)
            if s["diffs"]:
                digest.append({"id": s["id"], "group": e["group"], "sent": s["sent"][:600],
                               "ref": (s["ref"].get("body") or s["ref"].get("err") or "")[:800] if "err" not in s["ref"] else s["ref"]["err"],
                               "ref_status": s["ref"].get("status"), "rust_status": s["rust"].get("status"),
                               "rust": (s["rust"].get("body") or "")[:800] if "err" not in s["rust"] else s["rust"]["err"],
                               "diffs": s["diffs"]})
        if not all(r.get("ready", [True, True])):
            P("  !! group %s: a daemon was not ready: %s" % (e["group"], r.get("ready")))
    P("%-26s %-8s %8d %9d %8d" % ("TOTAL", "", tot_req, tot_ok, tot_diff))
    P("")

    # ---------------- requests per method -------------------------------------------------------
    P("== requests per method (both styles, all groups; count / with differences)")
    for m, c in sorted(method_count.items(), key=lambda x: (x[0].startswith("("), x[0])):
        P("  %-24s %6d %6d" % (m, c, method_diff.get(m, 0)))
    P("")

    # ---------------- normalised fields ---------------------------------------------------------
    P("== normalised fields (only the value is ignored; the JSON type is still compared)")
    P("%-28s %7s  %-52s %s" % ("field", "count", "reason", "example (reference | rust) in request"))
    for c, ent in sorted(norm.items()):
        ra, rb, rid = ent["example"]
        P("%-28s %7d  %-52s %s | %s  [%s]" % (c, ent["count"], ent["reason"], ra, rb, rid))
    P("  headers ignored: %s; x-transmission-session-id compared for presence only" % ", ".join(sorted(rpcdiff.IGNORE_HEADERS)))
    P("")

    # ---------------- difference classes --------------------------------------------------------
    P("== distinct differences (kind, path with legacy/snake spellings and array indices merged)")
    P("%d distinct, %d occurrences in %d requests" % (len(classes), sum(c["count"] for c in classes.values()), tot_diff))
    P("")
    for i, ((kind, path), cl) in enumerate(sorted(classes.items(), key=lambda kv: (-kv[1]["count"], kv[0])), 1):
        s, d = cl["example"]
        P("[%d] %s  %s" % (i, kind, path or "(whole response)"))
        P("     occurrences %d in %d requests; groups: %s; methods: %s" % (
            cl["count"], len(cl["reqs"]), ",".join(sorted(cl["groups"])),
            ",".join("%s:%d" % x for x in cl["methods"].most_common(5))))
        P("     example %s" % s["id"])
        P("     sent:  %s" % s["sent"][:300].replace("\n", "\\n"))
        P("     ref:   %s" % (d["ref"] if d["ref"] is not None else "(absent)"))
        P("     rust:  %s" % (d["rust"] if d["rust"] is not None else "(absent)"))
    P("")

    # ---------------- crashes -------------------------------------------------------------------
    P("== daemon exits and crashes")
    for e, r in groups:
        for side, label in (("ref", "reference"), ("rust", "rust")):
            ex = read(os.path.join(a.results, "%s.%s.exit" % (e["group"], side)), "?")
            dead = r.get("dead", {}).get("reference" if side == "ref" else "rust")
            first = ex.split()[0] if ex else "?"
            code = ex.split()[1] if len(ex.split()) > 1 else "?"
            clean = first == "exited" and code == "0"
            stopped = "stopped-by-harness" in ex
            note = None
            if dead:
                note = "unreachable during the run: %s" % dead
            elif first == "exited" and not clean:
                note = "exited by itself with code %s" % code
            elif first == "exited" and clean and e["group"] not in ("main", "main-legacy") and not e["group"].endswith("close"):
                note = "exited by itself with code 0"
            if note:
                P("[%s] %s daemon: %s  (%s)" % (e["group"], label, note, ex.replace("\n", " + ")))
                for line in read(os.path.join(a.results, "%s.%s.log" % (e["group"], side))).splitlines()[-14:]:
                    P("      | %s" % line[:240])
            elif not stopped:
                pass
    P("")

    # ---------------- shutdown timing ---------------------------------------------------------------
    P("== shutdown timing: seconds from the session_close response until the RPC port refuses connections")
    for e, rr in groups:
        for ag in rr.get("await_gone", []):
            sec = ag["seconds"]
            P("  %-24s reference %s s (%s), rust %s s (%s)" % (e["group"], sec.get("reference"), sec.get("reference_how", "-"),
                                                             sec.get("rust"), sec.get("rust_how", "-")))
    P("")

    P("== process exit delay: seconds from the session_close response until the process has exited (container FinishedAt;")
    P("   n/a = not measured, >45 = still running after the bounded wait)")
    import datetime
    for e, rr in groups:
        t_close = None
        for s in rr["steps"]:
            if s["method"] in ("session_close", "session-close") or '"session_close"' in s["sent"] or '"session-close"' in s["sent"]:
                t_close = s.get("t_end")
        if t_close is None:
            continue
        out = []
        for side in ("ref", "rust"):
            fin = read(os.path.join(a.results, "%s.%s.finished" % (e["group"], side)))
            try:
                ts = datetime.datetime.fromisoformat(fin.replace("Z", "+00:00")).timestamp()
                out.append("%.1f" % (ts - t_close) if ts > 1e9 else ">45")
            except ValueError:
                out.append("n/a")
        P("  %-26s reference %s s, rust %s s" % (e["group"], out[0], out[1]))
    P("")

    # ---------------- D-163(a): what the daemons saved ---------------------------------------------
    P("== D-163(a): saved state after the huge seed_ratio_limit (settings.json and resume file as written by each daemon)")
    for e, r in groups:
        if not e["group"].startswith("d163-"):
            continue
        for side, label in (("ref", "reference"), ("rust", "rust")):
            cfg = os.path.join(a.results, "%s.%s.cfg" % (e["group"], side))
            ex = read(os.path.join(a.results, "%s.%s.exit" % (e["group"], side)), "?").replace("\n", " + ")
            info = []
            try:
                st = json.load(open(os.path.join(cfg, "settings.json")))
                info.append("settings ratio-limit=%s enabled=%s" % (st.get("ratio-limit"), st.get("ratio-limit-enabled")))
            except Exception as ex_:
                info.append("settings.json unreadable (%s)" % type(ex_).__name__)
            rd = os.path.join(cfg, "resume")
            fs = sorted(os.listdir(rd)) if os.path.isdir(rd) else []
            for f in fs:
                try:
                    d, _ = rpcdiff._bdec(open(os.path.join(rd, f), "rb").read(), 0)
                    rl = d.get(b"ratio-limit")
                    info.append("resume ratio-limit=%s" % ("absent" if rl is None else {k.decode(): v[0] for k, v in rl[0].items()}))
                except Exception as ex_:
                    info.append("resume unreadable (%s)" % type(ex_).__name__)
            if not fs:
                info.append("no resume file")
            P("  %-28s %-9s exit: %-40s %s" % (e["group"], label, ex, "; ".join(info)))
    P("")

    # ---------------- per request listing -------------------------------------------------------
    P("== per request (OK = identical after normalisation)")
    for e, r in groups:
        P("-- group %s" % e["group"])
        for s in r["steps"]:
            if s.get("settle_timeout"):
                P("SETTLE-TIMEOUT %s (a torrent was still checking or downloading; the step ran unsettled)" % s["id"])
            if s["diffs"]:
                kinds = collections.Counter(d["kind"] for d in s["diffs"])
                P("DIFF %s  [%s]" % (s["id"], ", ".join("%s x%d" % kv for kv in kinds.items())))
            else:
                P("OK   %s" % s["id"])
    open(a.out, "w").write("\n".join(L) + "\n")
    json.dump({"meta": meta, "total": tot_req, "identical": tot_ok, "differing": tot_diff,
               "classes": [{"kind": k[0], "path": k[1], "count": v["count"], "requests": sorted(v["reqs"])[:10]}
                           for k, v in classes.items()], "differing_requests": digest}, open(a.json, "w"), indent=0)
    print("wrote %s: %d requests, %d identical, %d differing, %d classes" % (a.out, tot_req, tot_ok, tot_diff, len(classes)))
    if missing:
        sys.exit(1)


if __name__ == "__main__":
    main()
