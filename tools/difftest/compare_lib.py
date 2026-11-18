#!/usr/bin/env python3
"""Compare the C++ and Rust outputs of the replaced-library differential test (Phase 4 U9a).

Usage: compare_lib.py WORKDIR LOGFILE
WORKDIR holds out/<mode>.{cpp,rs}.out (driver records), prog-ref/ and prog-rs/ (whole-program runs),
cases/ (inputs). Writes the summary and the first examples per difference class to LOGFILE and stdout;
exits 1 when a cases file is missing or empty (ERROR line in the log), else 0 (the log is the result).
"""
import os
import re
import sys

work, logfile = sys.argv[1], sys.argv[2]
lines = []
errors = set()


def out(s=""):
    lines.append(s)
    print(s)


# difference classes: (tag) -> (class, text). class A = Rust bug, B = explained, C = harness/reference artefact.
CLASSES = {
    "fmt-nan": ("A", "shim::fmt_locale_float prints NaN as `NaN` and drops the sign; fmt prints `nan` / `-nan` (tr_strpercent, "
                     "Values::to_string via {:.NLf})"),
    "list-tie-order": ("A-low", "remote.rs print_torrent_list: std::sort translated as sort_unstable_by; rows with equal addedDate come out "
                                "in another order than libstdc++'s introsort when there are more than 16 torrents (C++ order is "
                                "unspecified but deterministic); same row set. RULEBOOK std::sort mapping; sibling of DEV show.183"),
    "clients-equal_range": ("A", "clients.rs tr_clientForId: std::equal_range translated as two partition_point calls; the "
                                 "Clients table is not partitioned for keys under the prefix pairs -WT/-WT-, M/Mbrst, Q/QVOD, "
                                 "so libstdc++'s mid-point search and the two binary searches pick different entries"),
}


NAME_ONLY = re.compile(r"name=[^\t]*")


def name_only(x):
    """True when the record is exactly one `name=` field (no second field after a tab)."""
    return NAME_ONLY.fullmatch(x) is not None


def norm_name(x):
    """The record with its name value replaced, so two records compare equal iff only the name differs."""
    return re.sub(r"^name=[^\t]*", "name=", x)


def classify(mode, c, r, case_hex=""):
    if mode in ("pct", "values"):
        # only the nan token may differ: C++ `nan`/`-nan` against Rust `NaN`
        if re.sub(r"-?nan", "NaN", c) == r:
            return "fmt-nan"
    if mode == "clients" and case_hex.startswith(("2d5754", "4d", "51")):
        # peer ids under the prefix pairs -WT/-WT-, M/Mbrst, Q/QVOD. A record must be exactly one
        # `name=<value>` field (no tab-separated second field); with the name value normalised away
        # both sides must then be equal, i.e. the client name is the only thing that differs.
        if name_only(c) and name_only(r) and norm_name(c) == norm_name(r):
            return "clients-equal_range"
    return "UNCLASSIFIED"


def read_records(path):
    recs = {}
    if not os.path.exists(path):
        return recs
    with open(path, encoding="utf-8", errors="replace") as f:
        for ln in f:
            ln = ln.rstrip("\n")
            n, _, rec = ln.partition("\t")
            if n.isdigit():
                recs[int(n)] = rec
    return recs


def read_cases(mode):
    p = os.path.join(work, "cases", mode + ".cases")
    if not os.path.exists(p) or os.path.getsize(p) == 0:
        # a lost corpus must not read as 0 cases and pass
        errors.add("cases/%s.cases missing or empty" % mode)
        return []
    return open(p, encoding="utf-8").read().splitlines()


MODES = [
    ("pct", "tr_truncd / tr_strpercent / tr_strratio over doubles"),
    ("ratio", "tr_getRatio + tr_strratio over u64 pairs"),
    ("values", "Values::Memory/Storage/Speed (ctor, to_string(buf,len), count)"),
    ("clients", "tr_clientForId (format_to_n heavy)"),
    ("addr", "tr_address / tr_socket_address parse + display_name"),
    ("num", "tr_num_parse int/double variants (fast_float, from_chars)"),
    ("range", "tr_num_parse_range"),
    ("utf8", "tr_strv_replace_invalid / tr_strv_convert_utf8 (utfcpp)"),
    ("dh", "peer-mse DH public key and secret (wide-integer powm)"),
    ("observable", "SimpleObservable emission order (small::map)"),
    ("mime", "tr_torrent_files::primary_mime_type (small::unordered_map)"),
    ("transports", "tr_session::Settings preferred_transports load/save (small::max_size_unordered_set)"),
    ("fpm", "tr_file_piece_map (small::set edge pieces): spans, is_edge_piece, file_offset"),
    ("dht", "tr_dht bootstrap file (tr_dht.020 port parse), seen through ping_node"),
]

