#!/usr/bin/env python3
"""DC-01 compiler evidence for dead code (PLAN-units-rustify-dc.md, DC-01). Rerunnable.

Rerun (from the repo root or any worktree that has scripts/dev.sh and upstream/):
    git worktree add --detach target/wt/<scratch> <base>
    rsync -a --exclude=.git upstream/ target/wt/<scratch>/upstream/
    python3 -I tools/dc01/dc01.py --scratch target/wt/<scratch> --out <outdir> all
Stages (each can be run alone, state lives in <scratch>/target/dc01/):
    prep    lift allow(dead_code) (gen_mods.py is edited in the scratch copy and re-run for
            libtransmission lib.rs; the other crates are edited textually) and turn every `pub`
            item/field/re-export of libtransmission, daemon and utils into `pub(crate)`
            (`pub mod` and glob re-exports stay).
    loop    `cargo check --workspace --keep-going` until no privacy error is left; every item a
            downstream crate (bin, daemon, utils, difftest) really names is set back to `pub`.
            A `pub use` re-export alone is not a use (PD-3): only the item itself is restored when
            a downstream crate names it through the re-export.
    build   the final NON-test `cargo build --workspace --keep-going` (no cfg(test)); the rustc
            dead_code warnings are parsed into <out>/dc01-table.tsv and the raw ones into
            <out>/DC-01-rustc.txt.
    probe   deletes every deletable candidate (fn, method, const, static, type alias, trait with its impls) at once in
            the scratch copy (plus `use` re-export lines that only point at a deleted item),
            checks; an item that makes the build fail is put back and marked not confirmed.
    table   re-parse the last build output (no cargo run).
    review  reads docs/audit/review/*.md "TEST-ONLY candidates" and no-caller lines, matches
            names against the table, writes <out>/dc01-review.tsv.
Everything runs the Linux container through the scratch's scripts/dev.sh. The scratch copy is
never committed. (`cargo check` is used inside loop and probe; it produces the same dead_code
analysis as build, build is used for the final table.)
"""
import argparse, json, os, re, subprocess, sys
from pathlib import Path

CRATES = ["libtransmission", "daemon", "utils"]  # visibility is narrowed here
NAME_CODES = {"E0425", "E0422", "E0433", "E0405", "E0408", "E0412", "E0532", "E0531", "E0599", "E0423"}
PRIV_CODES = {"E0603", "E0616", "E0624", "E0451", "E0364", "E0365", "E0446"}
BODY_KINDS = ("fn", "struct", "enum", "trait", "union")


def sh(scratch, args, outfile):
    with open(outfile, "w") as fo, open(str(outfile) + ".err", "w") as fe:
        r = subprocess.run([str(scratch / "scripts/dev.sh")] + args, cwd=scratch, stdout=fo, stderr=fe)
    return r.returncode


def src_files(scratch, crate):
    d = scratch / "crates" / crate / "src"
    return [p for p in d.rglob("*.rs") if "/tests/" not in str(p) and not p.name.endswith("_test.rs")]


def prep(scratch):
    n = 0
    gm = scratch / "tools/gen-mods/gen_mods.py"
    t = gm.read_text()
    t2 = t.replace("    dead_code,\n", "", 1)
    if t == t2:
        sys.exit("prep: gen_mods.py has no dead_code line (scratch already prepared? use a fresh scratch)")
    gm.write_text(t2)
    subprocess.run([sys.executable, "-I", str(gm)], cwd=scratch, check=True)
    for p in list((scratch / "crates").rglob("*.rs")) + list((scratch / "tools").rglob("*.rs")):
        if "target" in p.relative_to(scratch).parts:
            continue
        t = p.read_text()
        o = t
        t = re.sub(r"^\s*dead_code,\n", "", t, flags=re.M)
        t = re.sub(r"#!?\[allow\(dead_code\)\]\n?", "", t)
        t = re.sub(r"(allow\([^)\n]*?)\bdead_code\b,?\s*", r"\1", t)
        if t != o:
            p.write_text(t)
            n += 1
    pat = re.compile(r"\bpub\s+(?!\(|mod\b)")
    changed = 0
    for c in CRATES:
        for p in src_files(scratch, c):
            if p.name == "lib.rs":  # generated; its re-exports are cfg(test) gtest names
                continue
            out, ch = [], False
            for ln in p.read_text().split("\n"):
                s = ln.lstrip()
                if s.startswith("//") or re.match(r"pub use .*::\*;", s) or re.match(r"pub use .*\{.*\*.*\}", s):
                    out.append(ln)
                    continue
                n2 = pat.sub("pub(crate) ", ln)
                ch |= n2 != ln
                out.append(n2)
            if ch:
                p.write_text("\n".join(out))
                changed += 1
    print(f"prep: allow(dead_code) lifted in {n} files, visibility narrowed in {changed} files")


