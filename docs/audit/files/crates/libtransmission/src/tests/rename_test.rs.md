# crates/libtransmission/src/tests/rename_test.rs
lines: 914 | unsafe: 44

## BUG?
- crates/libtransmission/src/tests/rename_test.rs:248-249 — after a timed-out wait, the final `*error_p` read races a late callback write to the stack slot `error` (upstream hazard UB-rename_test-200, preserved here).
- crates/libtransmission/src/tests/rename_test.rs:241 — the wait predicate reads `*error_p` while the session thread may write it in the callback at 227, with no atomic or channel synchronization.
- crates/libtransmission/src/tests/rename_test.rs:381,383 — `&mut *tor` is held by `resume_helper` while the raw `tor` is passed to `resume::save`, an aliasing hazard.
- crates/libtransmission/src/tests/rename_test.rs:579 — `set_file_subpath` mutates the torrent while `resume_helper` still holds a `&mut` to it (acknowledged in the comment at 578).
- crates/libtransmission/src/tests/rename_test.rs:359 — `oldpath` is the pointer from `tr_torrentName(tor)`, which the rename changes; correctness relies on the callee copying `oldpath` before replacing that buffer.
- crates/libtransmission/src/tests/rename_test.rs:548,640,655 — the `testFileExistsAndConsistsOfThisString` result is discarded, so these checks assert nothing (mirrors upstream lines 547, 639, 654).

## UNSAFE
- crates/libtransmission/src/tests/rename_test.rs:82,174,208,289,302,353,372,400,479,483,507,823,827,831,835,839,843,884,899 — removable-with-refactor (fixture returns a safe `&Torrent` / `&Session` accessor instead of raw `*mut tr_torrent` derefs) — raw deref of a fixture-owned torrent or session whose lifetime the type system does not express.
- crates/libtransmission/src/tests/rename_test.rs:197,309,514,855 — FFI-required — `tr_torrentStat` is a raw-pointer C-shaped API returning a stat pointer that must be dereferenced.
- crates/libtransmission/src/tests/rename_test.rs:147,153,158,388,582 — removable-with-refactor (pass `&mut tr_ctor` into the helpers instead of `*mut tr_ctor`) — reborrows the same raw ctor pointer five times.
- crates/libtransmission/src/tests/rename_test.rs:140 — removable-with-refactor (take the base64 metainfo as `&str`/`&[u8]` instead of a raw C pointer via `cstr_to_sv`) — converts a C literal pointer back into a slice.
- crates/libtransmission/src/tests/rename_test.rs:492,555,563,587,595,608,662,670,683 — removable-with-refactor (torrent file-name accessor returning `&CStr` or `&[u8]`) — repeated `CStr::from_ptr(tr_torrentFile(..).name)` derefs.
- crates/libtransmission/src/tests/rename_test.rs:381,573 — removable-with-refactor (`ResumeHelper` takes a safe `&mut Torrent` and the raw `tor` is not used alongside it) — creates a `&mut` from a raw pointer that aliases later raw uses.
- crates/libtransmission/src/tests/rename_test.rs:579 — removable-with-refactor (drop or scope `resume_helper` before `set_file_subpath`) — mutation through a raw pointer while a `&mut` exists.
- crates/libtransmission/src/tests/rename_test.rs:227,241,249 — removable-with-refactor (closure captures `&mut error` / a `Cell` instead of `void* user_data`) — C-style `user_data` cast and raw read of a stack slot shared with the callback, see UB-rename_test-200.