out("== driver modes (C++ reference vs Rust release)")
out("%-11s %7s %7s %7s %6s %s" % ("mode", "cases", "agree", "differ", "unclas", "what"))
examples = {}
n_class = {}
total_unclass = 0
for mode, what in MODES:
    cases = read_cases(mode)
    c = read_records(os.path.join(work, "out", mode + ".cpp.out"))
    r = read_records(os.path.join(work, "out", mode + ".rs.out"))
    agree = differ = uncl = 0
    for i in range(1, len(cases) + 1):
        cc, rr = c.get(i), r.get(i)
        if cc is None or rr is None:
            differ += 1
            tag = "MISSING-%s" % ("cpp" if cc is None else "rs")
            examples.setdefault((mode, tag), []).append((i, cases[i - 1], cc, rr))
            uncl += 1
            continue
        if cc == rr:
            agree += 1
        else:
            differ += 1
            tag = classify(mode, cc, rr, cases[i - 1])
            n_class[(mode, tag)] = n_class.get((mode, tag), 0) + 1
            examples.setdefault((mode, tag), []).append((i, cases[i - 1], cc, rr))
            if tag == "UNCLASSIFIED":
                uncl += 1
    total_unclass += uncl
    if mode == "transports" and c:
        # degenerate-reference guard: lists were loaded on the C++ side but every saved list is `[]`
        # (converters not registered), so the mode would compare nothing real
        nonempty = [v for v in c.values() if re.match(r"loaded=\d", v)]
        if nonempty and all(v.endswith("saved=[]") for v in nonempty):
            errors.add("mode transports: C++ output is degenerate (every non-empty load saves [])")
    out("%-11s %7d %7d %7d %6d %s" % (mode, len(cases), agree, differ, uncl, what))

out()
out("== Rust debug profile (debug_assertions, overflow checks) vs Rust release, same cases")
for mode, what in MODES:
    r = read_records(os.path.join(work, "out", mode + ".rs.out"))
    d = read_records(os.path.join(work, "out", mode + ".rsdbg.out"))
    if not d:
        continue
    cases = read_cases(mode)
    diffs = [(i, cases[i - 1], r.get(i), d.get(i)) for i in range(1, len(cases) + 1) if r.get(i) != d.get(i)]
    out("%-11s %d of %d records differ from release" % (mode, len(diffs), len(cases)))
    for i, case, rr, dd in diffs[:3]:
        out("   case %d: %s" % (i, case[:100]))
        out("     release: %s" % (rr or "")[:200])
        out("     debug  : %s" % (dd or "")[:300])
out()
out("== difference classes (driver modes)")
for (mode, tag), n in sorted(n_class.items()):
    cl, text = CLASSES.get(tag, ("?", "unclassified"))
    out("class %s  %-22s mode=%-8s count=%d  %s" % (cl, tag, mode, n, text))
if not n_class:
    out("none")
out()
for (mode, tag), ex in sorted(examples.items()):
    out("-- examples: mode=%s tag=%s (first 6 of %d)" % (mode, tag, len(ex)))
    for i, case, cc, rr in ex[:6]:
        out("  case %d: %s" % (i, case[:120]))
        out("    cpp: %s" % (cc if cc is None else cc[:300]))
        out("    rs : %s" % (rr if rr is None else rr[:300]))
out()


# ---------------------------------------------------------------- whole-program comparison

def bdecode(b, i=0):
    c = b[i:i + 1]
    if c == b"i":
        j = b.index(b"e", i)
        return int(b[i + 1:j]), j + 1
    if c == b"l":
        i += 1
        lst = []
        while b[i:i + 1] != b"e":
            v, i = bdecode(b, i)
            lst.append(v)
        return lst, i + 1
    if c == b"d":
        i += 1
        d = {}
        while b[i:i + 1] != b"e":
            k, i = bdecode(b, i)
            v, i = bdecode(b, i)
            d[k] = v
        return d, i + 1
    j = b.index(b":", i)
    n = int(b[i:j])
    return b[j + 1:j + 1 + n], j + 1 + n


