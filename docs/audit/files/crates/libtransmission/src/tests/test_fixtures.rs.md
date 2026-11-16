# crates/libtransmission/src/tests/test_fixtures.rs
lines: 1127 | unsafe: 48

## BUG?
- crates/libtransmission/src/tests/test_fixtures.rs:697,709,715,726 — `this_ptr` is a raw alias of `&mut self` that the verify callback and `stop_waiting` dereference while `self.verified_mutex_` and `self.verified_cv_` are also borrowed through `self`; a Stacked Borrows aliasing hazard even though the mutex serialises access.
- crates/libtransmission/src/tests/test_fixtures.rs:943,963 — same aliasing pattern in `blockingTorrentVerify`: `this_ptr` is dereferenced in `stop_waiting` (963) while `self.verified_cv_.wait_for` (969) reborrows `self`.
- crates/libtransmission/src/tests/test_fixtures.rs:633,640 — the `EXPECT_NE` at 633 is non-fatal, yet `settings_map` is dereferenced at 640 (and 647, 654, 659, 667) even when `get_if` failed and the pointer is null.
- crates/libtransmission/src/tests/test_fixtures.rs:947,950 — the `EXPECT_NE` on `tor->session` at 947 is non-fatal, yet 950 dereferences `(*tor).session` unconditionally.
- crates/libtransmission/src/tests/test_fixtures.rs:733,969 — the `wait_for` return value is discarded, so a 20 s timeout silently returns `tor` as if it were verified (same as the `//|` upstream line 732, but still a lost signal).
- crates/libtransmission/src/tests/test_fixtures.rs:843,856 — `tr_sys_file_open` is called without an error out-param and `tr_sys_file_write` results are ignored in the per-byte loop, so a failed open yields missing or empty fixture files with no diagnostic.
- crates/libtransmission/src/tests/test_fixtures.rs:463,481 — `n_left.wrapping_sub(n)` hides a write that reports `n > n_left`, after which `left.add(n)` at 479 walks past the buffer; a successful zero-byte write also loops forever because there is no progress guard.
- crates/libtransmission/src/tests/test_fixtures.rs:833 — `base` is a `*const c_char` from `tr_sessionGet*Dir`, but it is borrowed as `&(base as *const u8)` inside the `tr_pathbuf::new__2` tuple rather than as a C string; confirm `tr_pathbuf` reads it as a NUL-terminated byte string or the path is wrong.
- crates/libtransmission/src/tests/test_fixtures.rs:298,330 — the return value of `tr_sys_dir_create_temp` (298) and the error out-param of `tr_sys_dir_get_current` (330) are ignored, so a failed sandbox creation is not reported.

## UNSAFE
- crates/libtransmission/src/tests/test_fixtures.rs:93,99,117,121,347,398,403,497,517 — removable-with-refactor (walk and name helpers take `&[u8]` or `&Path` and use `std::fs::read_dir`) — `cstr_to_sv` only re-views C strings that the tr_sys_* calls return; byte slices make the view unnecessary.
- crates/libtransmission/src/tests/test_fixtures.rs:319,323 — removable-trivially (`std::env::var_os("TMPDIR")`) — `libc::getenv` plus `cstr_to_sv` is a direct std replacement.
- crates/libtransmission/src/tests/test_fixtures.rs:574 — removable-with-refactor (`createFileWithContents__3` takes `&[u8]` payload instead of `*const c_void`, removing the `strlen` call) — the length is known from the buffer.
- crates/libtransmission/src/tests/test_fixtures.rs:590 — FFI-required — `libc::sync()` has no safe wrapper.
- crates/libtransmission/src/tests/test_fixtures.rs:211 — FFI-required — `event_base_loop` is libevent FFI.
- crates/libtransmission/src/tests/test_fixtures.rs:479 — removable-with-refactor (advance a `&[u8]` slice with `buf = &buf[n..]` instead of `left.add(n)`) — pointer arithmetic is only needed for the raw-pointer write loop.
- crates/libtransmission/src/tests/test_fixtures.rs:640,647,654,659,667,1026,1029 — removable-with-refactor (`get_if_mut()` once to obtain `Option<&mut tr_variant__Map>` instead of a raw pointer from `map_or(null_mut)` re-dereferenced at every use) — each use repeats the same SAFETY argument.
- crates/libtransmission/src/tests/test_fixtures.rs:709,712,715,726,963 — removable-with-refactor (have the callback capture an `Arc<(Mutex<Vec<*mut tr_torrent>>, Condvar)>` and drop `this_ptr`) — removes the aliasing hazard listed under BUG?.
- crates/libtransmission/src/tests/test_fixtures.rs:798,804,812,818,824,827,846,854,875,895,898,902,924,929,946,950 — FFI-required — dereferences of raw `tr_ctor*`, `tr_torrent*`, `tr_session*` and `tr_torrent_metainfo*` returned by the C-style API.
- crates/libtransmission/src/tests/test_fixtures.rs:1072 — removable-with-refactor (`settings()` returns `&mut tr_variant` so `sessionInit` needs no raw pointer) — the pointer only exists to pass the shared settings into `sessionInit`.

