#!/usr/bin/env python3
"""Include-graph analysis for the Transmission -> Rust port (Phase 0).

Run from anywhere:  python3 -I tools/depgraph/depgraph.py <command>
Commands:
  survey   print survey tables (markdown) to stdout
  graph    write DEPGRAPH.md, docs/depgraph.dot and LEDGER.csv
Python 3 stdlib only. Output is deterministic (everything sorted).
Pinned upstream commit is read from the submodule HEAD and checked.
"""
import csv
import os
import re
import subprocess
import sys

ROOT = os.path.dirname(os.path.dirname(os.path.dirname(os.path.abspath(__file__))))
UP = os.path.join(ROOT, "upstream")
COMMIT = "a6d907d9ea2313143af714d7830feb6c1b60b84c"

# ---------------------------------------------------------------- scope
# Files that exist in the in-scope directories but are NOT ported, with reason.
EXCLUDE = {
    "libtransmission/file-win32.cc": "Windows-only (PLAN §1)",
    "libtransmission/subprocess-win32.cc": "Windows-only (PLAN §1)",
    "libtransmission/watchdir-win32.cc": "Windows-only (PLAN §1)",
    "libtransmission/utils.mm": "Apple/Objective-C++ only (PLAN §1)",
    "libtransmission/crypto-utils-ccrypto.cc": "Apple CommonCrypto backend; OpenSSL only (D-002)",
    "libtransmission/crypto-utils-mbedtls.cc": "mbedTLS backend; OpenSSL only (D-002)",
    "libtransmission/crypto-utils-wolfssl.cc": "wolfSSL backend; OpenSSL only (D-002)",
    "libtransmission/watchdir-kqueue.cc": "kqueue is BSD/macOS-only; Linux uses inotify",
    "libtransmission/CMakeLists.txt": "build script (replaced by cargo)",
    "libtransmission/libt.dox": "doxygen config, not code",
    "libtransmission/mime-types.js": "JS generator for mime-types.h (the generated header is ported)",
    "daemon/daemon-win32.cc": "Windows-only (PLAN §1)",
    "daemon/CMakeLists.txt": "build script",
    "daemon/my-valgrind.sh": "dev helper script",
    "daemon/transmission-daemon.1": "man page",
    "daemon/transmission-daemon.service.in": "systemd unit template (packaging)",
    "tests/libtransmission/dns-test.cc": "orphan: not in CMakeLists, includes nonexistent dns-ev.h/dns.h/trevent.h",
    "tests/libtransmission/subprocess-test-script.cmd": "Windows batch script, only used in the _WIN32 test branch",
    "tests/libtransmission/CMakeLists.txt": "build script",
    "tests/utils/CMakeLists.txt": "build script",
}
# version.h.in is a CMake template for the generated version.h; ported as a header.
EXTRA_IN_SCOPE = ["libtransmission/version.h.in"]
TEST_SUPPORT = {
    "tests/libtransmission/test-fixtures.h",
    "tests/libtransmission/subprocess-test-program.cc",
    "tests/utils/run_transmission_show.cmake",
}
NOTES = {
    "libtransmission/version.h.in": "CMake template for generated version.h; substitute @VAR@ values from 4.1.4",
    "libtransmission/crypto-utils-fallback.cc": "designed to be #included by backend source (crypto-utils-openssl.cc)",
    "libtransmission/crypto-utils-openssl.cc": "only crypto backend kept (D-002)",
    "libtransmission/crypto-utils.cc": "other backends (ccrypto, mbedtls, wolfssl) out of scope",
    "libtransmission/file-posix.cc": "POSIX implementation of file.h; Windows counterpart out of scope",
    "libtransmission/subprocess-posix.cc": "POSIX implementation of subprocess.h; Windows counterpart out of scope",
    "libtransmission/watchdir-inotify.cc": "Linux watchdir backend",
    "libtransmission/watchdir-generic.cc": "polling watchdir backend",
    "libtransmission/utils.cc": "Apple/Windows #if branches kept as comments (PLAN §1)",
    "libtransmission/utils.h": "Apple/Windows #if branches kept as comments (PLAN §1)",
    "libtransmission/mime-types.h": "generated from mime-types.js upstream; checked-in output ported as is",
    "libtransmission/file-capacity.cc": "per-platform quota/statvfs branches: keep Linux only",
    "daemon/daemon-posix.cc": "POSIX daemonize; daemon-win32.cc out of scope",
    "utils/remote.cc": "RPC client; large file",
    "tests/libtransmission/test-fixtures.h": "shared fixtures for all libtransmission tests",
    "tests/libtransmission/subprocess-test-program.cc": "helper executable spawned by subprocess-test; not a gtest",
    "tests/utils/run_transmission_show.cmake": "CMake test driver for transmission-show; reimplement as Rust integration test; assets stay in upstream/tests/utils/assets",
}
SPLIT_THRESHOLD = 1500
SPLIT_UNIT = 1500  # ~lines per translator task

