# RW-19b S7 design addendum r3 (A95, designer 95-D7 r1, 95-D7b r2, 95-D7c r3 opus; no code)

Base: e0d5c7b0. Rust lines are of that base, `crates/libtransmission/src/` unless named; sec. 6 also gives the lines at
A95-RW after S5 (da22f887; S5 moves only torrent.rs, sec. 8). Inputs: `../A92/RW-19b-design.md` r3 (sec. 1 C6/C7/C10,
sec. 2 rows 16/24/36/F18, sec. 3.5, sec. 4 G36, sec. 5 row 7, sec. 7 R1), `../A88/RW-19-design.md` G4-G6,
`../A92/RW-19b-S4-note.md`, reviews `RW-19b-S7-design-review.md` (95-RD7, F1-F10; sec. 9) and
`RW-19b-S7-design-review-r2.md` (95-RD7b, N1-N10; sec. 10). Rulings: D-19045 as refined by **D-19050** (R1: the lowest
count among the sound forms that keep upstream's function structure and the order of effects; by-id where it changes no
behaviour; a net raise above +6 goes to the OWNER costed before code). Assumed landed: S5 (A95-RW da22f887) and S6
(items 15/15b, being coded; re-locate by content after it). Counting: D-685 (moved unsafe is not removed; "m" = measured
where it differs). `count-unsafe.sh` counts per file under `crates/*/src`, so a `#[cfg(test)]` module inside a production
file counts as production and `tools/difftest` is not counted. Booking basis (F6): every unsafe op gets its own
`// SAFETY:` block, also inside an `unsafe fn` (lib.rs:26 `#![allow(unsafe_op_in_unsafe_fn)]` makes the 0 form legal
today, but PLAN-units-rustify-dc.md:14 enables the lint), so a raw fn is booked "fn + block".

## 0. Verdict and rulings (D-19050)
- Form **B** (ruled, Q2): by-id where it changes nothing, raw for the two lock-free off-thread fns, inlines for private
  helpers, upstream's function structure kept, no new lock. F5 (split of `set_download_dir`) and C (new lock) are not
  taken. S7a-S7d = **+18 booked (+16 m)**: +2, +6, +4, +6.
- **S7a-S7e all in this wave, each its own commit and review** (Q3), gated together at batch end (F9, sec. 4).
- S7e (Q1, ruled in): proposed form **E1, +7 booked (+6 m)**, **pending OWNER ruling (above +6)**; D-19050's +2..+3
  came from the r1 by-id queued fn, which is unsound (sec. 2.2, N1/N2).
- Q5: `start_torrents` takes a bool (+1). Q4: K9 is **BUG-91** (wave 3, out of S7 scope). Q6: K10 is **BUG-92, fixed in
  S7d** at 0 extra unsafe (sec. 2.3), two container-ASan regression tests in bug86_regress.rs.
- By-id changes no behaviour where used (`start`, `set_location_in_session_thread`): its `tor.is_null()` return cannot
  fire on any traced path, inline runs stay inline. `start_by_id` looks up under the lock `start` takes today; the
  set_location lookup is an unlocked session-thread read of `torrents_`, the shape of `run_for_torrent_with` :4338 (F4).
- By-id would change `set_download_dir` and `on_metainfo_completed`: their public entries (`tr_torrentSetDownloadDir`
  :5456, `tr_torrentSetMetainfoFromFile` :3379) run on any thread with no session lock, so an entry lookup adds an
  off-thread unlocked read of `torrents_` on every call or a new lock: both raw.
- Tests: S7a-S7d **+87 test blocks** (76 call lines + 11 golden/regression closures), 78 existing call lines changed
  (plus 76 inserted `// SAFETY:` lines). S7e +5 (sec. 2.2). r3 raw (option A): +27..+28.

## 1. Corrections to r3 (checked at e0d5c7b0)
| # | finding | evidence | effect |
|---|---|---|---|
| K1 | `start`, `tr_torrentStart`, `tr_torrentStartNow` **may free** (r3: "no") | `start` :4318 -> `run_for_torrent` inline -> `start_in_session_thread` :4355 -> `recheck_completeness_queued` :4378 -> `onTorrentCompletenessChanged` :6695 -> client tr_torrentRemove; guarded by BUG-86 `registration`/`registered_torrent_gone` :4376-4381; pinned by G24k | R1 (b) open to no S7 row; Start/StartNow raw |
| K2 | rpcimpl uses Start/StartNow as `fn(&mut tr_torrent)` pointers | rpcimpl.rs:419, :431, :439, :442 | bool form +1 (Q5) |
| K3 | `tr_torrentSetFileDLs(tor: &mut)` :6727 frees under its protector; the protector sits in several frames (sec. 2.2) | bug86_regress.rs:164-189 pins the free | S7e |
| K4 | `set_location_in_session_thread` does not free (r3: "yes") | :5296 passes `is_new_torrent` false, so only :7458-7463 runs (`set_local_error_if_files_disappeared` :3444: no re-entry); a removed queued verify calls `on_verify_done(true)` (verify.rs:667), an aborted one runs no recheck (:6356) | re-enters (stop :5285, verify :5311): by-id, no free |
| K5 | `start` caller :5075 (`init_start_decision_`) missing in r3 | grep `.start(` | one more call line (S5 block, 0) |
| K6 | `recheck_completeness_head_` :6597 has no unsafe block | file | raw form +2, not +1 |
| K7 | 16-C3 chain: `create_bit_torrent_peer(tor: &mut)` peer_mgr.rs:4102 -> `create_for_swarm` peer_msgs.rs:5073 -> `create_with_sink` :5077 -> `tr_peerMsgsImpl::new(&mut)` :1108 stores `tor_` :1132; a table-derived `tor_` alone makes the chain's reads (:5086-5112, `tor_ref` :2302) foreign reads under protected `&mut` (UB) | file | chain takes `&tr_torrent` (row 15) |
| K8 | `announcer.rs:4166` is in a `#[cfg(test)]` module (:4125) of a production file; `tools/difftest` not counted | count-unsafe.sh | announcer +1 production; difftest 0 |
| K9 | `registration()` :2873 reads `torrents_` with no lock when `set_download_dir`/`on_metainfo_completed` run off-thread (seed branch) | :2876, :2884 | pre-existing; **BUG-91**, wave 3, not in S7 |
| K10 | after a freeing Start the freed pointer goes to client callbacks | rpcimpl.rs:431-433 STARTED `rpcNotify`; session.rs:5163-5174 `cb(this, tor, ..)`, and later candidates of the :5161 loop; upstream rpcimpl.cc:358/:377, session.cc:723-729 the same | **BUG-92, fixed in S7d** (sec. 2.3) |

