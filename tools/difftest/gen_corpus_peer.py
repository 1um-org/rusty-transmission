#!/usr/bin/env python3
"""Deterministic corpus generator for the Phase 4 U9b peer-wire differential test.

Usage: gen_corpus_peer.py [--out DIR] [--count N] [--seed S] [--session-count M]

Writes DIR/{compact,bitfield,clientid,mse,announce,scrape,msgs,handshake}/<NNNNN>_<label>.bin:
seeds generated from the BitTorrent specs (BEP 3, 5, 6, 9, 10, 11, 23, MSE) and the upstream
tests (handshake-test.cc recorded streams, clients-test.cc peer ids, torrent-magnet-test and
the zero-files torrent), plus N bounded deterministic mutants per mode (M for the two
session-backed modes). Same arguments => same bytes.
Input layouts are documented in the C++ driver (cpp/driver_peer.cc, cpp/driver_peer_session.inc).
"""
import argparse
import base64
import os
import random
import re
import struct
import sys

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import gen_corpus as g  # noqa: E402

MSE_P = int('FFFFFFFFFFFFFFFFC90FDAA22168C234C4C6628B80DC1CD129024E088A67CC74020BBEA63B139B22514A08798E3404DDEF9519B3CD3A431B302B0A6DF25F14374FE1356D6D51C245E485B576625E7EC6F44C42E9A63A36210000000000090563', 16)

# ---------------------------------------------------------------------------
# helpers


def b64(s):
    return base64.b64decode(s)


def zero_torrent(repo):
    src = open(os.path.join(repo, 'upstream/tests/libtransmission/test-fixtures.h')).read()
    i = src.index('static auto constexpr BencBase64 =')
    j = src.index(';', i)
    raw = b64(''.join(re.findall(r'"([^"]+)"', src[i:j])))
    v, _ = g.benc_decode(raw)
    return raw, g.benc_encode(v[b'info'])


def mutate(rnd, b, others, fn_struct=None):
    if fn_struct is not None and rnd.random() < 0.5:
        return fn_struct(rnd, b)
    return g.mut_bytes(rnd, b, others)


def addr4(rnd):
    pool = [b'\x00\x00\x00\x00', b'\x7f\x00\x00\x01', b'\x0a\x01\x02\x03', b'\xc0\xa8\x01\x01', b'\xac\x10\x00\x01', b'\xa9\xfe\x01\x01',
            b'\xe0\x00\x00\x01', b'\xff\xff\xff\xff', b'\x64\x40\x00\x01', b'\xc0\x00\x02\x01', b'\xc6\x33\x64\x01', b'\xcb\x00\x71\x01',
            b'\xc0\x58\x63\x01', b'\xc6\x12\x00\x01', b'\xf0\x00\x00\x01', b'\x08\x08\x08\x08', b'\x01\x01\x01\x01', b'\xc0\x00\x00\x01',
            b'\xc0\x00\x00\x00', b'\xe9\x00\x00\x01', b'\xac\x1f\xff\xff', b'\xac\x20\x00\x00', b'\xc6\x13\x00\x00', b'\x00\x01\x02\x03']
    return rnd.choice(pool) if rnd.random() < 0.7 else bytes(rnd.randrange(256) for _ in range(4))


def addr6(rnd):
    pool = [b'\x00' * 16, b'\x00' * 15 + b'\x01', b'\xfe\x80' + b'\x00' * 13 + b'\x01', b'\xff\x02' + b'\x00' * 13 + b'\x01',
            b'\x00' * 10 + b'\xff\xff\x01\x02\x03\x04', b'\x00' * 10 + b'\xff\xff\x7f\x00\x00\x01', b'\x20\x01\x00\x00' + b'\x00' * 12,
            b'\x20\x02\x01\x02\x03\x04' + b'\x00' * 10, b'\x20\x01\x0d\xb8' + b'\x00' * 12, b'\xfc\x00' + b'\x00' * 14,
            b'\x26\x06\x47\x00' + b'\x00' * 11 + b'\x11', b'\x00' * 12 + b'\x01\x02\x03\x04', b'\xfe\xc0' + b'\x00' * 14]
    return rnd.choice(pool) if rnd.random() < 0.7 else bytes(rnd.randrange(256) for _ in range(16))


