# crates/libtransmission/src/peer_msgs.rs lines 3698-4722
lines: 1025 | unsafe: 34

## BUG?
- crates/libtransmission/src/peer_msgs.rs:4410 — `session.cache` is passed as a null pointer when `None` via `map_or(null_mut())`, while `client_got_block` at 3884 `.unwrap()`s the same field; the two paths handle a missing cache inconsistently and the null path is UB.
- crates/libtransmission/src/peer_msgs.rs:4234,4236 — `it` is reused after `cancel_block_request(self, block)`; if that call inserts or removes entries in `request_timeouts_`, `remove(it)` drops the wrong element (upstream erases through an iterator with the same ordering, so verify `cancel_block_request` does not touch `request_timeouts_`).
- crates/libtransmission/src/peer_msgs.rs:4470 — `offset.wrapping_add(length)` lets a u32 sum wrap past the piece-size check (err 3); only the later `piece_loc(...).byte` check at 4484 then guards the request.
- crates/libtransmission/src/peer_msgs.rs:4025 — `unwrap() as usize - size_of::<u8>()` is an unchecked subtraction that panics in debug if a zero length ever reaches this point; it is currently unreachable only because the zero-length case returns at 3984.
- crates/libtransmission/src/peer_msgs.rs:3819-3821 — when `add_span` fails, the partially filled entry stays in `incoming_.blocks` and is never removed, so stale data persists until the peer is destroyed.
- crates/libtransmission/src/peer_msgs.rs:3927 — `bytes_written as u32` truncates a `usize` without a range check.

## UNSAFE
- crates/libtransmission/src/peer_msgs.rs:3704,3850,3942,4078,4101,4149,4234,3925,3927,3929 — removable-with-refactor (take `&mut self` and move re-entrant `publish`/peer-mgr calls out of the borrow, or queue events until after it ends) — raw `*mut Self` receivers exist only so no `&mut` is live across re-entrant `publish`, `cancel_block_request` and peer-mgr calls (D-088/D-089).
- crates/libtransmission/src/peer_msgs.rs:3718,3859,4125,4152,4324,4353,4383,4390,4398,4451,4542,4562 — removable-with-refactor (hold the torrent through a lifetime-bound `&tr_torrent`/`&mut` or an `Rc`/`Arc` handle) — `tor_` is a raw back-pointer that upstream assumes outlives the peer, and nothing in the type encodes that.
- crates/libtransmission/src/peer_msgs.rs:3775,3925,4678,4692 — removable-with-refactor (store `peer_info` in a `RefCell` or own it directly) — deref of `peer_info.get()` UnsafeCell pointer to call `set_connected`/`set_latest_piece_data_time`.
- crates/libtransmission/src/peer_msgs.rs:4367,4431 — removable-with-refactor (store `io_` in a `RefCell` or pass `&mut tr_peerIo`) — deref of `io_.get()` UnsafeCell pointer.
- crates/libtransmission/src/peer_msgs.rs:3880,4409,4594 — removable-with-refactor (hold the session as `Rc`/`Arc` and pass `&mut Cache` explicitly) — raw session and cache deref; the session outlives every peer per upstream, but this is not encoded.
- crates/libtransmission/src/peer_msgs.rs:3912,4718 — removable-with-refactor (build the self-`Weak` with `Rc::new_cyclic`/an `Arc` equivalent instead of a raw `addr_of!` read and post-construction write) — `weak_this` is read and written through raw pointers to a shared-ownership object.
- crates/libtransmission/src/peer_msgs.rs:3804 — removable-with-refactor (have `MessageBuffer::to_buf` take `&mut [u8]` and index a slice instead of `.add(offset)`) — pointer arithmetic into the block buffer, bounded only by the check at 3733.
- crates/libtransmission/src/peer_msgs.rs:4423 — removable-trivially (`&buf[..req.length as usize]`) — `slice_from_raw_parts` over a local array whose length is already bounded by `is_valid_request`.
- crates/libtransmission/src/peer_msgs.rs:4671 — removable-trivially (`CStr::from_bytes_until_nul` or a `position(|&c| c == 0)` scan of `buf`) — `CStr::from_ptr` on a C-filled buffer whose NUL termination is only promised by `tr_clientForId`.
- crates/libtransmission/src/peer_msgs.rs:3942 — removable-with-refactor (see the raw-receiver item above) — the whole `can_read` body sits inside one `unsafe` block so that the `current_message_len`, `current_message_type` and `current_payload` raw pointers (3963, 4000, 4023) can be taken.

