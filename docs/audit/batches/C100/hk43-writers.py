#!/usr/bin/env python3
# HK-43 mechanical list (C104-H43): every test-side call in crates/libtransmission/src (src/tests and inline #[cfg(test)]
# modules) that writes the process-global log level or queue flag, directly or through a session init / fixture, and whether
# crate::shim::gtest::global_state_lock() (BUG-69) is held there.
# Usage: python3 docs/audit/batches/C100/hk43-writers.py [repo root]   (exit 1 when an unlocked writer is found)
#
# Writers (production, crates/libtransmission/src): tr_logSetLevel, tr_logSetQueueEnabled (log.rs), apply_early_log_level,
# tr_sessionInit / tr_sessionInitWithRPCCallback (they call apply_early_log_level, initImpl_head -> tr_logSetQueueEnabled,
# setSettings(force) -> tr_logSetLevel), tr_session::setSettings / setSettings__2, tr_sessionSet (-> setSettings, writes the
# level when message-level changes). Step 1 is the grep (same regex, printed first). Step 2: each hit in test code is
# "locked" when a `global_state_lock()` binding precedes it in the same fn in an enclosing block; a hit in a non-#[test]
# helper fn is resolved through every call site of that helper in test code (transitively), so fixtures (SessionTest,
# rw19_start, log_begin, ...) are covered by name.
import os, re, subprocess, sys

ROOT = sys.argv[1] if len(sys.argv) > 1 else '.'
SRC = os.path.join(ROOT, 'crates/libtransmission/src')
WRITERS = r'\b(tr_logSetLevel|tr_logSetQueueEnabled|apply_early_log_level|tr_sessionInit|tr_sessionInitWithRPCCallback|setSettings|setSettings__2|tr_sessionSet)\s*\('
GREP = ['grep', '-rnE', r'\b(tr_logSetLevel|tr_logSetQueueEnabled|apply_early_log_level|tr_sessionInit|tr_sessionInitWithRPCCallback|setSettings|setSettings__2|tr_sessionSet)[[:space:]]*\(', SRC]
LOCK = re.compile(r'global_state_lock\(\)|LOG_TURN\.lock\(')   # LOG_TURN.lock() returns global_state_lock() (session.rs bug14 tests)
TEST_MACRO = re.compile(r'\b(TEST_F|TEST_P|TEST)!\s*\(\s*(\w+)\s*,\s*(\w+)')
GENERIC = {'new', 'default', 'drop', 'init', 'run', 'main'}


def strip(line):
    line = re.sub(r'//.*', '', line) if not line.lstrip().startswith('//') else ''
    line = re.sub(r"b?'(\\.|[^'\\])'", "''", line)
    return re.sub(r'b?"(\\.|[^"\\])*"', '""', line)


files = {}
for d, _, fs in os.walk(SRC):
    for f in fs:
        if f.endswith('.rs'):
            p = os.path.join(d, f)
            files[os.path.relpath(p, ROOT)] = open(p, encoding='utf-8', errors='replace').read().split('\n')

# per line: test region?, enclosing fn (name, start line, is_test), depth
info = {}
for rel, lines in files.items():
    in_tests_dir = '/src/tests/' in '/' + rel or rel.endswith('shim/gtest.rs')
    depth = 0
    test_mod_depths = []      # depths at which a cfg(test) module block opened
    fn_stack = []             # (name, start, is_test, depth_inside)
    pending_cfg_test = False
    pending_test_attr = False
    pending_fn = None
    rows = []
    for i, raw in enumerate(lines, 1):
        s = strip(raw)
        st = s.strip()
        if st.startswith('#[cfg(test)]') or st.startswith('#[cfg(all(test'):
            pending_cfg_test = True
        if re.match(r'#\[(test|tokio::test)\]', st):
            pending_test_attr = True
        m = re.search(r'\bfn\s+([A-Za-z_][A-Za-z0-9_]*)', s)
        tm = TEST_MACRO.search(s)
        if tm:  # gtest-shim test: the body is the closure; name Fixture.test
            pending_fn = ('%s.%s' % (tm.group(2), tm.group(3)), i, True)
            pending_test_attr = False
        elif m:
            pending_fn = (m.group(1), i, pending_test_attr)
            pending_test_attr = False
        mm = re.match(r'(pub(\([^)]*\))?\s+)?mod\s+\w+\s*\{', st)
        rows.append(None)
        for ch in s:
            if ch == '{':
                depth += 1
                if pending_fn is not None:
                    fn_stack.append((pending_fn[0], pending_fn[1], pending_fn[2], depth))
                    pending_fn = None
                elif mm and pending_cfg_test:
                    test_mod_depths.append(depth)
                    pending_cfg_test = False
                    mm = None
            elif ch == '}':
                while fn_stack and fn_stack[-1][3] == depth:
                    fn_stack.pop()
                while test_mod_depths and test_mod_depths[-1] == depth:
                    test_mod_depths.pop()
                depth -= 1
        if ';' in s and pending_fn is not None and '{' not in s:
            pending_fn = None  # declaration without body
        if st and not st.startswith('#') and not mm and not st.startswith('mod '):
            if pending_cfg_test and not st.startswith('#'):
                pending_cfg_test = False if not re.match(r'(pub\s+)?mod\b', st) else pending_cfg_test
        is_test_code = in_tests_dir or bool(test_mod_depths)
        rows[-1] = (is_test_code, fn_stack[-1][:3] if fn_stack else None, depth)
    info[rel] = rows


