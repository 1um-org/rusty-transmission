import re,sys
def norm(path):
    out=[]
    for raw in open(path):
        ln,_,l=raw.rstrip('\n').partition(': ')
        s=l.strip()
        if not s or s.startswith('//'): continue
        m=re.match(r'set_spans\(&(\w+), &\[(.*)\]\);',s)
        if m:
            for k,(a,b) in enumerate(re.findall(r'\((\d+), (\d+)\)',m.group(2))):
                out.append((ln,f'{m.group(1)}.block_span_.borrow_mut().insert({k}, tr_block_span_t {{ begin: {a}, end: {b} }});'))
            continue
        s=re.sub(r'let (mut )?mediator = (make_mediator\(\)|PeerMgrWishlistTest__MockMediator::new\(this\));','MED',s)
        s=re.sub(r'\bmut ','',s)
        s=s.replace('&mediator','mediator')
        if re.match(r'(run \+= 1;|\} \}|\}\);|const NumRuns.*|\{ let run: i32 = 0; while run < NumRuns \{|run_n\(\|\| \{)$',s): continue
        out.append((ln,s))
    return out
for ln,s in norm(sys.argv[1]): print(s)
