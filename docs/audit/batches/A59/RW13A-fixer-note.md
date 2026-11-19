# A59 RW-13a fixer note: peer_msgs stage 1, typed message writer and ids

Base: assembly A59 46c6941c. Files: peer_msgs.rs, tests/peer_msgs_test.rs. No difftest_peer call site used the removed API (workspace builds unchanged).

## What changed
- `#[repr(u8)] enum BtMsg`, `LtepMsg`, `MetadataMsg` with `TryFrom` (`BtMsg`/`LtepMsg` from u8, `MetadataMsg` from the bencoded i64; the unknown value is the error). The C++-named modules/consts (`BtPeerMsgs`, `LtepMessages`, `UT_*_ID`, `MetadataMsgType`) stay for the 1:1 text; the enum discriminants are taken from them.
- `MsgWriter` (typed builder: `new(BtMsg)`, `u8/u16/u32/bytes/request/ltep`) replaces the `tr_peerMsgsImpl__Arg` / `__Args` traits, the tuple macro and their 5 impls. `protocol_send_message(&self, MsgWriter)`; `build_log_message` / `build_peer_message` kept in `protocol_send_message_helpers` (same //| lines) over the writer. All 16 send sites converted. Trace text of the arguments is unchanged.
- `process_peer_message` dispatches on `BtMsg::try_from(id)`; every id body moved to its own `on_*` handler (`on_choke`, `on_unchoke`, `on_interested(bool)` for both interest ids, `on_have`, `on_bitfield`, `on_request`, `on_cancel`, `on_dht_port`, `on_fext_suggest|allowed_fast|have_all|have_none|reject`; Piece keeps `read_piece_data`, Ltep `parse_ltep`). `fext_only` holds the shared "fast-extension id without fext: EMSGSIZE + Err" rule; `peer_request::from_wire` the shared 3 x u32 read. The //| switch text stays in the dispatcher in order. `parse_ltep` and the ut_metadata `msg_type` checks use `LtepMsg` / `MetadataMsg`.
- `peer_request` is now `pub(crate)` (tests build requests).
- Module stays 1:1: every //| and //@ line kept; line-check OK on both files. No `rewritten-from`, no `last-1to1`.

## DEV tags moved (none removed)
- `peer_msgs.406` (container overload of the variadic arg): now at `MsgWriter::bytes`.
- `peer_msgs.414` (GotBitfield pointer), `.464` (Have cap), `.471`, `.473` (FextReject piece checks): now inside `on_bitfield`, `on_have`, `on_fext_reject`. Line locators in DEVIATIONS.md need the paperwork update (peer_msgs.406 was 2208).

## Unsafe (scripts/count-unsafe.sh, whole tree)
- peer_msgs.rs 72 -> 60; tests/peer_msgs_test.rs 8 -> 7; tree total 2876 -> 2863 (no module grew). The 15 new `unsafe fn` handlers (raw `this` receiver, as the rest of the module until RW-13b) are paid for by three safe accessors `tor_ref` / `io_ref` / `session_ref` (3 unsafe replacing ~25 sites; std only, no crate), and by dropping redundant nested blocks. Every remaining unsafe has its SAFETY comment.

## Tests (docker rusty-transmission/dev, `-- --test-threads=4`)
- 8 golden tests `rw13a_*` in peer_msgs_test.rs written first and green on the base (ci-logs/test-A59-RW13A-peer_msgs-before.log: 25 passed incl. the 8): `rw13a_send_plain_messages_bytes` (have, choke, unchoke, interested, not-interested, keepalive, port, request, cancel, reject, HaveNone), `rw13a_send_have_all_and_bitfield_bytes`, `rw13a_send_ltep_handshake_bytes`, `rw13a_send_piece_bytes`, `rw13a_send_ut_pex_bytes`, `rw13a_send_ut_metadata_data_and_reject_bytes`, `rw13a_send_ut_metadata_request_and_reject_bytes`, `rw13a_parse_every_id` (43 cases: every id, right and wrong lengths, fext on/off, unknown ids, events, pieces, answers).
- Test plumbing: `bug04_feed` is now a thin wrapper of `bug04_feed_with` (adds ltep flag, a step before and after the wire, the bytes the peer wrote); assertions of the existing tests untouched. The extra unsafe is offset by `torr_mut` in place of three raw derefs.
- After: peer_msgs 25 passed, handshake 18, peer_mgr 43 (ci-logs/test-A59-RW13A-*-after.log); `cargo build --workspace --all-targets`, `cargo clippy --workspace --all-targets -- -D warnings` (clippy-A59-RW13A-after.log) and `cargo fmt --all -- --check` clean. GPe msgs mode runs at the cell gate.
