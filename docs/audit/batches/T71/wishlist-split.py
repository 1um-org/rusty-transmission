import re,sys,os
def split(path, strip):
    L=open(path).read().split('\n')
    tests={};cur=None
    for i,l in enumerate(L,1):
        m=re.match(r'TEST_F!\((\w+), (\w+),',l)
        if m: cur=m.group(2); tests[cur]=[i,[]]
        if cur:
            if strip and l.lstrip().startswith('//'): continue
            tests[cur][1].append((i,l))
            if l=='});': tests[cur].append(i); cur=None
    return tests
out=sys.argv[3]; os.makedirs(out,exist_ok=True)
b=split(sys.argv[1],True); h=split(sys.argv[2],False)
for n,(s,body,*e) in b.items():
    open(f'{out}/{n}.base','w').write('\n'.join(f'{i}: {l}' for i,l in body))
    if n in h: open(f'{out}/{n}.head','w').write('\n'.join(f'{i}: {l}' for i,l in h[n][1]))
    he=h.get(n)
    print(n, s, e[0] if e else '?', (he[0], he[2] if len(he)>2 else '?') if he else 'MISSING',
      sum(1 for _,l in body if re.search(r'(EXPECT|ASSERT)_\w+!',l)),
      sum(1 for _,l in (he[1] if he else []) if re.search(r'(EXPECT|ASSERT)_\w+!',l)))
