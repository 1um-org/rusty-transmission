import re,sys,glob,os
FN=re.compile(r'^(\s*)(pub(?:\([a-z]+\))?)\s+(?:const\s+)?(?:async\s+)?fn\s+(\w+)')
def strip(s):
    # blank out comments and string/char literals, keep newlines and braces balance
    out=[];i=0;n=len(s)
    while i<n:
        c=s[i]
        if s.startswith('//',i):
            j=s.find('\n',i); j=n if j<0 else j; out.append(' '*(j-i)); i=j
        elif s.startswith('/*',i):
            j=s.find('*/',i); j=n if j<0 else j+2; out.append(re.sub(r'[^\n]',' ',s[i:j])); i=j
        elif c=='"':
            j=i+1
            while j<n and s[j]!='"':
                j+=2 if s[j]=='\\' else 1
            out.append(re.sub(r'[^\n]',' ',s[i:j+1])); i=j+1
        elif c=="'" and re.match(r"'(\\.|[^\\'])'",s[i:i+5]):
            m=re.match(r"'(\\.|[^\\'])'",s[i:i+5]); out.append(' '*len(m.group(0))); i+=len(m.group(0))
        else: out.append(c); i+=1
    return ''.join(out)
def testranges(L):
    # lines inside #[cfg(test)] mod ... { } blocks, and files under tests/
    rng=[];i=0
    while i<len(L):
        if re.search(r'#\[cfg\(test\)\]',L[i]):
            j=i+1
            while j<len(L) and not re.search(r'\bmod\s+\w+',L[j]): 
                if L[j].strip() and not L[j].strip().startswith('#['): break
                j+=1
            if j<len(L) and re.search(r'\bmod\s+\w+\s*\{',L[j]):
                d=0;k=j
                while k<len(L):
                    d+=L[k].count('{')-L[k].count('}')
                    if d==0 and '{' in ''.join(L[j:k+1]): break
                    k+=1
                rng.append((j,k))
        i+=1
    return rng
def analyse(path):
    src=strip(open(path,errors='replace').read()); L=src.split('\n')
    tr=testranges(L)
    intest_file='/tests/' in path or path.endswith('_test.rs') or path.endswith('tests.rs')
    res=[]
    for i,l in enumerate(L):
        m=FN.match(l)
        if not m: continue
        if re.search(r'\bunsafe\s+(extern\s+"C"\s+)?fn\b',l): continue
        # gather signature + body
        k=i;sig=''
        while k<len(L) and '{' not in L[k] and ';' not in L[k]:
            sig+=L[k]+' ';k+=1
        if k>=len(L) or ';' in L[k].split('{')[0] and '{' not in L[k]: continue
        sig+=L[k].split('{')[0]
        d=0;body=[];j=k;started=False
        while j<len(L):
            for ch in L[j]:
                if ch=='{': d+=1;started=True
                elif ch=='}': d-=1
            body.append(L[j]); j+=1
            if started and d<=0: break
        B='\n'.join(body)
        if 'unsafe' not in B: continue
        # raw ptr params
        params=re.findall(r'(\w+)\s*:\s*[^,)]*\*(?:mut|const)\b',sig)
        # extract unsafe blocks
        blocks=[]
        for um in re.finditer(r'\bunsafe\s*\{',B):
            s=um.end();dd=1;p=s
            while p<len(B) and dd:
                dd+= (B[p]=='{')-(B[p]=='}');p+=1
            blocks.append(B[s:p])
        U='\n'.join(blocks)
        if not U: continue
        # locals with raw-pointer evidence
        rawlocals={}
        for lm in re.finditer(r'\blet\s+(?:mut\s+)?(\w+)\s*(?::[^=]*)?=\s*([^;]*);',B):
            v,rhs=lm.group(1),lm.group(2)
            if re.search(r'as\s+\*(?:mut|const)|as\s+usize\s+as|\.as_(?:mut_)?ptr\(\)|ptr::|\bNonNull|\.0\b|\busize\b.*as\s+\*|null_mut|\.cast(?:_mut|_const)?\b',rhs): rawlocals[v]=rhs.strip()[:60]
        kinds=set()
        for dm in re.finditer(r'\(\s*\*\s*([A-Za-z_][\w]*(?:\.[\w]+|\.\d+)*)|&(?:mut\s+)?\*\s*([A-Za-z_][\w]*(?:\.[\w]+|\.\d+)*)|(?<![\w\)\]])\*\s*([A-Za-z_][\w]*(?:\.[\w]+|\.\d+)*)\s*(?:=[^=]|\.)',U):
            t=dm.group(1) or dm.group(2) or dm.group(3)
            root=t.split('.')[0]
            if root in params: continue
            if re.search(r'as\s+\*(mut|const)',t): kinds.add('cast');continue
            if root in rawlocals: kinds.add('local-raw'); continue
            if '.' in t and (t.endswith('.0') or re.search(r'\.\d$',t)): kinds.add('wrapper.0'); continue
            if root=='self' and '.' in t: kinds.add('self-field'); continue
            if '.' in t: kinds.add('field')
        # cast written inline: (*(x as *mut T))
        if re.search(r'\*\s*\(\s*[\w\.]+\s+as\s+(?:usize\s+as\s+)?\*(?:mut|const)',U): kinds.add('cast')
        if re.search(r'\*\s*\(\s*\w+\s+as\s+\*(?:mut|const)',U): kinds.add('cast')
        if kinds:
            intest = intest_file or any(a<=i<=b for a,b in tr)
            res.append((i+1,m.group(3),m.group(2),sorted(kinds),intest))
    return res
tot={}
for path in sorted(glob.glob('crates/**/*.rs',recursive=True)+glob.glob('tools/**/*.rs',recursive=True)):
    if '/target/' in path: continue
    for r in analyse(path):
        print(f"{path}:{r[0]}\t{r[1]}\t{r[2]}\t{','.join(r[3])}\t{'TEST' if r[4] else 'PROD'}")
