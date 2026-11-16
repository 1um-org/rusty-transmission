#!/usr/bin/env python3
"""Deterministic case generator for the replaced-library differential test (Phase 4 U9a).

Writes one case file per mode into --out; every line is one case (see driver_lib.cc / difftest-lib.rs).
Usage: gen_lib_cases.py --out DIR [--count N] [--seed S] [--clients-src PATH]
"""
import argparse
import math
import os
import random
import re
import struct


def dbits(x):
    return "%016x" % struct.unpack("<Q", struct.pack("<d", x))[0]


def hx(b):
    return b.hex() if b else "-"


def gen_pct(rnd, n):
    edge = [0.0, -0.0, 0.001, 0.005, 0.01, 0.5, 0.994, 0.995, 0.999999, 1.0, 1.5, 4.99, 4.994, 4.995, 4.999, 4.9999999,
            4.99999999999999, 5.0, 5.0001, 9.99, 10.0, 12.345, 99.9, 99.94, 99.95, 99.99, 99.999, 99.9999999,
            99.99999999999999, 100.0, 100.4, 100.5, 101.0, 999.5, 1000.0, 12345.678, 1e5, 1e9, 2147483647.0, 2147483648.0,
            -2147483648.0, -2147483649.0, 4294967296.0, 1e15, 1e16, 1e17, 1e22, 1e100, 1e127, 1e128, 1e300,
            1.7976931348623157e308, 5e-324, 2.2250738585072014e-308, float("nan"), struct.unpack("<d", struct.pack("<Q", 0xFFF8000000000000))[0], struct.unpack("<d", struct.pack("<Q", 0x7FF0000000000001))[0], float("inf"), float("-inf"), -1.0, -2.0,
            -0.5, -1.5, -2.5, -3.0, -100.0, -1e10, 0.1, 0.2, 0.3, 1 / 3, 2 / 3, 1e-5, 1e-10]
    cases = [dbits(x) for x in edge]
    for k in range(0, 3000):
        # k/1000 style numbers around the rounding boundaries
        cases.append(dbits(k / 1000.0))
        cases.append(dbits(k / 100.0 + 0.005 - 1e-12))
    while len(cases) < n:
        r = rnd.random()
        if r < 0.4:
            x = 10 ** rnd.uniform(-6, 8) * rnd.choice([1, 1, -1])
        elif r < 0.6:
            x = round(rnd.uniform(0, 200), rnd.randint(0, 6))
        elif r < 0.8:
            x = rnd.uniform(0, 6)
        else:
            x = struct.unpack("<d", struct.pack("<Q", rnd.getrandbits(64)))[0]
        cases.append(dbits(x))
    return cases[:n]


def gen_ratio(rnd, n):
    edge = [(0, 0), (1, 0), (0, 1), (1, 1), (2 ** 64 - 1, 1), (2 ** 64 - 1, 2 ** 64 - 1), (1, 2 ** 64 - 1), (999, 1000),
            (1000, 1000), (1023, 1024), (5, 1), (499, 100), (500, 100), (10 ** 19, 3)]
    cases = ["%d %d" % e for e in edge]
    while len(cases) < n:
        a = rnd.getrandbits(rnd.randint(0, 64))
        b = rnd.getrandbits(rnd.randint(0, 64))
        cases.append("%d %d" % (a, b))
    return cases[:n]


