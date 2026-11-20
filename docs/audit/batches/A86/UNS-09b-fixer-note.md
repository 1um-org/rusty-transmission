# UNS-09b rest, fixer note (A86, worker 86-7 sonnet)

Base c2f16a54 (RW-15f done). Commits: 22ab705c (UNS-09b rest), 0228c5b7 (RW-15f review L2). No behaviour change.

## Done
- peer_msgs.rs `add_next_block`: `has_piece` (takes `&self`) is read through `self.tor_ref()`, and the `tor_ref` local in the
  cache read is `self.tor_detached()`: two `unsafe` blocks MOVED into the existing `tor_ref` / `tor_detached` accessors (review L1, D-685; not removed). The grep totals
  stay 37 -> 35 production; SAFETY lines 42 -> 40. Removed 0, moved 2, added 0. Tests: peer_msgs_test.rs 8 -> 8, handshake_test.rs 11 -> 11 (no test line changed, D-697 list empty);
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
- `PeerSink` dispatch (re-entrant `publish`; peer_mgr.rs, RW-14/15). The constructor / weak_this / pex timer are NOT here (review L2): see Round 2.

## Evidence
`ci-logs/test-A86-UNS09b-before.log` / `-after.log` (filters `peer_msgs handshake rw15 peer_mgr webseed`: 130 passed, 0 failed,
both), `-checks.log` (fmt, clippy -D warnings, line-check, devcheck: rc 0), `unsafe-A86-UNS09b-before.log` / `-after.log`.

## Round 2 (86-9, sonnet; peer_msgs.rs only; base a378dafa)
- (a) done: `create_with_sink` builds with `SharedPtr::from_box_cyclic` (as peer_io.rs:955); `tr_peerMsgsImpl::new` takes `weak_this` and
  puts it in the struct literal. The raw `(*msgs_ptr).weak_this = ret.downgrade()` write is gone (-1 unsafe).
- (c) done: `new` now returns `Self` (no `Box::into_raw` / `Box::from_raw`, -1 unsafe). The constructor body (ltep handshake, bitfield,
  dht port, `set_callbacks`, update_*) runs in `create_with_sink` through `this_ptr = ret.get_unsized()`, the pointer derived from the final
  heap allocation (A52 fix-up 72bb8426 rule), so the pointer given to `set_callbacks` and every callback is that one; nothing is moved
  after it is handed out. Same statement order. The unsafe block holding the body is moved (new -> create_with_sink). The `//|`
  C++ lines of the body stay in `new` (line-check needs them in upstream order); the code in create_with_sink has `// C++:` lines.
  Only difference: weak_this is already set while the body runs (it was empty then); no function the body calls locks weak_this (only the
  did_write / can_read / got_error callbacks do, and they run later from the event loop).
- (b) done: the pex timer closure captures a `weak_this` clone, locks it per tick and skips if expired; `send_ut_pex` stays an unsafe
  call (raw receiver). Count unchanged; no raw pointer outlives the peer. The strong handle lives only across the call.
- Unsafe (scripts/count-unsafe.sh, peer_msgs.rs): 35 -> 33 (SAFETY 40 -> 39). Removed 2 (weak_this write, Box::from_raw), moved 1
  (constructor-body block, new -> create_with_sink), added 0. TOTAL 1779 -> 1777 (1835 -> 1834). No test touched, no test line changed.
- Evidence: `ci-logs/test-A86-UNS09b-r2-after.log` (same filters, 130 passed, 0 failed, rc 0), `test-A86-UNS09b-r2-asan.log`
  (tests::peer_msgs_test 35 ok, tests::rw15b_regress 20 ok, harness-leak exits accepted by the script, rc 0),
  `test-A86-UNS09b-r2-checks.log` (fmt, clippy -D warnings, line-check, devcheck: rc 0), `unsafe-A86-UNS09b-r2-after.log`.