## RUSTIFY
- crates/libtransmission/src/tests/test_fixtures.rs:88 — raw C-string callback `FnMut(*const c_char)` with a manual `tr_sys_dir_*` loop; use `&Path` with `std::fs::read_dir` recursion.
- crates/libtransmission/src/tests/test_fixtures.rs:294,296,302 — NUL-terminated buffer built with `push(0)`/`pop()` around out-param style tr_sys calls; a `CString`-based helper avoids the manual NUL juggling.
- crates/libtransmission/src/tests/test_fixtures.rs:315,319 — `getenv` returns a raw pointer that is checked for null; `std::env::var_os("TMPDIR")` is the idiomatic form.
- crates/libtransmission/src/tests/test_fixtures.rs:328,427,444,499,501,505 — `tr_error` out-params (`Option<&mut tr_error>`, `tr_error::new()`, `operator_bool()`) stand in for `Result`; return `Result` from the helpers.
- crates/libtransmission/src/tests/test_fixtures.rs:455,463,477 — manual `while n_left > 0` loop advancing a raw `*const u8` with counted writes; a `write_all` over a `&[u8]` slice is the idiomatic form.
- crates/libtransmission/src/tests/test_fixtures.rs:631,1023 — `get_if` result converted to a raw `*mut` via `map_or(null_mut, ...)`; use `Option<&mut _>` instead.
- crates/libtransmission/src/tests/test_fixtures.rs:683,685,687 — `SessionTest__ZeroTorrentState(u8)` with associated consts stands in for `enum class`; use a Rust `enum`.
- crates/libtransmission/src/tests/test_fixtures.rs:816,819,847,851,858 — manual `while` index loops with `wrapping_add` counters; `for i in 0..n`, and the per-byte write loop at 851-858 should be a single write of a buffer sized `file_size`.
- crates/libtransmission/src/tests/test_fixtures.rs:1046,1051 — nullable raw `session_: *mut tr_session` tested with `is_null()`; `Option<NonNull<tr_session>>` expresses this directly.
- crates/libtransmission/src/tests/test_fixtures.rs:1104 — `settings_: SharedPtr<tr_variant>` is used only as owned storage with `reset()`; `Option<Box<tr_variant>>` fits if nothing else holds it (verify before changing).

## DRY / YAGNI / KISS
- crates/libtransmission/src/tests/test_fixtures.rs:143,186 — `waitFor` and `waitFor__3` duplicate the deadline/poll loop and differ only in pumping `event_base_loop` (209); factor one `wait_until` helper.
- crates/libtransmission/src/tests/test_fixtures.rs:721,958 — identical `stop_waiting` closure and `verified_cv_.wait_for` appear in `createTorrentAndWaitForVerifyDone` (721-733) and `blockingTorrentVerify` (958-969).
- crates/libtransmission/src/tests/test_fixtures.rs:641,655 — default-dir setup for download and incomplete dirs is repeated (path build, create, assign); one helper covers both.
- crates/libtransmission/src/tests/test_fixtures.rs:629,1021 — identical `get_if::<tr_variant__Map>()` null-pointer preamble repeated in `sessionInit` and `quietSettings`.
- crates/libtransmission/src/tests/test_fixtures.rs:414,492,533 — `errno` save/restore repeated in three functions; a single scope guard suffices.
- crates/libtransmission/src/tests/test_fixtures.rs:488,529 — `createTmpfileWithContents` and `createFileWithContents` duplicate the buildParentDir/write/close/sync sequence, and the `__2`/`__3` overloads at 561-577 wrap the same call.
- crates/libtransmission/src/tests/test_fixtures.rs:428,544,644,663,840,843 — `tr_sys_dir_create__2(..., TR_SYS_DIR_CREATE_PARENTS.0 as i32, 0o700, ...)` and the `WRITE|CREATE|TRUNCATE` flag expression are each repeated inline.
- crates/libtransmission/src/tests/test_fixtures.rs:36,56 — individual `use crate::...::*` lines duplicate the blanket `use crate::*;` at line 1 (KISS).
- crates/libtransmission/src/tests/test_fixtures.rs:84 — `file_func_t` alias is not referenced by any code in this file; `depthFirstWalk` (88) takes `&mut dyn FnMut` directly (YAGNI).
- crates/libtransmission/src/tests/test_fixtures.rs:413 — TEST-ONLY: `buildParentDir` has no caller outside this file's `SandboxedTest` methods.
- crates/libtransmission/src/tests/test_fixtures.rs:444 — TEST-ONLY: `blockingFileWrite` has no caller outside this file's `SandboxedTest` methods.

## COMPLEXITY
- crates/libtransmission/src/tests/test_fixtures.rs:743 — `zeroTorrentInit`: roughly 10 branches (if state, while i, while j, several ternaries at 824, 828, 831, 854), nesting depth 5.
- crates/libtransmission/src/tests/test_fixtures.rs:88 — `depthFirstWalk`: roughly 6 branches, nesting depth 5 (if info, if odir, loop, if name, if not dot).
- crates/libtransmission/src/tests/test_fixtures.rs:444 — `blockingFileWrite`: roughly 4 branches, nesting depth 3 (while, if, break).

## REWRITE?
yes — The directory walk, per-byte write loop, errno and out-param handling, and raw `this_ptr` aliasing would each be simpler and safer in idiomatic Rust; the file is test-only infrastructure, so the change is low-risk.