def gen_values(rnd, n):
    cases = []
    bounds = set()
    for base in (1000, 1024):
        for e in range(0, 7):
            m = base ** e
            for mult in (0.001, 0.9, 0.98, 0.99, 0.9949, 0.995, 0.99995, 0.9995, 0.999, 1, 1.0005, 1.001, 99.99, 99.994,
                         99.995, 99.9951, 100, 100.04, 100.05, 999, 999.4, 999.5, 999.9, 999.94, 999.95, 1000, 1023,
                         1023.5, 1024, 1536, 12345):
                for d in (-1, 0, 1):
                    q = int(m * mult) + d
                    if 0 <= q < 2 ** 64:
                        bounds.add(q)
    bounds.update([0, 1, 2 ** 63, 2 ** 64 - 1, 2 ** 53, 2 ** 53 + 1])
    for q in sorted(bounds):
        cases.append("u %d 0 64" % q)
    for q in sorted(rnd.sample(sorted(bounds), 60)):
        for buflen in (1, 2, 3, 5, 8, 9, 12):
            cases.append("u %d 0 %d" % (q, buflen))
    for u in range(5):
        for q in (0, 1, 3, 999, 1000, 1023, 1024, 1500, 2 ** 20, 10 ** 12):
            cases.append("u %d %d 64" % (q, u))
    for u in range(5):
        for x in (0.0, 0.5, 1.0, 1.5, 0.001, 99.995, 999.5, 1e6, 1.23456789e9, 1e19, 1.8446744073709552e19, 1e30, -1.0,
                  float("nan"), float("inf"), float("-inf"), 5e-324):
            cases.append("d %s %d 64" % (dbits(x), u))
        for q in (-1, -1000, -2 ** 63, 2 ** 62, 7):
            cases.append("n %d %d 64" % (q, u))
    while len(cases) < n:
        cases.append("u %d %d 64" % (rnd.getrandbits(rnd.randint(1, 64)), rnd.randint(0, 4)))
        cases.append("d %s %d 64" % (dbits(10 ** rnd.uniform(-3, 18)), rnd.randint(0, 4)))
    return cases[:n]


def clients_prefixes(path):
    try:
        src = open(path, encoding="utf-8").read()
    except OSError:
        return ["-TR", "-UT", "-BC", "-AZ", "-LT", "-qB", "-DE", "-LH", "-SP", "OP", "XBT"]
    return sorted(set(re.findall(r'^\s*\{ "([^"]+)", "', src, re.M)))


def gen_clients(rnd, n, clients_src):
    pfx = clients_prefixes(clients_src)
    cases = []
    alnum = b"0123456789abcdefghijklmnopqrstuvwxyzABCDEFGHIJKLMNOPQRSTUVWXYZ-._"
    printable = bytes(range(0x20, 0x7F))

    def pad(b):
        b = b[:20]
        return b + bytes(rnd.choice(printable) for _ in range(20 - len(b)))

    for p in pfx:
        for _ in range(3):
            body = bytes(rnd.choice(b"0123456789") for _ in range(4))
            pid = p.encode() + body + b"-" if p.startswith("-") else p.encode() + body
            cases.append((pad(pid), 80))
        # versions with letters and zeros
        cases.append((pad(p.encode() + b"0000-"), 80))
        cases.append((pad(p.encode() + b"9z9Z-"), 80))
        cases.append((pad(p.encode() + bytes(rnd.choice(alnum) for _ in range(6))), 80))
    # Shadow, BitComet, BitSpirit, Opera, Mainline and friends
    specials = [b"S58B-----", b"S5-8-11--", b"T03I-----", b"A5812----", b"U1-2-3---", b"O100", b"exbc\x01\x23LORD",
                b"exbc\x0c\x05BLOR", b"FUTB\x00\x01", b"\x00\x02BS", b"\x00\x00BS", b"\x00\xffBS",
                b"M4-20-8--", b"Q1-0-0--", b"M10-1-2-", b"Opera9000", b"-ZZ0000-", b"XBT140-", b"XBT140",
                b"-BOWA0C-", b"-TS0008-", b"-FG0000-", b"Deadman", b"-WW0000-", b"-UT355S-", b"-UT3550-",
                b"-UM1840-", b"-lt0D80-", b"-lt0D60-", b"-LT0D80-", b"-TR2940-", b"-TR4140-", b"-TR000Z-"]
    for s in specials:
        cases.append((pad(s), 80))
    for _ in range(300):
        cases.append((bytes(rnd.getrandbits(8) for _ in range(20)), 80))
    for _ in range(100):
        cases.append((bytes(rnd.choice(printable) for _ in range(20)), 80))
    base = list(cases)
    # small buffers
    for pid, _ in rnd.sample(base, min(len(base), 150)):
        for bl in (2, 3, 6, 10):
            cases.append((pid, bl))
    rnd.shuffle(cases)
    return ["%s %d" % (hx(pid), bl) for pid, bl in cases][:max(n, len(cases))]


