#!/usr/bin/env python3
"""Name-check for cargo test logs (HK-25, D-19014).

libtransmission writes some messages straight to the C stderr (deviation
serializer.002), so in a combined log text can sit between "test NAME ... " and
its status, which then lands on a later line. A per-line grep for
"^test .* ... ok" loses such names. This tool pairs each name with the next
status line instead.

Keys are (binary, name): the binary comes from the "Running ..." / "Doc-tests ..."
header (hash stripped), so equal names in different binaries do not collide.
Names may contain spaces ("... - should panic", doc-tests "(line N) - compile fail").

  test-names.py LOG                       print "STATUS BINARY NAME" per test, then per-binary
                                          count check against each "test result:" line and totals
  test-names.py --base LOG --new LOG      print base keys missing in new; rc 1 if any missing
  test-names.py --self-test               run against tools/test-names fixtures

Policy:
- rc reflects MISSING names only. Test failures are cargo's rc, not this tool's.
- NOT-OK lines (no rc effect) list new keys that are FAILED, unresolved ("present but no
  status in the log"), conflicting (ok and ignored for one key), or ok/ignored in the base but
  ignored/FAILED/unresolved in new.
- unresolved: shim/strings.rs write_tests re-run the test binary as a child (--exact b11_child)
  that prints "test ...b11_child ... " and process::exit()s; the parent's "ok" lands on the
  child's line, so the two parent names have no status of their own. Present, not ok.
- A line "ok     Running ..." (status then header) counts as status plus header; the header applies
  after the current binary's "test result:" line.
- Doc-test ordinals: doc-tests of one item that share a name after "(line N)" is dropped get "#n" by log
  order; if the log order changes, two doc-tests of one item may pair wrongly (a NOT-OK warning at most,
  no rc effect). Remove plus add on the same item is not detectable by a name check.
- A glued status ("rpc.rs:280ok") only counts after a digit, ], * or ) and a standalone FAILED
  line before the next "test " line overrides it. A key with any FAILED is never ok.

Run as: python3 -I scripts/test-names.py ...
"""
import os
import re
import sys

NAME_RE = re.compile(r"^test (.+?) \.\.\. (.*)$")
STATUS_RE = re.compile(r"^(ok|FAILED|ignored(?:, .*)?|bench:.*)$")
# A status directly followed by a header on one line: "ok     Running unittests src/lib.rs (...)".
STATUS_HDR_RE = re.compile(r"^(ok|FAILED|ignored\S*)\s+(?:Running|Doc-tests) ")
# A partial stderr line can end right where the status was written: "...280ok", "[2026ok".
GLUED_RE = re.compile(r"[0-9\]*)](ok|FAILED)$")
RESULT_RE = re.compile(r"^\s*test result: \S+\. (\d+) passed; (\d+) failed; (\d+) ignored;")
RUN_RE = re.compile(r"\bRunning (.+?)(?: \((.*?)\))?\s*$")
DOC_RE = re.compile(r"\bDoc-tests (\S+)")
HASH_RE = re.compile(r"-[0-9a-f]{16}$")


def label_of(m):
    desc, path = m.group(1), m.group(2)
    if path:
        b = HASH_RE.sub("", path.rstrip("/").split("/")[-1])
        pm = re.search(r"/build/([^/]+)/[^/]+/out/", path)
        return (pm.group(1) + "/" if pm else "") + b + " [" + desc + "]"
    return desc


def short(st):
    return st.split(",")[0].split(":")[0]


LINE_RE = re.compile(r" \(line \d+\)")


