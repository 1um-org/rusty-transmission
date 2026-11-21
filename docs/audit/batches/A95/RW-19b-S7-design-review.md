# RW-19b S7 design addendum review (A95, reviewer 95-RD7 opus; no code run)

Reviewed: `RW-19b-S7-design.md` (151bbcf2) against the code at e0d5c7b0 (worktree A95-D), the parent design
`../A92/RW-19b-design.md` r3 (sec. 1, 2, 3.5, 4, 5, 7), review r2 N12, and ruling D-19045. Lines are of e0d5c7b0,
`crates/libtransmission/src/` unless named; "a:" = line of the addendum. Also read: target/sched/inflight-A/B/C.txt.
Every claim below was re-traced in the code; the addendum's conclusions were not taken as given.

## Verdict: FIX
The forms are sound (one visibility fix, F3), the unsafe counts and test-line counts are exact, and Q1 is real. Before
the OWNER packet goes out, apply F1, F2, F3, F7 and F8 (text only) and add F5 as a costed option. No net delta changes
for the forms as written: S7a +2, S7b +6, S7c +4, S7d +6 booked (+1, +5, +4, +6 measured) = +18 (+16). With option F5,
S7b becomes +4 (m +3) and S7 +16 (m +14).

Findings: 10. Must fix before the OWNER packet: 5 (F1, F2, F3, F7, F8). Costed option to add: 1 (F5). Should fix: 4
(F4, F6, F9, F10).

