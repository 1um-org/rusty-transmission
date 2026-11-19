import re,subprocess,sys
B='port-1to1-baseline'
files=sys.argv[1:]
pat=re.compile(r'^\s*(#\[test\]|(TEST|TEST_F|TEST_P)!\(\s*([A-Za-z0-9_]+)\s*,\s*([A-Za-z0-9_]+))')
for f in files:
    p=f'crates/libtransmission/src/tests/{f}.rs'
    base=subprocess.run(['git','show',f'{B}:{p}'],capture_output=True,text=True,cwd='/Users/amartins/Desktop/1um/rusty-transmission/target/wt/T71').stdout.splitlines()
    head=open('/Users/amartins/Desktop/1um/rusty-transmission/target/wt/T71/'+p).read().splitlines()
    def tests(lines):
        out=[]
        for i,l in enumerate(lines,1):
            m=pat.match(l)
            if m:
                if m.group(1)=='#[test]':
                    n=None
                    for j in range(i,min(i+6,len(lines))):
                        mm=re.search(r'fn\s+(\w+)',lines[j])
                        if mm:n=mm.group(1);break
                    out.append((i,n))
                else: out.append((i,m.group(3)+'.'+m.group(4)))
        return out
    tb=tests(base);th=tests(head)
    d=subprocess.run(['git','diff','-U0',B,'port','--',p],capture_output=True,text=True,cwd='/Users/amartins/Desktop/1um/rusty-transmission/target/wt/T71').stdout
    hunks=[(int(a),int(b or 1),int(c),int(dd or 1)) for a,b,c,dd in re.findall(r'@@ -(\d+)(?:,(\d+))? \+(\d+)(?:,(\d+))? @@',d)]
    print('==',f,'base',len(tb),'head',len(th))
    def owner(tl,line):
        o=None
        for s,n in tl:
            if s<=line:o=n
        return o
    for a,b,c,dd in hunks:
        print('  hunk base',a,b,'head',c,dd,'base-test',owner(tb,a),'head-test',owner(th,c))
    bn=[n for _,n in tb];hn=[n for _,n in th]
    print('  base tests:',bn)
    print('  missing at head:',[n for n in bn if n not in hn])
