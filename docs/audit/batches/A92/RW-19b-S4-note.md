# RW-19b S4: items Q, Qs, C6s, L1, L2, A3, 26a, 25 (A92, coder 92-C5)

Design: `RW-19b-design.md` r3, sec. 2 rows Q..25, sec. 3.5 item 25, sec. 3.9 C6s, sec. 5 row 4, sec. 6 S4 ranges
(f3c2ce21 lines, located by content), sec. 10 N6, N7. Base fdf73b83 (S3b, on B89 1c022e10; peer_mgr.rs is B86's frozen
code, OWNER ruling: S4 stacked on it). Files: torrent_queue.rs, torrent.rs, session.rs, peer_io.rs, peer_mgr.rs,
peer_msgs.rs (all hunks inside the S4 ranges, shifted), plus the record rows in `DEVIATIONS.md`. No edit outside the
list was forced; no test file changed.

## Form
- **Q** torrent_queue.rs: `pos_cache_: Cell<Vec<usize>>`; `get_pos(&self)` takes the Vec out of the Cell, runs the
  upstream body on it, and puts it back before each of its two returns (`MaxQueuePosition` and the cached position);
  no RefCell, no new panic site. `remove(&mut self)` reads it through `Cell::get_mut` (no take/put on `&mut` paths).
  `set_pos(&mut self)` calls `self.get_pos(id)` as before. torrent.rs `queue_position`:
  `(*self.session).torrent_queue_.get_pos(self.id())` in its existing block (N7 place form: shared retag of the field).
  `[deviation: torrent_queue.003]` (new row).
- **Qs** torrent.rs `set_queue_position`: `(*self.session).torrent_queue_.set_pos(..)`; the field `&mut` ends with the
  statement. Closed as sound (R5, no further code).
- **C6s** (place access in each existing block, sec. 3.9): torrent.rs `emit_pending_signals` (2 sites),
  `registered_torrent_gone`, `torrent_queue_.size()` in the queue sort, freeTorrent `torrents_.remove` and
  `torrent_queue_.remove`, tr_torrentNew `torrents_.get__2`, `verify_by_id`, the two VerifyMediator lookups;
  session.rs QueueMediator::store_filename, LpdMediator::torrents (N6: `&(*self.session_).torrents_`),
  WebMediator clamp, on_queue_timer (N6: `get_next_queued_torrents(&mut (*this).torrents_, ..)`, helper unchanged),
  on_save_timer, onAdvertisedPeerPortChanged, the announcer loop (`torrents_.get_all()`). SAFETY texts updated (the
  three mediator comments no longer describe a `&mut tr_session`). Stays as designed: session.rs
  `tr_sessionGetAllTorrents(session: &mut)` and the `torrents__2()` read sites.
- **A3** session.rs addTorrent: `(*this).torrents_.add(tor)`.
- **L1** peer_io.rs SAFETY text: "`&tr_session` call in `new` (`timerMaker`)".
- **L2** peer_mgr.rs HandshakeMediator: field `timer_maker_: *const (dyn TimerMaker + 'static)` (no `cast_mut`); `new`
  keeps the null check with the same panic text as the old `.expect` (`if is_null() { panic!(..) }`); read as
  `&*self.timer_maker_` in the existing `timer_maker` block.
