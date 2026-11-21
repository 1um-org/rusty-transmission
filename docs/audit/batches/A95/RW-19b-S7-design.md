# RW-19b S7 design addendum r2 (A95, designer 95-D7 r1, 95-D7b r2 opus; no code)

Base: e0d5c7b0. Rust lines are of that base, `crates/libtransmission/src/` unless named; r3 lines (f3c2ce21) re-located
by content. Inputs: `../A92/RW-19b-design.md` r3 (sec. 1 C6/C7/C10, sec. 2 rows 16/24/36/F18, sec. 3.5, sec. 4 G36,
sec. 5 row 7, sec. 7 R1), review r2 N12, `../A88/RW-19-design.md` G4-G6, `../A92/RW-19b-S4-note.md`, review
`RW-19b-S7-design-review.md` (95-RD7, F1-F10; sec. 9). Rulings D-19045 (R1: sound form with the lowest count that
keeps the order of effects; by-id for S7 unless a behaviour change is shown; a net raise above +6 goes to the OWNER
costed before code). Assumed landed: S5 (raw `init`; landed on A95-RW as da22f887, sec. 8) and S6 (items 15/15b, being
coded). Counting: D-685 (moved unsafe is not removed; "m" = measured where it differs). `count-unsafe.sh` counts per
file under `crates/*/src`, so a `#[cfg(test)]` module inside a production file counts as production and
`tools/difftest` is not counted. Booking basis (F6): every unsafe op gets its own `// SAFETY:` block, also inside an
`unsafe fn` (lib.rs:26 `#![allow(unsafe_op_in_unsafe_fn)]` makes the 0 form legal today, but PLAN-units-rustify-dc.md:14
enables the lint), so a raw fn is booked "fn + block" and the 0 form is not the "lowest count".

## 0. Verdict
- By-id changes no behaviour where it is used (`start`, `set_location_in_session_thread`): its new `tor.is_null()`
  return cannot fire on any traced path, and inline runs stay inline (direct table lookup, never `run_for_torrent`).
  `start_by_id` looks up under the lock the fn takes today; the set_location lookup is an unlocked session-thread read
  of `torrents_`, the same shape as base's `run_for_torrent_with` lookup :4338 (F4): no new class.
- By-id **does** change behaviour for `set_download_dir` and `on_metainfo_completed`: their public entries
  (`tr_torrentSetDownloadDir` :5456, `tr_torrentSetMetainfoFromFile` :3379) run on any thread and take no session lock,
  so an entry lookup adds an off-thread unlocked read of `torrents_` on every call (today only the seed branch reads it,
  K9) or a new lock. Those two take the raw form (+1 each over by-id); F5 gives `set_download_dir` a cheaper split form.
- **B** = +18 booked (+16 m), sub-stages +2, +6, +4, +6. **B+F5** = +16 (+14 m), sub-stages +2, +4, +4, +6 (sec. 4).
  r3 raw: +27..+28. Tests (B and F5 alike): +84 test blocks (76 call lines + 8 golden closures), 78 existing call
  lines changed (plus 76 inserted `// SAFETY:` lines), 8 new goldens. S7e (Q1) apart: +6..+11, Δt +5..+6.
- New facts at e0d5c7b0 (sec. 1): `start` **may free** (K1), so R1 (b) is open to no S7 row; rpcimpl passes
  Start/StartNow as `fn(&mut)` pointers; after a freeing Start, rpcimpl and `on_queue_timer` pass the freed pointer
  to client callbacks (Q6); `tr_torrentSetFileDLs` is a fifth public `&mut` entry that frees (S7e, Q1).

