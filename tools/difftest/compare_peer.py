#!/usr/bin/env python3
"""Compare C++ and Rust difftest-peer outputs (U9b) and write a summary with difference classes.

Usage: compare_peer.py <corpus-dir> <out-dir> <log-file> [--examples N]
Expects <out-dir>/<mode>.cpp.out and <mode>.rs.out per mode (and optionally <mode>.rsdbg.out for the
Rust debug profile). A record is a block "== name ... END" of "TAG value" lines (a tag may repeat). A
difference class is (mode, C++ status, Rust status, sorted set of differing tags).
"""
import os
import re
import sys
from collections import OrderedDict

MODES = ['compact', 'bitfield', 'clientid', 'mse', 'announce', 'scrape', 'msgs', 'handshake']


def case_names(cdir, mode):
    """Input names of a mode; dot-files (e.g. .DS_Store) are not inputs."""
    return [n for n in os.listdir(os.path.join(cdir, mode)) if not n.startswith('.')]


def load(path):
    recs = OrderedDict()
    cur = None
    if not os.path.exists(path):
        return recs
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


def mix(mode, rec):
    """Coarse outcome label of a record, to show the corpus is not trivially all one outcome."""
    st = rec.get('STATUS', ['?'])[0].split(' ')[0]
    if st != 'OK':
        return st
    if mode == 'handshake':
        r = rec.get('RESULT', ['?'])[0]
        if r.startswith('pending'):
            return 'pending'
        return 'connected' if 'connected=1' in r else 'rejected'
    if mode == 'msgs':
        errs = [e for e in rec.get('EVENT', []) if e.startswith('type=14 ')]
        return 'peer-error' if errs else 'ok'
    if mode == 'scrape':
        return 'failure' if re.search(r' ERR \S', rec.get('CONNECT', [''])[0]) else 'ok'
    if mode == 'announce':
        return 'failure' if rec.get('ERR', ['']) != [''] else 'ok'
    if mode == 'compact':
        return 'peers' if rec.get('N', ['0'])[0] != '0' else 'none'
    return 'ok'


# Known class-A finding (see docs/phase4/U9b-peer-msgs.md, A1): the LTEP handshake `v` value is a dangling
# view in the Rust port, so its bytes are garbage. Masked here so that the rest of OUT stays comparable.
V_RE = re.compile(r'313a7631383a[0-9a-f]{36}')
V_MASKED = {'n': 0}


def mask_v(rec):
    if rec is None or 'OUT' not in rec:
        return rec
    new = OrderedDict(rec)
    new['OUT'] = [V_RE.sub('313a7631383a<v>', x) for x in rec['OUT']]
    return new


def label(rec):
    return rec.get('STATUS', ['MISSING'])[0].split(' ')[0] if rec is not None else 'MISSING'


