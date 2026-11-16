# crates/libtransmission/src/torrent.rs lines 6643-7962
lines: 1320 | unsafe: 53

## BUG?
- crates/libtransmission/src/torrent.rs:6990 — on_piece_completed emits piece_completed_ through a raw `this_ptr` taken from the live `&mut self`, so an observer that re-enters the torrent aliases the receiver (same pattern at 6808 and 7048; accepted as D-111(a) but still an aliasing hazard).
- crates/libtransmission/src/torrent.rs:6775 — `announcer_.as_mut().unwrap()` panics when the announcer is missing, where the C++ line dereferences unconditionally (UB upstream), so the failure mode changes from UB to panic.
- crates/libtransmission/src/torrent.rs:6927,6935 — `bytes_left += length` is a checked add (debug-panics on overflow) while the subtraction at 6935 uses wrapping_sub; upstream unsigned arithmetic wraps in both places, so the two are inconsistent.
- crates/libtransmission/src/torrent.rs:6911 — `tor.file_count() as tr_file_index_t` truncates the usize count, so a torrent with more files than tr_file_index_t can represent silently skips the tail.
- crates/libtransmission/src/torrent.rs:7758 — `file as tr_file_index_t` in load_checked_pieces truncates the usize loop index the same way as 6911.
- crates/libtransmission/src/torrent.rs:7588,7595,7599 — rename_path queues a closure carrying a raw `this_ptr` (AssertSend) with no guarantee the torrent outlives the session-thread run; safety rests only on the upstream contract.
- crates/libtransmission/src/torrent.rs:7785,7788 — ResumeHelper::blocks() returns an owned clone where the C++ returns `const&`; the value is a snapshot, so callers cannot observe later changes (divergence, marked p6-fix).

## UNSAFE
- crates/libtransmission/src/torrent.rs:6775,6967,7003,7059,7159 — removable-with-refactor (give tr_torrent a safe session handle or pass &Session into these methods) — raw `(*self.session)` dereference for announcer, close/flush, session-thread assert and shouldFullyVerifyAddedTorrents.
- crates/libtransmission/src/torrent.rs:6808,6990,7048 — removable-with-refactor (move the observer list out of the signal field, or emit after the `&mut self` borrow ends) — signal emit through a raw `this_ptr` to allow observer re-entry (D-111(a)).
- crates/libtransmission/src/torrent.rs:6785,6825,6838 — FFI-required — dereference of the announcer-owned `tr_tracker_event*` and its `text` pointer.
- crates/libtransmission/src/torrent.rs:6867,6880,6907,7127,7632,7655,7668 — FFI-required — C-ABI entry points (`tr_torrent*` parameters) re-derefed to call methods.
- crates/libtransmission/src/torrent.rs:7625,7628 — FFI-required — `CStr::from_ptr` on C string arguments.
- crates/libtransmission/src/torrent.rs:6681 — removable-with-refactor (make unique_lock a safe `&self` method returning a guard) — raw `self as *const` passed to unique_lock.
- crates/libtransmission/src/torrent.rs:7268,7300,7331,7399,7462 — removable-with-refactor (renameArgsAreValid, renameFindAffectedFiles, renamePath and renameTorrentFileString take `&tr_torrent` / `&mut tr_torrent`; the caller dereferences once) — internal helpers re-deref a raw pointer already live in rename_path_in_session_thread.
- crates/libtransmission/src/torrent.rs:7483 — removable-with-refactor (make rename_path_in_session_thread a safe `&mut self` method called from the session-thread closure, which holds the single reborrow) — `pub unsafe fn` taking `*mut tr_torrent`.
- crates/libtransmission/src/torrent.rs:7532,7535,7541,7544,7553 — removable-with-refactor (same `&mut self` change as 7483 removes these per-call raw derefs) — `(*this).file_count()/set_name/mark_edited/set_dirty/mark_changed`.
- crates/libtransmission/src/torrent.rs:7594,7599 — removable-with-refactor (wrap run_in_session_thread in one safe helper that owns the AssertSend capture) — unsafe session call and unsafe inner closure call.
- crates/libtransmission/src/torrent.rs:7734,7744,7788,7797,7808,7819,7828,7839,7848,7859,7868,7879,7888,7899,7918,7939,7948,7959 — removable-with-refactor (ResumeHelper holds `&'a mut tr_torrent` instead of the raw `tor_`) — every accessor re-derefs the same raw pointer.
- crates/libtransmission/src/torrent.rs:7769 — removable-with-refactor (load_checked_pieces takes `&[i64]` and asserts its length equals file count) — unchecked `mtimes.add(file)` read; the length is only a caller contract (resume.rs:1297 passes a local Vec).

