# crates/libtransmission/src/tests/resume_test.rs
lines: 834 | unsafe: 24

## BUG?
- crates/libtransmission/src/tests/resume_test.rs:833 — The p6 regression test only asserts the torrent pointer is non-null, so a wrong `time_checked` base (the bug it guards) would still pass.

## UNSAFE
- crates/libtransmission/src/tests/resume_test.rs:281,287,290,298,311 — FFI-required — deref of the raw `*mut tr_ctor` returned by `tr_ctorNew`, needed to call the C-style ctor API inside `torrentInit`.
- crates/libtransmission/src/tests/resume_test.rs:296,305,381 — removable-with-refactor (store `session_` as a safe `&tr_session` accessor on `SessionTest`) — each deref repeats `unsafe { &*self.base.session_ }` for `torrentDir`, `resumeDir` and `downloadDir`.
- crates/libtransmission/src/tests/resume_test.rs:429,474,492,508,523,542,558,592,618,693,720,746 — removable-with-refactor (have `torrentInit` return a lifetime-bound `&tr_torrent`, or a single helper that takes `file_sizes` and the saved map) — each call derefs the raw torrent pointer from `torrentInit` with an identical SAFETY comment.
- crates/libtransmission/src/tests/resume_test.rs:800,804,808,812 — removable-with-refactor (bind `let tor = unsafe { &*tor };` once in the mtimes test) — four identical derefs of the same pointer.

## RUSTIFY
- crates/libtransmission/src/tests/resume_test.rs:98,132,151,330,352,378,459,669 — manual `let mut i` / `while i < n` / `wrapping_add` index loops; use `for (i, size) in file_sizes.iter().enumerate()` or `(0..n).map(subpath).collect()`.
- crates/libtransmission/src/tests/resume_test.rs:173,199,253 — `reserve` followed by a `push` loop; use `.iter().map(...).collect()`.
- crates/libtransmission/src/tests/resume_test.rs:65,67 — `PieceSize` and `Sha1Len` are non-SCREAMING_SNAKE consts; rename to `PIECE_SIZE` and `SHA1_LEN`.
- crates/libtransmission/src/tests/resume_test.rs:109 — hand-rolled ceiling division `(total + PieceSize - 1) / PieceSize`; use `total_size.div_ceil(PIECE_SIZE as u64)`.
- crates/libtransmission/src/tests/resume_test.rs:91,146,168,192,246,272,325,345,370 — helpers take `&Vec<T>`; take `&[T]` instead (clippy ptr_arg).
- crates/libtransmission/src/tests/resume_test.rs:389 — `if info.is_some() { ... } else { 0 }`; use `info.map_or(0, |i| i.last_modified_at)`.

## DRY / YAGNI / KISS
- crates/libtransmission/src/tests/resume_test.rs:71,80,91,125,146,168,192,226,246 — TEST-ONLY: free helpers `bencStr`, `subpath`, `makeTorrentBenc`, `canonicalSubpaths`, `legacySubpaths`, `savedFilenames`, `dndList`, `layouts`, `priorityList` have no production caller.
- crates/libtransmission/src/tests/resume_test.rs:272,325,345,370 — TEST-ONLY: `ResumeTest::torrentInit`, `expectSubpaths`, `expectWantedAndPriorities`, `createFiles` are fixture helpers used only by these tests.
- crates/libtransmission/src/tests/resume_test.rs:701,727 — `savedDndAndPrioritiesShortListsWithoutZeroLengthFiles` and `...ListsOfUnusableLength` assert the identical all-wanted, all-normal expectation; share one expectation constant or helper.
- crates/libtransmission/src/tests/resume_test.rs:216-217 — `#[repr(C)]` and `Clone` on `Layout` are unnecessary (no FFI use; `Clone` never called).
- crates/libtransmission/src/tests/resume_test.rs:106,109,111,136,160,334,360,391,470,682 — `wrapping_add`/`wrapping_sub` on loop counters and sizes that cannot overflow obscure intent; plain `+`/`-` (or iterators) read better.

## COMPLEXITY
- crates/libtransmission/src/tests/resume_test.rs:629 — `savedDndAndPrioritiesListsWrittenWithoutZeroLengthFiles`: about 6 branches (for, for, if, if, while, if), nesting depth 3.
- crates/libtransmission/src/tests/resume_test.rs:440 — `savedFilenamesListWrittenWithoutZeroLengthFiles`: about 4 branches (for, while, if, break), nesting depth 3.

## REWRITE?
no — Test translation is behaviourally faithful to the cited C++ deviations; findings are local idiom and DRY cleanups, not a rewrite.
