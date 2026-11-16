# crates/libtransmission/src/tests/completion_test.rs
lines: 925 | unsafe: 10

## BUG?
- crates/libtransmission/src/tests/completion_test.rs:53 — `pub fn makeCompletion` is a safe fn that takes `*const TestTorrent` and dereferences it later inside the closure at :57, so safe callers can pass a dangling pointer without any `unsafe`.
- crates/libtransmission/src/tests/completion_test.rs:122,159,194,222,246,315,395,459,545,615,677,719,797,874 — `PieceSize as u32` narrows a u64 to u32 silently; the value (1,048,576) fits, but the cast would truncate without warning if the constant grows.
- crates/libtransmission/src/tests/completion_test.rs:283 — `block_info.piece_loc(1, 0, 0)` calls a three-argument form where upstream line 279 calls `piece_loc(1)`; confirm the zero offsets give the same result, since this sets the loop bound in `hasPiece`.
- crates/libtransmission/src/tests/completion_test.rs:647 — `pieces.set_raw(pieces_raw_bitfield.as_ptr(), len)` passes a raw pointer with no `unsafe` at the call site, so `set_raw` must be a safe fn that accepts raw pointers, a soundness hazard if the length is wrong.

## UNSAFE
- crates/libtransmission/src/tests/completion_test.rs:57 — removable-with-refactor (hold `dnd_pieces` as `Arc<Mutex<BTreeSet<tr_piece_index_t>>>` shared with the completion closure, dropping the raw pointer and the `AtomicPtr` at :55) — the only operation is a read of a local field through a pointer; no FFI is involved.
- crates/libtransmission/src/tests/completion_test.rs:351,372,491,499,507,515,576,594,892 — removable-with-refactor (same `Arc<Mutex<...>>` handle; the test mutates the shared set directly instead of `(*torrent__p).dnd_pieces`) — each block only inserts into or clears a field of a local through a raw pointer; no FFI is involved.

## RUSTIFY
- crates/libtransmission/src/tests/completion_test.rs:284,330,347,368,570,590,628,652,731,765,888 — manual `while` loops with `i = i.wrapping_add(1)` counters; `for i in a..b` states the same bounds without bookkeeping.
- crates/libtransmission/src/tests/completion_test.rs:115,117,155,157,190,192,218,220,242,244,311,313,391,393,541,543,611,613,673,675,811,812,822,824,835,837 — `wrapping_mul`/`wrapping_add`/`wrapping_sub` on compile-time constant arithmetic; plain arithmetic is const-evaluable and would panic on overflow in debug builds, which is the safer test behaviour.
- crates/libtransmission/src/tests/completion_test.rs:409,417,471,682,686,697,701 — `piece_size__2` leaks a C++ overload suffix into the Rust name, and `new__2` at :122 does the same; distinct names would read clearly.
- crates/libtransmission/src/tests/completion_test.rs:737,746,754,772,780 — `amount_done(bins.as_mut_ptr(), bins.len())` passes a pointer and length pair; a `&mut [f32]` argument would carry both.
- crates/libtransmission/src/tests/completion_test.rs:55,309,453,539,868 — raw-pointer-to-local pattern (`AtomicPtr` and `*mut TestTorrent`) exists only to hand mutable state to the completion closure; shared ownership via `Arc<Mutex<...>>` removes it.

## DRY / YAGNI / KISS
- crates/libtransmission/src/tests/completion_test.rs:78,120,153,188,216,240,307,389,451,537,609,671,713,791,866 — the identical `TestTorrent { dnd_pieces: BTreeSet::new() }` construction is repeated 15 times; a helper would do.
- crates/libtransmission/src/tests/completion_test.rs:121,158,193,221,245,314,394,458,544,614,676,718,796,873 — the identical `TotalSize`/`PieceSize`/`block_info` setup block is repeated across 14 tests; extract one fixture function.
- crates/libtransmission/src/tests/completion_test.rs:62 — `#[repr(C)]` and `#[derive(Clone, Debug)]` on `TestTorrent` are unused here: there is no FFI boundary and `TestTorrent` is never cloned or printed.
- crates/libtransmission/src/tests/completion_test.rs:82,124,161,197,225,250,399,619,679,721,799 — most tests pass `&raw const torrent` to `makeCompletion`, while :319,463,549,876 pass `torrent__p`; two pointer conventions in one file add noise.
- crates/libtransmission/src/tests/completion_test.rs:663-665 — `setHasPiece` has an empty body and asserts nothing; flagged only, not proposed for removal.

## COMPLEXITY
- none — every test body is straight-line; the only branch is one `if` at :631 in `createPieceBitfield`, with loop nesting depth 3 at most.

## REWRITE?
no — this is a mechanical test port; the fixes are local (fixture helper, shared `Arc<Mutex>` state instead of raw pointers, `for` loops).
