# Code review: BUG-101, BUG-102, F-102a (107-RC102)

Reviewer 107-RC102 (opus, separate code reviewer), COORD 107, cell A106. Read only, nothing built or run.
Object: branch A106-C102, `git log d0e7acab..2193e455` (8 commits). Line numbers are those of 2193e455 unless "base"
(d0e7acab) is named. Inputs: drop design and its review (RD102 M1-M5, S1-S7), BUG-102-note.md, the C102-*.log
evidence, D-19061/D-19062, upstream session.cc, web.cc, rpcimpl.cc, torrent.cc.

## Verdict

**ACCEPT WITH CHANGES (record text only; no code change required).** The code is correct against upstream and the
design, the OWNER's Q1-Q3 conditions hold, the unsafe deltas and SAFETY lines check out, and the tests fail on their
bases for the stated reasons. One MUST: DEV session.621 does not yet carry all three byte-race paths with lines.
The SHOULD items are wording and stale line numbers.

## OWNER rulings

**Q1 (i) lock and blocking: holds.**
- The web_ drop is at session.rs:6522. closeImplPart2 is the save-timer closure made in closeImplPart1
  (session.rs:6427-6431) and takes no lock. Neither Part1 (6349-6432) nor Part2 (6469-6534) takes the session lock.
- Curl-thread calls into session state (record table, rechecked):
  - `complete` -> `WebMediator::run` (web.rs:559-565 -> session.rs:4066-4076) -> `SessionLoops::run`
    (session_thread.rs:854-873). Off the session thread this is a `push` under the registry lock: VecDeque push plus
    `activate`, never a wait (session_thread.rs:786-793).
  - `clamp` takes the session RecursiveMutex, which the session thread does not hold across the join.
  - `now()` reads no state.
- The record lists every call. The condition "BUG-103/RW-19d must not lock closeImplPart1/2" is in DEV session.621
  and in the SAFETY line at session.rs:6517-6521.

**Q1 (ii) closer's wait: holds, and the limit is stated.**
- `closed_future.wait()` (session.rs:6589) is unbounded, as it was before and as in upstream. What bounds close time
  is still Part2's deadline plus at most one curl turn (web.rs:615-631, 648-655) plus the late done functions.
- The remaining limit is stated plainly in the note, in DEV session.621 and in the SAFETY at session.rs:6596-6599:
  work that a late client callback queues behind the guard can run during the member drops.
- I checked that this limit is complete: no internal poster is left after Part1.
  - Part1 drops every session-thread timer (utp, save, queue, now: 6355-6359), the verifier (which joins its thread),
    rpc_server_, dht_, lpd_, port_forwarding_ and every torrent, and sets cache to None.
  - Part2 drops announcer_, announcer_udp_, peer_mgr_, udp_core_, web_ and ip_cache_.
  - The only internal path to new session-thread work was a torrent created in the close window, and F-102a closes
    it.
  - The limit text is honest and complete.

**Q1 (iii) normal close time: the argument is correct.**
- On the normal exit, Part2's tail runs only when `is_idle()` holds (6475).
- A curl thread whose last task has completed goes back to the loop top. There `deadline_exists() && is_idle()`
  breaks (web.rs:629-630) with no `multi.wait`. An idle curl thread in `wait_timeout_while` is woken by
  startShutdown's notify (web.rs:801).
- So the join is immediate. It is the same join the closer did before, now on the session thread.
- The gate evidence is named in the note: close 300 with 0 lost plus before/after duration, daemon loops 390/0,
  signal parity, and GRPC session_close rows.

**Q2 H1 is cfg(test) only: holds.**
- The module is at session.rs:6607 and the call at 6592-6593, both under `#[cfg(test)]`.
- C102-H1-absent.log shows 0 `close_hooks`/`CLOSE_HOOKS` symbols in the non-test rlib and in transmission-daemon,
  with positive controls, and 21 in the test executable.
- The hook runs outside its mutex, removes its entry when taken, and send errors are ignored (RD102 S7 met).

