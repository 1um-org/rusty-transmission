# RF5c-3 applied (review-fix, VR5c V-F1 peer_mgr locator drift)

Files: DEVIATIONS.md only. Line-number (locator) fields of 6 rows re-pointed to the `[deviation: id]` tag lines in crates/libtransmission/src/peer_mgr.rs, after the 5c edit at peer_mgr.rs:5608 (commit d4dec27) shifted every later tag by +1. No row added or removed; no `.rs` file touched.

## Rows changed (id: old -> new)

- peer_mgr.400: 6156 -> 6157
- peer_mgr.404: 6726 -> 6727
- peer_mgr.604: 3788, 4024, 5373, 5585, 5964, 6108, 6263, 6700 -> 3788, 4024, 5373, 5585, 5965, 6109, 6264, 6701
- peer_mgr.605: 6238 -> 6239
- peer_mgr.650: 5801 -> 5802
- peer_mgr.651: 6221 -> 6222

## Devcheck

Command: `python3 -I .../scratchpad/tools/devcheck.py . peer_mgr torrent resume session webseed inout torrent_magnet announcer`

Before: checked 305, bad 19. After: checked 305, bad 13 (all NOFILE, ignored per task).

Remaining MISMATCH rows, not 5c-owned locator drift, not fixed here:
- session_id.005 (session_id.rs 288): no `[deviation: session_id.005]` tag exists in session_id.rs.
- webseed.003 (webseed.rs 1131): no `[deviation: webseed.003]` tag exists in webseed.rs.
- webseed.005 (row at webseed.rs 1221, not flagged by devcheck): its tag was removed by 06fd5dc (BF5c, "-// [deviation: webseed.005]"); the row now has no tag in the file. Restoring the tag or retiring the row is a code/ledger decision, not a locator fix.
