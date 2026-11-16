# Phase 6 review R7: p6-u13 (tr_udp.rs, tr_lpd.rs) and p6-u14 (session_thread.rs, torrent_ctor.rs, bandwidth.rs)

Reviewed with `git diff $(git merge-base port <b>) <b>`; line numbers are on the branch (p6-u13 ab89a30, p6-u14 aed74d6). Read in full: every changed `crates/` diff (tr_udp.rs, tr_lpd.rs; session_thread.rs, torrent_ctor.rs, bandwidth.rs, the 5 rpcimpl.rs call sites), `docs/phase6/u13.md`, `docs/phase6/u14.md`; shim `slice_from_raw_parts` and `cstr_to_sv` consulted (both are null/zero-length tolerant). Tests were not re-run; `ci-logs/ci-p6-u13.log` and `ci-logs/ci-p6-u14.log` both end with CI PASSED, line-check OK for all touched files.

Totals: p6-u13 0 high / 0 medium / 5 low; p6-u14 0 high / 0 medium / 5 low. Verdict: merge both (lows can be folded in by the integrator).

## Per-module unsafe (count-unsafe, tests in the same file included; baseline measured on `port`)

| Module | Baseline | Branch (all) | of which tests | Z2 |
|---|---|---|---|---|
| tr_udp.rs | 44 | 27 | 2 | ok (shrinks) |
| tr_lpd.rs | 49 (47 SAFETY on `port`) | 23 / 23 SAFETY | 0 | ok |
| session_thread.rs | 28 | 23 | 1 | ok |
| torrent_ctor.rs | 14 | 7 | 3 | ok |
| bandwidth.rs | 12 | 7 | 0 | ok |
| rpcimpl.rs (caller edit only) | 117 | 117 | 0 | unchanged |

The 4 new-test unsafes of p6-u14 are session_thread.rs:824 and torrent_ctor.rs:942, 971, 973; the 2 of p6-u13 are tr_udp.rs:668 and :684. No module file grows; all five stay below baseline. See R7-4, R7-7, R7-8 for removing them.

## What was checked and found fine

