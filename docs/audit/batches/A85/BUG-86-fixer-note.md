# A85 BUG-86 fixer note (worker 83-1, branch A85-T)

Bug: a ratio-limit, idle-limit or completeness callback that calls tr_torrentRemove frees the torrent synchronously (session
thread); the callers then read the freed torrent. Spec: docs/audit/batches/A82/RW-15e-design.md sec. 6.2; D-19027.

## Fix (torrent.rs only; no peer_mgr.rs line needed)
New helpers (`impl tr_torrent`, tag torrent.590): `registration()` = (session, id, registered: the session table holds this
torrent) and `registered_torrent_gone(reg)` (registered before, `torrents().get(id)` null now). Each site snapshots before the
callback and returns without touching the torrent when it is gone:
- `stop_if_seed_limit_reached` (after onRatioLimitHit / onIdleLimitHit; was :3916): returns before `is_stopping_`.
- `recheck_completeness_queued` (after onTorrentCompletenessChanged; was :6549ff): returns before set_dirty/mark_changed/save/script.
- Callers that kept reading or draining after `recheck_completeness_queued`: `do_idle_work_queued` (reads `is_stopping_`),
  `start_in_session_thread` (drain + rest), the verify-done closure (drain + verify callback), and the wrappers `do_idle_work`,
  `set_files_wanted__2`, `recheck_completeness` (they skip `emit_pending_signals` when the torrent is gone).
- `emit_pending_signals` itself is unchanged: it reads `(*tor).session` of the pointer it is given, which is live for every caller
  that goes through the sites above after this fix. peer_mgr.rs:3155 (`on_block_received_queued` then drain): nothing between
  them runs a client callback (add_block, check_piece, on_piece_completed only queue/flag), so it cannot free the torrent; no
  edit there. bandwidth_pulse already re-resolves (D-8820).
- Not fixed, other files (home: paperwork to name one, e.g. a BUG-86b on rpcimpl.rs): `rpcimpl.rs:962/:1097/:1128` call
  `set_files_wanted_queued` (-> completeness callback) and then `emit_pending_signals(tor)` with the same pointer; a removing
  completeness callback there still reads the freed torrent. Also `torrent.rs` `tr_torrentSetFileDLs` is `&mut` by contract.
  No behaviour change except skipping the removed torrent.

## Tests (new, none removed or changed)
`crates/libtransmission/src/tests/bug86_regress.rs` (+1 line in tests/mod.rs): `bug86_ratio_callback_removes_torrent`,
`bug86_idle_callback_removes_torrent` (calls `stop_if_seed_limit_reached` on a started complete torrent after setting the limit),
`bug86_completeness_callback_removes_torrent` (partial torrent, file 0 set unwanted -> partial seed -> callback removes it).
- ASan base (container, scripts/asan.sh): all three heap-use-after-free: ratio and idle at torrent.rs:3917 (read of
  `is_stopping_`), completeness at set_dirty from recheck_completeness_queued torrent.rs:6551. Log ci-logs/asan-A85-BUG86-before.log
  (group run aborts at the first error; the per-test runs are appended in the same log).
- ASan fixed: group tests::bug86_regress `rc=1 LEAK-EXIT+LEAK(harness)`, 3 passed, asan.sh exit 0 (harness leak accepted, as for
  other groups). Log ci-logs/asan-A85-BUG86-after.log.
- Module tests (container, cargo test --lib torrent peer_mgr rw15): base 129 passed (ci-logs/unit-A85-BUG86-before.log), fixed 132
  passed = 129 + 3 new (ci-logs/unit-A85-BUG86-after.log).
- fmt --check clean, clippy -D warnings clean, cargo check --workspace --all-targets clean (container). `//|`/`//@` diff vs
  90ef7f0e empty. No `[deviation:]` tag removed; only existing tag torrent.590 used.

## Unsafe (scripts/count-unsafe.sh; baseline TOTAL 1752)
After TOTAL 1759 (+7): production +3 (torrent.rs 174 -> 177: the two lookups in the helpers and the verify-closure
`registration` call, each with SAFETY), tests +4 (bug86_regress.rs: `sess_mut` and three direct `stop_if_seed_limit_reached` /
callbacks as listed in the file). Removed 0, moved 0. Every new unsafe has `// SAFETY:` (script rc 0).

