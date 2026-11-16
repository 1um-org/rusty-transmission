# crates/libtransmission/src/tests/makemeta_test.rs
lines: 530 | unsafe: 0

## BUG?
- none

## UNSAFE
- none (the raw-pointer shim calls at lines 92, 97 and 99 are safe functions, see RUSTIFY)

## RUSTIFY
- crates/libtransmission/src/tests/makemeta_test.rs:86-104 — counted `while` loop with `i.wrapping_add(1)` to create `n_files` files; `for _ in 0..n_files`.
- crates/libtransmission/src/tests/makemeta_test.rs:135-141 — same counted-loop pattern over `min(file_count)`; `for i in 0..n`.
- crates/libtransmission/src/tests/makemeta_test.rs:92,96-99 — `payload.as_mut_ptr() as *mut c_void` with a separate length, and `filename.data() as *mut c_char` passed into the safe `createTmpfileWithContents` and `tr_sys_path_native_separators`; safe functions taking raw pointer and length are a soundness hazard, and slice-based signatures remove the casts.
- crates/libtransmission/src/tests/makemeta_test.rs:117-119 — `error.operator_bool()` inside `EXPECT_FALSE!` is the C++ truthiness shim; `error.is_none()` or a `match` expresses the same check.
- crates/libtransmission/src/tests/makemeta_test.rs:433-434 — `map.find(...)` returns an index compared against `map.size()` as the C++ `std::end` sentinel; an `Option<usize>` with `.is_none()` removes the sentinel.

## DRY / YAGNI / KISS
- crates/libtransmission/src/tests/makemeta_test.rs:173-175,193-195,213-215,235-237,257-259,281-283,295-297,316-318,341-343,355-357,394-396,442-444,497-499 — the three-line preamble (`makeRandomFiles(...)`, `files.first()`, `tr_metainfo_builder::new`) is repeated in all 13 tests; `payload` is bound but never read in any of them, so a helper that returns the builder removes both.
- crates/libtransmission/src/tests/makemeta_test.rs:280-289 and 340-349 — `nameIsRootSingleFile` and `nameIsRootMultifile` are identical apart from 1 versus 10 generated files, and the multifile test reads only `files.first()`, so nine generated files are never used.
- crates/libtransmission/src/tests/makemeta_test.rs:129-132 — `EXPECT_EQ(total_size)` is asserted twice in a row; the upstream C++ (lines 129 and 131) has the same duplicate.
- crates/libtransmission/src/tests/makemeta_test.rs:101 — `payload.clone()` copies the buffer, but `payload` is not used after the push in that iteration, so a move is enough.
- crates/libtransmission/src/tests/makemeta_test.rs:415-420 and 466-471 — the parse-to-map preamble is duplicated, as are the single-announce checks at 424-427 and 475-478.
- crates/libtransmission/src/tests/makemeta_test.rs:363,366,403,454,504 — the tracker URLs `udp://tracker.openbittorrent.com:80` and `udp://tracker.publicbt.com:80` are re-typed at each use; one const each.
- crates/libtransmission/src/tests/makemeta_test.rs:180,371 — the `"This is the comment"` literal is duplicated across two tests.
- crates/libtransmission/src/tests/makemeta_test.rs:66-72 — each constant gets its own `impl MakemetaTest` block; one block holds both.
- crates/libtransmission/src/tests/makemeta_test.rs:67 — `DefaultMaxFileCount` is never referenced, because the default `n_files` expression from the C++ signature was dropped (`makeRandomFiles` at line 80 takes `n_files` as a required argument), so the constant is dead.

## COMPLEXITY
- none

## REWRITE?
no — the file is a mechanical port; the cleanups are local.
