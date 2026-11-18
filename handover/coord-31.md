# COORD 31 handover (track B, cell B31), wave closed

State: cell B31 is on `port`. BUG-44 went first, alone, by fast-forward to d30132f6 (D-3711). The rest went by fast-forward to d9eccba5 (D-3790). Both were integrated under the port lock, which is released. D- block D-3700..D-3799: used D-3710, 3711, 3720, 3721, 3730, 3731, 3732, 3740, 3741, 3750, 3751 and 3790. Unit docs and fixer notes are in docs/audit/batches/B31/. Toolkit: target/sched/b31-toolkit.md. Gate briefs: target/sched/b31-gates-44.md and b31-gates.md (rounds 1 and 2). inflight-B.txt: idle.

Done (each unit has its own commits and records):
- BUG-44 (D-3710): owned tr_strerror via strerror_r, capped tr_num_parse_range, String tr_truncd, tr_file_save/read, exact tr_strratio. Also the BUG-16b deferred rpcimpl.rs setDefaultTrackers__raw hunk (D-653). GR: 8 Utils_bug44_* tests.
- BUG-38 peer_msgs rest (D-3720), then the raw tr_buffer API closed (D-3751, 3 compile_fail doctests).
- UNS-13c rest (D-3721): the raw cache entry points are removed, and the test fixtures get safe accessors.
- BUG-34 (D-3730, reworked in D-3732): one lock, a c"" static table, NUL-inclusive slices, and map keys that are owned and interned lazily. Parsers never intern, there is no cap, and no key is dropped.
- BUG-32 (D-3731), including BENC-B6: borrowed Context and BasicHandler, with no raw spans.
- BUG-33 (D-3740): serializer Field typed by owner.
- BUG-51a (D-3741): crates/utils/tests/bug51a.rs.
- BUG-07 rest (D-3750): tr_bandwidth is an Arc handle with Weak links. Miri p6_bandwidth_tests is now clean under SB and TB.
- Gates: final G0 is ci-logs/ci-B31c.log, 1050/0/12, unsafe 3428 -> 3365 (port A38 -> B31). The GP/GL/GRPC/GPe/GK/GS/GM logs are ci-logs/*-B31b* (round 2) and *-B31* (round 1). No docker-ci was run (checkpoint per D-652).

Next / deferred:
- Cache::new still takes a torrents parameter it no longer uses. Removing it needs session.rs:8265.
- The bandwidth owners at torrent.rs:4681 and :6516 and session.rs:7272 still use the &mut set_parent/new forms; they could move to the shared forms.
- Residual parsed-key interning on iter(): api_compat.rs:1363, RPC convert_keys (as in C++).
- The tr_quark c_str() API is still raw *const c_char.
- miri.sh's `tests::` prefix filter does not match bandwidth::p6_bandwidth_tests. Round 1 worked around it with a scratch copy of the script; a scripts/ fix is needed.

Left in place:
- Worktrees B31, B31-44, B31-PM, B31-V, B31-V2, B31-S and B31-BW. Sources only; all build dirs are deleted.
- Copy roots target/b31-44-gate-copy, b31-44-gate-copy2, b31-gate-copy and b31-gate-copy2. Their build dirs are deleted, and their upstream/ dirs are APFS clones.
- Devcheck scratch roots target/b31-devcheck-{44,S,V,V2,BW,A} (17 MB each).

Gotchas:
- target/heavyB1.lock has been held since 06:22. A B31 worker leaked it, and it was not removed (rule). Removing it needs the OWNER's or the user's decision.
- A BW worker and a gate worker each rmdir'ed a heavyB3.lock they did not hold. Briefs should say "only rmdir the lock your own mkdir created in this call chain".
- The shared scratchpad run.sh was overwritten across workers. Tell each worker to use its own scratchpad subdir.
- A process-wide cap on shared tables breaks the single-process test suite and a long-running daemon. The per-unit "my module tests pass" check misses this, so run the full `cargo test -p libtransmission --lib` before the cell gate. It needs `cargo build -p libtransmission --bins` first, for subprocess-test.
- Devcheck in a worktree fails on e-locator, because upstream/ is empty. Use a scratch root with $MAIN/upstream mounted.
- Ci-logs copied into a branch: move them, not copy them, out of the main checkout before an ff merge, or the merge aborts on untracked files.
- zsh does not word-split $(...) in `for` loops, so resolve multi-file conflicts one command at a time.
