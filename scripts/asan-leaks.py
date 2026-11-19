#!/usr/bin/env python3
"""Classify LeakSanitizer records in ASan output files (Phase 4 U2).
Usage: python3 -I scripts/asan-leaks.py FILE...
Prints, per classification, the distinct allocation sites (first project frame) with counts and bytes.
Classes: harness (gtest shim/test fixture allocation), c-library (malloc inside libevent/OpenSSL/curl/
other C code), harness-test (the allocating, i.e. first, project frame is test code: a test body file or a function
in a test module; never hidden, listed by test name and frame), intentional-static (process-lifetime Rust statics /
thread locals), rust-project (first non-std frame in crates/libtransmission or crates/daemon outside the harness:
candidate real leak). The class is decided by the FIRST project frame only (HK-19): production code that a test calls
and that allocates stays rust-project and needs its asan-allow.txt row."""
import re, sys, collections, subprocess, shutil

REC = re.compile(r'^(Direct|Indirect) leak of (\d+) byte\(s\) in (\d+) object\(s\) allocated from:\n((?:\s+#\d+ .*\n)+)', re.M)
# allocator-forwarding frames (a #[global_allocator] wrapper, the __rust_alloc shims, alloc::alloc): never the allocation site
ALLOC_FWD = re.compile(r'(<.* as core::alloc::global::GlobalAlloc>::(alloc|alloc_zeroed|realloc|dealloc)\b|^(__rustc::)?__rust_(alloc|alloc_zeroed|realloc|dealloc)\w*|^__rdl_\w+|^__rg_\w+|^alloc::alloc::|^std::alloc::|^<std::alloc::)')
# pure fixture / shim files: harness. Test bodies (other files under /tests/, or a function in a test module): harness-test.
FIXTURE_FILE = re.compile(r'(/src/shim/gtest\.rs$|/src/tests/test_fixtures\.rs$|/src/tests/fixtures/|/src/tests/mod\.rs$)')
# Only the frame function's OWN module path counts (HK-19r): generic arguments, closure/shim markers, hash suffixes and the
# `<X as Y>` trait qualifier are removed first (for `<X as Y>::m` the path of X is used), the last segment (the fn name) is
# dropped, and a test module must be one of the remaining segments.
TEST_MOD_SEG = re.compile(r'^(tests|[a-z0-9_]*_tests)$')

def _strip_generics(s):
    out, depth = [], 0
    for ch in s:
        if ch == '<': depth += 1
        elif ch == '>' and depth: depth -= 1
        elif depth == 0: out.append(ch)
    return ''.join(out)

def own_path(fn):
    fn = fn.strip()
    if fn.startswith('<'):  # `<X as Y>::m` or `<X>::m`: the implementing type X
        depth = 0
        for i, ch in enumerate(fn):
            if ch == '<': depth += 1
            elif ch == '>':
                depth -= 1
                if depth == 0: break
        inner, rest = fn[1:i], fn[i + 1:]
        j, d = -1, 0
        for k, ch in enumerate(inner):  # top-level ' as '
            if ch == '<': d += 1
            elif ch == '>': d -= 1
            elif d == 0 and inner.startswith(' as ', k): j = k; break
        fn = (inner[:j] if j >= 0 else inner) + rest
    fn = re.sub(r'\{[^{}]*\}', '', fn)  # {closure#0}, {shim:vtable#0}, {impl#3}
    fn = _strip_generics(fn)
    fn = re.sub(r'::h[0-9a-f]{16}$', '', fn)
    segs = [x for x in fn.split('::') if x]
    return segs

def in_test_module(fn):
    segs = own_path(fn)
    return any(TEST_MOD_SEG.match(x) for x in segs[:-1])

def is_test_frame(f):
    # test code = a file under src/tests/ or tests/ (other than fixture files), or a function whose own module path contains a
    # cfg(test) style module; a production file with a production module path is never test code, whatever its generic arguments
    return '/tests/' in f[1] or in_test_module(f[0])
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
    path = ' '.join(f[1] for f in fr)
    proj = [f for f in fr if ('/w/crates/' in f[1] or '/w/tools/' in f[1]) and not ALLOC_FWD.search(f[0])]
    first = proj[0] if proj else None
    if first and (FIXTURE_FILE.search(first[1]) or is_test_frame(first)):
        # unsafe side (HK-19r): an unsymbolized / file-less project-binary frame ahead of the first project frame may hide
        # the real allocating (production) frame: class `other`, which fails without an allow row
        for f in fr[:fr.index(first)]:
            if ALLOC_FWD.search(f[0]) or f[1].startswith(('/rustc/', '/usr/', '/lib')) or f[0] in LIBC_ALLOC:
                continue
            if f[0] in ('', '?') or '/w/target' in f[1] or (f[1] == '' and f[0].startswith(('<', 'libtransmission', 'daemon'))):
                return 'other', f
        return ('harness', first) if FIXTURE_FILE.search(first[1]) else ('harness-test', first)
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
            tf = [f for f in fr if ('/w/crates/' in f[1] or '/w/tools/' in f[1]) and is_test_frame(f)]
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