**Q3 F-102a: holds.**
- `tr_torrentNew` returns null before `steal_metainfo` once `is_closing_` is set (torrent.rs:5332-5342). That covers
  both rpcimpl.rs:1421 (onMetadataFetched -> add_torrent_impl) and client callbacks.
- It is its own commit pair: test 5c001c76, fix 1d902897.
- The upstream comparison is in the note and in the UPSTREAM row UB-torrent-002:
  - torrent.cc:1067-1071 has no closing check;
  - torrent.cc:1029 dereferences the reset `announcer_`.
- The test asserts no torrent at H1, no re-raised panic, an rpc error, and no `torrent_added`.

**DEV ids: as ruled.** session.619 (BUG-101), session.621 (BUG-102), session.622 (F-102a).

**"real byte race": partial.** See M1.

## Correctness against upstream

- **Order.** Upstream ~tr_session (session.cc:1533) runs ~tr_web on the closer (web.cc:227-231) while late done
  functions run concurrently with the member destructors. The port runs them before any member drop.
  - The done functions now see the state they saw on base, since they already ran after Part2's tail there:
    announcer_, announcer_udp_, peer_mgr_, udp_core_ and ip_cache_ are gone; settings_, blocklists_ and torrents_ are
    live.
  - The one new change is `web_ == None`, which matches upstream's `if (web_)` guard on fetch (session.rs:2757).
- **FIFO.** `queue_session_thread` (session.rs:1591-1595) and the curl thread's `run` share the same work_queue_
  (push_back, then `mem::take` and in-order run, session_thread.rs:639-657). The curl thread posts only before its
  join returns. So every curl-posted done function precedes the guard.
- **web_ readers after the take.** The only other readers are 6416 (Part1, earlier) and 6475 (Part2's idle test,
  which is not reached again because the save timer is taken at 6490). 2757 is `if let Some`. Nothing can
  `expect("web_")` late.
- **Panic path.** If a late function unwinds, on_work_available drops the rest of the swapped Vec, the guard
  included, so the promise is set. Later frames do not touch session members. The panic is re-raised at
  session_thread_'s join (T5; the T5 mutation hangs, as C102-bug102-T5-mutation.log shows).
- **BUG-101.** The only caller of the constructor is session.rs:4554. tr_sessionClose's `Box::from_raw`
  (session.rs:6600) reclaims the constructor's own `Box::into_raw` pointer once. The lock warning reads two fields by
  place (8266-8268).
- **F-102a and the daemon.** The daemon's watch-dir add (daemon.rs:326-359) runs on the daemon's main loop, which is
  the closer's thread and is blocked in tr_sessionClose. So the new `is_closing_` read does not race on that path.

## Error choice (F-102a)

