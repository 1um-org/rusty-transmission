# RF5c-2 applied (D-111(a) aliasing, plus the two cosmetics left by RF5c-1)

Form used everywhere: D-070..D-072 / D-081 raw receiver `this: *mut tr_torrent` (RF5b-1 precedent), each member call `unsafe { (*this).m(..) }` with a SAFETY line above (tag above SAFETY), the raw pointer derived once.

## Findings
- R5c-1 3 (sequential-download emits, torrent.rs `set_sequential_download`, `set_sequential_download_from_piece`): APPLIED. Receiver is `(*this).<signal>_.emit((this, ..))` from one raw pointer; tag torrent.552 (was missing at both, fixed in RF5c-1), SAFETY now names the re-entry path. Miri list.
- R5c-2 1 (all torrent.552 emit sites): APPLIED at `set_files_wanted__2`, `set_metainfo` (got_metainfo_), `recheck_completeness` (done_), `set_file_priorities` (priority_changed_), `on_tracker_response` (swarm_is_all_upload_only_), `on_piece_completed`, `on_piece_failed`, and the already-raw `start_in_session_thread` (started_) and `stop_now` (stopped_). Old form `self.sig.emit((self as *mut, ..))` is gone: `let this_ptr = self as *mut tr_torrent; unsafe { (*this_ptr).sig.emit((this_ptr, ..)) }`. DEV torrent.552 rewritten (classification "compile only" corrected; residual aliasing named).
- R5c-2b 1 (`set_queue_position`): APPLIED. `pub unsafe fn set_queue_position(this: *mut tr_torrent, ..)`; five callers `tr_torrent::set_queue_position(tor, ..)`. DEV torrent.557.
- R5c-2b 2 (`set_files_wanted__2` emit): APPLIED, see R5c-2 1.
- R5c-3 2 (`stop_if_seed_limit_reached`): APPLIED, raw receiver; the one external caller (peer_mgr.rs, update_pex/rechoke loop) is changed to `tr_torrent::stop_if_seed_limit_reached(tor)` and tagged torrent.557. DEV torrent.557.
- R5c-3 3 (`start_in_session_thread`): APPLIED, raw receiver; caller in the `start` closure updated. torrent.557.
- R5c-3 4 (`stop_now`): APPLIED, raw receiver; 3 callers updated (`tr_torrentStop` closure, the remove path, the free-function path). torrent.557.
- R5c-4 6 (announcer callback): APPLIED. The closure turns the announcer's `&mut tr_torrent` into a raw pointer once and calls `(*tor).on_tracker_response(..)` only through it; torrent.556 row text extended. `ResumeHelper::new` accepted as reviewed.
- R5c-5 1 (`on_verify_done` `verify_done_callback_`): APPLIED. `Option::take` before the call, restore afterwards unless the callback installed a new one (upstream calls in place). DEV torrent.558.
- R5c-5 2 (`VerifyMediator::on_piece_checked`): APPLIED. No `&mut tr_torrent` for the body: `let tor: *mut tr_torrent = self.tor_;`, each access a raw place expression with a SAFETY line stating the verify-worker thread, unlocked as upstream (mirrored, Miri list). No DEV row (rule form).
- R5c-6b 1 (`rename_path_in_session_thread` stale `this`): APPLIED. Raw receiver (derived once by the caller, no `let this = self as *mut` in the body), so the pointer passed to the rename callback is the one used for all writes. Caller closure in `rename_path` updated. torrent.557.
- R5c-6b C (`on_piece_failed`, got_bad_piece_ observers): checked. Observers are in peer_mgr.rs (2223, 2227, 3456, 3533), ignore the torrent argument and use their own `this_ptr`; no `&mut tr_torrent` alias is created. Emit site as torrent.552.
- Cosmetic R5c-4 7 (SAFETY placement 5152, 5178: `tr_torrentGetDownloadDir`, `tr_torrentGetCurrentDir`): NO CHANGE. Re-read: the SAFETY line sits directly above the `unsafe` expression after the `//|` mirror line, which is the R5a-1 1 / RF5b-1 placement (tags above SAFETY); there is nothing outside the standard placement.
- Cosmetic R5c-5 layout: APPLIED. `on_tracker_response` (signature at impl level, body by brace depth) and `tr_torrentSetTrackerList` .. `tr_torrentGetBytesLeftToAllocate` (incl. the nested bare blocks of the `for` body) re-indented, Rust lines only; `//|` lines untouched. The "`//|` after the Rust signature" ordering is mirror text and is not changed.

## DEV rows
- torrent.552 rewritten (text, locators 11 sites). torrent.556 text extended. New torrent.557 (raw receivers: set_queue_position, stop_if_seed_limit_reached, start_in_session_thread, stop_now, rename_path_in_session_thread; peer_mgr caller tagged) and torrent.558 (verify_done_callback_ take/restore). Locators of every `torrent.*` row regenerated from the tag lines (the edits shifted lines); next free id is torrent.559.

## Phase 4 Miri list (D-111(a): `&mut` live across observer calls, or mirrored unsynchronised access)
Live `&mut` to the signal field (the `emit` receiver) across observers, all torrent.rs, tag torrent.552: `set_sequential_download` (sequential_download_changed_), `set_sequential_download_from_piece`, `set_files_wanted__2` (files_wanted_changed_), `start_in_session_thread` (started_), `stop_now` (stopped_), `set_metainfo` (got_metainfo_), `recheck_completeness` (done_), `set_file_priorities` (priority_changed_), `on_tracker_response` (swarm_is_all_upload_only_), `on_piece_completed` (piece_completed_), `on_piece_failed` (got_bad_piece_); plus `tr_torrentFreeInSessionThread`/doomed_ emit via `(*tor).doomed_.emit` (already raw before this RF, same receiver class, untagged). An observer touching the same signal through the pointer would alias it. Also: `VerifyMediator::on_piece_checked` (verify-worker thread, unsynchronised access mirrored from upstream). Not changed and not in D-111(a): `&mut self` methods that derive `self as *mut` for callees (e.g. `set_metainfo`, `on_announce_list_changed`, `on_tracker_response` `tr_peerMgrAddPex`); the pointer is a child of the protected `self`, so it is sound under Stacked Borrows, but they remain candidates for the Miri pass.

## Evidence
CI PASSED (ci-logs/ci-run-p2w5-RF5c-2.log; line-check OK, count-unsafe torrent.rs 318/318). cargo test --workspace 571 passed / 0 failed / 9 ignored. devcheck torrent resume session: 2 mismatches, both pre-existing and not in this task (torrents.001 NOFILE stub, session_id.005); torrent.* 0.

## Handover
None, task complete.