## 1. Corrections to r3 (checked at e0d5c7b0)
| # | finding | evidence | effect |
|---|---|---|---|
| K1 | `start`, `tr_torrentStart`, `tr_torrentStartNow` **may free** (r3: "no") | `start` :4318 -> `run_for_torrent` inline on the session thread -> `start_in_session_thread` :4355 -> `recheck_completeness_queued` :4378 -> `onTorrentCompletenessChanged` :6695 -> client tr_torrentRemove. The code already guards it: BUG-86 `registration`/`registered_torrent_gone` :4376-4381. No test pins it yet (bug86_regress.rs:73 is the `started_seed` helper, a start that does not free): golden G24k (sec. 5) | R1 (b) is offered for no S7 row; Start/StartNow must be raw |
| K2 | rpcimpl uses Start/StartNow as `fn(&mut tr_torrent)` pointers | rpcimpl.rs:419 (`start_fn: fn(&mut tr_torrent)`), :431, :439, :442 | 4 rpcimpl lines, +1 (sec. 3) |
| K3 | `tr_torrentSetFileDLs(tor: &mut)` :6727 frees under its protector; making only `set_files_wanted__2_queued` raw moves the protector one frame up (`set_files_wanted_queued(&mut self)` :2918, rpcimpl `set_file_dls(tor: &mut)` :951, called through `gated` :1090-1093 with `f(torrent_mut(tor))`); more frames in F10 | bug86_regress.rs:164-189 pins the free | row 24 leaves S7 for **S7e** (sec. 2.2, Q1) |
| K4 | `set_location_in_session_thread` does not free (r3: "yes via set_download_dir") | :5296 passes `is_new_torrent` false, so only :7458-7463 runs (`set_local_error_if_files_disappeared` :3444: no re-entry); a queued verify removed calls `on_verify_done(true)` (verify.rs:667), an aborted verify runs no recheck (:6356) | still re-enters (stop :5285, verify :5311): by-id form, no free |
| K5 | `start` caller :5075 (`init_start_decision_`) missing in r3 | grep `.start(` | one more call line (in the S5 block, 0) |
| K6 | `recheck_completeness_head_` :6597 has no unsafe block (r3 counted it among "merge") | file | its raw form is +2, not +1 |
| K7 | 16-C3 chain: `create_bit_torrent_peer(tor: &mut)` peer_mgr.rs:4102 -> `create_for_swarm(&mut)` peer_msgs.rs:5073 -> `create_with_sink(&mut)` :5077 -> `tr_peerMsgsImpl::new(&mut)` :1108 stores `tor_` :1132 from that `&mut`. A table-derived `tor_` alone would make the chain's reads in `create_with_sink` (:5086-5112, `tor_ref` :2302) foreign reads under protected `&mut` parameters (UB) | file | chain takes `&tr_torrent` (row 15) |
| K8 | `announcer.rs:4166` is in a `#[cfg(test)]` module (:4125) of a production file; `tools/difftest` is not counted | count-unsafe.sh | announcer +1 production; difftest 0 |
| K9 | `registration()` :2873 reads `torrents_` with no lock when `set_download_dir`/`on_metainfo_completed` run off-thread (seed branch) | :2876, :2884 | pre-existing (BUG-86 deviation), not changed by S7; Q4 |
| K10 | after a freeing Start the freed pointer is still used (F2) | rpcimpl.rs:431-433 `rpcNotify(session, TR_RPC_TORRENT_STARTED, tor)`; session.rs:5163-5174 `cb(this, tor, user_data)` in `on_queue_timer`, and the candidate loop :5161 goes on over pointers an earlier callback may have freed | BUG-86 class, upstream reads the same; S7d does not change it; Q6 |

## 2. Forms per fn (lines e0d5c7b0; "rec" = recommended, booked)
Shared rule (C10, A85 `do_idle_work_queued`, S4 note): no `&mut`/`&` of the torrent is live across a call that can
reach it through the table (`run_for_torrent*`, `verify_by_id`, `set_location_by_id`, `recheck_completeness_queued`,
`stop_by_id`); every `&mut *tor` ends with its statement. Upstream calls `tr_torrentVerify(this)` and
`tr_torrentStop(this)` here; both are `pub unsafe fn(*mut)` since RW-19 S4/S6, so a raw-holding body calls them
directly (same steps as `verify_mut`/`stop_mut`: `tr_isTorrent`, then by id; `stop_mut` also takes the lock and writes
`start_when_stable_`, `set_dirty`, as tr_torrentStop :4563-4587 does).

| # | fn (line) | rec form | by-id behaviour | raw alt | B | F5 | raw |
|---|---|---|---|---|---|---|---|
| 1 | `start(&mut self)` :4230 | by-id `start_by_id` (`pub(crate)`) | none (a) | `unsafe fn start(this)` | +1 | +1 | +2 |
| 2 | `stop_mut(&mut self)` :4596 | unchanged; caller :5285 calls `tr_torrentStop(tor)`; stays for inout.rs:578 (S8, not edited by S7) | - | `unsafe fn` | 0 | 0 | +1 |
| 3 | `verify_mut(&mut self)` :6074 | removed after S7b; callers call `tr_torrentVerify(tor)` | - | `unsafe fn` + block | 0 | 0 | +2 |
| 4 | `set_location_in_session_thread(&mut self)` :5235 | by-id, **`pub(crate)`** (F3) | none (b) | `unsafe fn(this)` | 0 (m -1) | 0 (m -1) | +1 |
| 5 | `recheck_completeness_head_(&mut self)` :6597 | inlined into `recheck_completeness_queued` :6687 | n/a (private helper) | `unsafe fn` + block | 0 | 0 | +2 |
| 6 | `set_download_dir(&mut self)` :7421 | B: raw `unsafe fn(this, path, is_new)`; F5: safe, `is_new_torrent` branch moved to row 12 | **changes** (c) | (by-id +1) | +2 | 0 | +2 |
| 7 | `on_metainfo_completed(&mut self)` :4781 | raw `unsafe fn(this) -> bool` | **changes** (c) | (by-id +1) | +2 | +2 | +2 |
| 8 | `recheck_completeness(&mut self)` :2924 | inlined at its callers (6 or 12, and 7), removed | n/a | `unsafe fn` | 0 (m -1) | 0 (m -1) | +1 |
| 9 | `set_metainfo_finish_(&mut self)` :5137 (forced by 7) | inlined into `set_metainfo_raw`'s block :5168 | n/a | `unsafe fn` + block | 0 | 0 | +2 |
| 10 | `set_files_wanted__2_queued` :2478 | S7e (K3, sec. 2.2) | - | - | - | - | - |
| 11 | tr_torrentStart :6031, StartNow :6044 | `pub unsafe fn(tor: *mut)` | no by-id form | - | +2 each | +2 each | +2 each |
| 12 | tr_torrentSetDownloadDir :5456 | `pub unsafe fn(tor: *mut, path)` | no by-id form | - | +2 | +2 | +2 |
| 13 | tr_torrentRemove :4610 (36) | `pub unsafe fn(tor: *mut, ..)` | no by-id form | - | +2 | +2 | +2 |
| 14 | `freeTorrent(Box)` :4163 (F18) | `pub unsafe fn freeTorrent(tor: *mut)` | rejected (d) | - | +1 | +1 | +1 |
| 15 | 16-C3 (K7) | `&tr_torrent` chain, `tor_` from the table | none (e) | raw chain (i) | 0 | 0 | +6 |

