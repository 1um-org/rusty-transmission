#!/usr/bin/env python3
"""HK-27: row-count comparison of two ut_udp logs (method of docs/audit/batches/B79/ut-udp-noise-floor.md).
Usage: ut_udp_compare.py A.log B.log      prints the number of differing event rows and the rows.
Event lines only (the part before '---- daemon log'); the leading timestamp is dropped; tid, nextAnn, pid, the peer port
tuple and 'from port N' are masked. Row count = number of '+'/'-' lines of difflib.ndiff."""
import difflib
import re
import sys


def norm(path):
    rows = []
    for line in open(path, errors="replace"):
        if line.startswith("---- daemon log"):
            break
        m = re.match(r"\s*\d+\.\d+ (.*)", line)
        if not m:
            continue
        t = m.group(1)
        t = re.sub(r"tid=[0-9a-f]{8}", "tid=T", t)
        t = re.sub(r"nextAnn=-?\d+|nextAnn=None", "nextAnn=N", t)
        t = re.sub(r"pid=\d+", "pid=P", t)
        t = re.sub(r"\('[\d.]+', \d+\)", "(PEER)", t)
        t = re.sub(r"from port \d+", "from port N", t)
        t = re.sub(r"launch aligned to phase [\d.]+ s of the 10 s cycle \(now [\d.]+\)", "launch aligned", t)
        rows.append(t)
    return rows


def diff(a, b):
    return [d for d in difflib.ndiff(norm(a), norm(b)) if d[0] in "+-"]


if __name__ == "__main__":
    d = diff(sys.argv[1], sys.argv[2])
    print(len(d))
    for r in d:
        print(r)
