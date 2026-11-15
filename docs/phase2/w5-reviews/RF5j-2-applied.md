# RF5j-2 applied: D-134 (a) RN-1 and (b) K1

Base: 8d96f16. Scope: D-134 (a) and (b) only. Files: `crates/libtransmission/src/tests/rename_test.rs`, `crates/libtransmission/src/tests/handshake_test.rs`, `UPSTREAM_BUGS.md` (two rows appended). No assertion, `//|`/`//@` line, DEV row or behaviour changed. No sub-agent.

## (a) RN-1: SAFETY truth and UB rows

- **rename_test.rs** (`torrentRenameAndWait`): the callback write is now tagged `// [upstream-bug: UB-rename_test-200]` (line 225, SAFETY 226, write 227). The read `return unsafe { *error_p }` is tagged the same way (247, SAFETY 248, return 249). Both SAFETY notes state the true condition: valid once the wait returned true; on a timed-out wait the test has already failed and the late write is the recorded upstream hazard. The line-237 note is unchanged (it was true).
- **UB-rename_test-200** (UPSTREAM_BUGS.md, appended): upstream `tests/libtransmission/rename-test.cc:122` (`[&error]` wait capture), kind ub-memory, translated-as faithful behaviour, status open.
- **handshake_test.rs** (same check on the `res` sites):
  - `startHandshake` callback (line 444 tag, 445 SAFETY, 446 write): the old note said "res outlives the handshake", which is not enough: an ASSERT failure returns while io callbacks can still fire (VR5j open item 5). The new note states that and tags it `UB-handshake_test-250`.
  - The six test-side SAFETY notes "the handshake callback has finished writing it (the wait above saw a value)" (the `has_value` read) are restated: the wait result is not checked (as upstream), so on a timed-out wait the read is the unsynchronised hand-off already noted above it. Six sites.
  - **UB-handshake_test-250** (UPSTREAM_BUGS.md, appended): upstream `tests/libtransmission/handshake-test.cc:217` (`[&result]`), kind ub-memory, faithful, open. Note: D-134 gives a range only for rename_test (200-249); id 250 is RF5j-2's choice for handshake_test. COORD may renumber before merge only by a new row (append-only file).

## (b) K1: macro-argument `unsafe` hoisted to `let` lines

Each hoist is the `unsafe { ... }` block alone, moved to `let <name> = unsafe { ... };` directly above the macro line, with the existing `// SAFETY:` line kept above the `let`. The rest of the macro line uses the name. No DEV tag (rule-mandated, RULEBOOK item 36).

- **rename_test.rs: 21 sites** (original line numbers, 8d96f16): 147, 207, 285, 474, 477, 485, 547, 554, 577, 584, 596, 649, 656, 668, 807, 810, 813, 816, 819, 822, 862.
- **handshake_test.rs: 13 sites** (original line numbers): 329, 332, 361, 364, 528, 583, 640, 643, 737, 740, 825, 983, 986.
- **Not changed:** five `let ret/hay = unsafe { ... }` lines inside `waitFor__2` closures in `ASSERT_TRUE!` (handshake_test.rs 698, 792, 872, 928, 935 in 8d96f16). They are already `let` lines with their own SAFETY, inside the closure body, which is the form VR5j asked for. The VR5j count of 39 = 34 hoisted + these 5.
- **Evaluation order:** every operand that precedes a hoisted expression is pure (literal, `sv!`, field read, copy, or a call with no side effect), so no side-effecting operand changed order. Two cases move a pure read ahead of another pure operand: `tr_sha1_to_string(&...)` in the second operand of the `info_hash` comparisons (643, 740, 986), and `ExpectedFiles[i]` in the loops (485, 596, 668), which now runs after the `tr_torrentFile` deref in the same statement; both indices are in range in every loop, so nothing observable changes.
- After the change: 0 `unsafe` tokens remain on any `EXPECT_*!`/`ASSERT_*!` line in the two files.

## Evidence

| Check | Result |
|---|---|
| `target/host/debug/line-check --upstream upstream` rename_test.rs | OK (497 lines), rc 0 |
| same, handshake_test.rs | OK (523 lines), rc 0 |
| `cargo fmt --all --check` (container, lock) | rc 0 |
| `cargo clippy --workspace --all-targets -- -D warnings` | rc 0 |
| `cargo test --workspace` | 689 passed / 0 failed / 11 ignored (HandshakeTest 6/6, RenameTest 3/3 ok) |
| `scripts/count-unsafe.sh .` | TOTAL unsafe 3849, SAFETY 3842; no "MISSING SAFETY note" block (MISSING 0). Unchanged: only moved, no new `unsafe` |
| devcheck `. rename_test handshake_test` | checked 0, bad 0 (no DEV rows with these prefixes) |
| `scripts/dev.sh timeout 3000 bash /w/scripts/ci-inner.sh` | `CI PASSED`, rc 0, about 3 min; log `ci-logs/ci-run-p2w5-RF5j-2.log` |

Lock: D-064 lock (scratchpad `cargo.lock`) taken for each cargo/CI run and released after each.

## RF5j-3

Fix for VR5j-2 finding HS-SAFE-1 (D-134 (a)): the six `// SAFETY:` notes on the `has_value` read in handshake_test.rs (516, 574, 630, 729, 825, 978) said the test had already failed on a timed-out wait, which is not true. Each note now states the true condition: the read is valid when the wait returned true (callback finished); on a timed-out wait a late callback write may race with the read, the upstream hazard UB-handshake_test-250; the ASSERT below fails the test unless a value is present. Only the six comment lines changed (6 removed, 6 added, no code, no `//|` line). line-check handshake_test.rs OK (523 lines).