## Record proposals (paperwork files them; no record file edited)
UPSTREAM_BUGS row: `| UB-xx | libtransmission/torrent.cc:488, :1857ff; peer-mgr.cc:2215, 2565-2569 | A ratio/idle-limit or
completeness callback that calls tr_torrentRemove frees the torrent synchronously (run_in_session_thread runs inline on the session
thread, session-thread.cc:214-222); torrent.cc then reads is_stopping_ / sets dirty on the freed torrent, peer-mgr.cc reads
tor->is_running() and keeps iterating torrents_ whose by_hash_ vector was erased from (torrents.cc:86-87): use after free and
iterator invalidation | Port re-resolves the torrent by id after each callback and returns when it is gone (RW-15e peer_mgr part,
BUG-86 torrent part: torrent.rs stop_if_seed_limit_reached, recheck_completeness_queued and its callers) | fixed (BUG-86; open
remainder: rpcimpl.rs set_files_wanted_queued callers) |`
DEVIATIONS row: `| torrent.6xx | torrent.cc:488, :1857ff (stop_if_seed_limit_reached, recheck_completeness and callers) | BUG-86: after a
ratio/idle/completeness client callback the torrent is looked up again by id (`registration` / `registered_torrent_gone`) and the
function returns when it is gone; upstream reads the freed torrent (UB). Behaviour differs only in that UB case | tests
bug86_regress |` (code carries the existing tag [deviation: torrent.590]; the paperwork may allocate its own number).

## Review fixes (worker 83-7, commit "A85 BUG-86: review fixes")
Covered sites corrected: the callers of the `recheck_completeness()` wrapper also read the torrent after a removing callback.
- `recheck_completeness(&mut self)` now returns `gone: bool` (`registered_torrent_gone`); `#[must_use]`.
- `on_metainfo_completed` returns at once when gone (before `date_done_`, `start_when_stable_`, `is_running`) and returns `bool`;
  `set_metainfo_finish_` returns before `on_announce_list_changed`; `set_metainfo_raw` reads nothing after it.
- `set_download_dir(.., true)` returns at once when gone (before `date_done_`); its caller `tr_torrentSetDownloadDir` ends there.
- Init path: SUPERSEDED by the re-review fixes below (it was reachable: the torrent is registered before the callback and
  `tr_torrentNew` returned a dangling pointer; the earlier "double free" wording was wrong).
New tests (tests/bug86_regress.rs): `bug86_set_download_dir_completeness_callback_removes_torrent` (complete data moved to a new
dir, files older than the torrent, `completeness_` forced to LEECH, `tr_torrentSetDownloadDir` with a removing callback) and
`bug86_idle_pulse_completeness_callback_removes_torrent` (`needs_completeness_check_` + LEECH, `tr_peerMgr::bandwidth_pulse`).
- ASan on 2f2195ec (container): set_download_dir test = heap-use-after-free at torrent.rs:7407 (write of `date_done_`) via
  tr_torrentSetDownloadDir; the idle-pulse test already PASSES on 2f2195ec (RW-15e / RW-27 re-resolve and raw receivers cover it).
  Log ci-logs/asan-A85-BUG86-before2.log. After: group tests::bug86_regress 5 passed, asan.sh rc 0 (ci-logs/asan-A85-BUG86-after2.log).
- Existing test lines changed (bug86_regress.rs, none removed, same assertions): `sess_mut` is now `unsafe fn` with a `# Safety`
  doc (review item 4); each call site binds `let sess = unsafe { sess_mut(session) }` with its `// SAFETY:` (before: safe call);
  `use crate::peer_mgr::*;` added for the new pulse test. In the completeness test `tr_torrentSetFileDLs(torr_mut(tor), ..)`
  keeps its `&mut` across the callback: the public API takes `&mut tr_torrent` as the argument, so the borrow cannot end earlier
  (comment added; rest -> BUG-55a / RW-19).
- Module tests (container): torrent peer_mgr rw15 rw27 bug86 c37 = 147 passed (145 + 2 new), ci-logs/unit-A85-BUG86-after2.log.
  fmt --check, clippy --workspace --all-targets -D warnings, cargo check --workspace --all-targets clean; line-check torrent.rs OK.
- Unsafe (count-unsafe): TOTAL 1790 (+12 vs 1778 after RW-27): production +0 (torrent.rs 193), tests +12 (bug86_regress.rs 4 -> 16:
  the `sess_mut` fn, its call sites, the pulse call). Removed 0, moved 0. Every unsafe has `// SAFETY:` (rc 0).
- Rests (corrected list): `&mut self` live across a removing callback in `set_files_wanted__2_queued`, the compat wrappers
  `recheck_completeness` / `do_idle_work` and `tr_torrentSetFileDLs` -> RW-19 / BUG-55a; rpcimpl.rs:962/:1097/:1128
  (`set_files_wanted_queued` then `emit_pending_signals(tor)`) -> proposed BUG-86b; the init path above -> RW-19.