def bencode(v):
    if isinstance(v, int):
        return b"i%de" % v
    if isinstance(v, bytes):
        return b"%d:%s" % (len(v), v)
    if isinstance(v, list):
        return b"l" + b"".join(bencode(x) for x in v) + b"e"
    return b"d" + b"".join(bencode(k) + bencode(v[k]) for k in sorted(v)) + b"e"


LOGPFX = re.compile(rb"^\[[0-9T:.+\-]+\] [A-Za-z0-9_.\-]+:[0-9]+: ", re.M)


DATE_HDR = re.compile(rb"^< Date: .*$", re.M)


def norm_text(data, side):
    data = DATE_HDR.sub(b"< Date: <T>", data)
    # class B: log lines carry a timestamp and the source file:line of the logging call (__FILE__ vs file!())
    data = LOGPFX.sub(b"[TS] <src>: ", data)
    return data.replace(("/w/target/difftest-lib/prog-" + side).encode(), b"<OUT>")


def norm_file(path, side):
    data = open(path, "rb").read()
    if path.endswith(".torrent") and (b"/with-date." in path.encode() or b"/short-x." in path.encode()):
        try:
            d, _ = bdecode(data)
            d.pop(b"creation date", None)
            data = bencode(d)
        except Exception:
            pass
    return norm_text(data, side)


def compare_tree(sub):
    a, b = os.path.join(work, "prog-ref", sub), os.path.join(work, "prog-rs", sub)
    names = sorted(set(os.listdir(a)) | set(os.listdir(b))) if os.path.isdir(a) and os.path.isdir(b) else []
    agree, differ, diffs = 0, 0, []
    groups = {}
    for n in names:
        pa, pb = os.path.join(a, n), os.path.join(b, n)
        if not (os.path.exists(pa) and os.path.exists(pb)):
            differ += 1
            diffs.append((n, "present on one side only"))
            continue
        # a run is one (stem): compare all its files together
        da, db = norm_file(pa, "ref"), norm_file(pb, "rs")
        stem = n.rsplit(".", 1)[0]
        groups.setdefault(stem, []).append(da == db)
        if da != db:
            diffs.append((n, "bytes differ (%d vs %d)" % (len(da), len(db))))
    runs = len(groups)
    bad = sum(1 for v in groups.values() if not all(v))
    return runs, runs - bad, bad, diffs


out("== whole-program runs (C++ reference binaries vs Rust binaries; stdout, stderr, exit code, produced files)")
out("%-10s %6s %6s %6s" % ("program", "runs", "agree", "differ"))
prog_diffs = {}
for sub, what in (("show", "transmission-show"), ("create", "transmission-create"), ("edit", "transmission-edit")):
    runs, ag, bad, diffs = compare_tree(sub)
    prog_diffs[sub] = diffs
    out("%-10s %6d %6d %6d" % (what, runs, ag, bad))
for sub, diffs in prog_diffs.items():
    if diffs:
        out("-- %s: %d differing files, first 12:" % (sub, len(diffs)))
        for n, why in diffs[:12]:
            out("   %s: %s" % (n, why))
out()

# transmission-remote against the canned server
def remote_compare():
    a, b = os.path.join(work, "prog-ref", "remote"), os.path.join(work, "prog-rs", "remote")
    if not (os.path.isdir(a) and os.path.isdir(b)):
        return 0, 0, {}, {}
    stems = sorted({n.rsplit(".", 1)[0] for n in os.listdir(a) if n.endswith(".cmd")})
    agree, tags, ex = 0, {}, {}
    for st in stems:
        diffs = {}
        for ext in ("out", "err", "rc", "req"):
            pa, pb = os.path.join(a, st + "." + ext), os.path.join(b, st + "." + ext)
            da = norm_text(open(pa, "rb").read(), "ref") if os.path.exists(pa) else b"<missing>"
            db = norm_text(open(pb, "rb").read(), "rs") if os.path.exists(pb) else b"<missing>"
            if da != db:
                diffs[ext] = (da, db)
        if not diffs:
            agree += 1
            continue
        cmd = open(os.path.join(a, st + ".cmd")).read().strip()
        tag = "UNCLASSIFIED"
        if set(diffs) == {"out"}:
            da, db = diffs["out"]
            if da.replace(b"nan", b"NaN") == db:
                tag = "fmt-nan"
            elif sorted(da.splitlines()) == sorted(db.splitlines()) and "-l" in cmd.split():
                tag = "list-tie-order"
        tags[tag] = tags.get(tag, 0) + 1
        ex.setdefault(tag, []).append((st, cmd, diffs))
    return len(stems), agree, tags, ex


