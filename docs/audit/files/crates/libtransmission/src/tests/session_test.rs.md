# crates/libtransmission/src/tests/session_test.rs
lines: 939 | unsafe: 64

## BUG?
- crates/libtransmission/src/tests/session_test.rs:373 — The blocklist-enabled loop calls `tr_sessionSetIncompleteDirEnabled` instead of a blocklist setter, so the assertions at 374-379 never exercise the blocklist enable path; the same copy error is in upstream `tests/libtransmission/session-test.cc:179`.
- crates/libtransmission/src/tests/session_test.rs:781 — The `tr_file_read` return value is ignored, so an unreadable file snapshots as empty and a later change to it can go unnoticed in the comparison at 854-863; upstream line 779 also ignores it.
- crates/libtransmission/src/tests/session_test.rs:99,112,218,249,657,749 — About 30 C-API calls that pass the raw `session` pointer sit outside any `unsafe` block (e.g. 99, 112, 218, 249, 657, 749), so their extern declarations must be `safe fn`; confirm those signatures are sound.

## UNSAFE
- crates/libtransmission/src/tests/session_test.rs:88,91,102,115,129,132,143,156,173,176,187,200,212,215,224,240,243,252,266,269,280,293,364,367,376,603,631,649,705,707,718,726,732,902,929,935 — removable-with-refactor (RAII session handle returned by `tr_sessionInit` with safe `&`/`&mut` accessors) — each dereferences a raw `*mut tr_session` or `*mut tr_ctor` only to call a Rust method on it.
- crates/libtransmission/src/tests/session_test.rs:666,823,931 — removable-with-refactor (pass `&tr_session` from the same RAII handle) — each builds `&*session` from a raw pointer only to call the save/get C-API functions.
- crates/libtransmission/src/tests/session_test.rs:95,106,119,136,147,160,180,191,204,273,284,297,309,318,331,352,487,517 — FFI-required — each reads a NUL-terminated C string returned by the C API, which is what these getter tests exist to exercise.
- crates/libtransmission/src/tests/session_test.rs:335 — removable-trivially (index the `cstr_to_sv(...)` slice with `.first()` instead of `*ptr.add(0)`) — the read itself is FFI-required, but the pointer arithmetic is not.
- crates/libtransmission/src/tests/session_test.rs:491,521 — FFI-required — `libc::strlen` checks where the NUL terminator of the session-id C string sits.
- crates/libtransmission/src/tests/session_test.rs:770,781,784 — FFI-required — raw `char*` path passed by the C `depthFirstWalk` callback must be read as a C string.
- crates/libtransmission/src/tests/session_test.rs:417 — removable-trivially (replace `libc::strtoul` with `(ch as char).to_digit(36).unwrap_or(0)`, which gives the same result for a single byte).

## RUSTIFY
- crates/libtransmission/src/tests/session_test.rs:79 — `let session: *mut tr_session` is held across the whole test; a `&tr_session` or owning wrapper would remove most of the 64 `unsafe` blocks.
- crates/libtransmission/src/tests/session_test.rs:393-394,425 — Manual `while` loop with an `i32` counter and `i += 1` should be `for _ in 0..100_000`.
- crates/libtransmission/src/tests/session_test.rs:689-691 — Non-snake-case `let TorrentFile` / `let MagnetFile` trigger rustc naming warnings; use `const` items built with `concat!`.
- crates/libtransmission/src/tests/session_test.rs:585,620,673 — `[...].iter().copied()` over an array literal is clumsier than `for key in [...]`, as already used at line 85.
- crates/libtransmission/src/tests/session_test.rs:760 — `dir: &Vec<u8>` parameter should be `&[u8]`.
- crates/libtransmission/src/tests/session_test.rs:771 — `!info.is_some() || !info.as_ref().unwrap().isFile()` should be a `match info { Some(i) if i.isFile() => {} _ => return }`.
- crates/libtransmission/src/tests/session_test.rs:837,857 — `get_key_value(path).is_none()` plus `.unwrap().1` should be `before.get(path)`, and `after.contains_key(path) as usize == 0` should be `!after.contains_key(path)`.
- crates/libtransmission/src/tests/session_test.rs:935 — The `unwrap_or((-1.0, -1.0))` sentinel and the `unwrap()` on `as_deref()` hide a missing bandwidth group behind a generic EXPECT failure; assert the group exists first, then read its limits.
- crates/libtransmission/src/tests/session_test.rs:499 — `3600u32.wrapping_sub(1) as i64` is just `3599`.

