# RW-31e session_close fix A: review 1 (opus reviewer, COORD 87, cell C87)

Commit reviewed: 8aa11a79 on C87g (base 96c3c8ae). Ruling: D-19041 (fix A with conditions), D-19029 (6).
Read: RULEBOOK-OPS.md, D-19041, D-19029, RW-31e-session-close-analysis.md, gr-C87-fixA-before.log, gr-C87-fixA-after.log,
C87-sigparity-fixA.log, RW-31e-test-changes.md ("session_close fix"), RW-31e-fixer-note.md, `git show 8aa11a79`.
The cross-thread drop review is not part of this review. Nothing was built or run.

## Verdict: ACCEPT (code and tests)

Before the unit can close, one D-19041 evidence condition is still open (section 7, O-1). Some records are not complete
(section 7, R-1 to R-3). None of these needs a code change.

## 1. Upstream order of the reply and the close; the Rust order now matches

Upstream, session thread:
- `rpc-server.cc:367-385` `handle_rpc_from_json`: `tr_rpc_request_exec` runs the method. Its completion lambda builds the
  response and calls `evhttp_send_reply` (`:383`). That call only queues the reply in the connection's bufferevent. The
  bytes are written in a later pass of the session loop.
- `rpcimpl.cc:2767-2773` `sessionClose`: `session->rpcNotify(TR_RPC_SESSION_CLOSE)` runs before the handler returns, so
  before the reply exists. `rpcNotify` (`session.h:1092-1100`) calls the daemon callback directly.
- `daemon.cc:393-400` `on_rpc_callback` -> `tr_daemon::stop()` (`:837-840`) -> `event_base_loopexit(ev_base_)`. This is a
  cross-thread call on a base that has no lock and cannot be woken: `event_base_new` at `:847` runs before
  `tr_sessionInit`, so evthread is not initialised yet. The loopexit is a zero-timeout entry in main's timer heap. Main
  sees it only the next time its `epoll_wait` returns: the 1-s `status_ev` (`:1003-1027`), a signalfd read, a watchdir
  event, or the first loop pass if the entry was queued before dispatch.

Upstream, main:
- dispatch returns -> `CLEANUP` (`:1040-1062`): watchdir, then `status_ev`, then signals, then `event_base_free`, then
  `tr_sessionSaveSettings`, then `tr_sessionClose`.
- `session.cc:1518-1533` `tr_sessionClose` runs `closeImplPart1` on the session thread. `closeImplPart1` calls
  `rpc_server_.reset()` (`:1438`), which runs `evhttp_free`. A reply that has not been written yet is dropped there.

Upstream order: notify first, then queue the reply, then the session loop writes it. Main applies the stop at its next
wake, normally the 1-s tick. Nothing in this sequence forces the write to happen before `evhttp_free`. The reference
answers 200 only because of that delay: 40 of 40 runs, RPC port closed 947-1005 ms after the request (analysis §1).

Rust after 8aa11a79:
- The libtransmission side is unchanged and has the same order (`rpcimpl.rs:2197-2201` `sessionClose` ->
  `rpcNotify`).
- `daemon.rs:648-655` `on_rpc_callback` now calls `StopHandle::request_deferred` (`daemon.rs:193-196`). That function
  only stores the flag with Release: no Waker wake, no libevent call, no lock.
- `daemon.rs:639-646` `periodic_update_cb` (main, 1 s): after `periodic_update()`, it calls `rt.stop.request()` when the
  flag is set. That is a wake on the same thread. Then `poll_fd_cb` (`daemon_posix.rs:116-120`) calls
  `event_base_loopexit` on main's own base.
- So the RPC stop takes effect at main's next status tick, the same timing as the reference. The reply is queued and
  written by the session thread in the time before that tick.
- Rust is never earlier than the reference. A watchdir wake applies nothing, and an RPC stop that arrives during
  `load_torrents` waits for the first tick. The reference could apply it on its first loop pass. Both differences only
  delay the stop, which can only shrink the loss window. The before run (51 of 200 replies lost when main woke at once)
  and the after run (0 of 200) confirm the mechanism.

## 2. The 1-s status tick is armed whenever the daemon loop runs

- There is one path into the loop: `tr_main` (`daemon.rs:975-981`) -> `DaemonRt::spawn` (`daemon_posix.rs:231-249`) ->
  `start()`. Foreground runs `start()` directly. Daemonized runs it in the forked child after `setsid` and
  `redirect_stdio`. `start()` is called nowhere else (grep `.start()` in crates/daemon/src: only `daemon_posix.rs:248`).
