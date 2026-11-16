"""Map every inventory file to a reviewer area (docs/audit/areas.md) and report per-area audit completion.
Usage: python3 docs/audit/area-status.py [--unassigned]"""
import csv, os, re, sys
here = os.path.dirname(os.path.abspath(__file__)); root = os.path.dirname(os.path.dirname(here))
areas = {}
for line in open(os.path.join(here, 'areas.md')):
    m = re.match(r'\| (A\d\d) [^|]*\| [^|]*\| (.*) \|$', line.strip())
    if not m or m.group(1) == 'A16': continue
    pats = []
    for item in [x.strip().strip('`') for x in m.group(2).replace('; plus', ',').split(',')]:
        item = item.split(' (')[0].strip('` ')
        if item.startswith(('crates/', 'tools/', 'docker/', 'scripts/', 'ci-logs/')):
            pats.append(item.replace('/**', '/').replace('*', ''))
        elif item.endswith('/**'): pats.append('crates/libtransmission/src/' + item[:-2])
        elif item.startswith('tests/'): pats.append('crates/libtransmission/src/' + item + '.rs')
        elif item: pats.append('crates/libtransmission/src/' + item + '.rs')
    areas[m.group(1)] = pats
def area_of(p):
    best = None
    for a, pats in areas.items():
        for q in pats:
            if p == q or (q.endswith('/') and p.startswith(q)) or (q.endswith('-') and p.startswith(q)) or p.startswith(q.rstrip('.rs')+'/') and False:
                if best is None or len(q) > best[1]: best = (a, len(q))
            elif q.startswith('crates/tr-') or q == 'crates/tr-':
                pass
    if best is None and p.startswith('crates/tr-'): return 'A15'
    if best is None and p.startswith('crates/libtransmission/tests/'): return 'A13'
    return best[0] if best else None
tasks = list(csv.DictReader(open(os.path.join(here, 'tasks.csv'))))
done_files = set()
for t in tasks:
    for o in t['outputs'].split(';'):
        if os.path.exists(os.path.join(root, o)): done_files.add(o)
inv = list(csv.DictReader(open(os.path.join(here, 'inventory.csv'))))
stat = {}; unassigned = []
for r in inv:
    a = area_of(r['path'])
    if a is None: unassigned.append(r['path']); continue
    outs = [o for t in tasks for o in t['outputs'].split(';') if o.startswith('docs/audit/files/' + r['path'] + '.') ]
    ok = outs and all(o in done_files for o in outs)
    s = stat.setdefault(a, [0, 0]); s[0] += 1; s[1] += bool(ok)
for a in sorted(stat): print(a, f"{stat[a][1]}/{stat[a][0]}", 'READY' if stat[a][0] == stat[a][1] else '')
print('unassigned', len(unassigned))
if '--unassigned' in sys.argv: print('\n'.join(unassigned))
