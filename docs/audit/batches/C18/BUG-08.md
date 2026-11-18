# BUG-08: MSE, arc4 and peer-io buffer APIs as slices (C18-PW)

What changed (wire behaviour unchanged):
- `tr_arc4`: `new__2(&[u8]) -> Option<Self>`, `init(&mut self, &[u8]) -> bool` reject an empty key (upstream divides by zero, UB-tr_arc4-001); `process(&[u8], &mut [u8])`. Its two `unsafe` blocks are gone.
- `peer_mse::Filter`: `encrypt/decrypt(&[u8], &mut [u8])`, `*_in_place(&mut [u8])`, `encrypt_skip/decrypt_skip(n)` (the upstream null-buffer form). `encrypt_init/decrypt_init` assert the key init result.
- `tr_peerIo`: `write_bytes(&[u8], bool)`, `read_bytes(&mut [u8])`, new `drain(n)` (the old `read_bytes(nullptr, n)`), private `read_bytes_impl` + `decrypt_front`; `read_uint16/32` read into byte arrays; `utp_init` is `unsafe fn` (redundant inner unsafe blocks dropped).
- `tr_handshake__Mediator::pad(&self, &mut [u8]) -> usize` (slice length = maximum); `send_public_key_and_pad` copies the key and pads with slices; HandshakeMediator (peer_mgr.rs) and the test mock follow.
- `tr_peer__virtual::request_blocks(&mut self, &[tr_block_span_t])`; peer_msgs and webseed impls (+ `on_idle`, `tr_peerMsgsImpl` caller) use `for span in block_spans`.
- Callers adapted: handshake.rs read_bytes calls, peer_msgs payload read, crypto_test, handshake_test (same assertions).

Upstream bug: yes (UB-tr_arc4-001 empty key; raw-pointer buffer contracts), Rust-side hardening only.
No new DEV anchors added (no `[deviation: ...]` comments); the paperwork worker decides on DEV rows for the signature changes.

Tests: `tests/bug08_regress.rs`: bug08_arc4_rejects_empty_key, bug08_arc4_process_slices_match_vector, bug08_filter_inactive_copies_and_in_place_is_noop, bug08_filter_in_place_equals_out_of_place, bug08_filter_skip_advances_keystream. Before: compile errors (old pointer API), `ci-logs/gr-C18-BUG-08-before.log`; after: 5 passed, `ci-logs/gr-C18-BUG-08-after.log`.
Module tests (filters andshake rypto eer ebseed mse bug08 peer_io): 98 passed. fmt, clippy -D warnings, line-check on 8 files, devcheck 0 findings.

Files: handshake.rs peer_common.rs peer_io.rs peer_mgr.rs peer_mse.rs peer_msgs.rs tr_arc4.rs webseed.rs, tests/{bug08_regress,crypto_test,handshake_test,mod}.rs.

`grep -c unsafe` before -> after: peer_mse 1->0, peer_io 63->59, handshake 48->45, peer_common 0->0, tr_arc4 2->0, peer_msgs 99->96, webseed 94->91, peer_mgr 258->258.