def port(rnd):
    return struct.pack('>H', rnd.choice([0, 1, 80, 6881, 51413, 65535, 1024, rnd.randrange(65536)]))


# ---------------------------------------------------------------------------
# compact: [flags:1][len:2][compact][added_f]


def seeds_compact(rnd):
    out = []
    for fam in (4, 6):
        for n in (0, 1, 2, 3, 5, 10, 50, 51, 120):
            body = b''.join((addr4(rnd) if fam == 4 else addr6(rnd)) + port(rnd) for _ in range(n))
            for with_f, flen in ((0, 0), (1, n), (1, max(0, n - 1)), (1, n + 1)):
                f = bytes(rnd.choice([0, 1, 2, 4, 8, 16, 0x1f, 0xff]) for _ in range(flen))
                flags = (1 if fam == 6 else 0) | (2 if with_f else 0)
                out.append(('f%d_n%d_w%d_%d' % (fam, n, with_f, flen), bytes([flags]) + struct.pack('>H', len(body)) + body + f))
    # odd lengths
    for fam in (4, 6):
        for extra in range(1, 7):
            body = (addr4(rnd) if fam == 4 else addr6(rnd)) + port(rnd) + bytes(extra)
            out.append(('odd%d_%d' % (fam, extra), bytes([1 if fam == 6 else 0]) + struct.pack('>H', len(body)) + body))
    # every interesting v4 address and every v6 pool entry alone
    for a in [addr4(random.Random(i)) for i in range(60)]:
        out.append(('a4', bytes([0]) + struct.pack('>H', 6) + a + b'\x1a\xe1'))
    for a in [addr6(random.Random(i)) for i in range(60)]:
        out.append(('a6', bytes([1]) + struct.pack('>H', 18) + a + b'\x1a\xe1'))
    return out


def mut_compact(rnd, b, others):
    b = bytearray(b)
    if len(b) >= 3 and rnd.random() < 0.2:  # edit the length field
        b[1:3] = struct.pack('>H', rnd.choice([0, 1, 5, 6, 17, 18, 24, len(b), len(b) + 5, 65535, rnd.randrange(65536)]))
        return bytes(b)
    if b and rnd.random() < 0.1:
        b[0] = rnd.randrange(256)
        return bytes(b)
    return g.mut_bytes(rnd, bytes(b), others)


# ---------------------------------------------------------------------------
# bitfield: [bit_count:2][ops...]


def seeds_bitfield(rnd):
    out = []
    for n in (0, 1, 2, 7, 8, 9, 15, 16, 17, 31, 32, 33, 63, 64, 65, 100, 255, 256, 257, 1000, 4096, 65535):
        for k in range(6):
            ops = bytearray()
            for _ in range(rnd.randint(1, 30)):
                op = rnd.randrange(11)
                ops.append(op)
                if op in (0, 1):
                    ops += struct.pack('>H', rnd.randrange(n + 16) if rnd.random() < 0.8 else rnd.randrange(65536))
                elif op in (2, 3):
                    ops += struct.pack('>HH', rnd.randrange(n + 9), rnd.randrange(n + 9))
                elif op in (6, 7):
                    ln = rnd.randrange(40)
                    ops.append(ln)
                    ops += bytes(rnd.choice([0, 0xff, rnd.randrange(256)]) for _ in range(min(ln, 40)))
                elif op >= 8:
                    sub = rnd.randrange(4)
                    ops.append(sub)
                    if sub >= 2:
                        ln = rnd.randrange(40)
                        ops.append(ln)
                        ops += bytes(rnd.randrange(256) for _ in range(ln))
            out.append(('n%d_%d' % (n, k), struct.pack('>H', n) + bytes(ops)))
    return out


# ---------------------------------------------------------------------------
# clientid


