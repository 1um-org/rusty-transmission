# crates/libtransmission/src/tests/blocklist_test.rs
lines: 226 | unsafe: 4

## BUG?
- none

## UNSAFE
- crates/libtransmission/src/tests/blocklist_test.rs:66,92,167,217 — removable-with-refactor (give `SessionTest` a safe `session(&self) -> &tr_session` accessor so the raw `session_` dereference lives in one place) — each block only dereferences the raw `session_` pointer to call `blocklist()` or `configDir()`, and the SAFETY comments rest on SetUp keeping the session alive.

## RUSTIFY
- crates/libtransmission/src/tests/blocklist_test.rs:94,175,183,191,199,218 — the file contents are handed over as `Contents.as_ptr() as *const c_void`; `createFileWithContents__3` should take `&[u8]` or `&CStr` instead of a void pointer.
- crates/libtransmission/src/tests/blocklist_test.rs:87,96,98,100,104,106,108,171,177,179,185,187,193,195,201,203,219,220,221 — the raw `this.base.session_` pointer is threaded into C-style `tr_blocklist*` and `tr_sessionReloadBlocklists` calls; safe methods on `SessionTest` would remove the raw-pointer plumbing from the tests.

## DRY / YAGNI / KISS
- crates/libtransmission/src/tests/blocklist_test.rs:92,167,217 — the identical `tr_pathbuf::new__2((unsafe { (*this.base.session_).configDir() }, sv!("/blocklists/level1")))` path construction appears three times; move it into a helper on `BlocklistTest`.
- crates/libtransmission/src/tests/blocklist_test.rs:111-153 — 21 one-per-line `EXPECT_TRUE!/EXPECT_FALSE!(this.addressIsBlocked(b"..."))` assertions; a table of (address, expected) pairs would collapse them without dropping any case.
- crates/libtransmission/src/tests/blocklist_test.rs:57 — `Contents2` repeats the five lines of `Contents1` (line 47) verbatim; derive it from a shared `&str` prefix with `concat!`.
- crates/libtransmission/src/tests/blocklist_test.rs:61 — `addressIsBlocked` takes `&mut self` but only reads; `&self` is sufficient.
- crates/libtransmission/src/tests/blocklist_test.rs:65-66 — explicit `return` as the last statement of the function body (KISS).

## COMPLEXITY
- none

## REWRITE?
no — a 1:1 gtest translation; the cleanups are the raw-pointer accessor and the repeated assertion/path blocks.
