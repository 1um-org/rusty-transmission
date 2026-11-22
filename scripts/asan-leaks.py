#!/usr/bin/env python3
"""Classify LeakSanitizer records in ASan output files (Phase 4 U2).
Usage: python3 -I scripts/asan-leaks.py FILE...
Prints, per classification, the distinct allocation sites (first project frame) with counts and bytes.
Classes: harness (gtest shim/test fixture allocation; not accepted by scripts/asan.sh since HK-45), c-library (malloc inside libevent/OpenSSL/curl/
other C code), harness-test (the allocating, i.e. first, project frame is test code: a test body file or a function
in a test module; never hidden, listed by test name and frame; not accepted by scripts/asan.sh since HK-45), intentional-static (process-lifetime Rust statics /
thread locals), rust-project (first non-std frame in crates/libtransmission or crates/daemon outside the harness:
candidate real leak). The class is decided by the FIRST project frame only (HK-19) and by its FILE:LINE only (HK-19e):
fixture file -> harness; a file under a tests dir (or one declared by `#[cfg(test)] mod x;`) or a line inside a
`#[cfg(test)]`/`#[test]` item (found by a string/comment-aware lexer) -> harness-test; unparseable/stale/missing source or a
frame without a line -> other; else rust-project. Production code that a test calls and that allocates stays rust-project and
needs its asan-allow.txt row. Env: ASAN_SRC_ROOT (tree the binaries were built from; default the repo this script is in, /w
in the container), ASAN_SRC_MANIFEST (optional sha256 manifest, stale file -> other)."""
import re, sys, os, hashlib, collections, subprocess, shutil

REC = re.compile(r'^(Direct|Indirect) leak of (\d+) byte\(s\) in (\d+) object\(s\) allocated from:\n((?:\s+#\d+ .*\n)+)', re.M)
# allocator-forwarding frames (a #[global_allocator] wrapper, the __rust_alloc shims, alloc::alloc): never the allocation site
ALLOC_FWD = re.compile(r'(<.* as core::alloc::global::GlobalAlloc>::(alloc|alloc_zeroed|realloc|dealloc)\b|^(__rustc::)?__rust_(alloc|alloc_zeroed|realloc|dealloc)\w*|^__rdl_\w+|^__rg_\w+|^alloc::alloc::|^std::alloc::|^<std::alloc::)')
# Rust std / allocator frames (HK-19g): skipped as allocator-forwarding even when the symbolizer gives no file (vec!/String/Box/HashMap
# growth paths such as alloc::raw_vec::RawVecInner::try_allocate_in). Skipping only moves to the next frame; a name never makes a frame test.
STD_PLAIN = re.compile(r'^(alloc|core|std|hashbrown)::|^(__rustc::)?__rust_\w+|^__rdl_\w+|^__rg_\w+')
STD_ROOT = re.compile(r'^(alloc|core|std|hashbrown)::')
STD_PRIM = re.compile(r'^(str|bool|char|[iu](8|16|32|64|128|size)|f(32|64)|\[|\()')
# Workspace crate names (HK-19i): every `name =` in crates/*/Cargo.toml (except crates/tr-libevent-sys, a non-member crate not in WS_CRATES) and tools/*/Cargo.toml (packages, libs, bins), `-` -> `_`.
WS_CRATES = ('daemon', 'transmission_daemon', 'difftest', 'libtransmission', 'subprocess_test', 'tr_crcany_sys', 'tr_dht_sys',
             'tr_libb64_sys', 'tr_libdeflate_sys', 'tr_libnatpmp_sys', 'tr_libpsl_sys', 'tr_libutp_sys',
             'tr_miniupnpc_sys', 'tr_openssl_sys', 'tr_wildmat_sys', 'utils', 'transmission_create', 'line_check', 'u10d_wide')