def gen_addr(rnd, n):
    s = [
        "1.2.3.4", "0.0.0.0", "255.255.255.255", "256.1.1.1", "1.2.3", "1.2.3.4.5", "01.02.03.04", "1.2.3.4:80", "1.2.3.4:0",
        "1.2.3.4:65535", "1.2.3.4:65536", "1.2.3.4:-1", "1.2.3.4:", ":80", "", " ", "1.2.3.4 ", " 1.2.3.4", "::", "::1",
        "[::1]", "[::1]:80", "[::1]:", "::1:80", "[::ffff:1.2.3.4]:5", "::ffff:1.2.3.4", "2001:db8::1", "2001:DB8::1",
        "2001:db8:0:0:0:0:0:1", "2001:db8::1%eth0", "fe80::1%lo", "fe80::1%999", "[fe80::1%1]:7", "[2001:db8::1]:6881",
        "[2001:db8::1]6881", "[2001:db8::1", "2001:db8::1]", "1:2:3:4:5:6:7:8", "1:2:3:4:5:6:7:8:9", "g::1", "localhost",
        "example.com:80", "0x7f.0.0.1", "127.1", "1.2.3.4abc", "abc", "[::]:1", "[::]", "1.2.3.4:99999999999",
        "1.2.3.4:00080", "1.2.3.4:+80", "[1.2.3.4]:80", "0:0:0:0:0:ffff:102:304", "::1.2.3.4", "1::", "::1::",
    ]
    cases = ["s " + hx(x.encode()) for x in s]
    for _ in range(150):
        cases.append("c4 " + hx(bytes(rnd.getrandbits(8) for _ in range(6))))
        cases.append("c6 " + hx(bytes(rnd.getrandbits(8) for _ in range(18))))
    for _ in range(100):
        a = ".".join(str(rnd.randint(0, 300)) for _ in range(4))
        cases.append("s " + hx(("%s:%d" % (a, rnd.randint(-5, 70000))).encode()))
        g = ":".join("%x" % rnd.getrandbits(rnd.randint(1, 16)) for _ in range(rnd.randint(2, 9)))
        cases.append("s " + hx(rnd.choice(["[%s]:%d", "%s", "[%s]"]).replace("%d", str(rnd.randint(0, 70000))).replace("%s", g).encode()))
    return cases[:max(n, len(cases))]


