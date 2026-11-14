# RF3a-1 applied: review-fix pass for R16 (web.h), R17 (web.cc) and R09 (web_test)

Scope: `crates/libtransmission/src/web.rs`; `crates/libtransmission/src/tests/web_test.rs` (no change, see R09 below). Logs: `DEVIATIONS.md` (web.024, web.025 added; CORRECTION/WITHDRAWN lines for web.001-018), `UPSTREAM_BUGS.md` (CORRECTION UB-web-001, UB-web-002). Rulebook: RULEBOOK 1.4 (items 29, 31, 36, 38; "Not rulebook" A, B, G, H, K).

Line numbers: current `web.rs` (the reviews cite the committed `d9ec9f8` version; lines moved after BFA).

## R16 (web.h section)

Verdict of R16: sign-off, one cosmetic finding.

- R16-1 `web.rs:113` (`FetchOptions::new` struct literal on one line) → applied: one field per line (formatting only, field order unchanged).

## R17 (web.cc section)

| id | location (d9ec9f8) | rule | result | reason / where |
|---|---|---|---|---|
| R-1 | thread body and `&mut self` of `curlThreadFunc` | 1.4 item 38, R4.19 | partially applied | `curlThreadFunc` and `resumePausedTasks` now take `this: *mut tr_web__Impl` (DEV web.024); the curl thread never holds a whole-object `&mut`; every access is a short reborrow or place expression. Not applied to the caller-thread methods `fetch`, `startShutdown`, `Drop`, `is_idle` (they keep `&mut self`/`&self` and run under `tasks_mutex_`). Their overlap with the curl thread's raw accesses is a Stacked-Borrows question that only Miri can settle (RULEBOOK §12 open item); COORD to decide whether those methods also become raw. |
| R-2 | ctor: parent writes `curl_thread` after spawn; `Box::from_raw` while the thread runs | R4.8 (D-046), §12 | partially applied | The spawned closure now calls `curlThreadFunc(this_ptr)` with the raw pointer only. The parent writes `curl_thread`, a field the thread never reads. The final `Box::from_raw` stays: it is the R4.8 `Box<Self>` pattern and is the §12 `Box<Self>` retag open item. |
| R-3 | `fetch`: lock, then `&mut *self` for `Task::new` | §7, item 38 | applied | Lock taken through a raw pointer to the boxed mutex (DEV web.025, CORRECTION web.011). `Task::new(self, options)` takes `self` directly, the raw reborrow is removed (WITHDRAWN web.012). |
| R-4 | `curlThreadFunc`: guard from raw reborrow live across `wait_for`, `initEasy`, `resumePausedTasks` | §7 | applied | Guard from `(*mutex).lock()` where `mutex` is the boxed mutex (DEV web.025, CORRECTION web.019). The guard no longer borrows the Impl. |
| R-5 | queue `iter_mut()` held across `initEasy` (web.020) | R4.16 last bullet | applied (index form) | Index loop re-deriving the element through the list pointer each step (CORRECTION web.020). Pop-one-at-a-time was not used: a moved `Task` changes the address that `CURLOPT_PRIVATE` holds, which is wrong. |
| R-6 | `paused` `&mut` local live across `curl_easy_pause` (web.rs:1639-1669) | R4.16, R4.13 | applied | No `&mut` local is held across the FFI call; the map is read through `(*this)` at each step (`it` index form, original line structure kept). The reviewer's "fresh scan from the start" form was not used: it needs a different control-flow shape and is equivalent here because re-inserted handles carry a fresh timestamp. `[gap: stl map iterator]` kept. |
| R-7 | `onDataReceived` creates `&mut Task` / `&mut Impl` inside `curl_multi_perform` | §7 | applied | `curlThreadFunc` holds no `&mut Impl` across `curl_multi_perform`, so the callback's references are the only live ones. Confirmation is the Miri open item (§12). |
| R-8 | `remove_task`: `Task::drop` writes the Impl while `&mut self` is live | §7 | applied | `remove_task`/`timeout_task` return the removed task; callers drop it after the `&mut self` call (CORRECTION web.017). |
| R-9 | `<ctime>` tagged "already imported"; `<sys/socket.h>` tagged "already imported" with no `use libc;` | R4.26, §1.1 | applied | `<ctime>` tag corrected to `#include of C/C++ standard library`. `<sys/socket.h>` is followed by `use libc;` (no tag). |
| R-10 | `unsafe` C calls and raw derefs in the bodies of `pub unsafe extern "C" fn` without per-call `unsafe {}`/SAFETY | §7, Not rulebook B | applied | `onDataReceived` and `onSocketCreated` rewritten: each C call and raw deref in its own `unsafe` block with a SAFETY line; `unsafe` inside macro arguments hoisted to a `let` (item 36). |
| R-11 | `if (init; cond)` without outer block (`bundle`, `file`, `ua`) | R4.10, Not rulebook H | applied | Outer `{ }` added for all three. |
| R-12 | UB-web-002 has no anchor (web.cc:259-262, 736) | §3.2 | applied | `// [upstream-bug: UB-web-002]` above the `is_idle` return and above the running-task test in `curlThreadFunc`. UPSTREAM_BUGS CORRECTION UB-web-002. |
| R-13 | `using shared_unique_ptr = …` followed by a deviation line, not a tag | §1.1 | applied | Tag `[no-equivalent: alias; the guard type is struct … below]` directly after the line. The same fix is applied to the `multi_unique_ptr` and `easy_unique_ptr` aliases, which had the same pattern. |
| R-14 | `// SAFETY:` separated from `pub unsafe extern "C" fn onSocketCreated` by a deviation tag | §7, item 36 | applied | Order is deviation tag, SAFETY, fn. The same order is applied to the `bundle` line (web.007, web.022 before SAFETY). |
| R-15 | `paused_easy_handles.insert` for `emplace` (overwrites) | item 31, R4.15 | applied | `if !contains_key { insert }` (rule mapping; no DEV entry). |
| R-16 | DEVIATIONS web.001-020 cite `parts/web.cc.01.rs.part` | §8 (append-only) | applied | CORRECTION lines for web.001-018 (web.012 withdrawn, web.017/019/020 corrected above). |