THIRD_PARTY = [  # (name, include regex)
    ("fmt", r"fmt/"),
    ("small", r"small/"),
    ("rapidjson", r"rapidjson/"),
    ("sigslot", r"sigslot"),
    ("fast_float", r"fast_float"),
    ("utfcpp", r"utf8(\.h|/)"),
    ("wide-integer", r"wide-integer|wide_integer|WideInteger"),
    ("googletest", r"(gtest|gmock)/"),
]
KNOWN_C_LIBS = {  # PLAN §2 kept libs: name -> include regex
    "libevent": r"event2/|evdns|evhttp",
    "libcurl": r"curl/",
    "OpenSSL": r"openssl/",
    "libutp": r"libutp/",
    "dht": r"^dht/dht\.h$|^dht\.h$",
    "libnatpmp": r"natpmp\.h",
    "miniupnpc": r"miniupnpc/|upnpcommands|upnperrors|miniwget",
    "libdeflate": r"libdeflate",
    "libpsl": r"libpsl",
    "libb64": r"b64/",
    "wildmat": r"wildmat",
    "crcany (crc32c)": r"crc32c|crc32iscsi",
}

# ---------------------------------------------------------------- wave plan
# PLAN §4 Phase 2 indicative grouping, mapped to module stems (rs_path stem).
# Modules not named in the PLAN's table are marked (*) and placed by judgement.
PLAN_WAVE = {}
def _plan(w, names):
    for n in names.split():
        PLAN_WAVE[n] = w
_plan(1, """utils error error_types quark tr_strbuf values log bitfield block_info file file_posix
  platform timer timer_ev crypto_utils crypto_utils_openssl crypto_utils_fallback""")
_plan(1, """tr_assert tr_macros tr_buffer tr_arc4 tr_popcount interned_string lru_cache observable
  history utils_ev lock_file config_dir_lock file_piece_map file_capacity tr_getopt version mime_types""")  # (*)
_plan(2, """variant variant_benc variant_json benc serializer api_compat torrent_metainfo magnet_metainfo
  makemeta announce_list web_utils blocklist clients""")
_plan(2, """torrent_ctor torrent_files""")  # (*)
_plan(3, """net peer_socket peer_io bandwidth web tr_utp tr_udp port_forwarding port_forwarding_natpmp
  port_forwarding_upnp tr_lpd tr_dht ip_cache watchdir watchdir_base watchdir_generic watchdir_inotify
  subprocess subprocess_posix open_files cache verify""")
_plan(3, """inout session_thread peer_common""")  # (*)
_plan(4, """handshake peer_mse peer_msgs peer_mgr peer_mgr_wishlist announcer announcer_common
  announcer_http announcer_udp torrent torrents resume completion session session_alt_speeds
  torrent_queue torrent_magnet""")
_plan(1, """transmission""")  # (*) header-only public API types
_plan(4, """webseed stats session_id""")  # (*)
_plan(5, """rpcimpl rpc_server daemon daemon_posix remote create edit show""")
PLAN_STARRED = {"tr_assert", "tr_macros", "tr_buffer", "tr_arc4", "tr_popcount", "interned_string",
    "lru_cache", "observable", "history", "utils_ev", "lock_file", "config_dir_lock", "file_piece_map",
    "file_capacity", "tr_getopt", "version", "mime_types", "torrent_ctor", "torrent_files", "inout",
    "session_thread", "peer_common", "transmission", "webseed", "stats", "session_id"}

# ---------------------------------------------------------------- helpers
def read_lines(path):
    with open(path, "rb") as f:
        return f.read().decode("utf-8", "replace").split("\n")

def count_lines(path):
    with open(path, "rb") as f:
        return f.read().count(b"\n")  # same as wc -l

def stem_of(rel):
    base = os.path.basename(rel)
    for suf in (".h.in", ".cc", ".h", ".cmake", ".mm"):
        if base.endswith(suf):
            return base[: -len(suf)]
    return base

def rs_path(rel):
    stem = stem_of(rel).replace("-", "_")
    if rel.startswith("tests/libtransmission/"):
        return "crates/libtransmission/src/tests/%s.rs" % stem
    if rel.startswith("tests/utils/"):
        return "crates/utils/src/tests/%s.rs" % stem
    if rel.startswith("libtransmission/"):
        return "crates/libtransmission/src/%s.rs" % stem
    if rel.startswith("daemon/"):
        return "crates/daemon/src/%s.rs" % stem
    if rel.startswith("utils/"):
        return "crates/utils/src/%s.rs" % stem
    raise ValueError(rel)