def gen_num(rnd, n):
    strs = [
        "0", "-0", "+0", "1", "-1", "+1", "42", "  42", "42  ", "42abc", "abc42", "4 2", "007", "-007", "00", "0x10", "0X1f",
        "0b11", "010", "1e5", "1E5", "1e+5", "1e-5", "1.5", "1.5e3", ".5", "5.", "-.5", "+.5", ".", "-", "+", "", " ",
        "1.", "1..2", "1e", "1e+", "e5", "inf", "-inf", "+inf", "infinity", "INF", "Infinity", "nan", "NaN", "-nan",
        "nan(abc)", "infx", "nanx", "2147483647", "2147483648", "-2147483648", "-2147483649", "4294967295", "4294967296",
        "9223372036854775807", "9223372036854775808", "-9223372036854775808", "-9223372036854775809",
        "18446744073709551615", "18446744073709551616", "99999999999999999999999", "65535", "65536", "255", "256", "-128",
        "127", "128", "-129", "1e308", "1e309", "-1e309", "1e-324", "1e-323", "4.9e-324", "2.5e-324", "2.4e-324", "1e-400",
        "1.7976931348623157e308", "1.7976931348623159e308", "0.1", "0.30000000000000004", "123456789012345678901234567890",
        "0.000000000000000000000000000001", "1" + "0" * 400, "0." + "0" * 400 + "1", "1_000", "1,000", "1 000", "ff", "FF",
        "zz", "z", "Z", "7fffffff", "80000000", "-80000000", "0x", "0xg", "0x1p3", "0x.8p1", "1p3", "1d5", "1f", "1.5f",
        "١٢٣", "1\x00" "2", "\t5", "\n5", "5\n", "--5", "+-5", "-+5", "1e5e5", "1.e5", "-1.e-5", "00.5", "0e0", "0e999999999",
        "1e999999999999999999999", "9" * 20 + "e-20", "8.5e-5", "0.5e", "5e5.5",
    ]
    cases = []
    for sx in strs:
        for base in (10, 16, 8, 2, 36, 7):
            cases.append("%d %s" % (base, hx(sx.encode("utf-8", "surrogatepass"))))
    alphabet = b"0123456789+-.eExXabcdefABCDEFinfatyINFATY \t_pP"
    for _ in range(max(n, 0)):
        k = rnd.randint(0, 24)
        b = bytes(rnd.choice(alphabet) for _ in range(k))
        cases.append("%d %s" % (rnd.choice((10, 10, 10, 16, 8, 2, 36, 5, 11, 35)), hx(b)))
    for _ in range(300):
        # structured floats
        mant = "".join(rnd.choice("0123456789") for _ in range(rnd.randint(1, 30)))
        if rnd.random() < 0.7:
            p = rnd.randint(0, len(mant))
            mant = mant[:p] + "." + mant[p:]
        if rnd.random() < 0.5:
            mant += rnd.choice("eE") + rnd.choice(["", "+", "-"]) + str(rnd.randint(0, 400))
        if rnd.random() < 0.3:
            mant = rnd.choice(["-", "+"]) + mant
        if rnd.random() < 0.2:
            mant += rnd.choice(["x", "abc", " ", "\n", "e", "."])
        cases.append("10 " + hx(mant.encode()))
    for _ in range(200):
        v = rnd.choice([2 ** 31, 2 ** 32, 2 ** 63, 2 ** 64, 2 ** 15, 2 ** 16, 2 ** 7, 2 ** 8]) + rnd.randint(-2, 2)
        cases.append("%d %s" % (rnd.choice((10, 16, 8, 2, 36)), hx(rnd.choice(["%d", "-%d"]).replace("%d", str(v)).encode())))
    return cases


def gen_range(rnd, n):
    strs = ["", "1", "1-4", "1-4,6,9,14-51", "5-8", "8-5", "1,1,1", "1-1", "0", "-1", "1-", "-", ",", "1,", ",1", "a", "1-a",
            "1,2,3,4,5", "3,1,2", "1-3,2-4", "10-5,1", "1- 4", "1 -4", " 1-4", "1-4 ", "1-2-3", "99999999999", "1-99999999999",
            "2147483646", "-5-5", "1--5", "0-3", "1,2-", "1-5,,7", "1;2", "1-3,x", "0x10", "1-0x10"]
    cases = [hx(x.encode()) for x in strs]
    alphabet = b"0123456789,-- a"
    for _ in range(300):
        cases.append(hx(bytes(rnd.choice(alphabet) for _ in range(rnd.randint(0, 14)))))
    for _ in range(100):
        a = rnd.randint(0, 40)
        cases.append(hx(("%d-%d,%d" % (a, a + rnd.randint(-5, 30), rnd.randint(0, 50))).encode()))
    return cases


