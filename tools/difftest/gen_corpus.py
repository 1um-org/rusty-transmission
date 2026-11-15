#!/usr/bin/env python3
"""Deterministic corpus generator for the Phase 4 U1 parser differential test.

Usage: gen_corpus.py [--out DIR] [--count N] [--seed S] [--repo DIR]

Writes DIR/{benc,json,metainfo,magnet}/<NNNNN>_<label>.bin: seeds (upstream test assets,
literals extracted from the upstream benc/json/variant tests), hand-written edge cases,
and N mutants per mode (byte-level and structure-aware). Same arguments => same bytes.
"""
import argparse
import os
import random
import re
import struct
import sys

# ---------------------------------------------------------------------------
# benc codec (tolerant decoder, plain encoder) used for structure-aware mutation


def benc_decode(b, depth=0):
    """Decode one value at the start of b. Returns (value, rest). Raises ValueError."""
    if depth > 200 or not b:
        raise ValueError
    c = b[0:1]
    if c == b'i':
        e = b.index(b'e')
        return int(b[1:e]), b[e + 1:]
    if c == b'l':
        b = b[1:]
        out = []
        while b[0:1] != b'e':
            v, b = benc_decode(b, depth + 1)
            out.append(v)
        return out, b[1:]
    if c == b'd':
        b = b[1:]
        out = {}
        while b[0:1] != b'e':
            k, b = benc_decode(b, depth + 1)
            if not isinstance(k, bytes):
                raise ValueError
            v, b = benc_decode(b, depth + 1)
            out[k] = v
        return out, b[1:]
    if c.isdigit():
        n = b.index(b':')
        ln = int(b[:n])
        if n + 1 + ln > len(b):
            raise ValueError
        return b[n + 1:n + 1 + ln], b[n + 1 + ln:]
    raise ValueError


def benc_encode(v, rnd=None):
    if isinstance(v, bool):
        v = int(v)
    if isinstance(v, int):
        return b'i%de' % v
    if isinstance(v, bytes):
        return b'%d:' % len(v) + v
    if isinstance(v, str):
        return benc_encode(v.encode())
    if isinstance(v, list):
        return b'l' + b''.join(benc_encode(x, rnd) for x in v) + b'e'
    if isinstance(v, dict):
        items = list(v.items())
        if rnd is None or rnd.random() < 0.8:
            items.sort(key=lambda kv: kv[0])
        else:
            rnd.shuffle(items)
        return b'd' + b''.join(benc_encode(k) + benc_encode(x, rnd) for k, x in items) + b'e'
    raise TypeError(type(v))


# ---------------------------------------------------------------------------
# literal extraction from upstream C++ tests

ESC = {'n': 10, 't': 9, 'r': 13, '0': 0, 'a': 7, 'b': 8, 'f': 12, 'v': 11, '\\': 92, '"': 34, "'": 39, '?': 63}


def unescape_c(s):
    out = bytearray()
    i = 0
    while i < len(s):
        c = s[i]
        if c != '\\':
            out += c.encode()
            i += 1
            continue
        i += 1
        c = s[i]
        if c == 'x':
            j = i + 1
            while j < len(s) and j < i + 3 and s[j] in '0123456789abcdefABCDEF':
                j += 1
            out.append(int(s[i + 1:j], 16) & 255)
            i = j
        elif c in '01234567':
            j = i
            while j < len(s) and j < i + 3 and s[j] in '01234567':
                j += 1
            out.append(int(s[i:j], 8) & 255)
            i = j
        elif c == 'u':
            out += chr(int(s[i + 1:i + 5], 16)).encode('utf-8', 'surrogatepass')
            i += 5
        elif c in ESC:
            out.append(ESC[c])
            i += 1
        else:
            out += c.encode()
            i += 1
    return bytes(out)


STR_RE = re.compile(r'R"([a-z]*)\((.*?)\)\1"|"((?:[^"\\\n]|\\.)*)"', re.S)


def extract_literals(path):
    """All string literals (adjacent literals concatenated) in a C++ file."""
    src = open(path, encoding='utf-8', errors='replace').read()
    src = re.sub(r'//[^\n]*', '', src)
    res = []
    cur = None
    last_end = 0
    for m in STR_RE.finditer(src):
        gap = src[last_end:m.start()]
        val = m.group(2).encode() if m.group(2) is not None else unescape_c(m.group(3))
        if cur is not None and gap.strip() == '':
            cur += val
        else:
            if cur is not None:
                res.append(cur)
            cur = val
        last_end = m.end()
    if cur is not None:
        res.append(cur)
    return res


# ---------------------------------------------------------------------------
# hand-written edge cases

BENC_EDGE = [
    b'', b'i0e', b'i-0e', b'i-1e', b'i01e', b'i-01e', b'ie', b'i-e', b'i1', b'i1ee', b'i+5e', b'i1.5e', b'i 1e',
    b'i1 e', b'i0x10e', b'i9223372036854775807e', b'i9223372036854775808e', b'i-9223372036854775808e',
    b'i-9223372036854775809e', b'i18446744073709551615e', b'i18446744073709551616e',
    b'i99999999999999999999999999999999e', b'i-99999999999999999999999999999999e', b'i4294967295e', b'i4294967296e',
    b'i2147483648e', b'i-2147483649e', b'i00e', b'i-00e', b'i123456789012345678e', b'i1e1e', b'i1ei2e',
    b'0:', b'1:a', b'2:a', b'01:a', b'-1:a', b'00:', b'4294967296:x', b'9223372036854775807:x',
    b'9223372036854775808:x', b'99999999999999999999:x', b'1 :a', b':', b'3:abc', b'3:abcd', b'a:b', b'1:',
    b'2:\xff\xfe', b'3:\xed\xa0\x80', b'4:\xf0\x9f\x98\x80', b'2:\xc0\x80', b'1:\x00', b'5:a\x00b\x00c',
    b'le', b'l', b'li1e', b'lli1eee', b'li1ei2ee', b'l1:a1:be', b'lei1e', b'lee', b'le1:a',
    b'de', b'd', b'd1:ai1ee', b'd1:ai1e1:ai2ee', b'd1:bi1e1:ai2ee', b'd1:ai1e1:bi2ee', b'di1ei2ee', b'd1:ae', b'd1:a',
    b'd0:i1ee', b'd0:0:e', b'd0:i1e0:i2ee', b'd1:a1:b1:c1:de', b'd1:ale1:bdee', b'd2:\xff\xfei1ee', b'd1:ai1e',
    b'd3:abci1e3:abdi2e3:abci3ee', b'dli1eei1ee', b'd1:a', b'd1:ai1eee', b'l:e', b'ldeee', b'e', b'ee', b'x', b'\x00',
    b'\xff', b'i1e\x00', b'i1e x', b'i1e\n', b'\xef\xbb\xbfi1e', b'd8:announce4:test4:infod6:lengthi5e4:name1:a12:piece lengthi16384e6:pieces20:' + b'x' * 20 + b'ee',
    b'd1:a' + b'i1e' + b'1:a' + b'i2e' + b'e', b'd2:aa1:x1:a1:ye', b'd1:b1:x1:a1:y1:c1:ze',
    b'd0:l0:ee', b'd1:\x00i1e1:\x01i2ee',
]


