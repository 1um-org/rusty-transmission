# BUG-75 fixer note: ip_cache fetch closure leaks the cache allocation

Fix (ip_cache.rs, `prepare_global_addr_query`): the done closure now calls `weak.release()` (the `LeakUnrun` handle, made `mut`) after the upgrade/dispatch, on the session thread. Run path: the Weak is dropped, so the `Rc<tr_ip_cache>` allocation (ip_cache.rs:498) is freed once the cache is dropped. Unrun path (closure dropped on the curl thread at web shutdown): unchanged, `LeakUnrun::drop` forgets the Weak, as UNS-14 intended (a non-atomic Weak count must not be touched off the session thread).

Origin: port-only, introduced by UNS-14 (5ea1cd97), which added LeakUnrun but no release on the run path. Upstream holds a `weak_ptr` copy that is destroyed with the lambda. No behaviour change vs upstream, so no new DEV row; the existing `[deviation: ip_cache.018]` text still describes it (proposed addition if wanted: "the run path releases the handle").

Regression test: `tests::ip_cache_test::uns14_done_handle::run_done_closure_releases_weak_handle` (captures the fetch options, runs the done closure, asserts `Rc::weak_count` drops by one). Before: FAILED (left 2, right 1), ci-logs/gr-A68-BUG75-before.log; after: ip_cache filter 7 passed, gr-A68-BUG75-after.log. Clippy -D warnings (libtransmission all-targets) and fmt clean: gr-A68-BUG75-lint.log.

ASan (gr-A68-BUG75-asan-after.log, groups tests::ip_cache_test, torrent_ctor): torrent_ctor has no rust-project leak any more. tests::ip_cache_test still shows exactly ONE ip_cache.rs:498 object (184 B): the pre-existing test `unrun_done_closure_dropped_off_thread_leaves_counts`, which by design leaks an unrun closure's Weak (the LeakUnrun contract). Needs an asan-allow.txt row for group tests::ip_cache_test, site `ip_cache.rs:498` (docs/audit/asan-allow.txt is not on this unit's file list; paperwork/COORD adds it).

Other `LeakUnrun` sites (not edited, outside file list):
- rpcimpl.rs:5150 (state.take() on run path at 5152): ok, moved out and dropped on run.
- announcer_http.rs:365 (`release()` in the done path) and 1133 (`d.take()`): ok.
- announcer_http.rs:211-220 `SharedAnnounce`: released at :365; ok.
No other site has this defect.

Unsafe count ip_cache.rs: 5 before, 5 after (grep -c unsafe); none removed, none added, none moved.

## BUG-75b follow-up (review)
- The UNS-14 unrun-closure test leaks one weak handle on purpose, so ASan showed one `ip_cache.rs:498` object in group `tests::ip_cache_test`. The test is moved, assertions unchanged, into `#[cfg(test)] mod uns14_unrun_leak_tests` at the end of `ip_cache.rs` (asan.sh group `ip_cache`). Old full name: `tests::ip_cache_test::uns14_done_handle::unrun_done_closure_dropped_off_thread_leaves_counts`; new: `ip_cache::uns14_unrun_leak_tests::unrun_done_closure_dropped_off_thread_leaves_counts`. Mocks (`Capture` and its fields, `IPCacheTest__MockMediator.timer_maker_`) are `pub(crate)`, not copied.
- `docs/audit/asan-allow.txt`: row `BUG-75-unrun / ip_cache / ip_cache.rs:498` with a reason comment.
- Done closure now uses the `take()` form (`if let Some(w) = weak.take() { if let Some(ptr) = w.upgrade() {..} }`); a second call cannot panic; behaviour unchanged.
- Unsafe: unchanged in total (the test's one `unsafe` block moved from ip_cache_test.rs to ip_cache.rs; no site removed, one moved).
- Evidence: ci-logs/gr-A68-BUG75-after2.log (7 ip_cache tests ok), gr-A68-BUG75-asan-after2.log (asan rc 0; ip_cache "allowed"; tests::ip_cache_test harness only), gr-A68-BUG75-clippy2.log (clippy -D warnings + fmt rc 0).
