#!/usr/bin/env python3
"""Name-check for cargo test logs (HK-25, D-19014).

libtransmission writes some messages straight to the C stderr (deviation
serializer.002), so in a combined log text can sit between "test NAME ... " and
its status, which then lands on a later line. A per-line grep for
"^test .* ... ok" loses such names. This tool pairs each name with the next
status line instead.

  test-names.py LOG                       print "STATUS NAME" per test
  test-names.py --base LOG --new LOG      print base names missing in new; rc 1 if any
  test-names.py --self-test               run against tools/test-names fixtures

Run as: python3 -I scripts/test-names.py ...
"""
import os
import re
import sys

NAME_RE = re.compile(r"^test (\S+) \.\.\. (.*)$")
STATUS_RE = re.compile(r"^(ok|FAILED|ignored(?:, .*)?|bench:.*)$")
# A partial stderr line can end right where the status was written: "...280ok".
GLUED_RE = re.compile(r"[^A-Za-z\s](ok|FAILED)$")
RESULT_RE = re.compile(r"^\s*test result: ")


def parse(path):
    """Return {name: [statuses in log order]}. A name never given a status gets 'unresolved'."""
    res = {}
    stack = []  # names waiting for a status (nested test runs print the same name again)
    with open(path, encoding="utf-8", errors="replace") as f:
        for raw in f:
            line = raw.rstrip("\r\n")
            m = NAME_RE.match(line)
            if m:
                name, rest = m.group(1), m.group(2).rstrip()
                if STATUS_RE.match(rest):
                    res.setdefault(name, []).append(rest.split(",")[0].split(":")[0])
                else:
                    res.setdefault(name, [])
                    g = GLUED_RE.search(rest)
                    if g:
                        res[name].append(g.group(1))
                    else:
                        stack.append(name)
                continue
            if stack:
                st = line.strip()
                g = GLUED_RE.search(line)
                if STATUS_RE.match(st):
                    res[stack.pop()].append(st.split(",")[0].split(":")[0])
                elif g:
                    res[stack.pop()].append(g.group(1))
                elif RESULT_RE.match(line):
                    for name in stack:
                        res[name].append("unresolved")
                    stack = []
    for name in stack:
        res[name].append("unresolved")
    return res


def final(statuses):
    if "FAILED" in statuses:
        return "FAILED"
    if "ok" in statuses:
        return "ok"
    return statuses[-1] if statuses else "unresolved"


def compare(base, new):
    b, n = parse(base), parse(new)
    missing = sorted(set(b) - set(n))
    for name in missing:
        print("MISSING", name)
    bad = sorted(k for k in n if final(n[k]) in ("FAILED", "unresolved"))
    for name in bad:
        print("NOT-OK", final(n[name]), name)
    print(f"base={len(b)} new={len(n)} missing={len(missing)} not_ok={len(bad)}")
    return 1 if missing else 0


def self_test():
    d = os.path.join(os.path.dirname(os.path.abspath(__file__)), "..", "tools", "test-names")
    ok = True

    def check(cond, msg):
        nonlocal ok
        print(("PASS " if cond else "FAIL ") + msg)
        ok = ok and cond

    r = parse(os.path.join(d, "g0b-serializer.log"))
    check(final(r.get("tests::serializer_tests::rw06_golden::rw06_golden_custom_converter_registry", [])) == "ok",
          "stderr between name and ok (serializer)")
    check(final(r.get("tests::serializer_tests::rw06_golden::rw06_golden_enum_and_scalar_converter_tables", [])) == "ok",
          "second interleaved name")
    check(final(r.get("tests::serializer_tests::SerializerTest_usesVectors", [])) == "ok", "plain line")
    r = parse(os.path.join(d, "a78p-interleaved.log"))
    check(final(r.get("tests::scaffold_rejects_missing_path", [])) == "ok", "interleaved scaffold name")
    check(final(r.get("remote::tests::missing_tr_auth_exits_with_failure", [])) == "ok", "nested run, same name twice")
    r = parse(os.path.join(d, "unresolved.log"))
    check(final(r.get("t::glued", [])) == "ok", "status glued to stderr text")
    check(final(r.get("t::never", [])) == "unresolved", "no status stays unresolved")
    check(final(r.get("t::bad", [])) == "FAILED", "FAILED status on later line")
    rc = compare(os.path.join(d, "a78p-interleaved.log"), os.path.join(d, "a78p-interleaved.log"))
    check(rc == 0, "compare identical rc 0")
    rc = compare(os.path.join(d, "a78p-interleaved.log"), os.path.join(d, "g0b-serializer.log"))
    check(rc == 1, "compare reports missing rc 1")
    return 0 if ok else 1


def main(argv):
    if argv == ["--self-test"]:
        return self_test()
    if len(argv) == 4 and argv[0] == "--base" and argv[2] == "--new":
        return compare(argv[1], argv[3])
    if len(argv) == 1 and not argv[0].startswith("-"):
        for name, st in sorted(parse(argv[0]).items()):
            print(final(st), name)
        return 0
    print(__doc__, file=sys.stderr)
    return 2


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
