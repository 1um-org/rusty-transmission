#!/usr/bin/env python3
# HK-41 part c (C108-H41c): shows that ev_loop.rs with its `#[cfg(test)]` constructs stripped is token-identical to the
# same file at a base commit (default 15212a09) stripped the same way, i.e. that every change since the base is a
# `#[cfg(test)]` item / field / statement and the non-test build is unchanged.
# Tokens: Rust lexed without whitespace and plain comments; doc comments (`///`, `//!`, `/** */`, `/*! */`) are kept as
# tokens (they are `#[doc]` attributes). A stripped construct is `#[cfg(test)]` plus the outer attributes and doc comments
# directly before it, plus the construct after it: up to and including the first `;` or `,` at depth 0, or the `}` that
# closes its first top-level brace group (then a directly following `;` / `,` is included and `else` continues), or up
# to (not including) a closing bracket of the enclosing group. Every stripped construct is printed for review.
# Usage (host or container, from the worktree root): python3 docs/audit/batches/C100/hk41c-cfgtest-strip.py [base] [path]
# Exit 0 when identical.
import re
import subprocess
import sys

BASE = sys.argv[1] if len(sys.argv) > 1 else "15212a09"
PATH = sys.argv[2] if len(sys.argv) > 2 else "crates/libtransmission/src/ev_loop.rs"

RAW = re.compile(r'(?:b|c)?r(#*)"')
STR = re.compile(r'(?:b|c)?"')
IDENT = re.compile(r"[A-Za-z0-9_]+")


def lex(s):
    toks = []
    i, n = 0, len(s)
    while i < n:
        c = s[i]
        if c.isspace():
            i += 1
            continue
        if s.startswith("//", i):
            j = s.find("\n", i)
            j = n if j < 0 else j
            text = s[i:j]
            if (text.startswith("///") and not text.startswith("////")) or text.startswith("//!"):
                toks.append(("doc", text.rstrip()))
            i = j
            continue
        if s.startswith("/*", i):
            depth, j = 1, i + 2
            while depth and j < n:
                if s.startswith("/*", j):
                    depth, j = depth + 1, j + 2
                elif s.startswith("*/", j):
                    depth, j = depth - 1, j + 2
                else:
                    j += 1
            text = s[i:j]
            if (text.startswith("/**") and not text.startswith("/**/") and not text.startswith("/***")) or text.startswith("/*!"):
                toks.append(("doc", text))
            i = j
            continue
        m = RAW.match(s, i)
        if m:
            end = '"' + m.group(1)
            j = s.index(end, m.end()) + len(end)
            toks.append(("lit", s[i:j]))
            i = j
            continue
        m = STR.match(s, i)
        if m:
            j = m.end()
            while s[j] != '"':
                j += 2 if s[j] == "\\" else 1
            toks.append(("lit", s[i : j + 1]))
            i = j + 1
            continue
        if c == "'":
            if s[i + 1] == "\\":
                j = i + 2
                while s[j] != "'":
                    j += 2 if s[j] == "\\" else 1
                toks.append(("lit", s[i : j + 1]))
                i = j + 1
                continue
            if i + 2 < n and s[i + 2] == "'":
                toks.append(("lit", s[i : i + 3]))
                i += 3
                continue
            m = IDENT.match(s, i + 1)
            toks.append(("life", s[i : m.end()]))
            i = m.end()
            continue
        m = IDENT.match(s, i)
        if m:
            toks.append(("id", m.group(0)))
            i = m.end()
            continue
        toks.append(("p", c))
        i += 1
    return toks


CFG = [("p", "#"), ("p", "["), ("id", "cfg"), ("p", "("), ("id", "test"), ("p", ")"), ("p", "]")]


def attr_end(toks, i):
    # toks[i] == '#', '[' ...: index after the matching ']'
    depth, j = 0, i + 1
    while True:
        t = toks[j][1]
        if t in "([{":
            depth += 1
        elif t in ")]}":
            depth -= 1
            if depth == 0:
                return j + 1
        j += 1


def strip(toks):
    out, removed, i = [], [], 0
    while i < len(toks):
        if toks[i : i + 7] != CFG:
            out.append(toks[i])
            i += 1
            continue
        # outer attributes / doc comments of the same construct directly before it
        start = len(out)
        while start > 0:
            if out[start - 1][0] == "doc":
                start -= 1
                continue
            if out[start - 1] == ("p", "]"):
                k, depth = start - 1, 0
                while k >= 0:
                    t = out[k][1]
                    if out[k][0] == "p" and t in ")]}":
                        depth += 1
                    elif out[k][0] == "p" and t in "([{":
                        depth -= 1
                        if depth == 0:
                            break
                    k -= 1
                if k >= 1 and out[k - 1] == ("p", "#"):
                    start = k - 1
                    continue
            break
        pre = out[start:]
        del out[start:]
        j = i + 7
        while j < len(toks) and toks[j] == ("p", "#"):
            j = attr_end(toks, j)
        depth = 0
        while j < len(toks):
            kind, t = toks[j]
            if kind == "p" and t in "([{":
                depth += 1
            elif kind == "p" and t in ")]}":
                if depth == 0:
                    break
                depth -= 1
                if depth == 0 and t == "}":
                    j += 1
                    if j < len(toks) and toks[j] in (("p", ";"), ("p", ",")):
                        j += 1
                        break
                    if j < len(toks) and toks[j] == ("id", "else"):
                        continue
                    break
            elif depth == 0 and kind == "p" and t in ";,":
                j += 1
                break
            j += 1
        removed.append(pre + toks[i:j])
        i = j
    return out, removed


def show(name, removed):
    print(f"{name}: {len(removed)} #[cfg(test)] constructs stripped")
    for r in removed:
        body = " ".join(t for _, t in r if not t.startswith("//") and not t.startswith("/*"))
        print(f"  - ({len(r)} tokens) {body[:200]}{' ...' if len(body) > 200 else ''}")


old_src = subprocess.run(["git", "show", f"{BASE}:{PATH}"], check=True, capture_output=True, text=True).stdout
new_src = open(PATH).read()
old_s, old_r = strip(lex(old_src))
new_s, new_r = strip(lex(new_src))
show(f"{PATH} at {BASE}", old_r)
show(f"{PATH} (worktree)", new_r)
print(f"tokens without #[cfg(test)]: base {len(old_s)}, worktree {len(new_s)}")
num = subprocess.run(["git", "diff", "--numstat", BASE, "--", PATH], check=True, capture_output=True, text=True).stdout
print(f"git diff --numstat {BASE} -- {PATH}: {num.strip() or '(no change)'}")
if old_s == new_s:
    print("TOKEN-IDENTICAL: yes (the non-test build of the file is unchanged)")
    sys.exit(0)
k = next((x for x in range(min(len(old_s), len(new_s))) if old_s[x] != new_s[x]), min(len(old_s), len(new_s)))
print(f"TOKEN-IDENTICAL: NO, first difference at token {k}:")
print("  base:     ", " ".join(t for _, t in old_s[max(0, k - 10) : k + 10]))
print("  worktree: ", " ".join(t for _, t in new_s[max(0, k - 10) : k + 10]))
sys.exit(1)