def seeds_clientid(rnd, repo):
    out = []
    src = open(os.path.join(repo, 'upstream/libtransmission/clients.cc'), encoding='utf-8', errors='replace').read()
    prefixes = re.findall(r'^\s*\{ "([^"]{2,12})",', src, re.M)
    alphabet = b'0123456789abcdefABCDEFxXzZ-@_Qq\x00\xff'
    for p in dict.fromkeys(prefixes):
        pb = p.encode()
        for k in range(5):
            tail = bytes(rnd.choice(alphabet) for _ in range(20 - len(pb)))
            out.append(('p_' + p, (pb + tail)[:20]))
    lits = g.extract_literals(os.path.join(repo, 'upstream/tests/libtransmission/clients-test.cc'))
    for x in lits:
        if 3 <= len(x) <= 20 and not x.startswith(b'LVJ'):
            out.append(('t', (x + bytes(rnd.randrange(256) for _ in range(20)))[:20]))
    for i in range(80):
        out.append(('rand', bytes(rnd.randrange(256) for _ in range(20))))
    return out


# ---------------------------------------------------------------------------
# mse: [priv:20][peer pub:96][info_hash:20][data]


def seeds_mse(rnd):
    out = []
    pubs = [0, 1, 2, MSE_P - 1, MSE_P, MSE_P + 1, 2 ** 768 - 1, MSE_P // 2, 3, 4]
    for i in range(60):
        priv = bytes(rnd.randrange(256) for _ in range(20))
        pub = rnd.choice(pubs) if i < 20 else rnd.getrandbits(768)
        ih = bytes(rnd.randrange(256) for _ in range(20))
        data = bytes(rnd.randrange(256) for _ in range(rnd.choice([0, 1, 16, 100, 1000])))
        out.append(('s%d' % i, priv + pub.to_bytes(96, 'big') + ih + data))
    for priv in (b'\x00' * 20, b'\xff' * 20, b'\x00' * 19 + b'\x01'):
        out.append(('priv', priv + (5).to_bytes(96, 'big') + b'\x01' * 20 + b'hello world'))
    return out


# ---------------------------------------------------------------------------
# announce responses (HTTP tracker, benc)


def seeds_announce(rnd):
    out = []
    for fam in range(60):
        d = {}
        n4 = rnd.choice([0, 1, 2, 3, 10, 50])
        if rnd.random() < 0.8:
            d[b'peers'] = b''.join(addr4(rnd) + port(rnd) for _ in range(n4)) + (bytes(rnd.randrange(1, 6)) if rnd.random() < 0.2 else b'')
        if rnd.random() < 0.5:
            d[b'peers6'] = b''.join(addr6(rnd) + port(rnd) for _ in range(rnd.choice([0, 1, 2, 5]))) + (bytes(3) if rnd.random() < 0.2 else b'')
        if rnd.random() < 0.3:  # non-compact peers list
            d[b'peers'] = [{b'ip': rnd.choice([b'1.2.3.4', b'::1', b'bad', b'']), b'port': rnd.choice([80, 0, 70000, -1]), b'peer id': b'x' * 20}
                           for _ in range(rnd.randint(0, 4))]
        for k in (b'interval', b'min interval', b'complete', b'incomplete', b'downloaded'):
            if rnd.random() < 0.6:
                d[k] = rnd.choice([0, 1, 60, 1800, -1, 2 ** 31, 2 ** 63 - 1, -2 ** 63])
        if rnd.random() < 0.2:
            d[b'failure reason'] = rnd.choice([b'nope', b'', b'\xff'])
        if rnd.random() < 0.2:
            d[b'warning message'] = b'careful'
        if rnd.random() < 0.2:
            d[b'tracker id'] = b'tid'
        if rnd.random() < 0.3:
            d[b'external ip'] = rnd.choice([addr4(rnd), addr6(rnd), b'abc', b''])
        out.append(('a%d' % fam, g.benc_encode(d)))
    out += [('empty', b''), ('notdict', b'i1e'), ('html', b'<html>404</html>'), ('flat', b'd8:intervali60ee')]
    return out


# ---------------------------------------------------------------------------
# scrape responses (HTTP tracker, benc); the drivers preload rows for sha1('a'), sha1('b'), sha1('c')


def seeds_scrape(rnd):
    import hashlib
    hs = [hashlib.sha1(x).digest() for x in (b'a', b'b', b'c')] + [b'\x00' * 20, b'x' * 20, b'short']
    out = []
    for i in range(60):
        files = {}
        for h in rnd.sample(hs, rnd.randint(0, len(hs))):
            row = {}
            for k in (b'complete', b'downloaded', b'incomplete', b'downloaders'):
                if rnd.random() < 0.7:
                    row[k] = rnd.choice([0, 1, 100, -1, 2 ** 31, 2 ** 63 - 1, -2 ** 63])
            if rnd.random() < 0.1:
                row[b'name'] = b'x'
            files[h] = row
        d = {b'files': files}
        if rnd.random() < 0.4:
            d[b'flags'] = {b'min_request_interval': rnd.choice([0, 60, 1800, -1, 2 ** 40])}
        if rnd.random() < 0.15:
            d[b'failure reason'] = rnd.choice([b'nope', b'', b'\xff'])
        out.append(('sc%d' % i, g.benc_encode(d)))
    out += [('empty', b''), ('files_list', b'd5:filesle e'.replace(b' ', b'')), ('nested', b'd5:filesd20:' + b'a' * 20 + b'd8:completed1:xi1eeeee')]
    return out


# ---------------------------------------------------------------------------
# peer-wire messages


def msg(mid, payload=b''):
    return struct.pack('>IB', len(payload) + 1, mid) + payload


def ltep(ext_id, payload):
    return msg(20, bytes([ext_id]) + payload)


def ltep_hs(d):
    return ltep(0, g.benc_encode(d))


def mseq(rnd, info, n_pieces=33):
    """Return (flags, list of messages (id, payload) as raw frames) forming one plausible session."""
    mag = rnd.random() < 0.35
    flags = (1 if mag else 0) | (2 if rnd.random() < 0.5 else 0) | (4 if rnd.random() < 0.8 else 0) | (8 if rnd.random() < 0.2 else 0) | (16 if rnd.random() < 0.4 else 0)
    frames = []
    fext = flags & 2
    nb = (n_pieces + 7) // 8
    ext_m = {b'ut_pex': rnd.choice([1, 1, 1, 7, 0, 255]), b'ut_metadata': rnd.choice([2, 2, 2, 9, 0, 255]), b'ut_holepunch': rnd.choice([4, 0])}
    hs = {b'm': ext_m, b'p': rnd.choice([6881, 51413, 0, 65535]), b'v': rnd.choice([b'uTorrent 3.5', b'qBittorrent/4.6', b'', b'\xff\xfe']),
          b'reqq': rnd.choice([250, 1, 0, 2 ** 31])}
    if rnd.random() < 0.7:
        hs[b'metadata_size'] = rnd.choice([len(info), len(info), 0, 1, 16384, 16385, 2 ** 31, 10 * 1024 * 1024 + 1, -1])
    if rnd.random() < 0.5:
        hs[b'yourip'] = rnd.choice([addr4(rnd), addr6(rnd), b'abc'])
    if rnd.random() < 0.4:
        hs[b'ipv4'] = rnd.choice([addr4(rnd), b'abc'])
    if rnd.random() < 0.3:
        hs[b'ipv6'] = rnd.choice([addr6(rnd), b'abcd'])
    if rnd.random() < 0.4:
        hs[b'upload_only'] = rnd.choice([0, 1, 2])
    if rnd.random() < 0.4:
        hs[b'e'] = rnd.choice([0, 1])
    if rnd.random() < 0.3:
        hs[b'ut_holepunch_dummy'] = 1
    if flags & 4 or rnd.random() < 0.2:
        frames.append(ltep_hs(hs))
    pex_id = ext_m[b'ut_pex'] if ext_m[b'ut_pex'] else 1
    md_id = 3
    for _ in range(rnd.randint(0, 8)):
        k = rnd.randrange(14)
        if k == 0:
            frames.append(msg(rnd.choice([0, 1, 2, 3])))
        elif k == 1:
            frames.append(msg(4, struct.pack('>I', rnd.choice([0, 1, n_pieces - 1, n_pieces, n_pieces + 1, 2 ** 32 - 1]))))
        elif k == 2:
            bits = bytes(rnd.choice([0, 0xff, rnd.randrange(256)]) for _ in range(rnd.choice([nb, nb, nb + 1, max(0, nb - 1), 0, 20])))
            frames.append(msg(5, bits))
        elif k == 3:
            frames.append(msg(rnd.choice([6, 8, 0x10]), struct.pack('>III', rnd.choice([0, 1, n_pieces - 1, n_pieces, 2 ** 32 - 1]), rnd.choice([0, 16384, 32768 - 16384, 1, 2 ** 31]), rnd.choice([0, 16384, 16385, 32768, 2 ** 31]))))
        elif k == 4:
            frames.append(msg(7, struct.pack('>II', rnd.choice([0, 1]), rnd.choice([0, 16384])) + bytes(rnd.choice([0, 1, 100, 16384, 16385]))))
        elif k == 5:
            frames.append(msg(9, port(rnd) if rnd.random() < 0.8 else b'\x00'))
        elif k == 6:
            frames.append(msg(rnd.choice([0x0d, 0x11]), struct.pack('>I', rnd.choice([0, 1, 32, 33, 2 ** 32 - 1]))))
        elif k == 7:
            frames.append(msg(rnd.choice([0x0e, 0x0f])))
        elif k in (8, 9):  # ut_pex
            d = {}
            if rnd.random() < 0.9:
                n = rnd.choice([0, 1, 2, 5, 60])
                d[b'added'] = b''.join(addr4(rnd) + port(rnd) for _ in range(n)) + (b'\x01' if rnd.random() < 0.1 else b'')
                if rnd.random() < 0.7:
                    d[b'added.f'] = bytes(rnd.choice([0, 1, 2, 4, 8, 16, 0x1f]) for _ in range(rnd.choice([n, n, n + 1, 0])))
            if rnd.random() < 0.5:
                n = rnd.choice([0, 1, 2, 5])
                d[b'added6'] = b''.join(addr6(rnd) + port(rnd) for _ in range(n))
                if rnd.random() < 0.7:
                    d[b'added6.f'] = bytes(rnd.choice([0, 1, 2, 4, 8, 16]) for _ in range(n))
            if rnd.random() < 0.3:
                d[b'dropped'] = addr4(rnd) + port(rnd)
            frames.append(ltep(pex_id, g.benc_encode(d)))
        elif k in (10, 11):  # ut_metadata
            t = rnd.choice([0, 0, 1, 1, 2, 3, -1])
            piece = rnd.choice([0, 0, 1, 2, 100, -1, 2 ** 40])
            d = {b'msg_type': t, b'piece': piece}
            tail = b''
            if t == 1:
                d[b'total_size'] = rnd.choice([len(info), len(info), len(info) + 1, 0, 16384, 2 ** 62])
                tail = info if rnd.random() < 0.7 else info[:rnd.randrange(len(info))] + bytes(rnd.randrange(5))
            frames.append(ltep(md_id, g.benc_encode(d) + tail))
        elif k == 12:
            frames.append(msg(rnd.choice([10, 11, 12, 18, 19, 21, 100, 255]), bytes(rnd.randrange(256) for _ in range(rnd.randrange(8)))))
        else:
            frames.append(b'\x00\x00\x00\x00')  # keepalive
    return flags, frames


def seeds_msgs(rnd, info, n):
    out = []
    for i in range(n):
        flags, frames = mseq(rnd, info)
        out.append(('s%d_f%d' % (i, flags), bytes([flags]) + b''.join(frames), flags, frames))
    return out


def special_msgs(rnd, info):
    """Explicit BEP 9 / BEP 10 / BEP 11 / BEP 6 sessions that the random generator rarely produces."""
    out = []
    hs = ltep_hs({b'm': {b'ut_pex': 1, b'ut_metadata': 2}, b'metadata_size': len(info), b'p': 6881, b'v': b'Test 1.0'})
    data = ltep(3, g.benc_encode({b'msg_type': 1, b'piece': 0, b'total_size': len(info)}) + info)
    bad = bytearray(info)
    bad[len(bad) // 2] ^= 1
    variants = {
        'meta_ok': data,
        'meta_badhash': ltep(3, g.benc_encode({b'msg_type': 1, b'piece': 0, b'total_size': len(info)}) + bytes(bad)),
        'meta_short': ltep(3, g.benc_encode({b'msg_type': 1, b'piece': 0, b'total_size': len(info)}) + info[:-1]),
        'meta_toolong': ltep(3, g.benc_encode({b'msg_type': 1, b'piece': 0, b'total_size': len(info)}) + info + b'x'),
        'meta_total_small': ltep(3, g.benc_encode({b'msg_type': 1, b'piece': 0, b'total_size': len(info) - 5}) + info),
        'meta_reject': ltep(3, g.benc_encode({b'msg_type': 2, b'piece': 0})),
        'meta_piece1': ltep(3, g.benc_encode({b'msg_type': 1, b'piece': 1, b'total_size': len(info)}) + info),
        'meta_twice': data + data,
    }
    for name, frame in variants.items():
        for flags in (1 | 4, 1 | 4 | 2, 1 | 4 | 16, 4, 0):
            out.append(('%s_f%d' % (name, flags), bytes([flags]) + hs + frame))
    # requests for metadata from a peer, with and without metainfo
    for piece in (0, 1, -1, 2 ** 31):
        req = ltep(3, g.benc_encode({b'msg_type': 0, b'piece': piece}))
        for flags in (4, 4 | 1, 4 | 16, 4 | 2 | 16):
            out.append(('metareq%d_f%d' % (piece, flags), bytes([flags]) + hs + req))
    # fast extension sets
    allowed = msg(0x11, struct.pack('>I', 3)) + msg(0x0d, struct.pack('>I', 4)) + msg(0x0e) + msg(0x0f) + msg(0x10, struct.pack('>III', 0, 0, 16384))
    for flags in (2, 2 | 16, 0, 2 | 1):
        out.append(('fext_f%d' % flags, bytes([flags]) + allowed))
    return out


def split_frames(wire):
    """Split a framed stream; returns list of frames and any trailing bytes."""
    frames = []
    i = 0
    while i + 4 <= len(wire):
        ln = struct.unpack('>I', wire[i:i + 4])[0]
        if ln > len(wire) - i - 4:
            break
        frames.append(wire[i:i + 4 + ln])
        i += 4 + ln
    return frames, wire[i:]


def mut_msgs(rnd, data, others):
    flags = data[0]
    frames, tail = split_frames(data[1:])
    r = rnd.random()
    if r < 0.12:
        flags = rnd.randrange(32)
    elif r < 0.45 and frames:  # structure-aware on one frame
        i = rnd.randrange(len(frames))
        f = frames[i]
        mid = f[4] if len(f) > 4 else 0
        payload = f[5:]
        op = rnd.randrange(6)
        if mid == 20 and len(payload) >= 1 and op < 4:
            try:
                v, rest = g.benc_decode(payload[1:])
                for _ in range(rnd.choice((1, 1, 2))):
                    v = g.mut_tree(rnd, v)
                payload = payload[:1] + g.benc_encode(v, rnd) + (rest if rnd.random() < 0.5 else b'')
            except (ValueError, IndexError, TypeError):
                payload = g.mut_bytes(rnd, payload, [])
        elif op == 4:
            mid = rnd.choice([rnd.randrange(256), 0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 13, 14, 15, 16, 17, 20])
        else:
            payload = g.mut_bytes(rnd, payload, [])
        frames[i] = struct.pack('>IB', len(payload) + 1, mid) + payload
    elif r < 0.55 and frames:  # break one length prefix
        i = rnd.randrange(len(frames))
        f = bytearray(frames[i])
        ln = struct.unpack('>I', bytes(f[:4]))[0]
        f[:4] = struct.pack('>I', rnd.choice([0, 1, ln + 1, max(0, ln - 1), ln + 5, 2 ** 32 - 1, 2 ** 31, 16384 + 9, 16384 + 10, rnd.randrange(2 ** 32)]) & 0xffffffff)
        frames[i] = bytes(f)
    elif r < 0.65 and frames:  # drop/dup/swap
        i = rnd.randrange(len(frames))
        op = rnd.randrange(3)
        if op == 0:
            del frames[i]
        elif op == 1:
            frames.insert(i, frames[i])
        else:
            j = rnd.randrange(len(frames))
            frames[i], frames[j] = frames[j], frames[i]
    elif r < 0.72 and others:  # splice frames from another seed
        o_frames, _ = split_frames(rnd.choice(others)[1:])
        if o_frames:
            frames.insert(rnd.randrange(len(frames) + 1), rnd.choice(o_frames))
    else:
        b = g.mut_bytes(rnd, b''.join(frames) + tail, [])
        return bytes([flags]) + b[:60000]
    return bytes([flags]) + (b''.join(frames) + tail)[:60000]


# ---------------------------------------------------------------------------
# handshake: [flags][stream]

HS_NAME = b'\x13BitTorrent protocol'
ABCDE = None


def sha1(b):
    import hashlib
    return hashlib.sha1(b).digest()


ENC_YA = b64('svkySIFcCsrDTeHjPt516UFbsoR+5vfbe5/m6stE7u5JLZ10kJ19NmP64E10qInn78sCrJgjw1yEHHwrzOcKiRlYvcMotzJMe+SjrFUnaw3KBfn2bcKBhxb/sfM9J7nJ')
ENC_REST = b64('ICAgICAgICAgIKdr4jIBZ4xFfO4xNiRV7Gl2azTSuTFuu06NU1WyRPif018JYeVGwrTPstEPu3V5lmzjtMGVLaL5EErlpJ93Xrz+ea6EIQEUZA+D4jKaV/to9NVi04/1W1A2PHgg+I9puac/i9BsFPcjdQeoVtU73lNCbTDQgTieyjDWmwo=')
UBUNTU = bytes.fromhex('2c6b6858d61da9543d4231a71db4b1c9264b0685')
OUR_ID = b'-TR4140-u9bu9bu9bu9b'


def outgoing_enc_vector(repo):
    """The two peer->client chunks (Yb, then the rest) recorded in handshake-test.cc outgoingEncrypted."""
    src = open(os.path.join(repo, 'upstream/tests/libtransmission/handshake-test.cc')).read()
    src = src[src.index('TEST_F(HandshakeTest, outgoingEncrypted)'):]
    chunks = []
    for m in re.finditer(r'sendB64ToClient\(\s*sock,\s*((?:"[^"]*"\s*)+)sv\)', src):
        chunks.append(b64(''.join(re.findall(r'"([^"]*)"', m.group(1)))))
    return b''.join(chunks)


def seeds_handshake(rnd, repo):
    out = []
    enc_out = outgoing_enc_vector(repo)
    for flags in (32 | 1, 32 | 0, 32 | 2, 32 | 1 | 4, 32 | 1 | 16, 32 | 1 | 128, 32 | 2 | 128, 32 | 128, 32 | 1 | 4 | 128, 32 | 1 | 16 | 128):
        out.append(('outenc_f%d' % flags, bytes([flags]) + enc_out))
    for i in range(30):
        reserved = bytearray(8)
        if rnd.random() < 0.6:
            reserved[5] |= 0x10
        if rnd.random() < 0.5:
            reserved[7] |= 0x04
        if rnd.random() < 0.4:
            reserved[7] |= 0x01
        which = rnd.random() < 0.3
        ih = rnd.choice([sha1(b'abcde') if which else UBUNTU, UBUNTU, sha1(b'other'), sha1(b'abcde'), b'\x00' * 20])
        pid = rnd.choice([b'-UW110Q-' + bytes(rnd.randrange(256) for _ in range(12)), OUR_ID, bytes(20)])
        flags = 32 | (64 if which else 0) | rnd.choice([0, 0, 1, 2, 4, 8, 16])
        name = rnd.choice([HS_NAME, HS_NAME, HS_NAME, b'\x13BitTorrent protocoL', b'\x12BitTorrent protoco'])
        out.append(('outplain%d_f%d' % (i, flags), bytes([flags]) + name + bytes(reserved) + ih + pid + rnd.choice([b'', msg(2)])))
    abcde = sha1(b'abcde')
    for i in range(40):
        reserved = bytearray(8)
        if rnd.random() < 0.6:
            reserved[5] |= 0x10
        if rnd.random() < 0.5:
            reserved[7] |= 0x04
        if rnd.random() < 0.4:
            reserved[7] |= 0x01
        if rnd.random() < 0.2:
            reserved[rnd.randrange(8)] |= rnd.randrange(256)
        ih = rnd.choice([abcde, UBUNTU, sha1(b'other'), b'\x00' * 20])
        pid = rnd.choice([b'-UW110Q-' + bytes(rnd.randrange(256) for _ in range(12)), OUR_ID, b'\x00' * 20, bytes(rnd.randrange(256) for _ in range(20))])
        flags = rnd.choice([0, 0, 0, 1, 2, 4, 8, 16, 5, 9])
        tail = rnd.choice([b'', b'', msg(2), msg(20, b'\x00d1:pi1ee') + msg(0x0e)])
        out.append(('plain%d_f%d' % (i, flags), bytes([flags]) + HS_NAME + bytes(reserved) + ih + pid + tail))
    for flags in (0, 1, 2, 3, 8, 9, 10, 128, 129, 130, 131, 136, 137, 138, 129 | 4, 129 | 16):
        out.append(('enc_f%d' % flags, bytes([flags]) + ENC_YA + ENC_REST))
    out.append(('enc_ya_only', bytes([0]) + ENC_YA))
    out.append(('enc_ya_only_req', bytes([2]) + ENC_YA))
    out.append(('empty', bytes([0])))
    return out


def mut_handshake(rnd, data, others):
    if rnd.random() < 0.08:
        return bytes([rnd.randrange(256) & ~0x00]) + data[1:]
    b = g.mut_bytes(rnd, data[1:], [s[1:] for s in others])
    return (data[:1] + b)[:3000]



# ---------------------------------------------------------------------------


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument('--out', default='target/difftest-peer/corpus')
    ap.add_argument('--count', type=int, default=3000, help='mutants per pure mode')
    ap.add_argument('--session-count', type=int, default=1500, help='mutants per session-backed mode (msgs, handshake)')
    ap.add_argument('--seed', type=int, default=20261115)
    ap.add_argument('--repo', default=os.path.join(os.path.dirname(os.path.abspath(__file__)), '..', '..'))
    a = ap.parse_args()
    repo = os.path.abspath(a.repo)
    rnd = random.Random(a.seed)
    raw_torrent, info = zero_torrent(repo)

    def build(mode, seeds, count, fn):
        blobs = [s[1] for s in seeds]
        entries = list(seeds) + g.mutants(rnd, seeds, count, fn, 'm')
        n = g.write_corpus(a.out, mode, entries)
        print('%s: %d seeds, %d unique inputs' % (mode, len(seeds), n))

    build('compact', seeds_compact(rnd), a.count, mut_compact)
    build('bitfield', seeds_bitfield(rnd), a.count, g.mut_bytes)
    build('clientid', seeds_clientid(rnd, repo), a.count, lambda r, b, o: (g.mut_bytes(r, b, o) + bytes(20))[:20] if r.random() < 0.7 else g.mut_bytes(r, b, o)[:25])
    build('mse', seeds_mse(rnd), a.count, g.mut_bytes)
    build('announce', seeds_announce(rnd), a.count, lambda r, b, o: g.mut_struct(r, b) if r.random() < 0.5 else g.mut_bytes(r, b, o))
    build('scrape', seeds_scrape(rnd), a.count, lambda r, b, o: g.mut_struct(r, b) if r.random() < 0.5 else g.mut_bytes(r, b, o))
    ms = seeds_msgs(rnd, info, 400)
    build('msgs', [(l, d) for l, d, _, _ in ms] + special_msgs(rnd, info), a.session_count, mut_msgs)
    build('handshake', seeds_handshake(rnd, repo), a.session_count, mut_handshake)


if __name__ == '__main__':
    main()
