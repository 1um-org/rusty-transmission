# crates/libtransmission/src/open_files.rs
lines: 636 | unsafe: 5

## BUG?
- crates/libtransmission/src/open_files.rs:334,337 — the chunked write loop has no zero-progress check, and `length.wrapping_sub(bytes_written)` silently wraps if bytes_written exceeds length, so a write that reports success with 0 bytes never terminates and an overshoot keeps writing.
- crates/libtransmission/src/open_files.rs:469,471,502 — `already_existed` is sampled by path before the open at line 485, so a concurrent creator between the two makes the preallocation branch at 502 run on a file this call did not create.
- crates/libtransmission/src/open_files.rs:485 — `filename.operator_auto()` is passed as a raw `*const c_char` to a call with no unsafe block; soundness depends on the buffer being NUL-terminated and on the callee not dereferencing it unsafely internally.

## UNSAFE
- crates/libtransmission/src/open_files.rs:385,393,425,428 — removable-with-refactor (make `tr_lru_cache::get` return `Option<&mut Val>` and copy `writable_`/`fd_` out before any `erase`) — each dereference reads a raw pointer that exists only because the LRU get returns one.
- crates/libtransmission/src/open_files.rs:552 — removable-with-refactor (keep the preallocation label as `&'static str` instead of a c-string pointer) — the unsafe only converts the `c"..."` literal back to a Rust string for logging.

## RUSTIFY
- crates/libtransmission/src/open_files.rs:46,56,58,60 — integer-as-enum: `Preallocation` is a `u8` newtype with three chained consts; a real `enum { None, Sparse, Full }` removes the invalid-value case (serializer.rs:1442 transmutes an arbitrary u8 into this type).
- crates/libtransmission/src/open_files.rs:111,130 — C++ move constructor and move assignment emulated with swaps (`new_move`, `operator_move_assign`); Rust moves replace them.
- crates/libtransmission/src/open_files.rs:101,112,219 — `TR_BAD_SYS_FILE` is used as a sentinel fd (`Val::new`, `new_move`, `is_open`); `Option<tr_sys_file_t>` expresses the same state.
- crates/libtransmission/src/open_files.rs:225,280,291,359 — C-style out-parameter `Option<&mut tr_error>` plus a bool return in both preallocate functions; `Result<(), tr_error>` is the idiomatic form.
- crates/libtransmission/src/open_files.rs:508,516,524,529 — `*const c_char` with a null check and TR_ASSERT for the preallocation label; `Option<&'static str>` is the idiomatic form.
- crates/libtransmission/src/open_files.rs:471,475 — `info.is_some() && info.as_ref().unwrap().isFile()` and repeated `info.as_ref().unwrap().size`; `is_some_and` / a single `let Some(info)` binding is simpler.

## DRY / YAGNI / KISS
- crates/libtransmission/src/open_files.rs:376 — TEST-ONLY: the three-argument `tr_open_files::get` has no production caller; production uses `get__2` (inout.rs:226,248), and only open_files_test.rs calls `get`.
- crates/libtransmission/src/open_files.rs:453,489,534,564 — four near-identical "Couldn't ..." log blocks repeat the same path/error/error_code argument triple; one helper would cover all four.
- crates/libtransmission/src/open_files.rs:245,276,311,355 — preallocate_file_sparse and preallocate_file_full duplicate the debug-log, ENOSPC check, and copy-out-error scaffolding.
- crates/libtransmission/src/open_files.rs:440,447 — `tr_pathbuf::new__2((&filename_in,))` and `(&filename.sv(),)` wrap arguments in a needless tuple and extra reference.

## COMPLEXITY
- crates/libtransmission/src/open_files.rs:413 get__2 — roughly 16 branch points (found/writable checks at 421-425, dir creation at 445-452, open failure at 488, preallocation at 504-520, truncate at 563), nesting depth 4.

## REWRITE?
yes — the get paths still use raw pointers from the LRU cache, sentinel fds, out-parameter errors and a C-style Preallocation integer; an idiomatic version with `Option<&mut Val>`, an enum and Result removes all five unsafe blocks while keeping the same control flow.
