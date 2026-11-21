# RW-19b S7d code review (A95, reviewer 95-RS7d, read-only, no builds)

Commits: cc9e0b7c (S7b review F1/F2: comments and records) and 6ef1b6af (S7d + BUG-92). Against: RW-19b-S7-design.md r3
(sec. 2.3 BUG-92, sec. 3 Start/StartNow form and call-line table, sec. 4 row S7d, sec. 5 G24e/B92a/B92b and hygiene N8,
sec. 6 S7d file list), RW-19b-code-review-S7b.md (F1, F2), S7a review N1, RW-19b-S7d-note.md, OWNER D-19050 (form B;
`start_torrents` bool; BUG-92 in S7d; session.rs only 5160-5194).

**Verdict: ACCEPT.** No FIX finding. Two notes (record only, no change asked).

## cc9e0b7c (S7b F1/F2)
- Code diff is comments only: torrent.rs:4805-4806 (deviation text: "public entries carry no session lock" instead of
  "runs on any thread") and :4813-4817 (SAFETY trace extended). No statement changed. Note RW-19b-S7b-note.md: +14
  lines (F1, F2 records).
- F1 trace checked against upstream torrent.cc:665-695 and the port body (torrent.rs:4835-4880 at cc9e0b7c): in the seed
  branch the inlined recheck (`recheck_completeness_queued` + BUG-86 gone check) sets `completeness_` from
  `completion_.status()` before `start_by_id`; start_in_session_thread runs `create_empty_files` (no completion change)
  and then its own recheck, which sees no change and runs no completeness callback; the verify branch only stops/queues.
  The only `done_` observer (upstream peer-mgr.cc:439, on_torrent_done) frees nothing. Trace correct; `false` leaves the
  torrent live.
- F2 status list correct: Start/StartNow -> S7d (closed now), SetFileDLs -> S7e, `stop_mut`/`do_idle_work` -> S8.

## 6ef1b6af soundness
- **tr_torrentStart / tr_torrentStartNow** (torrent.rs:6122, :6148): `pub unsafe fn(tor: *mut tr_torrent)`, `# Safety`
  null or live and unreferenced, may be freed before return; block-local `tr_isTorrent` over `tr_isTorrent_ptr` (null and
  null-session return before any deref); one block writes `start_when_stable_` and reads `(session, id)`; the reborrows
  end with the block; `start_by_id(session, id, ..)` then touches the torrent only through the table. No `&mut
  tr_torrent` is live or protected while the start writes or frees it. Order (check, store, start) = upstream. Closes S7a
  review N1 for Start/StartNow.
- **rpcimpl start_torrents** (rpcimpl.rs:420-448): `start_now: bool` (Q5); `tor` comes from `find_live_torrent(session,
  id)` on the session thread; the `is_running()` reference is a statement temporary; the start block holds no reference;
  after it `tor` is shadowed by a fresh `find_live_torrent(session, id)` (:442) and `continue`s when gone, so the freed
  pointer is never used (the shadow makes the old binding unreachable). torrentStart/torrentStartNow pass false/true.
- **session on_queue_timer** (session.rs:5160-5194): candidates are collected as ids in one block (the `&mut
  (*this).torrents_` place borrow ends with the statement); per id one block: `get(id)` -> `continue` if null ->
  `tr_torrentStartNow(t)` -> `get(id)` again; `if tor.is_null() { continue; }` before the unchanged callback blocks. No
  pointer from before a start is used after it. Ids are never reused (upstream torrents.cc: id = index into `by_id_`,
  removed slots become null), so a re-find cannot hit another torrent.
- **Order for live torrents unchanged**: rpcimpl: same sort (CompareQueuePosition), per torrent start then STARTED
  notify; queue timer: same candidate order (get_next_queued_torrents), per candidate start then callback. Only the UB
  cases differ (gone after start: no notify/callback; gone before start: no start).
- **Upstream verdict confirmed**: rpcimpl.cc:357-358 and :376-377 call the start and then `rpcNotify(STARTED, tor)` on the
  same pointer; session.cc:723-729 iterates raw candidates, `tr_torrentStartNow(tor)` then `queue_start_callback_(this,
  tor, ..)`. Same freed-pointer use. UPSTREAM_BUGS `UB-rpcimpl-start-001` (kind memory, translated-as fixed in port,
  differs only in the UB case) is correct.
