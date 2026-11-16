# crates/libtransmission/src/peer_msgs.rs lines 1-1181
lines: 1181 | unsafe: 7

## BUG?
- crates/libtransmission/src/peer_msgs.rs:943 — `myLogMacro!` evaluates `$msgs` up to three times (lines 943, 949) with no temporary binding; side-effecting argument expressions would run repeatedly, unlike the single evaluation in the C++ macro.

## UNSAFE
- crates/libtransmission/src/peer_msgs.rs:943 — removable-with-refactor (safe `torrent()` accessor on the `tor_` back-pointer, or a lifetime-bound reference) — the log macro dereferences the raw torrent pointer on every active log call; validity is only asserted in a SAFETY comment.
- crates/libtransmission/src/peer_msgs.rs:1025 — removable-with-refactor (safe deref or accessor on `shim::SharedPtr`) — raw deref of `io_in` solely to read three bool flags before the pointer is moved.
- crates/libtransmission/src/peer_msgs.rs:1043,1073 — removable-with-refactor (build with `Box::new`, call the setup methods on `&mut *boxed` safely, take a raw pointer only for `set_callbacks`) — the constructor's whole body is `unsafe` only because of the `Box::into_raw`/`from_raw` round trip.
- crates/libtransmission/src/peer_msgs.rs:1100,1115,1158 — removable-with-refactor (safe deref on `shim::SharedPtr`, the same pattern as 1025) — each dereferences `io_.get()` to call a method on the owned peer io.

## RUSTIFY
- crates/libtransmission/src/peer_msgs.rs:12 — `set_difference` is a hand-written index-merge loop; over sorted slices it reads as `a.iter().copied().filter(|x| b.binary_search(x).is_err())`.
- crates/libtransmission/src/peer_msgs.rs:77 — callback is a C-style `fn` pointer paired with `*mut c_void` client data (also at 1006, 1064); a boxed closure capturing its state removes the void pointer.
- crates/libtransmission/src/peer_msgs.rs:341 — `static tr_peerMsgs__n_peers: AtomicUsize` is a process-global counter mirroring C++ `static inline`; it could be owned by the peer manager instead.
- crates/libtransmission/src/peer_msgs.rs:532,534 — `MessageReader`/`MessageWriter` are unsized `dyn` aliases that callers pass as raw pointers; `&mut dyn BufferReader<u8>` / `&mut dyn BufferWriter<u8>` would carry the same meaning safely.
- crates/libtransmission/src/peer_msgs.rs:543 — `BtPeerMsgs` message IDs are bare `u8` consts; a `#[repr(u8)] enum` with `TryFrom<u8>` would type-check the message kind.
- crates/libtransmission/src/peer_msgs.rs:584 — `debug_name` returns `&'static [u8]` built with `sv!`; a `&'static str` return is the idiomatic form for a name.
- crates/libtransmission/src/peer_msgs.rs:701,707 — `LtepMessageIds` is a `u8` newtype with two `const` values (C++ `enum : uint8_t`); a `#[repr(u8)] enum` with two variants is the integer-as-enum fix.
- crates/libtransmission/src/peer_msgs.rs:719,723 — `MetadataMsgType` is a set of `i32` consts (integer-as-enum); an enum would cover the same three values.
- crates/libtransmission/src/peer_msgs.rs:858 — `while begin < end` with a manual `begin.wrapping_add(1)` increment; `for i in begin..end { self.have_.set(i, true); }` is the idiomatic loop.
- crates/libtransmission/src/peer_msgs.rs:1144 — `active_req_count` default arm returns sentinel `0` after `TR_ASSERT!(false)`; an `unreachable!()` or an enum-typed direction would remove the sentinel.

## DRY / YAGNI / KISS
- crates/libtransmission/src/peer_msgs.rs:107 — every getter and setter (107-331) sits in its own `impl tr_peerMsgs { }` block; one impl block would hold them all.
- crates/libtransmission/src/peer_msgs.rs:120 — every accessor uses an explicit `return x;` as its only statement; a tail expression is the idiomatic form.
- crates/libtransmission/src/peer_msgs.rs:412 — `use crate::*;` repeats the glob import already at line 1.
- crates/libtransmission/src/peer_msgs.rs:765 — `operator_eq` is a hand-written field-by-field comparison, and the `PartialEq` impl at 801 only delegates to it; `#[derive(PartialEq)]` on the all-`u32` struct is identical.
- crates/libtransmission/src/peer_msgs.rs:793,806 — `peer_request::new()` and `impl Default` duplicate each other with all-zero fields; `#[derive(Default)]` covers both.
- crates/libtransmission/src/peer_msgs.rs:909,919 — `tr_incoming::new()` and `impl Default` duplicate each other; `#[derive(Default)]` covers both.
- crates/libtransmission/src/peer_msgs.rs:957 — `logdbg!`, `logtrace!` and `logwarn!` (957-973) each only forward to `myLogMacro!` with a different level; one macro taking the level would suffice.

## COMPLEXITY
- crates/libtransmission/src/peer_msgs.rs:584 — `debug_name`, flat match with 19 arms plus default (about 20 branches); low risk, no nesting.

## REWRITE?
no — this is a mechanical port of a fixed-layout class; the findings are local fixes (the unsafe construction path, the log macro, enum-typed IDs, derives) rather than a restructure.