def expand_reexports(scratch):
    """`pub(crate) use a::b::{x, y as z};` -> one `pub(crate) use a::b::x;` per name, so an item that is only
    named in a list can be restored on its own line. Nested braces and globs stay."""
    rx = re.compile(r"^(?P<ind>[ \t]*)pub\(crate\) use (?P<path>[\w:]+)::\{(?P<body>[^{}*]*)\};[ \t]*$", re.M)
    n = 0
    for c in CRATES:
        for p in src_files(scratch, c):
            t = p.read_text()

            def rep(m):
                if re.search(r"#\[cfg[^\n]*\]\s*$", t[:m.start()]):
                    return m.group(0)
                names = [x.strip() for x in re.sub(r"//[^\n]*", "", m.group("body")).split(",") if x.strip()]
                return "\n".join(f"{m.group('ind')}pub(crate) use {m.group('path')}::{x};" for x in names)

            t2 = rx.sub(rep, t)
            if t2 != t:
                p.write_text(t2)
                n += 1
    print(f"expand_reexports: {n} files")


def diag_iter(path):
    for ln in open(path):
        try:
            m = json.loads(ln)
        except ValueError:
            continue
        if m.get("reason") == "compiler-message":
            yield m


def revert_line(scratch, rel, line, name=None):
    p = scratch / rel
    L = p.read_text().split("\n")
    s = L[line - 1]
    if "pub(crate)" not in s:  # trait method: the trait itself is the private item
        for k in range(line - 2, max(line - 400, -1), -1):
            if re.match(r"\s*pub\(crate\)\s+(unsafe\s+)?trait\s", L[k]):
                L[k] = L[k].replace("pub(crate)", "pub", 1)
                p.write_text("\n".join(L))
                return True
        return False
    L[line - 1] = s.replace("pub(crate)", "pub") if re.search(r"struct\s+\w+.*\(", s) else s.replace("pub(crate)", "pub", 1)
    p.write_text("\n".join(L))
    return True


def find_def(scratch, name, modhint=None, all_=False):
    """Return (rel, line) of a pub(crate) definition of `name` (preferring file modhint)."""
    rx = re.compile(r"pub\(crate\)\s+(?:unsafe\s+|extern\s+\"C\"\s+|const\s+|async\s+)*(?:fn|struct|enum|trait|type|const|static|union)\s+" + re.escape(name) + r"\b")
    rxu = re.compile(r"pub\(crate\)\s+use\s+[\w:]+::" + re.escape(name) + r"(?:\s+as\s+\w+)?;")
    cands = []
    for c in CRATES:
        for p in src_files(scratch, c):
            for i, ln in enumerate(p.read_text().split("\n"), 1):
                if rx.search(ln) or (all_ and rxu.search(ln)):
                    cands.append((str(p.relative_to(scratch)), i))
    if all_:
        return cands
    if modhint:
        pref = [x for x in cands if Path(x[0]).stem == modhint]
        if pref:
            return pref[0]
    return cands[0] if len(cands) == 1 else (cands[0] if cands else None)


def field_def(scratch, struct, field):
    if field.isdigit():  # tuple struct: restore every pub(crate) on the declaration
        for c in CRATES:
            for p in src_files(scratch, c):
                L = p.read_text().split("\n")
                for i, ln in enumerate(L):
                    if re.search(r"\bstruct\s+" + re.escape(struct) + r"\s*(<[^>]*>)?\s*\(", ln):
                        return (str(p.relative_to(scratch)), i + 1)
                    if re.search(r"\bstruct\s+\$name\s*\(", ln) and struct in "\n".join(L):
                        return (str(p.relative_to(scratch)), i + 1)
    for c in CRATES:
        for p in src_files(scratch, c):
            L = p.read_text().split("\n")
            for i, ln in enumerate(L):
                if re.search(r"\b(struct|union)\s+" + re.escape(struct) + r"\b", ln):
                    for j in range(i, min(i + 400, len(L))):
                        if re.search(r"pub\(crate\)\s+" + re.escape(field) + r"\s*:", L[j]):
                            return (str(p.relative_to(scratch)), j + 1)
                        if j > i and L[j].startswith("}"):
                            break
    return None


