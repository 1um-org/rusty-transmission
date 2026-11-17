#!/usr/bin/env bash
# Usage: scripts/count-unsafe.sh [repo-root]
# RULEBOOK §7 "Counting": counts `unsafe` keywords (outside comments/strings, best effort)
# and `SAFETY:` comment lines in crates/*/src/**/*.rs, excluding crates/*/src/shim/** and
# crates/tr-*-sys. Prints per-file and total counts. Exit 1 if any `unsafe` has no
# `// SAFETY:` comment line directly above (attribute lines and continuation `//` lines of
# the same note are skipped); offenders are printed as file:line.
root="${1:-$(cd "$(dirname "$0")/.." && pwd)}"
exec python3 -I - "$root" <<'PY'
import sys, re, glob, os
root = sys.argv[1]
files = []
for p in sorted(glob.glob(os.path.join(root, "crates/*/src/**/*.rs"), recursive=True)):
    rel = os.path.relpath(p, root).split(os.sep)
    if rel[1].startswith("tr-") and rel[1].endswith("-sys"): continue
    if len(rel) > 3 and rel[3] == "shim": continue
    files.append(p)

def strip(src):
    """Blank out comments, strings, char literals (keeping newlines)."""
    out = []; i = 0; n = len(src)
    while i < n:
        c = src[i]
        if src.startswith("//", i):
            j = src.find("\n", i); j = n if j < 0 else j
            out.append(" " * (j - i)); i = j
        elif src.startswith("/*", i):
            depth = 1; j = i + 2
            while j < n and depth:
                if src.startswith("/*", j): depth += 1; j += 2
                elif src.startswith("*/", j): depth -= 1; j += 2
                else: j += 1
            out.append(re.sub(r"[^\n]", " ", src[i:j])); i = j
        elif c in "rbc" and (m := re.match(r'[bc]?r(#*)"', src[i:i+64])) and (i == 0 or not (src[i-1].isalnum() or src[i-1] == "_")):
            h = m.group(1)   # raw string, optionally byte/C-prefixed: br"..", br#".."#, cr".."
            end = '"' + h
            j = src.find(end, i + m.end()); j = n if j < 0 else j + len(end)
            out.append(re.sub(r"[^\n]", " ", src[i:j])); i = j
        elif c == '"':
            j = i + 1
            while j < n and src[j] != '"':
                j += 2 if src[j] == "\\" else 1
            j = min(j + 1, n)
            out.append(re.sub(r"[^\n]", " ", src[i:j])); i = j
        elif c == "'":
            m = re.match(r"'(\\.[^']*|[^\\'])'", src[i:i+12])
            if m: out.append(" " * m.end()); i += m.end()
            else: out.append(c); i += 1
        else:
            out.append(c); i += 1
    return "".join(out)

tot_u = tot_s = 0; bad = []
for p in files:
    src = open(p, encoding="utf-8", errors="replace").read()
    lines = src.split("\n"); clean = strip(src).split("\n")
    nu = ns = 0
    for idx, cl in enumerate(clean):
        if re.match(r"\s*//\s*SAFETY:", lines[idx]): ns += 1
        for _ in re.finditer(r"\bunsafe\b", cl):
            nu += 1
            k = idx - 1
            while k >= 0 and lines[k].strip().startswith("#["): k -= 1
            ok = False
            while k >= 0 and lines[k].strip().startswith("//"):
                if re.match(r"\s*//\s*SAFETY:", lines[k]): ok = True; break
                k -= 1
            if not ok: bad.append("%s:%d" % (os.path.relpath(p, root), idx + 1))
    if nu or ns: print("%6d unsafe %6d SAFETY  %s" % (nu, ns, os.path.relpath(p, root)))
    tot_u += nu; tot_s += ns
print("TOTAL unsafe=%d SAFETY=%d" % (tot_u, tot_s))
if bad:
    print("MISSING SAFETY note above:"); [print("  " + b) for b in bad]
    sys.exit(1)
PY