R-1 and R-2 are the only partial items: the thread side is fixed, the caller-side `&mut self` and the `Box::from_raw` retag remain and need COORD and the Miri item.

Note on DEV web.023 (BFA): the `curl_thread_id` `OnceLock` is unchanged; it is still the source of the thread-id asserts.

## R09 (web_test.rs)

| finding | result | reason |
|---|---|---|
| `web_test.rs:135` EXPECT on helper thread (wrong-behaviour) | not applied in this pass | Item 29(b): `shim::gtest` provides a thread-safe failure sink; the test body does not change. `shim/gtest.rs` is uncommitted (SH2 working tree at the time of the build). The `[gap: EXPECT on a helper thread …]` tag stays until SH2 commits; then it is removed (item 17). |
| `web_test.rs:80` `unsafe { &*n_done_ptr }` without SAFETY (rule-violation) | already conforms | The committed file has the note on the statement above it (BFA added it: `// SAFETY: n_done lives in the caller's frame…` directly above `func(unsafe { &*n_done_ptr })`). Verified in the current file. |
| `web_test.rs:127, 153, 181` glue struct `tr_web__Mediator__Default` placed at end of file (rule-violation, low) | not applied | The struct is glue for the `[gap: default-constructed tr_web::Mediator]` construct, which has no upstream line of its own; it is placed after the last `//|` line, as glue is (R4.5). Moving it to the first use would put a struct inside a test body. The gap tag is at each use. |

## Verification