(a) start: callers :6038, :6051 (user pointer, `tr_isTorrent` passed), :4815, :5075 (init after addTorrent, or a
registered magnet torrent), :6435 (looked up by id at :6379). A torrent is in the table from addTorrent (:4888; at S5
in `init`'s raw block, da22f887:5114, under the init lock) to `torrents_.remove` :4203 (under `unique_lock` :4170,
after the doomed_ emit :4185), so the lookup is never null; it runs after `unique_lock(session)`, the mutex
`session_lock` :475 takes today (both lock `session_mutex_`, session.rs:2020-2024): no race, no new lock.
`is_deleting_` is not tested, as today.
(b) set_location: the only caller is the `run_for_torrent_with` closure :5387, which resolved the same id on the same
thread with no code between; tb17_regress.rs:149 passes a live fixture torrent on the session thread (in the crate, so
`pub(crate)` holds; a safe `pub fn` dereferencing a caller's `*mut tr_session` would be unsound as public API, C10).
(c) Off-thread public entries without a lock (sec. 0). By-id would read `torrents_` unlocked off the session thread
(race with addTorrent on a `tr_torrentNew` thread and :4203 on the session thread) or must take the session lock where
upstream takes none. Raw keeps today's synchronization. Option C (sec. 4) costs the lock variant.
(d) A safe `free_by_id` lets safe code free a torrent other code still holds (C10). Not offered.
(e) Production :4298 passes the swarm's torrent (registered); peer_msgs_test.rs:65, :291 create inside
`run_for_torrent` (registered); difftest session_modes.rs:440 gets its torrent from `tr_torrentNew` (:175,
registered) (F10); so the table lookup is the same object with root provenance.

### 2.1 Bodies (coder detail; lines e0d5c7b0, re-locate per sec. 8)
- **start_by_id** `pub(crate) fn start_by_id(session: *mut tr_session, id: tr_torrent_id_t, bypass_queue: bool,
  has_any_local_data: Option<bool>)`, one block (`// SAFETY:` session live (C10); the table pointer is the root (S5);
  each reborrow ends with its statement; none is live at `run_for_torrent`): `let lock = tr_session::unique_lock(
  session); let tor = (*session).torrents_.get(id); if tor.is_null() { return; }`, then the :4239-4314 statements on
  `(*tor)` (`torrentShouldQueue(&*tor)`, `set_local_error_if_files_disappeared(&mut *tor, ..)`,
  `tr_torrentIsSeedRatioDone(&*tor)`, the log on `&*tor`), then the :4318 `run_for_torrent` line unchanged,
  `drop(lock)` at the end. Callers: Start/StartNow (sec. 3), :4815 and :5075 (da22f887:5080, now `(*this).start(..)`)
  `tr_torrent::start_by_id((*this).session, (*this).id(), ..)`, :6435 the same with `(*tor)`. `start` is removed.
- **set_location_in_session_thread** `pub(crate) fn set_location_in_session_thread(session, id, path,
  move_from_old_path, setme_state)`: the :5263 block widened to the body; lookup null -> `return` before any store.
  :5237 `(*session).am_in_session_thread()`; :5258 `tr_session::close_torrent_files(session, &*tor)`; :5261, :5263,
  :5268, :5281-5282 on `(*tor)`/`&*tor`; :5285 `tr_torrentStop(tor)`; :5296 `(*tor).set_download_dir(path, false)`
  (statement-scoped; K4: no re-entry) at S7a, and under B at S7b `tr_torrent::set_download_dir(tor, path, false)` (under
  F5 it stays the S7a form); :5302-5304 on `(*tor)`; :5311 `tr_torrentVerify(tor)`. Closure :5387-5390 -> `move |_|
  tr_torrent::set_location_in_session_thread(session_p.get(), id, &loc, move_from_old_path, state_p)` with a
  `SessionPtr` capture; the :5389 block goes.
- **recheck head inline**: in `recheck_completeness_queued`, the :6689 block holds `'head: { .. }` with the
  :6602-6679 statements on `(*this)`; :6620-6622 -> `tr_torrentVerify(this); break 'head None;`; :6649
  `close_torrent_files((*this).session, &*this)`; :6658 `tr_announcerTorrentCompleted(&*this)` (announcer.rs:2867);
  :6668 `set_location_by_id((*this).session, (*this).id(), (*this).download_dir().sv(), true, None)` (`download_dir()`
  :967 returns an interned string by value, not torrent bytes); `lock` returned as today.
- **set_download_dir, B (S7b)** `pub(crate) unsafe fn set_download_dir(this: *mut tr_torrent, path: &[u8],
  is_new_torrent: bool)`, one body block; :7439 `tr_torrentVerify(this)`; :7448-7451 the recheck inline: `let reg =
  (*this).registration(); tr_torrent::recheck_completeness_queued(this); if registered_torrent_gone(reg) { return; }
  emit_pending_signals(this);` (= today's `recheck_completeness` body, same order), then :7453 `date_done_`.
- **set_download_dir, F5 (S7b)**: `set_download_dir(&mut self, path, is_new_torrent)` keeps :7425-7432 and the else-if
  :7458-7463 (signature and `if is_new_torrent {}` kept, body of that branch empty with a `// [deviation: torrent.557]`
  line pointing at the entry); tr_torrentSetDownloadDir's block runs `(*tor).set_download_dir(path, true);` (statement-
  scoped) then the :7433-7455 branch on `tor` (verify or `set_has_all`, the inlined recheck with its gone-return,
  `date_done_ = date_added_`). Same calls, same order. Cost: upstream's member body is split across two fns (1:1
  deviation row, DEV torrent.557).
