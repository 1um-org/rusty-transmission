# VC3a: verification of RF3a-3 (f59d4c3) and RF3a-2 (6766309), and sub-wave 3a evidence

Reviewer: VC3a (role R). Scope: `crates/libtransmission/src/web.rs`, `crates/libtransmission/src/tests/web_test.rs` at f59d4c3; `crates/libtransmission/src/ip_cache.rs` at 6766309.

## Part 1: verdicts

| file | verdict | residual |
|---|---|---|
| `crates/libtransmission/src/web.rs` | **sign-off** | 2 cosmetic notes (below) |
| `crates/libtransmission/src/tests/web_test.rs` | **sign-off** | none |
| `crates/libtransmission/src/ip_cache.rs` | **sign-off** | none (line-check OK, behaviour unchanged) |

### web.rs (f59d4c3)

- VR3a-1 R-1 (two live whole-object `&mut` on two threads): resolved. Every Impl method reached from the curl thread or the caller takes `this: *mut tr_web__Impl` (or `*const`) with field place expressions. The only `&mut self` on Impl is `share_setopt`, which runs in the constructor before the thread is spawned. `tr_web` holds a raw pointer; its `&mut self` methods forward it. `Drop` for Impl is replaced by `Impl::destructor(this)`, called from `Drop for tr_web`; no `&mut Impl` is held across `join()`.
- VR3a-1 R-2 (spawner writes an Impl field after spawn): resolved. The JoinHandle lives in a separate heap cell that the curl thread never reaches; `Box::from_raw` reclaim of the constructor is gone.
- VR3a-1 low items: item-36 order at `CURLVERSION_NOW` fixed; `web_test.rs:139` gap tag removed; drop-outside-lock logged under DEV web.017.
- Deviation tags and `[upstream-bug:]` anchors in the three files all resolve to logged ids (DEV web.026 and CORRECTION lines). No `//|` line changed.
- Unsafe: `scripts/count-unsafe.sh` exit 0; web.rs 173 unsafe / 171 SAFETY lines, no MISSING. Every new unsafe has SAFETY directly above (item 36 order).
- Mutex Box retag (RF3a-3 note, §12 Miri item): not a rule violation and no wrong behaviour shown. `Impl` is never moved or passed as a `Box` after `Box::into_raw`, so no retag of the Box occurs in the current code. Stays an open Miri item. Hardening option: store `tasks_mutex_` as `*mut Mutex` like the curl_thread cell.
- Cosmetic 1: DEV web.017 CORRECTION says the removed task is dropped after the tasks_mutex_ guard is released. Both `remove_task` call sites are in `curlThreadFunc` (only the curl thread drops the task), and the caller's enclosing curl-thread lock appears to still be held at those sites. The lock-release wording applies to remove_task's own guard only. Verify and reword the log line.
- Cosmetic 2: several `unsafe fn` bodies (`deadline_reached`, `Task::new`, `destructor`) contain unsafe operations without a per-operation `unsafe {}` block. The fn-level SAFETY covers them; a style note only.

### web_test.rs (f59d4c3)

- Only change: the gap tag at line 139 removed; test body unchanged. The helper-thread failure sink from SH2 (`shim/gtest.rs`) makes item 29(b) applicable. No test weakened.
- The test calls `startShutdown`/`fetch`/`is_idle` on `tr_web` (wrapper, not Impl); no Impl aliasing from the test.

### ip_cache.rs (6766309)

- The only change moves the `unset_global_addr` wrapper impl block after the helper body and tags it `[deviation: ip_cache.015]`. No statement changed: the helper body and the wrapper call are byte-identical in content.
- `scripts/ci-inner.sh` line-check step passes for ip_cache.rs (run directly: `OK crates/libtransmission/src/ip_cache.rs (2 sections, 558 lines)`); the CI run `ci-logs/ci-run-p2w3-3a.log` reports CI PASSED.
- Behaviour unchanged: the same lock and the same call on the same arguments.

## Part 2: evidence (sub-wave 3a)

Logs: `ci-logs/ci-run-p2w3-3a.log`, `ci-logs/cargo-test-p2w3-3a.log`, `ci-logs/pass-compare-p2w3-3a.txt`, `ci-logs/count-stubs-p2w3-3a.txt`, `ci-logs/count-unsafe-p2w3-3a.txt`. All cargo runs under the cargo lock (D-064).

### Evidence

- `scripts/ci.sh` final line: `CI PASSED` (exit 0).
- `cargo test --workspace` (run via `scripts/dev.sh`, the dev image): 47 test binaries, **433 passed, 0 failed, 7 ignored**. The lib unittests alone are 384 passed, 0 failed, 7 ignored (same as RF3a-1 and RF3a-3). The workspace figure differs from W2's 387 because W2 used a different basis; I did not reconcile the 387 figure against the W2 log (not re-read here), so the 433 total should be taken as the new workspace count, with the 384 lib figure as the like-for-like comparison.
- A first `cargo test --workspace` run was executed directly on the host and failed (cmake missing for `tr-libevent-sys`); the log was overwritten by the dev-image rerun above. The host run is not evidence.
- pass-compare (`tools/pass-compare/pass_compare.py`, 32 upstream test files of `ci-logs/pass-compare-p2w3-RF3a-3.txt`, against the fresh cargo log): **256 expected, 256 passed, 0 failed, 18 missing, 5 extra**. Missing: dht-test 12 and watchdir-test 6 (modules excluded from the build, as in BFA). Extra: timer-test 4 and ip-cache-test 1 (DISABLED_/SKIP cases). Exit code 1 is because of the 18 missing and 5 extra; the passed count is 256/256 as expected.
- `scripts/count-stubs.sh`: 8 stub files, 218 forward-stub items.
- `scripts/count-unsafe.sh`: total unsafe 1413, SAFETY 1407, MISSING 0 (exit 0).
- `grep -rc '\[gap:' crates/libtransmission/src`: total 185. In 3a files: web.rs 6, ip_cache.rs 2, tests/web_test.rs 4, tests/ip_cache_test.rs 1.
- DEV ids: 365 (`grep -c '^DEV '` on DEVIATIONS.md). W2's 246 used the same prefix form per `ci-logs/counts-p2w2.txt`; the count increase includes all W3 layers.
- UB entries: 47 (`grep -c '^## UB-'` on UPSTREAM_BUGS.md). W2 recorded 41.
- Duplicate DEV ids: none. Duplicate UB ids: none.
- `unimplemented!`/`todo!` outside `src/stubs/`: none.