On this path upstream either:
- adds the torrent and answers SUCCESS with `torrent_added` (between Part1 and Part2's tail; the torrent leaks); or
- dereferences null (after the tail).

There is no upstream reply to copy. CORRUPT_TORRENT is upstream's own answer for "tr_torrentNew null, no duplicate"
(rpcimpl.cc:1651-1657, the same in rpcimpl.rs:1421-1425). It adds no new string, and it reaches only
`tr_rpc_request_exec` callers, because the rpc server is gone since Part1 (session.rs:6360). The text ("invalid or
corrupt") is inaccurate for a valid file. That is acceptable, and the DEV row says so implicitly. Accepted.

## SAFETY, `//|`, unsafe

- **`//|` lines.** Not one `//|` line was added or removed in the diff (grep `^[+-]\s*//\|`: no hits).
  C102-line-check.log: rc 0.
- **SAFETY placement.** Every new `unsafe` has its SAFETY line directly above:
  - session.rs:6517-6522, 6532-6533, 6537-6539, 6596-6600, 8264-8266;
  - torrent.rs:5337-5340;
  - the test file: 11/11 (count-unsafe).
- **SAFETY content.** All are true, with two imprecise wordings (S2, S4).
- **Unsafe deltas (D-685)** match the per-commit counts in C102-count-unsafe.log:
  - BUG-101 -1 (Box::from_raw);
  - BUG-102 +2 (web_.take, queue; set_value moved into Drop, booked 0);
  - F-102a +1;
  - H1 0.
  - The diff confirms it: 2 removed, 5 added in production.

## Tests

- **Base failures are deterministic and for the stated reason.**
  - BUG-101: fails on base on the return type (C102-bug101-base-fail.log).
  - T3: fails on base deterministically. On base, `done` is posted only inside web_'s drop, after H1. Log:
    "started dropping the members while a late done function ran".
  - T4: heap-use-after-free under ASan on base, at web.rs:741 from session.rs:2759.
  - T5: passes on base and fails on its mutation. That is stated honestly.
  - F-102a: fails on the BUG-102 head with "a torrent was added after the close began", Some(1) vs Some(0).
- **Fixed paths are deterministic.**
  - In T3/T4, H1 cannot fire before the guard.
  - In F-102a, the server is released only after `is_closing_` is set. Both orders of the late done function against
    Part2's tail pass, as stated.
- **Runs.** 20/20 repeat runs pass (C102-repeat.log).
- **No existing test was changed.** The only edit outside the new file is one `pub mod` line in tests/mod.rs.
- **ASan.** bug99_regress and bug102_regress report rc=1 "LEAK-EXIT+LEAK(harness)" with `asan rc=0` (C102-asan.log).
  That is the same classification as BUG-99's accepted runs. The cell gate's full ASan decides.

## MUST

- **M1 (OWNER ruling "real byte race" with the three paths and lines)**: DEVIATIONS.md, DEV session.621.
  - The row names the real byte race with lines for path 1 (rpcimpl.rs:1403 -> session.rs 7251/7257/7261 vs 6569)
    and path 3 (session.rs:2757).
  - Path 2 (the torrent add by URL: rpcimpl.rs:1421 -> tr_torrentNew -> `torrents_` write and torrent.rs:5173 unwrap,
    against the same 6569 drop) appears there only by name, without lines.
  - BUG-102-note.md "The real byte race" has all three with lines. Add path 2's lines to the DEV row, or name the
    note's section in the row, so that the entry itself carries all three.

## SHOULD

- **S1** DEVIATIONS.md DEV session.619 line column "4554, 8066, 8209, 8217". These are the lines of 61725e86. At head
  (after BUG-102 moved the file) they are 4554, 8123, 8266, 8274. Today's 8066/8209/8217 point at unrelated `//|` and
  deviation lines. Refresh them to the head before integration.
- **S2** session.rs:6518 SAFETY: "the curl thread holds only its Arc of the web's shared state" overstates. During the
  join it also reads `web_mediator_` through its MediatorRef (web.rs:561) and `torrents_` in clamp under the session
  lock. The conclusion holds, because neither is the `web_` field or the tr_web Box. Reword to "holds no reference into
  web_ or its Box (its Arc of the shared state; the mediator reads web_mediator_ and, in clamp, torrents_)".
- **S3** DEV id carry (RD102 M4). The COORD ruled session.619 for BUG-101, but A106-D19d
  docs/audit/batches/A106/RW-19d-design.md:145, 195 and 323 still claim session.619. RW-19d must be renumbered before
  it is coded.
- **S4** bug102_regress.rs:286-287 (test SAFETY in `release_when_closing`) says "this closure runs before
  closeImplPart2". The closure that sees `is_closing_` runs after Part1. Its order against Part2's 50 ms timer is
  likely but not enforced. The read stays safe either way, because the closure is queued before the guard. Say that
  instead.
- **S5** Hang-loop row C102-hang-row.txt `15|8`: check it against an ASan pass time before the OWNER adds it. C102-asan.log
  has no duration. The handover already flags this.

## Addendum (closed-flag, A106-D102b)

COORD 107 asked for a review of `docs/audit/batches/A106/BUG-102-closed-flag-addendum.md` on A106-D102b. At the time
of this review A106-D102b points at 2193e455 and the file does not exist there. **Not reviewed: not committed.** It
needs its own review, covering (a) no new unsafe, (b) no in-tree waiter hangs on a refused post, (c) the normal path
is unchanged, and where a refused closure's captures are dropped.