- `start()` (`daemon.rs:789-870`) -> `run()` (`:875-918`). `run()` creates the status event (`event_new(.., EV_PERSIST,
  periodic_update_cb, self)`, `:898`) and adds it with a 1-s timeout (`:907`) before `dispatch` (`:913`). Nothing is
  conditional on a pid file, `-x`, a log file, foreground mode or any status setting. Only `pidfile` (`:830-848`)
  depends on its option, and it is unrelated to the event.
- If `event_new` or `event_add` fails, `run()` returns early (`:899-903`, `:907-911`) and `dispatch` never runs, so no
  loop exists that could miss a stop. The shutdown then runs as in the reference's `goto CLEANUP`.
- `EV_PERSIST` re-arms the event on every fire. The only `event_del` is `TimerEvent::drop` (`daemon.rs:140-148`), reached
  only through `live.status = None` (`:861`), after dispatch has returned. Nothing else touches `live.status` (grep).
  SIGHUP (`reconfigure`) does not touch the event.
- So whenever dispatch is running, a tick comes within 1 s. A deferred stop is applied within at most 1 s and cannot be
  lost. A signal wake also applies it earlier, because `poll_fd_cb` reads the flag on every call (`daemon_posix.rs:117`).

## 3. Nothing else on the RPC path stops at once

Grep of `crates/` for `TR_RPC_SESSION_CLOSE`, `on_rpc_callback`, `request_deferred`, `.request()`, `rt.stop()`,
`.stop.request` and `set_rpc_callback`/`SetRPCCallback`:
- Production callers of `StopHandle::request`:
  - `DaemonRt::stop` (`daemon.rs:766-768`). Its only caller is `poll_fd_cb` for SIGINT/SIGTERM
    (`daemon_posix.rs:108`), which runs on main.
  - `periodic_update_cb` (`daemon.rs:644`), which runs on main.
- No session-thread caller remains. `on_rpc_callback` is registered once, at `daemon.rs:827` -> `:84-87`. It reacts
  only to `TR_RPC_SESSION_CLOSE`, the only producer of which is `rpcimpl.rs:2199`.
- `bug86_regress.rs:556/577` registers its own callback in a libtransmission test and does not involve the daemon.
- Test-only callers: `daemon.rs:1027/1031` (`rt.stop()`), `:1087` and `:1163` (`stop.request()`), `:1134`
  (`on_rpc_callback`).
- The Waker is now woken from main only.

## 4. Signals still stop at once, as in the reference

- `daemon_posix.rs` is unchanged by 8aa11a79.
- Signal path: SIGINT/SIGTERM -> `poll_fd_cb` (main) -> `rt.stop()` -> `request()` (flag + wake) -> in the same call, step
  3 (`:117-120`) -> `event_base_loopexit` on main's base. That is immediate.
- The reference does the same: its signalfd handler on main (`daemon-posix.cc:36-50`) calls `daemon->stop()`, a
  same-thread loopexit, also immediate.
- The SIGHUP path is unchanged.
- C87-sigparity-fixA.log: HUP, INT, TERM and TERM2 show no differing facts (exit 0, pid file removed, settings saved). The
  only difference is the 6 known startup stdout lines, already in the RW-31e baseline. The log header says
  `head 96c3c8ae`: it was run on the uncommitted fix tree. That is acceptable, but the record should say so.
- Gap, not blocking: no test pins "a signal stops before the next tick". A later change that also deferred signals would
  still pass every test (sigparity has no latency fact). Optional: assert SIGTERM exit well under 1 s in one rw31e
  integration test.

## 5. Tests

`rpc_stop_takes_effect_at_the_next_status_tick` (`daemon.rs:1093-1141`):
- Fails before, for the right reason. gr-C87-fixA-before.log:14: "ended the loop before the first status tick:
  200.998111ms after the add, 77.374µs after the stop". This is the immediate Waker wake from the session-thread
  callback. It is not a timeout or a setup error.
- Passes after (gr-C87-fixA-after.log:10).
- The `>= 900 ms` bound is sound:
  - `t_add` is taken just before `event_add`, with a 1-s timeout, outside dispatch, so the time cache is clear.
  - libevent rounds the epoll timeout up to the next ms. The only way it fires early is the coarse monotonic clock's
    resolution, a few ms at most.
  - So the tick cannot fire before roughly `t_add + 990 ms`, and 900 ms leaves margin.
  - The failure mode (about 200 ms, the sleep before the stop) is far below the bound.
  - Load can only make the return later. The upper bound `after_stop < 3 s` allows that.