- **Deviation recorded with reason**: DEV rpcimpl.510 (rpcimpl.rs:441, marker present) and DEV session.614 (session.rs:5160,
  marker present) state that a gone torrent gets no STARTED notify / queue-start callback and why (start may free it via a
  completeness callback, BUG-86); rpcimpl.510 also states the RPC result stays success. CORRECTION torrent.557 (S7d)
  records the form.
- **Scope**: session.rs has a single hunk (old 5160-5176 -> new 5160-5194); nothing in track B's ranges 2955-2975,
  3715-3725, 4864-4990, 7695-7715, 8290-8360, ~4525-4590. rpcimpl.rs one hunk 418-455; torrent.rs one hunk 6115-6167.
  Start/StartNow have no production caller outside rpcimpl/session (transmission.rs re-exports only; no difftest/daemon
  caller).

## Budget, tests, mutations
- Unsafe (ci-logs/A95-S7d-checks.log): production 1182 -> 1188 (+6: torrent.rs 186 -> 190 = +4, rpcimpl.rs 24 -> 25,
  session.rs 263 -> 264) = design row S7d +6; tests 727 -> 742 (+15: bug86 +3, rw27 +3, rw10 +2, torrents_test +2, rw18
  +1, c37 +1, rw15a +1, rw15b +1, tb17 +1) = design Δt +15.
- Changed existing test lines (diff counted): `torr_mut(tor)` -> raw, 6 (rw15b:94, rw15a:223, bug86:73, tb17:131,
  rw10:193, :416); `torr_mut(p as *mut ..)` -> raw, 3 (rw27:393, :425, :511); c37:202 step closure 1; torrents_test
  orphan 2 (:241, :246); rw18:935 Δ0 1; = 13 call lines, each with one SAFETY line (rw18:935 keeps its own); plus 3
  S7a golden lines (rw18:2247, :2290, :2326) inside existing blocks, Δ0. Matches the note and design (13; bug72:54 not
  touched). No test removed.
- G24e (rw18_regress.rs:2606): snapshot (A downloading, B queued with date_started_ 0, B started after StartNow) =
  (true, true, true); M24e (`bypass_queue = false` in StartNow) killed on tip and stage: `Some((true, true, false))`,
  rc 101.
- B92a/B92b (bug86_regress.rs:783, :824): on the tip under container ASan each aborts with heap-use-after-free READ in the
  client callback (`b92a_rpc` <- rpcNotify <- start_torrents rpcimpl.rs:433; `b92b_queue_start` <- on_queue_timer
  session.rs:5174), freed by tr_torrentRemove <- completeness callback during the start; tip without ASan fails (STARTED 1
  / queue-start 1). Stage under container ASan: 3 passed, no ASan error (LSan only the 6 known gtest::begin
  allocations). Hygiene N8 holds: own counters, every callback reset in the closure, removed torrent only looked up by
  id, ctor freed, asset torrent removed in the closure.
- Filter set before/after: 592 -> 594 passed, 0 failed (the two bug92 tests added).

## DEV id check
- `DEV session.614` and `DEV rpcimpl.510` occur once in 6ef1b6af:DEVIATIONS.md (2327, 2328) and once each as code
  markers. `git show B95g:DEVIATIONS.md`: highest session id is session.613 (BUG-89), highest rpcimpl id rpcimpl.509; no
  session.614 or rpcimpl.510 on B95g, B95-89, B95-H31, B95-H32, B95-H32b, B95-base or port. **No clash.**

## Notes (record only)
- N1: G24e's A is `rw19b_s7_torrent(&fx, "rw19b-g24e", true)` (the rw18 fixture family) instead of the design's
  `zeroTorrentInit(Partial)` (a SessionTest fixture rw18 does not have), and the snapshot has a third guard value (A
  downloading). The note's table shows both and explains the guard but not the fixture swap; equivalent purpose (A holds
  the one download slot, shown by the guard). No change asked.
- N2: bug72_regress.rs:54 keeps `tr_torrentStart(torr_mut(tor))`, compiled through the implicit `&mut` -> `*mut`
  coercion. Sound (the temporary reference is not a parameter and is not used after the call), as the design ruled; the
  same coercion means the compiler will not flag future `&mut` callers of these entries, so reviewers check call text.