WS_PATH = re.compile(r'(?<![\w:])(' + '|'.join(WS_CRATES) + r')::')
def is_std_frame(name):
    """HK-19h: `<A as B>::m` is std only when the TRAIT B is std-rooted AND the Self type A is std-rooted or a primitive/ref/slice of
    such; `<Vec<u8> as libtransmission::x::Trait>::m` is production code. `<A>::m` (no trait): A std-rooted."""
    n = name.strip()
    if WS_PATH.search(n): return False  # HK-19i: a workspace crate path anywhere (Self, trait, generics, `->` types) = production code
    if not n.startswith('<'): return bool(STD_PLAIN.search(n))
    d = 0; cut = -1; end = -1
    for i, ch in enumerate(n):
        if ch == '<': d += 1
        elif ch == '>':
            d -= 1
            if d == 0: end = i; break
        elif d == 1 and n.startswith(' as ', i) and cut < 0: cut = i
    if end < 0: return False
    a = n[1:cut] if cut >= 0 else n[1:end]
    a = re.sub(r'^(&(mut |\'\w+ )?|\*(const|mut) )+', '', a)
    if not (STD_ROOT.search(a) or (cut >= 0 and STD_PRIM.search(a))): return False
    return STD_ROOT.search(n[cut + 4:end]) is not None if cut >= 0 else True
def is_unknown_name(f):
    fn = f[0].strip()
    return fn in ('', '?') or fn.startswith('??') or f[1].startswith('??')
# ---- test/production decision by FILE:LINE only (HK-19e, option 1). Frame NAMES are never parsed for this decision. ----
# pure fixture / shim files: harness.
FIXTURE_FILE = re.compile(r'(/src/shim/gtest\.rs$|/src/tests/test_fixtures\.rs$|/src/tests/fixtures/|/src/tests/mod\.rs$)')
# Path mapping: the ASan output carries container paths (/w/crates/..., /w/tools/...). asan.sh runs the classifier inside the
# container with the repo mounted at /w, so SRC_ROOT = the parent of scripts/ = /w and the mapping is the identity. On a host
# (or for fixtures) set ASAN_SRC_ROOT to the tree the binaries were built from: '/w/<rel>' -> $ASAN_SRC_ROOT/<rel>.
SRC_ROOT = os.path.abspath(os.environ.get('ASAN_SRC_ROOT') or os.path.join(os.path.dirname(os.path.abspath(__file__)), '..'))
# Optional stale-source guard: ASAN_SRC_MANIFEST = TSV `<sha256>\t<rel path>`; a file whose hash differs is `other`.
TEST_DIR = re.compile(r'^(crates|tools)/[^/]+/(src/tests|tests)/')
# helper program of a bin target (src/bin/subprocess-test.rs includes it with #[path]; it is not compiled as test code)
TEST_DIR_EXCLUDE = {'crates/libtransmission/src/tests/subprocess_test_program.rs'}
ITEM_KW = {'mod', 'fn', 'impl', 'trait', 'struct', 'enum', 'union', 'use', 'static', 'const', 'type', 'macro_rules', 'extern', 'unsafe'}
ITEM_PREFIX = {'pub', 'async', 'default', 'unsafe', 'extern', 'const'}
_TOK = re.compile(r'''
   (?P<ws>\s+)
 | (?P<lc>//[^\n]*)
 | (?P<bc>/\*)
 | (?P<rs>b?r(?P<h>\#*)"(?:.|\n)*?"(?P=h))
 | (?P<str>b?"(?:\\(?:.|\n)|[^"\\])*")
 | (?P<chr>b?'(?:\\(?:u\{[0-9a-fA-F_]+\}|x[0-9a-fA-F]{2}|.)|[^\\'\n])')
 | (?P<life>'[A-Za-z_]\w*)
 | (?P<id>(?:r\#)?[A-Za-z_]\w*)
 | (?P<num>\d[\w.]*)
 | (?P<p>.)''', re.X)

