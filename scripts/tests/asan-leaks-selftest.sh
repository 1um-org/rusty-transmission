#!/bin/sh
# HK-19 / HK-19r / HK-19e / HK-19f self-test: asan-leaks.py must give every fixture leak the expected class (classification by FILE:LINE
# against the fixture source tree scripts/tests/asan-leaks-src, mapped like /w in the container). Exit non-zero on any mismatch.
# Optional $1: path of the classifier script (default: the one next to this directory), to run an older version on the fixture.
d=$(cd "$(dirname "$0")" && pwd)
script=${1:-$d/../asan-leaks.py}
root=$(cd "$d/../.." && pwd)
src=$d/asan-leaks-src
tmp=${TMPDIR:-/tmp}/asan-st.$$
export ASAN_SRC_ROOT=$src
unset ASAN_SRC_MANIFEST
out=$(python3 -I "$script" "$d/asan-leaks-fixture.txt") || exit 1
echo "$out"
# expected: <class><TAB><bytes of the leak>; the fixture's byte count identifies the case (shown in the site line)
exp="harness	96
harness-test	4096
rust-project	128
rust-project	201
rust-project	202
rust-project	203
rust-project	204
rust-project	205
rust-project	206
harness-test	207
harness-test	208
harness-test	209
harness-test	210
other	211
rust-project	301
rust-project	302
rust-project	303
rust-project	304
rust-project	305
rust-project	306
rust-project	307
other	308
harness-test	309
harness-test	311
harness-test	312
rust-project	313
harness	314
harness	315
harness	316
rust-project	317
harness-test	318
rust-project	319
harness-test	320
harness-test	321
harness-test	322
rust-project	323
rust-project	324
rust-project	325
harness-test	326
harness-test	327
harness-test	328
rust-project	329
rust-project	330
harness-test	331
harness-test	332
harness-test	333
rust-project	334
other	335
other	336
other	337
other	338
rust-project	339
other	340
harness-test	341
rust-project	342
rust-project	343
harness-test	344
rust-project	345
harness-test	346
rust-project	347
harness-test	348
rust-project	349
harness-test	350
rust-project	351
harness-test	352
rust-project	353
harness-test	354
harness-test	355
harness-test	356
harness-test	357
rust-project	358
rust-project	359
rust-project	360
rust-project	361
other	362
other	363
other	364
other	365
other	366
harness-test	367
harness-test	368
harness-test	369
harness-test	370
other	371
other	372
other	373
other	374"
summ() { awk '/^== /{c=$2; sub(/:$/,"",c); next} /^ *[0-9][0-9]* obj/{printf "%s\t%d\n", c, $3}' | sort; }
got=$(echo "$out" | summ)
want=$(echo "$exp" | sort)
if [ "$got" != "$want" ]; then
  echo "FAIL class mismatch; expected (class, bytes):"; echo "$want"; echo "got:"; echo "$got"
  echo "$want" > "$tmp.want"; echo "$got" > "$tmp.got"
  echo "differences (< expected, > got):"; diff "$tmp.want" "$tmp.got"; rm -f "$tmp.want" "$tmp.got"
  exit 1
fi
n=$(echo "$want" | wc -l | tr -d ' ')
echo "$out" | grep -q 'test: libtransmission::tests::foo_test::leaky_body' || { echo "FAIL test name"; exit 1; }
# stale-source guard: a manifest with the right hashes changes nothing; a wrong hash for one file makes its frames `other`
( cd "$src" && find crates tools -name '*.rs' | sort | while read -r f; do printf '%s\t%s\n' "$(python3 -I -c 'import hashlib,sys;print(hashlib.sha256(open(sys.argv[1],"rb").read()).hexdigest())' "$f")" "$f"; done ) > "$tmp.man"
got2=$(ASAN_SRC_MANIFEST=$tmp.man python3 -I "$script" "$d/asan-leaks-fixture.txt" | summ)
[ "$got2" = "$got" ] || { echo "FAIL manifest run differs from plain run"; rm -f "$tmp.man"; exit 1; }
sed 's#^[0-9a-f]*\(	crates/libtransmission/src/widget.rs\)$#0000\1#' "$tmp.man" > "$tmp.bad"
grep -q '^0000' "$tmp.bad" || { echo "FAIL manifest tamper setup"; rm -f "$tmp.man" "$tmp.bad"; exit 1; }
got3=$(ASAN_SRC_MANIFEST=$tmp.bad python3 -I "$script" "$d/asan-leaks-fixture.txt" | summ)
rm -f "$tmp.man" "$tmp.bad"
w3=$(echo "$want" | sed -e 's#^rust-project	128$#other	128#' -e 's#^harness-test	209$#other	209#' | sort)
[ "$got3" = "$w3" ] || { echo "FAIL stale-hash widget.rs frames must be other (128, 209); got:"; echo "$got3"; exit 1; }
# the real source tree: every file lexes, no unparsable cfg(test) attribute, the scanner finds a plausible number of test
# attributes, and every src/tests dir is declared by a cfg(test) `mod tests;`
cat > "$tmp.py" <<'PY'
import sys, os, re, importlib.util
spec = importlib.util.spec_from_file_location('al', sys.argv[1]); sys.argv = ['x']
m = importlib.util.module_from_spec(spec); spec.loader.exec_module(m)
bad = 0; nfiles = 0; ntest = 0
for top in ('crates', 'tools'):
    for dp, dn, fn in os.walk(os.path.join(m.SRC_ROOT, top)):
        dn[:] = [x for x in dn if not x.startswith('target')]
        for f in fn:
            if not f.endswith('.rs'): continue
            p = os.path.join(dp, f); t = open(p, errors='replace').read(); sc = m.scan_source(t); nfiles += 1
            if sc is None: print('UNLEXABLE', p); bad += 1; continue
            if sc[2] is not None: print('UNPARSED cfg(test) attribute', p, sc[2]); bad += 1
            ntest += sc[4]
            # a real test attribute is also a textual one: scanner count <= grep count
            if sc[4] > len(re.findall(r'#\[(cfg\((all\()?test[,)]|test\]|[a-z_]+::test\])', t)): print('COUNT exceeds grep', p); bad += 1
w = m.whole_test_files()
for crate in os.listdir(os.path.join(m.SRC_ROOT, 'crates')):
    d = os.path.join('crates', crate, 'src', 'tests')
    if os.path.isdir(os.path.join(m.SRC_ROOT, d)):
        cargo = open(os.path.join(m.SRC_ROOT, 'crates', crate, 'Cargo.toml')).read()  # [[test]] path = "src/tests/x.rs" targets are test code too
        if os.path.join(d, 'mod.rs') not in w and d + '.rs' not in w and 'src/tests/' not in cargo: print('src/tests not declared (cfg(test) mod or Cargo [[test]]):', d); bad += 1
if not (nfiles > 100 and ntest > 400): print('scan found too little', nfiles, ntest); bad += 1
print('real tree: %d files, %d test attributes, %d whole-file test files, problems %d' % (nfiles, ntest, len(w), bad))
sys.exit(1 if bad else 0)
PY
ASAN_SRC_ROOT=$root python3 -I "$tmp.py" "$script"; rc=$?
rm -f "$tmp.py"
[ $rc -eq 0 ] || { echo "FAIL real-tree scan check"; exit 1; }
echo "asan-leaks selftest ok ($n fixture cases, manifest guard, real-tree scan)"
