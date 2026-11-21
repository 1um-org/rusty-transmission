# RW-19b S7 design addendum (A95, designer 95-D7 opus; no code)

Base: e0d5c7b0. Rust lines are of that base, `crates/libtransmission/src/` unless named; r3 lines (f3c2ce21) re-located
by content. Inputs: `../A92/RW-19b-design.md` r3 (sec. 1 C6/C7/C10, sec. 2 rows 16/24/36/F18, sec. 3.5, sec. 4 G36,
sec. 5 row 7, sec. 7 R1), review r2 N12, `../A88/RW-19-design.md` G4-G6, `../A92/RW-19b-S4-note.md`. Rulings D-19045
(R1: sound form with the lowest count that keeps the order of effects; by-id for S7 unless a behaviour change is shown;
a net raise above +6 goes to the OWNER costed before code). Assumed landed: S5 (raw `init`, the table holds the
`Box::into_raw` root; `init_start_decision_` is `unsafe fn` with a body block) and S6 (items 15/15b). Counting: D-685
(moved unsafe is not removed; "m" = measured where it differs). `count-unsafe.sh` counts per file under
`crates/*/src`, so a `#[cfg(test)]` module inside a production file counts as production and `tools/difftest` is not
counted.

## 0. Verdict
- By-id changes no behaviour where it is used (`start`, `set_location_in_session_thread`): its new `tor.is_null()`
  return cannot fire on any traced path, the lookup runs under the lock the fn already takes or on the session thread,
  and inline runs stay inline (direct table lookup, never `run_for_torrent`).
- By-id **does** change behaviour for `set_download_dir` and `on_metainfo_completed`: their public entries
  (`tr_torrentSetDownloadDir` :5456, `tr_torrentSetMetainfoFromFile` :3379) run on any thread and take no session lock,
  so a lookup at entry is either a new unlocked read of `torrents_` (a data race with addTorrent and freeTorrent) or a
  new lock. Those two take the raw form (+1 each over by-id).
- Recommended S7 = **+18 booked (+16 measured)**, split into four sub-stages of +2, +6, +4, +6 (sec. 4). The r3 raw
  form costs +27..+28. Tests: +76 blocks, 78 changed call lines (plus 76 inserted `// SAFETY:` lines).
- New facts at e0d5c7b0 (sec. 1): `start` **may free**, so R1 (b) is open to no S7 row; rpcimpl passes Start/StartNow
  as `fn(&mut)` pointers; `tr_torrentSetFileDLs` is a fifth public `&mut` entry that frees (new sub-stage S7e, OWNER).

## 1. Corrections to r3 (checked at e0d5c7b0)
| # | finding | evidence | effect |
|---|---|---|---|
| K1 | `start`, `tr_torrentStart`, `tr_torrentStartNow` **may free** (r3: "no") | `start` :4318 -> `run_for_torrent` inline on the session thread -> `start_in_session_thread` :4355 -> `recheck_completeness_queued` :4372 -> completeness callback -> tr_torrentRemove; bug86_regress.rs:73 | R1 (b) is offered for no S7 row; Start/StartNow must be raw |
| K2 | rpcimpl uses Start/StartNow as `fn(&mut tr_torrent)` pointers | rpcimpl.rs:419 (`start_fn: fn(&mut tr_torrent)`), :431, :439, :442 | 4 rpcimpl lines (track C), +1 (sec. 3) |
| K3 | `tr_torrentSetFileDLs(tor: &mut)` :6727 frees under its protector; making only `set_files_wanted__2_queued` raw moves the protector one frame up (`set_files_wanted_queued(&mut self)` :2918, rpcimpl `set_file_dls(tor: &mut)` :951, called through `gated` :1090-1093 with `f(torrent_mut(tor))`) | bug86_regress.rs:163-186 pins the free | row 24 `set_files_wanted__2_queued` leaves S7 for **S7e** (sec. 4, Q1) |
| K4 | `set_location_in_session_thread` does not free (r3: "yes via set_download_dir") | it calls `set_download_dir(path, false)` :5296; with `is_new_torrent` false only the else-if branch runs (:7458-7463: local error test, no verify, no recheck) | still re-enters (stop :5285, verify :5311): by-id form, no free |
| K5 | `start` caller :5075 (`init_start_decision_`) missing in r3 | grep `.start(` | one more call line (in the S5 block, 0) |
| K6 | `recheck_completeness_head_` :6597 has no unsafe block (r3 counted it among "merge") | file | its raw form is +2, not +1 |
| K7 | 16-C3 chain: `create_bit_torrent_peer(tor: &mut)` peer_mgr.rs:4102 -> `create_for_swarm(&mut)` peer_msgs.rs:5073 -> `create_with_sink(&mut)` :5077 -> `tr_peerMsgsImpl::new(&mut)` :1108 stores `tor_` :1132 from that `&mut`. A table-derived `tor_` alone would make the chain's own reads in `create_with_sink` (:5086-5112, through `tor_ref` :2302) foreign reads under the protected `&mut` parameters (UB) | file | chain takes `&tr_torrent` (sec. 2 row 15) |
| K8 | `announcer.rs:4166` is in a `#[cfg(test)]` module of a production file; `tools/difftest` is not counted | count-unsafe.sh | announcer +1 production; difftest 0 |
| K9 | `registration()` :2873 reads `torrents_` with no lock when `set_download_dir`/`on_metainfo_completed` run off-thread (seed branch) | :2876, :2884 | pre-existing (BUG-86 deviation), not changed by S7; Q4 |

