# RW-19 code review, stage S4 (A88, worker 88-R7 opus; no build)

Reviewed: code commit 59a007d4 and evidence/note commit 3a9e8c45 (parent 9b49b8e5), branch A88-RW19.
`git diff 9b49b8e5 3a9e8c45`: DECISIONS.md, DEVIATIONS.md, ci-logs/A88-S4-mutations.log, inout.rs, torrent.rs,
tests/{c37_regress, move_test, rw15e_regress, rw18_regress, rw27_regress, torrents_test}.rs,
docs/audit/batches/A88/RW-19-code-note.md. Against: RW-19-design.md stage 4 (r3) and RW-19-design-review-r3.md (L1, L2,
L3, M2), the "Stage 4" section of RW-19-code-note.md, all read with `git show 3a9e8c45:<path>`. Lines are of 59a007d4,
`crates/libtransmission/src/` unless named.

## Verdict: ACCEPT

0 BLOCKER, 0 HIGH, 0 MEDIUM, 1 LOW (comment form only; may go with S6 or RW-19b).

## Checks

### 1. S4 matches the design
- Files: exactly the S4 list of design sec. 6 (torrent.rs, inout.rs, the six test files) plus records. rpcimpl.rs not
  touched (rpcimpl.rs:1248 still `torrent_from_ptr_mut(tor).set_location(..)`, S6); transmission.rs:1222/:1307
  re-export lines not in the diff (text unchanged).
- Stop (torrent.rs:4569-4614): `pub unsafe fn tr_torrentStop(tor: *mut tr_torrent)` = the old stop_ptr body
  (`tr_isTorrent_ptr`, lock block, one field block setting `start_when_stable_`/`set_dirty(true)` and returning
  `(session, id)`), then `stop_by_id(session, id)`. `stop_by_id` = the old `run_for_torrent(.., stop_now)` block;
  `stop_mut(&mut self)` = the old `&mut` body (`tr_isTorrent(self)`, lock, fields, `stop_by_id`). stop_ptr is gone
  (git grep: no hit); do_idle_work_queued :1914 calls `tr_torrentStop(this)` in its existing block; :5304 and
  inout.rs:546 call `stop_mut()`. As design sec. 4 S4.
- `tr_isTorrent_ptr(tor)` (:3049) = `!tor.is_null() && !session.is_null()`; the old `tr_isTorrent(&tr_torrent)` (:3040)
  = `!session.is_null()`: same result for every non-null pointer, and the raw form also covers null as upstream.
- The lock guard is renamed `lock` -> `_lock` (a named binding, not `_`): it still drops at the end of the fn, so the
  lock span over `stop_by_id` is unchanged.