def lex(text):
    """-> [(kind, value, line)] without comments/whitespace; kind in id/str/chr/life/num/p. Strings, raw strings, char literals and
    (nested) block comments are consumed whole, so braces and attribute text inside them are never seen."""
    toks, pos, line, n = [], 0, 1, len(text)
    while pos < n:
        m = _TOK.match(text, pos)
        k = m.lastgroup if m.lastgroup != 'h' else 'rs'
        if m.group('bc'):
            depth, i = 1, m.end()
            while i < n and depth:
                if text.startswith('/*', i): depth += 1; i += 2
                elif text.startswith('*/', i): depth -= 1; i += 2
                else: i += 1
            end = i
            if depth: return None  # unterminated comment: unparseable
        else:
            end = m.end()
        seg = text[pos:end]
        if m.group('rs') is not None: k = 'rs'
        if k not in ('ws', 'lc', 'bc'):
            toks.append(('str' if k == 'rs' else k, seg, line))
        line += seg.count('\n'); pos = end
    return toks

def _attr_end(toks, i):
    """toks[i] is '#', toks[i+1] '[' (or '!' '['): index after the matching ']'; None if unbalanced."""
    j = i + 1
    if toks[j][1] == '!': j += 1
    if j >= len(toks) or toks[j][1] != '[': return None
    d = 0
    while j < len(toks):
        v = toks[j][1] if toks[j][0] == 'p' else None
        if v == '[': d += 1
        elif v == ']':
            d -= 1
            if d == 0: return j + 1
        j += 1
    return None

def _pred(toks, i):
    """Parse one cfg predicate at toks[i]: -> (test_only, next index) or raises ValueError."""
    if i >= len(toks) or toks[i][0] != 'id': raise ValueError
    name = toks[i][1]; i += 1
    if i < len(toks) and toks[i][1] == '(' and toks[i][0] == 'p':
        i += 1; kids = []
        while True:
            if i >= len(toks): raise ValueError
            if toks[i][1] == ')' and toks[i][0] == 'p': i += 1; break
            t, i = _pred(toks, i); kids.append(t)
            if toks[i][1] == ',' : i += 1
            elif toks[i][1] != ')': raise ValueError
        return (name == 'all' and any(kids)), i  # all(..) is test-only if any member is; any(..)/not(..)/others are not
    if i < len(toks) and toks[i][1] == '=' and toks[i][0] == 'p':
        if i + 1 >= len(toks) or toks[i + 1][0] != 'str': raise ValueError
        return False, i + 2
    return name == 'test', i

def _attr_kind(toks, a, b):
    """Attribute tokens a..b (inside #[ ... ]): 'test' (test-only), 'path:<p>', 'unparsed' or None."""
    body = toks[a:b]
    if not body: return None
    if body[0][1] == 'cfg' and len(body) > 1 and body[1][1] == '(':
        try:
            t, k = _pred(body, 2)
            if body[k][1] != ')' or k + 1 != len(body): raise ValueError
            return 'test' if t else None
        except (ValueError, IndexError):
            return 'unparsed' if any(x[1] == 'test' for x in body) else None
    if body[0][1] == 'cfg':  # `cfg` not followed by ( : malformed
        return 'unparsed'
    if body[-1][1] == 'test' and all(x[0] == 'id' or x[1] == ':' for x in body): return 'test'  # #[test], #[tokio::test]
    if body[0][1] == 'path' and len(body) == 3 and body[1][1] == '=' and body[2][0] == 'str':
        return 'path:' + body[2][1].strip('"')
    return None