def compare(cdir, odir, ext, nex):
    head = ['mode       inputs   agree   differ  rust_crash  cpp_crash  classes   cpp outcome mix']
    lines = []
    for mode in MODES:
        a = load(os.path.join(odir, mode + '.cpp.out'))
        b = load(os.path.join(odir, mode + '.' + ext + '.out'))
        classes = OrderedDict()
        agree = differ = rs_crash = cpp_crash = 0
        mixes = {}
        # every input, including one with no record on either side (a missing side is MISSING)
        names = sorted(set(a) | set(b) | set(case_names(cdir, mode)))
        for name in names:
            ra, rb = a.get(name), b.get(name)
            mixes[mix(mode, ra or {})] = mixes.get(mix(mode, ra or {}), 0) + 1
            if label(rb) in ('CRASH', 'PANIC'):
                rs_crash += 1
            if label(ra) in ('CRASH', 'PANIC'):
                cpp_crash += 1
            if ra != rb and mask_v(ra) == mask_v(rb):
                V_MASKED['n'] += 1
                ra, rb = mask_v(ra), mask_v(rb)
            if ra == rb:
                agree += 1
                continue
            differ += 1
            ea, eb = ra or {}, rb or {}
            fields = sorted(k for k in set(ea) | set(eb) if ea.get(k) != eb.get(k))
            key = (label(ra), label(rb), tuple(fields))
            classes.setdefault(key, []).append((name, ra, rb))
        head.append('%-9s %7d %7d %8d %11d %10d %8d   %s' % (mode, len(names), agree, differ, rs_crash, cpp_crash, len(classes), ' '.join('%s=%d' % kv for kv in sorted(mixes.items()))))
        lines.append('=' * 78)
        lines.append('MODE %s: inputs=%d agree=%d differ=%d rust_crash_or_panic=%d cpp_crash_or_panic=%d classes=%d' % (mode, len(names), agree, differ, rs_crash, cpp_crash, len(classes)))
        for n, (key, items) in enumerate(sorted(classes.items(), key=lambda kv: -len(kv[1]))):
            lines.append('-' * 78)
            lines.append('CLASS %s-%d: count=%d cpp=%s rust=%s fields=%s' % (mode, n + 1, len(items), key[0], key[1], ','.join(key[2])))
            items.sort(key=lambda it: len(open(os.path.join(cdir, mode, it[0]), 'rb').read()))
            for name, ra, rb in items[:nex]:
                data = open(os.path.join(cdir, mode, name), 'rb').read()
                lines.append('  example %s/%s (%d bytes)%s' % (mode, name, len(data), '' if len(data) > 200 else ' input=' + data.hex()))
                ea, eb = ra or {}, rb or {}
                for k in sorted(set(ea) | set(eb)):
                    if ea.get(k) != eb.get(k):
                        va = ' | '.join(ea.get(k, ['<absent>']))
                        vb = ' | '.join(eb.get(k, ['<absent>']))
                        lines.append('    %s cpp : %s' % (k, va[:300]))
                        lines.append('    %s rust: %s' % (k, vb[:300]))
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
    head, lines = compare(cdir, odir, 'rs', nex)
    head = ['C++ reference (rusty-transmission/reference:4.1.4, -DNDEBUG) vs Rust release', ''] + head
    head.append('')
    head.append('records counted as agreeing only after masking the LTEP `v` value (finding A1, dangling view in the Rust port): %d' % V_MASKED['n'])
    if any(os.path.exists(os.path.join(odir, m + '.rsdbg.out')) for m in MODES):
        lines.append('=' * 78)
        lines.append('RUST DEBUG PROFILE vs RUST RELEASE (assertions / overflow checks; not a C++ comparison)')
        for mode in MODES:
            rel = load(os.path.join(odir, mode + '.rs.out'))
            dbg = load(os.path.join(odir, mode + '.rsdbg.out'))
            if not dbg:
                continue
            diffs = [n for n in rel if dbg.get(n) != rel[n]]
            lines.append('MODE %s: inputs=%d debug_differs_from_release=%d' % (mode, len(rel), len(diffs)))
            by = OrderedDict()
            for n in diffs:
                d = dbg.get(n)
                pm = d.get('PANICMSG', [''])[0] if d else ''
                by.setdefault((label(d), pm[:160]), []).append(n)
            for (st, pm), names in sorted(by.items(), key=lambda kv: -len(kv[1])):
                data = open(os.path.join(cdir, mode, names[0]), 'rb').read()
                lines.append('  debug status=%s count=%d %s' % (st, len(names), pm))
                lines.append('    example %s/%s (%d bytes)%s' % (mode, names[0], len(data), '' if len(data) > 200 else ' input=' + data.hex()))
        head.append('')
        counts = []
        for m in MODES:
            if os.path.exists(os.path.join(odir, m + '.rsdbg.out')):
                rel = load(os.path.join(odir, m + '.rs.out'))
                dbg = load(os.path.join(odir, m + '.rsdbg.out'))
                counts.append('%s=%d/%d' % (m, sum(1 for n, r in rel.items() if dbg.get(n) != r), len(rel)))
        head.append('rust debug profile differs from release: ' + ', '.join(counts))
    with open(log, 'w') as f:
        f.write('\n'.join(head + [''] + lines) + '\n')
    print('\n'.join(head))


if __name__ == '__main__':
    main()