- Line mapping: the sequence of `//|` / `//@ upstream` comment lines is byte-identical base vs branch in all six changed source files (grep + diff = 0 lines); `[deviation:]` tags only added (tr_udp.200/.201/.202, tr_lpd.200/.201, session_thread.012, bandwidth.007, torrent_ctor.103/.104), none dropped; every touched file passes line-check in both CI logs.
- Every remaining `unsafe` has a `// SAFETY:` directly above (count-unsafe SAFETY >= unsafe in all five modules, 0 MISSING).
- No test weakened, deleted or ignored: only additions (`p6_u13_tests` x2, `p6_session_thread_tests`, `p6_ctor_tests`, `p6_bandwidth_tests`); ignored count stays 14 in both logs.
- No new panic reachable from callers: `parent_ref().unwrap()` (bandwidth.rs clamp) and `parent_mut(..).unwrap()` (notify_bandwidth_consumed) are each guarded by the preceding `!parent_.is_null()`; `buf[..recv_len]` in tr_udp is a fixed `[u8; 8192]`; `&foreign_msg` is `[u8; 1400]` = `MaxDatagramLength`, so the recvfrom length is unchanged; `&buf[..n_read]` has `n_read <= 8191`.
- p6-u13 socket/sockaddr handling: `sys_setsockopt<T>` passes `size_of::<T>()` which equals the old explicit sizes for every call (i32, ip_mreq, ipv6_mreq, in_addr, u32; `AnnounceScope` is the same i32 const as before); `sys_bind` / `sys_recvfrom` keep the caller's `sslen` / `fromlen` (initialised to `size_of::<sockaddr_storage>()`); `sys_sendto` in tr_lpd passes the whole `sockaddr_in` / `sockaddr_in6` with `size_of` as `sizeof(mcast_addr_)` upstream; `copy_sockaddr` copies `min(len, size_of::<T>(), size_of::<storage>())` = 16 / 28, same bytes as the old memcpy of 16 / 28; the destination types are `CPlain` (all-zero valid).
- p6-u13 buffer lifetimes: the receive buffer, the storage and `fromlen` are locals reborrowed per call; `from_sa(&mut from)` is re-derived for every consumer (DHT, announcer, uTP) so no raw pointer outlives an exclusive borrow, and each consumer uses it only during its call. `from_str(&from)` reads the storage after the packet handlers have returned, as before. libevent callbacks (`event_callback` in both files, `Some(Self::event_callback)`, user-data pointers) are untouched.
- p6-u13 errno: no call is inserted between a failing libc/libevent wrapper and the `shim::errno()` / `sockerrno!()` read (nonblocking, bind, init paths, the `sendto` error path where `strerror_sv(shim::errno())` is the same expression order as before); the wrappers are plain forwarding fns and the null-event early return does not touch errno.
- p6-u13 LPD parsing: `ParsedAnnounce<'a>` borrows from `msg` (a slice of the local `foreign_msg`), `parseAnnounceMsg` returns `ParsedAnnounce<'_>`; the same `&walk[..end]` / `&announce[..end]` subslices are stored, the cookie comparison is a content comparison as before, and the loop over `info_hash_strings` is unchanged. `makeAnnounceMsg` size arithmetic and `Vec::extend(map(torrent_info_hash_str))` equal the old `shim::transform` + `back_inserter`. The new tests exercise a round trip, truncated input and an empty cookie.
- p6-u14 libevent lock/cond callbacks (the six `evthread_*` callbacks, `evthread_set_*`) are not in the diff. `on_work_available_static` and `ToggleLooping` keep their `extern "C"` signatures; only the user-data type changes from the whole object to `Shared`, and both the `event_new` argument (`Arc::as_ptr`) and the `event_base_once` argument (`&Shared` of the thread's Arc) are consistent with the cast in the callback. The event is dropped before `shared_` (field order), and the thread, which holds the other Arc, is joined before the destructor ends.
- p6-u14 destructor: the lock is still held across `thread_.join()` as before (and as upstream), the queue is drained after the join through `Arc::get_mut` (the thread's Arc is gone because the thread closure has finished), so queued closures are still dropped before the event and event base. `thread_id_` becoming a `OnceLock` set while the is-looping lock is held keeps the `am_in_session_thread()` results (false until set, then equal to the old comparison). No `unsafe impl Send/Sync` was added.
- p6-u14 bandwidth: the Box returned by `new` is the same heap object `set_parent` registers in the parent's `children_` (moving the Box does not move the object), so the parent/child pointers still point at the right address; `deparent` removes the child via the same `remove_child(.., self as *mut)`; `parent_mut` takes the field so the `band_` guard in `notify_bandwidth_consumed` still borrows a different field. `allocate`: one `&mut *io.get()` per iteration, used only for the calls that previously derefed it, same call order (flush, priority, push_back of the raw pointers).
- p6-u14 torrent_ctor: no ownership change visible to callers: `tr_ctorNew` / `tr_ctorFree` (`Box::into_raw` / `Box::from_raw`, one SAFETY'd unsafe) are not touched, so no double free or leak change; `set_files_wanted` / `set_file_priorities` copy the slice (`to_vec`) as `assign` did; `n_files == 0` with a null pointer yields an empty slice via `shim::slice_from_raw_parts`; null strings still read as empty (`cstr_to_sv` returns "" for null, equal to the old substitution of `c""`). All callers of the changed signatures are updated (rpcimpl.rs x5; the other `set_files_wanted` / `set_file_priorities` hits are `tr_torrent` methods, not `tr_ctor`).

## Findings

### R7-1 LOW (p6-u13): `sendto` builds a Rust slice over the destination sockaddr
`crates/libtransmission/src/tr_udp.rs:621-622` (`sys_sendto` at :82)

`sys_sendto(.., to: &[u8])` is fed `shim::slice_from_raw_parts(to as *const u8, tolen as usize)`. Before, only the kernel read `to` / `tolen`; now a `&[u8]` of `tolen` bytes is created, which is UB if a caller passes `tolen` larger than the object behind `to` or if some bytes are uninitialised (padding of a `sockaddr_in` is the usual case). The three callers (session.rs:292, announcer_udp.rs:768 with a `sockaddr_storage` and `sslen`, tr_utp.rs:206 libutp) pass consistent lengths and zeroed storage, so nothing is wrong today, but the SAFETY note ("the caller guarantees ... for tolen bytes") is a new Rust-level requirement that upstream never had and Miri (M-01 list) would check.
Fix: keep `to` as a pointer: `fn sys_sendto(sock, buf: &[u8], to: *const libc::sockaddr, tolen: libc::socklen_t)` with the single unsafe inside it (buf as slice stays), and call it from `sendto` with no slice for `to`; the unsafe count stays 25, and the test at :660 passes `&to as *const _ as *const sockaddr` (removing its from_raw_parts unsafe, R7-4).

### R7-2 LOW (p6-u13): `sys_event_add` changes the failure behaviour (documented, not a pure refactor)
`crates/libtransmission/src/tr_udp.rs:63-70`, `crates/libtransmission/src/tr_lpd.rs:229-235`

A null event (`event_new` failed) used to reach `event_add(NULL)` (libevent crash); now `-1` is returned and every call site ignores it, so the socket silently never gets read. The unit doc (section 3) and the DEV rows tr_udp.200 / tr_lpd.200 state it, so this is an accepted deviation of an unreachable path, but it does break the "no behaviour change" brief literally.
Fix: keep it, and have the integrator list it explicitly in the Phase 6 behaviour-change summary (or drop the null check to be byte-for-byte upstream).

### R7-3 LOW (p6-u13): seven wrapper fns are duplicated in both modules, and two are over-generic
`crates/libtransmission/src/tr_udp.rs:52-115` and `crates/libtransmission/src/tr_lpd.rs:194-250`

`sys_socket`, `sys_setsockopt`, `sys_bind`, `sys_recvfrom`, `sys_event_add`, `strerror_sv`, `address_of_storage` are textually identical (7 unsafe each). `sys_setsockopt<T: Copy>` and tr_lpd's `sys_sendto<T: Copy>` accept any `Copy` type, including ones with padding (the kernel would read uninitialised bytes) or non-sockaddr types; the private scope and the current call sites keep it correct.
Fix (follow-up unit, not a merge blocker): one shared `pub(crate)` helper module (utils_ev.rs or net.rs) cuts 7 unsafe once; bound the generics with the `CPlain` trait that tr_lpd.rs already has (`T: CPlain`), which also documents the "no padding / plain data" requirement.

### R7-4 LOW (p6-u13): two unsafe in the tr_udp.rs test module
`crates/libtransmission/src/tr_udp.rs:668` (`from_raw_parts` over a `sockaddr_in`, with an unneeded `&mut to` cast) and `:684` (`mem::zeroed` of a `sockaddr_storage`)

Z2 is met (27 < 44), but these two count against the module file. `:684` can use the storage that `tr_socket_address::to_sockaddr` returns (as the test at :690 already does) or a `CPlain`-style safe constructor; `:668` disappears if R7-1 is applied (pass the pointer and length). Alternatively move `p6_u13_tests` to `crates/libtransmission/src/tests/p6_udp_test.rs` (wrappers `pub(crate)`), which keeps the module file at the 25 production unsafes. tr_lpd.rs's tests are already unsafe-free.

### R7-5 LOW (p6-u13): stale or inaccurate documentation text
`DEVIATIONS.md` rows tr_lpd.004 (line 639), tr_lpd.005 (663), tr_lpd.015 (sites 1029, 1299, 1326), tr_udp.100-114, net.024 locators and wording; `crates/libtransmission/src/tr_lpd.rs:245-249`

Line numbers in the existing rows shift by +86 (tr_lpd) / +60 (tr_udp) after the helper blocks; the tr_lpd.016 replacement row text is given in the doc and is right. The SAFETY of `torrent_info_hash_str` says the pointee "stays live while the entry does", but the entry only holds a view into the mediator's torrent info string, so its validity is not tied to the `TorrentInfo` value (the signature's elided lifetime is merely conservative).
Fix: integrator refreshes the line numbers with the new rows; reword the SAFETY as "the view points into the mediator's torrent info, which outlives the call (string_view contract)". Also: the integrator needs `p6-refactor` in `tools/devcheck/devcheck.py` CATS before the tr_udp.200-202 / tr_lpd.200-201 rows (same gap the u14 doc reports; the u13 doc does not mention it).

### R7-6 LOW (p6-u14): test creates a second `&mut` to the boxed session thread
`crates/libtransmission/src/session_thread.rs:~815-830` (test `run_from_another_thread_queues_and_run_from_session_thread_is_inline`, unsafe at :824)

`ptr = &mut *st as *mut dyn ..` is created, then `st.queue(..)` reborrows `st` (invalidating `ptr` under Stacked/Tree Borrows), and the closure on the session thread then does `&mut *p.0` while the main thread still owns `st`. It works in practice (main thread only waits) and the SAFETY explains the lifetime, but it is an aliasing violation Miri would flag.
Fix: no unsafe at all: wrap the object once, `let st = Arc::new(shim::AssertSend(std::sync::Mutex::new(create().unwrap())))`, queue the closure with a clone of the Arc, lock inside the closure and call `run`; the main thread must not hold the lock while waiting (it only calls `lock().queue(..)` then `recv_timeout`). That drops session_thread.rs to 22 (all production) and removes the Miri hazard.

### R7-7 LOW (p6-u14): two avoidable unsafe in the torrent_ctor tests, and a leak if an assert fails
`crates/libtransmission/src/torrent_ctor.rs:942, 971` (and :973 for the session)

The tests call `tr_ctorNew`, deref the raw pointer, and free with `tr_ctorFree` at the end; a failing assertion leaks the ctor. `tr_ctor::new(session)` returns the value directly.
Fix: `let mut c = tr_ctor::new(this.session_);` (no unsafe, dropped on unwind) in both tests; keep one `&*this.session_` (the SAFETY at :972 is fine). torrent_ctor.rs then has 4 + 1 = 5 unsafe. If the C-API wrappers should keep being exercised through `tr_ctorNew`, keep exactly one test that does and frees it.

### R7-8 LOW (p6-u14): `tr_session_thread_impl__Shared` is `pub` and the `Arc::get_mut` drain is silent on failure
`crates/libtransmission/src/session_thread.rs:733` and `:516`

`pub struct tr_session_thread_impl__Shared` needlessly widens the module surface (all fields are private, only module-internal fns use it); `pub(crate)` or private suffices. `if let Some(shared) = Arc::get_mut(..)` silently skips the drain if some other Arc existed; today the only other Arc (the thread's) is gone after `join()`, and the queue would still be dropped when `shared_` drops (just after the event and event base instead of before), so the effect would be an ordering change only.
Fix: make the struct `pub(crate)` (or private); optionally add `debug_assert!(Arc::get_mut(&mut self.shared_).is_some())` before the `if let` so a future second Arc is caught in tests.

### R7-9 LOW (p6-u14): DEVIATIONS rows that the change makes false
`DEVIATIONS.md` session_thread.008 (line 541: "thread_id_ is Option<ThreadId>", also line 729), session_thread.004/.009 locators; bandwidth.002 / .006 / .003 locators (the file grew by about 13 lines from line 506 on); the doc's four new rows are otherwise correct

`thread_id_` is now `OnceLock<ThreadId>` inside `Shared` (session_thread.012 mentions the OnceLock but does not replace .008). The u14 doc also reports that `p6-refactor` is not in the devcheck CATS yet.
Fix: integrator rewrites session_thread.008 to "thread_id_ is a OnceLock set once after the thread is spawned" and refreshes the locators, and patches devcheck CATS first.

### R7-10 LOW (p6-u14): `c_arg_sv` / `c_arg_slice` are safe fns that dereference raw pointers
`crates/libtransmission/src/torrent_ctor.rs:556, 563`

Both return `&'a` with an unbounded lifetime from a raw pointer without being `unsafe fn`, so any module-private caller can create a dangling `&'static`-like slice; the doc explains the choice (every public `tr_ctor*` fn of this module already takes raw pointers as safe fns, as upstream's C API trusts its caller) and the lifetime never escapes a statement today (the results are copied immediately by the setters).
Fix: none needed to merge. If wanted, drop the free lifetime parameter (return a slice tied to a local, e.g. `fn c_arg_sv(p: *const c_char) -> Vec<u8>`, copying) so a dangling borrow cannot be created; making them `unsafe fn` would only move the unsafe to the call sites.

## Not findings (noted for the record)

- Miri was not run for either branch. The bandwidth parent/child graph stores `self as *mut` of a Box that is later moved (same pattern as before the change through `Box::from_raw`); no new hazard, but the new `p6_bandwidth_tests` and the `Shared` pointer passed through libevent would be good additions to the Phase 4 Miri list.
- `tr_lpd.rs` on `port` shows 49 unsafe / 47 SAFETY in `count-unsafe` (also in the p6-u14 log, which has not integrated u13); the p6-u13 branch is 23 / 23, so the integrated result is clean.
- `DEVIATIONS.md` / `LEDGER.csv` rows for both units are supplied ready-to-paste in the unit docs; the only thing missing is R7-5 / R7-9 above.
