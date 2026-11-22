# BUG-94 S10 note (A98, worker 98-25 opus)

Base: A98-RW eb82a3f9 (C97-U d88ae31f + BUG-91 + S9 + S8a-S8c). Inputs: `BUG-94-S10-design.md`, `BUG-94-S10-design-review.md`
(F1-F9), OWNER ruling D-10404. Commits: tests 327f2b7b, code 5e37df57, this note (next commit).

## What changed
- `webseed.rs` `on_data_received` (curl thread): keeps the session lock, the task-liveness check (UB-webseed-001 anchor
  kept) and the bandwidth booking; the `ClientGotPieceData` publish and `got_data` no longer run there. They go to the
  session thread as one item, `run_steps(core, [Publish(GotPieceData(n)), GotData])`, upstream's order, FIFO ahead of the
  task's done function (same queue, same curl thread). The event is built inside the closure, so the closure owns an
  `Arc<Core>` and a `usize` only (no new `unsafe impl Send`). Anchors `// [deviation: webseed.015]` and
  `// [upstream-bug: UB-peer_mgr-001]` on the hand-off.
- New private safe helper `Core::run_in_session_thread(&self, f: impl FnOnce() + Send + 'static)` holds the one `unsafe`
  call to `tr_session::run_in_session_thread`; `run_steps`' `Step::Block` arm (whose own `unsafe` block it replaces) and
  `on_data_received` use it. Its SAFETY names both threads (review F3): session thread for `run_steps`; curl thread for
  `on_data_received`, joined when the session's `web_` drops, before `session_thread_` and before the session is freed.
