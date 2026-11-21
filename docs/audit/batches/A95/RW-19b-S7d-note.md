# RW-19b S7d + BUG-92 (A95, coder 95-S7d)

Design: `RW-19b-S7-design.md` r3 (accepted by `RW-19b-S7-design-review-r3.md`), sec. 1 K1/K2/K10, sec. 2 row 11, sec. 2.3
(BUG-92), sec. 3 (Start/StartNow body, call-line table, changed-line form; Q5 `start_torrents` bool), sec. 4 row S7d, sec. 5
G24e and B92a/B92b (hygiene N8), sec. 6 S7d list. OWNER rulings D-19050 (form B; Q5 bool +1; Q6 BUG-92 in S7d, 0 extra).
Base cc9e0b7c (A95-RW = S7a + S7b + S7c + review commits + the S7b review F1/F2 record commit). Files, all inside the S7d
list (re-located by content): `torrent.rs` (tr_torrentStart, tr_torrentStartNow), `session.rs` (on_queue_timer, only the
lines of the old 5160-5176 hunk; nothing else in session.rs), `rpcimpl.rs` (start_torrents and its two callers, 419-442),
the Start/StartNow call lines of 9 test files (bug72_regress.rs:54 not touched), `tests/bug86_regress.rs` (B92a/B92b
appended), `tests/rw18_regress.rs` (G24e appended); records DEVIATIONS.md, UPSTREAM_BUGS.md.
`scripts/dev.sh cargo check --workspace --tests` rc 0, no warning (no Start/StartNow caller outside libtransmission; difftest and the daemon have none).

## Forms (lines of this commit)
- **tr_torrentStart** (torrent.rs:6122) and **tr_torrentStartNow** (:6148): `pub unsafe fn(tor: *mut tr_torrent)`, `# Safety`
  null or live and unreferenced, may be freed before return (the tr_torrentStop / tr_torrentRemove form). Block-local
  `tr_isTorrent(*const tr_torrent)` over `tr_isTorrent_ptr` keeps the logged `tr_isTorrent(tor)` text (the null-session
  orphan of torrents_test still logs once per call); one block `let (session, id) = unsafe { (*tor).start_when_stable_ =
  true; ((*tor).session, (*tor).id()) };` (design sec. 3), then `tr_torrent::start_by_id(session, id, false|true, None)`.
  Order of effects unchanged: tr_isTorrent test, `start_when_stable_` store, start.
- **rpcimpl.rs start_torrents** (:420, RS-06a helper): `start_fn: fn(&mut tr_torrent)` -> `start_now: bool` (Q5); one block
  `unsafe { if start_now { tr_torrentStartNow(tor) } else { tr_torrentStart(tor) } }` on the pointer `find_live_torrent`
  returned; then **BUG-92**: `let Some(tor) = find_live_torrent(session, id) else { continue; };` before the unchanged
  STARTED `rpcNotify`. torrentStart / torrentStartNow pass `false` / `true`.
- **session.rs on_queue_timer** (:5160-5194, was 5160-5176; the hunk grows by 16 lines, nothing outside it changed): the candidate block (was the `&mut (*this).torrents_` place borrow inside the
  `for` header) is one block that builds the id list (`get_next_queued_torrents(..).iter().map(|&t| (*t).id())
  .collect::<Vec<_>>()`); per id one block `{ let t = (*this).torrents_.get(id); if t.is_null() { continue; }
  tr_torrentStartNow(t); (*this).torrents_.get(id) }`, then `if tor.is_null() { continue; }` before the unchanged callback
  blocks (design sec. 2.3). `torrent_from_ptr_mut` is no longer used there (still used at :6098).

## SAFETY reasoning
- Start/StartNow: contract (`# Safety`); after `tr_isTorrent` passed, `tor` is a live torrent with a session; the two
  reborrows end with the block, so nothing of the caller's is live when start_by_id writes the torrent through the session
  table and run_for_torrent runs start_in_session_thread inline, which may free it (K1, BUG-86). Closes S7a review N1 for
  Start/StartNow: no `&mut tr_torrent` parameter is protected while the torrent is written through the table (F9).
- rpcimpl: `tor` is the table pointer `find_live_torrent` returned on this (session) thread a moment before; no reference
  to it is live; after the start it is only looked up again by id.
- on_queue_timer: `this` is the live session on its thread (existing contract); the table pointers are live when looked up
  and none is referenced across tr_torrentStartNow; the second lookup decides whether the callback gets the torrent.
- Remaining N1 paths (unchanged by S7d): tr_torrentSetFileDLs -> S7e; `stop_mut` (inout.rs) and `do_idle_work` -> S8.