def gen_utf8(rnd, n):
    fixed = [b"", b"a", b"abc", "héllo".encode(), "日本語".encode(), "😀".encode(), b"\xc0\x80", b"\xc1\xbf", b"\xe0\x80\x80",
             b"\xe0\x9f\xbf", b"\xf0\x80\x80\x80", b"\xf0\x8f\xbf\xbf", b"\xed\xa0\x80", b"\xed\xbf\xbf", b"\xed\x9f\xbf",
             b"\xee\x80\x80", b"\xf4\x8f\xbf\xbf", b"\xf4\x90\x80\x80", b"\xf5\x80\x80\x80", b"\xf8\x88\x80\x80\x80",
             b"\xfc\x84\x80\x80\x80\x80", b"\xfe", b"\xff", b"\xc3", b"\xe2\x82", b"\xf0\x9f\x98", b"\x80", b"\xbf", b"\x80\x80",
             b"a\x00b", b"\x00", b"\x00abc", b"abc\x00\xff", b"\xef\xbb\xbf", b"\xef\xbf\xbe", b"\xef\xbf\xbf", b"\xc2\x80",
             b"\xc2\x7f", b"\xe0\xa0\x80", b"\xe0\xa0", b"\xe0\xa0\x7f", b"a\xc3(b", b"\xe2\x28\xa1", b"\xe2\x82\x28",
             b"\xf0\x90\x28\xbc", b"\xf0\x28\x8c\xbc", b"\xf0\x90\x80\x28", b"\xc3\xa9\xc3", b"\xed\xa0\x80\xed\xb0\x80",
             b"\xf0\x9f\x98\x80\xf0\x9f", b"\xf3\xa0\x80\x80", b"\xf4\x80\x80\x80"]
    cases = [hx(x) for x in fixed]
    pool = [b"a", b"Z", b"\x7f", b"\xc2\xa9", b"\xdf\xbf", b"\xe2\x82\xac", b"\xef\xbf\xbd", b"\xf0\x9f\x98\x80", b"\xf4\x8f\xbf\xbf",
            b"\xc0\x80", b"\xe0\x80\x80", b"\xf0\x80\x80\x80", b"\xed\xa0\x80", b"\xf4\x90\x80\x80", b"\xf8\x80\x80\x80\x80", b"\x80",
            b"\xbf", b"\xc3", b"\xe2\x82", b"\xf0\x9f\x98", b"\xff", b"\xfe", b"\x00"]
    for _ in range(max(n, 0)):
        k = rnd.randint(0, 8)
        if rnd.random() < 0.5:
            b = b"".join(rnd.choice(pool) for _ in range(k))
        else:
            b = bytes(rnd.getrandbits(8) for _ in range(rnd.randint(0, 12)))
        cases.append(hx(b))
    for _ in range(300):
        # every two- and three-byte lead with random tails
        lead = rnd.choice([0xC0, 0xC1, 0xC2, 0xDF, 0xE0, 0xE1, 0xEC, 0xED, 0xEE, 0xEF, 0xF0, 0xF1, 0xF3, 0xF4, 0xF5, 0xF7, 0xF8, 0xFB, 0xFC, 0xFD])
        tail = bytes(rnd.choice([0x80, 0x8F, 0x90, 0x9F, 0xA0, 0xBF, 0x7F, 0xC0, 0x00, 0x41]) for _ in range(rnd.randint(0, 4)))
        cases.append(hx(bytes([lead]) + tail))
    return cases


def gen_dh(rnd, n):
    prime = bytes.fromhex(
        "FFFFFFFFFFFFFFFFC90FDAA22168C234C4C6628B80DC1CD129024E088A67CC74020BBEA63B139B22514A08798E3404DDEF9519B3CD3A431B302B0A6DF25F14374FE1356D6D51C245E485B576625E7EC6F44C42E9A63A36210000000000090563")
    cases = []

    def r(k):
        return bytes(rnd.getrandbits(8) for _ in range(k))

    privs = [bytes(20), b"\x00" * 19 + b"\x01", b"\x00" * 19 + b"\x02", b"\xff" * 20, b"\x80" + b"\x00" * 19, r(20), r(20)]
    peers = [bytes(96), b"\x00" * 95 + b"\x01", b"\x00" * 95 + b"\x02", prime, prime[:-1] + bytes([prime[-1] - 1]),
             prime[:-1] + bytes([prime[-1] + 1]), b"\xff" * 96, b"\x80" + b"\x00" * 95, b"\x00" * 48 + b"\xff" * 48, r(96), r(96)]
    for p in privs:
        for q in peers:
            cases.append("%s %s" % (hx(p), hx(q)))
    for _ in range(max(n, 0)):
        pk = r(20)
        if rnd.random() < 0.1:
            pk = bytes(rnd.choice([0, 0, 0, 255, rnd.getrandbits(8)]) for _ in range(20))
        peer = r(96)
        if rnd.random() < 0.1:
            peer = bytes(rnd.choice([0, 0, 255, rnd.getrandbits(8)]) for _ in range(96))
        cases.append("%s %s" % (hx(pk), hx(peer)))
    return cases


