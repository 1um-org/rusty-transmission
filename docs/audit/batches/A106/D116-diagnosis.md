# D116: diagnosis of the rw31e_daemon failure in the A114 gate (serial run 72)

Worker 114-D116, COORD 114, cell A106. Code gated: 0ba2ba9a9. No code was changed.

## 1. Failure facts

Gate record GATE-A114-part3.md row 2a; log `target/wt/A106-E2/ci-logs/hang-A114g2-daemon-fail-serial-72-rw31e_daemon-c.log` (branch A106-G4 681dff087), loop log `hang-A114g2-daemon.log` line 217.

- Binary rw31e_daemon (6 tests, run in 6 threads of one process), serial run 72, rc 101, 31.57 s, 4 passed 2 failed.
- `rw31e_rpc_session_close_exits_zero` (rw31e_daemon.rs:181): `d.wait(30)` = None. The daemon log (RPC daemon "A", pid dir rw31e-rpc-37896, RPC port 46709, peer port 39681) shows "Serving RPC and Web requests on 0.0.0.0:46709" (rpc_server.rs:2739) at 20:41:29.309, and "Listening for RPC and Web requests on '0.0.0.0:46709'" (rpc_server.rs:2341) at 20:41:34.310. Nothing after. No "Closing" line.
- `rw31e_sighup_reopens_log_file` (:108): timeout waiting for "Reloading settings from" in the new log file (30 s).
- Other runs of that binary: C100 130/130, A114 129/130 (this one the only failure in 390 daemon-loop runs).

## 2. Load at the failure

No per-run load was recorded by the A114 loop. Bounds: 20:41:29Z is run 72 of a serial phase that started 19:53:13Z (container 1-min load 0.90) and ended 21:01:07Z (1-min 1.15, 15-min 3.44); host `uptime` at the start of the loops 3.23 (16:53 local), at the end 2.27. Container load is 0.2 to 1.2 in every sample (the runs of D116 on the same machine: 1-min load 0.01 to 0.90, tests take 23 s). The failure was not at high load (rule limit 20). It is not a load timeout.

## 3. Reading of the log: what the 5 s gap is

- rpc_server.rs:2293-2330: when the first `start_server` cannot bind, `start_retry()` (rpc_server.rs:2142-2152) arms a single-shot timer with `ServerStartRetryDelayIncrement (5000 ms) * start_retry_counter` (counter already 1) = exactly 5 s, and logs "Couldn't bind ... retrying" at DEBUG only (hidden at --log-level=info). The success line 2341 is only logged by the attempt that succeeds. The "Listening" line at Serving+5.001 s is therefore the first RETRY of the RPC start. The first attempt (right after the constructor, 29.309) failed to bind 0.0.0.0:46709.
- Timeline check from the test itself: the whole binary ran 31.57 s from about 20:41:29.2, and `d.wait(30)` ran to its end inside that, so the session-close POST (rw31e_daemon.rs:179) had already been answered 409 then 200 by about 20:41:30.8 at the latest, i.e. BEFORE daemon A logged "Listening" (34.31). Daemon A cannot have answered: its own listener did not exist until the retry. Something else was listening on port 46709 and answered the 409 and the 200.
- That something is another daemon of the same test binary on the same RPC port. The only tests whose daemons are alive at that time are the other five tests; the SIGHUP test's daemon is the one that fits: it failed in the same run, and the session-close it received makes it exit with 0 after its next 1-s status tick (daemon.rs:on_rpc_callback + status_tick), so its SIGHUP (sent after a 0.5 s sleep and rename, rw31e_daemon.rs:357-359) finds no loop to reload, and no "Reloading settings from" ever appears. Once that daemon was gone, port 46709 was free and daemon A's 5-s retry bound it and logged "Listening" at 34.31 (consistent with the log). Daemon A never received a session-close, so it never exits: wait(30) = None (the A daemon is killed by Drop).
- One cause explains the two failures, the 5.001 s gap, the success of the retry, and the missing close lines. The log does not name daemon B or print its stderr (the SIGHUP test panics with a plain timeout message), so B's identity is inferred, not read.

## 4. Test code reading (shared-cause search)

- Ports: `two_free_ports()` (rw31e_daemon.rs:25) binds two 127.0.0.1:0 listeners at once so the kernel cannot give -p and -P the same port within one call (C87 fix, round 293, commit 0e4bdf4f1), then drops both and returns the numbers; the daemon binds them tens of ms later (exec, config load). Between the drop and the daemon's bind there is no reservation and no coordination between the six test threads of the process (each calls `start()` at the same moment of the run, plus 20 `start_pinned` rounds and the race rounds later). Another thread's probe (or the OS) can hand out the same port to another test's daemon. The probes bind 127.0.0.1 while the daemons bind 0.0.0.0, so any two holders of one port number conflict.
- Config dirs are unique per test (`rw31e-<tag>-<pid>`), so no conf-dir or pidfile reuse between tests; the one deliberate shared dir (`startup` test, two daemons a and b) is that test's own.
- `session_id()` accepts any 409 on that port: it does not check which daemon answers. `rpc_post` and the HUP/TERM helpers use only a port or a child pid, so a port clash is invisible to the test (the pid for signals is the right child; the POST is the one that goes to the wrong daemon).
- The test file is identical on base 00537e42c and on 0ba2ba9a9 (no commit between touches it); the port code predates the cell.