def parse(path):
    """Return (statuses, results): statuses {(binary, name): [status...]}, results
    {binary: [passed, failed, ignored]} summed from the "test result:" lines.

    The binary of a test is the last "Running"/"Doc-tests" header before it. A header
    that arrives while a test still waits for its status (cargo's stderr overtaking the
    buffered stdout of the binary that is finishing) belongs to the NEXT binary and only
    applies after the current binary's "test result:" line.
    Doc-test names lose "(line N)" (lines move between commits) and get an ordinal."""
    recs = []  # [label, name, [statuses]]
    results = {}
    stack = []  # recs waiting for a status (nested test runs print the same name again)
    label = ""
    pending = []  # headers of later binaries, in log order; the next one applies after a result line
    last = None  # rec whose status was glued; a following bare FAILED overrides it
    # HK-34: stdout (test lines, "test result:") and stderr (headers) merge in any order, but each
    # keeps its own order: header k belongs to the k-th "test result:" block. `label` is the header
    # bound to the current block (has_hdr); every further header before that block's result line
    # (before its first test line or after it) queues in `pending`.
    has_hdr = False  # label is bound to the current (or next) block
    late = None  # HK-57: counts of a "test result:" block that came before its own header
    with open(path, encoding="utf-8", errors="replace") as f:
        for raw in f:
            line = raw.rstrip("\r\n")
            rm = RUN_RE.search(line)
            dm = DOC_RE.search(line)
            m = NAME_RE.match(line)
            if m:
                last = None
                name, rest = m.group(1), m.group(2).rstrip()
                rec = [label, name, []]
                recs.append(rec)
                sh = STATUS_HDR_RE.match(rest)
                if STATUS_RE.match(rest):
                    rec[2].append(short(rest))
                elif sh:
                    rec[2].append(short(sh.group(1)))
                    # the header belongs to the next binary: applies after this one's result line
                    pending.append(label_of(rm) if rm else "Doc-tests " + dm.group(1))
                else:
                    g = GLUED_RE.search(rest)
                    if g:
                        rec[2].append(g.group(1))
                        last = rec
                    else:
                        stack.append(rec)
                        if rm:
                            pending.append(label_of(rm))
                continue
            st = line.strip()
            hdr_done = False
            if stack:
                g = GLUED_RE.search(line)
                sh = STATUS_HDR_RE.match(st)
                if sh:
                    stack.pop()[2].append(short(sh.group(1)))
                    pending.append(label_of(rm) if rm else "Doc-tests " + dm.group(1))
                    hdr_done = True
                elif STATUS_RE.match(st):
                    stack.pop()[2].append(short(st))
                elif g:
                    last = stack.pop()
                    last[2].append(g.group(1))
                elif RESULT_RE.match(line):
                    for rec in stack:
                        rec[2].append("unresolved")
                    stack = []
            elif st == "FAILED" and last is not None:
                last[2].append("FAILED")
                last = None
            if (rm or dm) and not hdr_done:
                new = label_of(rm) if rm else "Doc-tests " + dm.group(1)
                if late is not None and not stack and not has_hdr:
                    # HK-57: this header is the late one of the result block seen before it
                    c = results.setdefault(new, [0, 0, 0])
                    for i in range(3):
                        c[i] += late[i]
                    late = None
                    label = new
                elif stack or has_hdr:
                    pending.append(new)
                else:
                    label = new
                    has_hdr = True
            r = RESULT_RE.match(line)
            if r:
                if not has_hdr and not pending and late is None:
                    # HK-57: a block with no header yet (stdout ran ahead of stderr): its own header comes later
                    late = [int(r.group(i + 1)) for i in range(3)]
                    continue
                has_hdr = False
                c = results.setdefault(label, [0, 0, 0])
                for i in range(3):
                    c[i] += int(r.group(i + 1))
                if pending:
                    label, has_hdr = pending.pop(0), True
    if late is not None:  # HK-57: no later header came: count it where it used to go
        c = results.setdefault(label, [0, 0, 0])
        for i in range(3):
            c[i] += late[i]
    for rec in stack:
        rec[2].append("unresolved")
    res = {}
    seen = {}
    for label, name, st in recs:
        if label.startswith("Doc-tests"):
            base = LINE_RE.sub("", name)
            n = seen[(label, base)] = seen.get((label, base), 0) + 1
            name = base if n == 1 and LINE_RE.search(name) is None else f"{base} #{n}"
        res.setdefault((label, name), []).extend(st)
    return res, results


def final(statuses):
    s = set(statuses)
    if "FAILED" in s:
        return "FAILED"
    if "ok" in s and "ignored" in s:
        return "conflict"
    if "ok" in s:
        return "ok"
    if "ignored" in s:
        return "ignored"
    return statuses[-1] if statuses else "unresolved"


def check_counts(res, results):
    """Per binary: tool counts vs the 'test result:' line. Returns (mismatch lines, totals)."""
    cnt = {}
    for (label, _), st in res.items():
        c = cnt.setdefault(label, {"ok": 0, "FAILED": 0, "ignored": 0})
        f = final(st)
        if f in c:
            c[f] += 1
    out, tot = [], [0, 0, 0]
    for label in sorted(set(cnt) | set(results)):
        c = cnt.get(label, {"ok": 0, "FAILED": 0, "ignored": 0})
        r = results.get(label, [0, 0, 0])
        tool = [c["ok"], c["FAILED"], c["ignored"]]
        for i in range(3):
            tot[i] += tool[i]
        if tool != r:
            out.append(f"MISMATCH {label}: tool ok/failed/ignored={tool} result-line={r}")
    return out, tot


def report_counts(res, results):
    mm, tot = check_counts(res, results)
    for line in mm:
        print(line)
    rt = [sum(r[i] for r in results.values()) for i in range(3)]
    print(f"totals tool ok/failed/ignored={tot} result-lines passed/failed/ignored={rt} mismatched_binaries={len(mm)}")