def loop(scratch, out):
    work = scratch / "target/dc01"
    work.mkdir(parents=True, exist_ok=True)
    expand_reexports(scratch)
    used = []
    for it in range(1, 16):
        f = work / f"loop{it}.json"
        sh(scratch, ["cargo", "check", "--workspace", "--keep-going", "--message-format=json"], f)
        todo = set()
        other = []
        for m in diag_iter(f):
            msg = m["message"]
            if msg["level"] != "error":
                continue
            code = (msg.get("code") or {}).get("code")
            if code is None and re.search(r"^type `[^`]+` is private", msg["message"]):
                mm = re.search(r"`([\w:]+)[^`]*` is private", msg["message"])
                nm = mm.group(1).split("::")[-1]
                for d in find_def(scratch, nm, None, all_=True):
                    todo.add(d)
                continue
            if code not in PRIV_CODES and code not in NAME_CODES:
                other.append(msg["rendered"][:400])
                continue
            text = msg["message"]
            hit = None
            if code == "E0446":
                for sp in msg["spans"]:
                    if "crate-private" in (sp.get("label") or ""):
                        hit = (sp["file_name"], sp["line_start"])
            elif code in NAME_CODES:
                names = set(re.findall(r"`(\w+)`", text))
                for ch in msg["children"]:
                    names |= set(re.findall(r"`(\w+)`", ch["message"]))
                for nm in names:
                    for d in find_def(scratch, nm, None, all_=True):
                        todo.add(d)
                hit = "named"
            elif code in ("E0603", "E0624"):
                for sp in msg["spans"]:
                    if "defined here" in (sp.get("label") or ""):
                        hit = (sp["file_name"], sp["line_start"])
                for ch in msg["children"]:
                    for sp in ch.get("spans", []):
                        if "defined here" in (sp.get("label") or "") or "defined here" in ch["message"]:
                            hit = (sp["file_name"], sp["line_start"])
            elif code in ("E0616", "E0451"):
                mm = re.search(r"fields? ((?:`[\w#]+`(?:, | and )?)+) of (?:struct|union) `[\w:]*?(\w+)(?:<[^`]*)?`", text)
                if mm:
                    for fld in re.findall(r"`([\w#]+)`", mm.group(1)):
                        d = field_def(scratch, mm.group(2), fld)
                        if d:
                            todo.add(d)
                    hit = "named"
            elif code in ("E0364", "E0365"):
                mm = re.search(r"`(\w+)` is (?:only public within|private)", text)
                sp = msg["spans"][0]
                use = (scratch / sp["file_name"]).read_text().split("\n")[sp["line_start"] - 1]
                um = re.search(r"::(\w+)(?: as \w+)?;", use) or re.search(r"::(\w+)", use)
                name = mm.group(1) if mm else (um.group(1) if um else None)
                mod = None
                m2 = re.search(r"(\w+)::" + re.escape(name or "?"), use)
                if m2:
                    mod = m2.group(1)
                if name:
                    hit = find_def(scratch, name, mod)
                    if hit is None and mod:  # defined by a macro (`pub(crate) struct $name`)
                        for c in CRATES:
                            for p in src_files(scratch, c):
                                if p.stem == mod:
                                    for i, ln in enumerate(p.read_text().split("\n"), 1):
                                        if re.search(r"pub\(crate\)\s+(?:struct|enum|fn|type|const|static)\s+\$", ln):
                                            todo.add((str(p.relative_to(scratch)), i))
                        hit = "named"
            if hit is None:
                other.append("unattributed: " + text)
            elif hit != "named":
                todo.add(hit)
        done = 0
        for rel, line in sorted(todo):
            if revert_line(scratch, rel, line):
                done += 1
                used.append(f"{rel}:{line}")
        print(f"loop {it}: {len(todo)} sites, {done} restored to pub, {len(other)} other errors")
        for o in other[:5]:
            print("   other:", o.replace("\n", " ")[:300])
        if not todo:
            if other:
                sys.exit("loop: errors that are not privacy errors; see " + str(f))
            break
        # one cycle of the same site would not change anything: stop on no progress
        if done == 0:
            sys.exit("loop: no progress")
    with open(out / "dc01-used-downstream.txt", "a") as fo:
        fo.write("\n".join(used) + "\n")