- **on_metainfo_completed (S7b)** `pub(crate) unsafe fn on_metainfo_completed(this: *mut tr_torrent) -> bool`, one
  block; :4795 `tr_torrentVerify(this)`; :4803 recheck inline as above (gone -> `return true`); :4815 `start_by_id`;
  :4820 `(*this).stop_soon()`. Callers :5065 (da22f887:5070, `(*this).on_metainfo_completed()` in the S5 block) and
  set_metainfo_raw (below).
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

### 2.2 S7e: files-wanted path (Q1; F10 frames; rpcimpl lines need B86/B89/A92 landed, sec. 6)
Frames that hold a `&mut` across a free (non-bootstrapping `set_files_wanted__2_queued` -> recheck -> callback ->
remove), with form and booked delta:
| frame (line) | form | Δp |
|---|---|---|
| tr_torrentSetFileDLs :6727 | `pub unsafe fn(tor: *mut, ..)`, block calls row below with `false` | +2 |
| `set_files_wanted__2_queued(&mut self, .., is_bootstrapping)` :2478 | `pub(crate) unsafe fn(this: *mut, ..)`: lock `tr_torrent::unique_lock(this)` first (as :2480), blocks :2484 and :2497 merge into one body block. Raw, not by-id: its bootstrapping caller `init_files_wanted` :910 is not traced as registered, and by-id would turn an unregistered call into a silent return | +1 (m 0) |
| `set_files_wanted_queued(&mut self)` :2918 (Rust-only wrapper) | removed; callers (SetFileDLs, rpcimpl) call the row above with `false` | 0 |
| `set_files_wanted__2(&mut self, .., is_bootstrapping)` :2910 and `set_files_wanted(&mut self)` :920 (`pub`, no production caller) | variant (i) both `pub(crate) unsafe fn(this, ..)` with a body block: +4; variant (ii, rec) `init_files_wanted` :910 calls the queued fn with `true` + `emit_pending_signals` (as :2913-2916), `set_files_wanted__2` is folded into `set_files_wanted` (raw, +2; 1:1 deviation: upstream's private overload goes) | +2 (ii) / +4 (i) |
| rpcimpl `set_file_dls(tor: &mut)` :951, `gated` :1090-1093 (`f(torrent_mut(tor))`) | `set_file_dls(tor: *mut ..)` with one block (+1); `gated` passes `tor` raw and the other three closures (:1128, :1145, ..) reborrow statement-scoped (0), or a second gated path for file_dls only (+1) | +1..+2 |
| `do_idle_work(&mut self)` :2901 (test-only, c37_regress.rs:181; ratio/idle callbacks may remove) | rec: recorded rest (test wrapper, no production caller); if ruled: `unsafe fn(this)` (+1, block exists) and c37:181 changes | 0 / +1 |
S7e total **+6** (ii, one gated path, rest) .. **+11** (i, +2, raw do_idle_work); m one less. Δt +5 (bug86:182,
torrents_test:255, c37:190/194/258), +6 with c37:181; plus golden G24h's call line (Δ0, sec. 5).

## 3. Public entries and call lines (grep at e0d5c7b0, `unsafe` context checked per line)
Only `pub unsafe fn(tor: *mut ..)` (the tr_torrentStop :4563 form, block-local `tr_isTorrent` over `tr_isTorrent_ptr`
as :5404) is sound: a `&mut` parameter stays protected until return while the call frees (K1, 12, 13) or writes the
torrent through the table. Bodies: Start/StartNow `let (s, id) = unsafe { (*tor).start_when_stable_ = true;
((*tor).session, (*tor).id()) }; tr_torrent::start_by_id(s, id, false|true, None);`. SetDownloadDir (B) `unsafe { if
(*tor).download_dir_.operator_ne__2(path) { tr_torrent::set_download_dir(tor, path, true) } }` (F5: sec. 2.1). Remove
`let (session, id) = unsafe { (*tor).is_deleting_ = true; ((*tor).session, (*tor).id()) };` then :4623-4627 unchanged.

| entry | production lines | test lines (files) | already in unsafe context | Δt |
|---|---|---|---|---|
| Remove | rpcimpl.rs:469 (+1), announcer.rs:4166 (+1), difftest session_modes.rs:200 (0) | 63 (18): peer_msgs_test 27, announcer_test 12, rw15a 6, rw20b 3, move_test 2, torrents_test, rw27, rw20c, rw15b, rs07b, rs06, rpc_test, rename_test, peer_mgr_wishlist_test, c40, c37, c30, bug86 1 each | c30_tor_regress.rs:61 (unchanged) | +62 |
| Start, StartNow | session.rs:5163 (+1, F6 basis), rpcimpl.rs:419/:431/:439/:442 (+1) | 14 (10): rw27 3, rw10_webseed_golden 2, torrents_test 2, bug72, bug86, c37, rw15a, rw15b, rw18, tb17 1 each | bug72_regress.rs:54 (unchanged); rw18_regress.rs:935 changes with Δ0 | +12 |
| SetDownloadDir | none | 2: bug86_regress.rs:235, torrents_test.rs:149 | - | +2 |

Each changed line: `unsafe { f(x, ..) }` with `torr_mut(x)` -> `x` (`&mut orphan` coerces), one `// SAFETY:` line
above. rpcimpl `start_torrents`: (ii, rec) `start_now: bool`, `unsafe { if start_now { tr_torrentStartNow(tor) } else
{ tr_torrentStart(tor) } }` at :431, :439/:442 pass `false`/`true`: +1, 4 lines; (i) `start_fn: unsafe fn(*mut
tr_torrent)` plus a block: +2, 2 lines. **Safe wrapper with unchanged call lines** (`TorrentArg`, -4, Δt 0):
unsound by type, rejected (R1): Remove frees the referent of a `&mut` the safe caller may use again; Start/StartNow/
SetDownloadDir write the torrent through the table and may free it (K1).

## 4. Budget and sub-stages (net production booked; m = measured)
| sub | content | Δp B | m B | Δp F5 | m F5 | Δt | test lines changed | waits for |
|---|---|---|---|---|---|---|---|---|
| S7a | start_by_id +1; set_location by-id 0 (m -1); head inline 0; F18 +1; 16-C3 0; Start/StartNow and on_verify_done call `start_by_id` (entries still `&mut`, 0) | **+2** | +1 | **+2** | +1 | +3 (G24a, G24k, G24h) | 1 (tb17:149, Δ0) | S5 |
| S7b | on_metainfo_completed +2; set_download_dir +2 (F5: 0); SetDownloadDir +2; recheck_completeness removed 0 (m -1); finish_ inline 0; verify_mut removed 0 | **+6** | +5 | **+4** | +3 | +4 (+2 lines, G24c, G24f) | 2 | S5, S6, S7a |
| S7c | tr_torrentRemove +2; rpcimpl.rs:469 +1; announcer.rs:4166 +1 | **+4** | +4 | **+4** | +4 | +64 (+62, G36, G36b) | 62 (+1 difftest) | rpcimpl: B86, B89, A92 landed, OWNER told |
| S7d | Start/StartNow +4; session.rs:5163 +1; rpcimpl start_torrents +1 | **+6** | +6 | **+6** | +6 | +13 (+12, G24e) | 13 | S7a; rpcimpl as S7c |
| **S7** | | **+18** | **+16** | **+16** | **+14** | **+84** | **78** | |
| S7e | sec. 2.2 | +6..+11 | +5..+10 | same | | +5..+6 | 5..6 | Q1; rpcimpl as S7c |

Every sub-stage is at most +6; S7 as a whole is > +6: **OWNER before code**. F9: between S7a and S7d, `start_by_id`
writes the torrent through the table while the `&mut` parameters of Start/StartNow (:6031, :6044) and, until S7b,
`on_metainfo_completed(&mut self)` are protected; base already does this (`start_in_session_thread`), with no read
after the call that could see a stale value. Acceptable only if S7a-S7d land and gate as one batch.
| option | Δp | Δt | note |
|---|---|---|---|
| A r3 raw receivers | +27..+28 | +84 | internals +14 + publics 8 + F18 1 + C3 0..+1 + callers 4 |
| **B** | **+18** (m +16) | +84 | by-id where it changes nothing, raw for the two lock-free off-thread fns, inlines for private helpers; 1:1 bodies |
| **B+F5** | **+16** (m +14) | +84 | B with set_download_dir's `is_new_torrent` branch in tr_torrentSetDownloadDir; same calls and order; one 1:1 deviation row (split member body) |
| C B with by-id + session lock for 6/7 | +16 | +84 | a lock upstream does not take, on any-thread public entries (Q2) |
| D safe `TorrentArg` wrapper | +14 | 0 | unsound by type; rejected |
| E R1 (b) for non-freeing rows | - | - | no S7 row is non-freeing after K1 |
| F S7a only now | +2 | +3 | leaves the freeing frames of the publics, set_download_dir and on_metainfo_completed, and leaves F9's longer UB span open |
| C3 fallback (i) | +6 more | 0 | only if the 16-C3 precondition fails |

## 5. Goldens (appended to tests/rw18_regress.rs as `rw19b_*`; r3 sec. 4 rules: one session-thread closure, snapshot
returned, asserts on the test thread, no unwrap/assert inside; each closure is one `unsafe` block (+1 Δt; raw field
reads/writes), so the entry call inside changes text only at its sub-stage (Δ0, listed in D-697); each golden is
written and passes on the tree before its sub-stage; mutations by script in the Linux dev container, reverted, one log
per run `ci-logs/A95-S7<x>-mutations.log`; "ASan" = the container ASan run of that filter)
| test | steps (one closure) and expected snapshot | S | mutation | why killed |
|---|---|---|---|---|
| G24a `rw19b_start_on_session_thread_is_inline` | stopped fixture torrent; snapshot `date_started_` before (0), `tr_torrentStart(tor)`, after (`!= 0`, set only in start_in_session_thread :4395): (true, true) | 7a | M24a base: :4318 `run_for_torrent` -> `queue_session_thread`; M24b at S7a: same in `start_by_id` | the start runs after the closure: (true, false) |
| G24k `rw19b_start_completeness_callback_removes_torrent` (F1) | complete fixture, stopped; `completeness_ = TR_LEECH` (as bug86_regress.rs:230); completeness callback counts and removes (bug86 `on_completeness` form); `tr_torrentStart(tor)`; snapshot (hits, `torrents_.get(id).is_null()`): (1, true) | 7a | M24k: the `registered_torrent_gone` return :4379-4381 removed | `set_is_queued`/`is_running_` writes :4385-4390 hit the freed torrent: ASan heap-use-after-free |
| G24h `rw19b_complete_verify_breaks_head` (F7 b) | `tr_sessionSetCompleteVerifyEnabled(true)` (session.rs:7330); running Partial fixture; `tr_torrentSetFileDLs(tor, missing files, false)` makes it partial-seed; snapshot (`verify_state_ != None`, completeness callback hits): (true, 0) | 7a | M24h: `break 'head None` removed (base: `return None` :6621) | the head goes on and the callback runs: (true, 1) |
| G24c `rw19b_set_download_dir_verifies_inline` | Partial fixture; `tr_torrentSetDownloadDir(tor, other dir)`; snapshot `verify_state_ != None`: true | 7b | M24c base: :7439 `verify_mut()` removed; M24d at S7b: `tr_torrentVerify(this)` moved into a `queue_session_thread` task | no verify at the snapshot: false |
| G24f `rw19b_set_download_dir_date_done_after_recheck` (F7 a) | complete fixture, `date_added_ = 1`, `completeness_ = TR_LEECH`, counting (not removing) completeness callback, verify mode fast; `tr_torrentSetDownloadDir(tor, other dir)`; snapshot (`date_done_ == date_added_`, hits): (true, 1) | 7b | M24f: `date_done_ = date_added_` moved above the inlined recheck (B: in `set_download_dir`; F5: in the entry) | the recheck writes `date_done_ = tr_time()` (:6662) last: (false, 1) |
| G36 `rw19b_remove_on_session_thread_is_inline` | r3 sec. 4: `tr_torrentRemove` in the closure; `torrents_.get(id).is_null()`: true | 7c | M36: `run_for_torrent_with` -> `queue_session_thread` in tr_torrentRemove | removal after the closure: false |
| G36b `rw19b_remove_marks_deleting_before_inline_free` | `save_resume_file()`, resume path computed, `tr_torrentRemove(tor, false, ..)`; snapshot `resume file exists`: false | 7c | M36b: the `is_deleting_` store moved below `run_for_torrent_with` | inline free sees `is_deleting_` false and keeps the files (:4667): true (late store: ASan) |
| G24e `rw19b_start_now_bypasses_full_queue_inline` | download queue on, size 1; A and B both Partial (leech) fixtures, so the download queue applies (`torrentShouldQueue`); A started; `tr_torrentStart(B)` -> (queued, `date_started_` 0), `tr_torrentStartNow(B)` -> `date_started_ != 0`: (true, true) | 7d | M24e: StartNow passes `bypass_queue = false` | B stays queued: (true, false) |
| existing `bug01_swarm_alive_during_doomed_emit` torrent.rs:8246 | frees_in_emit 0, swarm freed once | 7a | MF18: remove_swarm block :4188-4195 above the doomed_ emit :4185 | frees_in_emit 1 |
| existing bug86_regress (:235 SetDownloadDir, :182 SetFileDLs) | one completeness hit, torrent gone, nothing read after | 7b/7e | MB86: the gone-return removed from the inlined recheck (S7b) | ASan heap-use-after-free |
| A88 G4, G5, G5b, G6 | unchanged expectations | 7a | M5 at S7a: the set_location closure body queued | as A88 |
No Miri: every S7 fn needs a session, its table and a fixture torrent (C7, as S5). 16-C3 changes no order (filters
`peer_msgs peer_mgr handshake`, GPe). Filters per sub-stage: r3 sec. 5 base set plus `rw19b bug86 bug01 tb17 rw10 rw20
rw27 c30 c37 c40 move rename announcer rpc rs06 rs07b torrents magnet peer_msgs` and difftest.

