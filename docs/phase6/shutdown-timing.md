# Daemon shutdown timing: Rust port versus C++ 4.1.4 reference

Question: at the end of the 72 h soak (`scripts/soak-long.sh stop`), the two C++ daemons exited about 0.3 s after
`session_close` while the two Rust daemons took about 14 s. Is the Rust daemon slower to shut down than the C++ one, and why?

Verdict: **not a port difference. It is a soak-harness artefact on top of behaviour the C++ daemon shows too.** Under identical
conditions Rust and C++ shut down in the same time in every case tested. Both wait the full 15 s `tr_sessionClose` deadline
when a tracker stops answering while stop announces are still being sent. The soak harness killed the tracker about 1.5 s
after `session_close`, while the daemons were still flushing stop announces.

Local Docker only: internal network, private tracker (`tools/swarm/tracker.py`), locally generated payloads. Nothing public.

## 1. What the soak logs show

Sources: `scripts/soak-long.sh:146` (`cmd_stop`), `tools/soak/driver.py:755` (`shutdown`), `ci-logs/soak-long/{driver.log,container-states.txt,rs1.log,ref1.log,tracker.log}`.

| UTC (18:13) | Event |
|---|---|
| :18 | driver gets SIGTERM (`compose stop -t 150 driver`), workers drain, sampler takes a last sample |
| :30 to :31.6 | driver sends `session_close` to ref1, ref2, rs1, rs2 in turn |
| :31.655 / :31.672 | `Transmission version 4.1.4 (0) shutting down` in rs1/rs2 / ref1/ref2 (start of `tr_sessionClose`) |
| :31.7 to :33.07 | `event=stopped` announces arrive at the tracker from all four daemons (rs1: 23, last at :33.066; C++ last at :32.936) |
| :32.78 | driver sees every RPC port closed and exits (it treats a closed RPC port as "daemon stopped"; the process is still alive) |
| :32.8 | `compose stop -t 40` stops everything else at once, including the tracker (stop grace 3 s); tracker gone at :33.145 |
| :33.197 / :33.206 | ref1 / ref2 exit, code 0 (1.5 s after shutdown start) |
| :47.341 / :47.310 | rs1 / rs2 exit, code 0 (15.69 s and 15.66 s after shutdown start) |

15.7 s is the `tr_sessionClose` deadline (15 s, `upstream/libtransmission/transmission.h:258`, passed by the daemon as the default
argument) plus the usual 0.7 s of RPC and teardown overhead. So the Rust daemons ran into the deadline: something stayed
non-idle in `closeImplPart2` until it expired. The tracker had answered every stop announce it received, but the tracker
disappeared (its container, network namespace and address) 1.5 s after the shutdown began, which is inside the window in which the
daemons' web thread sends stop announces in waves (see section 3). A request sent to a vanished peer is silently dropped (no RST), so
it hangs until the deadline.

Exit code 0 and no SIGKILL: consistent, because `tr_sessionClose` simply gives up waiting after 15 s and the daemon then exits normally.

## 2. Controlled reproduction

Final image `rusty-transmission/transmission:latest` (arm64, sha 6ae0f79800c4) versus `rusty-transmission/reference:4.1.4`.
Same conditions for both: same `settings.json` (`docker/swarm/settings.json`), same dead-end default route (`tools/swarm/addroute.py`, so
that libtransmission has a source address as in the soak), same tracker, same seeder (a reference daemon), `transmission-daemon -f -g /cfg`,
user 1000. Own Compose project `shutdn` (removed afterwards, with its networks and volumes). Time is measured from just before the
trigger to the container's `FinishedAt` (Docker VM clock for the RPC cases, so no host/VM skew), and cross-checked with `docker wait`
on the host. For `session_close` the RPC itself returns in under 2 ms; the RPC port closes about 0.8 s later.

Cases:

* idle: no torrent.
* seeding: one 150 MB torrent, complete, registered at the tracker.
* leech: one torrent mid-download, one connected peer.
* many: 28 torrents x 3 MB all downloading from the seeder (28 peers), the nearest thing to the soak's end state.
* tracker pause: `docker pause` on the tracker just before the trigger (connections accepted, never answered).
* tracker stop: tracker container stopped just before the trigger (address gone).
* late N: tracker container stopped N seconds after `session_close` was sent (what the soak did, N about 1.5).

Time to exit in seconds, individual runs (Rust, then C++ reference; 3 runs each unless the count is given):