KIND_RX = [
    (r"^multiple (?:associated )?(?:functions|methods)", "fn"),
    (r"^multiple associated items", "assoc"), (r"^multiple associated constants", "const"),
    (r"^(?:associated )?(?:function|method)s? ", "fn"), (r"^associated items? ", "assoc"),
    (r"^(?:associated )?constants? ", "const"), (r"^statics? ", "static"),
    (r"^type aliase?s? ", "type"), (r"^structs? ", "struct"), (r"^enums? ", "enum"),
    (r"^traits? ", "trait"), (r"^fields? ", "field"), (r"^variants? ", "variant"),
    (r"^unions? ", "union"), (r"^macros? ", "macro"),
]


def kind_of(message):
    for rx, k in KIND_RX:
        if re.match(rx, message):
            return k
    return "other"


def parse_dead(path):
    rows, seen, raw = [], set(), []
    for m in diag_iter(path):
        msg = m["message"]
        if (msg.get("code") or {}).get("code") != "dead_code":
            continue
        raw.append(msg["rendered"])
        crate = m["target"]["name"]
        kind = kind_of(msg["message"])
        for sp in msg["spans"]:
            if not sp.get("is_primary"):
                continue
            t = sp["text"][0] if sp.get("text") else None
            name = t["text"][t["highlight_start"] - 1:t["highlight_end"] - 1] if t else "?"
            key = (sp["file_name"], sp["line_start"], name)
            if key in seen:
                continue
            seen.add(key)
            k = kind
            if kind == "assoc" and t:
                mm = re.search(r"\b(fn|const|type)\s+" + re.escape(name), t["text"])
                k = {"fn": "fn", "const": "const", "type": "type"}.get(mm.group(1)) if mm else "assoc"
            ctx = ""
            if t:
                ind = len(t["text"]) - len(t["text"].lstrip())
                ctx = context(Path(sp["file_name"]), sp["line_start"], ind)
            rows.append(dict(item=name, kind=k, file=sp["file_name"], line=sp["line_start"], crate=crate, context=ctx, msg=msg["message"]))
    return rows, raw


def context(p, line, ind):
    """Enclosing impl/trait header (generic and trait impls are the cases the plan wants probed)."""
    try:
        L = p.read_text().split("\n")
    except OSError:
        return ""
    for i in range(line - 2, max(line - 400, -1), -1):
        s = L[i]
        if s.strip() and len(s) - len(s.lstrip()) < ind and re.match(r"\s*(unsafe\s+)?(impl|trait)\b", s):
            return re.sub(r"\s+", " ", s.strip().rstrip("{").strip())[:110]
        if s.strip() and len(s) - len(s.lstrip()) == 0 and not s.startswith(("}", "//", "#")):
            return ""
    return ""


def test_word_index(scratch):
    """word -> number of occurrences in test code (tests/ dirs, *_test.rs, test_fixtures.rs; // lines excluded)."""
    idx = {}
    for c in CRATES:
        d = scratch / "crates" / c / "src"
        for p in d.rglob("*.rs"):
            if "/tests/" in str(p) or p.name.endswith("_test.rs") or p.name == "test_fixtures.rs":
                for ln in p.read_text().split("\n"):
                    if not ln.lstrip().startswith("//"):
                        for w in re.findall(r"\w+", ln):
                            idx[w] = idx.get(w, 0) + 1
    return idx


