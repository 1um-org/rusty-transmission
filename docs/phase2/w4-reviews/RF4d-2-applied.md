# RF4d-2 applied: VR4d residuals (D-089)

Files: `crates/libtransmission/src/peer_msgs.rs`, `stubs/peer_mgr.rs`, `webseed.rs`, `DEVIATIONS.md`.

| # | result |
|---|---|
| R1 | applied: stub `tr_peerMgrGetNextRequests(torrent: *mut tr_torrent, peer: *const tr_peer, n)`; `maybe_send_block_requests(this: *mut Self)` (called from `pulse` via `self as *mut Self`) and webseed caller pass raw pointers. DEV peer_msgs.460, 461, webseed.011, CORRECTION peer_mgr.002 |
| R2 | applied: `parse_ut_pex`, `parse_ut_metadata`, `send_ut_pex` take `this: *mut Self` (field place expressions; callers `parse_ltep`, timer closure updated). DEV 460 |
| R3 | applied: `payload` is `*mut MessageReader` through `process_peer_message`, `read_piece_data`, `parse_ltep`, `parse_ltep_handshake`, `parse_ut_pex`, `parse_ut_metadata`; `can_read` passes `current_payload`; SAFETY note updated; CORRECTION 301 |
| C1 | applied: stub comment text |
| C3 | applied: orphan SAFETY line removed (single note at the `unsafe` block) |
| C5 | applied: CORRECTION 303 text fixed (`get_unsized`), CORRECTION 421 supersedes base line |
| C4 | accepted as structural per D-089 |

Evidence: line-check OK (CI step), `ci-logs/ci-run-p2w4-RF4d-2.log` CI PASSED; `cargo-test-p2w4-RF4d-2.log` 470/0/9; `pass-compare-p2w4-RF4d-2.log` 293/293/0/0 (7 extra).