- SetLocation (review r2 M2): `set_location_by_id` (:5392) does the TR_LOC_MOVING store first (AtomicI32 SeqCst,
  torrent.592, on the caller's thread), then the unchanged `run_for_torrent_with` block with the ERROR store in the
  gone-branch. `set_location(&mut self)` (:5389) is one call `set_location_by_id(self.session, self.id(), ..)`.
  `tr_torrentSetLocation` (:5425) keeps the order `tr_return_if_fail!(tr_isTorrent(tor))`, `location.is_some()`,
  `!location.is_empty()`, then one block reads `((*tor).session, (*tor).id())`, then `set_location_by_id`. The
  block-local `fn tr_isTorrent(*const tr_torrent)` (:5426) shadows the module fn, so `stringify!` logs the same
  `tr_isTorrent(tor)` text (review r2 L2); the null-session orphan of torrents_test.rs:144 fails that check before any
  field read.
- Review r3 L1: `git diff 9b49b8e5 59a007d4 | grep -E '^[-+]\s*//\|'` is empty: no `//|` line added, removed or
  moved. The upstream `//| tor->start_when_stable_ ..`/`set_dirty` lines now sit inside the field block, same place
  and order; the new helpers carry no `//|`.
- Review r3 L2: no assert, unwrap or panic added on the session thread or in an `extern "C"` callback. The new G5b
  closure on the session thread only reads `activity()` and sends it (rw19_on_session :634-650, `let _ = tx.send`);
  `assert!(first_done)` runs on the test thread. The rw15e callbacks (:253, :329) only swap `torr_mut(tor)` for the
  raw call.
- Review r3 L3 (Stop dedupe booked as a move): booked 0 in the note's table and in D-9440, see check 6.

### 2. Soundness (C1/C2)
- Raw `tr_torrentStop`: the only reference made is `&mut *tor` inside the field block (and the call-scoped `&*tor` in
  `tr_isTorrent_ptr`); it ends before `stop_by_id`, so nothing derived from the caller's pointer is live across the
  inline `stop_now` (run_for_torrent on the session thread; stop_now -> remove_all_peers, completeness/verify
  callbacks, close_torrent_files). The torrent is re-resolved by id in `run_for_torrent`, as before (torrent.582).
- Raw `tr_torrentSetLocation`: reads session and id in one block that ends before `set_location_by_id`; the location
  bytes are copied (`to_vec`) before the inline move; `set_location_by_id` takes no torrent reference at all and the
  move re-resolves by id (`run_for_torrent_with`), so no `&mut tr_torrent` is live across
  `set_location_in_session_thread` (which may call `stop_mut` -> inline `stop_now`).
- `&mut self` callers keep today's form and today's residual, which is booked LEFT: `stop_mut` keeps `&mut self` across
  the inline `stop_now` exactly as the old `tr_torrentStop(&mut)` did; callers set_location_in_session_thread :5304
  (item 24) and tr_ioWrite inout.rs:546 (item 28: peer_msgs -> `Cache::write_block_in` -> `tr_ioWrite(&mut tr_torrent)`
  -> inline stop, the chain the design names, with item 27 for the Cache side); `set_location(&mut self)` callers
  rpcimpl.rs:1248 (S6) and the completeness move :6673 (item 24). None is new and none is claimed fixed. 0 new unsafe
  at those sites, as the design says.
- Callers of the changed public API (git grep over all `*.rs` in the tree, tools and every crate): production
  torrent.rs:1914 only; tests c37_regress.rs:206, move_test.rs:364, rw15e_regress.rs:253, :329, rw18_regress.rs:949,
  :971, :1012, rw27_regress.rs:409, torrents_test.rs:144. Every one passes a raw pointer it already held (callback
  argument, fixture pointer, `p as *mut`), no `&mut` is created to be coerced, and none uses a reference to the
  torrent after the call. No function-pointer use of either fn; no caller in crates/daemon, crates/utils or tools.
  torrents_test.rs:144 `&mut *orphan as *mut tr_torrent` makes a raw pointer from the Box and drops the reference at
  once; the call returns at the null-session check.

### 3. No behaviour change
- Same calls, same order in all three bodies (C4); the MOVING store stays on the caller's thread before scheduling.
- Mutation M5c (ci-logs/A88-S4-mutations.log, on 59a007d4, `rw19_` filter): rc 101, 11 passed, only
  `rw19_set_location_off_thread_stores_moving` (G5b) failed with `left: -1, right: 0`; G4, G5, G6 pass. Killed by G5b
  only, as the design asks. The log states the revert (`git checkout`) and a clean tree after.
- G5b change (review S01 LOW-1): it adds a precondition only, a poll on the session thread until
  `activity() == TR_STATUS_STOPPED` (the verify a new torrent gets on add), then the unchanged hold / call / read /
  release sequence and the unchanged MOVING assert; `assert!(first_done)` is new. With the verify finished, the held
  session thread cannot have a verify step racing the read, so the -1/MOVING distinction is sharper, not weaker; the
  M5c run above is on this version and still kills. G6 uses the same pattern.
- Note: the S4 filter run (307/307, identical sorted names) is reported in the note without a committed log; this is a
  worker unit-test run, not a gate (the COORD's batch gate is the evidence of record), so no finding.

### 4. D-697 (changed lines of existing tests)
Every changed or added test line in the diff is in the note's table with its reason: rw15e :252, :327; rw27 :408; c37
:205; move_test :363; torrents_test :143; rw18 G4 :949, G5 :971-976 (rustfmt join), G5b :1009, and the added G5b wait
lines and assert. No test removed, no expectation changed. Line numbers match 9b49b8e5.

### 5. Records
- DEV torrent.557: the 14 line tags (1886, 1993, 3927, 4360, 4436, 4569, 4598, 5303, 5388, 5423, 6600, 6683, 6690,
  7768) all carry `[deviation: torrent.557]` in torrent.rs at 59a007d4 (torrent.rs is unchanged in 3a9e8c45). The
  appended text matches the code (public fns to `unsafe fn(*mut)`, re-export unchanged, stop_ptr gone, by-id helpers,
  MOVING first, `stop_mut`/`set_location` for the `&mut` callers with homes RW-19b items 24/28 and S6, the block-local
  `tr_isTorrent`).
- D-9440: accurate (files, helpers, M5c only by G5b, unsafe figures, review S01 LOW-1 applied, note pointer). D-number
  in the COORD 88 range.

### 6. Unsafe (scripts/count-unsafe.sh, read; run on `git archive` copies of `crates/`, no build)
| commit | total | production | tests | rc |
|---|---|---|---|---|
| 9b49b8e5 | 1825 | 1229 | 596 | 0 |
| 3a9e8c45 | 1833 | 1230 | 603 | 0 |
Per file: torrent.rs 193 -> 194; c37 3 -> 4, move_test 15 -> 16, rw15e 13 -> 15, rw18 32 -> 33, rw27 5 -> 6,
torrents_test 16 -> 17; no other file changes. Keyword trace in torrent.rs: removed 6 (stop_ptr caller block, old lock
block, old closure block, stop_ptr fn, its lock and field blocks), added 7 (caller block, `unsafe fn` + lock + field
block of tr_torrentStop, stop_mut lock block, SetLocation `unsafe fn` + session/id block). Stop 6 -> 5 (the second
`stop_now` closure block merged into `stop_by_id`: a move into a helper, booked 0, review r3 L1/L3); SetLocation +2.
Measured Δp +1, booked Δp +2, Δt +7: confirmed, within the design row (+2 / +0..+9). No missing `SAFETY:` note (rc 0).

## Findings

### LOW-1. inout.rs:545: the deviation comment is not in tag form
`// RW-19 S4 (torrent.557): ..` is a free comment, while the other torrent.557 sites outside torrent.rs use the tag
(`peer_mgr.rs:5777 // [deviation: torrent.557] ..`), and the DEVIATIONS row names tr_ioWrite only in its text.
Required change: write it as `// [deviation: torrent.557] RW-19 S4: the \`&mut\` form of tr_torrentStop (..)` and add
`inout.rs` to the row's caller sentence ("Callers ... in this module, peer_mgr and inout.rs (tagged)"). Comment and
record only; may go with S6 or RW-19b.