def _item_end(toks, j):
    """toks[j] starts an item (after its attributes): -> (end token index, kind-word, modname or None) or None if not an item."""
    k, n = j, len(toks)
    while k < n and toks[k][0] == 'id' and toks[k][1] in ITEM_PREFIX:
        nxt = toks[k + 1] if k + 1 < n else ('p', '', 0)
        if toks[k][1] == 'pub' and nxt[1] == '(':  # pub(crate) / pub(in path)
            k += 2
            while k < n and toks[k][1] != ')': k += 1
            k += 1
        elif nxt[0] == 'str' or (nxt[0] == 'id' and (nxt[1] in ITEM_KW or nxt[1] in ITEM_PREFIX)):
            k += 1
            if k < n and toks[k][0] == 'str': k += 1  # extern "C"
        elif toks[k][1] == 'pub':
            k += 1
        else:
            break  # `const X`, `unsafe`/`extern` alone: this token is the item word
    if k >= n or toks[k][0] != 'id': return None
    word = toks[k][1]
    if word == 'macro_rules' or (k + 1 < n and toks[k + 1][1] == '!' and word not in ITEM_KW):
        kind = 'brace'
    elif word in ('use', 'static', 'const', 'type', 'let'):
        kind = 'semi'
    elif word in ITEM_KW or word == 'union':
        kind = 'brace'
    else:
        return None
    modname = toks[k + 1][1] if word == 'mod' and k + 1 < len(toks) else None
    if word != 'macro_rules' and kind == 'brace' and k + 2 < n and toks[k + 1][1] == '!' and word not in ITEM_KW:
        # macro invocation item/statement: ends at the closing bracket of its argument group (plus a trailing `;`), never later
        if toks[k + 2][0] != 'p' or toks[k + 2][1] not in '([{': return None
        d, i = 0, k + 2
        while i < n:
            if toks[i][0] == 'p':
                if toks[i][1] in '([{': d += 1
                elif toks[i][1] in ')]}':
                    d -= 1
                    if d == 0:
                        if i + 1 < n and toks[i + 1][0] == 'p' and toks[i + 1][1] == ';': i += 1
                        return i, word, None
            i += 1
        return None
    d, i = 0, k
    while i < len(toks):
        t = toks[i]
        if t[0] == 'p':
            v = t[1]
            if v in '([': d += 1
            elif v in ')]':
                d -= 1
                if d < 0: return None  # ran out of the enclosing group: not an item of ours
            elif v == '{':
                if kind == 'brace' and d == 0:
                    bd = 0
                    while i < len(toks):
                        if toks[i][0] == 'p' and toks[i][1] == '{': bd += 1
                        elif toks[i][0] == 'p' and toks[i][1] == '}':
                            bd -= 1
                            if bd == 0: return i, word, modname
                        i += 1
                    return None
                d += 1
            elif v == '}':
                d -= 1
                if d < 0: return None
            elif v == ';' and d <= 0: return i, word, modname
        i += 1
    return None

