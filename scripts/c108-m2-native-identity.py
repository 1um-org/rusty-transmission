#!/usr/bin/env python3
# C108-M2: proves the native (non-Miri) expansion of dht_test.rs equals the base: removes the cfg(miri) items, the cfg_attr(miri, ignore)
# attributes, the `#[cfg(not(miri))]` markers (true natively) and the Miri-only deviation comments, then compares with the file at the base commit.
# Usage: python3 scripts/c108-m2-native-identity.py <base-commit>
import subprocess, sys
p = 'crates/libtransmission/src/tests/dht_test.rs'
base = subprocess.check_output(['git', 'show', sys.argv[1] + ':' + p]).decode()
L = open(p).read().split('\n'); out = []; i = 0
while i < len(L):
    l = L[i]
    if (l.startswith('// [deviation: dht_test.01') and 'Miri only' in l) or l.startswith('#[cfg_attr(miri, ignore') or l == '#[cfg(not(miri))]':
        i += 1; continue
    if l == '#[cfg(miri)]':
        i += 1
        if L[i] == '{':
            while L[i] != '}': i += 1
        i += 1; continue
    out.append(l); i += 1
ok = '\n'.join(out) == base
print('native expansion equals base:', ok); sys.exit(0 if ok else 1)