| Case | Rust | C++ reference |
|---|---|---|
| (a) idle, SIGTERM | 0.17 0.21 0.20 | 0.20 0.22 0.22 |
| (a') seeding, SIGTERM | 0.41 0.27 0.28 | 0.31 0.18 0.29 |
| (b) idle, `session_close` | 0.93 1.00 1.02 0.98 (4) | 0.94 1.03 1.03 1.04 (4) |
| (b') idle for 95 s, `session_close` (1 run) | 0.94 | 0.48 |
| (b'') idle for 40 min with debug log, `session_close` (1 run) | 0.7 | 0.1 |
| (c) seeding, tracker up, `session_close` | 1.17 1.09 0.93 | 0.99 0.18 1.04 |
| (c') leeching, tracker up, `session_close` | 0.29 0.30 0.31 | 0.47 0.38 0.29 |
| (c'') 28 torrents leeching, tracker up, `session_close` | 3.00 2.21 2.58 2.82 2.89 (5) | 2.65 2.34 2.48 3.34 2.53 (5) |
| (d) seeding, tracker paused | 16.27 16.21 16.42 | 15.90 16.20 16.12 |
| (d') seeding, tracker stopped | 15.93 16.16 16.19 | 16.18 16.04 16.11 |
| (d'') leeching, tracker paused | 15.69 15.68 15.97 | 15.95 16.45 15.69 |
| late 1.0 s (28 torrents, tracker stopped 1.0 s after close) | 16.14 16.30 16.44 16.17 (4) | 16.95 16.22 16.16 16.94 (4) |
| late 1.5 s (same, 1.5 s after close; the soak case) | 16.20 16.17 16.52 | 16.09 16.53 16.27 |
| late 3.0 s (tracker stopped after the stops were done) | 2.50 2.27 | 2.32 |

Reading:

* No case in which Rust is consistently slower. Idle and normal cases are equal within noise (about 1 s for an idle `session_close`, the same on both sides, and I did not trace where that second goes;
  about 0.2 s for SIGTERM).
* With the tracker unreachable at shutdown (d), (d'), (d''), both implementations take the full 15 s deadline (about 16 s measured, 15 s
  plus the 0.8 s RPC-close delay). This is existing C++ behaviour.
* With 28 torrents the stop announces go out in about 1 s waves in both implementations (tracker log: C++ 9 + 4 + 6 + 6 + 3 requests over 1.8 s,
  Rust 18 + 7 + 3 requests over 1.3 s), 2 to 3 s in total. If the tracker disappears during that window, both daemons hang for the full
  15 s (late 1.0 and late 1.5: 14 of 14 runs for both). If it disappears after it, neither does (late 3.0).
* A short soak-like run (20 min, `docker/soak/compose.yml` copy, 20 torrents, 3 workers, driver stopping the daemons by `session_close`, nothing
  stopping the tracker early) with the snapshot binary of the 72 h soak (sha 14a9e5eb7b4e) and with the final binary: shutdown 2.11 s and 1.49 s (Rust,
  snapshot), 0.08 s and 0.06 s (C++); with the final binary 0.16 s and 1.17 s (Rust), 1.46 s and 1.26 s (C++). No 14 s case in either. The
  old Rust binary was a little slower in that one run (about 2 s versus 0.1 s) because its last wave of stop announces ended later; that is
  within the wave granularity seen in the controlled 28-torrent case and not systematic (final binary 0.16 s, 1.17 s).

Why exactly one side hit the deadline in the soak: the tracker died 1.47 s after the shutdown started. The soak's Rust daemons finished
sending stop announces at +1.41 s (rs1) and the C++ daemons at +1.26 s; whichever daemon still had a wave pending when the tracker went was
hit. The difference between the two sides is 0.1 to 0.2 s of wave jitter, not a different mechanism. I cannot prove from the logs that the
race went the same way for all four, but the controlled runs show it is a coin flip around +1.0 to +1.5 s for both implementations. A systematic
Rust slowness of 0.1 to 0.2 s in flushing 28 stop announces cannot be excluded or confirmed from this data (the 28-torrent medians are Rust 2.82 s
and C++ 2.53 s; the ranges overlap).

## 3. Cause, both sides

The shutdown sequence is the same in the port and the original.

Daemon main: `tr_sessionClose(session, 15)`: `crates/daemon/src/daemon.rs:2073` and `upstream/daemon/daemon.cc:1062` (default argument 15 s,
`upstream/libtransmission/transmission.h:258`).

Session: `crates/libtransmission/src/session.rs:6581` (`tr_sessionClose`), `:6445` (`closeImplPart1`), `:6533` (`closeImplPart2`) against
`upstream/libtransmission/session.cc` `closeImplPart1` (`:1428`) and `closeImplPart2` (`:1490`):

1. Part 1 frees every torrent (queues `event=stopped`), calls `announcer_.startShutdown()` (flushes the stop messages to the web
   queue), `ip_cache_.try_shutdown()`, then `web_.startShutdown(10 s)` (`session.rs:6491`, `session.cc:1481`: no new tasks, existing tasks killed after 10 s).
2. Part 2 runs every 50 ms and returns immediately while `!web_.is_idle() || !announcer_udp_.is_idle() || !ip_cache_.try_shutdown()` until
   the deadline (`session.rs:6533`, `session.cc:1496`). After the deadline it proceeds regardless.

The web thread sends the stop announces in waves: the curl thread loop adds the queued tasks, then blocks in `curl_multi_wait(..., 1000)` and
only picks up newly queued tasks on the next iteration (`crates/libtransmission/src/web.rs:1887-1965` against `upstream/libtransmission/web.cc:733-800`,
same structure: `IdleUpkeepInterval` 1 s, `curl_multi_wait` 1000 ms). Both implementations therefore need roughly 1 s per wave, so with
dozens of torrents the stop flush takes 1 to 3 s. This is the window the soak harness's tracker kill fell into.

Why the 15 s and not the 10 s of `startShutdown(10s)`: in the tracker-paused and tracker-stopped runs both implementations stay at about 15 s, so
the web 10 s kill does not release part 2 earlier, in either. I did not trace why (the code paths are the same); it does not matter for this question
because it is the same on both sides.

Port-specific differences found: none relevant. `closeImplPart1/2`, `tr_web` and `tr_ip_cache::try_shutdown` are line-by-line translations (the
ip-cache `is_updating` state machine, `ip_cache.rs:255` against `ip-cache.cc:179`, is identical). The periodic ip-cache global-address query
(every 30 s on this network) fails instantly with no DNS (status 0, did_connect false) in both implementations, so it cannot hold shutdown; I ran
both with debug logs for 40 min to check.

## 4. Where the harness is at fault

`tools/soak/driver.py:755-784` considers a daemon stopped when its RPC port stops answering (about 0.8 s after `session_close`, long before
the process exits), and `scripts/soak-long.sh:146-150` then runs `docker compose stop -t 40`, which stops the tracker and all daemons at the same
time. The soak therefore pulled the tracker away while stop announces were still in flight.

## 5. Recommendation

No product change needed: the port matches upstream, and stop announces to an unreachable tracker legitimately wait for the 15 s deadline
(upstream design). Fix the harness so that the daemons are really finished before anything else is stopped:

* `scripts/soak-long.sh` `cmd_stop` (and `scripts/soak.sh`): after the driver exits, `docker compose stop -t 40 ref1 ref2 rs1 rs2` first, wait for them, and only
  then `docker compose stop` for the tracker and the rest (or `depends_on` ordering for the tracker so that it stops last).
* `tools/soak/driver.py` `shutdown()`: wait for the process to exit (for example poll the daemon's container state or `/proc/<pid>` through the
  sampler, or sleep at least 20 s after the last RPC failure) instead of treating a closed RPC port as stopped.
* Report shutdown time as time-to-exit (container `FinishedAt` minus the `session_close` time), not time-to-RPC-down.

Optional, only if clean exit speed with a dead tracker ever matters (it is the same as upstream): pass a shorter `timeout_secs` to `tr_sessionClose`
in the daemon; that would be a deliberate deviation from upstream and is not recommended for a port that aims at behavioural equality.

## 6. Method and limits

* Harness: scratch Compose project `shutdn` (tracker, driver, seeder, one daemon under test at a time), a Python driver on the swarm helpers
  (`tools/swarm/swarm.py`), three runs per case where stated, `docker wait` and `docker inspect` `FinishedAt` for the exit time. Rust and C++ runs alternate to
  share any drift. Everything was removed afterwards (projects `shutdn`, `shutsoaka`, `shutsoakb`, their networks and volumes).
* The 72 h soak lasted 6.3 h before it was stopped (D-613), not 72 h. Anything that grows only over days is not covered; the 40 min idle check and the 20 min
  churn runs showed nothing.
* The Docker VM, not bare metal; arm64.
* One removal (`rm -rf` of a scratch glob) was refused by the permission check; I did not retry it and used fresh directories instead. Scratch directories
  stay under the session scratchpad.

**Answer (BUG-54, D-3212).** The cause is the clock, not the web code. `closeImplPart1` stops `now_timer_` (`session.cc:1437`, `now_timer_.reset()`), which is the only thing that advances the cached `tr_time()`. `tr_sessionClose` then calls `web_.startShutdown(10 s)`, which sets its deadline from `tr_time() + 10`, so the deadline is never reached and the curl thread never kills the in-flight stop announce. `closeImplPart2` waits on `web_.is_idle()` until its own 15 s deadline. A silent tracker therefore holds the close for the full 15 s, on both sides, because upstream has the same defect (UB-session-553). The fix is in the Rust port: `WebMediator::now()` reads the wall clock (`session.601`); the same run now returns at about 10 s. Regression test `SessionTest_bug54SessionCloseReturnsAtWebDeadlineWithSilentTracker` (15.55 s before, 10.05 s after).
