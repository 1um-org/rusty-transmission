#!/usr/bin/env python3
"""DEVIATIONS.md checker and review-bundle writer. Usage:
python3 -I devcheck.py <repo> [module] [--report P] [--bundles D --slice-rows N]"""
import os, re, sys, argparse
from collections import OrderedDict

CATS = {"compile", "test", "replaced-library", "platform", "p6-fix", "p6-refactor"}
ID_RE = re.compile(r"^(?:[A-Za-z0-9_]+|shim\.conc|shim\.fmt|shim\.random|shim\.wide)\.\d{3,}$")
TAG_RE = re.compile(r"\[deviation:\s*([^\]]*)\]")
LOC_RE = re.compile(r"^(.+?):(\d+)(?:-(\d+))?$")
SCAN = ["crates", ".cargo", "tools", "scripts"]
CHECKS = ["a-id/dup/withdrawn", "b-category", "c-anchor", "d-orphan-tag", "e-locator", "f-reason"]


def rd(p):
    with open(p, encoding="utf-8", errors="replace") as f:
        return f.read().split("\n")


def parse(repo):
    dev, wd, order = [], [], []
    lines = rd(os.path.join(repo, "DEVIATIONS.md"))
    start = next(i for i, l in enumerate(lines) if "append below" in l)
    for n, l in enumerate(lines[start + 1:], start + 2):
        if l.startswith("DEV "):
            p = l[4:].split(" | ", 5)
            p += [""] * (6 - len(p))
            dev.append(dict(id=p[0].strip(), path=p[1].strip(), line=p[2].strip(), cat=p[3].strip(),
                            up=p[4].strip(), reason=p[5].strip(), raw=l, n=n, nf=len(l[4:].split(" | ", 5))))
        elif l.startswith("WITHDRAWN "):
            p = l[10:].split(" | ", 1)
            wd.append(dict(id=p[0].strip().split()[0] if p[0].strip() else "", n=n, raw=l))
    return dev, wd


def scan_tags(repo):
    tags = []  # (file, lineno, ids)
    for top in SCAN:
        for root, ds, fs in os.walk(os.path.join(repo, top)):
            ds[:] = [d for d in ds if d not in ("target", ".git")]
            for f in fs:
                p = os.path.join(root, f)
                rel = os.path.relpath(p, repo)
                if rel.startswith("tools/devcheck/"):
                    continue
                try:
                    with open(p, encoding="utf-8") as fh:
                        for i, l in enumerate(fh, 1):
                            for m in TAG_RE.finditer(l):
                                ids = [x for x in re.split(r"[,\s]+", m.group(1).strip()) if x]
                                tags.append((rel, i, ids or [""]))
                except (UnicodeDecodeError, OSError):
                    pass
    return tags


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("repo")
    ap.add_argument("module", nargs="?")
    ap.add_argument("--report")
    ap.add_argument("--bundles")
    ap.add_argument("--slice-rows", type=int, default=100)
    a = ap.parse_args()
    repo = a.repo
    dev, wd = parse(repo)
    mod = lambda i: i.rsplit(".", 1)[0]
    sel = (lambda i: mod(i) == a.module) if a.module else (lambda i: True)
    F = {c: [] for c in CHECKS}
    seen, devids, wdids = {}, set(d["id"] for d in dev), set()
    for d in dev:
        if sel(d["id"]):
            if not ID_RE.match(d["id"]): F[CHECKS[0]].append((d["id"], "bad id format"))
            if d["id"] in seen: F[CHECKS[0]].append((d["id"], "duplicate DEV (lines %d, %d)" % (seen[d["id"]], d["n"])))
            if d["nf"] != 6: F[CHECKS[0]].append((d["id"], "field count %d" % d["nf"]))
        seen.setdefault(d["id"], d["n"])
    for w in wd:
        if not sel(w["id"]): continue
        if not ID_RE.match(w["id"]): F[CHECKS[0]].append((w["id"], "WITHDRAWN bad id format"))
        if w["id"] not in devids: F[CHECKS[0]].append((w["id"], "WITHDRAWN of unknown id"))
        if w["id"] in wdids: F[CHECKS[0]].append((w["id"], "withdrawn twice"))
        wdids.add(w["id"])
    tags = scan_tags(repo)
    tagfiles = {}
    for f, i, ids in tags:
        for x in ids: tagfiles.setdefault(x, []).append(f)
    active, flen = [], {}
    def length(p):
        if p not in flen:
            flen[p] = len(open(p, encoding="utf-8", errors="replace").read().splitlines()) if os.path.isfile(p) else None
        return flen[p]
    up = os.path.join(repo, "upstream")
    done_ids = set()
    for d in dev:
        if not sel(d["id"]): continue
        i = d["id"]
        if d["cat"] not in CATS: F[CHECKS[1]].append((i, "category '%s'" % d["cat"]))
        if not d["reason"]: F[CHECKS[5]].append((i, "empty reason"))
        if i in wdids:
            if i in tagfiles: F[CHECKS[2]].append((i, "withdrawn but anchor present: " + ", ".join(sorted(set(tagfiles[i])))))
        else:
            if i not in done_ids: active.append(d)
            fp = os.path.join(repo, d["path"])
            if not os.path.isfile(fp): F[CHECKS[2]].append((i, "rs path missing: " + d["path"]))
            else:
                where = set(tagfiles.get(i, []))
                if d["path"] not in where:
                    F[CHECKS[2]].append((i, ("anchor moved: " + ", ".join(sorted(where))) if where else "no anchor"))
        done_ids.add(i)
        locs = [x.strip() for x in d["up"].split(",") if x.strip()]
        # a locator like path:1-2, path:3 -> comma separated; bare numbers after a path continue it
        if not locs: F[CHECKS[4]].append((i, "empty locator"))
        for loc in locs:
            m = LOC_RE.match(loc)
            if not m:
                F[CHECKS[4]].append((i, "non-numeric locator: " + loc)); continue
            path, l1, l2 = m.group(1), int(m.group(2)), m.group(3)
            n = length(os.path.join(up, path))
            if n is None: F[CHECKS[4]].append((i, "missing upstream file: " + path))
            elif max(l1, int(l2 or l1)) > n or l1 < 1: F[CHECKS[4]].append((i, "line out of range: %s (file has %d)" % (loc, n)))
    for f, ln, ids in tags:
        for x in ids:
            if a.module and mod(x) != a.module: continue
            if x not in devids: F[CHECKS[3]].append((x or "(empty)", "tag with no DEV row at %s:%d" % (f, ln)))
            elif x in wdids: F[CHECKS[3]].append((x, "tag names withdrawn id at %s:%d" % (f, ln)))
    total = sum(len(v) for v in F.values())
    nrows = sum(1 for d in dev if sel(d["id"])); nwd = sum(1 for w in wd if sel(w["id"]))
    print("checked %d DEV rows, %d WITHDRAWN, active %d, findings %d" % (nrows, nwd, len(active), total))
    for c in CHECKS: print("  %s: %d" % (c, len(F[c])))
    if a.report:
        o = ["# DEVIATIONS check report", "", "| item | count |", "|---|---|",
             "| DEV rows checked | %d |" % nrows, "| active | %d |" % len(active), "| withdrawn | %d |" % nwd]
        o += ["| findings: %s | %d |" % (c, len(F[c])) for c in CHECKS]
        for c in CHECKS:
            o += ["", "## %s (%d)" % (c, len(F[c])), ""]
            o += ["- `%s`: %s" % (i, m) for i, m in F[c]] or ["none"]
        with open(a.report, "w") as f: f.write("\n".join(o) + "\n")
    if a.bundles:
        write_bundles(repo, active, a.bundles, a.slice_rows, length)
    sys.exit(1 if total else 0)


