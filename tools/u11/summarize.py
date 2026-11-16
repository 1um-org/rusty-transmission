#!/usr/bin/env python3
"""U11a: tables of the reproducer projects (docs/phase4/U11-stall.md section 3): per-run durations and no-progress gaps from
target/u11/<project>/out/<project>-driver.log. Run from anywhere; python3 tools/u11/summarize.py"""
import os
import re,os,statistics
root=os.path.join(os.path.dirname(os.path.abspath(__file__)), '..', '..', 'target', 'u11')
def load(p):
    L=open(f'{root}/{p}/out/{p}-driver.log').read()
    return [(float(a),float(b)) for a,b in re.findall(r'RUN-OK \S+ run \d+ ([\d.]+)s maxgap=([\d.]+)s',L)] , len(re.findall(r' STALL \S+ run',L))
def q(a,f): 
    a=sorted(a); return a[min(len(a)-1,int(len(a)*f))]
print('| project | what | runs | median s | p90 s | max s | runs >60 s | runs >100 s | max no-progress gap s | gaps >=25 s |')
print('|---|---|---|---|---|---|---|---|---|---|')
for p,w in (('u11x1','Rust HEAD, uTP, alt-speed 6000 KB/s fixed on'),('u11x2','C++ 4.1.4 reference, same'),('u11x5','Rust HEAD + experimental utp_read_drained in the pulse path, same'),('u11x3','Rust HEAD with RequestTimeoutSecs 100 (experiment), same'),('u11z','Rust HEAD, TCP only (uTP off), alt-speed fixed on'),('u11y','C++ reference, TCP only, alt-speed fixed on'),('u11t','Rust, TCP only, alt fixed on (ran during the overload)'),('u11b1','Rust HEAD, no limit, uTP'),('u11b2','C++ reference, no limit, uTP')):
    try: r,s=load(p)
    except Exception as e: continue
    if not r: continue
    d=[x for x,_ in r]; g=[y for _,y in r]
    print('| %s | %s | %d | %.1f | %.1f | %.1f | %d | %d | %.1f | %d |'%(p,w,len(d),statistics.median(d),q(d,.9),max(d),sum(x>60 for x in d),sum(x>100 for x in d),max(g),sum(y>=25 for y in g)))

import math
def mwu(a,b):
    n1,n2=len(a),len(b); allv=sorted([(x,0) for x in a]+[(x,1) for x in b]); 
    ranks={}; i=0
    while i<len(allv):
        j=i
        while j<len(allv) and allv[j][0]==allv[i][0]: j+=1
        for k in range(i,j): ranks.setdefault(allv[k][0],0); 
        r=(i+1+j)/2
        ranks[allv[i][0]]=r; i=j
    R1=sum(ranks[x] for x in a); U1=R1-n1*(n1+1)/2
    mu=n1*n2/2; sd=math.sqrt(n1*n2*(n1+n2+1)/12)
    z=(U1-mu)/sd; p=math.erfc(abs(z)/math.sqrt(2))
    return U1/(n1*n2),p
x={p:[a for a,_ in load(p)[0]] for p in ('u11x1','u11x2','u11x5')}
for a,b in (('u11x1','u11x2'),('u11x1','u11x5'),('u11x2','u11x5')):
    pr,p=mwu(x[a],x[b]); print('Mann-Whitney %s vs %s: P(first slower)=%.2f, two-sided p=%.4f (n=%d,%d)'%(a,b,pr,p,len(x[a]),len(x[b])))


print()
root=os.path.join(os.path.dirname(os.path.abspath(__file__)), '..', '..', 'target', 'u11')
groups={'Rust, alt-speed toggling (soak binary and HEAD)':['u11c','u11d','u11g','u11l','u11p','u11q'],
        'Rust, alt-speed toggling plus seeder churn (seedlim, flap, noise, ops)':['u11a','u11b','u11e','u11f'],
        'C++ reference, alt-speed toggling':['u11i','u11k','u11n','u11o'],
        'Rust, no chaos':['u11h']}
print('| group | projects | runs ok | stalls flagged (no progress for 25 s) | runs over 60 s |')
print('|---|---|---|---|---|')
for g,ps in groups.items():
    runs=stalls=slow=0
    for p in ps:
        f=f'{root}/{p}/out/{p}-driver.log'
        if not os.path.exists(f): continue
        L=open(f).read()
        d=[float(x) for x in re.findall(r'RUN-OK \S+ run \d+ ([\d.]+)s',L)]
        runs+=len(d); slow+=sum(x>60 for x in d); stalls+=len(re.findall(r' STALL \S+ run',L))
    print('| %s | %s | %d | %d | %d |'%(g,' '.join(ps),runs,stalls,slow))