- The analysis proposed `>= 1 s`. The change to 900 ms is justified in the test comment.
- The test rebuilds the production status event by hand (same callback, flags and argument) instead of calling
  `start()`. That is acceptable for an in-crate test. The integration test below covers `start()`.

`rw31e_session_close_always_answers_200` (`rw31e_daemon.rs:228-257`, `start_pinned` `:176-221`):
- Before: 51 of 200 rounds lost, every one "status 0 (0 bytes), exit Some(0)". That is the RemoteDisconnected symptom of
  the GRPC close-http finding, with a clean exit, so the right reason (gr-C87-fixA-before.log:30-87).
- After: 0 of 200 (gr-C87-fixA-after.log:74-84), and 20 rounds in the full `cargo test -p daemon` (rc 0, 25 tests).
- CPU pinning in `pre_exec` uses only async-signal-safe calls. The file is `#![cfg(target_os = "linux")]`, so it is fine
  on the macOS host.

Caveat on what the 0 of 200 shows:
- In this test, each request arrives at about the same tick phase, set by start-up (analysis: port closed 944-1044 ms
  after the request).
- So the test proves the reply is no longer raced by an immediate wake. It does not sample the residual window of R-2,
  where the request lands just before a tick. That is acceptable, because the reference has the same window.

`stop_from_another_thread_ends_the_loop`, added earlier in this cell, so not a base test:
- RW-31e-test-changes.md lists every changed line with its old line number on 96c3c8ae. I checked 1032, 1035, 1039,
  1047, 1058, 1068 and 1071 against `git show 96c3c8ae:crates/daemon/src/daemon.rs`; all match.
- Reasons given:
  - typed `&'static StopHandle` channel instead of an address;
  - `on_rpc_callback` replaced by `stop.request()`, because the RPC callback no longer wakes and this test has no tick
    and would hang;
  - one LSan static per test.
- Name, timeouts and the `< 2 s` bound are unchanged.
- Correct and complete. The cross-thread `request()` wake path stays covered.

## 6. Records

Present:
- DEV daemon.259: new, anchored twice in the code.
- DEV daemon.257 and daemon.258: text updated.
- UPSTREAM_BUGS UB-daemon-001: notify-before-reply order with upstream file:line. I checked `rpcimpl.cc:2767-2773`,
  `session.cc:1438` and `daemon.cc:395-397`, and the anchor is at `daemon.rs:650`.
- The test-change record and the fixer note.

Missing or imprecise: see R-1 to R-3 below.

## 7. Open condition and records to complete (no code change)

O-1 (D-19041 condition 1, evidence):
- The ruling asks for "the close-http loop is a named regression test with 0 lost in at least 300 runs".
- The named test exists, but the logged evidence on 8aa11a79's code is 200 rounds (plus 20 in the full run). The 60
  prototype rounds were run on different code and do not count.
- A run with `RW31E_CLOSE_ROUNDS>=300` on this commit, 0 failed, must be logged before the unit closes. The GRPC
  close-http / d163-*-close re-runs from analysis §4 are also not in the commit.

R-1 (D-19041 condition 3):
- DEV daemon.257 does not say that the D-19029 (6) question is closed as "not harmless, reference timing kept
  (D-19041)".
- Add that clause. It should state that the immediate cross-thread wake lost the session_close reply (5 of 300 GRPC,
  51 of 200 pinned), and that the reference timing is therefore kept.

R-2 (D-19041 condition 2):
- DEV daemon.259 does not state the remaining window.
- UB-daemon-001 states it imprecisely: "a stalled session thread (> ~1 s)", "a reply not flushed within ~1 s".
- The real window: the stop takes effect at the next tick, which comes 0 to 1 s after the request depending on the
  tick's phase. The reply is lost if the tick comes before the session thread's write pass, and also if a SIGINT/SIGTERM
  wake lands first.
- So a request that arrives just before a tick can still lose its reply with a normal, not stalled, session thread. The
  rate is low, roughly the flush latency (ms) divided by 1 s, and it is the same as the reference.
- Both rows should say this.

R-3 (accuracy, minor):
- DEV daemon.258 says "a stop request from another thread (StopHandle::request) wakes the loop at once". In production
  no other thread calls `request()` any more; only main does, and only tests call it from another thread. Reword it, or
  say "(test path; production callers are main only)".
- C87-sigparity-fixA.log header `head 96c3c8ae`: the fixer note should say it ran on the uncommitted fix-A tree.

Optional:
- A signal-latency assertion (section 4).
