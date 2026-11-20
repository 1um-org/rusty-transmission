import sys,re,collections
sys.path.insert(0,'/private/tmp/claude-501/-Users-amartins-Desktop-1um-rusty-transmission/cf59c969-0bc0-433a-bddc-4fd43cb99450/scratchpad')
from norm import *
out=open('trace-A82-compare.log','w')
def P(s=''):
    print(s); out.write(s+'\n')
BW=re.compile(r'^bandwidth\.rs: (\d+ peers to go round-robin for (upload|download)|peer #\d+ of \d+ used \d+ bytes in this pass)$')
DEC=re.compile(r'(got Choke|got Unchoke|got peer msg|ut_pex is|pex: old IPv[46] peer count \d+, new peer count \d+, added \d+, dropped \d+$|sending .unchoke.|sending .choke.|purging peer ADDR because its is_disconnecting_ flag is set$|removing bad peer ADDR$|in tr_peerIo destructor$|Network is unreachable \(\d+\)$|marking peer|banned peer|peerIo not created)')
def cl(l):
    l=re.sub(r'^.*?(\w+\.rs):\d+:',r'\1:',l) if re.search(r'\w+\.rs:\d+:',l) else l
    l=re.sub(r'^\S*\d\d:\d\d:\d\d\.\d+\+\d+\] ','',l)
    return l.strip()
def get(path):
    r={}
    for t,ls in lines(path).items():
        bw=[];dec=[];frag=0
        for l in ls:
            l=cl(l)
            if BW.match(l): bw.append(re.sub(r'#\d+ of \d+ used \d+','#I of N used B',re.sub(r'^bandwidth.rs: \d+ peers','bandwidth.rs: N peers',l)))
            elif DEC.search(l): dec.append(l)
            else: frag+=1
        r[t]=(bw,dec,frag)
    return r
def coll(x):
    r=[]
    for l in x:
        if not r or r[-1]!=l: r.append(l)
    return r
res={}
for f in ('rw15','peer_mgr'):
    d={(s,n):get(f'trace-A82-raw-{s}-{f}-run{n}.log') for s in('base','head') for n in(1,2)}
    for (s,n),r in d.items():
        with open(f'trace-A82-extract-{s}-{f}-run{n}.log','w') as e:
            for t,(bw,dec,fr) in r.items():
                e.write('## '+t+f' (bandwidth {len(bw)}, decision-related {len(dec)}, fragments {fr})\n'); e.write('\n'.join(dec)+'\n')
    P(f'== filter {f}: tests base {len(d[("base",1)])} head {len(d[("head",1)])}')
    for t in sorted(set(x for r in d.values() for x in r)):
        sh=t.split('::')[-1]
        g=lambda k,i:d[k][t][i] if t in d[k] else None
        if g(('base',1),0) is None:
            P(f'{sh}: HEAD-ONLY decision lines h1/h2 {len(g(("head",1),1))}/{len(g(("head",2),1))}; seq-equal run1 vs run2 {g(("head",1),1)==g(("head",2),1)}; bandwidth lines {len(g(("head",1),0))}/{len(g(("head",2),0))}')
            continue
        D={k:g(k,1) for k in d}; B={k:g(k,0) for k in d}
        P(f'{sh}: decision lines b1/b2/h1/h2 {len(D[("base",1)])}/{len(D[("base",2)])}/{len(D[("head",1)])}/{len(D[("head",2)])}; '
          f'noise(run1 vs run2) base {D[("base",1)]!=D[("base",2)]} head {D[("head",1)]!=D[("head",2)]}; '
          f'base==head ordered: run1 {D[("base",1)]==D[("head",1)]} run2 {D[("base",2)]==D[("head",2)]}; '
          f'bandwidth lines b1/b2/h1/h2 {len(B[("base",1)])}/{len(B[("base",2)])}/{len(B[("head",1)])}/{len(B[("head",2)])}; bandwidth distinct-template sets equal {set(B[("base",1)])|set(B[("base",2)])==set(B[("head",1)])|set(B[("head",2)])}')
        if D[("base",1)]!=D[("head",1)] or D[("base",2)]!=D[("head",2)] or D[("base",1)]!=D[("base",2)] or D[("head",1)]!=D[("head",2)]:
            import difflib
            for a,b in ((('base',1),('base',2)),(('head',1),('head',2)),(('base',1),('head',1)),(('base',2),('head',2))):
                dd=list(difflib.unified_diff(D[a],D[b],f'{a}',f'{b}',lineterm='',n=0))
                if dd: P(f'   diff {a} vs {b}:'); [P('     '+x) for x in dd[2:]]

P(); P('== STREAM comparison, rw15a..rw15d (common) tests concatenated in run order (cross-test teardown bleed removed)')
d={(s,n):get(f'trace-A82-raw-{s}-rw15-run{n}.log') for s in('base','head') for n in(1,2)}
common=[t for t in d[('base',1)]]
def stream(k): return [x for t in common for x in d[k][t][1]]
def cnt(x): return collections.Counter(re.sub(r'^rw15\w-\w+: ','',re.sub(r'\d+','N',y)) for y in x)
S={k:stream(k) for k in d}
for k in S: P(f'{k}: decision lines {len(S[k])}')
for a,b in ((('base',1),('base',2)),(('head',1),('head',2)),(('base',1),('head',1)),(('base',2),('head',2)),(('base',1),('head',2)),(('base',2),('head',1))):
    P(f'{a} vs {b}: ordered-equal {S[a]==S[b]}; category-count-equal {cnt(S[a])==cnt(S[b])}')
P('categories (base1 / base2 / head1 / head2):')
for c in sorted(set().union(*[cnt(S[k]) for k in S])):
    P(f'  {cnt(S[("base",1)])[c]}/{cnt(S[("base",2)])[c]}/{cnt(S[("head",1)])[c]}/{cnt(S[("head",2)])[c]}  {c}')
# bandwidth templates
BWc={k:collections.Counter(x for t in common for x in d[k][t][0]) for k in d}
P('bandwidth line classes (timer driven, counts vary with wall clock): ')
for c in sorted(set().union(*BWc.values())): P(f'  {BWc[("base",1)][c]}/{BWc[("base",2)][c]}/{BWc[("head",1)][c]}/{BWc[("head",2)][c]}  {c}')
# non-ordered stream: ordered sequence excluding destructor lines
def nd(x): return [y for y in x if 'destructor' not in y]
for a,b in ((('base',1),('base',2)),(('head',1),('head',2)),(('base',1),('head',1)),(('base',2),('head',2))):
    P(f'without destructor lines: {a} vs {b} ordered-equal {nd(S[a])==nd(S[b])}')
