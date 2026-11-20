# UNS-09b rest, fixer note (A86, worker 86-7 sonnet)

Base c2f16a54 (RW-15f done). Commits: 22ab705c (UNS-09b rest), 0228c5b7 (RW-15f review L2). No behaviour change.

## Done
- peer_msgs.rs `add_next_block`: `has_piece` (takes `&self`) is read through `self.tor_ref()`, and the `tor_ref` local in the
  cache read is `self.tor_detached()`: two `unsafe` blocks removed (37 -> 35 production; SAFETY lines 42 -> 40).
  Moved 0, added 0. Tests: peer_msgs_test.rs 8 -> 8, handshake_test.rs 11 -> 11 (no test line changed, D-697 list empty);
  peer_mgr.rs 181 -> 181 and webseed.rs 13 -> 13 (the L2 guard adds none: `expect` / `assert!` are safe). Total 1781 -> 1779.
- Already done before this step (RW-15f items 4, 5, 6): AddPex / GetNextRequests signatures, the sink.
- Review L2: `tr_peerMgrAddPex` takes the swarm through `NonNull::new(tor.swarm_ptr()).expect("the torrent has a swarm")`
  (as peer_mgr.rs create_bit_torrent_peer); the safe `tr_peerMgrGetNextRequests` uses `assert!(.., "the torrent has a swarm")`
  in place of `TR_ASSERT!`. A broken precondition panics in release too; valid input is unchanged.

## Stays raw (reason, home)
- `(*tor).ensure_piece_is_checked` / `.error()` in add_next_block: need `&mut tr_torrent` (torrent.rs signatures, not in the
  file list; may re-enter the torrent). Home RW-27 / torrent.rs.
- `tor_` / `io_` / session derefs inside the raw-receiver `unsafe fn`s (`maybe_send_block_requests`, `client_got_block`,
  `pulse`, `process_peer_message`, `send_ut_pex`) and `myLogMacro` (used with `(*this)`): a `&` to `*this` would alias the
  re-entrant callbacks (D-075(e), D-084, D-089). `get_next_metadata_request(&mut self)` (torrent_magnet.rs) likewise.
- Session `&mut` uses (`maybe_add_dht_node`, cache `write_block`/`read_block_slice`): `&mut tr_session` methods; RW-19.
- Constructor `Box::into_raw` / `new_cyclic` (`new`, `create_with_sink` weak_this write), `PeerSink`, pex timer `this_ptr`:
  need the object at its final heap address before a back-pointer exists (D-088); RW-14/15 / handshake.rs and timer_ev.rs
  (not allowed here).

## Evidence
`ci-logs/test-A86-UNS09b-before.log` / `-after.log` (filters `peer_msgs handshake rw15 peer_mgr webseed`: 130 passed, 0 failed,
both), `-checks.log` (fmt, clippy -D warnings, line-check, devcheck: rc 0), `unsafe-A86-UNS09b-before.log` / `-after.log`.