def build(scratch, out, reparse=False):
    work = scratch / "target/dc01"
    work.mkdir(parents=True, exist_ok=True)
    f = work / "build.json"
    rc = 0 if reparse else sh(scratch, ["cargo", "build", "--workspace", "--keep-going", "--message-format=json"], f)
    rows, raw = parse_dead(f)
    ti = test_word_index(scratch)
    for r in rows:
        r["tests"] = ti.get(r["item"], 0)
    out.mkdir(parents=True, exist_ok=True)
    (out / "DC-01-rustc.txt").write_text("".join(raw))
    cols = ["crate", "kind", "item", "file", "line", "tests", "context", "msg"]
    (out / "dc01-table.tsv").write_text("\n".join("\t".join(str(r[c]) for c in cols) for r in rows) + "\n")
    print(f"build rc={rc}: {len(rows)} dead_code items from {len(raw)} warnings")


def item_extent(L, i, kind, name=""):
    """0-based [start, end] line range of the item whose identifier is on line i."""
    s = i
    k0 = i
    while k0 > 0 and re.match(r"\s*(#\[|#!\[|///|//)", L[k0 - 1]):
        k0 -= 1
        if re.match(r"\s*(#\[|///|//!)", L[k0]):
            s = k0
    sc = 0
    m0 = re.search(r"(?:pub(?:\([a-z]+\))?\s+)?(?:(?:unsafe|const|async|extern\s+\"C\")\s+)*(?:fn|const|static|type|struct|enum|trait)\s+" + re.escape(name) + r"\b", L[i]) if name else None
    if m0 and s == i:
        sc = m0.start()
    elif m0:
        sc = 0
    depth, j, k = 0, i, 0
    in_str = False
    body = kind in BODY_KINDS or kind == "fn"
    while j < len(L):
        ln = L[j]
        if ln.lstrip().startswith("//"):
            j += 1
            continue
        k = 0
        while k < len(ln):
            ch = ln[k]
            if ch == "/" and ln[k:k + 2] == "//":
                break
            if in_str:
                if ch == "\\":
                    k += 1
                elif ch == '"':
                    in_str = False
            elif ch == '"':
                in_str = True
            elif ch == "'" and re.match(r"'(\\.|[^\\'])'", ln[k:k + 4]):
                k += len(re.match(r"'(\\.|[^\\'])'", ln[k:k + 4]).group(0)) - 1
            elif ch in "([":
                depth += 1
            elif ch in ")]":
                depth -= 1
            elif ch == "{":
                depth += 1
                if depth == 1 and body and False:
                    pass
            elif ch == "}":
                depth -= 1
                if depth == 0 and body:
                    return s, sc, j, k + 1
            elif ch == ";" and depth == 0:
                return s, sc, j, k + 1
            k += 1
        j += 1
    return None