## RUSTIFY
- crates/libtransmission/src/torrent.rs:7327,7355-7360,7379-7380 — renamePath returns an i32 error code and hand-saves/restores global errno; return `Result<(), io::Error>` and drop the errno dance.
- crates/libtransmission/src/torrent.rs:7494,7500,7508 — rename_path_in_session_thread uses `error = libc::EINVAL` sentinel flow; return Result and map once at the callback.
- crates/libtransmission/src/torrent.rs:6689,6699,6707,6714 — set_announce_list passes a `tr_error` out-param (`Some(&mut save_error)`) and checks `has_value()`; a Result return removes the out-param.
- crates/libtransmission/src/torrent.rs:7370-7371 — renamePath uses the same `tr_error` out-param pattern in `tr_sys_path_rename`; use Result.
- crates/libtransmission/src/torrent.rs:7741 — load_checked_pieces takes `mtimes: *const i64` with an implicit length; take `&[i64]`.
- crates/libtransmission/src/torrent.rs:7488,7583,7592,7599,7618 — `callback_user_data: *mut c_void` is threaded through rename_path even though the Rust closure already captures its state; keep only at the C ABI wrapper.
- crates/libtransmission/src/torrent.rs:7756-7763 — manual index loop over parallel arrays (`found`, `mtimes[file]`, `file_mtimes_[file]`); use zip/iter_mut.
- crates/libtransmission/src/torrent.rs:6911-6939 — manual `for i in 0..(n as tr_file_index_t)` index loop over file indices; use an iterator over file ids.
- crates/libtransmission/src/torrent.rs:7272,7304 — manual index loops over `file_subpath(i)`; iterate the file list directly.

## DRY / YAGNI / KISS
- crates/libtransmission/src/torrent.rs:7410-7419,7438-7451 — renameTorrentFileString repeats the same `subpath[oldpath_len + 1..]` splice in two branches; one prefix-replace helper removes both.
- crates/libtransmission/src/torrent.rs:7894-7911,7913-7930 — load_download_dir and load_incomplete_dir are identical apart from the field names; one helper covers both.
- crates/libtransmission/src/torrent.rs:7805-7888 — eight near-identical ResumeHelper getter/setter pairs (date_added, date_done, seconds_downloading, seconds_seeding) each repeat `unsafe { (*self.tor_) }`; a macro or the `&mut tr_torrent` refactor collapses them.
- crates/libtransmission/src/torrent.rs:6825,6838 — Warning and Error arms each dereference `event.text` separately; one shared deref suffices.
- crates/libtransmission/src/torrent.rs:7272,7304 — renameArgsAreValid and renameFindAffectedFiles walk all file subpaths with the same loop shape; a shared iterator avoids the duplication.
- crates/libtransmission/src/torrent.rs:6898 — TEST-ONLY: tr_torrentGetBytesLeftToAllocate (only caller crates/libtransmission/src/tests/torrents_test.rs:288).
- crates/libtransmission/src/torrent.rs:6884 — TEST-ONLY: tr_torrentGetTrackerListToBuf (only callers crates/libtransmission/src/tests/torrents_test.rs:283-284).
- crates/libtransmission/src/torrent.rs:7118 — TEST-ONLY: tr_torrentFindFile (only caller crates/libtransmission/src/inout.rs:562, which sits inside the `#[cfg(test)]` module starting at line 541).
- crates/libtransmission/src/torrent.rs:7638 — TEST-ONLY: tr_torrentSetFilePriorities (only caller crates/libtransmission/src/tests/torrents_test.rs:304; rpcimpl calls the method, not this wrapper).
- crates/libtransmission/src/torrent.rs:7133-7139 — tr_torrentFindFileToBuf has no Rust caller at all (C-ABI re-export only, crates/libtransmission/src/transmission.rs:1361); flag for the dead-code unit.

## COMPLEXITY
- crates/libtransmission/src/torrent.rs:7483 — rename_path_in_session_thread, ~9 branches, nesting depth 4 (lines 7496-7566).
- crates/libtransmission/src/torrent.rs:7143 — set_download_dir, ~7 branches (if/else-if with &&, nested if/else), depth 3.
- crates/libtransmission/src/torrent.rs:6783 — on_tracker_response, match with 4 arms plus nested if with ||, ~8 branches, depth 3.
- crates/libtransmission/src/torrent.rs:7392 — renameTorrentFileString, ~8 branches, depth 3.
- crates/libtransmission/src/torrent.rs:7324 — renamePath, ~5 branches, depth 3.
- crates/libtransmission/src/torrent.rs:7055 — on_block_received, ~5 branches (if, for, if, if/else), depth 3.
- crates/libtransmission/src/torrent.rs:7243 — renameArgsAreValid, four `||` operands plus two ifs, ~6 branches.

## REWRITE?
no — the code is a line-by-line port with deviation markers; the findings are local (error-code and out-param returns, raw-pointer ResumeHelper, duplicated helpers), not a structural rewrite.
