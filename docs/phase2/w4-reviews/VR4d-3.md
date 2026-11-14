# VR4d-3 verification: RF4d-3 DEVIATIONS.md duplicate rows (commit a244a84)

Subject: commit a244a84, `DEVIATIONS.md` and `RF4d-3-applied.md`. Finding under review: VR4d-2 N1. Only this report was written.

## Verdict

| File | Verdict | Notes |
|---|---|---|
| `DEVIATIONS.md` | sign-off | Exactly one `CORRECTION peer_msgs.301` (745) and one `CORRECTION peer_msgs.421` (746). Stale rows removed. Text matches code. |

## Checks

- Diff scope: `git show --stat a244a84` touches only `DEVIATIONS.md` (4 deletions, 2 insertions, all in the peer_msgs 301/421 block) and the new `RF4d-3-applied.md`. No other line changed.
- Stale rows: the old `CORRECTION peer_msgs.301` (D-089 R3 text and the `&mut MessageReader` text) and both stale `CORRECTION peer_msgs.421` rows are gone. The 303 row (739) is unchanged.
- Code match, `crates/libtransmission/src/peer_msgs.rs`:
  - 301: `process_peer_message(this: *mut Self, id: u8, payload: *mut MessageReader)` at 3232 matches the row. `can_read` passes `current_payload` at 4061; tag `[deviation: peer_msgs.301]` at 4060. Matches.
  - 421: `publish(this: *mut Self, ..)` at 1759 and the callback receives `this as *mut (dyn tr_peerMsgs__virtual + 'static)` at 1766. Matches.
- Uniqueness, `peer_msgs.*` and `webseed.*`:
  - No duplicate `DEV` ids.
  - No duplicate `CORRECTION` or `WITHDRAWN` ids.
  - `peer_msgs.301` and `peer_msgs.421` each have one DEV row (709, 736) and one CORRECTION row (745, 746). The DEV+CORRECTION pairing is the existing convention and is allowed.

## Residuals (non-blocking)

- R1: DEV row `peer_msgs.301` (DEVIATIONS.md:709) still describes the old `&mut *msgs` / `&mut *current_payload` form and cites the `parts/` file. The CORRECTION at 745 supersedes it, so this is consistent with the rulebook, but a reader must follow the correction. Optional: append a pointer in the DEV row.
- R2 (out of scope): `CORRECTION peer_mgr.002` shares its id with `DEV peer_mgr.002` (VR4d-2 O3). Not in the peer_msgs/webseed filter.
- R3 (out of scope): `CORRECTION peer_io.111`, `web.010`, `web.017` duplicate ids predate a244a84, as RF4d-3-applied notes.
