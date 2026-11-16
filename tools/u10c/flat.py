#!/usr/bin/env python3
"""Flat profile from a perf.data: top N frames by self and inclusive time, Rust v0 symbols demangled approximately.
Usage (in a container with perf): flat.py perf.data [N]   (runs perf script, aggregates itself)"""
import collections
import re
import subprocess
import sys


_cache = {}


def demangle_all(syms):
    syms = [x for x in syms if x not in _cache]
    if syms:
        out = subprocess.run(["c++filt", "-s", "rust"], input="\n".join(syms) + "\n", capture_output=True, text=True).stdout.splitlines()
        for a, b in zip(syms, out):
            b = re.sub(r"\[[0-9a-f]{8,}\]", "", b)
            b = re.sub(r"\.llvm\.\d+$", "", b)
            _cache[a] = b
    return _cache


def main():
    data, topn = sys.argv[1], int(sys.argv[2]) if len(sys.argv) > 2 else 15
    out = subprocess.run(["perf", "script", "-i", data, "-F", "ip,sym"], capture_output=True, text=True).stdout
    selfc, incl, total = collections.Counter(), collections.Counter(), 0
    blocks = []
    for block in out.strip().split("\n\n"):
        frames = []
        for ln in block.strip().splitlines():
            parts = ln.split(None, 1)
            if len(parts) == 2:
                frames.append(parts[1].split("+0x")[0].strip())
        blocks.append(frames)
    dm = demangle_all(sorted({f for fr in blocks for f in fr}))
    for frames in blocks:
        frames = [dm[f][:160] for f in frames]
        if not frames:
            continue
        total += 1
        selfc[frames[0]] += 1
        for f in set(frames):
            incl[f] += 1
    print("samples", total)
    print("--- self")
    for f, c in selfc.most_common(topn):
        print("%6.1f%% %5d  %s" % (100.0 * c / total, c, f))
    print("--- inclusive")
    for f, c in incl.most_common(topn):
        print("%6.1f%% %5d  %s" % (100.0 * c / total, c, f))


main()
