#!/usr/bin/env python3
"""U11a: per-second requests / cancels / accepted blocks / duplicates of one torrent from a trace-level leecher log
(docs/phase4/U11-stall.md 3.3).  usage: trace_gaps.py <leech log> <torrent file name, e.g. L02.bin>"""
import re,collections,datetime,sys
def T(s): return datetime.datetime.strptime(s[:23],'%Y-%m-%dT%H:%M:%S.%f').timestamp()
f=sys.argv[1]; tor=sys.argv[2]
rx=re.compile(r'\[(\S+)\+0000\] trc '+re.escape(tor)+r' (\S+) \[Transmission 4.1.4\]: (.*) \(peer_msgs')
ev=[];t0=None
other=[]
for l in open(f,errors='replace'):
    m=rx.match(l)
    if not m: continue
    t,peer,msg=m.groups(); t=T(t)
    if t0 is None: t0=t
    mm=re.match(r"sending '(request|cancel)' (\d+) (\d+) (\d+)",msg)
    if mm:
        k,p,o,n=mm.groups(); b=(int(p)*2097152+int(o))//16384; ev.append((t-t0,peer,k,b)); continue
    mm=re.match(r"got block (\d+)",msg)
    if mm: ev.append((t-t0,peer,'got',int(mm.group(1)))); continue
    mm=re.match(r"got completed block (\d+)",msg)
    if mm: ev.append((t-t0,peer,'dup',int(mm.group(1)))); continue
    if re.match(r"got peer msg '(choke|unchoke|fext-reject|interested|not-interested|have|fext-have-all|fext-have-none|bitfield|ltep)",msg) or 'got Choke' in msg or 'got Unchoke' in msg:
        other.append((t-t0,peer,msg[:60]))
per=collections.defaultdict(collections.Counter)
for t,peer,k,b in ev: per[int(t)][k]+=1
print('sec: req/cancel/got/dup')
print(' '.join('%d:%d/%d/%d/%d'%(s,c['request'],c['cancel'],c['got'],c['dup']) for s,c in sorted(per.items())))
print('OTHER msgs (non-piece):')
for o in other[-30:]: print(round(o[0],1),o[1][-9:],o[2])
