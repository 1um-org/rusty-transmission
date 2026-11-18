# A47 UNS-04b fixer note (branch A47-UNS04b, round 2; base c3076245)

## Done
- `tr_peer_info` off `SharedPtr`: new `pub type PeerInfoPtr = Rc<RefCell<tr_peer_info>>` (peer_mgr.rs). Pool (`tr_swarm__Pool`), `tr_peerMsgs::peer_info` (non-null now, the old `TR_ASSERT(peer_info)` is the type), `tr_peerMsgsImpl::new/create`, `create_bit_torrent_peer`, `ensure_info_exists`, `peer_candidate` (holds a clone, no raw pointer; no longer `Copy`), `get_peers`/`peer_info_pulse` vectors (clones, not raw pointers). `get_existing_peer_info` returns `Option<PeerInfoPtr>` (null -> `None`).
- All 20 peer_mgr `.get()` sites and the peer_msgs ones are `borrow()`/`borrow_mut()` in single-expression scopes. No borrow spans a callback or a call into another peer info: `merge` borrows the two distinct pool entries only for the merge call; `start_handshake!` builds the handshake before borrowing, then assigns; `destroy_handshake_of(&PeerInfoPtr)` takes the handshake out under the borrow and drops it after release (used where the handshake callback itself destroys its handshake); `initiate_connection` takes `&PeerInfoPtr`, copies the listen address, and borrows only per call.
- Removed `CompareAtomsByUsefulness__Deref for SharedPtr<tr_peer_info>` (cannot return a reference through a `RefCell`; its only user, `operator_call__2`, had no caller). Ripples: tests/peer_msgs_test.rs (2 constructors), tools/difftest/.../session_modes.rs (lines ~371, 423, 496 only; UNS05b edits ~69).

## Left raw, with reason
- `SharedPtr<dyn tr_peerMsgs__virtual>` (swarm peers, `weak_this`, `get_unsized` ~100 sites): peers are reached through raw `*mut dyn` receivers that re-enter the swarm (`peer_callback`, `publish`, `disconnect_soon`, io read/write callbacks) while the swarm iterates `peers`; a `RefCell` would panic on those re-entries. Not session-thread-safe to borrow-check; stays raw.
- session.rs "dyn mediator" `.get()` sites are the 9 `ip_cache_.get()` sites (:2970-3009, 4609, 5363/5371, 6780, 6833): `tr_ip_cache` timers and fetch-done callbacks re-enter it through its own raw `this_ptr` (`update_addr_raw`) while session accessors (`set_global_address`, `global_address`) call back in, so a borrow would alias. Left, as in round 1. The other `.get()` in session.rs are `SessionPtr`/`ev_` wrappers, not mediators. No session.rs edit.
- `SharedPtr<tr_peerIo>` and its flush callback: other files, re-entrant (as round 1).

## Unsafe (scripts/count-unsafe.sh, base c3076245 -> now)
peer_mgr.rs 278 -> 253; peer_msgs.rs 92 -> 84; session.rs 474 -> 474 (untouched); peer_msgs_test.rs 12 -> 12; total 3490 -> 3457. No module grew.

## Tests (container; ci-logs/unit-A47-UNS04b-tests.log)
`cargo build --workspace --all-targets`, `clippy --workspace --all-targets -D warnings`, `fmt --check`: clean. `cargo test -p libtransmission --lib -- --test-threads=1 peer_mgr peer_msgs peer_io handshake tr_peer_info session ip_cache announcer_udp shim::ptr`: 140 passed, 0 failed.
