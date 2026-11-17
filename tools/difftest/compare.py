#!/usr/bin/env python3
"""Compare C++ and Rust difftest outputs and write a summary with difference classes.

Usage: compare.py <corpus-dir> <out-dir> <log-file> [--examples N]
Expects <out-dir>/<mode>.cpp.out and <mode>.rs.out per mode. A record is a block
"== name ... END" of "FIELD value" lines. A difference class is
(mode, C++ status, Rust status, sorted set of differing fields [, normalised message]).
"""
import os
import re
import sys
from collections import OrderedDict

MODES = ['benc', 'json', 'metainfo', 'magnet']


def case_names(cdir, mode):
    """Input names of a mode; dot-files (e.g. .DS_Store) are not inputs."""
    return [n for n in os.listdir(os.path.join(cdir, mode)) if not n.startswith('.')]


def load(path):
    recs = OrderedDict()
    cur = None
    for line in open(path, 'rb').read().split(b'\n'):
        line = line.decode('latin-1')
        if line.startswith('== '):
            cur = OrderedDict()
            recs[line[3:]] = cur
        elif line == 'END' or cur is None or line == '':
            continue
        else:
            k, _, v = line.partition(' ')
            cur.setdefault(k, []).append(v)
    return recs


def norm_msg(m):
    m = re.sub(r'\\x[0-9a-f]{2}', 'X', m)
    m = re.sub(r"'[^']*'", "'T'", m)
    m = re.sub(r'\d+', 'N', m)
    return m[:100]


def compare_variant(cdir, odir, ext, title, nex):
    lines = ['#' * 78, '# ' + title, '#' * 78]
    summary = []
    for mode in MODES:
        a = load(os.path.join(odir, mode + '.' + ext + '.out'))
        b = load(os.path.join(odir, mode + '.rs.out'))
        classes = OrderedDict()
        agree = differ = rs_crash = cpp_crash = 0
        # every input, including one with no record on either side (a missing side is MISSING)
        names = sorted(set(a) | set(b) | set(case_names(cdir, mode)))
        for name in names:
            ra, rb = a.get(name), b.get(name)
            sa = ra.get('STATUS', ['?'])[0] if ra is not None else 'MISSING'
            sb = rb.get('STATUS', ['MISSING'])[0] if rb is not None else 'MISSING'
            if sb.startswith(('CRASH', 'PANIC')):
                rs_crash += 1
            if sa.startswith(('CRASH', 'PANIC')):
                cpp_crash += 1
            if ra == rb:
                agree += 1
                continue
            differ += 1
            ea, eb = ra or {}, rb or {}
            fields = sorted(k for k in set(ea) | set(eb) if ea.get(k) != eb.get(k))
            key = (sa.split(' ')[0], sb.split(' ')[0], tuple(fields))
            if fields == ['ERRMSG']:
                key += (norm_msg(ea.get('ERRMSG', ['<absent>'])[0]) + ' => ' + norm_msg(eb.get('ERRMSG', ['<absent>'])[0]),)
            if 'ERRCODE' in fields and sa == sb == 'ERR':
                key += ('code %s vs %s' % (ea.get('ERRCODE', ['<absent>'])[0], eb.get('ERRCODE', ['<absent>'])[0]),)
            classes.setdefault(key, []).append((name, ra, rb))
        summary.append((mode, len(names), agree, differ, rs_crash, cpp_crash, len(classes)))
        lines.append('=' * 78)
        lines.append('MODE %s: inputs=%d agree=%d differ=%d rust_crash_or_panic=%d cpp_crash_or_panic=%d classes=%d' %
                     (mode, len(names), agree, differ, rs_crash, cpp_crash, len(classes)))
        for n, (key, items) in enumerate(sorted(classes.items(), key=lambda kv: -len(kv[1]))):
            lines.append('-' * 78)
            lines.append('CLASS %s-%d: count=%d cpp=%s rust=%s fields=%s %s' % (mode, n + 1, len(items), key[0], key[1], ','.join(key[2]), ' '.join(key[3:])))
            items.sort(key=lambda it: len(open(os.path.join(cdir, mode, it[0]), 'rb').read()))
            for name, ra, rb in items[:nex]:
                data = open(os.path.join(cdir, mode, name), 'rb').read()
                lines.append('  example %s/%s (%d bytes)%s' % (mode, name, len(data), '' if len(data) > 300 else ' input=' + repr(data)))
                ea, eb = ra or {}, rb or {}
                for k in sorted(set(ea) | set(eb)):
                    if ea.get(k) != eb.get(k):
                        va = ' | '.join(ea.get(k, ['<absent>']))
                        vb = ' | '.join(eb.get(k, ['<absent>']))
                        lines.append('    %s cpp : %s' % (k, va[:300]))
                        lines.append('    %s rust: %s' % (k, vb[:300]))
    head = [title, 'mode       inputs   agree   differ  rust_crash  cpp_crash  classes']
    for m, n, ag, d, rc, cc, k in summary:
        head.append('%-9s %7d %7d %8d %11d %10d %8d' % (m, n, ag, d, rc, cc, k))
    return head, lines


