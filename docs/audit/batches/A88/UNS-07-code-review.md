# UNS-07 rest: code review (A88, reviewer 88-R11 opus)

Reviewed: branch A88-RW19, `git diff e9fc8031 aeca68d1` (f55d8f4d, 5d8121b1 torrent.rs + goldens; 0254e1e8 rpcimpl.rs;
aeca68d1 records, D-9471). Spec: `UNS-07-plan-review.md` (cfaf24f9) sec. 2 A-D. Line numbers below are at aeca68d1
unless marked. Nothing built (brief). a4e1548d (paperwork, after aeca68d1) is outside the range; it is named only in M1.

## Verdict: ACCEPT (code); records need M1 before landing

The 18 torrent.rs conversions and the rpcimpl change are sound and behaviour-neutral. Counts confirmed. One required
record change (M1, OWNER ruling D-19043 not yet reflected); the rest are LOW.

## 1. The 18 torrent.rs conversions

Each site: old raw form vs new, checked against the base text. In every case the old expression already autoref'd
`(*session).m()` to a temporary `&tr_session` (all target methods take `&self`: session.rs :2084 :2094 :2251 :2402
:2734 :2743 :2761 :2945 :3031 :3103 :5053, free fns :5934 :7783 take `&tr_session`); `session_ref()` (torrent.rs:482)
makes the same shared reborrow of the same pointer at the same point. Same calls, same arguments, same order.

| # | site (head) | conversion | live `&mut` / held across mutation? |
|---|---|---|---|
| 1 | :2002 set_queue_position | `torrents()` (&mut) -> `torrents__2()` (&) `.get(changed_id)` | shared temp ends at `;` (returns `*mut`), before `self.mark_changed()` / `(*tor).mark_changed()`; the `set_pos` `&mut` temp on :1999 ended before. Strictly weaker than base (base made a `&mut tr_session` per iteration). |
| 2 | :2877 registration | same, `.get(id)` | after `!session.is_null() &&` short-circuit, so the `TR_ASSERT` holds; temp only. |
| 3-4 | :3898 callScriptIfEnabled | `tr_sessionIsScriptEnabled(&*session,..)`, `(*session).script(t)` | the `&Vec<u8>` from `script()` is held across `torrentCallScript` exactly as before (base held the same borrow); torrentCallScript (:3801) builds env from `tor` and spawns, no session write. Same `r#type` both calls. |
| 5 | :4145 torrentShouldQueue | `count_queue_free_slots(dir)` | temp; `&self` method. |
| 6 | :4459 stop_now | `isClosing()` | `tor = &mut *this` (tr_torrent, not the session) is live; the session shared temp ends at the `if` condition, before `verify_remove` :4467 (raw). |
| 7 | :4865 init_dirs_ | `tr_sessionIsIncompleteDirEnabled` | temp. |
| 8 | :4876 init_dirs_ | `&(*session).top_bandwidth_` -> `&self.session_ref().top_bandwidth_` | `bandwidth__2(&self)`; `set_parent_shared(&self, Option<&tr_bandwidth>)` (bandwidth.rs:794) only clones the parent's `Arc<Node>`, stores no pointer into the session. Both forms are shared. |
| 9 | :4903 sequential_download | two-phase borrow of `&mut self`; `bool` | value, no borrow outlives the arg. |
| 10 | :4925 migrate_file torrentDir | `&Vec<u8>` held for a free fn that touches no session | same as base. |
| 11-12 | :4945 :4949 speed_limit UP / DOWN | `Speed` value; TR_UP / TR_DOWN kept | value. |
| 13 | :4961 desiredRatio | f64 | value. |
| 14 | :4972 idleLimitMinutes | usize -> `u16::try_from(..).unwrap_or(MAX)`; BUG-12 tag kept | value. |
| 15 | :5005 mayWriteConfigDir | bool, `is_new_torrent &&` short-circuit kept | value. |
| 16-17 | :5575 IsStalled | two temps; `&&` order kept (enabled, then minutes) | values. |
| 18 | :6793 set_bandwidth_group empty branch | as #8 | `let session` kept for `getBandwidthGroup` in the else branch. |

No site creates the shared reference while a `&mut tr_session` or a `&mut` to the touched field is live in the same
function, and none holds it across a call that writes the session. Whether a caller up the stack holds a
`&mut tr_session` is unchanged by the conversion: the base read the same pointer at the same point (pre-existing
pattern, not this unit). `session_ref()` adds a `TR_ASSERT!` non-null; every site was a deref of the same pointer
before, so no defined run changes. Removed locals (`let session` in callScriptIfEnabled, init_load_resume_) have no
other use. Unsafe in torrent.rs: 196 -> 178, exactly the 18 blocks; SAFETY lines 190 -> 173 (IsStalled had one note
for two blocks). The skipped :4878 `incompleteDir()` (E0502) is correct.

## 2. rpcimpl.rs rename reply (0254e1e8)

- Torrent present: `rename_path_in_session_thread` (torrent.rs) calls `cb` once (`callback.as_mut()`, one call);
  `pending.take()` yields the Box, `ManuallyDrop::into_inner` hands it to `torrentRenamePathDone`, which emplaces
  id/path/name in the same order and calls `tr_rpc_idle_done` once, as before. No RPC byte change.
- Torrent gone (run_for_torrent skips) or task never run: the closure is dropped with `Some(ManuallyDrop<Box>)`;
  ManuallyDrop does not drop the Box: leaked, as with the old `Box::into_raw` pointer. No double drop: the only path
  that takes the Box is `take()`.