def list_dir(rel, exts):
    out = []
    for n in sorted(os.listdir(os.path.join(UP, rel))):
        p = rel + "/" + n
        if os.path.isfile(os.path.join(UP, p)) and n.endswith(exts):
            out.append(p)
    return out

def all_candidates():
    """Every code-ish file in the in-scope directories (before exclusion)."""
    c = []
    c += list_dir("libtransmission", (".cc", ".h", ".mm", ".in", ".js", ".dox", ".txt"))
    c += list_dir("daemon", (".cc", ".h"))
    c += list_dir("utils", (".cc", ".h"))
    c += list_dir("tests/libtransmission", (".cc", ".h", ".cmd"))
    c += list_dir("tests/utils", (".cmake",))
    return c

def in_scope_files():
    files = []
    for p in all_candidates():
        if p in EXCLUDE:
            continue
        if p.endswith(".in") and p not in EXTRA_IN_SCOPE:
            continue
        files.append(p)
    return sorted(files)

def kind_of(rel):
    if rel in TEST_SUPPORT:
        return "test-support"
    if rel.startswith("tests/"):
        return "test"
    if rel.endswith((".h", ".h.in")):
        return "header"
    return "source"

INC_RE = re.compile(r'^\s*#\s*include\s*([<"])([^>"]+)[>"]')

def includes(rel):
    res = []
    for line in read_lines(os.path.join(UP, rel)):
        m = INC_RE.match(line)
        if m:
            res.append((m.group(1), m.group(2)))
    return res

def resolve(rel, inc, known):
    """Resolve an include string to an in-scope upstream path, or None."""
    d = os.path.dirname(rel)
    cands = [inc, d + "/" + inc, "libtransmission/" + inc]
    if inc.endswith(".h") and "version.h" == os.path.basename(inc):
        cands.append(inc + ".in")
    if os.path.basename(inc) == "version.h":
        cands.append(os.path.join(os.path.dirname(inc), "version.h.in"))
    for c in cands:
        c = os.path.normpath(c)
        if c in known:
            return c
    return None

