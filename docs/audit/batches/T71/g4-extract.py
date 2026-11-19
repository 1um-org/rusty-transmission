import re,subprocess,sys,difflib
R='/Users/amartins/Desktop/1um/rusty-transmission'
def show(ref,p):
    return subprocess.run(['git','-C',R,'show',f'{ref}:{p}'],capture_output=True,text=True).stdout
def blocks(src):
    out={}
    lines=src.split('\n')
    starts=[]
    for i,l in enumerate(lines):
        m=re.match(r'\s*(TEST|TEST_F|TEST_P)!\(\s*(?:#\[ignore\]\s*)?(\w+)\s*,\s*(\w+)',l)
        if m: starts.append((i,m.group(2)+'::'+m.group(3)))
        elif re.match(r'\s*#\[test\]',l):
            j=i+1
            while j<len(lines) and not re.search(r'\bfn\s+(\w+)',lines[j]): j+=1
            if j<len(lines):
                starts.append((i,re.search(r'\bfn\s+(\w+)',lines[j]).group(1)))
    for k,(i,name) in enumerate(starts):
        # brace match from i
        depth=0;seen=False;j=i
        while j<len(lines):
            for ch in re.sub(r'"(\\.|[^"\\])*"|\'(\\.|[^\'\\])\'|//.*','',lines[j]):
                if ch in '{(': depth+=1;seen=True
                elif ch in '})': depth-=1
            if seen and depth<=0: break
            j+=1
        out[name]=(i+1,'\n'.join(lines[i:j+1]))
    return out
def norm(t): return [re.sub(r'\s+',' ',l).strip() for l in t.split('\n') if l.strip()]
f=sys.argv[1]
p=f'crates/libtransmission/src/tests/{f}_test.rs'
b=blocks(show('port-1to1-baseline',p)); h=blocks(show('port',p))
print('BASE',len(b),'HEAD',len(h),'added',len(set(h)-set(b)))
for n,(bl,bt) in b.items():
    if n not in h:
        print('\n=== MISSING at HEAD:',n,'base line',bl);continue
    hl,ht=h[n]
    if norm(bt)==norm(ht): print('U',n);continue
    print(f'\n=== {n} head {hl} base {bl}')
    for l in difflib.unified_diff(norm(bt),norm(ht),lineterm='',n=0):
        if l.startswith(('---','+++','@@')):continue
        print(l[:230])