## RUSTIFY
- crates/libtransmission/src/peer_msgs.rs:3963-3996,4000-4019 — `Option` state is written through `addr_of_mut!` raw pointers and reset by hand; a single `Option<(u32, u8)>`-style state with `let ... else` would remove the raw pointers.
- crates/libtransmission/src/peer_msgs.rs:3965,4025 — `is_none()` followed later by `unwrap()`; use `get_or_insert`/`let Some(..) = .. else` instead.
- crates/libtransmission/src/peer_msgs.rs:3790,3812 — C-style `to_buf(ptr as *mut c_void, len)` out-pointer write; a `&mut [u8]` destination is the idiomatic form.
- crates/libtransmission/src/peer_msgs.rs:4668-4671 — out-buffer `[c_char; 128]` filled by `tr_clientForId` then read back through `CStr`; a Rust function returning a `String`/`&str` removes the sentinel-terminated buffer.
- crates/libtransmission/src/peer_msgs.rs:4125,4135,4315,4324,4336,4350 — `piece.is_some()`/`is_none()` followed by repeated `piece.unwrap()`; use `if let Some(piece)` or `let Some(piece) = .. else { return 0 }`.
- crates/libtransmission/src/peer_msgs.rs:4326,4355 — `data.is_none()` then `data.as_ref().unwrap().as_slice()`; use `let Some(data) = .. else`.
- crates/libtransmission/src/peer_msgs.rs:4595-4598 — `limit.is_some()` then `limit.unwrap()`; use `if let Some(limit)`.
- crates/libtransmission/src/peer_msgs.rs:4131-4137,4332-4338,4346-4355 — `tr_variantInitDict`/`tr_variantDictAddInt(Some(&mut tmp), ...)` out-param builder for the metadata messages; a typed struct serialized with serde removes the C-style API.
- crates/libtransmission/src/peer_msgs.rs:4580-4582,4598-4599 — hand-rolled `if other < rate { other } else { rate }` min; use `std::cmp::min` as already done at 4620.
- crates/libtransmission/src/peer_msgs.rs:4197 — `sort_unstable_by(|a, b| a.cmp(b))` is `sort_unstable()`.
- crates/libtransmission/src/peer_msgs.rs:4200-4245 — manual `while it != len` index loop with `remove(it)`; collect expired entries first, then cancel, avoids the index bookkeeping.
- crates/libtransmission/src/peer_msgs.rs:4608-4611 — `static constexpr` ported as function-local `const Floor`/`const Seconds` in lowercase style; module-level `const FLOOR`/`SECONDS` is idiomatic.
- crates/libtransmission/src/peer_msgs.rs:4680,4694,4696 — global `tr_peerMsgs__n_peers` atomic counter used as a static; a per-registry count or no counter is the idiomatic form.
- crates/libtransmission/src/peer_msgs.rs:4302 — `return n_bytes_written;` as the final expression is a needless return.
- crates/libtransmission/src/peer_msgs.rs:4659-4672 — `let mut client = ...new(); if ... { client = ... }` is an `if` expression.

## DRY / YAGNI / KISS
- crates/libtransmission/src/peer_msgs.rs:4262-4272,4277-4291 — two identical `loop { old_len; n += f(); if old_len == n { break } }` blocks for metadata and block fulfillment; one helper taking a closure covers both.
- crates/libtransmission/src/peer_msgs.rs:4129-4137,4330-4338,4344-4355 — the `tr_variant` dict with `msg_type`/`piece` and the `benc().to_string(&tmp)` + `protocol_send_message(Ltep, ut_metadata_id_, ...)` sequence is repeated three times; a `send_metadata_msg(msg_type, piece, extra)` helper removes the duplication.
- crates/libtransmission/src/peer_msgs.rs:3775,3925 — the same `unsafe { &mut *(*...peer_info.get()) }.set_latest_piece_data_time(tr_time())` line appears in two places; a helper removes both raw derefs' duplication.
- crates/libtransmission/src/peer_msgs.rs:4514,4524,4534,4545 — four `logtrace!(self, b"...".to_vec())` calls each allocate a `Vec` for a literal even when tracing is off; passing the `&'static [u8]` directly avoids the allocation.
- crates/libtransmission/src/peer_msgs.rs:4591-4593 — a duplicated SAFETY comment and an extra nested `{ }` block around the session-limit check; the nesting carries no meaning.
- crates/libtransmission/src/peer_msgs.rs:4149-4152 — `unsafe { ... }` nested inside an `unsafe fn` body; the inner block is redundant.

## COMPLEXITY
- crates/libtransmission/src/peer_msgs.rs:3704 `read_piece_data` — about 12 branches, nesting depth 3 (the unwanted-block check at 3759-3768).
- crates/libtransmission/src/peer_msgs.rs:3940 `can_read` — about 9 branches, nesting depth 4 (length prefix and id reads inside the `unsafe` block).
- crates/libtransmission/src/peer_msgs.rs:4363 `add_next_block` — about 8 branches, nesting depth 3.
- crates/libtransmission/src/peer_msgs.rs:4560 `max_available_reqs` — about 6 branches, nesting depth 3 (session and torrent limit checks).
- crates/libtransmission/src/peer_msgs.rs:4195 `check_request_timeout` — about 5 branches, nesting depth 3 (while → if → if).
- crates/libtransmission/src/peer_msgs.rs:4449 `is_valid_request` — 6 branches in an else-if chain.

## REWRITE?
no — the chunk is a close line-by-line port of upstream with deliberate raw-pointer re-entrancy handling (D-088/D-089); the issues are localized to receiver types, UnsafeCell derefs and Option handling and need targeted refactors, not a rewrite.
