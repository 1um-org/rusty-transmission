# RS-05 unsafe booking check (101-R5)

Scope: `git diff 51f84808 9f895174 -- crates/` (parent of "RS-05 G1" .. "RS-05 review fixes").
Old lines are in `51f84808`, new lines in `9f895174`; all in `crates/libtransmission/src/session.rs` unless named.

`\bunsafe\b` counts (old -> new): session.rs 268 -> 258; session_alt_speeds.rs 8 -> 8; tests/session_test.rs 115 -> 115;
stats.rs 0 -> 0; transmission.rs 0 -> 0. Net -10, all in session.rs.

Method: every diff line holding `unsafe` was listed; then every multi-line `unsafe { .. }` block in old and new session.rs
was brace-matched and intersected with the changed line ranges (only the AltSpeedMediator block hits); the other four
files have no unsafe within 12 lines of a hunk.

## Keyword changes

Each callback site went from three reads (`is_some()`, user-data field, `unwrap()`), each in its own `unsafe`, to one read
of a Copy slot `Option<(fn, *mut c_void)>` (DEV session.556) in one `unsafe`. Per site: 3 keywords removed, 1 added.

| site | old | new | class | widened? | note |
|---|---|---|---|---|---|
| onIdleLimitHit | 2515, 2518, 2520 | 2158 | MERGE (3 -> 1) | no | block holds only the place read `(*this).idle_limit_hit_callback_` (copy). `is_some()` and `unwrap()` that were inside the old blocks are gone; `cb(this, tor, ud)` (2160) stays outside unsafe, as before (old 2521). Block is narrower than before. |
| onRatioLimitHit | 2549, 2552, 2554 | 2187 | MERGE (3 -> 1) | no | same shape; call at 2189 outside unsafe. |
| onMetadataCompleted | 2583, 2586, 2588 | 2216 | MERGE (3 -> 1) | no | same shape; call at 2218 outside unsafe. |
| onTorrentCompletenessChanged | 2617, 2620, 2622 | 2245 | MERGE (3 -> 1) | no | same shape; call at 2247 outside unsafe. |
| on_queue_timer, queue_start callback | 5196, 5199, 5201 | 4819 | MERGE (3 -> 1) | no | same shape; call at 4821 outside unsafe. |

## Sites with the keyword kept but the block interior or line edited

| site | old | new | class | widened? | note |
|---|---|---|---|---|---|
| AltSpeedMediator::is_active_changed | block 6248-6270 (edit 6262-6268) | block 5863-5881 (edit 5877-5879) | MERGE (2 reads -> 1, same block) | no | old read `alt_speed_active_changed_func_` and `alt_speed_active_changed_func_user_data_` separately, both inside the one existing block; now one tuple read. `func(...)` was inside the block before and is now; no new operation. |
| session_load_torrents, .torrent branch | 7026 | 6620 | unchanged keyword | **YES** | old block `unsafe { (*ctor).set_metainfo_from_file(&path, None) }` took a reference to a local `Vec`; new block `unsafe { (*ctor).set_metainfo_from_file(&path(), None) }` also calls the safe closure `path` (6617: `[&folder[..], &b"/"[..], name].concat()`, an allocation), which was outside unsafe before (old 7024). Minimal split: in the `.torrent` arm, `let p = path();` before the block and `unsafe { (*ctor).set_metainfo_from_file(&p, None) }`. The `.magnet` arm (6624) calls `path()` outside unsafe and is fine. |
| session_test loadTorrentsThenMagnets | tests/session_test.rs 753, 755 | 753, 755 | unchanged | no | only the locals outside the blocks were renamed (`TorrentFile`/`MagnetFile` -> `torrent_file`/`magnet_file`); block contents identical. |

## SAFETY texts over merged blocks

- onIdleLimitHit 2157, onRatioLimitHit 2186, onMetadataCompleted 2215, onTorrentCompletenessChanged 2244: "`this` is the live
  session ...; the slot is copied out in one read, so no borrow of the field is held during the call". Covers the only
  operation in each block (deref of `this` and copy of the slot). OK.
- on_queue_timer 4818: "as above", chaining to 4782 ("`this` is the live session ...; no `&mut tr_session` is live across
  tr_torrentStartNow or the callback"). Covers the single deref/copy. OK (the old "the callback is the re-entry path"
  remark is dropped, correctly: the call is not in the block).
- AltSpeedMediator 5862: "session is live while the session thread runs this task" plus the new re-entry comment at
  5877. Covers the update_bandwidth calls, the slot read and the callback call, as before. OK.
- session_load_torrents 6619: "the pointer is live for the duration of this access" does not speak to `path()`; moot once
  the split above is made.

## Totals

- Keywords removed: 15; added: 5 (net -10, matches 268 -> 258).
- REMOVAL: 0.
- MERGE: 5 keyword sites (15 -> 5), plus 1 in-block merge (AltSpeedMediator, keyword unchanged).
- WIDENED: 0 among the merges; 1 at an unchanged keyword: session.rs 6620 (`path()` call now inside the block; old 7026).

## Fix

Fixed in this commit (session.rs 6620): `let p = path();` before the block, `&p` inside; `path()` is outside `unsafe` again.
