import sys,re,os,importlib.util
R=sys.argv[1]
src=open(R+"/tools/devcheck/devcheck.py").read().replace("\nmain()\n","\n")
g={}; exec(compile(src,"dc","exec"),g)
dev,wd=g['parse'](R); wdi={w['id'] for w in wd}
tags=g['scan_tags'](R)
tl={}
for f,i,ids in tags:
    for x in ids: tl.setdefault((x,f),[]).append(i)
out=[]
for d in dev:
    if d['id'] in wdi: continue
    ls=tl.get((d['id'],d['path']),[])
    try: ln=int(d['line'].split('-')[0])
    except: ln=-1
    if ln in ls: continue
    out.append((d['id'],d['path'],d['line'],d['cat'],ls,d['reason'][:60]))
for o in out: print(" | ".join(map(str,o)))
print(len(out),file=sys.stderr)
