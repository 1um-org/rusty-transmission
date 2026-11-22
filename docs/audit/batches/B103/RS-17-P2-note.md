# RS-17 P2 note (tests only; edited, not compiled or run by the fixer)

## D-19010 test-body leaks
| Leak object | Fix | Where (new file lines) |
|---|---|---|
| resume_test oversizedBlocksBlobNeedsVerify: `Box::leak` 2-byte blob | `const BLOB: [u8; 2]`, `&'static` borrow of it | resume_test.rs:896-897 |
| bug40_regress uns06_leak_unrun_never_drops_unrun_state: `Arc<AtomicUsize>` inside the forgotten LeakUnrun state | function-local `static DROPS`; `Guard(&'static AtomicUsize)`; same asserts | bug40_regress.rs, fn at ~169 |
| move_test state_p: `Box::leak(AtomicI32)` | function-local `static STATE` | move_test.rs, "now move it" block |
| move_test incompleteDir: `Box::leak` of TestIncompleteDirData (data Box and its `done` Arc) | `Box::into_raw`; fields set before into_raw (safe); one `drop(unsafe { Box::from_raw(data_p) })` after the while loop; all later accesses derive from `data_p`; `done_flag` is a separate Arc clone | move_test.rs, block after `block_index.wrapping_add` |
| move_test completeness callback `Arc::into_raw` never reclaimed | raw pointer kept in `completeness_raw`; unregister plus `Arc::from_raw` inside one synchronous `run_in_session_thread` round trip (mpsc channel, `recv_timeout` 30 s asserted), so no callback can still run; the :164 comment updated | move_test.rs, registration line and unregister block |
| rename_test | verify only; no `Box::leak`/`into_raw`/`forget` in the file; file unchanged | - |

## blocklist_test raw `session_`
15 sites (1 in `addressIsBlocked`, 3 `configDir`, 11 `&*session_`) now use the safe `session()`; their SAFETY comments removed. `session_` remains only in the 8 `*mut` calls (`tr_sessionReloadBlocklists` x6, `tr_blocklistSetEnabled` x2) and `//|` lines.

## Unsafe (`grep -c unsafe`, counts comments too)
| File | before | after |
|---|---|---|
| blocklist_test.rs | 23 | 8 |
| move_test.rs | 18 | 19 (lines; the old unregister line is replaced; +2 blocks net) |
| bug40_regress.rs / resume_test.rs / rename_test.rs | 0 / 1 / 4 | unchanged |
move_test: +2 unsafe blocks (data free, session-thread round trip); the old unregister block is replaced by the round trip. Net P2 -13 (blocklist -15, move_test +2).

## Expected ASan class per group after the fix
- bug40_regress: clean, rc=0 (no `harness-test`).
- move_test: `harness-test` gone; `harness` (gtest TestInfo) remains, rc=1.
- resume_test: `harness-test` gone; `harness` remains.
- rename_test: `harness` only, unchanged.
- blocklist_test: no leak change expected.