def gen_observable(rnd, n):
    cases = ["e", "o e", "o o o e", "o o o r1 e", "o o o r0 r1 r2 e", "o o r0 o e o e", "o o o o o o e r2 r3 e o e", "e o e"]
    for _ in range(max(n, 0)):
        ops = []
        k = 0
        for _ in range(rnd.randint(1, 30)):
            t = rnd.random()
            if t < 0.35:
                ops.append("o")
                k += 1
            elif t < 0.65:
                ops.append("e")
            elif k:
                ops.append("r%d" % rnd.randint(0, k))
        cases.append(" ".join(ops))
    return cases


def gen_mime(rnd, n):
    exts = ["mkv", "mp4", "avi", "mp3", "flac", "ogg", "txt", "iso", "zip", "rar", "pdf", "epub", "jpg", "png", "gif", "srt", "nfo",
            "exe", "html", "json", "xyz", "bin", "", "MKV", "Mp4", "tar.gz", "7z", "webm", "wav", "doc", "csv"]
    cases = []
    for _ in range(max(n, 0)):
        files = []
        for i in range(rnd.randint(0, 12)):
            size = rnd.choice([0, 1, 100, 100, 100, 1000, 1000, 5000, rnd.getrandbits(rnd.randint(1, 40))])
            ext = rnd.choice(exts)
            name = "dir/f%d%s" % (i, ("." + ext) if ext else "")
            files.append("%d:%s" % (size, hx(name.encode())))
        cases.append(" ".join(files) if files else "0:" + hx(b"x.txt"))
    # explicit ties (equal byte totals across mime types, differing first-seen order)
    for order in ([("a.mkv", 10), ("b.mp3", 10)], [("b.mp3", 10), ("a.mkv", 10)], [("a.txt", 5), ("b.png", 5), ("c.mkv", 5)],
                  [("a.png", 5), ("b.txt", 5), ("c.mkv", 10)], [("a.mp3", 7), ("b.mkv", 7), ("c.mp3", 3), ("d.mkv", 3)]):
        cases.append(" ".join("%d:%s" % (s, hx(p.encode())) for p, s in order))
    return cases


def gen_transports(rnd, n):
    snippets = ['["utp","tcp"]', '["tcp","utp"]', '["tcp"]', '["utp"]', '[]', '"utp"', '"tcp"', '"UTP"', '" tcp "', '["TCP"," Utp"]',
                '["tcp","tcp"]', '["utp","utp","tcp"]', '[0,1]', '[1,0]', '[0]', '[1]', '[2]', '[-1]', '[0,0]', '0', '1', '2', '-1',
                '["x"]', '["tcp","x"]', '[true]', '[null]', '[1.5]', '{}', 'null', 'true', '["tcp",1]', '[1,"tcp"]', '[[ "tcp" ]]',
                '["tcp",["utp"]]', '"tcp,utp"', '"utp tcp"', '""', '[""]', '["\\u0074cp"]', '["tcp","utp",0]', '[0,1,0,1]']
    cases = [hx(s.encode()) for s in snippets]
    atoms = ['"tcp"', '"utp"', '"TCP"', '" utp"', '0', '1', '2', '"x"', 'true', 'null', '""', '1.5']
    for _ in range(max(n, 0)):
        cases.append(hx(("[" + ",".join(rnd.choice(atoms) for _ in range(rnd.randint(0, 5))) + "]").encode()))
    return cases


def gen_fpm(rnd, n):
    cases = []
    P = 16384
    for ps in (P, 2 * P, 4 * P):
        for sizes in ([1], [P], [P + 1], [ps], [ps - 1], [ps + 1], [0, 5], [5, 0], [0, 0, 7], [P, 0, P], [1, 1, 1], [ps, ps, ps],
                      [ps - 1, 2], [ps, 0, 0, 1], [3 * ps + 5, 0, 7, ps], [0, ps, 0], [1, ps - 1, 1], [5, 0, 0, 0]):
            cases.append(" ".join(map(str, [ps] + sizes)))
    for _ in range(max(n, 0)):
        ps = rnd.choice([P, 2 * P, 4 * P, 16 * P, 64 * P])
        k = rnd.randint(1, 12)
        sizes = [rnd.choice([0, 0, 1, ps - 1, ps, ps + 1, rnd.randint(1, 3 * ps)]) for _ in range(k)]
        cases.append(" ".join(map(str, [ps] + sizes)))
    return cases