def probe(scratch, out):
    rows = [l.rstrip("\n").split("\t") for l in (out / "dc01-table.tsv").read_text().splitlines()]
    cand = [dict(zip(["crate", "kind", "item", "file", "line", "tests", "context", "msg"], r)) for r in rows]
    for c in cand:
        c["line"] = int(c["line"])
    deletable = [c for c in cand if c["kind"] in ("fn", "const", "static", "type", "trait")]
    orig = {}
    state = {id(c): "deleted" for c in deletable}
    for c in cand:
        c["file"] = os.path.normpath(c["file"])
        orig.setdefault(c["file"], (scratch / c["file"]).read_text())
    for cr in CRATES:
        for p in src_files(scratch, cr):
            orig[str(p.relative_to(scratch))] = p.read_text()
    result = {}
    for it in range(1, 9):
        lines = {f: t.split("\n") for f, t in orig.items()}
        ranges = {}
        cutx = {}
        for c in deletable:
            if result.get(id(c)):
                continue
            L = lines[c["file"]]
            ext = item_extent(L, c["line"] - 1, c["kind"], c["item"])
            if ext is None or ext[2] - ext[0] > 600:
                result[id(c)] = "not probed: extent not found"
                continue
            ranges[id(c)] = [ext]
            if c["kind"] == "trait":  # a dead trait goes together with its impls
                irx = re.compile(r"^\s*(?:unsafe\s+)?impl\s*(?:<[^{]*?>)?\s*" + re.escape(c["item"]) + r"\b[^{;]*\sfor\b")
                for f2, L2 in lines.items():
                    for x, ln in enumerate(L2):
                        if irx.match(ln):
                            e2 = item_extent(L2, x, "trait", "")
                            if e2:
                                cutx.setdefault(f2, []).append(e2)
        names = {c["item"] for c in deletable if id(c) in ranges}
        cuts = {}
        for c in deletable:
            if id(c) in ranges:
                cuts.setdefault(c["file"], []).extend(ranges[id(c)])
        for f2, v in cutx.items():
            cuts.setdefault(f2, []).extend(v)
        for f, txt in orig.items():
            L = lines[f]
            # re-export / import lines that only name a deleted item
            for x, ln in enumerate(L):
                m = re.match(r"\s*(?:pub(?:\(crate\))?\s+)?use\s+[\w:]+::(\w+)\s*(?:as \w+)?;\s*$", ln)
                if m and m.group(1) in names:
                    cuts.setdefault(f, []).append((x, 0, x, len(ln)))
            starts = [0]
            for ln in L:
                starts.append(starts[-1] + len(ln) + 1)
            iv = sorted((starts[a] + b, starts[c2] + d) for a, b, c2, d in cuts.get(f, []))
            merged = []
            for lo, hi in iv:  # union of overlapping or nested ranges
                if merged and lo <= merged[-1][1]:
                    merged[-1][1] = max(merged[-1][1], hi)
                else:
                    merged.append([lo, hi])
            out_t = txt
            for lo, hi in reversed(merged):
                out_t = out_t[:lo] + out_t[hi:]
            (scratch / f).write_text(out_t)
        fj = scratch / "target/dc01" / f"probe{it}.json"
        sh(scratch, ["cargo", "check", "--workspace", "--keep-going", "--message-format=json"], fj)
        bad = set()
        unattr = []
        for m in diag_iter(fj):
            msg = m["message"]
            if msg["level"] != "error":
                continue
            names_in = set(re.findall(r"`([\w:<>]+)`", msg["message"]))
            for ch in msg["children"]:
                names_in |= set(re.findall(r"`([\w:<>]+)`", ch["message"]))
            last = {n.split("::")[-1] for n in names_in}
            hit = [c for c in deletable if id(c) in ranges and c["item"] in last]
            if hit:
                for c in hit:
                    bad.add(id(c))
                    result[id(c)] = "put back: " + msg["message"][:100]
            else:
                unattr.append(msg["message"][:160])
        print(f"probe {it}: {len(ranges)} deleted, {len(bad)} put back, {len(unattr)} unattributed errors")
        for u in unattr[:5]:
            print("   unattributed:", u)
        if not bad:
            for c in deletable:
                if id(c) in ranges:
                    result[id(c)] = "confirmed" if not unattr else "unresolved: build errors remain"
            break
    for f, t in orig.items():
        (scratch / f).write_text(t)
    cols = ["crate", "kind", "item", "file", "line", "tests", "context", "msg"]
    with open(out / "dc01-probe.tsv", "w") as fo:
        for c in cand:
            res = result.get(id(c), "not probed: kind " + c["kind"])
            fo.write("\t".join([str(c[k]) for k in cols[:6]] + [res]) + "\n")
    n = sum(1 for v in result.values() if v == "confirmed")
    print(f"probe: {n} confirmed by deletion of {len(deletable)} deletable ({len(cand)} compiler items)")


def stats(scratch, out, repo):
    pat = re.compile(r"\bpub\s+(?!\(|mod\b)")
    def count(root):
        n = 0
        for c in CRATES:
            for p in src_files(root, c):
                if p.name == "lib.rs":
                    continue
                for ln in p.read_text().split("\n"):
                    s = ln.lstrip()
                    if not s.startswith("//") and not re.match(r"pub use .*::\*;", s) and pat.search(ln):
                        n += 1
        return n
    base, still = count(repo), count(scratch)
    (out / "dc01-stats.txt").write_text(f"pub lines in libtransmission/daemon/utils non-test sources: base {base}, narrowed to pub(crate) at the fixed point {base - still}, kept pub (downstream use) {still}\n")
    print((out / "dc01-stats.txt").read_text().strip())