## 2. Forms per fn (lines e0d5c7b0; form B, booked)
Shared rule (C10, A85 `do_idle_work_queued`, S4 note): no `&mut`/`&` of the torrent is live across a call that can
reach it through the table (`run_for_torrent*`, `verify_by_id`, `set_location_by_id`, `recheck_completeness_queued`,
`stop_by_id`); every `&mut *tor` ends with its statement. Upstream calls `tr_torrentVerify(this)` and
`tr_torrentStop(this)` here; both are `pub unsafe fn(*mut)` since RW-19 S4/S6, so a raw-holding body calls them
directly (same steps as `verify_mut`/`stop_mut`: `tr_isTorrent`, then by id; `stop_mut` also takes the lock and writes
`start_when_stable_`, `set_dirty`, as tr_torrentStop :4563-4587 does).

| # | fn (line) | form | by-id behaviour | raw alt | Δp | raw |
|---|---|---|---|---|---|---|
| 1 | `start(&mut self)` :4230 | by-id `start_by_id` (`pub(crate)`) | none (a) | `unsafe fn start(this)` | +1 | +2 |
| 2 | `stop_mut(&mut self)` :4596 | unchanged; caller :5285 calls `tr_torrentStop(tor)`; stays for inout.rs:578 (S8) | - | `unsafe fn` | 0 | +1 |
| 3 | `verify_mut(&mut self)` :6074 | removed in S7b; callers call `tr_torrentVerify(tor)` | - | `unsafe fn` + block | 0 | +2 |
| 4 | `set_location_in_session_thread(&mut self)` :5235 | by-id, `pub(crate)` (F3) | none (b) | `unsafe fn(this)` | 0 (m -1) | +1 |
| 5 | `recheck_completeness_head_(&mut self)` :6597 | inlined into `recheck_completeness_queued` :6687 | n/a | `unsafe fn` + block | 0 | +2 |
| 6 | `set_download_dir(&mut self)` :7421 | raw `unsafe fn(this, path, is_new)` | **changes** (c) | (by-id +1) | +2 | +2 |
| 7 | `on_metainfo_completed(&mut self)` :4781 | raw `unsafe fn(this) -> bool` | **changes** (c) | (by-id +1) | +2 | +2 |
| 8 | `recheck_completeness(&mut self)` :2924 | inlined at 6 and 7, removed | n/a | `unsafe fn` | 0 (m -1) | +1 |
| 9 | `set_metainfo_finish_(&mut self)` :5137 | inlined into `set_metainfo_raw`'s block :5168 | n/a | `unsafe fn` + block | 0 | +2 |
| 10 | files-wanted frames | S7e (sec. 2.2) | - | - | - | - |
| 11 | tr_torrentStart :6031, StartNow :6044 | `pub unsafe fn(tor: *mut)` | no by-id form | - | +2 each | +2 each |
| 12 | tr_torrentSetDownloadDir :5456 | `pub unsafe fn(tor: *mut, path)` | no by-id form | - | +2 | +2 |
| 13 | tr_torrentRemove :4610 (36) | `pub unsafe fn(tor: *mut, ..)` | no by-id form | - | +2 | +2 |
| 14 | `freeTorrent(Box)` :4163 (F18) | `pub unsafe fn freeTorrent(tor: *mut)` | rejected (d) | - | +1 | +1 |
| 15 | 16-C3 (K7) | `&tr_torrent` chain, `tor_` from the table | none (e) | raw chain (i) | 0 | +6 |

