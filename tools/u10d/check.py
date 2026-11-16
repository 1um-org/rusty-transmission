#!/usr/bin/env python3
"""Verify `u10d-wide emit` output against Python's pow(). Usage: u10d-wide emit N SEED | check.py"""
import sys
n = bad = 0
for line in sys.stdin:
    b, e, base, exp, mod, res = line.split()
    base, exp, mod, res = (int(x, 16) for x in (base, exp, mod, res))
    want = pow(base, exp, mod) if exp else (0 if mod == 1 else 1)
    n += 1
    if want != res:
        bad += 1
        print("MISMATCH", line.strip())
print(f"checked {n} cases, {bad} mismatches")
sys.exit(1 if bad else 0)