## 2. Forms per fn (lines e0d5c7b0; "rec" = recommended, booked)
Shared rule (C10, A85 `do_idle_work_queued`, S4 note): no `&mut`/`&` of the torrent is live across a call that can
reach it through the table (`run_for_torrent*`, `verify_by_id`, `set_location_by_id`, `recheck_completeness_queued`,
`stop_by_id`); every `&mut *tor` ends with its statement. Upstream calls `tr_torrentVerify(this)` and
`tr_torrentStop(this)` here; both are `pub unsafe fn(*mut)` since RW-19 S4/S6, so a raw-holding body calls them
directly (same steps as `verify_mut`/`stop_mut`: `tr_isTorrent`, then by id; `stop_mut` also takes the lock and writes
`start_when_stable_`, `set_dirty`, as tr_torrentStop :4563-4587 does).

| # | fn (line) | rec form | by-id behaviour | raw alt | rec | raw |
|---|---|---|---|---|---|---|
| 1 | `start(&mut self)` :4230 | by-id `start_by_id` | none (a) | `unsafe fn start(this)` | +1 | +2 |
| 2 | `stop_mut(&mut self)` :4596 | unchanged; its caller :5285 calls `tr_torrentStop(tor)`; stays for inout.rs:578 (S8) | - | `unsafe fn` | 0 | +1 |
| 3 | `verify_mut(&mut self)` :6074 | removed after S7b; callers call `tr_torrentVerify(tor)` | - | `unsafe fn` + block | 0 | +2 |
| 4 | `set_location_in_session_thread(&mut self)` :5235 | by-id (session, id, ..) | none (b) | `unsafe fn(this)` | 0 (m -1) | +1 |
| 5 | `recheck_completeness_head_(&mut self)` :6597 | inlined into `recheck_completeness_queued` :6687 | n/a (private helper of a raw fn) | `unsafe fn` + block | 0 | +2 |
| 6 | `set_download_dir(&mut self)` :7421 | raw `unsafe fn(this, path, is_new)` | **changes** (c) | (by-id +1) | +2 | +2 |
| 7 | `on_metainfo_completed(&mut self)` :4781 | raw `unsafe fn(this) -> bool` | **changes** (c) | (by-id +1) | +2 | +2 |
| 8 | `recheck_completeness(&mut self)` :2924 | inlined at its two callers (6, 7), fn removed | n/a | `unsafe fn` | 0 (m -1) | +1 |
| 9 | `set_metainfo_finish_(&mut self)` :5137 (forced by 7) | inlined into `set_metainfo_raw`'s block :5168 | n/a | `unsafe fn` + block | 0 | +2 |
| 10 | `set_files_wanted__2_queued` :2478 | S7e (K3) | none | `unsafe fn` | 0 (m -1) | +1 |
| 11 | tr_torrentStart :6031, StartNow :6044 | `pub unsafe fn(tor: *mut)` | no by-id form | - | +2 each | +2 each |
| 12 | tr_torrentSetDownloadDir :5456 | `pub unsafe fn(tor: *mut, path)` | no by-id form | - | +2 | +2 |
| 13 | tr_torrentRemove :4610 (36) | `pub unsafe fn(tor: *mut, ..)` | no by-id form | - | +2 | +2 |
| 14 | `freeTorrent(Box)` :4163 (F18) | `pub unsafe fn freeTorrent(tor: *mut)` | rejected (d) | - | +1 | +1 |
| 15 | 16-C3 (K7) | `&tr_torrent` chain, `tor_` from the table | none (e) | raw chain (i) | 0 | +6 |

