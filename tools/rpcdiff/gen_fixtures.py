#!/usr/bin/env python3
"""Generate the deterministic RPC-diff fixtures: content files and .torrent files.

Usage: gen_fixtures.py OUTDIR CREATE_BIN [only-rust-torrent]
  OUTDIR/content/...   payload files (seeded PRNG, byte-identical on every run)
  OUTDIR/torrents/*.torrent  made with CREATE_BIN (transmission-create)
Tracker URLs point at hosts on the internal Docker network that do not exist (or at .invalid).
"""
import os
import random
import subprocess
import sys

out, create = sys.argv[1], sys.argv[2]
only_rust = len(sys.argv) > 3
content = os.path.join(out, "content")
tdir = os.path.join(out, "torrents")
os.makedirs(tdir, exist_ok=True)


def blob(path, size, seed):
    p = os.path.join(content, path)
    os.makedirs(os.path.dirname(p), exist_ok=True)
    with open(p, "wb") as f:
        f.write(random.Random(seed).randbytes(size))


TRK = "http://rd-tracker.invalid:6969/announce"
TRK2 = "udp://rd-tracker.invalid:6969/announce"

if not only_rust:
    blob("multi/a.txt", 40000, 1)
    blob("multi/sub/b.bin", 100000, 2)
    blob("multi/sub/c.bin", 30000, 3)
    blob("single.bin", 70000, 4)
    blob("priv/p.bin", 20000, 5)
    blob("web/w.bin", 50000, 6)
    blob("uni/ä.txt", 5000, 7)
    blob("uni/日本.bin", 3000, 8)
    blob("big/big.bin", 600000, 9)
    # a partly corrupt copy of multi for the verify scenarios (same names, other bytes in b.bin)
    blob("partial/multi/a.txt", 40000, 1)
    blob("partial/multi/sub/b.bin", 100000, 22)
    blob("partial/multi/sub/c.bin", 30000, 3)
else:
    blob("rust/r1.bin", 33000, 11)
    blob("rust/r2.bin", 17000, 12)


def make(name, src, *args):
    cmd = [create, "-o", os.path.join(tdir, name + ".torrent"), "-s", "16", *args, os.path.join(content, src)]
    r = subprocess.run(cmd, capture_output=True, text=True)
    sys.stdout.write("%s: rc=%d %s\n" % (name, r.returncode, (r.stdout + r.stderr).strip().replace("\n", " | ")))
    if r.returncode:
        sys.exit(1)


if not only_rust:
    make("multi", "multi", "-t", TRK, "-t", "", "-t", TRK2 , "-c", "rpcdiff multi")
    make("single", "single.bin", "-t", TRK2, "-c", "rpcdiff single")
    make("priv", "priv", "-p", "-t", TRK, "-r", "rd")
    make("web", "web", "-t", TRK, "-w", "http://rd-web.invalid/files/", "-w", "http://rd-web2.invalid/")
    make("uni", "uni", "-t", TRK)
    make("big", "big", "-t", TRK, "-s", "32")
    with open(os.path.join(tdir, "garbage.torrent"), "wb") as f:
        f.write(b"this is not a torrent file\n")
    with open(os.path.join(tdir, "empty.torrent"), "wb") as f:
        pass
    with open(os.path.join(tdir, "truncated.torrent"), "wb") as f:
        f.write(open(os.path.join(tdir, "multi.torrent"), "rb").read()[:120])
else:
    make("rust-created", "rust", "-t", TRK, "-c", "made by the rust transmission-create")
