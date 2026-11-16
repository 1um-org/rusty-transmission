# crates/libtransmission/src/peer_common.rs
lines: 627 | unsafe: 0

## BUG?
- crates/libtransmission/src/peer_common.rs:395 — `loc_end.byte.wrapping_sub(loc_begin.byte) as u32` silently wraps when the span end is before its begin and truncates a 64-bit difference to u32 with no assert (matches the unchecked C++ subtraction at upstream line 394).

## UNSAFE
- none

## RUSTIFY
- crates/libtransmission/src/peer_common.rs:82,86,144,146 — integer-as-enum: `tr_peer_event__Type(pub u8)` with fifteen separate impl blocks each chaining `previous.0 + 1`; a `#[repr(u8)] enum` expresses the same variants and rejects invalid values.
- crates/libtransmission/src/peer_common.rs:495,566 — safe trait methods `request_blocks` take `*const tr_block_span_t` plus a length; a `&[tr_block_span_t]` parameter is the idiomatic form.
- crates/libtransmission/src/peer_common.rs:199,406 — `tr_peer_event.bitfield` is a raw `*mut tr_bitfield` for GotBitfield; `Option<NonNull<tr_bitfield>>` or a lifetime-bound reference states the nullability and borrow.
- crates/libtransmission/src/peer_common.rs:547,548 — `tr_peer.session` and `tr_peer.swarm` are raw back-pointers; they are only dereferenced in other files, so the raw-pointer type spreads unsafe to every use site.
- crates/libtransmission/src/peer_common.rs:62,63 — PascalCase constructor names copied from C++ (`BlockEvent`, `GotBlock`, `GotChoke`, ...) rather than snake_case.

## DRY / YAGNI / KISS
- crates/libtransmission/src/peer_common.rs:169,321,351 — GotBlock, GotRejected, and SentCancel are identical apart from the event type (all built through BlockEvent); one helper covers them.
- crates/libtransmission/src/peer_common.rs:183,245,335 — GotAllowedFast, GotHave, and GotSuggest are identical apart from the type (each sets one piece index); one helper covers them.
- crates/libtransmission/src/peer_common.rs:215,260,275 — GotChoke, GotHaveAll, and GotHaveNone are identical apart from the type; one helper covers them.
- crates/libtransmission/src/peer_common.rs:289,365 — GotPieceData and SentPieceData are identical apart from the type and length field; one helper covers them.
- crates/libtransmission/src/peer_common.rs:598,609 — tr_swarm_stats::new sets every field to zero, so `#[derive(Default)]` replaces the hand-written constructor and Default impl (arrays up to 32 elements implement Default).
- crates/libtransmission/src/peer_common.rs:592 — the literal `2` in `[u16; 2]` for active_peer_count is unnamed; a named constant would tie it to its meaning.

## COMPLEXITY
- none

## REWRITE?
no — the file is mostly declarative event and stats types; the enum conversion, slice parameter and constructor helpers are local edits.