- A second invocation (cannot happen today) is a no-op instead of the old double `Box::from_raw` (UB): strictly safer.
- The closure is now `move` and `FnMut` (alias transmission.rs:1227 is `dyn FnMut`); it crosses threads inside the
  existing `AssertSend` (torrent.rs:7873), as the raw pointer did; Pending was already used on the session thread.
- `torrentRenamePathDone` has no other caller. `user_data` passed is `null_mut()`, only handed back to the callback.

## 3. Goldens tests/uns07r_regress.rs: what they kill

10 of 18 sites are pinned by a mutation the goldens would kill; 8 are only checked by diff reading (and existing tests).

| golden | kills (example mutation) | does not kill |
|---|---|---|
| inherits_session_defaults | swap TR_UP/TR_DOWN in #11/#12 (77 vs 88); #13 reading another f64 (2.5 vs default 2.0); #14 dropping the clamp (`as u16` gives 4464); #9 reading a false field / ctor; #7 negated or reading a false bool | #10 torrentDir, #15 mayWriteConfigDir; #14 replaced by constant `u16::MAX` (only the clamp case is tested) |
| stats_is_stalled | #17 reading another field, e.g. `idleLimitMinutes` (30 -> 1800 s, poll fails); #16 -> `false` | #16 -> `true` (no enabled=false case); #17 `* 0`. "paused not stalled" is decided by the activity filter, not IsStalled |
| empty_bandwidth_group | #18 `set_parent_shared(None)` or a group parent | #8 (init parent): set_bandwidth_group("") re-parents first, masking it |
| set_queue_position | #1 `get(self.id())` instead of `get(changed_id)`, or dropping the other-torrent branch | - |
| none | - | #2 registration (bug86_regress per plan), #3-4 script type, #5 torrentShouldQueue, #6 isClosing (log only) |

## Findings

### M1 (MEDIUM, records) homes stale against D-19043
- docs/audit/PLAN-units-unsafe.md UNS-07 "Status (A88, D-9471)" line, UNS-07-plan.md sub-items 1, 3, 4 headings and
  "Done after the review", and D-9471 say "proposed RW-19b add, OWNER to rule" / "new unit proposed UNS-07b, OWNER to
  rule". D-19043 (on `port`) ruled: UNS-07b is a unit (RW-19b cell); owning `Box<tr_torrent>` and queue
  `get_pos`/`set_pos` are RW-19b adds. a4e1548d adds the UNS-07b entry and the RW-19b add but does not touch the UNS-07
  status line or the plan.
- Required: status line and UNS-07-plan.md items 1, 3, 4 cite "RW-19b add (D-19043)" and "UNS-07b (D-19043)"; D-9471
  either reworded before it lands (it is not on `port` yet) or followed by a line naming D-19043. VerifyMediator ctor
  stays "no unit yet" (D-19043 does not rule it): keep it listed as open for the OWNER.

### L1 (LOW) goldens leave 8 sites unpinned (table above)
- Required: none for acceptance (the plan review's pin list was met; diff reading confirms identical args). Cheap
  addition if the file is touched again: in `uns07r_empty_bandwidth_group_parents_under_session_top`, assert
  `has_parent(&session.top_bandwidth_)` once before `set_bandwidth_group(b"")` (kills an init #8 mutation); and state in
  the fixer note that #2-6, #8, #10, #15 are diff-verified only.

### L2 (LOW) timing in uns07r_set_queue_position_marks_other_torrent_changed (tests/uns07r_regress.rs, the fixed
`sleep(2100 ms)` before `when = tr_time() - 1`)
- `tr_time()` is the cached clock updated by the session timer; under high load the cache can lag more than 1 s and
  "quiet before the move" fails (flake, not a defect of the change). Suggested change: poll until
  `has_changed_since(tr_time() - 1)` is false for b, then take `when`, instead of the fixed sleep. A failure under
  load is a finding per RULEBOOK-OPS (not a pass on re-run).

### L3 (LOW) wording
- UNS-07-fixer-note.md "Sites (commit A, 18 of 19 spec sites ...)": the 19th is commit B (rpcimpl); say so to avoid
  reading it as a missed site. UNS-07b's "Where" line numbers are at 20f7f9e2 (AssertSend is :7873 at aeca68d1,
  rpcimpl caller :1274); state the base commit.

## 4. Booking (count-unsafe, git-archive copies, scripts/count-unsafe.sh at aeca68d1, rc 0 both, no MISSING)

| commit | production | tests | total | torrent.rs | rpcimpl.rs | uns07r_regress.rs |
|---|---|---|---|---|---|---|
| e9fc8031 | 1229 | 607 | 1836 | 196 | 27 | - |
| aeca68d1 | 1210 | 616 | 1826 | 178 | 26 | 9 |

Confirmed: production -19 (torrent.rs -18, rpcimpl.rs -1), tests +9. Booking "torrent.rs -18 moved into the funnel
(0 counted), rpcimpl -1 real" matches the UNS-07 text "the rest stays behind one accessor (funnel, not counted)" and
D-685; the record also states D-6511's different precedent (20 counted). Accepted. Note (pre-existing, not this
unit): `session_ref()` is a safe fn whose soundness rests on a `TR_ASSERT` plus the "initialised torrent" invariant;
it stays the one unsafe of the funnel.

## 5. Records (other than M1)
- D-9471 content (sites, skip of :4878, counts, tests, no DEV row) matches the code and the fixer note.
- UNS-07-plan.md correction of the "init has no deref left" claim is accurate (12 derefs; 9 done, :4878 :4898 :5064 stay).
- Item 4 caller list (rpcimpl + four tests, libtransmission only) is accurate.