# ---------------------------------------------------------------- survey
def survey():
    out = []
    P = out.append
    cand = all_candidates()
    def tot(files):
        return len(files), sum(count_lines(os.path.join(UP, f)) for f in files)
    lt_all = [f for f in cand if f.startswith("libtransmission/")]
    lt_cc = [f for f in lt_all if f.endswith(".cc")]
    lt_h = [f for f in lt_all if f.endswith(".h")]
    insc = in_scope_files()
    lt_in = [f for f in insc if f.startswith("libtransmission/")]
    lt_in_cc = [f for f in lt_in if f.endswith(".cc")]
    lt_in_h = [f for f in lt_in if f.endswith((".h", ".h.in"))]
    P("### libtransmission/ (files, lines)")
    P("| set | files | lines |")
    P("|---|---|---|")
    full = sorted(os.listdir(os.path.join(UP, "libtransmission")))
    P("| every entry in directory (incl. dotfile .clang-tidy) | %d | %d |" % (len(full), sum(count_lines(os.path.join(UP, "libtransmission", n)) for n in full)))
    P("| all .cc | %d | %d |" % tot(lt_cc))
    P("| all .h | %d | %d |" % tot(lt_h))
    P("| in scope .cc | %d | %d |" % tot(lt_in_cc))
    P("| in scope .h (+version.h.in) | %d | %d |" % tot(lt_in_h))
    P("| in scope total | %d | %d |" % tot(lt_in))
    P("")
    P("### other areas")
    P("| area | files | lines |")
    P("|---|---|---|")
    for name, pre, pred in [
        ("daemon (all code files)", "daemon/", lambda f: True),
        ("daemon in scope", "daemon/", lambda f: f in insc),
        ("utils in scope", "utils/", lambda f: f in insc),
        ("tests/libtransmission in scope .cc", "tests/libtransmission/", lambda f: f in insc and f.endswith(".cc")),
        ("tests/libtransmission in scope .h", "tests/libtransmission/", lambda f: f in insc and f.endswith(".h")),
        ("tests/libtransmission in scope total", "tests/libtransmission/", lambda f: f in insc),
        ("tests/utils in scope (driver script)", "tests/utils/", lambda f: f in insc),
    ]:
        fs = [f for f in cand if f.startswith(pre) and pred(f)]
        P("| %s | %d | %d |" % ((name,) + tot(fs)))
    tests_in = [f for f in insc if f.startswith("tests/")]
    P("| tests total in scope (libtransmission + utils) | %d | %d |" % tot(tests_in))
    P("| whole port scope | %d | %d |" % tot(insc))
    P("")
    P("### assets (reused byte-for-byte, not ported)")
    P("| dir | files | bytes |")
    P("|---|---|---|")
    for a in ("tests/libtransmission/assets", "tests/utils/assets"):
        n = b = 0
        for dp, dn, fn in os.walk(os.path.join(UP, a)):
            for x in fn:
                n += 1
                b += os.path.getsize(os.path.join(dp, x))
        P("| %s | %d | %d |" % (a, n, b))
    P("")
    P("### excluded files")
    P("| file | lines | reason |")
    P("|---|---|---|")
    for f in sorted(EXCLUDE):
        P("| %s | %d | %s |" % (f, count_lines(os.path.join(UP, f)), EXCLUDE[f]))
    P("")
    P("### largest in-scope files")
    P("| lines | file |")
    P("|---|---|")
    sized = sorted(((count_lines(os.path.join(UP, f)), f) for f in insc), key=lambda t: (-t[0], t[1]))
    for n, f in sized[:25]:
        P("| %d%s | %s |" % (n, " (>1500)" if n > SPLIT_THRESHOLD else "", f))
    P("")
    P("### C++-only library includes (in-scope files; excluded files shown separately)")
    P("| library | include lines (in scope) | files (in scope) | include lines in out-of-scope files |")
    P("|---|---|---|---|")
    excl_code = [f for f in cand if f in EXCLUDE and f.endswith((".cc", ".h", ".mm"))]
    for name, rx in THIRD_PARTY:
        r = re.compile(rx)
        n = fl = 0
        for f in insc:
            k = sum(1 for _, i in includes(f) if r.search(i))
            n += k
            fl += 1 if k else 0
        ne = sum(1 for f in excl_code for _, i in includes(f) if r.search(i))
        P("| %s | %d | %d | %d |" % (name, n, fl, ne))
    P("")
    P("### other non-std, non-libtransmission includes in scope")
    P("Angle/quoted includes that are not libtransmission, C++/C standard library, POSIX/Linux system headers, or PLAN §2 libraries.")
    known_rx = [re.compile(x) for _, x in THIRD_PARTY] + [re.compile(x) for x in KNOWN_C_LIBS.values()]
    inscope_set = set(insc)
    unknown = {}
    for f in insc:
        for br, i in includes(f):
            if resolve(f, i, inscope_set) or any(r.search(i) for r in known_rx):
                continue
            if re.match(r"^[a-z_0-9]+$", i) or re.match(r"^c[a-z0-9]+$", i):
                continue  # std header
            if re.match(r"^(sys|netinet|arpa|linux|net)/", i) or i in POSIX_HDRS:
                continue
            unknown.setdefault(i, set()).add(f)
    P("| include | files |")
    P("|---|---|")
    for i in sorted(unknown):
        P("| `%s` | %s |" % (i, ", ".join(sorted(unknown[i])[:6]) + (" ..." if len(unknown[i]) > 6 else "")))
    P("")
    P("sigslot: no `sigslot` include or third-party directory exists in 4.1.4; signals are provided by the in-tree `libtransmission/observable.h`, included by %d in-scope files (it is ported as an ordinary module)." % sum(1 for f in insc if any(i.endswith("observable.h") for _, i in includes(f))))
    P("")
    P("### PLAN §2 kept C libraries used by in-scope code")
    P("| library | include lines |")
    P("|---|---|")
    for name, rx in sorted(KNOWN_C_LIBS.items()):
        r = re.compile(rx)
        n = sum(1 for f in insc for _, i in includes(f) if r.search(i))
        P("| %s | %d |" % (name, n))
    print("\n".join(out))

POSIX_HDRS = {"unistd.h", "fcntl.h", "netdb.h", "pwd.h", "syslog.h", "paths.h", "dirent.h", "libgen.h",
              "poll.h", "signal.h", "time.h", "stdio.h", "stdint.h", "stddef.h", "stdbool.h", "stdlib.h",
              "string.h", "errno.h", "limits.h", "locale.h", "math.h", "ctype.h", "assert.h", "inttypes.h",
              "iconv.h", "langinfo.h", "grp.h", "ifaddrs.h", "sys/types.h", "mntent.h", "quota.h",
              "xfs/xqm.h", "xfs/xfs.h", "stdarg.h", "regex.h", "pthread.h", "sched.h", "wchar.h"}

# ---------------------------------------------------------------- graph
class Mod:
    def __init__(self, rs):
        self.rs = rs
        self.files = []
        self.deps = set()    # all include edges (header + source files)
        self.ideps = set()   # interface edges: from the module's headers (or its sources if it has no header)
        self.is_test = False
        self.lines = 0
    @property
    def name(self):
        return os.path.basename(self.rs)[:-3] if not self.is_test else "tests::" + os.path.basename(self.rs)[:-3]