(a) start: callers :6038, :6051 (user pointer, `tr_isTorrent` passed), :4815, :5075 (init after addTorrent :4888, or
a registered magnet torrent), :6435 (looked up by id at :6379). A torrent is in the table from addTorrent :4888
(under the init lock) to `torrents_.remove` :4203 (under `unique_lock` :4170, after the doomed_ emit :4185), so the
lookup is never null; it runs after `unique_lock(session)`, the mutex `session_lock` :475 takes today, so no race
and no new lock. `is_deleting_` is not tested, as today.
(b) set_location: the only caller is the `run_for_torrent_with` closure :5387, which resolved the same id on the
same thread with no code between; tb17_regress.rs:149 passes a live fixture torrent on the session thread.
(c) Off-thread public entries without a lock (sec. 0). By-id would read `torrents_` unlocked (race with :4888 on a
`tr_torrentNew` thread and :4203 on the session thread) or must take the session lock where upstream takes none.
Raw keeps today's synchronization exactly. Option C in sec. 4 costs the lock variant.
(d) A safe `free_by_id` lets safe code free a torrent other code still holds (C10: torrent pointers are freed at run
time). Not offered.
(e) Production :4298 passes the swarm's torrent (registered); peer_msgs_test.rs:65, :291 create inside
`run_for_torrent` (registered); so the table lookup is the same object with root provenance.

### 2.1 Bodies (coder detail)
- **start_by_id** `pub(crate) fn start_by_id(session: *mut tr_session, id: tr_torrent_id_t, bypass_queue: bool,
  has_any_local_data: Option<bool>)`, one block (`// SAFETY:` session live (C10); the table pointer is the root
  (S5); each reborrow ends with its statement; none is live at `run_for_torrent`): `let lock =
  tr_session::unique_lock(session); let tor = (*session).torrents_.get(id); if tor.is_null() { return; }`, then the
  :4239-4314 statements with `self.` -> `(*tor).` (`torrentShouldQueue(&*tor)`,
  `set_local_error_if_files_disappeared(&mut *tor, ..)`, `tr_torrentIsSeedRatioDone(&*tor)`, the log on `&*tor`), then
  the :4318 `run_for_torrent` line unchanged (its closure block stays), `drop(lock)` at the end. `//|` lines in place.
  Callers: Start/StartNow (sec. 3), :4815 and :5075 `tr_torrent::start_by_id((*this).session, (*this).id(), ..)`
  in the S5/S7b blocks, :6435 the same with `(*tor)` in the existing block. `start(&mut self)` is removed.
- **set_location_in_session_thread** `pub fn set_location_in_session_thread(session, id, path, move_from_old_path,
  setme_state)`: the :5263 block widened to the body; lookup null -> `return` before any store. :5237
  `(*session).am_in_session_thread()`; :5258 `tr_session::close_torrent_files(session, &*tor)`; :5261, :5263, :5268,
  :5281-5282 on `(*tor)`/`&*tor`; :5285 `tr_torrentStop(tor)`; :5296 S7a `(*tor).set_download_dir(path, false)`
  (statement-scoped; K4: no re-entry), S7b `tr_torrent::set_download_dir(tor, path, false)`; :5302-5304 on `(*tor)`;
  :5311 `tr_torrentVerify(tor)`. Closure :5387-5390 -> `move |_| tr_torrent::set_location_in_session_thread(
  session_p.get(), id, &loc, move_from_old_path, state_p)` with a `SessionPtr` capture; the :5389 block goes.
