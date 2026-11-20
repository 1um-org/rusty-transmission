# HK-19 review 4 (R-19d, COORD 74 track B): commit b3bf8118 (Rework 3)

Scope: `git diff 5bc917d1 b3bf8118` (lexer patch and fixture) plus the full unit diff `git diff b6458e0c b3bf8118` in
target/wt/B74-A19r (HEAD = b3bf8118). Checks run (python3 -I only): self-test rc=0 (66 cases, manifest guard, real-tree scan
297 files / 714 test attributes / problems 0); 26 hand-written attack sources against `scan_source`; read the f-1/f-2/compare logs.

## Verdict: ACCEPT

### Findings

1. CLOSED (review 3, item 1, MEDIUM). The attribute chain now ends when inner and outer attributes switch
   (scripts/asan-leaks.py:197). `#![cfg(test)]` covers the whole file only when `bstack` is empty. Inside a block it covers
   that block's `{`..`}` lines (:208-219). The fixture uses the real spellings: innerouter.rs (`#![allow(dead_code)]` then
   `#[cfg(test)] fn`), innermod.rs (`mod m { #![cfg(test)] .. }` with production before and after it) and wholetest.rs. These
   are cases 341-346. The 5bc917d1 code fails 342 and 345 (the f-2 log, rc=1), and the new code passes them.
2. CLOSED (review 3, item 2, LOW). A macro invocation item now ends at the closing bracket of its argument group, plus a
   trailing `;` (:147-160). In the generic walk, `d < 0` returns None (:166-168, :181-183). macrotail.rs covers `println!(..)`,
   `m! {..}` and `m!(..)` without `;` (cases 347-353), and the old code fails 349 and 353.
3. OK, no new harness path. Every attack shape below kept production out of the test ranges:
   - nested `mod a { #![allow] #[cfg(test)] mod b {..} fn prod }`, and an inner `#![cfg(test)]` in a nested mod: only the inner block is covered;
   - `#![cfg_attr(test, ..)]` at depth 0 and inside a mod: no range;
   - `#[cfg(test)]` before multi-line `use a::{..}`, `impl`, `unsafe impl`, `const [..; N]` and a `const` closure: exact ranges;
   - `macro_rules!` bodies that contain `#[cfg(test)] $v fn`, `const _ = $e` (no `;`) or `x!()`: none, none, and only the
     macro line;
   - `"}"`, `"{"` and `r#"}"#` near attributes: exact ranges;
   - path macros (`crate::m!()`), match arms, struct fields, a tuple element (`d < 0`) and `extern "C" {..}`: no range (production).
   The new negative-depth rule only ever drops a range, so a test leak can only move to production (the safe side). It
   cannot widen a range.
4. LOW (theoretical, not in tree; rustfmt prevents it). Ranges are by line. In `fn prod() {..} mod m {` followed by
   `#![cfg(test)]` on the next line, the range starts at the `{` line, so it covers `prod` on that same line. Fix (optional):
   none needed while rustfmt is enforced. Otherwise, start a block range at the line after `{` when other tokens precede it
   on that line.
5. OK, coherent. Between 5bc917d1 and b3bf8118, scripts/asan.sh and docs/audit/asan-allow.txt do not change (0 diff lines). The
   b6458e0c..b3bf8118 parts match the findings accepted earlier: harness-test is accepted with its count, the lib exe is
   dropped from the `--bins` group, and the dead BUG-75c row is removed. Over 119 leak-bearing outputs, 5bc917d1 and the new
   code give 0 per-file differences. Review 3's items 3 and 4 (LOW) stay as recorded residuals, with HK-22 as the follow-up.