def scan_source(text):
    """-> (ranges [(first line of the attribute, last line of the item)], test_mod_decls [(modname, path or None)],
    unparsed_from line or None, all_decls [(modname, path or None, is_test)], number of test attributes) or None when the lexer fails. A statement-level
    `#[cfg(test)] { .. }` and an attribute on a non-item construct (field, variant, arm) are not ranges: production (safe side)."""
    toks = lex(text)
    if toks is None: return None
    ranges, decls, alld, unp, ntest = [], [], [], None, 0
    i, bstack = 0, []  # bstack: token indexes of the open `{` around toks[i]
    while i < len(toks):
        if toks[i][0] == 'p' and toks[i][1] == '#' and i + 1 < len(toks) and (toks[i + 1][1] == '[' or (toks[i + 1][1] == '!' and i + 2 < len(toks) and toks[i + 2][1] == '[')):
            first_line, kinds, inner = toks[i][2], [], toks[i + 1][1] == '!'
            while i < len(toks) and toks[i][1] == '#' and toks[i][0] == 'p' and i + 1 < len(toks) and (toks[i + 1][1] == '[' or toks[i + 1][1] == '!') and (toks[i + 1][1] == '!') == inner:  # a group ends when inner/outer switches
                e = _attr_end(toks, i)
                if e is None: return None
                a = i + (3 if toks[i + 1][1] == '!' else 2)
                kinds.append(_attr_kind(toks, a, e - 1)); ntest += kinds[-1] == 'test'
                i = e
            if 'unparsed' in kinds:
                unp = first_line if unp is None else min(unp, first_line)
            if inner:
                if 'test' in kinds:
                    if not bstack: ranges.append((first_line, 10 ** 9))  # #![cfg(test)] at depth 0: the whole file
                    else:  # inside `mod m { #![cfg(test)] .. }`: only that block
                        bd, q = 0, bstack[-1]
                        while q < len(toks):
                            if toks[q][0] == 'p' and toks[q][1] == '{': bd += 1
                            elif toks[q][0] == 'p' and toks[q][1] == '}':
                                bd -= 1
                                if bd == 0: break
                            q += 1
                        if q >= len(toks): return None
                        ranges.append((toks[bstack[-1]][2], toks[q][2]))
                continue
            path = next((k[5:] for k in kinds if k and k.startswith('path:')), None)
            it = _item_end(toks, i) if i < len(toks) else None
            if it is not None and it[1] == 'mod' and it[2] and toks[it[0]][1] == ';':
                alld.append((it[2], path, 'test' in kinds))
                if 'test' in kinds: decls.append((it[2], path))
            if 'test' in kinds and it is not None:
                ranges.append((first_line, toks[it[0]][2]))
            continue
        if toks[i][0] == 'id' and toks[i][1] == 'mod' and i + 2 < len(toks) and toks[i + 2][1] == ';':
            alld.append((toks[i + 1][1], None, False))
        if toks[i][0] == 'p':
            if toks[i][1] == '{': bstack.append(i)
            elif toks[i][1] == '}' and bstack: bstack.pop()
        i += 1
    return ranges, decls, unp, alld, ntest

_FILES = {}
def file_info(rel):
    """rel: repo-relative path. -> ('ok', nlines, ranges, unparsed_from) or (reason, 0, [], None)."""
    if rel in _FILES: return _FILES[rel]
    r = ('missing', 0, [], None)
    p = os.path.join(SRC_ROOT, rel)
    try:
        raw = open(p, 'rb').read()
    except OSError:
        raw = None
    if raw is not None:
        if _MANIFEST is not None and _MANIFEST.get(rel) != hashlib.sha256(raw).hexdigest():
            r = ('stale', 0, [], None)
        else:
            text = raw.decode('utf-8', errors='replace')
            sc = scan_source(text)
            r = ('unlexable', 0, [], None) if sc is None else ('ok', text.count('\n') + (0 if text.endswith('\n') or not text else 1), sc[0], sc[2])
    _FILES[rel] = r
    return r

_MANIFEST = None
if os.environ.get('ASAN_SRC_MANIFEST') and os.path.exists(os.environ['ASAN_SRC_MANIFEST']):
    _MANIFEST = {}
    for _l in open(os.environ['ASAN_SRC_MANIFEST']):
        _h, _, _p = _l.rstrip('\n').partition('\t')
        if _p: _MANIFEST[_p] = _h

_WHOLE = None
def whole_test_files():
    """Repo-relative files that are test code because a `#[cfg(test)] mod x;` (or a `mod y;` inside such a file) declares them.
    Only .rs files that mention `test` and `mod ..;` are lexed."""
    global _WHOLE
    if _WHOLE is not None: return _WHOLE
    cand = {}
    for top in ('crates', 'tools'):
        for dp, dn, fn in os.walk(os.path.join(SRC_ROOT, top)):
            dn[:] = [d for d in dn if d not in ('target', '.git') and not d.startswith('target')]
            for f in fn:
                if f.endswith('.rs'):
                    rel = os.path.relpath(os.path.join(dp, f), SRC_ROOT)
                    try: t = open(os.path.join(dp, f), 'rb').read().decode('utf-8', errors='replace')
                    except OSError: continue
                    if re.search(r'\bmod\s+\w+\s*;', t): cand[rel] = t
    scans = {rel: scan_source(t) for rel, t in cand.items()}
    def resolve(declarer, name, path):
        d = os.path.dirname(declarer); base = os.path.basename(declarer)
        if path is not None: return [os.path.normpath(os.path.join(d, path))]
        if base in ('mod.rs', 'lib.rs', 'main.rs') or d.endswith('/bin') or '/src/bin/' in declarer:
            dd = d
        else:
            dd = os.path.join(d, base[:-3])
        return [os.path.join(dd, name + '.rs'), os.path.join(dd, name, 'mod.rs')]
    whole, queue = set(), []
    for rel, sc in scans.items():
        if sc:
            for name, path in sc[1]:
                for c in resolve(rel, name, path):
                    if c not in whole: whole.add(c); queue.append(c)
    while queue:
        rel = queue.pop()
        sc = scans.get(rel)
        if sc:
            for name, path, _t in sc[3]:
                for c in resolve(rel, name, path):
                    if c not in whole: whole.add(c); queue.append(c)
    _WHOLE = whole
    return whole

