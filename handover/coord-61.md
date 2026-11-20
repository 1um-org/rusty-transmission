# COORD 61 handover (track C, cell C61): READY TO INTEGRATE (held by target/verify.lock, D-690)

State: all units of C61 are committed, reviewed, recorded and gated on branch C61 (worktree target/wt/C61, head b402ec30; code head 37f5c399 on port 7ef247e7). Not integrated: target/verify.lock exists. D- block D-6700..D-6799: used D-6710 (RW-31a), D-6720 (RW-31b), D-6730 (RW-25), D-6750 (cell gate). Briefs: target/sched/c61-toolkit.md, c61-gates.md, c61-gates-r3.md. inflight-C.txt still holds the cell's files (clear it at integration).

Done:
- RW-31a (D-6710): evutil helpers to std/libc (nonblocking, reuseaddr, close, parse_sockaddr_port, difftest socketpair); goldens first; unsafe -3 real, 2 moved.
- RW-31b (D-6720): mio 1.2.5 vendored (os-poll, os-ext; lock adds mio + wasi only); one process-wide Arc<Bridge> per event_base, mio Poll as one libevent read event, BinaryHeap deadlines, FdWatch closures for tr_udp/tr_lpd. Three review rounds: REJECT (cross-thread Bridge data race; drop-while-running UAF), REJECT (blocking event_del under the bridge lock deadlock), ACCEPT (two lows fixed). Each fix has a regression test that fails before. DEV timer_ev.004 (equal-deadline ties in start order). DEFERRED: utils_ev + session_thread registration -> RW-31f, other libevent users -> RW-31c/d/e.
- RW-25 (D-6730): daemon.rs/daemon_posix.rs rewritten (DaemonRt, guards, option tables), 104 -> 31 unsafe (73 real, ~28 moved); review fix-ups: errno captured before guard drop, ev_base AtomicPtr cleared before event_base_free (upstream UAF, DEV daemon.257 + UPSTREAM_BUGS). Deferred: residual loopexit race (noted in PLAN status line).
- Gate round 3 (D-6750), full set per D-690 vs V66 (07a54259): G0 1441/0/12 (V66 1417), unsafe 2063 -> 1985; GL, GPe, GK, GRPC identical; GS 51/51; GA = base + 3 re-run flakes + 4 rw25 tests failing under ASan only from the tr_ip_cache leak (A68 BUG-75 fixed it on port); GM 0 UB; cached docker-ci both PASS, amd64 lane 1439/0/12. Logs in target/wt/C61/ci-logs (*-C61r3*).
- Go/no-go note: docs/audit/batches/C61/RW-31-gonogo.md (57 lines) on branch C61. Recommendation NO-GO for RW-31c..f until the unexplained hangs are explained (conditions in the note).

Next (on resume, once target/verify.lock is gone):
1. port moved by A68 code (f17b50ac: BUG-74 peer_io, BUG-75 ip_cache, BUG-76/77 tests, HK-18 swarm speed checks) and maybe more: rebase C61 onto port (records keep both); Cargo.lock/vendor only if port changed them (C61 adds mio + wasi); D-642: G0 + differential gates whose inputs changed (GS for HK-18's u8 speed checks; ASan to confirm the 4 rw25 daemon tests now pass); D-681 co-author check; integrate under target/port.lock (fast-forward); commit this handover and the inflight clear.
2. Clean-up per Disk: remove worktrees target/wt/C61, C61-RW31, C61-RW25 (build dirs first), scratch target/wt/C61-scratch, target/wt/C61-gate-logs (its throughput files are already committed in C61 ci-logs), target/wt/C61-HEAD, C61-HEAD2, C61-HEAD3 files; delete branches C61-RW31 (ac21462e), C61-RW25 (4e323d57), C61 once on port; `docker compose -p swc down -v`. Free disk now 83 GiB (113 GiB at wave start).

Gotchas / owed:
- Unexplained hangs (all threads futex_wait) before the rebase on B64: ci-C61r-hung1.log (rw13a_parse_every_id), hang-C61-stacks.log (rw10_webseed); 0 in 32 runs after (C61 and base). B64's BUG-72 (webseed Drop vs curl callback) is a plausible cause for the rw10 one. A pre-BUG-72 experiment with gdb (apt-get install gdb in a --cap-add=SYS_PTRACE container works) would settle it.
- Flakes seen under ASan load: bug25 announcer_udp (A68 BUG-77 pinned the clock), SessionTest_sessionIdValueSurvivesExpiry, TimerTest_DISABLED_restartWithDifferentInterval (379 ms vs 300 ms bound; compare with base under load before any GO).
- 30-minute soak-like run (PLAN RW-31 intro) not done: avoid soak names (target/soak*, soak-* images).
- heavyC1 was contended by an A68 gate during round 3 (W1 lost ~1h15m): another track used track C's slot.
- A worker earlier deleted untracked pre-rebase GS copies in its copy root (they were already committed in C61 6188a807).
- Left file target/sched/c61hm-run.sh (a worker's docker wrapper).