def nested_benc():
    out = []
    for n in (1, 2, 31, 32, 33, 34, 63, 64, 65, 100, 127, 128, 255, 256, 257, 511, 512, 513, 514, 1000, 5000):
        out.append(('list%d' % n, b'l' * n + b'e' * n))
        out.append(('dict%d' % n, b'd1:a' * n + b'i1e' + b'e' * n))
        out.append(('mix%d' % n, b'ld1:a' * (n // 2) + b'i1e' + b'ee' * (n // 2)))
        out.append(('unterm%d' % n, b'l' * n))
        out.append(('over%d' % n, b'l' * n + b'e' * (n + 1)))
    return out


JSON_EDGE = [
    b'', b' ', b'\n', b'0', b'-0', b'-0.0', b'0.0', b'1', b'-1', b'1e5', b'1E5', b'1e-5', b'1.5e+3', b'1e400', b'-1e400',
    b'1e-400', b'5e-324', b'2.2250738585072014e-308', b'1.7976931348623157e308', b'1.7976931348623159e308',
    b'9223372036854775807', b'9223372036854775808', b'-9223372036854775808', b'-9223372036854775809',
    b'18446744073709551615', b'18446744073709551616', b'4294967295', b'4294967296', b'2147483647', b'2147483648',
    b'-2147483648', b'-2147483649', b'0.1', b'0.30000000000000004', b'123456789012345678901234567890',
    b'3.141592653589793', b'2.5', b'-2.5', b'100.0', b'1.0', b'1e0', b'1E+2', b'0e0', b'-0e0', b'0.5e1', b'12345678.9',
    b'1.0000000000000002', b'0.000001', b'0.0000001', b'1e21', b'1e22', b'123456789.123456789', b'4.9e-324',
    b'01', b'-01', b'1.', b'.5', b'+1', b'1e', b'1e+', b'-', b'--1', b'NaN', b'Infinity', b'-Infinity', b'nan', b'0x10',
    b'1_000', b'1,5', b'[1,]', b'[,1]', b'[,]', b'{"a":1,}', b'{,}', b'{"a"}', b'{"a":}', b'{a:1}', b"{'a':1}", b'{"a" 1}',
    b'{"a":1 "b":2}', b'// c\n1', b'/* c */1', b'[1 2]', b'[1,2', b'[', b']', b'{', b'}', b'{}', b'[]', b'[[]]', b'{"a":{}}',
    b'"', b'""', b'"a"', b'"\\u0041"', b'"\\u00e9"', b'"\\u20ac"', b'"\\ud83d\\ude00"', b'"\\ud83d"', b'"\\ude00"',
    b'"\\ud83dx"', b'"\\ud83d\\u0041"', b'"\\ude00\\ud83d"', b'"\\ud83d\\ud83d"', b'"\\u0000"', b'"\\u"', b'"\\u12"',
    b'"\\uZZZZ"', b'"\\x41"', b'"\\/"', b'"\\b\\f\\n\\r\\t"', b'"\\\\"', b'"\\""', b'"\\a"', b'"\\',
    b'"a\nb"', b'"a\tb"', b'"a\x00b"', b'"a\x1fb"', b'"\x7f"', b'"\xff"', b'"\xc0\x80"', b'"\xed\xa0\x80"',
    b'"\xf0\x9f\x98\x80"', b'"\xf4\x90\x80\x80"', b'"\xc3"', b'"\xe2\x82"', b'"\xc3\xa9"', b'"\xe2\x82\xac"',
    b'\xef\xbb\xbf{}', b'\xef\xbb\xbf1', b'\xff\xfe1\x00', b'\xff\xfe{\x00}\x00', b'\xfe\xff\x001', b'\xfe\xff\x00{\x00}',
    b'1\x00', b'{\x00}\x00', b'\xff\xfe\x00\x00{\x00\x00\x00}\x00\x00\x00', b'\x00\x00\xfe\xff\x00\x00\x00{\x00\x00\x00}',
    b'{"a":1,"a":2}', b'{"b":1,"a":2}', b'{"":1}', b'{"a":{"a":{}}}', b'{"a":1,"\\u0061":2}', b'{"\\ud83d\\ude00":1}',
    b'{} x', b'{}{}', b'[]\x00', b'[] []', b'1 2', b'nul', b'true', b'false', b'null', b'tru', b'True', b'NULL', b'nulll',
    b'truefalse', b'[true,false,null]', b'  [ 1 , 2 ]  ', b'\t{\r\n"a"\t:\n1}', b'{"a":[1,2,{"b":null}],"c":"d"}',
    b'["a",1,true,null,2.5,{"x":[]}]', b'{"method":"torrent-get","arguments":{"ids":[1,2],"fields":["id","name"]},"tag":7}',
    b'[1e2,1E2,-1e-2]', b'[0,-0,0.0,-0.0]', b'[1.5,2.25,1e100]', b'{"key":"\\u00e9\\ud83d\\ude00"}',
    b'["\\uD83D\\uDE00"]', b'["\\uD83d\\uDE00"]', b'"\\u007f"', b'"\\u0080"', b'"\\u00ff"', b'"\\u2028\\u2029"',
    b'"\\ufffe\\uffff"', b'"\\ufeff"', b'"\\u0001\\u001f"',
]


def nested_json():
    out = []
    for n in (1, 2, 31, 32, 33, 63, 64, 65, 100, 127, 128, 129, 255, 256, 257, 511, 512, 513, 1000, 5000, 20000):
        out.append(('arr%d' % n, b'[' * n + b']' * n))
        out.append(('obj%d' % n, b'{"a":' * n + b'1' + b'}' * n))
        out.append(('mix%d' % n, b'[{"a":' * (n // 2) + b'1' + b'}]' * (n // 2)))
        out.append(('unterm%d' % n, b'[' * n))
    return out


def info_dict(**kw):
    d = {b'name': b'x', b'piece length': 16384, b'pieces': b'p' * 20, b'length': 100}
    for k, v in kw.items():
        d[k.replace('_', ' ').encode()] = v
    return d


def torrent(info=None, **kw):
    d = {b'info': info if info is not None else info_dict()}
    for k, v in kw.items():
        d[k.replace('_', '-').replace('created-by', 'created by').replace('creation-date', 'creation date').encode()] = v
    return d


def upd(d, k, v):
    d = dict(d)
    d[k] = v
    return d


def metainfo_edge():
    P = b'p' * 20
    v = []

    def add(label, d):
        v.append((label, d if isinstance(d, bytes) else benc_encode(d)))

    add('min', torrent())
    add('announce', torrent(announce=b'http://tracker.example.com/announce'))
    add('announce_bad', torrent(announce=b'not a url'))
    add('announce_udp', torrent(announce=b'udp://t.example.com:80/announce'))
    add('announce_empty', torrent(announce=b''))
    add('announce_int', torrent(announce=5))
    add('announce_list', torrent(announce_list=[[b'http://a.example/announce', b'http://b.example/announce'], [b'udp://c.example:6969']]))
    add('announce_list_flat', torrent(announce_list=[b'http://a.example/announce']))
    add('announce_list_empty_tier', torrent(announce_list=[[], [b'http://a.example/announce'], []]))
    add('announce_list_dup', torrent(announce_list=[[b'http://a.example/announce'], [b'http://a.example/announce']]))
    add('announce_list_str', torrent(announce_list=b'http://a.example/announce'))
    add('announce_and_list', torrent(announce=b'http://z.example/announce', announce_list=[[b'http://a.example/announce']]))
    add('url_list_str', torrent(url_list=b'http://ws.example/files/'))
    add('url_list', torrent(url_list=[b'http://ws.example/files/', b'https://ws2.example/', b'ftp://nope/', b'junk']))
    add('url_list_empty', torrent(url_list=[]))
    add('url_list_int', torrent(url_list=7))
    add('httpseeds', torrent(httpseeds=[b'http://hs.example/seed']))
    add('comment', torrent(comment=b'a comment \xc3\xa9'))
    add('comment_bad_utf8', torrent(comment=b'\xff\xfe'))
    add('creator', torrent(created_by=b'me'))
    add('date', torrent(creation_date=1700000000))
    add('date_neg', torrent(creation_date=-5))
    add('date_big', torrent(creation_date=9223372036854775807))
    add('date_str', torrent(creation_date=b'now'))
    add('private1', torrent(info_dict(private=1)))
    add('private0', torrent(info_dict(private=0)))
    add('private2', torrent(info_dict(private=2)))
    add('private_str', torrent(info_dict(private=b'1')))
    add('private_neg', torrent(info_dict(private=-1)))
    add('source', torrent(info_dict(source=b'SRC')))
    add('source_int', torrent(info_dict(source=3)))
    add('name_empty', torrent(info_dict(name=b'')))
    add('name_dot', torrent(info_dict(name=b'.')))
    add('name_dotdot', torrent(info_dict(name=b'..')))
    add('name_slash', torrent(info_dict(name=b'a/b')))
    add('name_abs', torrent(info_dict(name=b'/etc/passwd')))
    add('name_backslash', torrent(info_dict(name=b'a\\b')))
    add('name_bad_utf8', torrent(info_dict(name=b'\xff\xfe')))
    add('name_utf8', torrent(info_dict(name=b'\xc3\xa9\xe2\x82\xac\xf0\x9f\x98\x80')))
    add('name_nul', torrent(info_dict(name=b'a\x00b')))
    add('name_long', torrent(info_dict(name=b'n' * 300)))
    add('name_utf8_key', torrent(info_dict(**{'name.utf-8': b'utf8-name'})))
    add('name_int', torrent(info_dict(name=5)))
    add('name_spaces', torrent(info_dict(name=b'  a b  ')))
    add('name_ctl', torrent(info_dict(name=b'a\nb\tc')))
    add('name_win', torrent(info_dict(name=b'CON:')))
    add('len0', torrent(info_dict(length=0)))
    add('len_neg', torrent(info_dict(length=-1)))
    add('len_big', torrent(info_dict(length=9223372036854775807)))
    add('len_str', torrent(info_dict(length=b'5')))
    add('len_missing_files_missing', torrent({b'name': b'x', b'piece length': 16384, b'pieces': P}))
    add('pl_0', torrent(info_dict(piece_length=0)))
    add('pl_1', torrent(info_dict(piece_length=1, length=20)))
    add('pl_3', torrent(info_dict(piece_length=3)))
    add('pl_neg', torrent(info_dict(piece_length=-16384)))
    add('pl_2p31', torrent(info_dict(piece_length=2 ** 31)))
    add('pl_2p32', torrent(info_dict(piece_length=2 ** 32)))
    add('pl_2p32m1', torrent(info_dict(piece_length=2 ** 32 - 1)))
    add('pl_str', torrent(info_dict(piece_length=b'16384')))
    add('pl_missing', torrent({b'name': b'x', b'pieces': P, b'length': 100}))
    add('pieces_short', torrent(info_dict(pieces=b'p' * 19)))
    add('pieces_21', torrent(info_dict(pieces=b'p' * 21)))
    add('pieces_empty', torrent(info_dict(pieces=b'')))
    add('pieces_many', torrent(info_dict(pieces=b'p' * 40, length=40000)))
    add('pieces_mismatch', torrent(info_dict(pieces=b'p' * 40, length=100)))
    add('pieces_int', torrent(info_dict(pieces=5)))
    add('files_one', torrent({b'name': b'd', b'piece length': 16384, b'pieces': P, b'files': [{b'length': 100, b'path': [b'a.txt']}]}))
    add('files_multi', torrent({b'name': b'd', b'piece length': 16384, b'pieces': b'p' * 40, b'files': [{b'length': 20000, b'path': [b'a', b'b.txt']}, {b'length': 5, b'path': [b'c']}]}))
    for label, path in (('dotdot', [b'..', b'x']), ('dot', [b'.', b'x']), ('empty_comp', [b'', b'x']), ('slash', [b'a/b']),
                        ('abs', [b'/etc', b'passwd']), ('empty', []), ('bad_utf8', [b'\xff']), ('utf8', [b'\xc3\xa9']),
                        ('nul', [b'a\x00']), ('long', [b'x' * 300]), ('bs', [b'a\\b']), ('int', [5]), ('str', b'abc'),
                        ('deep', [b'a'] * 40), ('spaces', [b' a ', b'b ']), ('trail_dot', [b'a.', b'b.']), ('tilde', [b'~']),
                        ('padfile', [b'.pad', b'1000'])):
        add('path_' + label, torrent({b'name': b'd', b'piece length': 16384, b'pieces': P, b'files': [{b'length': 100, b'path': path}]}))
    add('path_utf8_key', torrent({b'name': b'd', b'piece length': 16384, b'pieces': P, b'files': [{b'length': 100, b'path': [b'a'], b'path.utf-8': [b'b']}]}))
    add('files_dupname', torrent({b'name': b'd', b'piece length': 16384, b'pieces': P, b'files': [{b'length': 1, b'path': [b'a']}, {b'length': 1, b'path': [b'a']}]}))
    add('files_len_neg', torrent({b'name': b'd', b'piece length': 16384, b'pieces': P, b'files': [{b'length': -5, b'path': [b'a']}]}))
    add('files_len_big', torrent({b'name': b'd', b'piece length': 16384, b'pieces': P, b'files': [{b'length': 2 ** 62, b'path': [b'a']}, {b'length': 2 ** 62, b'path': [b'b']}]}))
    add('files_empty', torrent({b'name': b'd', b'piece length': 16384, b'pieces': P, b'files': []}))
    add('files_notlist', torrent({b'name': b'd', b'piece length': 16384, b'pieces': P, b'files': b'x'}))
    add('files_and_length', torrent({b'name': b'd', b'piece length': 16384, b'pieces': P, b'length': 10, b'files': [{b'length': 100, b'path': [b'a']}]}))
    add('files_zero_len', torrent({b'name': b'd', b'piece length': 16384, b'pieces': P, b'files': [{b'length': 0, b'path': [b'a']}, {b'length': 100, b'path': [b'b']}]}))
    add('files_noleng', torrent({b'name': b'd', b'piece length': 16384, b'pieces': P, b'files': [{b'path': [b'a']}]}))
    add('files_nopath', torrent({b'name': b'd', b'piece length': 16384, b'pieces': P, b'files': [{b'length': 5}]}))
    add('files_attr', torrent({b'name': b'd', b'piece length': 16384, b'pieces': P, b'files': [{b'length': 100, b'path': [b'a'], b'attr': b'p', b'md5sum': b'0' * 32, b'sha1': b'x' * 20}]}))
    tree = {b'a.txt': {b'': {b'length': 100, b'pieces root': b'r' * 32}}}
    v2info = {b'name': b'x', b'piece length': 16384, b'meta version': 2, b'file tree': tree}
    add('v2', {b'info': v2info, b'piece layers': {b'r' * 32: b'l' * 32}})
    add('v2_no_layers', {b'info': v2info})
    add('v2_ver1', torrent(info_dict(meta_version=1)))
    add('v2_ver3', {b'info': upd(v2info, b'meta version', 3)})
    add('v2_str', {b'info': upd(v2info, b'meta version', b'2')})
    add('v2_tree_deep', {b'info': upd(v2info, b'file tree', {b'd': {b'e': {b'f.txt': {b'': {b'length': 5, b'pieces root': b'r' * 32}}}}}), b'piece layers': {b'r' * 32: b'l' * 32}})
    add('v2_empty_tree', {b'info': upd(v2info, b'file tree', {})})
    add('v2_tree_badlen', {b'info': upd(v2info, b'file tree', {b'a': {b'': {b'length': -1, b'pieces root': b'r' * 32}}})})
    add('v2_tree_no_root', {b'info': upd(v2info, b'file tree', {b'a': {b'': {b'length': 5}}})})
    add('v2_zero_file', {b'info': upd(v2info, b'file tree', {b'a': {b'': {b'length': 0}}})})
    add('v2_tree_dotdot', {b'info': upd(v2info, b'file tree', {b'..': {b'': {b'length': 5, b'pieces root': b'r' * 32}}}), b'piece layers': {b'r' * 32: b'l' * 32}})
    hyb = dict(v2info)
    hyb.update({b'pieces': P, b'length': 100})
    hyb[b'file tree'] = {b'x': {b'': {b'length': 100, b'pieces root': b'r' * 32}}}
    add('hybrid', {b'info': hyb, b'piece layers': {b'r' * 32: b'l' * 32}})
    add('nodes', torrent(nodes=[[b'127.0.0.1', 6881], [b'h.example', 6882]]))
    add('nodes_bad', torrent(nodes=b'x'))
    add('extra_keys', torrent(info_dict(foo=b'bar', baz=[1, 2]), foo=b'x', bar={b'a': 1}))
    add('info_missing', {b'announce': b'http://a.example/announce'})
    add('info_list', {b'info': []})
    add('info_int', {b'info': 5})
    add('info_empty', {b'info': {}})
    add('root_list', [])
    add('root_int', 5)
    add('root_str', b'abc')
    add('root_empty_dict', {})
    add('empty', b'')
    add('info_dup', b'd4:infod4:name1:x12:piece lengthi16384e6:pieces20:' + P + b'6:lengthi5ee4:infod4:name1:y12:piece lengthi16384e6:pieces20:' + P + b'6:lengthi5eee')
    add('info_unsorted', b'd4:infod6:lengthi5e4:name1:x12:piece lengthi16384e6:pieces20:' + P + b'ee')
    add('info_dup_name', b'd4:infod6:lengthi5e4:name1:x4:name1:y12:piece lengthi16384e6:pieces20:' + P + b'ee')
    add('trailing', benc_encode(torrent()) + b'x')
    add('trailing_torrent', benc_encode(torrent()) * 2)
    add('truncated', benc_encode(torrent())[:-1])
    add('info_key_first', b'd4:infod4:name1:x12:piece lengthi16384e6:pieces20:' + P + b'6:lengthi5ee8:announce4:http' + b'e')
    add('info_nested_deep', torrent(info_dict(deep=[[[[[[[[[[[[[[[[[[[[[[[[[[[[[[[[[1]]]]]]]]]]]]]]]]]]]]]]]]]]]]]]]]])))
    add('info_nested_deeper', b'd4:infod4:name1:x12:piece lengthi16384e6:pieces20:' + P + b'6:lengthi5e1:z' + b'l' * 40 + b'e' * 40 + b'ee')
    add('pl_pow2_sizes', torrent(info_dict(piece_length=1 << 20, length=(1 << 20) * 3 + 1, pieces=b'p' * 80)))
    add('big_piece_len_cnt', torrent(info_dict(piece_length=16384, length=16384 * 2, pieces=b'p' * 40)))
    return v


def magnet_edge():
    h = '0123456789abcdef0123456789abcdef01234567'
    b32 = 'AEJWK5ZFRLZ2QRHPOQL7BBNTJT7WDZVX'  # 32 chars of valid base32
    out = []

    def add(label, s):
        out.append((label, s if isinstance(s, bytes) else s.encode('utf-8', 'surrogateescape')))

    add('empty', '')
    add('scheme_only', 'magnet:')
    add('scheme_q', 'magnet:?')
    add('wrong_scheme', 'http://example.com/?xt=urn:btih:' + h)
    add('upper_scheme', 'MAGNET:?xt=urn:btih:' + h)
    add('hex', 'magnet:?xt=urn:btih:' + h)
    add('hex_upper', 'magnet:?xt=urn:btih:' + h.upper())
    add('hex_mixed', 'magnet:?xt=urn:btih:0123456789ABCDEF0123456789abcdef01234567')
    add('hex39', 'magnet:?xt=urn:btih:' + h[:-1])
    add('hex41', 'magnet:?xt=urn:btih:' + h + '0')
    add('hex_bad', 'magnet:?xt=urn:btih:' + 'g' * 40)
    add('b32', 'magnet:?xt=urn:btih:' + b32)
    add('b32_lower', 'magnet:?xt=urn:btih:' + b32.lower())
    add('b32_bad', 'magnet:?xt=urn:btih:' + '1' * 32)
    add('b32_pad', 'magnet:?xt=urn:btih:' + b32[:-1] + '=')
    add('b32_31', 'magnet:?xt=urn:btih:' + b32[:-1])
    add('btih_empty', 'magnet:?xt=urn:btih:')
    add('btmh', 'magnet:?xt=urn:btmh:1220' + 'ab' * 32)
    add('btmh_upper', 'magnet:?xt=urn:btmh:1220' + 'AB' * 32)
    add('btmh_noprefix', 'magnet:?xt=urn:btmh:' + 'ab' * 32)
    add('btmh_short', 'magnet:?xt=urn:btmh:1220' + 'ab' * 31)
    add('btmh_long', 'magnet:?xt=urn:btmh:1220' + 'ab' * 33)
    add('btmh_wrongprefix', 'magnet:?xt=urn:btmh:1114' + 'ab' * 32)
    add('btmh_only_hash_len', 'magnet:?xt=urn:btmh:1220')
    add('btih_btmh', 'magnet:?xt=urn:btih:' + h + '&xt=urn:btmh:1220' + 'ab' * 32)
    add('btmh_btih', 'magnet:?xt=urn:btmh:1220' + 'ab' * 32 + '&xt=urn:btih:' + h)
    add('two_btih', 'magnet:?xt=urn:btih:' + h + '&xt=urn:btih:' + h[::-1])
    add('sha1', 'magnet:?xt=urn:sha1:' + b32)
    add('no_xt', 'magnet:?dn=foo&tr=http://a.example/announce')
    add('xt_empty', 'magnet:?xt=')
    add('xt_noeq', 'magnet:?xt')
    add('xt_other', 'magnet:?xt=urn:ed2k:' + h)
    add('xt_upper_key', 'magnet:?XT=urn:btih:' + h)
    add('xt_upper_urn', 'magnet:?xt=URN:BTIH:' + h)
    add('xt_pct', 'magnet:?xt=urn%3Abtih%3A' + h)
    add('dn', 'magnet:?xt=urn:btih:%s&dn=Display%%20Name' % h)
    add('dn_plus', 'magnet:?xt=urn:btih:%s&dn=a+b' % h)
    add('dn_utf8', 'magnet:?xt=urn:btih:%s&dn=%%C3%%A9%%E2%%82%%AC%%F0%%9F%%98%%80' % h)
    add('dn_bad_utf8', 'magnet:?xt=urn:btih:%s&dn=%%FF%%FE' % h)
    add('dn_raw_utf8', 'magnet:?xt=urn:btih:%s&dn=\u00e9\u20ac' % h)
    add('dn_empty', 'magnet:?xt=urn:btih:%s&dn=' % h)
    add('dn_noeq', 'magnet:?xt=urn:btih:%s&dn' % h)
    add('dn_two', 'magnet:?xt=urn:btih:%s&dn=a&dn=b' % h)
    add('dn_badpct', 'magnet:?xt=urn:btih:%s&dn=%%zz' % h)
    add('dn_pct_end', 'magnet:?xt=urn:btih:%s&dn=abc%%' % h)
    add('dn_pct_end2', 'magnet:?xt=urn:btih:%s&dn=abc%%2' % h)
    add('dn_pct_nul', 'magnet:?xt=urn:btih:%s&dn=a%%00b' % h)
    add('dn_ctl', 'magnet:?xt=urn:btih:%s&dn=a%%0Ab%%09c' % h)
    add('dn_amp', 'magnet:?xt=urn:btih:%s&dn=a%%26b%%3Dc' % h)
    add('dn_slash', 'magnet:?xt=urn:btih:%s&dn=a%%2Fb' % h)
    add('dn_lower_pct', 'magnet:?xt=urn:btih:%s&dn=%%c3%%a9' % h)
    add('dn_long', 'magnet:?xt=urn:btih:%s&dn=%s' % (h, 'n' * 5000))
    add('tr', 'magnet:?xt=urn:btih:%s&tr=http%%3A%%2F%%2Ftracker.example.com%%2Fannounce' % h)
    add('tr_raw', 'magnet:?xt=urn:btih:%s&tr=http://tracker.example.com/announce' % h)
    add('tr_multi', 'magnet:?xt=urn:btih:%s&tr=http://a.example/announce&tr=http://b.example/announce&tr=udp://c.example:6969' % h)
    add('tr_dup', 'magnet:?xt=urn:btih:%s&tr=http://a.example/announce&tr=http://a.example/announce' % h)
    add('tr_numbered', 'magnet:?xt=urn:btih:%s&tr.1=http://a.example/announce&tr.2=http://b.example/announce' % h)
    add('tr_numbered0', 'magnet:?xt=urn:btih:%s&tr.0=http://a.example/announce&tr=http://b.example/announce' % h)
    add('tr_empty', 'magnet:?xt=urn:btih:%s&tr=' % h)
    add('tr_junk', 'magnet:?xt=urn:btih:%s&tr=notaurl' % h)
    add('tr_scheme_other', 'magnet:?xt=urn:btih:%s&tr=ftp://a.example/announce&tr=wss://b.example/x' % h)
    add('tr_port', 'magnet:?xt=urn:btih:%s&tr=http://a.example:99999/announce' % h)
    add('tr_noport_udp', 'magnet:?xt=urn:btih:%s&tr=udp://a.example/announce' % h)
    add('tr_ipv6', 'magnet:?xt=urn:btih:%s&tr=http://[::1]:80/announce' % h)
    add('tr_query', 'magnet:?xt=urn:btih:%s&tr=http%%3A%%2F%%2Fa.example%%2Fannounce%%3Fpasskey%%3Dabc%%26x%%3D1' % h)
    add('tr_many', 'magnet:?xt=urn:btih:%s' % h + ''.join('&tr=http://t%d.example/announce' % i for i in range(60)))
    add('ws', 'magnet:?xt=urn:btih:%s&ws=http%%3A%%2F%%2Fserver.webseed.org%%2Fpath%%2Fto%%2Ffile' % h)
    add('ws_multi', 'magnet:?xt=urn:btih:%s&ws=http://a.example/f&ws=https://b.example/g&ws=ftp://c/h&ws=junk' % h)
    add('ws_empty', 'magnet:?xt=urn:btih:%s&ws=' % h)
    add('ws_dup', 'magnet:?xt=urn:btih:%s&ws=http://a.example/f&ws=http://a.example/f' % h)
    add('xl', 'magnet:?xt=urn:btih:%s&xl=12345' % h)
    add('as', 'magnet:?xt=urn:btih:%s&as=http://a.example/f' % h)
    add('kt', 'magnet:?xt=urn:btih:%s&kt=a+b' % h)
    add('xpe', 'magnet:?xt=urn:btih:%s&x.pe=1.2.3.4:5' % h)
    add('empty_param', 'magnet:?xt=urn:btih:%s&empty&dn=x' % h)
    add('amps', 'magnet:?&&&xt=urn:btih:%s&&' % h)
    add('semicolon', 'magnet:?xt=urn:btih:%s;dn=x' % h)
    add('fragment', 'magnet:?xt=urn:btih:%s&dn=x#frag' % h)
    add('nul', b'magnet:?xt=urn:btih:' + h.encode() + b'\x00&dn=x')
    add('high_bytes', b'magnet:?xt=urn:btih:' + h.encode() + b'&dn=\xff\xfe')
    add('xt_first_dn', 'magnet:?dn=a&xt=urn:btih:%s' % h)
    add('no_q', 'magnet:xt=urn:btih:%s' % h)
    add('double_q', 'magnet:??xt=urn:btih:%s' % h)
    add('slashes', 'magnet://?xt=urn:btih:%s' % h)
    add('spaces', 'magnet:?xt=urn:btih:%s &dn=a b' % h)
    add('leading_space', ' magnet:?xt=urn:btih:%s' % h)
    add('trailing_nl', 'magnet:?xt=urn:btih:%s\n' % h)
    add('bare_hash', h)
    add('bare_b32', b32)
    return out


# ---------------------------------------------------------------------------
# mutation

INTERESTING_INTS = [0, 1, -1, 2, 7, 15, 16, 20, 31, 32, 33, 255, 256, 16383, 16384, 16385, 65535, 65536, 2 ** 20, 2 ** 31 - 1, 2 ** 31,
                    2 ** 32 - 1, 2 ** 32, 2 ** 32 + 1, 2 ** 40, 2 ** 53, 2 ** 62, 2 ** 63 - 1, 2 ** 63, 2 ** 64 - 1, 2 ** 64, -2 ** 31,
                    -2 ** 63, -2 ** 63 - 1, 10 ** 30]
INTERESTING_BYTES = [b'\x00', b'\xff', b'\x7f', b'\x80', b'0', b'9', b'-', b':', b'e', b'i', b'd', b'l', b'"', b'\\', b'{', b'}', b'[', b']',
                     b',', b'%', b'&', b'=', b'/', b'.', b' ', b'\n', b'u', b'+']
INTERESTING_KEYS = [b'info', b'name', b'length', b'files', b'path', b'pieces', b'piece length', b'private', b'announce', b'announce-list',
                    b'url-list', b'creation date', b'comment', b'created by', b'source', b'meta version', b'file tree', b'piece layers',
                    b'nodes', b'httpseeds', b'name.utf-8', b'path.utf-8', b'md5sum', b'attr', b'pieces root', b'', b'x']
INTERESTING_STRS = [b'', b'a', b'\xff', b'\xc3\xa9', b'.', b'..', b'a/b', b'/', b'a\x00b', b'x' * 70, b'http://a.example/announce',
                    b'udp://a.example:80', b'\xed\xa0\x80', b'0' * 20, b'p' * 20, b'p' * 40, b'r' * 32]
JSON_TOKENS = [b'0', b'-0', b'1e3', b'1.5', b'-1.5e-3', b'1e400', b'true', b'false', b'null', b'""', b'"\\u00e9"', b'"\\ud83d\\ude00"', b'"\\ud83d"',
               b'[]', b'{}', b'[1]', b'{"a":1}', b'9223372036854775808', b'-9223372036854775809', b'"\xff"', b'nan', b'/*c*/', b'//c\n',
               b',', b':', b'  ', b'\\', b'\\u', b'\x00', b'\xef\xbb\xbf']


def mut_bytes(rnd, b, others):
    b = bytearray(b)
    op = rnd.randrange(10)
    if op == 0 and b:  # bit flip(s)
        for _ in range(rnd.choice((1, 1, 1, 2, 4))):
            i = rnd.randrange(len(b))
            b[i] ^= 1 << rnd.randrange(8)
    elif op == 1 and b:  # replace byte
        b[rnd.randrange(len(b))] = rnd.randrange(256) if rnd.random() < 0.5 else rnd.choice(INTERESTING_BYTES)[0]
    elif op == 2:  # insert
        i = rnd.randrange(len(b) + 1)
        ins = rnd.choice(INTERESTING_BYTES) if rnd.random() < 0.6 else bytes(rnd.randrange(256) for _ in range(rnd.randint(1, 8)))
        b[i:i] = ins
    elif op == 3 and b:  # delete range
        i = rnd.randrange(len(b))
        n = rnd.choice((1, 1, 2, 3, 8, 32))
        del b[i:i + n]
    elif op == 4 and b:  # truncate
        del b[rnd.randrange(len(b)):]
    elif op == 5 and b:  # duplicate range
        i = rnd.randrange(len(b))
        j = min(len(b), i + rnd.choice((1, 4, 16, 64)))
        b[j:j] = b[i:j]
    elif op == 6 and others:  # splice with another seed
        o = rnd.choice(others)
        i = rnd.randrange(len(b) + 1)
        j = rnd.randrange(len(o) + 1)
        b = b[:i] + bytearray(o[j:])
    elif op in (7, 8):  # digit tweak
        runs = [m for m in re.finditer(rb'\d+', bytes(b))]
        if runs:
            m = rnd.choice(runs)
            r = rnd.randrange(4)
            if r == 0:
                new = b'%d' % rnd.choice(INTERESTING_INTS)
            elif r == 1:
                new = b'%d' % (int(m.group()) + rnd.choice((-2, -1, 1, 2)))
            elif r == 2:
                new = b'0' + m.group()
            else:
                new = m.group() + rnd.choice((b'0', b'9', b'00000000000'))
            b[m.start():m.end()] = new.replace(b'-', b'-') if new else m.group()
        elif b:
            b[rnd.randrange(len(b))] = ord(b'9')
    else:  # json-ish token replace
        i = rnd.randrange(len(b) + 1)
        b[i:i + rnd.randint(0, 3)] = rnd.choice(JSON_TOKENS)
    return bytes(b)


def mut_json(rnd, b, others):
    for _ in range(rnd.choice((1, 1, 2))):
        if rnd.random() < 0.5:
            toks = list(re.finditer(rb'-?\d+(?:\.\d+)?(?:[eE][+-]?\d+)?|true|false|null|"(?:[^"\\]|\\.)*"|[\[\]{}:,]', b))
            if toks:
                m = rnd.choice(toks)
                b = b[:m.start()] + rnd.choice(JSON_TOKENS) + b[m.end():]
                continue
        b = mut_bytes(rnd, b, others)
    return b


def mut_tree(rnd, v, depth=0):
    """Return a mutated copy of a decoded benc tree (one random change)."""
    if isinstance(v, dict):
        v = dict(v)
        keys = list(v)
        op = rnd.randrange(7)
        if op == 0 and keys:
            del v[rnd.choice(keys)]
        elif op == 1:
            v[rnd.choice(INTERESTING_KEYS)] = rnd.choice([rnd.choice(INTERESTING_INTS), rnd.choice(INTERESTING_STRS), [], {}])
        elif op == 2 and keys:
            k = rnd.choice(keys)
            v[rnd.choice(INTERESTING_KEYS)] = v.pop(k)
        elif op == 3 and keys:
            k = rnd.choice(keys)
            v[k] = rnd.choice([rnd.choice(INTERESTING_INTS), rnd.choice(INTERESTING_STRS), [], {}, [v[k]]])
        elif keys:
            k = rnd.choice(keys)
            v[k] = mut_tree(rnd, v[k], depth + 1)
        return v
    if isinstance(v, list):
        v = list(v)
        op = rnd.randrange(5)
        if op == 0 and v:
            del v[rnd.randrange(len(v))]
        elif op == 1 and v:
            v.insert(rnd.randrange(len(v) + 1), v[rnd.randrange(len(v))])
        elif op == 2:
            v.insert(rnd.randrange(len(v) + 1), rnd.choice([rnd.choice(INTERESTING_INTS), rnd.choice(INTERESTING_STRS), [], {}]))
        elif v:
            i = rnd.randrange(len(v))
            v[i] = mut_tree(rnd, v[i], depth + 1)
        return v
    if isinstance(v, int):
        return rnd.choice(INTERESTING_INTS) if rnd.random() < 0.6 else v + rnd.choice((-1, 1, 16384, -16384))
    if isinstance(v, bytes):
        op = rnd.randrange(4)
        if op == 0:
            return rnd.choice(INTERESTING_STRS)
        if op == 1 and v:
            return v[:rnd.randrange(len(v))]
        if op == 2:
            return v + rnd.choice(INTERESTING_BYTES)
        return mut_bytes(rnd, v, [])
    return v


def mut_struct(rnd, b):
    try:
        v, rest = benc_decode(b)
    except (ValueError, IndexError):
        return mut_bytes(rnd, b, [])
    for _ in range(rnd.choice((1, 1, 1, 2, 3))):
        v = mut_tree(rnd, v)
    try:
        out = benc_encode(v, rnd)
    except TypeError:
        return b
    if rest and rnd.random() < 0.3:
        out += rest
    return out


MAGNET_PARAMS = [b'xt', b'dn', b'tr', b'ws', b'xl', b'as', b'kt', b'x.pe', b'tr.1', b'xs']


def mut_magnet(rnd, b, others):
    if rnd.random() < 0.5 and b.startswith(b'magnet:?'):
        parts = b[8:].split(b'&')
        op = rnd.randrange(6)
        if op == 0 and parts:
            del parts[rnd.randrange(len(parts))]
        elif op == 1:
            parts.insert(rnd.randrange(len(parts) + 1), rnd.choice(MAGNET_PARAMS) + b'=' + rnd.choice([b'', b'a', b'http://a.example/x', b'%41', b'%zz', b'%', b'\xff', b'urn:btih:' + b'0' * 40, b'x' * 40]))
        elif op == 2 and parts:
            parts.insert(0, rnd.choice(parts))
        elif op == 3 and parts:
            rnd.shuffle(parts)
        elif parts:
            i = rnd.randrange(len(parts))
            parts[i] = mut_bytes(rnd, parts[i], [])
        return b'magnet:?' + b'&'.join(parts)
    return mut_bytes(rnd, b, others)


# ---------------------------------------------------------------------------


def write_corpus(outdir, mode, entries):
    d = os.path.join(outdir, mode)
    os.makedirs(d, exist_ok=True)
    seen = set()
    n = 0
    for label, data in entries:
        if data in seen:
            continue
        seen.add(data)
        label = re.sub(r'[^A-Za-z0-9_.-]+', '_', label)[:40]
        with open(os.path.join(d, '%05d_%s.bin' % (n, label)), 'wb') as f:
            f.write(data)
        n += 1
    return n


def pick(rnd, seeds, weights):
    return rnd.choices(seeds, weights=weights, k=1)[0]


def mutants(rnd, seeds, count, fn, tag):
    """seeds: list of (label, bytes). Small seeds are favoured so the corpus stays small."""
    weights = [1.0 / (1.0 + len(s[1]) / 1500.0) for s in seeds]
    blobs = [s[1] for s in seeds if len(s[1]) < 5000]
    out = []
    for i in range(count):
        lab, data = pick(rnd, seeds, weights)
        m = fn(rnd, data, blobs)
        if len(m) > 400000:
            m = m[:400000]
        out.append(('%s_%s' % (tag, lab), m))
    return out


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument('--out', default='target/difftest/corpus')
    ap.add_argument('--count', type=int, default=3000, help='mutants per mode')
    ap.add_argument('--seed', type=int, default=20261115)
    ap.add_argument('--repo', default=os.path.join(os.path.dirname(os.path.abspath(__file__)), '..', '..'))
    a = ap.parse_args()
    repo = os.path.abspath(a.repo)
    up = os.path.join(repo, 'upstream', 'tests')
    rnd = random.Random(a.seed)

    # seeds from upstream assets
    torrents = []
    for sub in ('libtransmission/assets', 'utils/assets'):
        d = os.path.join(up, sub)
        for f in sorted(os.listdir(d)):
            if f.endswith('.torrent'):
                torrents.append((os.path.splitext(f)[0], open(os.path.join(d, f), 'rb').read()))
    magnets = []
    d = os.path.join(up, 'libtransmission/assets')
    for f in sorted(os.listdir(d)):
        if f.endswith('.magnet'):
            magnets.append((os.path.splitext(f)[0], open(os.path.join(d, f), 'rb').read().strip()))

    lits = {}
    for t in ('benc', 'json', 'variant'):
        lits[t] = extract_literals(os.path.join(up, 'libtransmission', t + '-test.cc'))
    benc_lits = [x for t in lits for x in lits[t] if re.match(rb'^(?:[dl]|i-?\d|\d+:)', x) and len(x) >= 2]
    json_lits = [x for t in lits for x in lits[t] if re.match(rb'^\s*(?:[\[{"]|-?\d|true|false|null)', x) and len(x) >= 2]
    # also the benc/json produced by decoding json literals' inner strings is not needed.
    uniq = lambda xs: list(dict.fromkeys(xs))  # noqa: E731
    benc_lits, json_lits = uniq(benc_lits), uniq(json_lits)

    counts = {}

    # --- benc
    small_torrents = [(l, b) for l, b in torrents if len(b) < 5000]
    seeds = [('lit%d' % i, x) for i, x in enumerate(benc_lits)]
    seeds += [('edge%d' % i, x) for i, x in enumerate(BENC_EDGE)]
    seeds += nested_benc()
    seeds += [('torrent_' + l, b) for l, b in torrents]
    muts = [s for s in seeds if len(s[1]) < 20000]
    muts_l = mutants(rnd, muts, a.count // 2, lambda r, b, o: mut_bytes(r, b, o), 'mb')
    muts_l += mutants(rnd, muts, a.count - a.count // 2, lambda r, b, o: mut_struct(r, b), 'ms')
    counts['benc'] = write_corpus(a.out, 'benc', seeds + muts_l)
    nseed = {'benc': len(seeds)}

    # --- json
    seeds = [('lit%d' % i, x) for i, x in enumerate(json_lits)]
    seeds += [('edge%d' % i, x) for i, x in enumerate(JSON_EDGE)]
    seeds += nested_json()
    muts = [s for s in seeds if len(s[1]) < 20000]
    muts_l = mutants(rnd, muts, a.count, mut_json, 'mj')
    counts['json'] = write_corpus(a.out, 'json', seeds + muts_l)
    nseed['json'] = len(seeds)

    # --- metainfo
    seeds = [('t_' + l, b) for l, b in torrents] + [('e_' + l, b) for l, b in metainfo_edge()]
    muts = [s for s in seeds if len(s[1]) < 20000]
    muts_l = mutants(rnd, muts, a.count // 4, lambda r, b, o: mut_bytes(r, b, o), 'mb')
    muts_l += mutants(rnd, muts, a.count - a.count // 4, lambda r, b, o: mut_struct(r, b), 'ms')
    counts['metainfo'] = write_corpus(a.out, 'metainfo', seeds + muts_l)
    nseed['metainfo'] = len(seeds)

    # --- magnet
    seeds = [('f_' + l, b) for l, b in magnets] + magnet_edge()
    muts_l = mutants(rnd, seeds, a.count, mut_magnet, 'mm')
    counts['magnet'] = write_corpus(a.out, 'magnet', seeds + muts_l)
    nseed['magnet'] = len(seeds)

    for m in ('benc', 'json', 'metainfo', 'magnet'):
        print('%-9s seeds+edge=%5d total_unique=%5d' % (m, nseed[m], counts[m]))
    return 0


if __name__ == '__main__':
    sys.exit(main())