(a) start: callers :6038, :6051 (user pointer, `tr_isTorrent` passed), :4815, :5075 (init after addTorrent, or a
registered magnet torrent), :6435 (looked up by id at :6379). A torrent is in the table from addTorrent (at S5 in
`init`'s raw block, da22f887:5114, under the init lock) to `torrents_.remove` :4203 (under `unique_lock` :4170, after
the doomed_ emit :4185), so the lookup is never null; it runs after `unique_lock(session)`, the mutex `session_lock` :475
takes today (both `session_mutex_`, session.rs:2020-2024): no race, no new lock. `is_deleting_` not tested, as today.
(b) set_location: the only caller is the `run_for_torrent_with` closure :5387, which resolved the same id on the same
thread with no code between; tb17_regress.rs:149 passes a live fixture torrent on the session thread (in the crate, so
`pub(crate)` holds; a safe `pub fn` dereferencing a caller's `*mut tr_session` would be unsound as public API, C10).
(c) Off-thread public entries without a lock (sec. 0); raw keeps today's synchronization.
(d) A safe `free_by_id` lets safe code free a torrent other code still holds (C10). Not offered.
(e) Production :4298 passes the swarm's torrent (registered); peer_msgs_test.rs:65, :291 create inside
`run_for_torrent` (registered); difftest session_modes.rs:440 gets it from `tr_torrentNew` (:175, registered) (F10);
the table lookup is the same object with root provenance.

### 2.1 Bodies (coder detail; lines e0d5c7b0, re-locate per sec. 6/8)
- **start_by_id** `pub(crate) fn start_by_id(session: *mut tr_session, id: tr_torrent_id_t, bypass_queue: bool,
  has_any_local_data: Option<bool>)`, one block (`// SAFETY:` session live (C10); the table pointer is the root (S5);
  each reborrow ends with its statement; none is live at `run_for_torrent`): `let lock = tr_session::unique_lock(
  session); let tor = (*session).torrents_.get(id); if tor.is_null() { return; }`, then the :4239-4314 statements on
  `(*tor)` (`torrentShouldQueue(&*tor)`, `set_local_error_if_files_disappeared(&mut *tor, ..)`,
  `tr_torrentIsSeedRatioDone(&*tor)`, the log on `&*tor`), then the :4318 `run_for_torrent` line unchanged,
  `drop(lock)` at the end. Callers :4815, :5075 (da22f887:5080) `tr_torrent::start_by_id((*this).session,
  (*this).id(), ..)`, :6435 the same with `(*tor)`, Start/StartNow (sec. 3). `start` is removed.
- **set_location_in_session_thread** `pub(crate) fn set_location_in_session_thread(session, id, path,
  move_from_old_path, setme_state)`: the :5263 block widened to the body; lookup null -> `return` before any store.
  :5237 `(*session).am_in_session_thread()`; :5258 `tr_session::close_torrent_files(session, &*tor)`; :5261, :5263,
  :5268, :5281-5282 on `(*tor)`/`&*tor`; :5285 `tr_torrentStop(tor)`; :5296 `(*tor).set_download_dir(path, false)`
  (statement-scoped; K4) at S7a, `tr_torrent::set_download_dir(tor, path, false)` at S7b; :5302-5304 on `(*tor)`;
  :5311 `tr_torrentVerify(tor)`. Closure :5387-5390 -> `move |_| tr_torrent::set_location_in_session_thread(
  session_p.get(), id, &loc, move_from_old_path, state_p)` with a `SessionPtr` capture; the :5389 block goes.
- **recheck head inline**: in `recheck_completeness_queued`, the :6689 block holds `'head: { .. }` with the
  :6602-6679 statements on `(*this)`; :6620-6622 -> `tr_torrentVerify(this); break 'head None;`; :6649
  `close_torrent_files((*this).session, &*this)`; :6658 `tr_announcerTorrentCompleted(&*this)`; :6668
  `set_location_by_id((*this).session, (*this).id(), (*this).download_dir().sv(), true, None)` (`download_dir()` :967
  returns an interned string by value); `lock` returned as today.
- **set_download_dir (S7b)** `pub(crate) unsafe fn set_download_dir(this: *mut tr_torrent, path: &[u8],
  is_new_torrent: bool)`, one body block; :7439 `tr_torrentVerify(this)`; :7448-7451 the recheck inline: `let reg =
  (*this).registration(); tr_torrent::recheck_completeness_queued(this); if registered_torrent_gone(reg) { return; }
  emit_pending_signals(this);` (today's `recheck_completeness` body, same order), then :7453 `date_done_`.
- **on_metainfo_completed (S7b)** `pub(crate) unsafe fn on_metainfo_completed(this: *mut tr_torrent) -> bool`, one
  block; :4795 `tr_torrentVerify(this)`; :4803 recheck inline as above (gone -> `return true`), then :4804 `date_done_`;
  :4815 `start_by_id`; :4820 `(*this).stop_soon()`. Callers :5065 (da22f887:5070) and set_metainfo_raw.
- **set_metainfo_raw** :5168 block: `(*this).set_dirty(true); (*this).mark_edited(); if
  tr_torrent::on_metainfo_completed(this) { return true; } (*this).on_announce_list_changed(); false`, with the
  :5138-5148 `//|` lines; `set_metainfo_finish_` removed. Re-locate after S6 (S6 holds 5125-5172).
- **freeTorrent** `pub unsafe fn freeTorrent(tor: *mut tr_torrent)`: :4166-4167 removed; :4170 `let (tor_id, lock) =
  unsafe { ((*tor).id(), tr_torrent::unique_lock(tor)) };` (today's order). Callers :4685, :8275 `unsafe {
  start_stop_helpers::freeTorrent(tor) }` (the block moves; 0). DEV torrent.591 text.
- **16-C3**: peer_mgr.rs:4298 `&mut *(*swarm).tor` -> `&*(*swarm).tor`; :4102, peer_msgs.rs :5064, :5073, :5077,
  :1108 `&mut tr_torrent` -> `&tr_torrent`; in `new`, the `base: unsafe { .. }` block (:1127-1130) moves above `let this
  = Self {` and also returns `tor_ = (*torrent_in.session).torrents_.get(torrent_in.id())` (0). Callers
  peer_msgs_test.rs:65, :291, difftest session_modes.rs:440 coerce: unchanged. **Precondition** (coder records the
  trace): nothing writes torrent bytes through another pointer while `create_bit_torrent_peer` runs (:4102-4131,
  `create_with_sink` :5085-5112). A write found -> fallback (i) raw chain (+6): the stage stops for the COORD.

### 2.2 S7e: files-wanted path (Q1 ruled in; form E1 **proposed, pending OWNER ruling (above +6)**)
Callers at e0d5c7b0: `set_files_wanted` :920 (`pub`) has none (rpcimpl.rs:1551/1554, torrent_ctor.rs:778/957 are
`tr_ctor::set_files_wanted`); `set_files_wanted__2` :2910 is called by `init_files_wanted` :912 (bootstrapping) and
:922; `set_files_wanted_queued` :2918 by tr_torrentSetFileDLs :6733 and rpcimpl `set_file_dls` :953 (via `gated`
:1090-1093, closures :1112, :1118; the same `gated` serves :1128 priorities and :1145 sequential piece).
Why raw, not by-id, for `set_files_wanted__2_queued` (N2): the bootstrapping callers are registered (both run in
`init`'s resume step after addTorrent da22f887:5114: torrent_ctor.rs:697 `init_torrent_wanted(tor: &mut)`, resume.rs:236
`load_dnd(tor: &mut)`), but each holds a protected `&mut tr_torrent` across the call and a by-id body writes the
torrent through the table pointer: a foreign write under a protector (C10). Raw keeps the caller's provenance.
**E1** (proposed): tr_torrentSetFileDLs `pub unsafe fn(tor: *mut, ..)`, block calls the queued fn with `false` (+2);
`set_files_wanted__2_queued` `pub(crate) unsafe fn(this: *mut, ..)`, `tr_torrent::unique_lock(this)` first (as :2480),
blocks :2484/:2497 merged into one body block (+1, m 0); `set_files_wanted__2` folded into `set_files_wanted` :920,
raw `pub(crate) unsafe fn(this, ..)` (queued call with `false`, gone check, `emit_pending_signals`; +2; 1:1 row:
upstream's private overload goes into its public twin, same calls and order); `init_files_wanted(&mut self)` :910
calls the queued fn with `true` + `emit_pending_signals` in one block (+1); `set_files_wanted_queued` :2918 removed
(0); rpcimpl `set_file_dls(tor: *mut ..)` one block (+1), `gated` passes `*mut` and the :1128/:1145 closures reborrow
`torrent_mut(t)` statement-scoped (0); `do_idle_work` :2901 a named rest (N10, below). Δt +5: bug86:182,
torrents_test:255, c37:190/194/258; G24h's call line Δ0.
| option | rows | Δp | m | keeps structure |
|---|---|---|---|---|
| **E1 (proposed)** | as above | **+7** | +6 | yes |
| E1 + raw `do_idle_work` | E1, `unsafe fn do_idle_work(this)` +1, c37:181 changes (Δt +6) | +8 | +7 | yes |
| E2 | `set_files_wanted__2` kept as raw wrapper +2 (no fold), init block +1 | +9 | +8 | yes |
| E2 max | E2 + second gated path +1 + raw `do_idle_work` +1 | +11 | +10 | yes |
| E3 | E1 with the uncalled `set_files_wanted` :920 (and `__2`) removed | +5 | +4 | no: an upstream member goes |
| E4 | the `!is_bootstrapping` tail moves to the non-bootstrapping callers, queued fn stays `&mut self` | +5 | +4 | no: body split (as F5) |
| E5 | E3 + E4 | +3 | +2 | no: two deviations |
| r1 by-id queued fn (D-19050's +2..+3) | - | +2..+3 | - | unsound (N2) |
The rpcimpl row has no 0 form: any `*mut` path into a raw fn needs one block somewhere (a safe by-id wrapper moves the
+1 into torrent.rs). **`do_idle_work(&mut self)` :2901 (N10)**: a `pub` safe test wrapper (only caller c37:181; the
pulse calls `do_idle_work_queued`) that frees under its protector when a ratio/idle callback removes. S7e records it as
a rest row (DEV torrent.590, "rest: `&mut self` test wrapper, frees under protector") and homes it in **S8**, which
already closes the other kept `&mut` wrapper (`stop_mut`, inout.rs:578): there `unsafe fn do_idle_work(this)` (+1) and
c37:181 changes, unless S8's R1 costing rules otherwise.

### 2.3 BUG-92 in S7d (Q6; N4; 0 extra unsafe)
- rpcimpl `start_torrents` :431-433: after the start (`unsafe { if start_now { tr_torrentStartNow(tor) } else {
  tr_torrentStart(tor) } }`), `let Some(tor) = find_live_torrent(session, id) else { continue; };` (:385, safe), then
  `rpcNotify` :433 unchanged. 0 unsafe.
- session.rs `on_queue_timer` 5161-5174: the :5161 block (today only the `&mut (*this).torrents_` borrow) widens to
  collect ids before the loop (`get_next_queued_torrents(..).iter().map(|&t| (*t).id()).collect::<Vec<_>>()`, 0); per id
  one block `{ let t = (*this).torrents_.get(id); if t.is_null() { continue; } tr_torrentStartNow(t);
  (*this).torrents_.get(id) }` (this is the S7d :5163 block, +1 already booked), then `if tor.is_null() { continue; }`
  before the callback blocks :5166-5174 (unchanged). Separate re-find blocks would cost +1/+2: not taken.
- Behaviour change (record row): a client gets no STARTED notify / queue-start callback for a torrent its own
  completeness callback removed during the start (upstream passes a dangling pointer). UPSTREAM_BUGS row: upstream
  rpcimpl.cc:358/:377 and session.cc:723-729 pass the same freed pointer.
- Regression tests in **bug86_regress.rs** (BUG-86 family, track A; no new file, since tests/mod.rs is held by B86, B89,
  B94), container ASan only (`scripts/asan.sh test tests::bug86_regress`), each fails on base with heap-use-after-free:
  B92a `bug92_rpc_start_completeness_removes_no_started_notify`: rpc callback set; stopped Complete fixture with
  `completeness_ = TR_LEECH` and a removing completeness callback; `torrent-start` by rpc; the rpc callback **reads**
  its pointer (`tr_torrentId(torr(tor))`; rpcNotify session.rs:2969 passes it unread) and counts STARTED; expect
  (STARTED 0, `torrents_.get(id).is_null()`). B92b `bug92_queue_start_completeness_removes_no_callback`: download queue
  on, size 1, slot held by a second torrent C (the G24e source, sec. 5); the same LEECH-forced torrent `tr_torrentStart`
  -> queued in TR_DOWN; C stopped; queue-start callback reads its pointer and counts; `tr_session::on_queue_timer` in a
  session-thread closure; expect (0 hits, gone). Hygiene per sec. 5.

## 3. Public entries and call lines (grep at e0d5c7b0, `unsafe` context checked per line)
Only `pub unsafe fn(tor: *mut ..)` (the tr_torrentStop :4563 form, block-local `tr_isTorrent` over `tr_isTorrent_ptr`
as :5404) is sound: a `&mut` parameter stays protected until return while the call frees (K1, 12, 13) or writes the
torrent through the table. Bodies: Start/StartNow `let (s, id) = unsafe { (*tor).start_when_stable_ = true;
((*tor).session, (*tor).id()) }; tr_torrent::start_by_id(s, id, false|true, None);`. SetDownloadDir `unsafe { if
(*tor).download_dir_.operator_ne__2(path) { tr_torrent::set_download_dir(tor, path, true) } }`. Remove `let (session,
id) = unsafe { (*tor).is_deleting_ = true; ((*tor).session, (*tor).id()) };` then :4623-4627 unchanged.

| entry | production lines | test lines (files) | already in unsafe context | Δt |
|---|---|---|---|---|
| Remove | rpcimpl.rs:469 (+1), announcer.rs:4166 (+1), difftest session_modes.rs:200 (0) | 63 (18): peer_msgs_test 27, announcer_test 12, rw15a 6, rw20b 3, move_test 2, torrents_test, rw27, rw20c, rw15b, rs07b, rs06, rpc_test, rename_test, peer_mgr_wishlist_test, c40, c37, c30, bug86 1 each | c30_tor_regress.rs:61 (unchanged) | +62 |
| Start, StartNow | session.rs:5163 (+1, F6 basis), rpcimpl.rs:419/:431/:439/:442 (+1) | 14 (10): rw27 3, rw10_webseed_golden 2, torrents_test 2, bug72, bug86, c37, rw15a, rw15b, rw18, tb17 1 each | bug72_regress.rs:54 (unchanged); rw18_regress.rs:935 Δ0 | +12 |
| SetDownloadDir | none | 2: bug86_regress.rs:235, torrents_test.rs:149 | - | +2 |

Each changed line: `unsafe { f(x, ..) }` with `torr_mut(x)` -> `x` (`&mut orphan` coerces), one `// SAFETY:` line
above. rpcimpl `start_torrents` (Q5 ruled): `start_now: bool`, the :431 block above, :439/:442 pass `false`/`true`: +1,
4 lines. Safe `TorrentArg` wrapper with unchanged call lines: unsound by type, rejected (R1).

## 4. Budget and sub-stages (form B; net production booked; m = measured)
| sub | content | Δp | m | Δt | test lines changed | waits for |
|---|---|---|---|---|---|---|
| S7a | start_by_id +1; set_location by-id 0 (m -1); head inline 0; F18 +1; 16-C3 0; Start/StartNow and on_verify_done call `start_by_id` (entries still `&mut`, 0) | **+2** | +1 | +3 (G24a, G24k, G24h) | 1 (tb17:149, Δ0) | S5 |
| S7b | on_metainfo_completed +2; set_download_dir +2; SetDownloadDir +2; recheck_completeness removed 0 (m -1); finish_ inline 0; verify_mut removed 0 | **+6** | +5 | +5 (+2 lines, G24c, G24f, G24g) | 2 | S5, S6, S7a |
| S7c | tr_torrentRemove +2; rpcimpl.rs:469 +1; announcer.rs:4166 +1 | **+4** | +4 | +64 (+62, G36, G36b) | 62 (+1 difftest) | rpcimpl: B86, B89, A92 landed, OWNER told |
| S7d | Start/StartNow +4; session.rs:5163 +1 (incl. BUG-92 re-find); rpcimpl start_torrents +1; BUG-92 0 | **+6** | +6 | +15 (+12, G24e, B92a, B92b) | 13 | S7a; rpcimpl as S7c |
| **S7a-d** | | **+18** | **+16** | **+87** | **78** | |
| S7e | E1 (sec. 2.2), **pending OWNER (above +6)** | **+7** | +6 | +5 | 5 | OWNER; rpcimpl as S7c |
| **S7** | | **+25** | **+22** | **+92** | **83** | |
Each of S7a-S7d is at most +6; S7e is +7. F9: between S7a and S7d, `start_by_id` writes the torrent through the table
while the `&mut` parameters of Start/StartNow (:6031, :6044) and, until S7b, `on_metainfo_completed(&mut self)` are
protected; base already does this (`start_in_session_thread`), with no read after the call that could see a stale value;
the same holds for SetFileDLs until S7e. Acceptable because S7a-S7e land in this wave, each its own commit and review,
and the full gates run once on the batch (before S7a, after S7e).

## 5. Goldens (appended to tests/rw18_regress.rs as `rw19b_*`; BUG-92 tests in bug86_regress.rs, sec. 2.3)
r3 sec. 4 rules: one session-thread closure, snapshot returned, asserts on the test thread, no unwrap/assert inside;
each closure is one `unsafe` block (+1 Δt), so the entry call inside changes text only at its sub-stage (Δ0, D-697);
each golden is written and passes on the tree before its sub-stage; mutations by script in the Linux dev container,
reverted, one log per run `ci-logs/A95-S7<x>-mutations.log`; "ASan" = the container ASan run of that filter.
**Hygiene (N8), every golden and B92a/b**: own `static` counters per test (tests in one binary run in parallel); every
session callback set (completeness, rpc, queue-start) is reset to `None` in the same closure (as bug86_regress.rs:185);
settings changed (complete-verify, queue) live in the test's own fixture session; a removed torrent is never handed to
fixture teardown or a later `torr()` (assert via `torrents_.get(id).is_null()` / `tr_torrentFindFromId` only);
everything opened is closed: `tr_ctorFree` after each `tr_torrentNew`, metainfo/CString owned by the closure, no
`Box::leak`/`mem::forget`/`into_raw`, sessions only through the fixture (closed by its drop); dirs inside `sandboxDir()`.
| test | steps (one closure) and expected snapshot | S | mutation | why killed |
|---|---|---|---|---|
| G24a `rw19b_start_on_session_thread_is_inline` | stopped fixture; `date_started_` before (0), `tr_torrentStart(tor)`, after (`!= 0`, set only in start_in_session_thread :4395): (true, true) | 7a | M24a base: :4318 `run_for_torrent` -> `queue_session_thread`; M24b at S7a: same in `start_by_id` | (true, false) |
| G24k `rw19b_start_completeness_callback_removes_torrent` | complete fixture, stopped; `completeness_ = TR_LEECH` (as bug86:230); counting+removing callback; `tr_torrentStart(tor)`; (hits, gone): (1, true) | 7a | M24k: the gone-return :4379-4381 removed | writes :4385-4390 on freed memory: ASan |
| G24h `rw19b_complete_verify_breaks_head` | `tr_sessionSetCompleteVerifyEnabled(true)` (session.rs:7330); running Partial fixture; `tr_torrentSetFileDLs(tor, missing files, false)`; (`verify_state_ != None`, hits): (true, 0) | 7a | M24h: `break 'head None` removed (base: `return None` :6621) | callback runs: (true, 1) |
| G24c `rw19b_set_download_dir_verifies_inline` | Partial fixture; `tr_torrentSetDownloadDir(tor, other dir)`; `verify_state_ != None`: true | 7b | M24c base: :7439 `verify_mut()` removed; M24d at S7b: `tr_torrentVerify(this)` queued | false |
| G24f `rw19b_set_download_dir_date_done_after_recheck` (N5) | setup of bug86_regress.rs:196-240 (complete data moved to a new dir, mtimes now-7200, own helper); `date_added_ = now - 3600` (newer than the files, so `is_new_torrent_a_seed` :4741 holds; distinct from `tr_time()`); `completeness_ = TR_LEECH`; counting (not removing) callback; `tr_torrentSetDownloadDir(tor, new dir)`; (`date_done_ == date_added_`, hits): (true, 1) | 7b | M24f: in `set_download_dir`, `date_done_ = date_added_` moved above the inlined recheck | the head writes `date_done_ = tr_time()` (:6662) last: (false, 1) |
| G24g `rw19b_metainfo_completed_date_done_after_recheck` (N6) | aged-data setup as bug86 `aged_data_and_metainfo` (:299; own helper): complete zero data, mtimes now-7200, metainfo kept; `zeroTorrentMagnetInit`; in the closure `date_added_ = now - 3600`, counting callback, `tr_torrentSetMetainfoFromFile` (call line only; S6 owns 3380-3392); (`date_done_ == date_added_`, hits): (true, 1). Reachable: bug86_regress.rs:328-363 takes this seed branch today | 7b | M24g: in `on_metainfo_completed`, the store moved above the inlined recheck | (false, 1) |
| G36 `rw19b_remove_on_session_thread_is_inline` | `tr_torrentRemove` in the closure; gone: true | 7c | M36: `run_for_torrent_with` -> `queue_session_thread` | false |
| G36b `rw19b_remove_marks_deleting_before_inline_free` | `save_resume_file()`, resume path, `tr_torrentRemove(tor, false, ..)`; resume file exists: false | 7c | M36b: `is_deleting_` store below `run_for_torrent_with` | true (late store: ASan) |
| G24e `rw19b_start_now_bypasses_full_queue_inline` (N7) | download queue on, size 1; A = `zeroTorrentInit(Partial)`, started; B = a second metainfo with another info hash and no local data (TR_LEECH): `tr_ctorNew` + `set_metainfo_from_file(LIBTRANSMISSION_TEST_ASSETS_DIR/"ubuntu-20.04.4-desktop-amd64.iso.torrent")` + `tr_ctorSetPaused(TR_FORCE, true)` + `tr_torrentNew` + `tr_ctorFree`; `tr_torrentStart(B)` -> (queued, `date_started_` 0), `tr_torrentStartNow(B)` -> `date_started_ != 0`: (true, true) | 7d | M24e: StartNow passes `bypass_queue = false` | (true, false) |
| B92a, B92b (sec. 2.3) | as sec. 2.3 | 7d | base itself (no fix) | ASan heap-use-after-free |
| existing `bug01_swarm_alive_during_doomed_emit` torrent.rs:8246 | frees_in_emit 0, swarm freed once | 7a | MF18: remove_swarm block :4188-4195 above the doomed_ emit :4185 | frees_in_emit 1 |
| existing bug86_regress (:235 SetDownloadDir, :182 SetFileDLs) | one hit, torrent gone, nothing read after | 7b/7e | MB86: gone-return removed from the inlined recheck | ASan |
| A88 G4, G5, G5b, G6 | unchanged expectations | 7a | M5 at S7a: the set_location closure body queued | as A88 |
No Miri: every S7 fn needs a session, its table and a fixture torrent (C7, as S5). 16-C3 changes no order (filters
`peer_msgs peer_mgr handshake`, GPe). Filters per sub-stage: r3 sec. 5 base set plus `rw19b bug86 bug01 tb17 rw10 rw20
rw27 c30 c37 c40 move rename announcer rpc rs06 rs07b torrents magnet peer_msgs` and difftest.

## 6. Files and lines (the single source for the published lists; N9)
At **e0d5c7b0**:
```
A95-S7a: torrent.rs(4161-4219,4227-4321,4683-4686,4815,5075,5232-5324,5383-5395,6036-6051,6432-6437,6593-6721,8273-8276) peer_msgs.rs(1106-1140,5064-5083) peer_mgr.rs(4102,4296-4298) tests/tb17_regress.rs(149) tests/rw18_regress.rs(append)
A95-S7b: torrent.rs(2921-2934,4777-4827,5065,5135-5169,5294-5297,5454-5470,6071-6078,7419-7465) tests/bug86_regress.rs(235) tests/torrents_test.rs(149) tests/rw18_regress.rs(append)
A95-S7c: torrent.rs(4607-4629) rpcimpl.rs(469) announcer.rs(4166) tools/difftest/src/bin/difftest_peer/session_modes.rs(197-200) tests/: the 62 Remove lines of sec. 3 (c30:61 not touched) tests/rw18_regress.rs(append)
A95-S7d: torrent.rs(6029-6053) session.rs(5160-5176) rpcimpl.rs(419-442) tests/: the 13 Start lines of sec. 3 (rw18:935 incl.; bug72:54 not touched) tests/bug86_regress.rs(append) tests/rw18_regress.rs(append)
A95-S7e: torrent.rs(905-924,2475-2502,2908-2920,6724-6735) rpcimpl.rs(951-954,1090-1093,1112,1118,1128,1145) tests/bug86_regress.rs(182) tests/torrents_test.rs(255) tests/c37_regress.rs(190,194,258)
A95-S7 NOT: inout.rs; session.rs except 5160-5176; tests/mod.rs; torrent.rs(2901-2907 do_idle_work, rest) resume.rs torrent_ctor.rs torrent_magnet.rs peer_io.rs rpc_server.rs timer_ev.rs web.rs webseed.rs transmission.rs crates/daemon/*
```
At **A95-RW after S5** (da22f887 / A95-RW tip 457127d7; S5 shifts torrent.rs only: 0 up to 4884, +18 from ~5101;
BUG-88 touched inout.rs, bug88_regress.rs, tests/mod.rs; rw18_regress.rs grew by G30 at 1930-2016, so :935 holds):
```
A95-S7a: torrent.rs(4161-4219,4227-4321,4683-4686,4815,5080,5250-5342,5401-5413,6054-6069,6450-6455,6611-6739,8291-8294) other files as at e0d5c7b0
A95-S7b: torrent.rs(2921-2934,4777-4827,5070,5153-5187,5312-5315,5472-5488,6089-6096,7437-7483) other files as at e0d5c7b0
A95-S7c: torrent.rs(4607-4629) other files as at e0d5c7b0
A95-S7d: torrent.rs(6047-6071) other files as at e0d5c7b0
A95-S7e: torrent.rs(905-924,2475-2502,2908-2920,6742-6753) other files as at e0d5c7b0
```
S6 (3380-3392, 5125-5172 base) moves them again: the coder re-locates by content. The COORD republishes inflight-A from
this section (it replaces inflight-A's narrower S7e line and its `inout.rs(540-560)`). rpcimpl.rs holders (F8): B86
(whole file until it lands), B89 (base 51, 1290-1294, 1343-1347, 1439-1467), A92 (:1239-1271); track C none. S7 hunks
(419-442, 469; S7e 951-1145) overlap none; they start after B86, B89 and A92 land and the OWNER is told (inflight-A:6).
session.rs 5160-5176 is clear of B94 (~4525-4590) and B95 (2955-2975, 3715-3725, 4864-4990, 7695-7715, 8290-8360;
rpcNotify 2959-2976 is not touched). inout.rs: S7 edits none; `stop_mut` keeps inout.rs:578 until S8 (BUG-88 holds
540-600). DEV rows: torrent.557 (start, set_location, recheck, set_download_dir, on_metainfo_completed, publics,
files-wanted fold), torrent.590 (inlined recheck, finish, do_idle_work rest), torrent.591 (freeTorrent), a
peer_msgs/peer_mgr row for 16-C3, rpcimpl/session rows for BUG-92; D-697 list of every changed test line per sub-stage.

## 7. Rulings applied (D-19050) and what is still open
- Q1 S7e in this wave: form E1 +7 (m +6) is **pending OWNER ruling (above +6)**; alternatives sec. 2.2.
- Q2 form B. Q3 S7a-S7e each own commit and review, gated as one batch (sec. 4). Q4 K9 = BUG-91, wave 3, out of S7.
- Q5 `start_torrents` bool, +1. Q6 BUG-92 fixed in S7d (sec. 2.3), 0 extra unsafe, B92a/B92b.
- Open: only the S7e count. S7a-S7d may start (S7a after S5; S7c/S7d/S7e rpcimpl lines after B86, B89, A92 land).

## 8. S5 line moves (`git diff e0d5c7b0 da22f887 -- torrent.rs`)
Hunks: +2 at 4884, -1 at 4903, +1 at 5056, +3 at 5058, +1 at 5092, +5 at 5095, +7 at 5097 (net +18 from ~5101); 5221
replaced in place. Unchanged below 4884 (all of S7c, S7e's 905-2920, S7a 4161-4321, 4683-4686, 4815, S7b 2921-2934,
4777-4827). Moved by S5 itself: addTorrent :4888 -> `init`'s raw block da22f887:5114; :5065 -> 5070
`(*this).on_metainfo_completed()`; :5075 -> 5080 `(*this).start(..)` (statement-scoped reborrows in `unsafe fn
init_start_decision_(this, ..)`; S7a/S7b replace them as sec. 2.1). Every base line from ~5101 on is +18 (sec. 6).

## 9. r2 changes (review 95-RD7, F1-F10; disputed: none)
F1 K1 evidence = guard :4376-4381, G24k. F2 K10 (now BUG-92, sec. 2.3). F3 `pub(crate)` set_location. F4 unlocked
session-thread read stated. F5 B+F5 costed (r3: not taken, D-19050). F6 booking basis. F7 G24k, G24f, G24h, G24a
before/after, G24e. F8 rpcimpl holders, inout.rs out. F9 batch condition. F10 S7e frames; difftest :440 in (e).

## 10. r3 changes (review 95-RD7b, N1-N10; each checked at e0d5c7b0; disputed: none)
| N | change |
|---|---|
| N1 | S7e recounted: E1 +7 (m +6) incl. the `init_files_wanted` block; full alternatives table (E1-E5, r1 by-id unsound); marked pending OWNER (sec. 0, 2.2, 4, 7) |
| N2 | reason for raw queued fn corrected: callers registered, but hold protected `&mut` across a table write (sec. 2.2); note: the load_dnd lines are resume.rs:236/237 (review: 225/236), torrent_ctor.rs:699/701 |
| N3 | F5 column, F5 body, F5 sub-stage figures, F5 mutation site and option table removed; D-19050 rulings stated (sec. 0, 7); D-19045 refinement in the header; F9 reads S7a-S7e |
| N4 | BUG-92 concrete form (rpcimpl re-find, `on_queue_timer` ids + re-find in the booked block), 0 extra, record and UPSTREAM_BUGS rows (upstream rpcimpl.cc:358/:377, session.cc:723-729 checked), B92a/B92b in bug86_regress.rs, container ASan (sec. 2.3); B92b's queued state uses a slot held by C, then C stopped |
| N5 | G24f setup: bug86:196-240 data move, mtimes now-7200, `date_added_ = now - 3600` (checked :4741: `date_added_ = 1` fails the seed test) |
| N6 | G24g added with M24g; reachability shown by bug86_regress.rs:328-363 (same magnet seed branch today) |
| N7 | G24e B from a second asset metainfo (`ubuntu-20.04.4-desktop-amd64.iso.torrent`, no local data, paused) |
| N8 | hygiene paragraph for every golden and the BUG-92 tests (sec. 5) |
| N9 | sec. 6 is the single source: exact per sub-stage at e0d5c7b0 and at A95-RW after S5; S7d session.rs(5160-5176), rpcimpl.rs(419-442); S7e rpcimpl lines exact, c37:181 out; NOT line "session.rs except 5160-5176" |
| N10 | `do_idle_work` home: rest row in S7e (DEV torrent.590), closed in S8 next to `stop_mut` (sec. 2.2) |
Also: Δt S7a-S7d +87 (G24g, B92a, B92b); S7b 5065 and S7a 5075 split (was one range 5058-5075/5058-5067).