## BUG-92 and upstream (verdict: upstream has the same freed-pointer use)
Upstream rpcimpl.cc:357-358 (torrentStart) and :376-377 (torrentStartNow) call tr_torrentStart(tor) / tr_torrentStartNow(tor)
and then `session->rpcNotify(TR_RPC_TORRENT_STARTED, tor)`; session.cc:723-729 (on_queue_timer) iterates the raw candidate
pointers, calls tr_torrentStartNow(tor) and then `queue_start_callback_(this, tor, ..)`. On the session thread
run_in_session_thread runs at once (session-thread.cc:214-222), start_in_session_thread's recheck_completeness
(torrent.cc:676) runs the completeness callback, and a callback that calls tr_torrentRemove frees the torrent
(tr_torrentRemove -> run_in_session_thread inline, torrent.cc:780-789), so upstream passes the freed pointer to the client
callback (and keeps later queue candidates that an earlier callback may have freed). Records: UPSTREAM_BUGS
`UB-rpcimpl-start-001`, DEVIATIONS `DEV rpcimpl.510` (rpcimpl.rs:441) and `DEV session.614` (session.rs:5160; session.613 is
taken by track B's BUG-89 branch), plus `CORRECTION torrent.557` (S7d). Behaviour change, only in the UB case: a client
gets no STARTED notify / queue-start callback for a torrent its own completeness callback removed during the start.

## Goldens and regression tests
Hygiene (N8): own static counters per test; every session callback set in a closure (completeness, rpc, queue-start) is
reset to None in the same closure; queue settings live in the test's own fixture session; a removed torrent is only looked
up by id; the ctor is freed; the asset torrent (ubuntu-20.04.4-desktop-amd64.iso.torrent, trackers on the public
internet) is removed inside the same session-thread closure that started it, so no announce can run for it (the announcer
upkeep runs on the session thread; `removeTorrent` sends no stop for a tier with no successful announce).
| test | file:line | steps (one session-thread closure, one `unsafe` block) | expected |
|---|---|---|---|
| G24e `rw19b_start_now_bypasses_full_queue_inline` | rw18_regress.rs:2606 | download queue on, size 1; A = `rw19b_s7_torrent(.., corrupt_a)` (TR_LEECH), `tr_torrentStart(A)`; B = asset metainfo, paused, polled until stopped; `tr_torrentStart(B)` -> (DOWNLOAD_WAIT, `date_started_` 0); `tr_torrentStartNow(B)` -> `date_started_ != 0`; B removed | (A downloading, queued, started) = (true, true, true) |
| B92a `bug92_rpc_start_completeness_removes_no_started_notify` | bug86_regress.rs:783 | Complete fixture, `completeness_ = TR_LEECH`, removing completeness callback, rpc callback (counts STARTED, reads `tr_torrentId(torr(tor))`), rpc `torrent_start` | (STARTED, completeness hits, gone) = (0, 1, true) |
| B92b `bug92_queue_start_completeness_removes_no_callback` | bug86_regress.rs:824 | queue on, size 1; C = asset torrent (polled stopped) `tr_torrentStartNow(C)` holds the slot; fixture `completeness_ = TR_LEECH`, `tr_torrentStart` -> DOWNLOAD_WAIT; `tr_torrentStop(C)`; removing completeness callback, queue-start callback (reads `tr_torrentId`, counts); `tr_session::on_queue_timer`; C removed | (C downloading, queued, completeness hits, queue-start hits, gone) = (true, true, 1, 0, true) |
G24e adds the guard "A downloading" to the design's (true, true) snapshot (it shows the slot is held).

## Mutations and ASan (`ci-logs/A95-S7d-mutations.log`; Linux dev container)
| run | tree | mutation | result |
|---|---|---|---|
| M24e | tip | tr_torrentStartNow: `start_by_id(.., true, ..)` -> `false` | killed: G24e `Some((true, true, false))`, rc 101 |
| M24e | S7d | the same in the raw tr_torrentStartNow | killed: G24e `Some((true, true, false))`, rc 101 |
| B92a | tip (no fix), ASan | - | killed: heap-use-after-free, READ in `b92a_rpc` (`tr_torrentId`) <- rpcNotify <- start_torrents rpcimpl.rs:433 <- torrentStart; freed by freeTorrent <- tr_torrentRemove <- `b92a_completeness` <- onTorrentCompletenessChanged (session.rs:2622) during the start |
| B92b | tip (no fix), ASan | - | killed: heap-use-after-free, READ in `b92b_queue_start` <- on_queue_timer session.rs:5174 |
| B92a/B92b | tip, no ASan | - | fail: STARTED 1 / queue-start hits 1 (the callback got the freed torrent) |
Stage, container ASan (`scripts/asan.sh`'s flags, `target/s7scratch/asan1.sh bug92 rw19b_start_now`): 3 passed, no ASan
error; LeakSanitizer reports only the 6 allocations of `shim::gtest::begin` (gtest.rs:640-642, harness class, as in S7a and
S7b; script rc 1 from LSan only). G24e alone under ASan: rc 0. The tip ASan run aborts at the first error, so B92a and B92b
ran separately there.

## Tests
`scripts/dev.sh cargo test -p libtransmission --lib -- rw15 rw18 rw19 rw22 rw27 peer_mgr session torrent blocklist cache
inout move c37 tb17 bug86 torrents bug01 rw10 rw20 c30 c40 rename announcer rpc rs06 rs07b magnet peer_msgs handshake bug72
queue` (the S7b set, which holds the design's S7d filters and the task's, plus `bug72 queue`; `rw19b` is inside `rw19`):
- before (cc9e0b7c + G24e; B92a/B92b skipped with `--skip bug92`, they fail on the tip by design): `test result: ok. 592
  passed; 0 failed; 3 ignored; 0 measured; 1336 filtered out` (`ci-logs/A95-S7d-before.log`).
- after (this commit): `test result: ok. 594 passed; 0 failed; 3 ignored; 0 measured; 1334 filtered out`
  (`ci-logs/A95-S7d-after.log`). Sorted name lists: 595 -> 597, identical apart from the two new bug92 tests.

## Checks
`cargo fmt --all --check` rc 0 (`ci-logs/A95-S7d-fmt.log`; two rustfmt wraps of the B92 callback-setter lines, applied by
hand); `python3 -I tools/devcheck/devcheck.py <worktree>` rc 0 (`checked 1881 DEV rows, 295 WITHDRAWN, active 1586,
findings 0`); line-check torrent.rs OK (2 sections, 4171 lines), session.rs OK (2 sections, 3830 lines): every `//|` line
kept; `scripts/count-unsafe.sh` rc 0. Output: `ci-logs/A95-S7d-checks.log`.

## Unsafe (scripts/count-unsafe.sh, cc9e0b7c -> this commit; tests = crates/*/src/tests/**)
- torrent.rs 186 -> 190: tr_torrentStart `unsafe fn` + block +2, tr_torrentStartNow +2. rpcimpl.rs 24 -> 25 (the start
  block). session.rs 263 -> 264 (the candidate block now builds ids; the per-id lookup/start block +1; the BUG-92 re-finds
  are inside it, 0 extra).
- Production 1182 -> 1188: **+6 measured, +6 booked** (design S7d row: Start/StartNow +4, session.rs +1, rpcimpl +1, BUG-92 0).
- Tests 727 -> 742 (+15, design Δt +15): bug86_regress.rs 29 -> 32 (:73 call line, B92a, B92b), rw18_regress.rs 81 -> 82
  (G24e; :935 Δ0), rw27 9 -> 12, rw10 2 -> 4, torrents_test 20 -> 22, c37 5 -> 6, rw15a 10 -> 11, rw15b 4 -> 5, tb17 12 ->
  13. TOTAL 1909 -> 1930 (SAFETY 1966 -> 1987).

## Changed lines of existing tests (D-697), by pattern (line numbers of cc9e0b7c)
Reason for all: tr_torrentStart / tr_torrentStartNow take `*mut tr_torrent` (`pub unsafe fn`, design sec. 3); same torrent,
same call, same thread; each changed call gets one `// SAFETY:` line above (sec. 3 form).
| pattern | files:lines | count |
|---|---|---|
| `tr_torrentStart(torr_mut(tor));` -> `// SAFETY: tor is the live fixture torrent ..` + `unsafe { tr_torrentStart(tor) };` | rw15b_regress.rs:94, rw15a_regress.rs:223, bug86_regress.rs:73, tb17_regress.rs:131, rw10_webseed_golden.rs:193, :416 | 6 |
| `tr_torrentStart(torr_mut(p as *mut tr_torrent))` -> SAFETY + `unsafe { tr_torrentStart(p as *mut tr_torrent) }` | rw27_regress.rs:393, :425, :511 | 3 |
| `steps(Box::new(\|t\| tr_torrentStart(torr_mut(t))));` -> SAFETY (the Stop/Remove steps' text) + `steps(Box::new(\|t\| unsafe { tr_torrentStart(t) }));` | c37_regress.rs:202 | 1 |
| `tr_torrentStart(&mut orphan);` / `tr_torrentStartNow(&mut orphan);` -> SAFETY (the SetLocation/SetDownloadDir lines' text) + `unsafe { f(&mut *orphan as *mut tr_torrent) };` | torrents_test.rs:241, :246 | 2 |
| `crate::torrent::tr_torrentStart(unsafe { &mut *tor });` -> `unsafe { crate::torrent::tr_torrentStart(tor) };` (its SAFETY line kept, Δ0) | rw18_regress.rs:935 | 1 |
| S7a goldens: `crate::torrent::tr_torrentStart(&mut *t);` -> `crate::torrent::tr_torrentStart(t);` inside the closures' existing block (design sec. 5: the entry call changes text at its sub-stage, Δ0) | rw18_regress.rs:2247 (G24a), :2290 (G24k), :2326 (G24h) | 3 |
Total: 13 call lines of sec. 3 (12 with +1 unsafe, rw18:935 Δ0) + 3 golden lines (Δ0). Not touched: bug72_regress.rs:54 (in an
`unsafe` block; `torr_mut(tor)` coerces to `*mut`). New tests' own lines (G24e, B92a/B92b) were written with the tip's `&mut
*x` argument and run on the tip in that form; at this stage they pass the raw pointer (Δ0). No test removed.
