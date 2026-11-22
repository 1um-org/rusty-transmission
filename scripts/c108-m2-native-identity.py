#!/usr/bin/env python3
# C108-M2: proves the native (non-Miri) expansion of dht_test.rs equals the base: removes the cfg(miri) items, the cfg_attr(miri, ignore)
# attributes, the `#[cfg(not(miri))]` markers (true natively) and the Miri-only deviation comments, then compares with the file at the base commit.
# Usage: python3 scripts/c108-m2-native-identity.py <base-commit> <test file path>
import subprocess, sys
p = sys.argv[2]
base = subprocess.check_output(['git', 'show', sys.argv[1] + ':' + p]).decode()
L = open(p).read().split('\n'); out = []; i = 0
while i < len(L):
    l = L[i]
    if (l.startswith('// [' + 'deviation: ') and 'Miri only' in l) or l == '#[cfg(not(miri))]':
        i += 1; continue
    if l == '#[cfg(miri)]':
        i += 1
        if L[i] == '{':
            while L[i] != '}': i += 1
        i += 1; continue
    import re
    l = re.sub(r'#\[cfg_attr\(miri, ignore = "[^"]*"\)\] ', '', l)
    out.append(l); i += 1
ok = '\n'.join(out) == base
print('native expansion equals base:', ok); sys.exit(0 if ok else 1)