def compare(base, new):
    (b, _), (n, _) = parse(base), parse(new)
    missing = sorted(set(b) - set(n))
    for label, name in missing:
        print("MISSING", label, name)
    bad = []
    for k in sorted(n):
        fn = final(n[k])
        fb = final(b[k]) if k in b else None
        if fn in ("FAILED", "unresolved", "conflict") or (fb in ("ok", "ignored") and fn != fb):
            bad.append((fn, k))
    for fn, (label, name) in bad:
        print("NOT-OK", fn, label, name)
    print(f"base={len(b)} new={len(n)} missing={len(missing)} not_ok={len(bad)}")
    return 1 if missing else 0


def get(r, name):
    """Statuses of NAME in any binary (self-test helper)."""
    out = []
    for (_, n), st in r.items():
        if n == name:
            out += st
    return out


def self_test():
    d = os.path.join(os.path.dirname(os.path.abspath(__file__)), "..", "tools", "test-names")
    ok = True

    def check(cond, msg):
        nonlocal ok
        print(("PASS " if cond else "FAIL ") + msg)
        ok = ok and cond

    r, _ = parse(os.path.join(d, "g0b-serializer.log"))
    check(final(get(r, "tests::serializer_tests::rw06_golden::rw06_golden_custom_converter_registry")) == "ok",
          "stderr between name and ok (serializer)")
    check(final(get(r, "tests::serializer_tests::rw06_golden::rw06_golden_enum_and_scalar_converter_tables")) == "ok",
          "second interleaved name")
    check(final(get(r, "tests::serializer_tests::SerializerTest_usesVectors")) == "ok", "plain line")
    r, _ = parse(os.path.join(d, "a78p-interleaved.log"))
    check(final(get(r, "tests::scaffold_rejects_missing_path")) == "ok", "interleaved scaffold name")
    check(final(get(r, "remote::tests::missing_tr_auth_exits_with_failure")) == "ok", "nested run, same name twice")
    r, _ = parse(os.path.join(d, "unresolved.log"))
    check(final(get(r, "t::glued")) == "ok", "status glued to stderr text")
    check(final(get(r, "t::never")) == "unresolved", "no status stays unresolved")
    check(final(get(r, "t::bad")) == "FAILED", "FAILED status on later line")
    check(final(get(r, "t::glued_then_failed")) == "FAILED", "bare FAILED overrides glued ok")
    check(final(get(r, "t::under_ok")) == "unresolved", "_ok / .is_ok text is not a status")
    # fixture cut from ci-A78f.log:70-86 (+2 names); "ok     Running unittests ..." on one line
    r, res = parse(os.path.join(d, "status-header.log"))
    lr = "difftest/lib_regress [tests/lib_regress.rs]"
    lt = "libtransmission/libtransmission [unittests src/lib.rs]"
    check(final(r.get((lr, "tr_strpercent_nan_prints_like_fmt"), [])) == "ok",
          "status followed by header on one line: ok in lib_regress")
    check(final(r.get((lt, "tests::after_header_one"), [])) == "ok" and
          final(r.get((lt, "tests::after_header_two"), [])) == "ok",
          "tests after the glued header belong to libtransmission")
    check(check_counts(r, res)[0] == [], "status-header fixture counts match")
    r, _ = parse(os.path.join(d, "spaces.log"))
    check(final(get(r, "shim::conc::tests::broken_promise - should panic")) == "ok", "should_panic name with spaces")
    check(final(get(r, "crates/x/src/a.rs - a::b - compile fail #1")) == "ok", "doc-test name with spaces")
    r, res = parse(os.path.join(d, "collision.log"))
    ka = [k for k in r if k[1] == "help_to_full_device_fails"]
    check(len(ka) == 2 and sorted(final(r[k]) for k in ka) == ["ignored", "ok"], "same name in two binaries stays separate")
    check(final(["ok", "ignored"]) == "conflict", "ok+ignored on one key is not ok")
    check(final(["ok", "FAILED"]) == "FAILED", "ok+FAILED is FAILED")
    mm, tot = check_counts(r, res)
    check(mm == [] and tot == [1, 0, 1], "per-binary counts match result lines")
    a = os.path.join(d, "a78p-interleaved.log")
    check(compare(a, a) == 0, "compare identical rc 0")
    check(compare(a, os.path.join(d, "g0b-serializer.log")) == 1, "compare reports missing rc 1")
    check(compare(os.path.join(d, "collision.log"), os.path.join(d, "collision-ignored.log")) == 0,
          "ok in base, ignored in new: NOT-OK, rc unchanged")
    return 0 if ok else 1


def main(argv):
    if argv == ["--self-test"]:
        return self_test()
    if len(argv) == 4 and argv[0] == "--base" and argv[2] == "--new":
        return compare(argv[1], argv[3])
    if len(argv) == 1 and not argv[0].startswith("-"):
        res, results = parse(argv[0])
        for (label, name), st in sorted(res.items()):
            print(final(st), label, name)
        report_counts(res, results)
        return 0
    print(__doc__, file=sys.stderr)
    return 2


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
