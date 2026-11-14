# RF4d-3 applied: DEVIATIONS.md duplicate CORRECTION rows (VR4d-2 N1)

Scope: `DEVIATIONS.md` only. No code changed.

- Removed stale `CORRECTION peer_msgs.301` (old signature `payload: &mut MessageReader`, `&mut *current_payload`) and stale `CORRECTION peer_msgs.421` (superseded base text).
- Merged the 301 content into the one remaining `CORRECTION peer_msgs.301` row, checked against `crates/libtransmission/src/peer_msgs.rs`: `process_peer_message(this: *mut Self, id: u8, payload: *mut MessageReader)` (3232), `can_read` passes `current_payload` (4030, 4061), tag `[deviation: peer_msgs.301]` at 4060.
- Rewrote the remaining `CORRECTION peer_msgs.421` row to be self-contained (it referred to a deleted "above" row); `publish(this: *mut Self, ..)` (1759) passes `this as *mut dyn tr_peerMsgs__virtual` (1766).
- Uniqueness check: `peer_msgs.301` and `peer_msgs.421` now appear once each as CORRECTION. Remaining duplicate CORRECTION ids `peer_io.111`, `web.010`, `web.017` predate 71c970f and are out of scope.
