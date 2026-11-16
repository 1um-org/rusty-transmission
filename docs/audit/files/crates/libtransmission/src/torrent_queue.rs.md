# crates/libtransmission/src/torrent_queue.rs
lines: 420 | unsafe: 4

## BUG?
- crates/libtransmission/src/torrent_queue.rs:58 — `transmute` erases the mediator borrow to `'static` and stores a raw pointer, so nothing enforces that the mediator outlives the queue (acknowledged as deviation torrent_queue.001).
- crates/libtransmission/src/torrent_queue.rs:363,369,380 — `to_file` and `from_file` are safe fns that dereference `mediator_`; a dropped mediator makes these calls undefined behaviour from safe code.

## UNSAFE
- crates/libtransmission/src/torrent_queue.rs:58,363,369,380 — removable-with-refactor (give `tr_torrent_queue` a lifetime parameter and hold `&'a dyn tr_torrent_queue__Mediator`) — the raw pointer and transmute only mirror the C++ reference member; a borrow can express the same constraint.

## RUSTIFY
- crates/libtransmission/src/torrent_queue.rs:252-253 — `get_pos` returns the sentinel `MaxQueuePosition` (`usize::MAX`) for "not found"; `Option<usize>` expresses this directly.
- crates/libtransmission/src/torrent_queue.rs:380-405 — `top.as_mut().unwrap()` and `vec.as_ref().unwrap()` repeated after explicit None checks; `let Some(vec) = ... else { return Vec::new() };` removes the unwraps.
- crates/libtransmission/src/torrent_queue.rs:222-224 — `remove` uses `retain` plus a computed `remove_it` index for `drain`, a C++ erase-remove idiom; `retain` alone is the idiomatic form.
- crates/libtransmission/src/torrent_queue.rs:277-336 — `set_pos` rotates with raw index arithmetic (`wrapping_add` on `begin`-relative offsets); slice indexing with `rotate_left` on the sub-slice is the native form.
- crates/libtransmission/src/torrent_queue.rs:243-260 — `begin` is a constant `0` used only as an offset; C++ iterator arithmetic left in place.

## DRY / YAGNI / KISS
- crates/libtransmission/src/torrent_queue.rs:52-62 — `new` builds `let mut this = Self {...}` then returns `this` (also at :61); the binding is unnecessary.
- crates/libtransmission/src/torrent_queue.rs:111-129 — `is_dirty`/`set_dirty` are trivial wrappers over the `is_dirty_` field.
- crates/libtransmission/src/torrent_queue.rs:222-224 — after `retain` removes all matches, `drain(remove_it..)` on `len()` drains nothing; the drain is a no-op.
- crates/libtransmission/src/torrent_queue.rs:243-260 and :302-308 — `begin` is always 0 in `get_pos` and `set_pos`; the offset arithmetic can be dropped.
- crates/libtransmission/src/torrent_queue.rs:89-90,116,126,199,335,348,370,417 — explicit `return` at tail position throughout, and extra `{ let ... }` scaffolding blocks (e.g. :242, :262, :363-365) from transcription.

## COMPLEXITY
- crates/libtransmission/src/torrent_queue.rs:236 `get_pos` — ~5 branches (3-part `||` condition, `if it == end`, cache resize).
- crates/libtransmission/src/torrent_queue.rs:274 `set_pos` — ~6 branches (`||` guard, `old == new`, `old > new` / else rotate).
- crates/libtransmission/src/torrent_queue.rs:205 `remove` — ~4 branches (`if pos < len && ==`, else retain path).
- crates/libtransmission/src/torrent_queue.rs:377 `from_file` — ~4 branches (two None checks, loop, `if let`).

## REWRITE?
no — the module is small and its logic matches the C++ original; fixing the mediator lifetime (a lifetime parameter) and `Option` returns is a local change.