def main():
    cdir, odir, log = sys.argv[1:4]
    nex = int(sys.argv[sys.argv.index('--examples') + 1]) if '--examples' in sys.argv else 3
    # a lost corpus must not read as 0 inputs and pass: log an ERROR line and exit 1 (as compare_lib B33)
    missing = [m for m in MODES if not os.path.isdir(os.path.join(cdir, m))]
    if missing:
        msg = ['ERROR: case dir missing: ' + os.path.join(cdir, m) for m in missing]
        with open(log, 'w') as f:
            f.write('\n'.join(msg) + '\n')
        print('\n'.join(msg))
        sys.exit(1)
    head, lines = [], []
    variants = [('cpp', 'STOCK reference build (rusty-transmission/reference:4.1.4) vs Rust release')]
    if os.path.exists(os.path.join(odir, 'benc.cppnofma.out')):
        variants.append(('cppnofma', 'reference with variant-json.cc rebuilt -ffp-contract=off vs Rust release'))
    for ext, title in variants:
        h, l = compare_variant(cdir, odir, ext, title, nex)
        head += h + ['']
        lines += l
    # secondary: Rust debug profile (TR_ASSERT and overflow checks on) vs Rust release
    lines.append('=' * 78)
    lines.append('RUST DEBUG PROFILE vs RUST RELEASE (assertions / overflow checks only; not a C++ comparison)')
    dbg_summary = []
    for mode in MODES:
        p = os.path.join(odir, mode + '.rsdbg.out')
        if not os.path.exists(p):
            continue
        rel = load(os.path.join(odir, mode + '.rs.out'))
        dbg = load(p)
        diffs = [n for n in rel if dbg.get(n) != rel[n]]
        by = OrderedDict()
        for n in diffs:
            st = dbg[n].get('STATUS', ['?'])[0] if n in dbg else 'MISSING'
            pm = dbg[n].get('PANICMSG', [''])[0] if n in dbg else ''
            by.setdefault((st.split(' ')[0], norm_msg(pm)), []).append(n)
        dbg_summary.append((mode, len(rel), len(diffs)))
        lines.append('MODE %s: inputs=%d debug_differs_from_release=%d' % (mode, len(rel), len(diffs)))
        try:
            msgs = {}
            for ln in open(p + '.stderr', 'rb').read().decode('latin-1').split('\n'):
                if 'assertion failed' in ln or 'panicked' in ln or 'overflow' in ln:
                    msgs[ln[:200]] = msgs.get(ln[:200], 0) + 1
            for m_, c_ in sorted(msgs.items(), key=lambda kv: -kv[1]):
                lines.append('  stderr x%d: %s' % (c_, m_))
        except OSError:
            pass
        for (st, pm), names in sorted(by.items(), key=lambda kv: -len(kv[1])):
            ex = names[0]
            data = open(os.path.join(cdir, mode, ex), 'rb').read()
            lines.append('  debug status=%s count=%d %s' % (st, len(names), pm))
            lines.append('    example %s/%s (%d bytes)%s' % (mode, ex, len(data), '' if len(data) > 300 else ' input=' + repr(data)))
    head.append('')
    head.append('rust debug profile (asserts on) differs from rust release: ' + ', '.join('%s=%d/%d' % (m, d, n) for m, n, d in dbg_summary))
    with open(log, 'w') as f:
        f.write('\n'.join(head + [''] + lines) + '\n')
    print('\n'.join(head))


if __name__ == '__main__':
    main()
