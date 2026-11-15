# RF5c-4 applied: D-112 rulings on VR5c-2 findings W1-W5, C1-C2

Role B (review-fix, small). Applies D-112 to docs/phase2/w5-reviews/VR5c-2.md. Edits only in crates/libtransmission/src/torrent.rs, crates/libtransmission/src/stubs/session.rs, DEVIATIONS.md, and this file. `//|` and `//@` lines and tests untouched.

## Items

- W1 (6 sites, D-097(d)): done. `unsafe { &*… }` hoisted out of `tr_logAdd*Tor!` arguments into `let tor_ref` / `let this_ref` / `let tor_ref` lines, with the existing SAFETY note above. Sites: torrent.rs 3256 (LAZY files disappeared), 3781 (seed ratio), 3798 (idle limit), 4276 (pausing), 5979 (on_verify_queued), 5993 (on_verify_started). The reference is a shared borrow with no use after its macro call, so it ends before the following raw `(*this).stop_soon()` call.
- W2 (9 `&mut self` emit sites, D-111(a)): done (rule form). Sites 1541, 1575, 2460, 4898, 6375, 6611, 6786, 6968, 7026 (now shifted) keep their form. Their SAFETY notes now name the `&mut self` receiver as a second re-entry path (an observer reaching the torrent via `session->torrents().get(id)`). Raw-receiver sites `started` and `stopped` were not changed. The sites join the Phase 4 Miri list.
- W3 (torrent.rs `doomed_.emit`, now 4026): done. torrent.552 tag and Miri wording added.
- W4 (`_ => {}` in `start`, now 4118): done. Comment added, same wording as the one at 6831.
- W5 (stubs/session.rs `tr_peerIdInit`): done. The `unsafe` pointer is hoisted into `let tail` with one SAFETY line; the duplicate SAFETY inside the call is removed.
- C1 (`tr_torrentSetFileDLs`, now 6412): SAFETY wording extended with the observer re-entry path and the Phase 4 Miri list. Other C-API wrappers unchanged (accepted, no path back).
- C2 (`on_verify_done` take/restore, torrent.558, now 6131): accepted. SAFETY note records the residual (callback frees the torrent, then the `is_none()` check touches freed memory). torrent.558 row updated; joins the Phase 4 Miri list.
- Housekeeping: the active DEV rows session_id.005 (DEVIATIONS 605) and webseed.003 (636) were deleted, not re-pointed. Their WITHDRAWN rows (613, 649) state that the tags were removed because the code is now the upstream form, so the code construct is no longer a deviation. Adding a tag would contradict those WITHDRAWN rows. This is a judgement call against the literal D-112 wording; the reviewer may overrule it.
- DEVIATIONS locators: torrent.552 (list now 1539, 1573, 2459, 4028, 4235, 4291, 4903, 6382, 6618, 6793, 6975, 7033; text extended with the receiver and C1 wording), torrent.558 (6131; residual text), and the torrent.rs rows shifted by the hoists (torrent.202, 250, 251, 252, 300, 301, 350-355, 357, 400-407, 450, 451, 500, 502, 503, 550, 554-557) re-pointed to their tags.

## Phase 4 Miri list additions from RF5c-4

- W2's nine `&mut self` emit sites: torrent.rs 1541, 1575, 2460, 4898, 6375, 6611, 6786, 6968, 7026 (pre-edit numbering; current numbering is in the torrent.552 row of DEVIATIONS.md).
- torrent.rs 4028 (`doomed_.emit`, torrent.552).
- C1: tr_torrentSetFileDLs wrapper (torrent.rs 6412 pre-edit, now the `let tor = unsafe { &mut *tor }` after `tr_return_if_fail!`).
- C2: torrent.558 residual (on_verify_done).
- D-111(a) Miri sites listed in RF5c-2-applied.md are unchanged.

## CI

`scripts/dev.sh timeout 3000 bash /w/scripts/ci-inner.sh` (under the D-104 lock, single foreground run): log ci-logs/ci-run-p2w5-RF5c-4.log ends with `CI PASSED`. cargo test: 571 passed / 0 failed / 9 ignored. count-unsafe: MISSING 0 (TOTAL unsafe=3034 SAFETY=3024; one SAFETY comment removed in W5). Line-check and clippy/fmt steps passed within the run.

## DEV locators

`devcheck.py . torrent resume session peer_mgr webseed inout torrent_magnet announcer session_id`: checked 303, bad 11, all 11 NOFILE on old one-pipe WITHDRAWN rows (allowed). 0 mismatches.