def ctx(path, center, before, after):
    if not os.path.isfile(path): return ["(file missing)"]
    ls = rd(path)
    lo, hi = max(1, center - before), min(len(ls), center + after)
    return ["%5d  %s" % (k, ls[k - 1]) for k in range(lo, hi + 1)]


def write_bundles(repo, active, out, N, length):
    os.makedirs(out, exist_ok=True)
    mods = OrderedDict()
    for d in active: mods.setdefault(d["id"].rsplit(".", 1)[0], []).append(d)
    slices, cur = [], []
    for m, rows in mods.items():
        if len(rows) > N:
            if cur: slices.append(cur); cur = []
            for k in range(0, len(rows), N): slices.append(rows[k:k + N])
            continue
        if cur and len(cur) + len(rows) > N: slices.append(cur); cur = []
        cur += rows
    if cur: slices.append(cur)
    anchor_cache = {}
    def anchor_line(d):
        key = d["path"]
        if key not in anchor_cache:
            m = {}
            p = os.path.join(repo, key)
            if os.path.isfile(p):
                for i, l in enumerate(rd(p), 1):
                    for t in TAG_RE.finditer(l):
                        for x in re.split(r"[,\s]+", t.group(1).strip()): m.setdefault(x, i)
            anchor_cache[key] = m
        return anchor_cache[key].get(d["id"])
    idx = ["# Review bundle index", "", "| slice | modules | rows | approx lines |", "|---|---|---|---|"]
    for n, rows in enumerate(slices, 1):
        ms = list(OrderedDict.fromkeys(r["id"].rsplit(".", 1)[0] for r in rows))
        o = ["# Slice %02d" % n, "", "Modules: " + ", ".join(ms), "Rows: %d" % len(rows), ""]
        for d in rows:
            o += ["## " + d["id"], "", "```", d["raw"], "```", ""]
            al = anchor_line(d)
            o += ["Rust (%s, anchor line %s):" % (d["path"], al or "none"), "```"]
            o += ctx(os.path.join(repo, d["path"]), al, 3, 12) if al else ["n/a (no anchor in file)"]
            o += ["```", ""]
            m = LOC_RE.match(d["up"].split(",")[0].strip())
            o += ["Upstream (%s):" % (d["up"].split(",")[0].strip()), "```"]
            o += ctx(os.path.join(repo, "upstream", m.group(1)), int(m.group(2)), 4, 6) if m else ["n/a"]
            o += ["```", ""]
        with open(os.path.join(out, "slice-%02d.md" % n), "w") as f: f.write("\n".join(o) + "\n")
        idx.append("| slice-%02d | %s | %d | %d |" % (n, ", ".join(ms), len(rows), len(o)))
    with open(os.path.join(out, "index.md"), "w") as f: f.write("\n".join(idx) + "\n")


main()
