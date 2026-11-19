#!/bin/bash
set -e
S=$1; cd $S; rm -rf uw; mkdir -p uw/fx; cd uw/fx; mkdir -p upstream scripts crates/x/src
export GIT_AUTHOR_NAME=t GIT_AUTHOR_EMAIL=t@t GIT_COMMITTER_NAME=t GIT_COMMITTER_EMAIL=t@t GIT_AUTHOR_DATE="2026-01-01T00:00:00" GIT_COMMITTER_DATE="2026-01-01T00:00:00"
cd upstream; git init -q -b main; mkdir -p libtransmission gtk tests/libtransmission/assets
seq 1 20 | sed 's/^/a line /' > libtransmission/a.cc
seq 1 12 | sed 's/^/b line /' > libtransmission/b.cc
seq 1 6 | sed 's/^/d line /' > libtransmission/d.cc
seq 1 30 | sed 's/^/e line /' > libtransmission/e.cc
seq 1 5 | sed 's/^/old /' > libtransmission/old.cc
seq 1 4 | sed 's/^/g line /' > libtransmission/g.cc
seq 1 4 | sed 's/^/m line /' > libtransmission/m.cc
echo gtk > gtk/x.cc; echo cm > CMakeLists.txt; echo asset > tests/libtransmission/assets/y
git add -A; git commit -q -m base; git tag 4.1.3
python3 - <<'EOF'
l=open('libtransmission/a.cc').read().split("\n")[:-1]
l[2]="a CHANGED 3"
del l[9:11]
l.insert(14,"inserted after 15"[:0]+"inserted-line")
open('libtransmission/a.cc','w').write("\n".join(l)+"\n")
b=open('libtransmission/b.cc').read().split("\n")[:-1]
b[1]="b CHANGED 2"; b[11]="b CHANGED 12"
open('libtransmission/b.cc','w').write("\n".join(b)+"\n")
e=open('libtransmission/e.cc').read().split("\n")[:-1]
e[4]="e CHANGED 5"
open('libtransmission/e.cc','w').write("\n".join(e)+"\n")
m=open('libtransmission/m.cc').read().split("\n")[:-1]
m[0]="m CHANGED 1"
open('libtransmission/m.cc','w').write("\n".join(m)+"\n")
EOF
echo "c new" > libtransmission/c.cc; git rm -q libtransmission/d.cc; git mv libtransmission/e.cc libtransmission/f.cc
echo more >> libtransmission/old.cc; echo gtk2 >> gtk/x.cc; echo cm2 >> CMakeLists.txt; echo asset2 >> tests/libtransmission/assets/y
echo "g 5" >> libtransmission/g.cc
git add -A; git commit -q -m "change things"; git tag 4.1.4
cd ..
python3 - <<'EOF'
import subprocess
def rs(path, upstream, lines):
    out=["// header","//@ upstream: "+upstream]
    for l in lines:
        out.append("//| "+l); out.append("code();")
    open(path,'w').write("\n".join(out)+"\n")
base=lambda p: subprocess.run(['git','-C','upstream','show','4.1.3:'+p],capture_output=True,text=True).stdout.split("\n")[:-1]
rs('crates/x/src/a.rs','libtransmission/a.cc',base('libtransmission/a.cc'))
rs('crates/x/src/e.rs','libtransmission/e.cc',base('libtransmission/e.cc'))
rs('crates/x/src/g.rs','libtransmission/g.cc',base('libtransmission/g.cc')[:3])
rs('crates/x/src/b.rs','libtransmission/b.cc',base('libtransmission/b.cc'))
EOF
git init -q -b main .; git add crates; git commit -q -m "b 1to1"; B2=$(git rev-parse HEAD)
printf '// rewritten, no markers\nfn b() {}\n' > crates/x/src/b.rs; git add crates; git commit -q -m "b rewritten"
python3 - "$B2" <<'EOF'
import csv,sys,subprocess
b2=sys.argv[1]
full=subprocess.run(['git','-C','upstream','rev-parse','4.1.3'],capture_output=True,text=True).stdout.strip()
rows=[
 ['libtransmission/a.cc','source','crates/x/src/a.rs','20',full,'1','1','o','yes','yes','yes','yes','yes',''],
 ['libtransmission/b.cc','source','crates/x/src/b.rs','12',full,'1','1','o','yes','yes','yes','yes','yes','rewritten; last-1to1:'+b2],
 ['libtransmission/e.cc','source','crates/x/src/e.rs','30',full,'1','1','o','no','yes','yes','yes','yes',''],
 ['libtransmission/g.cc','source','crates/x/src/g.rs','4','deadbeef','1','1','o','yes','yes','yes','yes','yes',''],
 ['libtransmission/m.cc','source','crates/x/src/missing.rs','4',full,'1','1','o','yes','yes','yes','yes','yes',''],
 ['libtransmission/d.cc','source','crates/x/src/a.rs','6',full,'1','1','o','yes','yes','yes','yes','yes',''],
]
w=csv.writer(open('LEDGER.csv','w',newline=''),lineterminator='\n')
w.writerow("upstream_path,kind,rs_path,lines,upstream_commit,wave,split_parts,owner,translated,line_checked,compiles,tests_pass,reviewed,notes".split(','))
w.writerows(rows)
EOF
cd ..; for d in before after; do mkdir $d; cp -R fx/. $d/; done