## 5. Product code reading

- Session-close: `on_rpc_callback` stores the flag (`request_deferred`), main applies it at the next 1-s `status_tick`, which wakes the Poll and exits dispatch (daemon.rs:237-262, 725-731). No wake is needed from the session thread; nothing there waits 5 s.
- SIGHUP: daemon_posix.rs:127 `rt.reconfigure()` (daemon.rs:849-868) logs "Reloading settings from" after `reopen_log_file`; before the session exists it logs "Deferring reload" and the reload is applied before `run`. A daemon that is alive, in dispatch, with a session would log the line within ms; daemon B did not, because it was already gone (3).
- RPC start: rpc_server.rs:2200-2354 (`start_server`: bind, `HttpServer::start`, retry on failure, the BUG-112 `new_unstarted`/`start` split of this cell only changes when `start` is posted, not the bind or retry arithmetic). The 5 s is the 1:1 `ServerStartRetryDelayIncrement`. I found no wait of 5 s in the cell's code other than that retry timer.
- A stall of the session thread (a lost wake of the posted start) would also give a late "Listening", but it cannot explain a POST answered at 30.8 s or the SIGHUP daemon failing; it is not needed.

## 6. 300 x repeats (script `docs/audit/batches/A106/D116-repeat.sh`, container, serial, one rw31e_daemon binary, per run rc, secs, 1-min load before and after; a run alive after 27 s gets a thread/syscall/log snapshot before any kill)

| side | code | runs | rc 0 | failed | hung (>90 s) | snapshots | 1-min load before runs | log |
|---|---|---|---|---|---|---|---|---|
| head | 0ba2ba9a9 (same binary as the gate: rw31e_daemon-c26580e65dba243e) | 300 | 300 | 0 | 0 | 0 | 0.01 to 0.90 | ci-logs/D116-head.log, .rc (0) |
| base | 00537e42c (A106-AS, built fresh) | 300 | 300 | 0 | 0 | 1 | 0.01 to ~0.6 | ci-logs/D116-base.log, .rc (0), D116-base-snap-48.txt |

Durations: head 23 s (201), 24 s (82), 25 s (16), 27 s (1); base 23 to 25 s, one run of 34 s (run 48, rc 0, "finished in 33.25s", snapshot taken at 27 s). In that slow run only the `rw31e_session_close_always_answers_200` test was still alive (round 14 of 20, daemon pinned to one CPU): all tasks sleeping in epoll/futex/nanosleep, load 0.15, no blocked or runnable task, the only listeners the daemon's own ports. The run took about 10 s longer than normal and passed: a startup delay of about two 5-s retry steps is the size that the bind-retry mechanism produces, but the run proves no cause (the retry is DEBUG-only and the output is not kept for passing runs). It shows that an unexplained slow start also happens on the base, before the cell.

A clean 300 x on head does not close the failure by itself; the closing evidence is section 3, not the repeats.

## 7. Classification

Test/harness race (pre-existing, not the cell): two threads of the rw31e_daemon test process were handed the same RPC port by the probe-then-release scheme in `two_free_ports`/`start`/`start_pinned`, and `session_id`/`rpc_post` cannot tell which daemon answers. Evidence: the 5.001 s gap equals the 1:1 bind-retry delay of the failing daemon; the session-close POST finished before that daemon was listening, so another daemon answered; the SIGHUP test failed in the same run in the way a daemon that exited on a foreign session-close fails; the retry bound the port once the other daemon was gone. Same code and same test on base 00537e42c; 0 failures in 600 clean serial runs (300 head, 300 base) and 130/130 in C100: the race is rare (about 1 in 430 runs of this binary over C100 + A114 + D116) and does not depend on the cell. The test comment on round 293 (`two_free_ports`) records the same weakness class (two sequential probes giving the same port).

Not proven: daemon B's identity and the collision itself are inferred, not seen (no per-daemon log in the failing run, no reproduction). A product cause cannot be excluded by 600 clean runs, but nothing in the log needs one.

## 8. Suggested follow-up (not done: no code fixed here, tests are track B's)

- Make a port clash visible: have `start()`/`start_pinned` keep the probe sockets open until the daemon is listening is not possible (the daemon must bind them); instead choose ports from a process-wide counter or a Mutex-guarded set so two tests of one process never receive the same number, and let `session_id()` verify the answering daemon (for example by the daemon's own log line "Listening for RPC" in its stderr before the first POST, or by a per-test `-p` that is checked against `/proc/net/tcp` ownership).
- Keep the daemon stderr in the SIGHUP and close tests' panic messages (the close test prints it, the SIGHUP test does not), so the next occurrence names the colliding daemon.
- Cheap confirmation next time: log level debug for the daemons would print "Couldn't bind to ..., retrying in 5 seconds" and prove the bind failure directly.