rn, rag, rtags, rex = remote_compare()
out("== transmission-remote vs canned server (3 data profiles: typical, edge, random; stdout, stderr, exit code, request bodies)")
out("runs %d  agree %d  differ %d" % (rn, rag, rn - rag))
for tag, n in sorted(rtags.items()):
    cl, text = CLASSES.get(tag, ("?", "unclassified"))
    out("class %s  %-16s runs=%d  %s" % (cl, tag, n, text))
    total_unclass += n if tag == "UNCLASSIFIED" else 0
for tag, items in sorted(rex.items()):
    out("-- examples: remote tag=%s (first 4 of %d)" % (tag, len(items)))
    for st, cmd, diffs in items[:4]:
        out("  run %s: transmission-remote %s" % (st, cmd))
        for ext, (da, db) in diffs.items():
            la, lb = da.decode("utf-8", "replace").splitlines(), db.decode("utf-8", "replace").splitlines()
            for x, y in zip(la, lb):
                if x != y:
                    out("    %s cpp: %s" % (ext, x[:160]))
                    out("    %s rs : %s" % (ext, y[:160]))
                    break
out()

# curl auth
out("== remote.361 (CURLAUTH_ANY): transmission-remote against an authenticating stand-in server")
ok = True
for mode in ("none", "basic", "digest", "both", "ntlm-only"):
    fa = os.path.join(work, "prog-ref", "curlauth", mode + ".log")
    fb = os.path.join(work, "prog-rs", "curlauth", mode + ".log")
    la = open(fa).read() if os.path.exists(fa) else "<missing>"
    lb = open(fb).read() if os.path.exists(fb) else "<missing>"
    ra = norm_text(open(os.path.join(work, "prog-ref", "curlauth", mode + ".out"), "rb").read(), "ref") if os.path.exists(fa) else b""
    rb = norm_text(open(os.path.join(work, "prog-rs", "curlauth", mode + ".out"), "rb").read(), "rs") if os.path.exists(fb) else b""
    # the port differs per mode only; both flavours use the same ports
    same = la == lb and la != "<missing>" and ra == rb
    ok &= same
    out("  server mode %-9s request log %s (%d requests)" % (mode, "identical" if same else "DIFFERENT", la.count("\n")))
cv = [open(os.path.join(work, "prog-%s" % s, "curlauth", "c-value.txt")).read().strip()
      if os.path.exists(os.path.join(work, "prog-%s" % s, "curlauth", "c-value.txt")) else "<missing>" for s in ("ref", "rs")]
out("  C value in the reference image : %s" % cv[0])
out("  C value in the dev image       : %s" % cv[1])
out("  Rust expression `!(1i64 << 4)`  : CURLAUTH_ANY=%x" % ((~(1 << 4)) & 0xFFFFFFFFFFFFFFFF))
out("  result: %s" % ("agree" if ok and cv[0] == cv[1] and cv[0].startswith("CURLAUTH_ANY=ffffffffffffffef") else "DIFFER"))
out()

# session.455
out("== session.455 (QueueInterval / SaveInterval)")
c = open(os.path.join(work, "out", "consts.cpp.out")).read().split() if os.path.exists(os.path.join(work, "out", "consts.cpp.out")) else []
r = open(os.path.join(work, "out", "consts.rs.out")).read().split() if os.path.exists(os.path.join(work, "out", "consts.rs.out")) else []
out("  C++ (session.cc compiled): %s" % " ".join(c))
out("  Rust (session.rs)        : %s" % " ".join(r))
out("  result: %s" % ("agree" if c and c == r else "DIFFER"))
out()
out("unclassified driver differences: %d" % total_unclass)
for e in sorted(errors):
    out("ERROR: " + e)
open(logfile, "w").write("\n".join(lines) + "\n")
sys.exit(1 if errors else 0)