- **26a** peer_msgs.rs `reply_to_ltep_handshake`: `&*(*this).base.base.session` for `timerMaker()` (`&self`).
- **25** peer_mgr.rs `tr_peerMgrAddPex`: `let lock = tor.session_lock();` (torrent.rs, safe, same session mutex `Arc`
  as `s.session_lock()`); `s.ensure_info_exists(tor.session, ..)`; `ensure_info_exists(&mut self, session: *mut
  tr_session, socket_address, flags, from)` (one caller) uses the parameter: the `(*self.tor).session` block is
  removed, `(*(*self.tor).session).global_address` -> `(*session).global_address` in its block. `add_pex(&mut self)`
  unchanged. `[deviation: peer_mgr.673]` extended (tag added at ensure_info_exists).
  Own soundness check (F14): on the whole AddPex path the torrent is now read only through the caller's `tor`
  (`swarm_ptr()` reads `session`/`id` through it, `session_lock()` reads `session`); the swarm (`&mut`, its own Box),
  the manager's `blocklists_`, the peer-info pool, `stats`, `mark_all_upload_only_flag_dirty` (swarm Cell) and
  `global_address` (session `ip_cache_`) are not torrent bytes; `tr_peer_info::new` gets values only. So the callers'
  protected `&mut tr_torrent` (resume.rs `add_peers`, the init chain, `on_tracker_response_queued`) see reads through
  their own child only; independent of C7. `add_pex(&self)` (r1) is not used.

Same calls, same order, same lock span (the guard is taken at the same point and dropped at return).

## Tests
`scripts/dev.sh cargo test -p libtransmission --lib -- rw15 rw18 rw19 rw22 rw27 peer_mgr session torrent blocklist
cache inout move c37 tb17 rw19b torrent_queue queue peer_io handshake resume pex` (one libtest binary, Linux dev
container):
- before (fdf73b83): `test result: ok. 374 passed; 0 failed; 0 ignored; 0 measured; 1349 filtered out`
  (`ci-logs/A92-S4-before.log`)
- after: `test result: ok. 374 passed; 0 failed; 0 ignored; 0 measured; 1349 filtered out` (`ci-logs/A92-S4-after.log`)
- Sum before = after = 374 (374 passed, 0 ignored, 0 failed); the sorted test-name lists are identical.
- Order of effects: A88 G3 (`rw19_add_torrent_swarm_keyed_by_new_id`), the rw19b goldens, the queue tests
  (torrent_queue_test, TorrentTest_queueMove*, rw27 queue positions, uns07r set_queue_position) and the resume/pex tests
  pass unchanged.

## Mutations
None: the design names no site mutation for S4 (sec. 5 row 4: "none new (no order change)"), and no changed site
changes an ordering (place access for whole-session accessors, a Cell around a cache, a comment, a pointer type, a
lock and a session pointer read from the argument instead of through the swarm).

## Checks
`scripts/dev.sh cargo check --workspace --tests` rc 0, no warnings (`ci-logs/A92-S4-check.log`);
`scripts/dev.sh cargo fmt --all --check` rc 0 (`ci-logs/A92-S4-fmt.log`); `python3 -I tools/devcheck/devcheck.py
<worktree>` rc 0 (`checked 1857 DEV rows, 293 WITHDRAWN, active 1564, findings 0`); `scripts/count-unsafe.sh` rc 0.
Devcheck and count-unsafe output: `ci-logs/A92-S4-checks.log`.

## Unsafe (scripts/count-unsafe.sh, fdf73b83 -> this commit)
Only peer_mgr.rs changes: 179 -> 178 unsafe (184 -> 183 SAFETY). torrent_queue.rs, torrent.rs 172, session.rs 269,
peer_io.rs 42, peer_msgs.rs 33 unchanged. TOTAL 1804 -> 1803 (SAFETY 1862 -> 1861). Production **-1** (booked -1,
measured -1), tests 0. The -1 is a real removal (D-685): the `(*self.tor).session` block in `ensure_info_exists` is gone
and nothing replaces it (the session comes from `tor.session`, a safe field read on the caller's reference); no unsafe
moved. All other changes sit in existing blocks.

## Records
- `DEV torrent_queue.003` (new; torrent_queue.rs 143, 235; upstream torrent-queue.h:42, :68, torrent-queue.cc:48):
  `Cell` position cache, `get_pos(&self)`.
- `DEV peer_mgr.673` (extended; lines 2382, 4377; adds peer-mgr.cc:536): item 25 lock and session from the argument.

## Changed lines of existing tests (D-697)
None. No test file is touched; no test removed.