## 6. Files and lines (e0d5c7b0; re-locate after S5 (sec. 8) and S6)
```
A95-S7a: torrent.rs(4161-4219,4227-4321,4683-4686,4815,5065-5075,5232-5324,5383-5395,6036-6051,6432-6437,6593-6721,8273-8276) peer_msgs.rs(1106-1140,5064-5083) peer_mgr.rs(4102,4296-4298) tests/tb17_regress.rs(149) tests/rw18_regress.rs(append)
A95-S7b: torrent.rs(2921-2934,4777-4827,5058-5067,5135-5169,5294-5297,5454-5470,6071-6078,7419-7465) tests/bug86_regress.rs(235) tests/torrents_test.rs(149) tests/rw18_regress.rs(append)
A95-S7c: torrent.rs(4607-4629) rpcimpl.rs(469) announcer.rs(4166) tools/difftest/src/bin/difftest_peer/session_modes.rs(197-200) tests/: the 62 Remove lines of sec. 3 (c30:61 not touched) tests/rw18_regress.rs(append)
A95-S7d: torrent.rs(6029-6053) session.rs(5162-5163) rpcimpl.rs(419,431,439,442) tests/: the 13 Start lines of sec. 3 (rw18_regress.rs:935 included; bug72:54 not touched) tests/rw18_regress.rs(append)
A95-S7e (if ruled): torrent.rs(905-924,2475-2502,2895-2920,6724-6735) rpcimpl.rs(951-954,1085-1150) tests/bug86_regress.rs(182) tests/torrents_test.rs(255) tests/c37_regress.rs(181 if ruled,190,194,258)
A95-S7 NOT: inout.rs session.rs(2955-2975, 4525-4590) peer_io.rs rpc_server.rs timer_ev.rs crates/daemon/* web.rs webseed.rs torrent_magnet.rs resume.rs transmission.rs
```
rpcimpl.rs holders (F8): B86 (whole file until it lands), B89 (base lines 51, 1290-1294, 1343-1347, 1439-1467), A92
(rename caller, :1239-1271); track C holds none (C90: "NOT rpcimpl.rs"). S7 hunks (419-442, 469; S7e 951-954,
1085-1150) overlap none of them; they start after B86, B89 and A92 land and the OWNER is told (inflight-A:6).
**inout.rs leaves the published S7 list**: S7 edits no inout.rs line; `stop_mut` keeps its caller inout.rs:578
(`tr_ioWrite_failed`) unchanged until S8, and BUG-88 holds inout.rs(540-600). The COORD replaces inflight-A's
`inout.rs(540-560)` for S7 with this list. session.rs 5162-5163 is clear of B94 (~4525-4590) and B95 BUG-89
(2955-2975, 3715-3725, 4864-4990, 7695-7715, 8340-8350). DEV rows: torrent.557 (start, set_location, recheck,
set_download_dir incl. F5 split, on_metainfo_completed, publics), torrent.590 (inlined recheck, finish), torrent.591
(freeTorrent), peer_msgs/peer_mgr row for 16-C3; D-697 list of every changed test line per sub-stage.