- `target/host/debug/line-check --upstream upstream crates/libtransmission/src/web.rs`: OK (2 sections, 1082 lines).
- `scripts/dev.sh cargo check -p libtransmission` (lib, with borrowck): clean, no warnings.
- `scripts/dev.sh cargo check -p libtransmission --tests`: clean once the other worker's `ip_cache_test.rs` compiled (it did not during the first runs: E0053 at 273/389/443, then E0425/E0422 for `LocalMockMediator`).
- `scripts/ci.sh` (`ci-logs/ci-run-p2w3-RF3a-1.log`): steps [a] fmt, [b] build --all-targets, [c] clippy -D warnings and [d] cargo test --workspace (384 passed, 0 failed, 7 ignored) pass. Step [e] line-check fails on `crates/libtransmission/src/ip_cache.rs:910` (upstream line 374 differs), another worker's file in progress; `web.rs` and `web_test.rs` are OK. The count-unsafe step did not run because [e] stopped CI. Not PASSED.
- `cargo test -p libtransmission -- --test-threads=1` (`ci-logs/cargo-test-p2w3-RF3a-1.log`): 384 passed, 0 failed, 7 ignored; `WebTest_*` 3/3 pass.
- pass-compare (`ci-logs/pass-compare-p2w3-RF3a-1.txt`, `tools/pass-compare/pass_compare.py` over the 32 upstream test files that have a Rust test module): 256 passed, 0 failed, 18 missing (the `dht_test` 12 and `watchdir_test` 6 cases, modules excluded from the build as in BFA), 5 extra (timer-test 4, ip-cache-test 1). Passed 256 matches the expected 256.

## Status

Counts: R16 1 (applied 1); R17 16 (applied 14, partial 2: R-1, R-2; not applied 0); R09 3 (applied/already conforms 1, deferred to SH2 1, not applied 1).

CI result: not PASSED (line-check of another worker's `ip_cache.rs`; count-unsafe not reached). pass-compare: 256/256 of the expected cases pass, 0 failed.

## RF3a-3

Residuals of `VR3a-1.md` (web.rs, web_test.rs). DEV web.026 plus CORRECTION lines for web.010/017/023/024.

- R-1 (two live whole-object `&mut` across threads): **done**. startShutdown, fetch, is_idle, deadline, deadline_exists, deadline_reached, get_easy, shared, remove_task, timeout_task, initEasy and `Task::new` are associated `unsafe fn` taking `*mut Impl` / `*const Impl` (field place expressions only, shared state under `tasks_mutex_` or atomics as upstream). `tr_web` holds a raw `*mut Impl` (no `Box<Impl>`); its methods forward the pointer. `Drop for Impl` became `Impl::destructor(this)` (shutdown, join, free), called from the new `Drop for tr_web`, so no `&mut Impl` is held across `join()`. web_test.rs needed no change for this.
- R-2 (spawner writes a field after spawn): **done**. The JoinHandle sits in a separate heap cell; `curl_thread` (raw pointer to it) is written before spawn, and the handle is stored through the cell. The constructor returns the raw pointer; the `Box::from_raw` reclaim is gone (the Box<Self> retag open item no longer exists). The mutex Box retag note: `tasks_mutex_` is still a Box field that is only read; leave to the §12 Miri item.
- Low 1, drop outside the lock (remove_task): **done by logging** (CORRECTION web.017 states the lock-release point).
- Low 2, item 36 order at the `static ver` (`CURLVERSION_NOW`): **done** (const and tag above the SAFETY line; count-unsafe has no MISSING).
- Low 3, stale gap tag at `web_test.rs:139`: **done** (tag removed, test body unchanged, helper-thread sink from SH2 applies).
- Mutex Box retag note, Miri §12: **not done** (noted in VR3a-1 as not a verdict item; COORD/Miri).

Verification: line-check web.rs OK. `scripts/ci.sh` (`ci-logs/ci-run-p2w3-RF3a-3.log`): final line `CI PASSED`. `cargo test -p libtransmission -- --test-threads=1` (`ci-logs/cargo-test-p2w3-RF3a-3.log`): 384 passed, 0 failed, 7 ignored. pass-compare (`ci-logs/pass-compare-p2w3-RF3a-3.txt`): 256 passed, 0 failed, 18 missing (dht 12, watchdir 6, excluded modules), 5 extra: 256/256.
