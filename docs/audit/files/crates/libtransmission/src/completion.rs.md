# crates/libtransmission/src/completion.rs
lines: 1113 | unsafe: 3

## BUG?
- crates/libtransmission/src/completion.rs:475 — `new__2` receives `&tr_block_info::new()` from torrent.rs:393, a temporary dropped at the end of that statement, so `block_info_` dangles until torrent.rs:439 or 4570 replaces the completion.
- crates/libtransmission/src/completion.rs:480 — the closure dereferences the raw torrent pointer, which torrent.rs:393 passes as `std::ptr::null()`; any `piece_is_wanted` call (from `compute_size_when_done`, line 570) before replacement is a null deref.
- crates/libtransmission/src/completion.rs:215,223 — `status()` reads `has_all()`, `has_total()` and `size_when_done()` under separate lock acquisitions, so a concurrent mutation from the verify thread can produce a status that matches no single state.
- crates/libtransmission/src/completion.rs:649 — with `n_tabs` greater than the block count, `blocks_per_tab` is 0 and the tab entry becomes `0.0/0.0` NaN; this matches the upstream float division, so it is inherited rather than introduced.

## UNSAFE
- crates/libtransmission/src/completion.rs:435 — removable-with-refactor (store the block info as `Arc<tr_block_info>`, or move the lifetime into the type) — safe `block_info()` dereferences a raw pointer whose validity no type checks.
- crates/libtransmission/src/completion.rs:480 — removable-with-refactor (hold the torrent through a safe callback or trait object instead of a raw `*const tr_torrent`) — closure dereferences a raw torrent pointer that torrent.rs:393 can pass as null.
- crates/libtransmission/src/completion.rs:649 — removable-with-refactor (make `amount_done` take `&mut [f32]` instead of `*mut f32` plus `n_tabs`) — safe `pub fn` writes `n_tabs` entries through a raw pointer it does not check.

## RUSTIFY
- crates/libtransmission/src/completion.rs:82 — trailing `return self.state().blocks_.clone();` is an explicit return at the end of a function body; the same pattern recurs throughout the file.
- crates/libtransmission/src/completion.rs:171 — manual `if v < 0.0 { 0.0 } else if 1.0 < v { 1.0 } else { v }` clamp (also at line 189) should be `v.clamp(0.0, 1.0)`.
- crates/libtransmission/src/completion.rs:501 — `while piece < n_pieces` manual index loop in `compute_has_valid` should be an iterator (`(0..n).filter(..).map(..).sum()`).
- crates/libtransmission/src/completion.rs:567 — `while piece < n_pieces` manual index loop in `compute_size_when_done` should be `for piece in 0..n_pieces`.
- crates/libtransmission/src/completion.rs:624 — `tab: *mut f32, n_tabs: usize` is a C-style out-parameter; `&mut [f32]` or a returned `Vec<f32>` removes the raw pointer.
- crates/libtransmission/src/completion.rs:640 — `while i < n_tabs` manual index loop in `amount_done` should be `for (i, slot) in tab.iter_mut().enumerate()`, once the parameter is a slice.
- crates/libtransmission/src/completion.rs:676 — `while (piece as usize) < n` loop plus `flags.as_ptr()` passed to `set_from_bools` (line 684) should be a single iterator collected into a bitfield or `Vec<bool>` passed as a slice.
- crates/libtransmission/src/completion.rs:777 — `while block < span.end` manual loop in `add_piece` should be `for block in span.begin..span.end`.
- crates/libtransmission/src/completion.rs:825 — `while block < end` manual loop in `remove_piece` should be `for block in begin..end`.

## DRY / YAGNI / KISS
- crates/libtransmission/src/completion.rs:169,187 — `percent_complete` and `percent_done` duplicate the same clamped ratio; only the denominator differs.
- crates/libtransmission/src/completion.rs:524,599 — `has_valid()` and `size_when_done()` repeat the same read-cache, compute, store-if-unchanged sequence.
- crates/libtransmission/src/completion.rs:715,738,809 — `add_block`, `set_blocks` and `remove_block` each repeat the `size_when_done_.set(None); has_valid_.set(None);` invalidation pair; one helper would do.
- crates/libtransmission/src/completion.rs:844,846 — `span.begin < 0` and `span.end < 0` on `u64` are always false; the clamp reduces to `.min(total_size)`.
- crates/libtransmission/src/completion.rs:60,65,67 — `blocks_` is built as `tr_bitfield::new(0)` in the literal, then rebuilt and reset two statements later; the block count can be computed before the literal.
- crates/libtransmission/src/completion.rs:477 — `let mut this = Self::new(...); this` in `new__2` is needless; return the expression directly.
- crates/libtransmission/src/completion.rs:934 — TEST-ONLY: `caches_are_sync` is a compile-time Sync check with no production caller.
- crates/libtransmission/src/completion.rs:985 — TEST-ONLY: `completion_is_sync` is a compile-time Sync check with no production caller.

## COMPLEXITY
- crates/libtransmission/src/completion.rs:840 — `count_has_bytes_in_span__st`, about 11 branches (four clamp conditions, the empty-span check, same-block check, and three block-presence and middle-span checks), nesting depth 2.

## REWRITE?
no — This is a faithful, lock-guarded translation of the upstream class. The findings are local: the raw block-info and torrent pointers (BUG lines 475, 480) and the duplicated cache logic, all fixable in place.
