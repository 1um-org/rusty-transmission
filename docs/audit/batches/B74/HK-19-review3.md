# HK-19 review 3 (R-19c, COORD 74 track B): commit 5bc917d1 (option 1, FILE:LINE + lexer)

Scope: `git diff b6458e0c 5bc917d1` in target/wt/B74-A19r, fixer note "Rework 2", ci-logs/*-B74-A19e-*.
Checks I ran (python3 -I only): the self-test (53 cases ok, rc=0); 29 hand-written lexer attack sources against `scan_source`; a real-tree
scan of every crates/ and tools/ .rs file (all ranges brace-balanced, no inner-attribute collision today); new vs old (1bf2830a) classifier
over the 60 leak-bearing B74-A saved outputs (identical totals: harness 6 / harness-test 2 / other 1 / rust-project 1).

## Verdict: REJECT (one MEDIUM, fix is small)

### Findings

1. MEDIUM, scripts/asan-leaks.py `scan_source`, attribute-chain loop (the `while ... toks[i+1][1] == '[' or '!'` loop and `if inner:` branch).
   The chain loop takes inner `#![..]` and outer `#[..]` attributes as one group, and `inner` comes from the FIRST attribute only. Results:
   - `#![allow(x)]\n#[cfg(test)]\nfn t() {}\nfn prod() {..}` gives range (1, 10**9): the WHOLE file, production included, is harness-test.
     The same happens for `#![..]` followed by `#[cfg(test)] mod tests;` or `#[cfg(test)] use ..;`, a normal module layout.
   - `mod m {\n #![cfg(test)]\n ..}\nfn prod() {..}` gives range (2, 10**9): an inner cfg(test) inside an inline module makes the rest of
     the FILE test code, not just that module.
   Today's tree does not trigger it: 11 src files have `#![..]`, and the 5 inner-then-outer chains (crates/{utils,daemon,libtransmission}/src/lib.rs,
   src/bin/subprocess-test.rs, tools/difftest/tests/lib_regress.rs) carry no test kind. The self-test's real-tree scan would not catch a
   future one, though, and the failure is silent (harness-test is accepted). That breaks the unit's invariant ("no production allocation may
   become harness/harness-test") for an ordinary future edit.
   Fix: end the chain when inner-ness changes, so inner and outer attributes form separate groups. Treat `#![cfg(test)]` as the whole file
   only at brace depth 0 before any item. Anywhere else, use the enclosing `{..}` range, or mark it `unparsed` so it fails closed as other.
   Add both shapes to the fixture.
2. LOW, `_item_end`: an attribute on a block-tail macro statement without `;` (`#[cfg(test)]\n println!("x")\n}\nfn prod() { let x = 1; }`)
   lets `d` go negative and runs on to the next `;`, which here gives range 2..6 and covers the production fn. Not present in the tree
   (every real range is balanced). Fix: return None (production) when `d` drops below 0 or a `}` closes the enclosing block.
3. LOW, `classify` unknown-lead guard plus `symbolize_all`. When the container's llvm-symbolizer resolves an unsymbolized `(/lib/..so+0x..)`
   frame, the result has file `??`. The `/lib` skip no longer applies (the module path is lost), so `is_unknown` makes the record `other`.
   A test-body leak that goes through an unnamed libc/ld.so internal frame then FAILS in the container, where 1bf2830a/b6458e0c called it
   harness. This follows the spec ("unsure -> other") and stays on the safe side. It is a possible new failure that the host compare cannot
   show. Fix (optional): keep the module path and apply the `/lib`, `/usr` skip to it.
4. LOW, stale guard is not wired: `ASAN_SRC_MANIFEST` is optional and asan.sh never writes it, so in a real run a source edited after
   the build is classed by the new lines. In the container the build and the classification share the live /w mount within one run, so the risk
   is low. It matters more for `asan.sh verdict FILE` on old outputs. Follow-up for HK-22: write the manifest at build time.
5. OK: lexer handles raw strings (with `"#` inside), byte strings and byte chars, `c".."`, `'{'`, `'"'`, `'\''`, lifetimes and labels,
   nested block comments, raw identifiers, split attributes, `cfg(test)` on fn, impl, unsafe impl, use or a let statement, `all(test,..)` (test),
   `not(test)`, `all(not(test),..)`, `any(test,..)`, `test = ".."` and `cfg_attr(test,..)` (all production), `#[test]` fn inside a production impl
   (only that fn), and fields or match arms (production). The real tree lexes (297 files) and the real ranges are balanced.
   Path mapping: dev.sh mounts the repo at /w and SRC_ROOT defaults to the parent of scripts/, which is /w (identity). std, vendor, registry and
   upstream/third-party C frames are never project frames, and an unexpected path gives `other`.
   Inlining: offline `--inlining=false` gives the innermost line-table location, and the runtime symbolizer prints inline frames, so inlined
   production code is classed by its production line (safe).
   Dead row BUG-75c removal is correct. The asan.sh verdict for rust-project/other is unchanged, and harness-test is only added to the
   accepted set plus a count.
   Evidence is real: I reproduced the self-test and the totals over the saved outputs (old = new).

Re-review after fixing 1 (and preferably 2): only the lexer patch and two fixture cases need checking.
