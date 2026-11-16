#!/usr/bin/env python3
"""Deterministic payload for the transmission-create differential run (Phase 4 U9a). Usage: gen_lib_payload.py DIR"""
import os
import random
import sys

root = sys.argv[1]
rnd = random.Random(424242)


def w(rel, size):
    p = os.path.join(root, rel)
    os.makedirs(os.path.dirname(p), exist_ok=True)
    with open(p, "wb") as f:
        f.write(bytes(rnd.getrandbits(8) for _ in range(size)))


w("single/one.bin", 100000)
w("multi/a/b/c.txt", 5000)
w("multi/a/d.bin", 40000)
w("multi/e.mkv", 70000)
w("multi/empty.txt", 0)
w("multi/one-byte", 1)
w("multi/exact16k.dat", 16384)
w("multi/z/65537.dat", 65537)
w("multi/unicode-é.txt", 777)
w("multi/space name.txt", 1234)
w("multi/.hidden", 99)