def lock_before(rel, ln, fn):
    """global_state_lock() bound in the same fn before line ln, in a block that still encloses ln."""
    lines, rows = files[rel], info[rel]
    if fn is None:
        return False
    tgt_depth = rows[ln - 1][2]
    for j in range(ln - 1, fn[1] - 1, -1):
        if is_lock_line(rel, strip(lines[j - 1])) and rows[j - 1][1] and rows[j - 1][1][:2] == fn[:2]:
            # the lock line's depth must be <= the minimum depth seen between it and ln
            # (depth at the START of the lock line: a closure opened on that line, e.g. start("x", &|map, _| {, does not count)
            mind = min(rows[k - 1][2] for k in range(j, ln + 1))
            if rows[j - 2][2] <= mind and 'drop(_' not in strip(lines[j - 1]):
                return True
    return False


# helpers that return the guard (rw18_regress.rs rw19_start, uns07r_regress.rs start): a call to one binds the lock in the
# caller. Private helpers count only in their own file.
LOCK_FNS = {}   # name -> home file, or None when pub
for rel, lines in files.items():
    for i, raw in enumerate(lines):
        m = re.search(r'\bfn\s+(\w+)\s*[(<]', strip(raw))
        if not m or m.group(1) in ('global_state_lock', 'lock'):  # LogTurn::lock is the LOG_TURN.lock( form above
            continue
        sig = ' '.join(strip(x) for x in lines[i:i + 6])
        sig = sig[:sig.index('{')] if '{' in sig else sig
        if 'MutexGuard' in sig and any('global_state_lock()' in x for x in lines[i:i + 8]):
            LOCK_FNS[m.group(1)] = None if re.search(r'\bpub\b', strip(raw)) else rel


def is_lock_line(rel, s):
    if LOCK.search(s):
        return True
    return any(re.search(r'(?<![A-Za-z0-9_.])%s\s*\(' % n, s) and not re.search(r'\bfn\s+%s\b' % n, s)
               for n, home in LOCK_FNS.items() if home in (None, rel))


# fixtures whose object holds the guard for the whole test (a field bound to global_state_lock() in __new)
LOCKED_FIXTURES = set()
for rel, lines in files.items():
    for i, raw in enumerate(lines):
        m = re.search(r'impl\s+Fixture\s+for\s+(\w+)', raw)
        if m and any('_global_state_lock:' in x for x in lines[i:i + 12]):
            LOCKED_FIXTURES.add(m.group(1))

hits = []
for rel, lines in files.items():
    for i, raw in enumerate(lines, 1):
        s = strip(raw)
        if re.search(WRITERS, s) and not re.search(r'\bfn\s+(' + WRITERS[3:].split(')')[0] + r')\b', s):
            hits.append((rel, i))

memo = {}


def callers(name, home, public):
    # a private (non-pub) helper is called only from its own file
    pat = re.compile(r'(?<![A-Za-z0-9_])' + re.escape(name) + r'\s*\(')
    out = []
    for rel, lines in files.items():
        if not public and rel != home:
            continue
        for i, raw in enumerate(lines, 1):
            s = strip(raw)
            if pat.search(s) and not re.search(r'\bfn\s+' + re.escape(name) + r'\b', s):
                out.append((rel, i))
    return out


def classify(rel, ln, seen):
    """-> (locked: bool, explanation)"""
    is_test, fn, _ = info[rel][ln - 1]
    if lock_before(rel, ln, fn):
        return True, 'lock held in %s' % (fn[0] if fn else '?')
    if fn and '.' in fn[0] and fn[0].split('.')[0] in LOCKED_FIXTURES:
        return True, 'fixture %s holds the lock for the test (field _global_state_lock)' % fn[0].split('.')[0]
    if fn is None:
        return False, 'not in a fn'
    if fn[2]:
        return False, 'UNLOCKED in #[test] %s' % fn[0]
    key = (rel, fn[0], fn[1])
    if key in memo:
        return memo[key]
    if key in seen or fn[0] in GENERIC:
        return False, 'helper %s: callers not resolved (recursion or generic name)' % fn[0]
    public = bool(re.search(r'\bpub\b', strip(files[rel][fn[1] - 1])))
    cs = [(r, l) for (r, l) in callers(fn[0], rel, public) if info[r][l - 1][0]]
    if not cs:
        res = (False, 'helper %s: no test-code caller found' % fn[0])
    else:
        sub = [(r, l, classify(r, l, seen | {key})) for (r, l) in cs]
        bad = [x for x in sub if not x[2][0]]
        res = (not bad, 'helper %s: %d test-code call site(s), %d unlocked%s' % (
            fn[0], len(sub), len(bad), ''.join('\n        unlocked caller %s:%d (%s)' % (r, l, c[1]) for r, l, c in bad)))
    memo[key] = res
    return res


print('lock forms: %s; guard-returning helpers: %s; lock-holding fixtures: %s' % (LOCK.pattern, sorted(LOCK_FNS.items(), key=str), sorted(LOCKED_FIXTURES)))
print('grep:', ' '.join("'%s'" % a if ' ' in a or '(' in a else a for a in GREP))
print('production writer sites (not test code) are skipped; test-code sites follow: file:line | fn | locked | how')
unlocked = 0
for rel, ln in sorted(hits):
    is_test, fn, _ = info[rel][ln - 1]
    if not is_test:
        continue
    ok, why = classify(rel, ln, frozenset())
    unlocked += not ok
    print('%s:%d | %s | %s | %s | %s' % (rel, ln, fn[0] if fn else '-', 'LOCKED' if ok else 'UNLOCKED', why,
                                         files[rel][ln - 1].strip()[:110]))
print('test-code writer sites: %d; unlocked: %d' % (sum(1 for r, l in hits if info[r][l - 1][0]), unlocked))
sys.exit(1 if unlocked else 0)