def build():
    files = in_scope_files()
    known = set(files)
    mods = {}
    f2m = {}
    for f in files:
        rs = rs_path(f)
        m = mods.setdefault(rs, Mod(rs))
        m.files.append(f)
        m.is_test = f.startswith("tests/")
        m.lines += count_lines(os.path.join(UP, f))
        f2m[f] = rs
    unresolved = {}
    for f in files:
        for br, inc in includes(f):
            r = resolve(f, inc, known)
            if r is None:
                continue
            if f2m[r] != f2m[f]:
                mods[f2m[f]].deps.add(f2m[r])
    for m in mods.values():
        m.files.sort()
        hdrs = [f for f in m.files if f.endswith((".h", ".h.in"))]
        src = hdrs if hdrs else m.files
        for f in src:
            for br, inc in includes(f):
                r = resolve(f, inc, known)
                if r is not None and f2m[r] != m.rs:
                    m.ideps.add(f2m[r])
    return files, mods, f2m

def tarjan(nodes, edges):
    """Iterative Tarjan. nodes sorted list; edges: node -> sorted list."""
    index = {}
    low = {}
    onst = set()
    stack = []
    comps = []
    counter = [0]
    for root in nodes:
        if root in index:
            continue
        work = [(root, 0)]
        while work:
            v, i = work.pop()
            if i == 0:
                index[v] = low[v] = counter[0]
                counter[0] += 1
                stack.append(v)
                onst.add(v)
            recurse = False
            es = edges[v]
            while i < len(es):
                w = es[i]
                i += 1
                if w not in index:
                    work.append((v, i))
                    work.append((w, 0))
                    recurse = True
                    break
                elif w in onst:
                    low[v] = min(low[v], index[w])
            if recurse:
                continue
            if low[v] == index[v]:
                comp = []
                while True:
                    w = stack.pop()
                    onst.discard(w)
                    comp.append(w)
                    if w == v:
                        break
                comps.append(sorted(comp))
            if work:
                u = work[-1][0]
                low[u] = min(low[u], low[v])
    return comps

def short(rs):
    p = rs.replace("crates/", "").replace("/src/", "/")
    return p[:-3]

PROGRESS = ["translated", "line_checked", "compiles", "tests_pass", "reviewed"]


# test waves: resolved over test-to-test deps (HK12-B25); module level so tools/depgraph/test_assign.py can call it
def assign(dep_of, ncomps, ncid, ncdeps, nlevel, plan, names, mods):
    cw = {}
    for i in sorted(range(len(ncomps)), key=lambda i: (nlevel[i], i)):
        c = ncomps[i]
        ps = [plan[n] for n in c if n in plan]
        base = max(ps) if ps else 1
        dep = max((cw[j] for j in ncdeps[i]), default=1)
        cw[i] = max(base, dep)
    w = {n: cw[ncid[n]] for n in names}
    # test waves (HK12-B25): least fixpoint of wave = max(waves of test deps), from the non-test
    # waves. Order-independent, also across test-to-test cycles (the old memoised walk cached a
    # cycle member computed while its partner was still open, so the result depended on name order).
    for n in names:
        if mods[n].is_test:
            w[n] = 1
    changed = True
    while changed:
        changed = False
        for n in names:
            if mods[n].is_test:
                v = max([w[d] for d in dep_of[n]] or [1])
                if v != w[n]:
                    w[n] = v
                    changed = True
    return w