## Checks (task items 1-6)
| # | claim | checked in code | result |
|---|---|---|---|
| 1 | K1 `start` may free | `start` :4318 `run_for_torrent` runs inline on the session thread -> `start_in_session_thread` -> `recheck_completeness_queued` :4378 -> `onTorrentCompletenessChanged` :6695 (client callback, may call tr_torrentRemove). The code already guards this free: `registration` / `registered_torrent_gone` at :4376-4381 | holds; evidence cited is wrong (F1); untraced consequences (F2) |
| 1 | K4 set_location does not free | :5296 passes `is_new_torrent` false, so only :7458-7463 runs (`set_local_error_if_files_disappeared` :3444, `did_files_disappear` :3434: no re-entry). Verify: `verify_remove` of a queued node calls `on_verify_done(true)` (verify.rs:667), and an aborted verify runs no recheck (:6356) | holds |
| 1 | (c) by-id changes behaviour for set_download_dir / on_metainfo_completed | tr_torrentSetDownloadDir :5456 and tr_torrentSetMetainfoFromFile :3383 take no lock and are public (any thread). An entry lookup of `torrents_` would be a new unlocked read on every call (today only the seed branch reads the table, via `registration` :2876, K9), or a new lock. The init path (:5065) runs under the init lock (:4840), but the SetMetainfoFromFile path does not | holds |
| 1 | (a) start_by_id lookup never null | table written only by `addTorrent` :4888 (under `session_lock` :4840) and `torrents_.remove` :4203 (under `unique_lock(tor)` :4170); `session_lock` :475 and `tr_torrent::unique_lock` :467 both lock `session_mutex_` (session.rs:2020-2024). Callers :6038, :6051, :4815, :5075, :6435 all hold a registered torrent | holds |
| 2 | soundness of the forms | start_by_id, set_location by-id, recheck head inline, raw set_download_dir / on_metainfo_completed / set_metainfo_raw tail, raw publics, raw freeTorrent: every `&mut *tor` is statement-scoped; none is live across `run_for_torrent`, `verify_by_id`, `stop_by_id`, `set_location_by_id`, `recheck_completeness_queued` or the free. 16-C3: `tr_peerMsgs::new` already takes `&tr_torrent` (peer_msgs.rs:4989); with `tor_` from the table the only remaining condition is "no write to the torrent during `create_with_sink`" (a: 120-124, stated with fallback) | sound, except F3 (visibility) |
| 3 | counts (D-685, count-unsafe.sh) | see "Counts" below | exact |
| 4 | Q1 | real (K3 re-traced; F10 adds three frames) | see Q1 |
| 5 | goldens / mutations | G24a, G24c, G24e, G36, G36b, MF18, MB86 kill what they claim; three orders the stage rewrites have no killer | F7 |
| 6 | files vs other tracks | session.rs 5162-5163 is clear of B94 W2 4519-4600; peer_io.rs, crates/daemon/*, rpc_server.rs, timer_ev.rs untouched; rpcimpl.rs hunks clear of B89 and A92 hunks; the holder label is wrong and inflight-A still lists inout.rs for S7 | F8 |

### Counts (grep at e0d5c7b0; unsafe context checked per line with a brace scan)
- tr_torrentRemove: 63 test lines in 18 files (peer_msgs_test 27, announcer_test 12, rw15a 6, rw20b 3, move_test 2, 13
  files with 1), plus rpcimpl.rs:469, announcer.rs:4166 (inside `#[cfg(test)] mod` :4125 of a production file, so
  counted as production), difftest session_modes.rs:200. Already in unsafe context: c30_tor_regress.rs:61 only. Δt +62.
- tr_torrentStart/StartNow: 14 test lines in 10 files; in unsafe context: bug72_regress.rs:54 (unchanged) and
  rw18_regress.rs:935 (changes, Δ0). Δt +12, 13 lines changed. Production session.rs:5163, rpcimpl.rs:419/431/439/442.
- tr_torrentSetDownloadDir: torrents_test.rs:149, bug86_regress.rs:235 (no production caller; crates/daemon has none).
  Δt +2. S7e: tr_torrentSetFileDLs at bug86:182, torrents_test:255, c37:190/194/258, none in unsafe context: Δt +5.
- Production per sub-stage: S7a start_by_id +1 (new block; the closure block at :4320 moves), set_location 0 (the :5263
  block widens; the :5389 block goes, m -1), head inline 0 (head :6597 has no block, K6; the :6689 block widens), F18
  +1; S7b on_metainfo_completed +2, set_download_dir +2, SetDownloadDir +2 (none has a block today), recheck wrapper
  :2924 removed (m -1); S7c Remove +2, rpcimpl:469 +1, announcer:4166 +1; S7d Start/StartNow +4, session.rs:5163 +1
  (F6), rpcimpl start_torrents +1. Option A (r3 raw) +27..+28 re-added: matches.

## Findings
F1 (must fix; a: 29, sec. 1 K1). The evidence for K1 is "bug86_regress.rs:73". That line is the `started_seed`
fixture helper (a start that does not free); no test pins a free under tr_torrentStart. The code evidence is the
BUG-86 guard in `start_in_session_thread` (torrent.rs:4376-4381). K1 alone moves Start/StartNow to the raw form (+4)
and removes R1 (b) from every row, so pin it: add a golden `rw19b_start_completeness_callback_removes_torrent`
(complete fixture, stopped; `completeness_ = TR_LEECH` forced as bug86_regress.rs:231 does; removing completeness
callback; `tr_torrentStart` in one session-thread closure; snapshot (hits 1, `torrents_.get(id).is_null()`)), and a
mutation that removes the `registered_torrent_gone` return at :4379-4381 (ASan heap-use-after-free, container).

F2 (must fix, record only; a: 29, 138, 159). The consequences of K1 are not traced. When Start frees the torrent:
rpcimpl.rs:431-433 still calls `rpcNotify(session, TR_RPC_TORRENT_STARTED, tor)` with the freed pointer (the client
rpc callback gets it), and session.rs:5163-5174 (`on_queue_timer`) calls `cb(this, tor, user_data)` with it. The
candidate loop at session.rs:5161 also goes on over pointers that an earlier candidate's callback may have removed.
This is the BUG-86 class (upstream has the same reads), not a reference-form question, so S7 need not fix it. But S7d
edits exactly these lines: record it as an open item with a BUG id (a re-find by id after the start, as
torrentRemove's BUG-86c walk at rpcimpl.rs:466-470, is a behaviour change and needs its own ruling; new Q6 below).

F3 (must fix, soundness by type; a: 90). `set_location_in_session_thread` is given as `pub fn(session, id, ..)`. A
safe `pub` fn that dereferences a caller-supplied `*mut tr_session` is unsound as public API; C10 (r3 sec. 1) allows
this form only as `pub(crate)` (as `stop_by_id` :4592, `verify_by_id` :6081, `set_location_by_id` :5370). Its only
other caller, tb17_regress.rs:149, is in the crate. Make it `pub(crate)`. Count unchanged.

F4 (should fix; a: 14-16, 65-69, sec. 2 (b)). The by-id rule "lookup under the lock the fn already takes or on the
session thread" is stated as a behaviour-neutral pattern, but the set_location by-id lookup is a second unlocked
read of `torrents_` on the session thread, while `tr_torrentNew` may run `addTorrent` :4888 on another thread under
the session lock. That is the same shape as base's `run_for_torrent_with` lookup (:4338, also unlocked), so no new
class, and the verdict holds; state it that way, so the criterion used to reject by-id for row 6/7 (an off-thread
unlocked read) reads consistently.

F5 (costed option to add; a: 54, 157, sec. 4 option table). A lower-count sound form for `set_download_dir` is not
costed. Its two callers split by `is_new_torrent`: set_location (:5296) always passes false and reaches only the
non-reentrant else-if branch (K4); tr_torrentSetDownloadDir (:5465) always passes true and becomes a raw
`pub unsafe fn` with a block anyway. Moving the `is_new_torrent` branch (:7433-7455: `tr_torrentVerify(tor)` or
`set_has_all`, the inlined recheck with its gone-return, `date_done_`) into tr_torrentSetDownloadDir's block leaves
`set_download_dir(&mut self, path, false)` safe and statement-scoped. S7b becomes +4 (m +3), S7 +16 (m +14), with the
same calls in the same order. Cost: upstream's member body is split across two fns (a deviation row against the 1:1
rule). D-19045 asks for the lowest sound count that keeps the order, so the OWNER should see this next to B, with
the 1:1 cost stated.

F6 (should fix; a: 138, 159). session.rs:5163 lies in `unsafe fn on_queue_timer` and lib.rs:26 has
`#![allow(unsafe_op_in_unsafe_fn)]`, so the call needs no block (the "0" form is legal). Booking +1 is right only
because the project form puts a SAFETY'd block on each unsafe op, and PLAN-units-rustify-dc.md:14 will enable the
lint. State that basis, so the "lowest count" rule does not pick the 0 form. The same reason explains why every raw
fn is booked "fn + block".

F7 (must fix; a: sec. 5). Three orders that the stage rewrites have no golden that kills them:
- (a) S7b inlines the recheck in `set_download_dir` (:7448-7453) and `on_metainfo_completed` (:4803-4808). The
  "Must be after recheck_completeness()" store `date_done_ = date_added_` moved above the inlined recheck survives
  every listed test (the recheck writes `date_done_ = tr_time()` at :6662). Add G24f: complete fixture with
  `date_added_` set to an old value (for example 1) and `completeness_ = TR_LEECH`, no removing callback,
  `tr_torrentSetDownloadDir` in the closure; snapshot `date_done_ == date_added_` and callback hits 1. Mutation M24f
  is that move.
- (b) S7a rewrites the head's verify-on-complete branch (:6618-6622, `verify_mut(); return None` ->
  `tr_torrentVerify(this); break 'head None`). No test sets `torrent-complete-verify-enabled`
  (shouldFullyVerifyCompleteTorrents). A dropped `break` would run the completeness callback after queueing the
  verify. Add G24h: the setting on, a running partial torrent made complete by `tr_torrentSetFileDLs` (as
  bug86:182); snapshot (verify queued, completeness callback hits 0). Mutation: the `break` removed.
- (c) The K1 golden of F1.
- Fixture precision: G24a must snapshot `date_started_` before the start (0) as well as after; G24e needs both A and
  B as Partial (leech) fixtures, so that the download queue, not the seed queue, applies (`torrentShouldQueue`).

F8 (must fix; a: 158, 161, 196-202). The rpcimpl.rs holder is wrong. inflight-C.txt:6 says C90 "NOT rpcimpl.rs";
track C holds no rpcimpl line. The holders are B86 (whole file until it lands, inflight-B:1), B89 (base lines 51,
1290-1294, 1343-1347, 1439-1467), A92 (rename caller, :1239-1271 here), and inflight-A:6 ("rpcimpl.rs only after
telling the OWNER"). Replace "track C release" with "after B86, B89 and A92 land and the OWNER is told". The S7 hunks
(419-442, 469; S7e 951-954, 1090-1120) overlap none of the B89 or A92 hunks. inflight-A:6 still lists `inout.rs(540-560)`
for S7, which overlaps A95 BUG-88 `inout.rs(540-600)`. The addendum rightly drops inout.rs (`stop_mut` stays for
inout.rs:578 until S8), so the published S7 list must drop it too.

F9 (should fix; a: 156, 172; Q3). Between S7a and S7d, `start_by_id` writes the head's fields (`is_running_`,
`set_dirty`, seed-ratio mode, `is_queued_`, local error) through the table pointer while the `&mut` parameters of
tr_torrentStart/StartNow (:6031, :6044) and, until S7b, `on_metainfo_completed(&mut self)` are still protected.
Base already writes through the table there (`start_in_session_thread`), so this is the same UB class over a longer
span, with no read after the call that could observe a stale value. It is acceptable only if S7a-S7d land in one
batch. Option F (S7a alone) leaves it open; say so in the option table.

F10 (should fix; a: 31, 161, 198). S7e misses frames, and (e) misses one caller. Missing frames: other `&mut self`
entries that reach `set_files_wanted__2_queued` with `is_bootstrapping` false and so may free: `set_files_wanted`
(:920-922, `pub`, no production caller) and `set_files_wanted__2` (:2910-2916). Also the test-only wrapper
`do_idle_work(&mut self)` (:2901, c37_regress.rs:181), which may free through the ratio/idle callbacks. List them in
S7e or record them as rests. Missing caller: 16-C3 (e) leaves out difftest session_modes.rs:440. Its torrent comes
from `tr_torrentNew` (:175), so it is registered and the table lookup holds.

## OWNER questions (reviewer's view, one line each)
- Q1: real (rpcimpl `set_file_dls` :951 and the `gated` closure :1090-1093 keep a protected `&mut` across
  `recheck_completeness_queued` -> remove; pinned by bug86_regress.rs:164-189). Add it to RW-19b as S7e, with the F10
  frames, after B86/B89/A92 release rpcimpl.rs.
- Q2: B (raw for rows 6/7). C adds a lock that upstream does not take, on public entries callable from any thread.
  If the OWNER accepts the 1:1 deviation, prefer F5 over both.
- Q3: accept B (or B+F5) as S7a-S7d, landed and gated as one batch (F9). Reject F.
- Q4: K9 needs its own BUG unit (registration's unlocked `torrents__2()` read off-thread, torrent.rs:2876). The fix
  is a synchronization change outside S7's no-behaviour-change scope; home track A after S7b, which edits the same
  callers.
- Q5: (ii) the `start_now: bool` parameter (+1). (i) costs +2 and puts an `unsafe fn` type into the RPC table code.
- Q6 (new, F2): record the freed-pointer use after a freeing Start in the rpc STARTED notify and the queue-start
  callback as a BUG-86-class item with its own id and ruling; S7d does not change it.