def rel_of(path):
    for pre in ('/w/crates/', '/w/tools/'):
        if path.startswith(pre): return path[3:]
    return None

def frame_class(f):
    """f = (fn, file, line) with a project file: 'harness' | 'harness-test' | 'rust-project' | 'other'. Decided by file and line only."""
    if FIXTURE_FILE.search(f[1]): return 'harness'
    rel = rel_of(f[1])
    if rel is None: return 'other'
    try: line = int(f[2])
    except ValueError: return 'other'  # no line: cannot place the frame
    st, n, ranges, unp = file_info(rel)
    if st != 'ok' or line < 1 or line > n: return 'other'
    if rel not in TEST_DIR_EXCLUDE and (TEST_DIR.match(rel) or rel in whole_test_files()): return 'harness-test'
    if unp is not None and line >= unp: return 'other'  # an unparsable cfg(..test..) attribute above: fail closed
    return 'harness-test' if any(a <= line <= b for a, b in ranges) else 'rust-project'

def is_project(f):
    return ('/w/crates/' in f[1] or '/w/tools/' in f[1]) and not ALLOC_FWD.search(f[0])

def is_unknown(f):
    fn = f[0].strip()
    return fn in ('', '?') or fn.startswith('??') or f[1].startswith('??') or '/w/target' in f[1] or (f[1] == '' and fn.startswith(('<', 'libtransmission', 'daemon')))
LIBC_ALLOC = {'malloc', 'calloc', 'realloc', 'memalign', 'posix_memalign', 'aligned_alloc', 'valloc', 'pvalloc', 'operator new', 'operator new[]', 'strdup', 'strndup'}
STATIC_MARK = re.compile(r'(thread_local|OnceLock|LazyLock|get_or_init|static)')

SYM = {}  # (module, offset) -> (func, file, line), filled by symbolize_all()

def frames(block):
    out = []
    for l in block.splitlines():
        m = re.match(r'\s+#\d+ 0x[0-9a-f]+ +\((/\S+?)\+(0x[0-9a-f]+)\)', l)
        if m:  # unsymbolized by the sanitizer at run time: resolved offline
            f = SYM.get((m.group(1), m.group(2)), ('?', m.group(1), ''))
            out.append((f[0], f[1], f[2])); continue
        m = re.match(r'\s+#\d+ 0x[0-9a-f]+(?: in (.*?))?(?: (/\S+?)(?::(\d+))?(?::\d+)?)?(?: \(BuildId.*)?$', l)
        if not m: continue
        out.append((m.group(1) or '', m.group(2) or '', m.group(3) or ''))
    return out