def graph():
    # HK12-B24: graph rewrites LEDGER.csv from scratch; refuse if it holds progress unless --force
    lp = os.path.join(ROOT, "LEDGER.csv")
    if os.path.isfile(lp) and "--force" not in sys.argv:
        with open(lp, newline="") as f:
            old = list(csv.DictReader(f))
        done = sum(1 for r in old if any(r.get(c) == "yes" for c in PROGRESS))
        if done:
            sys.exit("refusing to rewrite LEDGER.csv: %d rows carry progress (yes); rerun with --force to reset them" % done)
    files, mods, f2m = build()
    names = sorted(mods)
    edges = {n: sorted(mods[n].deps) for n in names}
    comps = tarjan(names, edges)
    comps.sort(key=lambda c: c[0])
    cid = {}
    for i, c in enumerate(comps):
        for n in c:
            cid[n] = i
    cdeps = {i: set() for i in range(len(comps))}
    for n in names:
        for d in edges[n]:
            if cid[d] != cid[n]:
                cdeps[cid[n]].add(cid[d])
    # topological levels of condensed DAG (level 0 = no deps)
    level = {}
    def lv(i):
        if i in level:
            return level[i]
        level[i] = 0  # DAG: no cycles, safe
        level[i] = 1 + max((lv(j) for j in cdeps[i]), default=-1)
        return level[i]
    sys.setrecursionlimit(10000)
    for i in range(len(comps)):
        lv(i)
    # ---- waves
    # Strict rule (all include edges): wave = max(PLAN wave, waves of dependencies); SCC shares max.
    # Recommended rule (interface edges only): same rule on the interface graph, which is acyclic.
    plan = {}
    unplanned = []
    for n in names:
        if mods[n].is_test:
            continue
        stem = os.path.basename(n)[:-3]
        if stem in PLAN_WAVE:
            plan[n] = PLAN_WAVE[stem]
        else:
            unplanned.append(n)
    if unplanned:
        sys.exit("modules missing from PLAN_WAVE: " + ", ".join(unplanned))


    wave_strict = assign(edges, comps, cid, cdeps, level, plan, names, mods)
    # interface graph
    iedges = {n: sorted(mods[n].ideps) for n in names}
    icomps = tarjan(names, iedges)
    icomps.sort(key=lambda c: c[0])
    icid = {n: i for i, c in enumerate(icomps) for n in c}
    icdeps = {i: set() for i in range(len(icomps))}
    for n in names:
        for d in iedges[n]:
            if icid[d] != icid[n]:
                icdeps[icid[n]].add(icid[d])
    ilevel = {}
    def ilv(i):
        if i in ilevel:
            return ilevel[i]
        ilevel[i] = 0
        ilevel[i] = 1 + max((ilv(j) for j in icdeps[i]), default=-1)
        return ilevel[i]
    for i in range(len(icomps)):
        ilv(i)
    wave = assign(iedges, icomps, icid, icdeps, ilevel, plan, names, mods)
    ibig = [c for c in icomps if len(c) > 1]
    raised = [(n, plan[n], wave[n]) for n in names if n in plan and wave[n] != plan[n]]
    # forward references: full-graph edges (not interface edges) pointing to a later wave
    fwd = []
    for n in names:
        if mods[n].is_test:
            continue
        for d in edges[n]:
            if wave[d] > wave[n]:
                fwd.append((n, d))

    # ---- write dot
    dot = ["digraph deps {", "  rankdir=LR;", "  node [shape=box, fontsize=10];"]
    colors = {1: "#cfe8ff", 2: "#d4f3d0", 3: "#fff3b0", 4: "#ffd9b0", 5: "#f5c2e0"}
    for w in range(1, 6):
        dot.append("  subgraph cluster_w%d { label=\"wave %d\"; style=dashed;" % (w, w))
        for n in names:
            if wave[n] == w and not mods[n].is_test:
                dot.append("    \"%s\" [style=filled, fillcolor=\"%s\"];" % (short(n), colors[w]))
        dot.append("  }")
    dot.append("  // test modules (not clustered)")
    for n in names:
        if mods[n].is_test:
            dot.append("  \"%s\" [shape=note, fillcolor=\"%s\", style=filled];" % (short(n), colors[wave[n]]))
    for n in names:
        for d in edges[n]:
            dot.append("  \"%s\" -> \"%s\"%s;" % (short(n), short(d), " [color=red]" if cid[n] == cid[d] else ""))
    dot.append("}")
    with open(os.path.join(ROOT, "docs/depgraph.dot"), "w") as f:
        f.write("\n".join(dot) + "\n")

    # ---- DEPGRAPH.md
    md = []
    A = md.append
    nonmods = [n for n in names if not mods[n].is_test]
    tmods = [n for n in names if mods[n].is_test]
    big = [c for c in comps if len(c) > 1]
    sl = lambda n: os.path.basename(n)[:-3]
    A("# Module dependency graph and wave assignment")
    A("")
    A("Generated by `python3 -I tools/depgraph/depgraph.py graph` from upstream 4.1.4 (`%s`). Do not edit by hand." % COMMIT)
    A("")
    A("Nodes are target `.rs` modules (D-012): each `.h`/`.cc` pair is one node. Edges come from local `#include`s of in-scope files (system, third-party and standard headers ignored; includes inside `#ifdef` branches count). Tests are nodes too.")
    A("")
    A("- Modules: %d source modules (%d files), %d test modules (%d files)" % (
        len(nonmods), sum(len(mods[n].files) for n in nonmods), len(tmods), sum(len(mods[n].files) for n in tmods)))
    A("- Full graph (all include edges): %d SCCs with more than one module; the biggest has %d modules / %d lines. Condensed DAG: %d components, %d topological levels." % (
        len(big), max(len(c) for c in big), sum(mods[n].lines for n in max(big, key=len)), len(comps), max(level.values()) + 1))
    A("- Interface graph (edges from a module's headers, or from its sources if it has no header): %d SCCs with more than one module." % len(ibig))
    A("")
    A("## Key finding: cycles live in the implementation files, not the headers")
    A("")
    A("In the full graph almost all of libtransmission collapses into one SCC (see below), because `.cc` files include headers of modules that in turn include them back (e.g. `utils.cc` -> `serializer.h`, `variant.cc` -> `api-compat.h`, `net.cc` -> `session.h`). Taken literally, the rule \"no module depends on a later wave; an SCC shares one wave\" would put the whole SCC in one wave, which makes waves meaningless (nothing could be compiled and tested before everything else).")
    A("")
    A("The graph of *interface* edges (what a module's headers include; the types and declarations that must exist before the module can be written) is acyclic. So waves are assigned on the interface graph, and the remaining implementation-level edges that point to a later wave are listed explicitly as **forward references** (section below). A translator of a module with forward references may call a later-wave module only through its already-translated header section (declarations); the body cannot be compiled and tested until that later wave exists, so the Phase 2 coordinator must handle them (translate headers of the whole SCC first, or compile the wave together with a stub-free `extern`-style forward declaration set). The strict full-graph assignment is also given for reference.")
    A("")
    A("## Waves (recommended; used by LEDGER.csv)")
    A("")
    def wave_table(wv):
        rows = []
        wt = {}
        for w in range(1, 6):
            s_ = [n for n in nonmods if wv[n] == w]
            t_ = [n for n in tmods if wv[n] == w]
            sl_ = sum(mods[n].lines for n in s_)
            tl_ = sum(mods[n].lines for n in t_)
            wt[w] = (len(s_), sl_, len(t_), tl_)
            rows.append("| %d | %d | %d | %d | %d | %d |" % (w, len(s_), sl_, len(t_), tl_, sl_ + tl_))
        rows.append("| all | %d | %d | %d | %d | %d |" % (len(nonmods), sum(v[1] for v in wt.values()), len(tmods),
            sum(v[3] for v in wt.values()), sum(v[1] + v[3] for v in wt.values())))
        return rows, wt
    A("| wave | source modules | source lines | test modules | test lines | total lines |")
    A("|---|---|---|---|---|---|")
    rows, wt = wave_table(wave)
    for r in rows:
        A(r)
    A("")
    fx = "crates/libtransmission/src/tests/test_fixtures.rs"
    alt = {n: max([wave[d] for d in edges[n] if d != fx] or [1]) for n in tmods}
    A("Information only: `test_fixtures.h` includes `torrent.h`/`session` types, so every test that includes it lands in wave 5 under the rule. Ignoring that one edge, the tests would fall in these waves (test count / lines): " + "; ".join(
        "W%d: %d / %d" % (w, sum(1 for n in tmods if alt[n] == w), sum(mods[n].lines for n in tmods if alt[n] == w)) for w in range(1, 6)) + ". The coordinator may translate such tests earlier if the fixtures they use are available (fixtures are split by class: Sandbox/SandboxedTest vs SessionTest).")
    A("")
    A("Method:")
    A("")
    A("1. Every non-test module starts at its PLAN wave (names listed in the PLAN table). Modules the PLAN table does not name (marked `*`) were placed by judgement next to their closest relatives.")
    A("2. Rule on the interface graph: wave = max(planned wave, wave of every interface dependency); modules of one SCC share the max (there are none in the interface graph). Waves only move later, never earlier, so the PLAN grouping is kept wherever the graph allows.")
    A("3. A test module goes in the wave of its latest dependency (all include edges of the test files, including test-fixtures).")
    A("")
    if raised:
        A("Modules moved later than the PLAN grouping:")
        A("")
        A("| module | PLAN wave | assigned wave | forcing interface dependency |")
        A("|---|---|---|---|")
        for n, p_, w in raised:
            why = ", ".join("%s (w%d)" % (short(d), wave[d]) for d in iedges[n] if wave[d] == w) or "-"
            A("| %s | %d | %d | %s |" % (short(n), p_, w, why))
    else:
        A("No module had to move versus the PLAN grouping.")
    A("")
    star = [n for n in nonmods if sl(n) in PLAN_STARRED]
    A("Placed by judgement (not named in the PLAN table), with their starting wave: " + ", ".join("%s (w%d)" % (sl(n), plan[n]) for n in star) + ".")
    A("")
    for w in range(1, 6):
        A("### Wave %d members" % w)
        A("")
        A("Source modules (`*` = not named in the PLAN table): " + (", ".join("%s%s" % (sl(n), "*" if sl(n) in PLAN_STARRED else "") for n in nonmods if wave[n] == w) or "none"))
        A("")
        A("Tests: " + (", ".join(sl(n) for n in tmods if wave[n] == w) or "none"))
        A("")
    A("## Forward references (implementation edges to a later wave)")
    A("")
    A("%d module-level edges go from a module to a module in a later wave (recommended assignment). These only occur through `.cc` includes." % len(fwd))
    A("")
    A("| from (wave) | to (wave) |")
    A("|---|---|")
    for n, d in sorted(fwd):
        A("| %s (W%d) | %s (W%d) |" % (short(n), wave[n], short(d), wave[d]))
    A("")
    A("## Strict assignment on the full graph (reference)")
    A("")
    A("Same rule on the full graph. Everything inside a non-trivial SCC shares one wave:")
    A("")
    A("| wave | source modules | source lines | test modules | test lines | total lines |")
    A("|---|---|---|---|---|---|")
    rows2, _ = wave_table(wave_strict)
    for r in rows2:
        A(r)
    A("")
    A("## Strongly connected components of the full graph (cycles)")
    A("")
    if not big:
        A("None.")
    for k, c in enumerate(big, 1):
        A("### SCC %d (%d modules, %d lines)" % (k, len(c), sum(mods[n].lines for n in c)))
        A("")
        A("Edges listed are those that stay inside the SCC.")
        A("")
        for n in c:
            inside = [short(d) for d in edges[n] if cid[d] == cid[n]]
            A("- `%s` (W%d) -> %s" % (short(n), wave[n], ", ".join("`%s`" % x for x in inside)))
        A("")
    A("Interface-graph SCCs with more than one module: " + ("none." if not ibig else "; ".join("{" + ", ".join(short(n) for n in c) + "}" for c in ibig)))
    A("")
    A("## Topological levels (condensed DAG of the full graph)")
    A("")
    A("Level 0 has no in-scope dependencies. A multi-module component is shown as `{a, b, ...}`.")
    A("")
    for L in range(max(level.values()) + 1):
        items = []
        for i in range(len(comps)):
            if level[i] == L:
                c = comps[i]
                items.append(("{" + ", ".join(short(n) for n in c) + "}") if len(c) > 1 else short(c[0]))
        A("- **L%d** (%d): %s" % (L, len(items), ", ".join(items)))
    A("")
    A("## Topological levels (interface graph)")
    A("")
    for L in range(max(ilevel.values()) + 1):
        items = [short(c[0]) for i, c in enumerate(icomps) if ilevel[i] == L and len(c) == 1]
        A("- **L%d** (%d): %s" % (L, len(items), ", ".join(items)))
    A("")
    A("## Per-module detail")
    A("")
    A("`wave` is the recommended wave. Deps are direct module dependencies from all include edges, with their wave `(W<n>)`; a trailing `^` marks a forward reference (dependency in a later wave).")
    A("")
    A("| module | wave | lines | files | direct deps |")
    A("|---|---|---|---|---|")
    for n in names:
        m = mods[n]
        deps = ", ".join("%s(W%d)%s" % (short(d), wave[d], "^" if wave[d] > wave[n] else "") for d in edges[n]) or "-"
        A("| `%s` | %d | %d | %s | %s |" % (short(n), wave[n], m.lines,
            ", ".join(os.path.basename(f) for f in m.files), deps))
    with open(os.path.join(ROOT, "DEPGRAPH.md"), "w") as f:
        f.write("\n".join(md) + "\n")

    # ---- LEDGER.csv
    cols = "upstream_path,kind,rs_path,lines,upstream_commit,wave,split_parts,owner,translated,line_checked,compiles,tests_pass,reviewed,notes".split(",")
    with open(os.path.join(ROOT, "LEDGER.csv"), "w", newline="") as f:
        w = csv.writer(f, lineterminator="\n")
        w.writerow(cols)
        for u in files:
            n = f2m[u]
            ln = count_lines(os.path.join(UP, u))
            parts = 1 if ln <= SPLIT_THRESHOLD else -(-ln // SPLIT_UNIT)
            notes = NOTES.get(u, "")
            if len(mods[n].files) > 1 and not notes:
                pass
            if parts > 1:
                notes = (notes + "; " if notes else "") + "split at function boundaries (>%d lines)" % SPLIT_THRESHOLD
            if u.endswith(".cc") and any(o.endswith(".h") and stem_of(o) == stem_of(u) and o.rsplit("/", 1)[0] == u.rsplit("/", 1)[0] for o in mods[n].files):
                notes = (notes + "; " if notes else "") + "source section after header section in same .rs (D-005)"
            w.writerow([u, kind_of(u), n, ln, COMMIT, wave[n], parts, "", "no", "no", "no", "no", "no", notes])
    print("modules=%d tests=%d sccs>1=%d isccs>1=%d levels=%d files=%d fwd=%d" % (len(nonmods), len(tmods), len(big), len(ibig), max(level.values()) + 1, len(files), len(fwd)))
    for ww in range(1, 6):
        print("wave", ww, wt[ww])

def main():
    head = subprocess.run(["git", "-C", UP, "rev-parse", "HEAD"], capture_output=True, text=True).stdout.strip()
    if head != COMMIT:
        sys.exit("upstream HEAD %s != pinned %s" % (head, COMMIT))
    cmd = sys.argv[1] if len(sys.argv) > 1 else ""
    if cmd == "survey":
        survey()
    elif cmd == "graph":
        graph()
    else:
        sys.exit(__doc__)

if __name__ == "__main__":
    main()