- Text only: the `tr_peer_callback_webseed` doc (every event on the session thread), `Shared` doc (the curl thread no
  longer touches the limiter), `RootCell::get`/`get_mut` SAFETY (curl-thread GotPieceData clause dropped), `Drop`'s
  BUG-72 comment, `on_data_received` doc (F1 wording: the data callback forms no reference to the webseed, the torrent
  or the session's counters; F6 lock-order and cost lines).
- No change in peer_mgr.rs, session.rs, torrent.rs, web.rs, session_thread.rs.

## Form: Q1h (Δp 0)
Taken per D-10404. Sound: the helper's precondition (the session and its `session_thread_` are live) holds for every
`Core` method call, the same invariant `Step::Fetch`/`Step::CacheWrite` already use with `core.session`; `Core` is
private and built only by `tr_webseed_impl::new` (production) and the unit tests' `test_core`. S8a's `Step`/`run_steps`
shape is kept (no step kind added; only the `Block` arm calls the helper instead of its own block). The queued item is a
top-level queue item: no `on_block` borrow, `CacheWrite` step or `RootCell` borrow is live when it runs (P8 unaffected).

**Deviation from the design (test support, 0 unsafe):** the helper has a `#[cfg(test)]` branch, "`session == 0` -> run
`f` inline". The design missed that two existing unit tests in `webseed.rs` (`rw10_slab_tests::
data_received_races_with_task_insert_and_remove_on_the_session_thread`, `ub_webseed_001_data_received_checks_liveness_
under_the_session_lock`) call `on_data_received` on a `test_core()` with `session: 0` and assert the limiter reset
synchronously. Without the branch they would dereference a null session. With it, no line of either test changes and
both keep asserting what they did (liveness gates `got_data`; a stopped task books nothing). Production never has
`session == 0`; the branch is not compiled there.

## R3 (WebMediator::clamp whole-torrent `&mut` on the curl thread): not fixed, goes to A91 RS-04
The only 0-unsafe shared-receiver forms are `(*tor).bandwidth__2().clamp(..)` (`&tr_torrent`, whole torrent) or the place
`(*tor).bandwidth_.clamp(..)` (`&tr_bandwidth`, the field only). Neither is sound under Stacked Borrows: the session
thread forms `&mut` over the same bytes while the curl thread reads them — whole-torrent `&mut` (`save_resume_file`,
RPC setters) and `tor.bandwidth()` -> `&mut tr_bandwidth` for `set_limited`/`set_desired_speed`/`honor_parent_limits`
(their `&mut self` retags the field even though the state behind it is mutex-protected). A foreign read through the
curl thread's tag pops the session thread's Unique on those bytes (UB if it is protected or used again). Under Tree
Borrows the place form would be clean (no write to the field's `Arc` bytes after construction), but a fix that holds
under one model only is not the fix the ruling asks for. An atomic read needs new state (e.g. a per-torrent `Arc` of
the node handed to the mediator) and API outside S10's files. No deterministic test can show either (Miri cannot run the
curl/libevent path). So R3 stays open for A91 RS-04, fix idea: the session-rework cross-thread handle, or `tr_bandwidth`
setters on `&self` (the node is already mutex-protected) plus the place read.
R1 (the hand-off's `&mut (*session).session_thread_` / `&mut tr_session_thread_impl` from the curl thread, review F8)
stays with RW-31f, unfixed; S10 adds one caller per write callback.

## Tests (written first, committed in 327f2b7b before the code)
| test | file | base eb82a3f9 | S10 |
|---|---|---|---|
| R94a `bug94WebseedPieceDataIsPublishedOnTheSessionThread` | tests/bug72_regress.rs (append) | **FAILED** `[(2, 1, ThreadId(6))]` != `[(2, 1, ThreadId(3))]` (probe thread) | ok |
| G94b `rw10WebseedPieceDataPrecedesEveryBlockOfItsTask` | tests/rw10_webseed_golden.rs (append) | ok | ok |
| G94c `bug94SwarmWebseedCountsDownloadedBytes` | tests/rw10_webseed_golden.rs (append) | ok, (true, (65536, 65536, true)) as designed | ok |
- R94a records only `ClientGotPieceData` (F4); G94b asserts on the index where the running Piece sum reaches 32768 (F9).
  G94c reads d0 in its own closure, then starts the torrent with S9's `ws_start` (paused before, so nothing is counted
  before d0); no new test unsafe.
- No existing test line changed. bug72 passes unchanged; its window (curl-thread publish racing `Drop`) no longer exists
  (the probe queues; the slow callback runs on the session thread before the queued drop); R94a is the regression for
  the curl-thread publish (D-697: nothing removed or weakened).
- Logs: `ci-logs/A98-S10-tests-base.log` (rc 101: R94a fails, G94b/G94c ok), `ci-logs/A98-S10-tests.log` (rc 0).

## Runs (container `rusty-transmission/dev:latest`, names swa-98-25-*, `CARGO_TARGET_DIR=/w/target/linux`)
- `cargo test -p libtransmission --lib -- webseed rw10 bug72 rw19b ub_webseed peer_mgr torrent cache bug91 --skip
  miri_control`: **220 passed, 0 failed** (rc 0, 0 warnings), `ci-logs/A98-S10-tests.log`.
- Miri MS9a `MIRI_ONLY=rw19b_s9_miri scripts/miri.sh rw10_webseed_golden` (Stacked Borrows): **2 clean, 0 failing**,
  rc 0, `ci-logs/A98-S10-miri.log`.
- `cargo fmt --all --check` (host): rc 0, `ci-logs/A98-S10-fmt.log`.

## Mutations (`ci-logs/A98-S10-mutations.log`, script in the container, each reverted from a copy; "restored" checked)
| id | mutation | result |
|---|---|---|
| M94a | hand-off replaced by a direct `run_steps` on the curl thread | **killed** (R94a: wrong thread id) |
| M94b / M94d | closure runs only `Step::GotData` | **killed** (R94a `[]`; G94c (0, 0, false); G94b no Piece) |
| M94c | `n_bytes` summed in `Shared`, one `GotPieceData(sum)` published after the done function's steps | **killed** (G94b order assert; R94a `[]`) |
| M94e | `on_client_got_piece_data` body removed (peer_mgr.rs) | **killed** (G94c (0, 0, false)) |
| M94f | closure runs only `Step::Publish` | **killed** by `rw10_slab_tests::data_received_races_with_task_insert_and_remove_on_the_session_thread` (asserts the limiter reset through the inline branch, which runs the same closure as the queued path); rerun with the filter including `rw10_slab_tests`, `ci-logs/A98-S10-mutations.log` (the first run's filter held only the three new tests and missed it; code review A1) |
| M94g | `GotData` before `Publish` | survives: equivalent (disjoint state on one thread; the callback never reads the limiter) |
- M94c' (base-only variant of M94c) was not run: G94b passes on the base and M94c kills the same shape on S10.
- No crash was simulated; no run aborted.

## Unsafe (`scripts/count-unsafe.sh`, `ci-logs/A98-S10-unsafe.txt`)
- Production **1160 -> 1160 (0)**: webseed.rs 13 -> 13 (Step::Block's block moved into the helper).
- Tests **786 -> 789 (+3)**: bug72_regress.rs 3 -> 6 (R94a: `unsafe impl Send for SendBox94`, two
  `run_in_session_thread` calls); rw10_webseed_golden.rs 6 -> 6.

## Paperwork texts (for the COORD)
**DEV webseed.015** (p6-fix; webseed.rs `on_data_received`; upstream webseed.cc:250-257, :415-416):
"deliberate deviation (BUG-94): the ClientGotPieceData event and `connection_limiter.got_data()` run on the session
thread (`Core::run_in_session_thread` from the curl thread's data callback), in upstream's order; upstream runs them on
the curl thread under the session mutex, where the swarm's handler writes torrent and session counters that the session
thread accesses without that mutex (UB-peer_mgr-001). The bandwidth booking stays on the curl thread. The effects reach
the session thread in the same order, ahead of the task's done function (one FIFO queue). The counters move at the
session thread's next queue turn, so they can land after a session-thread step that followed the arrival (for example a
stop's resume save); the dirty mark set then keeps them for the next save. A chunk whose queue item runs after the
webseed was freed is not counted."

**CORRECTION webseed.010**: "the lock in `on_data_received` covers the liveness check, the bandwidth booking and the
hand-off; the publish no longer runs under it on the curl thread (BUG-94)."

**CORRECTION webseed.013** (BUG-72): "the curl thread no longer publishes (BUG-94); `Drop`'s lock still orders it against
the liveness check, the bandwidth booking and the hand-off. The bug72 test is kept unchanged."

**UPSTREAM_BUGS** (append):
```
## UB-peer_mgr-001
- upstream: libtransmission/peer-mgr.cc:924
- rust: crates/libtransmission/src/webseed.rs   (anchor: `// [upstream-bug: UB-peer_mgr-001]`)
- kind: race
- what: a webseed's data callback runs on the curl thread (webseed.cc:408-416) and publishes ClientGotPieceData; peer_callback_webseed (peer-mgr.cc:869-873) then writes tor->bytes_downloaded_, tor->date_active_/date_changed_/is_dirty_ and the session stats (peer-mgr.cc:922-927) under the session mutex. Also connection_limiter.got_data() runs there, against slots_available() in on_idle on the session thread (plain fields).
- why-bug: the session thread reads and writes the same fields without that mutex (tr_session::on_save_timer session.cc:738-751 -> save_resume_file torrent.cc:1730-1740, stats().save_if_dirty(); count_queue_free_slots session.cc:691 -> idle_seconds), so the accesses race; a dirty mark set by the curl thread can be lost by set_dirty(false).
- translated-as: not faithful: the event and got_data run on the session thread (DEV webseed.015)
- status: fixed in port (BUG-94, S10)
```
**UPSTREAM_BUGS.md BUG-72 note** (~:1088, "calls `publish(this)` from the curl thread"): append "(port: no longer, since
BUG-94 S10; the publish runs on the session thread)".

**PLAN**: BUG-94 closes with S10; S9 review F3's residual (UNS-06b follow-up for the GotPieceData torrent/session
writes) closes with it. Open: R1 -> RW-31f (recorded), R3 -> A91 RS-04 (above).

## For the code review
- `on_data_received` has no `publish`/`got_data` left on the curl thread; liveness check and booking under the lock.
- Helper SAFETY true for both callers; the `#[cfg(test)]` inline branch is the only test-only path **this change adds** to production code.
- P10 (inline test mediator) unchanged as a documented precondition (R2).
