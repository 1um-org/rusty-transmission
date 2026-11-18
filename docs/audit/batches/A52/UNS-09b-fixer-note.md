# UNS-09b fixer note (A52)

Unsafe (scripts/count-unsafe.sh `unsafe` keywords): peer_msgs.rs 84 -> 72; tests/handshake_test.rs 26 -> 11; tests/peer_msgs_test.rs 12 -> 8; peer_common.rs, bug09_regress.rs untouched (0). Crate total (after UNS-09a 3416) 3416 -> 3385.

## Changed (std first, then crates; no new crate)
- peer_msgs.rs: parse_ut_pex and parse_ltep_handshake read compact peers/flags/addresses with `tr_variantDictGet::<&[u8]>(&var, key)` (borrowed slices, `unwrap_or(&[])` for absent flags) instead of `tr_variantDictFindRaw` + `slice_from_raw_parts` (6 unsafe). `tr_variantDictFindDict` replaced by `tr_variantDictFind(..).filter(holds_alternative::<Map>)` and `tr_variantDictAddDict` by add + `tr_variantDictFind` (2 unsafe, `&mut *m` x2). Our own address in the LTEP handshake uses `tr_address::to_compact` (no union read, 2 unsafe). Client name: `[u8;128]` + `tr_clientForId_buf` + `CStr::from_bytes_until_nul` (1 unsafe). The three consecutive unsafe statements after a sent piece are one block.
- tests/handshake_test.rs: `UnixStream::pair` + `set_nonblocking` (fds then handed on raw, as before) replaces evutil_socketpair/make_nonblocking (6); `copy_from_slice` replaces `shim::copy_n` (1); `torrent_hash()` reads go through one helper `io_torrent_hash` (7 -> 1).
- tests/peer_msgs_test.rs: `UnixStream::pair` with a 100 ms read timeout replaces socketpair/poll/read/close (4). Same assertions.
- No variant.rs/session.rs/peer_mgr.rs edits; the Rust API of variant calls is unchanged.

## Left raw (reason)
- `tor_`, `io_`, `base.base.session` derefs (`&*self.tor_`, `(*self.io_.get())`, `&mut *session`): struct-held raw back-pointers; owner/peer callbacks re-enter and can remove the peer (D-075(e), D-084, D-089), and `io_` is `SharedPtr<tr_peerIo>` (RW-14/15). Constructor `Box::into_raw/from_raw` + `set_callbacks(this_ptr)`: the object address is registered with the io before the remaining init calls. `tr_peerMsgsImpl::new` base read of `io_in`.
- `unsafe fn` raw-receiver methods (cancel_block_request, request_blocks, publish, parse_*, send_ut_pex, process_peer_message, read_piece_data, client_got_block, maybe_send_block_requests): re-entrancy by design.
- `weak_this` / `SharedPtr<dyn tr_peerMsgs__virtual>` (did_write, can_read keep-alive, `create`): RW-14/15. Pex timer keeps the raw `this_ptr` (timer is owned by the peer and dropped with it); a `weak_this` closure would still need `get_unsized` + deref (no unsafe saved) so it was not changed. `new_cyclic`/`make_shared_cyclic` constructors not done: same `from_box` + set weak_this-after-final-address reason as UNS-09a (D-088).
- `tr_variantDictFindRaw/FindDict/AddDict` returning references: variant.rs is held (UNS-12); the callers use the existing safe `tr_variantDictGet`/`tr_variantDictFind` instead. `tr_peerMgrGetNextRequests`, `tr_peerMgrAddPex` (raw `tor`) and `set_metadata_piece(tmp.as_ptr()...)` need peer_mgr.rs/torrent.rs signatures (deferred).
- Tests: `evutil`-free; remaining unsafe are session/tor raw pointers, `libc::send/recv` on raw fds, `tr_peer_socket::new__2`/`top_bandwidth_`, `run_in_session_thread`, HELD_MSGS casts. Deferred: peer_msgs_test `tor` raw ptr deref (id/piece_count).

## Tests (container, -- --test-threads=4, `cargo test -p libtransmission --lib <filter>`)
peer_msgs 17, handshake_test 7, peer_msgs_test 17, bug09 3, peer_io 3, peer_socket 4: all pass. build --workspace --all-targets, clippy -D warnings, fmt --check, line-check (peer_msgs, peer_msgs_test, handshake_test) clean. Logs ci-logs/*-A52-UNS09b.log.