## Re-review fixes (worker 83-9, commit "A85 BUG-86: re-review fixes")
1. set_metainfo chain (reachable when a magnet completes with the data on disk). `set_metainfo_finish_`, `set_metainfo_raw` and
   `set_metainfo` return `gone: bool` (`#[must_use]`; `on_metainfo_completed` result passed up). `use_metainfo_from_file` and
   `use_new_metainfo` take a `gone: &mut bool` out-parameter (their bool result keeps its meaning) and return at once when it is
   set, before `metadata_download_ = None`; `on_have_all_metainfo` returns when gone (before `metadata_download_ = None`);
   `tr_torrentSetMetainfoFromFile` returns `true` when gone (before `tor.error()`). Only non-`//|` lines of torrent_magnet.rs
   changed (tag torrent.590 on the changed signatures/lines).
2. Init path. `init_start_decision_` and `init` return `gone` (`#[must_use]`); `init_start_decision_` returns at once after
   `on_metainfo_completed` reports gone (before `is_done()`/`date_done_`). `tr_torrentNew` now turns its `Box` into a raw pointer
   (`Box::into_raw`) before `init`, and returns null when `init` reports gone (the torrent was removed by the callback; callers
   treat null as "not added": daemon.rs, session.rs, rpcimpl.rs:1367 already check null). No dangling pointer is returned and no
   rest is left on this path. Deviation comment (torrent.590) corrected.
   User-visible outcomes when a completeness callback removes the torrent during creation (DEV torrent.594): rpcimpl.rs ~1368
   torrent-add answers Error::CORRUPT_TORRENT (no TORRENT_ADDED notify); daemon.rs ~300 logs "Couldn't add torrent file" and leaves
   the watch file as is; session.rs ~6944/6954 the torrent is not counted in n_torrents. Upstream returns a dangling pointer there.
3. Duplicated sentence in the torrent.557 comment of `recheck_completeness_head_` removed.
4. ci-logs/asan-A85-BUG86-before2.log: appended the heap-use-after-free trace of `bug86_set_download_dir` alone on the
   `torrent.rs` of 2f2195ec (set_download_dir torrent.rs:7407 write of `date_done_`, via tr_torrentSetDownloadDir :5437).
- Rests (unchanged in kind): the `&mut self` of `use_metainfo_from_file` / `use_new_metainfo` / `on_have_all_metainfo` /
  `set_metainfo` / `init` and `tr_torrentSetMetainfoFromFile`'s `&mut tr_torrent` stay live across the removing callback (nothing
  reads or writes through them afterwards; a Stacked-Borrows rest, RW-19, the raw-receiver form needs the public
  `&mut tr_torrent` API to change). `set_metadata_piece` (torrent_magnet.rs) is the same pattern (`&mut` receiver); the
  `tr_torrent` queue closure at torrent_magnet.rs:735 calls `on_have_all_metainfo` through a raw pointer and reads nothing after.
- New tests (bug86_regress.rs, none removed, no existing test line changed except the imports `tr_error`, `tr_torrent_metainfo`,
  `c_char` added): `bug86_set_metainfo_from_file_completeness_callback_removes_torrent` (zero torrent, data aged older than the
  torrent, torrent removed with data kept; magnet torrent of the same hash; `tr_torrentSetMetainfoFromFile` with a removing
  completeness callback) and `bug86_torrent_new_completeness_callback_removes_torrent` (the same aged data; `tr_torrentNew` on the
  session thread with a removing callback must return null). Helper `aged_data_and_metainfo` and per-test hit counters
  (`MAGNET_HITS`, `NEW_HITS`; the shared `COMPLETENESS_HITS` is reset by parallel tests).
- ASan before (production of 6b34de3d; ci-logs/asan-A85-BUG86-before3.log): set_metainfo test = heap-use-after-free, read in drop of
  `metadata_download_` at torrent_magnet.rs:419 (via use_metainfo_from_file, tr_torrentSetMetainfoFromFile torrent.rs:3397);
  torrent_new test = heap-use-after-free in `is_done` at torrent.rs:5093 (init_start_decision_ <- init <- tr_torrentNew).
  After: group tests::bug86_regress 7 passed, asan.sh rc 0 (`rc=1 LEAK-EXIT+LEAK(harness)` accepted as before), ci-logs/asan-A85-BUG86-after3.log.
- Module tests (container, filters torrent peer_mgr rw15 rw27 bug86 c37): 149 passed (147 + 2 new), ci-logs/unit-A85-BUG86-after3.log.
  fmt --check, clippy --workspace --all-targets -D warnings, cargo check --workspace --all-targets clean (ci-logs/*-A85-BUG86-fix3.log);
  line-check torrent.rs and torrent_magnet.rs OK (ci-logs/linecheck-A85-BUG86-fix3.log); `git diff 6b34de3d | grep '^[-+] *//[|@]'` empty.
- Unsafe (count-unsafe): TOTAL 1795 (+5 vs 1790): production +1 (torrent.rs 193 -> 194: the `(*tor).init` deref in tr_torrentNew, with
  SAFETY), tests +4 (bug86_regress.rs 16 -> 20). Removed 0, moved 0. rc 0.