## 7. OWNER questions
- Q1 S7e: add `tr_torrentSetFileDLs` and the files-wanted frames (sec. 2.2, +6..+11, rpcimpl lines after B86/B89/A92)
  to RW-19b, or record them as open frames.
- Q2 B (raw rows 6/7, +18), B+F5 (+16, one 1:1 deviation: set_download_dir's new-torrent branch in the entry) or C
  (+16, a new session lock on off-thread paths).
- Q3 S7 > +6: accept B or B+F5 as S7a-S7d landed and gated as one batch (F9), or F (S7a only, leaves F9 open).
- Q4 K9: the unlocked `registration()` read on off-thread recheck branches (torrent.rs:2876, pre-existing) needs its
  own BUG unit (synchronization change); home track A after S7b, which edits the same callers.
- Q5 rpcimpl `start_torrents`: (ii) bool parameter (+1, 4 lines) or (i) `unsafe fn` pointer (+2, 2 lines).
- Q6 (K10, F2): freed pointer used after a freeing Start: rpcimpl.rs:431-433 STARTED notify, session.rs:5163-5174
  queue-start callback, and later candidates of the :5161 loop. New BUG id (BUG-86 class). Fix sketch: rpcimpl keeps
  `id`, re-finds after the start (`let Some(tor) = find_live_torrent(session, id) else { continue };`, as BUG-86c
  :466-470) before `rpcNotify`; `on_queue_timer` collects ids, not pointers, re-finds each by id before
  `tr_torrentStartNow` and again before `cb`. Behaviour change: a client gets no STARTED notify / queue-start callback
  for a torrent its own completeness callback removed (upstream passes a dangling pointer). Cost: rpcimpl 0 unsafe
  (+3 lines), session.rs +1..+2 (lookup blocks; one if the two re-finds share a block), 2 goldens (+2 Δt), lines
  rpcimpl.rs:427-434 (same holders as S7d) and session.rs:5157-5175; after S7d, not inside S7.

## 8. S5 line moves (`git diff e0d5c7b0 da22f887 -- torrent.rs`)
Unchanged below base 4884 (S7a 4161-4321, 4596-4686, 4777-4827 incl. :4815, 2478-2934, 920). Moved by S5 itself:
addTorrent :4888 -> `init`'s raw block da22f887:5114; :5065 -> 5070 `(*this).on_metainfo_completed()`; :5075 -> 5080
`(*this).start(..)` (both now statement-scoped reborrows in `unsafe fn init_start_decision_(this, ..)`; S7a/S7b replace
them as sec. 2.1). Every base line from ~5101 on is +18: set_metainfo_finish_ 5137 -> 5155, 5168 -> 5186, 5232-5324,
5383-5395, 5454-5470, 6029-6053, 6071-6078, 6432-6437, 6593-6721, 6724-6735, 7419-7465, 8246 -> 8264, 8273-8276. S6
(3380-3392, 5125-5172) moves them again: the coder re-locates by content.

## 9. r2 changes (review 95-RD7; each finding checked at e0d5c7b0; disputed: none)
| F | change |
|---|---|
| F1 | K1 evidence is now the guard :4376-4381 (bug86:73 is the non-freeing `started_seed` helper); golden G24k + M24k (sec. 5) |
| F2 | K10 row; open question Q6 with fix sketch, behaviour change and cost (sec. 7) |
| F3 | `set_location_in_session_thread` is `pub(crate)` (row 4, sec. 2.1, (b)); count unchanged |
| F4 | sec. 0 states the set_location lookup as an unlocked session-thread read, same shape as :4338 |
| F5 | B+F5 costed side by side with B: per row (sec. 2), per sub-stage (sec. 4), body (sec. 2.1), Q2 |
| F6 | booking basis stated in the header (lint, PLAN-units-rustify-dc.md:14); session.rs:5163 "+1, F6 basis" |
| F7 | goldens G24k (F1 free), G24f (date_done_ after inlined recheck, M24f), G24h (verify-on-complete branch, M24h), each with mutation and kill reason; G24a before/after snapshot; G24e A and B Partial |
| F8 | rpcimpl holders B86/B89/A92 + OWNER told (sec. 4, 6); inout.rs dropped from the S7 list with the reason; B95 BUG-89 session.rs ranges checked clear |
| F9 | one-batch condition (sec. 4), option F row, Q3 |
| F10 | S7e frames `set_files_wanted` :920, `set_files_wanted__2` :2910, `do_idle_work` :2901 (sec. 2.2) with own delta; difftest session_modes.rs:440 in (e) |
Also: goldens' own closure blocks now counted (+8 Δt: S7 +84, was +76); sec. 8 S5 line moves added.