def review(scratch, out, repo):
    stats(scratch, out, repo)
    table = [l.split("\t") for l in (out / "dc01-table.tsv").read_text().splitlines()]
    cnames = {}
    for r in table:
        cnames.setdefault(r[2], []).append(r)
    defs, refs = {}, {}
    files = []
    for c in CRATES:
        files += src_files(scratch, c)  # scratch state: `pub` = kept public (downstream use), `pub(crate)` = narrowed
    texts = {p: [l for l in p.read_text().split("\n") if not l.lstrip().startswith("//")] for p in files}
    defrx = re.compile(r"\b(?:fn|struct|enum|trait|type|const|static)\s+(\w+)")
    for p, L in texts.items():
        for ln in L:
            for m in defrx.finditer(ln):
                defs.setdefault(m.group(1), set()).add(p.name)
    allwords = {}
    for p, L in texts.items():
        for w in re.findall(r"\b\w+\b", "\n".join(L)):
            allwords[w] = allwords.get(w, 0) + 1
    rows = []
    for md in sorted((repo / "docs/audit/review").glob("*.md")):
        t = md.read_text()
        sections = re.split(r"(?m)^## ", t)
        for sec in sections:
            head = sec.split("\n", 1)[0]
            lines = sec.split("\n")
            pick = lines if head.startswith("TEST-ONLY candidates") else [l for l in lines if re.search(r"no callers?|has no caller|never called", l, re.I)]
            for l in pick:
                for tok in re.findall(r"`([A-Za-z_][\w:]*)(?:\(\))?`", l):
                    name = tok.split("::")[-1]
                    if name in defs and not name.endswith("_test") and len(name) > 2:
                        rows.append((md.stem, tok, name))
    seen, out_rows = set(), []
    full = {p: "\n".join(L) for p, L in texts.items()}
    for stem, tok, name in rows:
        if (stem, tok) in seen:
            continue
        seen.add((stem, tok))
        qual = tok.split("::")[-2] if "::" in tok else None
        hits = [r for r in cnames.get(name, []) if not qual or qual in r[6] or Path(r[3]).stem == qual]
        if hits:
            out_rows.append((stem, tok, "compiler-confirmed", ";".join(f"{r[3]}:{r[4]}" for r in hits[:4])))
        else:
            vis = {"pub": set(), "pub(crate)": set(), "private": set()}
            for p, tx in full.items():
                if qual and not re.search(r"\b" + re.escape(qual) + r"\b", tx):
                    continue
                for m in re.finditer(r"^[ \t]*(pub\(crate\)\s+|pub\s+)?(?:(?:unsafe|const|async|extern\s+\"C\")\s+)*(?:fn|struct|enum|trait|type|const|static)\s+" + re.escape(name) + r"\b", tx, re.M):
                    v = m.group(1)
                    vis["private" if not v else ("pub(crate)" if "crate" in v else "pub")].add(p.name)
            if vis["pub"]:
                why = "kept pub in the scratch (named by a downstream crate, or restored by the loop's name match): treated as live"
            elif vis["pub(crate)"]:
                why = "narrowed to pub(crate) and still not reported: reached from a live root in the non-test build"
            else:
                why = "not a plain item definition (trait-impl method, macro or variant): reached or not reportable"
            fl = sorted(set().union(*vis.values()))[:3]
            out_rows.append((stem, tok, "NOT confirmed by compiler", f"{why}; def in {','.join(fl)}; {allwords.get(name, 0)} non-test occurrences incl. definition"))
    (out / "dc01-review.tsv").write_text("\n".join("\t".join(r) for r in out_rows) + "\n")
    print(f"review: {len(out_rows)} reviewer items that are current definitions, {sum(1 for r in out_rows if r[2].startswith('NOT'))} not confirmed")


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("--scratch", required=True)
    ap.add_argument("--out", required=True)
    ap.add_argument("--repo", default=".")
    ap.add_argument("stage", choices=["prep", "loop", "build", "table", "probe", "review", "all"])
    a = ap.parse_args()
    scratch, out, repo = Path(a.scratch).resolve(), Path(a.out).resolve(), Path(a.repo).resolve()
    out.mkdir(parents=True, exist_ok=True)
    st = [a.stage] if a.stage != "all" else ["prep", "loop", "build", "probe", "review"]
    for s in st:
        {"prep": lambda: prep(scratch), "loop": lambda: loop(scratch, out), "build": lambda: build(scratch, out), "table": lambda: build(scratch, out, True),
         "probe": lambda: probe(scratch, out), "review": lambda: review(scratch, out, repo)}[s]()


main()
