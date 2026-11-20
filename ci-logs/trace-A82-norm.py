import re,sys,collections
def parse(path):
    tests=collections.OrderedDict(); cur=None
    for line in open(path,errors='replace'):
        line=line.rstrip('\n')
        m=re.match(r'^test (\S+) \.\.\. ?(.*)$',line)
        if m: cur=m.group(1); tests.setdefault(cur,[]); line=m.group(2)
        if cur is None: continue
        # split "ok" suffix
        if line.strip() in ('ok',''): continue
        tests[cur].append(line)
    return tests
KEEP=re.compile(r'peer_mgr\.rs|bandwidth\.rs|peer_io|peer-io|peerIo|round-robin|unreachable|purging|reconnect|used \d+ bytes|banned|bad peer|swarm|rechoke|pex|choke',re.I)
def norm(l):
    l=re.sub(r'^\[[^\]]*\] ','',l)
    l=re.sub(r'\b\d+\.\d+\.\d+\.\d+(:\d+)?','ADDR',l)
    l=re.sub(r'\[[0-9a-f:]+\]:\d+','ADDR',l)
    l=re.sub(r'0x[0-9a-f]+','PTR',l)
    l=re.sub(r'/tmp/transmission-test-\w+','/tmp/T',l)
    l=re.sub(r'-?\b[0-9a-fA-F]{20,}\b','HEX',l)
    l=re.sub(r'-[A-Za-z]{2}\d{4}-[A-Za-z0-9]{12}','-PEERID',l)
    l=re.sub(r'\b\d{4}-\d\d-\d\dT[\d:.]+\+\d{4}','TS',l)
    l=re.sub(r'\b(took|in) \d+ (seconds|ms)','\\1 N \\2',l)
    return l
def lines(path):
    r={}
    for t,ls in parse(path).items():
        r[t]=[norm(l) for l in ls if KEEP.search(l)]
    return r