## RUSTIFY
- crates/libtransmission/src/tests/rename_test.rs:82 — `.size()` is a C++ container method name; use `.len()`.
- crates/libtransmission/src/tests/rename_test.rs:223-235 — `void* user_data` out-param; a closure capturing `&mut error` removes the cast.
- crates/libtransmission/src/tests/rename_test.rs:232,239-249 — `-1` sentinel for "callback not yet run"; use `Option<i32>`.
- crates/libtransmission/src/tests/rename_test.rs:144-150 — `tr_error` out-param checked afterwards; return `Result` from `tr_ctorSetMetainfo`.
- crates/libtransmission/src/tests/rename_test.rs:178-181 — `tr_file_read(..., &mut contents, None)` out-param; return `Result<Vec<u8>>`.
- crates/libtransmission/src/tests/rename_test.rs:174-176 — `if found.is_some()` followed by `found.as_ref().unwrap()` three times; use `if let Some(found) = ...`.
- crates/libtransmission/src/tests/rename_test.rs:162,186,249 — needless trailing `return`.
- crates/libtransmission/src/tests/rename_test.rs:488-496,604-614,644-652,679-687,704-712,732-740,880-888,895-906 — C++ index loops rewritten as `while` with `i.wrapping_add(1)`; use `for i in 0..4` (645 `while i <= 2` becomes `1..=2`).
- crates/libtransmission/src/tests/rename_test.rs:98,110,115,120,125 — contents passed as `c"...".as_ptr() as *const c_void` with length via strlen; use the existing `createFileWithContents__2(&[u8], &[u8])` (test_fixtures.rs:561).
- crates/libtransmission/src/tests/rename_test.rs:136 — `ctor: *mut tr_ctor` raw parameter dereferenced three times; take `&mut tr_ctor`.
- crates/libtransmission/src/tests/rename_test.rs:282,470,763 — base64 metainfo passed as `c"...".as_ptr()`; take a `&str` literal.
- crates/libtransmission/src/tests/rename_test.rs:292,345,357,363,365,390 — `EXPECT_STREQ!` on raw `.name`/`tr_torrentName` pointers; compare `&CStr` values.
- crates/libtransmission/src/tests/rename_test.rs:810,848 — `wrapping_add` on constant sums; plain `+` suffices.

## DRY / YAGNI / KISS
- crates/libtransmission/src/tests/rename_test.rs:462-469,755-762 — identical multi-file base64 metainfo literal copied in two places (also 470 and 763); hoist to one constant.
- crates/libtransmission/src/tests/rename_test.rs:488-496,604-614,677-687 — the same expected-name check loop repeated three times; hoist to a helper.
- crates/libtransmission/src/tests/rename_test.rs:702-712,730-740 — the same `strings`-vs-name check loop repeated twice; hoist with 693-700/721-728 into one helper.
- crates/libtransmission/src/tests/rename_test.rs:302,353,372,400,507,899 — `unsafe { (*tor).current_dir() }.sv()` repeated six times; one helper.
- crates/libtransmission/src/tests/rename_test.rs:310-323,515-528,856-859 — the same stats-after-verify assertion block repeated; extract a helper.
- crates/libtransmission/src/tests/rename_test.rs:415-417,742-745,789-792 — identical `tr_ctorFree` plus `torrentRemoveAndWait` cleanup repeated three times.
- crates/libtransmission/src/tests/rename_test.rs:74 — TEST-ONLY: `torrentRemoveAndWait`, used only by RenameTest tests.
- crates/libtransmission/src/tests/rename_test.rs:94 — TEST-ONLY: `createSingleFileTorrentContents`, used only by tests.
- crates/libtransmission/src/tests/rename_test.rs:106 — TEST-ONLY: `createMultifileTorrentContents`, used only by tests.
- crates/libtransmission/src/tests/rename_test.rs:136 — TEST-ONLY: `createTorrentFromBase64Metainfo`, used only by tests.
- crates/libtransmission/src/tests/rename_test.rs:170 — TEST-ONLY: `testFileExistsAndConsistsOfThisString`, used only by tests.
- crates/libtransmission/src/tests/rename_test.rs:194 — TEST-ONLY: `expectHaveNone`, used only by tests.
- crates/libtransmission/src/tests/rename_test.rs:219 — TEST-ONLY: `torrentRenameAndWait`, used only by tests.
- crates/libtransmission/src/tests/rename_test.rs:255-265 — TEST-ONLY: `RenameTest` fixture struct and `Fixture` impl, used only by tests.

## COMPLEXITY
- crates/libtransmission/src/tests/rename_test.rs:430-794 — `multifileTorrent` closure: about 365 lines, 6 while loops (about 7 branches), about 90 assertions.
- crates/libtransmission/src/tests/rename_test.rs:269-420 — `singleFilenameTorrent` closure: about 150 lines, about 45 assertions, 0 branches.
- crates/libtransmission/src/tests/rename_test.rs:802-911 — `partialFile` closure: about 110 lines, 3 while loops (about 4 branches).
- crates/libtransmission/src/tests/rename_test.rs:170-187 — `testFileExistsAndConsistsOfThisString`: 2 branches (`if`, `&&`), with an artificial nested block at 174-183.

## REWRITE?
no — a faithful test port; the cleanups (loops, out-params, sentinel, helper extraction) are local and incremental.