- **recheck head inline**: in `recheck_completeness_queued`, the :6689 block holds a labelled block `'head: { .. }`
  with the :6602-6679 statements on `(*this)`; :6620-6622 -> `tr_torrentVerify(this); break 'head None;`; :6649
  `close_torrent_files((*this).session, &*this)`; :6658 `tr_announcerTorrentCompleted(&*this)` (takes `&tr_torrent`,
  announcer.rs:2867); :6668 `set_location_by_id((*this).session, (*this).id(), (*this).download_dir().sv(), true,
  None)` (`download_dir()` :967 returns a `tr_interned_string` by value: the slice is interned storage, not torrent
  bytes, so the inline move's write of `download_dir_` does not touch it); `lock` returned as today (same span).
- **set_download_dir (S7b)** `pub(crate) unsafe fn set_download_dir(this: *mut tr_torrent, path: &[u8],
  is_new_torrent: bool)`, one body block; :7439 `tr_torrentVerify(this)`; :7448-7451 the recheck inline: `let reg =
  (*this).registration(); tr_torrent::recheck_completeness_queued(this); if registered_torrent_gone(reg) { return; }
  emit_pending_signals(this);` (= today's `recheck_completeness` body, same order); other lines on `(*this)`.
- **on_metainfo_completed (S7b)** `pub(crate) unsafe fn on_metainfo_completed(this: *mut tr_torrent) -> bool`, one
  block; :4795 `tr_torrentVerify(this)`; :4803 recheck inline as above (gone -> `return true`); :4815
  `start_by_id(..)`; :4820 `(*this).stop_soon()`. Callers :5065 (S5 block), set_metainfo_raw (below).
- **set_metainfo_raw** :5168 block: `(*this).set_dirty(true); (*this).mark_edited(); if
  tr_torrent::on_metainfo_completed(this) { return true; } (*this).on_announce_list_changed(); false`, with the
  :5138-5148 `//|` lines; `set_metainfo_finish_` removed. Re-locate after S6.
- **freeTorrent** `pub unsafe fn freeTorrent(tor: *mut tr_torrent)`: :4166-4167 removed; :4170 `let (tor_id, lock) =
  unsafe { ((*tor).id(), tr_torrent::unique_lock(tor)) };` (id read, then lock: today's order); rest unchanged.
  Callers :4685, :8275 `unsafe { start_stop_helpers::freeTorrent(tor) }` (the block moves; 0). DEV torrent.591 text.
- **16-C3**: peer_mgr.rs:4298 `&mut *(*swarm).tor` -> `&*(*swarm).tor` (same block); :4102, peer_msgs.rs :5064,
  :5073, :5077, :1108 `&mut tr_torrent` -> `&tr_torrent`; in `new`, the existing `base: unsafe { .. }` block
  (:1127-1130) moves above `let this = Self {` and also returns `tor_ = (*torrent_in.session).torrents_.get(
  torrent_in.id())` (0). Test callers peer_msgs_test.rs:65, :291 and difftest session_modes.rs:440 (`&mut *tor`)
  coerce: unchanged. **Precondition** (coder records the trace): nothing writes torrent bytes through another
  pointer while `create_bit_torrent_peer` runs (:4102-4131 and `create_with_sink` :5085-5112: send_ltep_handshake,
  protocol_send_bitfield, protocol_send_dht_port, set_callbacks, update_desired_request_count, update_active;
  peer_msgs.rs reaches the torrent only through `tor_ref` :2302). A write found -> fallback (i) raw chain (5 `unsafe
  fn` + 1 block = +6): the stage stops for the COORD.

## 3. Public entries and call lines (grep at e0d5c7b0, `unsafe` context checked per line)
Only `pub unsafe fn(tor: *mut ..)` (the tr_torrentStop :4563 form, block-local `tr_isTorrent` over `tr_isTorrent_ptr`
as :5404) is sound: a `&mut` parameter stays protected until return while the call frees (K1, 12, 13) or writes the
torrent through the table. Bodies: Start/StartNow `let (s, id) = unsafe { (*tor).start_when_stable_ = true;
((*tor).session, (*tor).id()) }; tr_torrent::start_by_id(s, id, false|true, None);`. SetDownloadDir `unsafe { if
(*tor).download_dir_.operator_ne__2(path) { tr_torrent::set_download_dir(tor, path, true) } }`. Remove `let (session,
id) = unsafe { (*tor).is_deleting_ = true; ((*tor).session, (*tor).id()) };` then :4623-4627 unchanged (store
before the run, as :4618/:4624).

| entry | production lines | test lines (files) | already in unsafe context | Δt |
|---|---|---|---|---|
| Remove | rpcimpl.rs:469 (+1), announcer.rs:4166 (+1), difftest session_modes.rs:200 (0) | 63 (18): peer_msgs_test 27, announcer_test 12, rw15a 6, rw20b 3, move_test 2, torrents_test, rw27, rw20c, rw15b, rs07b, rs06, rpc_test, rename_test, peer_mgr_wishlist_test, c40, c37, c30, bug86 1 each | c30_tor_regress.rs:61 (unchanged) | +62 |
| Start, StartNow | session.rs:5163 (+1: `unsafe { tr_torrentStartNow(tor) }`, file style; 0 if left to the `unsafe fn on_queue_timer` body), rpcimpl.rs:419/:431/:439/:442 (+1) | 14 (10): rw27 3, rw10_webseed_golden 2, torrents_test 2, bug72, bug86, c37, rw15a, rw15b, rw18, tb17 1 each | bug72_regress.rs:54 (unchanged); rw18_regress.rs:935 changes with Δ0 (`unsafe { crate::torrent::tr_torrentStart(tor) }`) | +12 |
| SetDownloadDir | none | 2: bug86_regress.rs:235, torrents_test.rs:149 | - | +2 |

Each changed line: `unsafe { f(x, ..) }` with `torr_mut(x)` -> `x` (`&mut orphan` stays; it coerces), one
`// SAFETY:` line inserted above (count-unsafe requires it). rpcimpl `start_torrents`: (ii, rec) `start_now: bool`
parameter, `unsafe { if start_now { tr_torrentStartNow(tor) } else { tr_torrentStart(tor) } }` at :431, :439/:442
pass `false`/`true`: +1, 4 lines; (i) `start_fn: unsafe fn(*mut tr_torrent)` at :419 plus a block at :431: +2, 2
lines (the type's `unsafe` keyword counts and needs its own SAFETY line).
**Safe wrapper with unchanged call lines** (asked): possible at -4 production and Δt 0, e.g. `pub fn
tr_torrentRemove(tor: impl Into<TorrentArg<'_>>, ..)` with `From<&mut tr_torrent>`, so `torr_mut(tor)` call lines
compile as they are. **Unsound by type, rejected (R1):** Remove frees the referent of a `&mut` the safe caller may
use again (use after free in safe code); Start/StartNow/SetDownloadDir write the torrent through the table and may
free it (K1), which invalidates the caller's `&mut`. A test-only helper (`torr_remove(tor, ..)`, Δt +1 per entry)
changes the same lines (name) and departs from the upstream call text; not recommended.

## 4. Budget and sub-stages (net production booked; m = measured)
| sub | content | Δp | m | Δt | test lines changed | waits for |
|---|---|---|---|---|---|---|
| S7a | start_by_id +1; set_location by-id 0 (m -1); recheck head inline 0; F18 +1; 16-C3 0; Start/StartNow and on_verify_done call `start_by_id` (public entries still `&mut`, 0) | **+2** | +1 | 0 | 1 (tb17:149, Δ0) | S5 |
| S7b | on_metainfo_completed raw +2; set_download_dir raw +2; tr_torrentSetDownloadDir raw +2; recheck_completeness inline+removed 0 (m -1); finish_ inline 0; verify_mut removed 0 | **+6** | +5 | +2 | 2 | S5, S6, S7a |
| S7c | tr_torrentRemove raw +2; rpcimpl.rs:469 +1; announcer.rs:4166 +1 | **+4** | +4 | +62 | 62 (+1 difftest) | track C release of rpcimpl.rs:469 |
| S7d | Start/StartNow raw +4; session.rs:5163 +1; rpcimpl start_torrents +1 | **+6** | +6 | +12 | 13 | S7a; rpcimpl.rs:419-442 |
| **S7** | | **+18** | **+16** | **+76** | **78** | |
| S7e (new) | tr_torrentSetFileDLs raw +2; set_files_wanted__2_queued by-id (lock first, as :2480) 0 (m -1); rpcimpl `set_file_dls`/`gated` (:951-954, :1090-1120) 0..+1 | +2..+3 | +1..+2 | +5 | 5 (bug86:182, torrents_test:255, c37:190/194/258) | OWNER (Q1), track C |

Every sub-stage is at most +6; S7 as a whole is +18 > +6: **OWNER before code**. Costed alternatives (whole S7,
S7e excluded):
| option | Δp | Δt | note |
|---|---|---|---|
| A r3 raw receivers | +27..+28 | +76 | internals +14 (start 2, verify_mut 2, set_location 1, head 2, set_download_dir 2, on_metainfo 2, recheck 1, finish 2) + publics 8 + F18 1 + C3 0..+1 + callers 4 |
| **B recommended** | **+18** | +76 | by-id where it changes nothing, raw for the two lock-free off-thread fns, inlines for private helpers |
| C B with by-id + a session lock around the lookup for 6/7 | +16 | +76 | behaviour change: a lock on tr_torrentSetDownloadDir / tr_torrentSetMetainfoFromFile paths that upstream does not take (Q2) |
| D safe `TorrentArg` wrapper for the publics | +14 | 0 | unsound by type (sec. 3); rejected |
| E R1 (b) for non-freeing rows | - | - | no S7 row is non-freeing after K1 |
| F S7a only now, S7b-d later | +2 | 0 | leaves the freeing frames of the public entries, set_download_dir and on_metainfo_completed |
| C3 fallback (i) | +6 more | 0 | only if the 16-C3 precondition fails |

## 5. Goldens (appended to tests/rw18_regress.rs as `rw19b_*`, r3 sec. 4 rules: one session-thread closure, snapshot
returned, asserts on the test thread, no unwrap/assert inside; mutations by script in the Linux dev container,
reverted, one log per run `ci-logs/A95-S7<x>-mutations.log`; each test passes on the base)
| test | steps (one closure) and expected snapshot | S | mutation | why killed |
|---|---|---|---|---|
| G24a `rw19b_start_on_session_thread_is_inline` | stopped fixture torrent; `tr_torrentStart(tor)`; snapshot `date_started_ != 0` (set only in start_in_session_thread :4395): true | 7a | base M24a: :4318 `run_for_torrent` -> `queue_session_thread`; at S7a M24b: same edit in `start_by_id` | the session step runs after the closure: false |
| G24c `rw19b_set_download_dir_verifies_inline` | Partial fixture torrent (not a seed); `tr_torrentSetDownloadDir(tor, other dir)`; snapshot `verify_state_ != None`: true | 7b | base M24c: :7439 `verify_mut()` removed; at S7b M24d: `tr_torrentVerify(this)` moved into a `queue_session_thread` task | no verify queued at the snapshot: false |
| G24e `rw19b_start_now_bypasses_full_queue_inline` | download queue on, size 1, torrent A started; torrent B: `tr_torrentStart(B)` -> (B queued, B `date_started_` 0), `tr_torrentStartNow(B)` -> `date_started_ != 0`: [(true, true)] | 7d | base and S7d M24e: StartNow passes `bypass_queue = false` | B stays queued: (true, false) |
| G36 `rw19b_remove_on_session_thread_is_inline` | r3 sec. 4: `tr_torrentRemove` in the closure; `torrents_.get(id).is_null()`: true | 7c | base M36: `run_for_torrent_with` -> `queue_session_thread` in tr_torrentRemove | removal after the closure: false |
| G36b `rw19b_remove_marks_deleting_before_inline_free` | `(*tor).save_resume_file()`, resume path computed, `tr_torrentRemove(tor, false, ..)`; snapshot `resume file exists`: false | 7c | base and S7c M36b: the `is_deleting_` store moved below `run_for_torrent_with` | the inline free sees `is_deleting_` false and keeps the files (:4667): true (the late store hits freed memory: container, ASan) |
| existing `bug01_swarm_alive_during_doomed_emit` torrent.rs:8246 | frees_in_emit 0, swarm freed once | 7a | MF18: the remove_swarm block :4188-4195 moved above the doomed_ emit :4185 | frees_in_emit 1 |
| existing bug86_regress (:73 Start, :235 SetDownloadDir, :182 SetFileDLs) | one completeness hit, torrent gone, nothing read after | 7a/7b/7e | MB86: the `registered_torrent_gone` return removed from the inlined recheck in `set_download_dir` (S7b) | ASan heap-use-after-free (container) |
| A88 G4, G5, G5b, G6 | unchanged expectations | 7a | at S7a M5: the set_location closure body queued | as A88 |
No Miri: every S7 fn needs a session, its table and a fixture torrent (C7, as S5). 16-C3 changes no order (filters
`peer_msgs peer_mgr handshake`, GPe). Filters per sub-stage: r3 sec. 5 base set plus `rw19b bug86 bug01 tb17 rw10 rw20
rw27 c30 c37 c40 move rename announcer rpc rs06 rs07b torrents magnet peer_msgs` and difftest.

## 6. Files and lines (e0d5c7b0; re-locate after S5/S6)
```
A95-S7a: torrent.rs(4161-4219,4227-4321,4683-4686,4815,5065-5075,5232-5324,5383-5395,6036-6051,6432-6437,6593-6721,8273-8276) peer_msgs.rs(1106-1140,5064-5083) peer_mgr.rs(4102,4296-4298) tests/tb17_regress.rs(149) tests/rw18_regress.rs(append)
A95-S7b: torrent.rs(2921-2934,4777-4827,5058-5067,5135-5169,5294-5297,5454-5470,6071-6078,7419-7465) tests/bug86_regress.rs(235) tests/torrents_test.rs(149) tests/rw18_regress.rs(append)
A95-S7c: torrent.rs(4607-4629) rpcimpl.rs(469) announcer.rs(4166) tools/difftest/src/bin/difftest_peer/session_modes.rs(197-200) tests/: the 62 Remove lines of sec. 3 (c30:61 not touched) tests/rw18_regress.rs(append)
A95-S7d: torrent.rs(6029-6053) session.rs(5162-5163) rpcimpl.rs(419,431,439,442) tests/: the 13 Start lines of sec. 3 (rw18_regress.rs:935 included; bug72:54 not touched) tests/rw18_regress.rs(append)
A95-S7e (if ruled): torrent.rs(2475-2502,2910-2920,6724-6735) rpcimpl.rs(951-954,1090-1120) tests/bug86_regress.rs(182) tests/torrents_test.rs(255) tests/c37_regress.rs(190,194,258)
A95-S7 NOT: session.rs(4525-4590) peer_io.rs inout.rs crates/daemon/* web.rs webseed.rs torrent_magnet.rs resume.rs transmission.rs (re-exports unchanged)
```
Ours in rpcimpl.rs (track C): 469 (S7c), 419/431/439/442 (S7d), and 951-954/1090-1120 only if S7e is ruled. inout.rs
leaves S7 (r3 listed it; `stop_mut` keeps inout.rs:578 until S8). DEV rows: torrent.557 (start, set_location,
recheck, set_download_dir, on_metainfo_completed, the public entries), torrent.590 (inlined recheck, finish),
torrent.591 (freeTorrent), peer_msgs/peer_mgr row for 16-C3; D-697 list of every changed test line per sub-stage.

## 7. OWNER questions
- Q1 S7e: add `tr_torrentSetFileDLs` and the rpcimpl files-wanted path (K3) to RW-19b (+2..+3, track C lines), or
  record them as an open frame.
- Q2 Option B (raw, +18) or C (by-id with a new session lock on the off-thread `set_download_dir` /
  `on_metainfo_completed` paths, +16, a synchronization change).
- Q3 S7 total +18 > +6: accept B as four sub-stages (+2, +6, +4, +6), or F (S7a only).
- Q4 K9: the unlocked `registration()` table read on off-thread recheck branches (pre-existing) needs a home unit.
- Q5 rpcimpl `start_torrents`: (ii) bool parameter (+1, 4 lines) or (i) `unsafe fn` pointer (+2, 2 lines).