## DRY / YAGNI / KISS
- crates/libtransmission/src/tests/session_test.rs:85,126,167,263,302 — The set/get/C-getter round-trip is copy-pasted for download dir, incomplete dir, script, blocklist URL and RPC username; one helper would remove roughly 100 lines.
- crates/libtransmission/src/tests/session_test.rs:583,618,671 — The same three-key array (`peer_port_random_on_start`, `alt_speed_time_enabled`, `rpc_enabled`) is repeated verbatim in three tests; hoist it to a const.
- crates/libtransmission/src/tests/session_test.rs:705,707 — The `tr_pathbuf::new__2((unsafe { (*this.session_).torrentDir() }, ...))` expression is duplicated; compute `torrent_dir` once.
- crates/libtransmission/src/tests/session_test.rs:770,781,784 — `cstr_to_sv(path)` is converted three times in the same callback, and 785 `contents.clone()` is a needless clone since `contents` is not used afterwards; `out.entry(key).or_insert(contents)` replaces the match at 786.
- crates/libtransmission/src/tests/session_test.rs:854 — The `contents` binding in `for (path, contents) in before.iter()` is unused and produces a compiler warning.
- crates/libtransmission/src/tests/session_test.rs:892,895-896 — The `sandboxDir() + "/unlockable"` and `+ "/lock"` concatenations are repeated; hoist the lock path once.
- crates/libtransmission/src/tests/session_test.rs:914-915 — `use crate::bandwidth::*` and `use crate::values::*` sit mid-file after the namespace-close comment; move them to the top with the other imports.
- crates/libtransmission/src/tests/session_test.rs:11,58,95 — `use libc;` is redundant, and `cstr_to_sv` is imported at 58 yet called as `shim::cstr_to_sv` at 95 and bare at 770; pick one path style.
- crates/libtransmission/src/tests/session_test.rs:755-757 — Two comment blocks describe `snapshotDir` differently; keep one.
- crates/libtransmission/src/tests/session_test.rs:477-481 — `Option<Box<tr_session_id>>` exists only so line 561 can do `session_id = None`; `drop(session_id)` on a plain `Box` is simpler.
- crates/libtransmission/src/tests/session_test.rs:444 — TEST-ONLY: `current_time_mock::get` is used only by tests in this file.
- crates/libtransmission/src/tests/session_test.rs:452 — TEST-ONLY: `current_time_mock::set` is used only by tests in this file.
- crates/libtransmission/src/tests/session_test.rs:743 — TEST-ONLY: `configDirIsContended` is used only by tests in this file.
- crates/libtransmission/src/tests/session_test.rs:760 — TEST-ONLY: `snapshotDir` is used only by tests in this file.

## COMPLEXITY
- crates/libtransmission/src/tests/session_test.rs:70 (`propertiesApi`) — about 12 branches from 9 `for` loops, nesting depth 3 (165 to 170, and 165 to 209).
- crates/libtransmission/src/tests/session_test.rs:809 (`doesNotWriteToAConfigDirAnotherSessionHolds`) — about 6 branches from two loops with if / else-if, nesting depth 3 (834 to 837).
- crates/libtransmission/src/tests/session_test.rs:387 (`peerId`) — about 3 branches from a `while` with an inner `for`, nesting depth 2.
- crates/libtransmission/src/tests/session_test.rs:687 (`loadTorrentsThenMagnets`) — about 4 branches from the `||`-joined copy conditions and the nested skip block (lines 703-712).
- crates/libtransmission/src/tests/session_test.rs:765 (`snapshotDir` closure) — about 3 branches, nesting depth 2.
- crates/libtransmission/src/tests/session_test.rs:935 (`p6BandwidthGroupLimitsSurviveRestart`) — one 1-line chain with three closures plus `unwrap` and `unwrap_or`; hard to read even though the branch count is low.

## REWRITE?
no — This is a faithful test port; the problems are local (helper extraction, index loop, dropping raw-pointer derefs), not a structural rewrite.