def symbolize_all(texts):
    todo = collections.defaultdict(set)
    for t in texts:
        for m in re.finditer(r'#\d+ 0x[0-9a-f]+ +\((/\S+?)\+(0x[0-9a-f]+)\)', t):
            todo[m.group(1)].add(m.group(2))
    exe = shutil.which('llvm-symbolizer')
    if not exe: return
    for mod, offs in todo.items():
        offs = sorted(offs)
        r = subprocess.run([exe, '--output-style=GNU', '--inlining=false', '-C', f'--obj={mod}'], input='\n'.join(offs) + '\n',
                           capture_output=True, text=True)
        lines = r.stdout.split('\n')
        for i, o in enumerate(offs):
            fn = lines[2 * i] if 2 * i < len(lines) else '?'
            loc = lines[2 * i + 1] if 2 * i + 1 < len(lines) else ''
            mm = re.match(r'(.*?):(\d+)', loc)
            SYM[(mod, o)] = (fn, mm.group(1) if mm else loc, mm.group(2) if mm else '')

def classify(fr):
    proj = [f for f in fr if is_project(f)]
    first = proj[0] if proj else None
    fc = frame_class(first) if first else None
    if fc == 'other': return 'other', first  # unparseable / stale / missing source, or a frame without a usable line
    if fc in ('harness', 'harness-test'):
        # unsafe side (HK-19r): an unsymbolized / file-less project-binary frame ahead of the first project frame may hide
        # the real allocating (production) frame: class `other`, which fails without an allow row
        for f in fr[:fr.index(first)]:
            if is_unknown_name(f): return 'other', f  # `??` / `?` / no function: never skipped (HK-19h)
            if ALLOC_FWD.search(f[0]) or is_std_frame(f[0]) or f[1].startswith(('/rustc/', '/usr/', '/lib')) or f[0] in LIBC_ALLOC:
                continue
            if is_unknown(f): return 'other', f
        return fc, first
    if first and any(STATIC_MARK.search(f[0]) for f in proj):
        return 'intentional-static', first
    c = [f for f in fr if re.search(r'(libevent|libcrypto|libssl|libcurl|libutp|libdht|libnatpmp|miniupnp|libpsl|libdeflate|/out/build/)', f[1])]
    if c and not first:
        return 'c-library', c[0]
    if first:
        # a C-library allocation reached from project code: look at the innermost frames
        inner = fr[:4]
        if any(re.search(r'(^|\s)(event_|evbuffer|bufferevent|evutil|OPENSSL|CRYPTO_|EVP_|curl_|Curl_|utp_|dht_)', f[0]) for f in inner):
            return 'c-library', first
        return 'rust-project', first
    return 'other', fr[-1] if fr else ('', '', '')

TESTS = collections.defaultdict(set)
stats = collections.defaultdict(lambda: collections.defaultdict(lambda: [0, 0, set()]))
texts = {p: open(p, errors='replace').read() for p in sys.argv[1:]}
symbolize_all(texts.values())
for path, txt in texts.items():
    for m in REC.finditer(txt):
        kind, nbytes, nobj, block = m.group(1), int(m.group(2)), int(m.group(3)), m.group(4)
        fr = frames(block)
        cls, site = classify(fr)
        key = f'{site[0][:90]} @ {site[1].replace("/w/crates/libtransmission/src/", "")}:{site[2]}'
        s = stats[cls][key]
        if cls == 'harness-test':  # test name: the outermost project frame that sits in test code (the test fn or its closure)
            tf = [f for f in fr if is_project(f) and frame_class(f) == 'harness-test']
            tn = (tf[-1] if tf else site)[0][:120]
            s[2].add(path.split('test-')[-1]); TESTS[key].add(tn)
        s[0] += nobj; s[1] += nbytes; s[2].add(path.split('test-')[-1])
for cls in sorted(stats):
    tot = sum(v[1] for v in stats[cls].values())
    print(f'== {cls}: {len(stats[cls])} distinct sites, {tot} bytes')
    for key, (n, b, files) in sorted(stats[cls].items(), key=lambda kv: -kv[1][1]):  # every site: asan.sh reads these lines for allow rows and counts (HK-19r)
        print(f'  {n:5d} obj {b:8d} B  in {len(files):2d} file(s)  {key}')
        if cls == 'harness-test':
            for tn in sorted(TESTS[key]): print(f'      test: {tn}')