def gen_dht(rnd, n):
    lines = ["127.0.0.1 80", "127.0.0.1 6881", "127.0.0.1\t81", "  127.0.0.1   82", "127.0.0.1 0", "127.0.0.1 65535", "127.0.0.1 65536",
             "127.0.0.1 65537", "127.0.0.1 99999", "127.0.0.1 100000", "127.0.0.1 4294967295", "127.0.0.1 4294967296",
             "127.0.0.1 99999999999999999999", "127.0.0.1 -1", "127.0.0.1 -80", "127.0.0.1 -65535", "127.0.0.1 -65536", "127.0.0.1 -65537",
             "127.0.0.1 +80", "127.0.0.1 +", "127.0.0.1 -", "127.0.0.1 80abc", "127.0.0.1 abc", "127.0.0.1 0x50", "127.0.0.1 080",
             "127.0.0.1 8.5", "127.0.0.1 1e3", "127.0.0.1 80 90", "127.0.0.1", "127.0.0.1 ", "10.1.2.3 9", "::1 6881", "[::1] 5", "::1 -5",
             "2001:db8::1 7", "localhost 9", "   ", "", "\t", "# comment 5", "#x", "1.2.3.4 5 trailing junk", "1.2.3.4 \t 6",
             "127.0.0.1 1 2 3", "127.0.0.1 0000000000000000000000000081", "127.0.0.1 -0", "127.0.0.1 +0", "127.0.0.1 65535 ",
             "127.0.0.1 -32768", "127.0.0.1 32768", "127.0.0.1 32767", "127.0.0.1 -32769", "127.0.0.1\r", "127.0.0.1 83\r"]
    cases = []
    for ln in lines:
        cases.append(hx((ln + "\n").encode()))
    # a few whole files: mixtures, missing final newline, CRLF, empty file
    cases.append(hx(b""))
    cases.append(hx(b"127.0.0.1 80"))
    cases.append(hx(b"\n\n127.0.0.1 80\n\n127.0.0.1 81\n"))
    cases.append(hx(b"127.0.0.1 80\r\n127.0.0.1 81\r\n"))
    cases.append(hx(bytes([0xff, 0xfe]) + b" 5\n127.0.0.1 7\n"))
    for _ in range(max(n, 0)):
        k = rnd.randint(1, 10)
        cases.append(hx(("\n".join(rnd.choice(lines) for _ in range(k)) + rnd.choice(["\n", ""])).encode()))
    return cases


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("--out", required=True)
    ap.add_argument("--count", type=int, default=3000)
    ap.add_argument("--seed", type=int, default=20261115)
    ap.add_argument("--clients-src", default="upstream/libtransmission/clients.cc")
    a = ap.parse_args()
    os.makedirs(a.out, exist_ok=True)
    rnd = random.Random(a.seed)
    c = a.count
    spec = {
        "pct": gen_pct(rnd, max(c * 2, 6500)),
        "ratio": gen_ratio(rnd, c),
        "values": gen_values(rnd, max(c, 4000)),
        "clients": gen_clients(rnd, c, a.clients_src),
        "addr": gen_addr(rnd, c // 4),
        "num": gen_num(rnd, c * 2),
        "range": gen_range(rnd, c // 4),
        "utf8": gen_utf8(rnd, c * 2),
        "dh": gen_dh(rnd, 60),
        "observable": gen_observable(rnd, c // 3),
        "mime": gen_mime(rnd, c // 3),
        "transports": gen_transports(rnd, 400),
        "fpm": gen_fpm(rnd, 600),
        "dht": gen_dht(rnd, 25),
    }
    for mode, cases in spec.items():
        seen, uniq = set(), []
        for x in cases:
            if x not in seen:
                seen.add(x)
                uniq.append(x)
        with open(os.path.join(a.out, mode + ".cases"), "w") as f:
            f.write("\n".join(uniq) + "\n")
        print("%-11s %6d cases" % (mode, len(uniq)))


if __name__ == "__main__":
    main()
