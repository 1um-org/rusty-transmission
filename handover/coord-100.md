# COORD 100 handover (track C, cell C100 = RW-31f): S0-S2 done, S3 in work

Written at about 250k context on the OWNER's order, before S2 acceptance (its mutations are still owed) and before S3 reported.
Branch for records and design: `C100-D` (all D-lines, design, reviews). Code chain: `C100-S0` -> `C100-S1` -> `C100-S2` -> `C100-S3`.
Everything is on port 34b6d4e3 (port now eef63d4d, docs only since). Worker rules: target/sched/c100-worker-rules.md (pass the path in every task).

## State per stage
| stage | branch / commits | reviews | status |
|---|---|---|---|
| design | C100-D: r1 67e7a3e2 .. r4 2e248373; addendum S1/S2 5a6e7001 | design-review-1 (REJECT), -2, -3, -addendum (all in docs/audit/batches/C100/reviews/) | accepted (D-10605, D-10607) |
| S0 goldens | C100-S0 6230e014, cde5ffa6, fb84fd42 | record S0-goldens.md | 50 tests, 33/33 goldens killed on the old code; unsafe tests +47 |
| S1 ev_loop.rs | C100-S1 02ea2512, 62050cf7, bb7959c4 (+ logs b32daba9, review 65c004b6) | code-review-S1 (FIX), code-review-S1-r2 (ACCEPT) | accepted D-10609; record S1-native.md; ev_loop.rs 11, timer_ev.rs 10, unit tests 43 |
| S2 flip | C100-S2 713eb94c..daf0d8d5 (on 65c004b6) | code-review-S2 (FIX, text only), cross-thread-drop-S2 (ACCEPT) | NOT yet accepted: owes (d) mutations and the fix commit; record S2-record.md, S2-handoff.md |
| S3 crate | C100-S3 on daf0d8d5 (uncommitted at writing) | none yet | worker 100-S3b running |
| S4a-d, S5 | not started | | |

Measured unsafe (count-unsafe.sh): port base 1911 at design time; after S0 1958 (tests); S1 adds production +11 (ev_loop) +1 (timer_ev native branches) and tests +43; S2 total 2050 -> 2025 (session_thread.rs 21->4, timer_ev.rs 10->6, utils_ev.rs 7->3). Design target production about -37 overall.

## Running workers and what they owe (they report via the OWNER)
- 100-S2m (opus, slot target/heavyC2.lock, worktree target/wt/C100-S2): D-10610 (d): N mutations of the T goldens and R1-R15 on the flipped driver, K10 mutations on T6/T9/T11; output docs/audit/batches/C100/S2-mutations.md + ci-logs/C100-S2m-*.log on C100-S2. Every golden must be killed by a distinct mutation.
- 100-S3b (opus, slot target/heavyC1.lock, worktree target/wt/C100-S3): finish S3 per design sec. 4 S3, D-10601 Q-A, D-10611 Q-E evidence form (vendor diff equality with the port baseline; baseline log ci-logs/C100-S3-vendor-baseline-port.log in that worktree), u10d lock only cmake/tr-libevent-sys removed; workspace test vs S2's 2337/0/12; S3-record.md, S3-handoff.md.
Release each heavy slot (`rmdir`) when its worker reports and no next task reuses it.

## Next steps (in order)
1. S2 fix commit (sonnet, on C100-S2 after S2m reports): code-review-S2 Q1 (S2-record sec. 5 and BUG-95 list: ip_cache.rs:530 is created on the tr_sessionInit caller thread, session.rs:8506, dropped on the tr_sessionClose caller thread, 6894; callbacks on the session thread; ordered hand-offs), Q2 (false comment session_thread.rs:282-285 and K9 row; deviation row text in the review: upstream crashes on NULL base, event.c:1925), Q3 daemon SAFETY texts daemon.rs:121, 909, daemon_posix.rs:183 to the loop-thread contract, Q4 list the 4 daemon `unsafe` blocks around now-safe calls by line for S4a, Q5 record count fixes; cross-thread X1 (assert the once_now result, session_thread.rs:568), X3 (timer start on a freed base, timer_ev.rs:212-215), X4 (arm_timer `make` dropped under `state`), X5 (daemon wording). Then accept S2 (D-line) if S2m kills all.
2. Rebase C100-S3 onto the fixed S2; then the S3 CHECKPOINT (D-10600 Q4): G0 (scripts/ci.sh; read .rc, grep "CI PASSED", steps [a]-[h]), full `scripts/asan.sh test` rc 0, hang loops 90 (copy docs/audit/batches/C97/hang-loop.sh to C100 with rw31f ids, split in design sec. 5; reduced no-ptrace stacks D-19052), daemon loops 390, race 500, close 300 (ci-logs/C97g2-loops.sh form), W22 50/50. A checkpoint failure stops S4 merging until explained. Load < 20 at start, recorded; >= 20 GiB free (56 GiB at writing).
3. S4a-d (fresh worker each, all after S2; independent of each other):
   - S4a daemon native: daemon.rs/daemon_posix.rs per design sec. 4; AssertSend form chosen (D-10601 Q-D; S4a -9; SAFETY: created/used/dropped on the daemon loop thread; the cross-thread drop review must confirm); SigGuard::new runtime key check + kept test module appended after daemon_posix.rs:312 (D-10606); remove the 4 now-safe `unsafe` blocks.
   - S4b RS-12 driver spots: tr_udp.rs event_callback/registration, tr_lpd onCanRead; NOT open_udp_socket 363-409 (RS-12 skip "kept: merging the twin departs from upstream's structure", upstream tr-udp.cc:170-214, 216-261).
   - S4c loop registry: R1 (`&mut session_thread_` retag on the curl thread) and the run/queue/lock part of RW-19 item 3; registry removal after join, then drain (slot marked session_thread.rs:445, before `work_queue_event_ = None`); registry-miss rule per caller; rpc_server.rs/peer_io/tr_udp event_base derefs. B101 lands near session.rs 8494 first.
   - S4d getaddrinfo: sys_getaddrinfo at announcer_udp.rs and tr_dht.rs (re-locate after B101); D-10608: the two BUG-96 dht_test tests run under Miri permanently (seam at get_nodes_from_name, tr_dht.rs:1425) and join scripts/miri.sh; names/line in docs/audit/batches/B101/ BUG-96 record.
4. S5 records (haiku from the diffs): DEVIATIONS rows (design sec. 6 + S2-record + X2 row: peer_io.rs:1112/1122 holds the session lock while an IoWatch drop waits for its running callback; bounded; pre-existing; not widened), UPSTREAM_BUGS (none expected), LEDGER, PLAN RW-31f status, UNS-19/RS-12 status, PLAN text "delete lock_raw" corrected (they stay, D-10600 Q3; DC-02 candidate), new RW-19c plan entry (D-10600 Q1: items 1, 12, data part of 3; track A; item texts moved), BUG-95 plan entry in PLAN-units-bugs.md (D-10604 + the S2 capture list incl. ip_cache), unit record stating why loop entries/timeval fns are `unsafe fn` with per-file counts before/after (D-10603), the test-line change list (D-10600 Q2) and the evbuffer "no counterpart" note (D-10602), the T11 bound note, the u10d full-regeneration note (D-10611).
5. Final full G-set on the base the OWNER names: fmt, devcheck, count-unsafe; G0 + test-names.py; unsafe production/tests split; full ASan rc 0; GPe, GRPC, GK, GS 52, GL, GP; hang loops 90; daemon loops 390; race 500; close 300; W22 50/50; signal parity (docs/audit/batches/C87/sigparity.sh; same 6 known lines); Miri; GDC `NO_CACHE=1 scripts/docker-ci.sh` both platforms + `scripts/amd64-tests.sh`; Q-A proof run of the separate crate's tests. Chain: B101 (code 9cfddafc; open rw31d_access ASan finding, COORD 103) and A91 (3d05d338) land before C100; rebase over them (watch tr_dht.rs 891-892/995-996, session.rs 547-662 and ~4404/8494, web.rs). RS-17 is being prepared on track B. Landing: `git rebase --onto port <stacked base>`, code equals gated commit, pre-checks, ff under target/port.lock; co-author grep empty.

## Rulings (all on C100-D DECISIONS.md)
D-10600 (Q1-Q6: RW-19c split; 16 test lines; no test retired, link tests migrated, lock_raw stays; Q4 final G-set + S3 checkpoint; Q5 D-647 grants; Q6 ev_loop.rs), D-10601 (Q-A separate crate; Q-B open_udp_socket skip; Q-C ranges; Q-D AssertSend), D-10602 (S0, evbuffer no-counterpart), D-10603 (r3; Q-E comment only; unsafe fn record), D-10604 (BUG-95, home A94 step 1), D-10605 (r4 accepted), D-10606 (Q-G daemon_posix test module), D-10607 (addendum accepted; M3 option (a)), D-10608 (S4d Miri for BUG-96), D-10609 (S1 accepted), D-10610 (S2 delivered; OWNER (c), (d)), D-10611 (Q-E evidence form). OWNER lines: D-19056, D-19057. Free: D-10612..D-10699.
D-647 grants: target/sched/inflight-C.txt (C100 block, line numbers of port 94df0eef / A98 c8a872f2; re-locate). Off limits: A91 (peer_mgr.rs, torrent.rs, web.rs ~337, session.rs ~4404), B101 (session.rs 547-662, announcer.rs, tr_dht.rs 891-892, 995-996). After landing, RW-19c wave 2 takes tr_lpd.rs 546-552, 628-652, 1353 and a web.rs part depending on S4c.

## Gotchas
- Every worktree needs the upstream copy for builds (rulebook rsync); tell workers the exact command; they delete it and recreate the empty dir.
- Workers past ~150k must not get new tasks (OWNER); one stage per fresh worker with the previous hand-off note.
- DECISIONS.md / LEDGER.csv rebase conflicts are appends: keep both sides; LEDGER RW-31f row: keep the newest version.
- devcheck fails (e-locator) without an upstream copy: not a finding.
- B99/A98 landed; my rebases of C100-D/S0/S1 onto 34b6d4e3 are done; S2 and S3 are on it.

## Slips and denials (for the user's list)
- No command was denied in C100. The S0b "refused git add" was git's own pathspec error (worker misworded); the worker then used `git mv` (not a slip since nothing was denied); a non-building commit was squashed by me with a soft reset.
- Reviewer 100-RV7 ran one read-only grep with a `for` loop (shell error before running).
- My early task to the build checker 100-B1 omitted the upstream copy step (one wasted build).

## Worktrees and branches that must stay
Worktrees: target/wt/C100-D, C100-S0, C100-S2 (S2m running), C100-S3 (S3b running). Branches: C100-D, C100-S0, C100-S1, C100-S2, C100-S3 (code chain), and review branches C100-RV1..RV8 (content cherry-picked to C100-D; deletable after landing). Heavy slots held: target/heavyC1.lock (S3b), target/heavyC2.lock (S2m). Disk free 78 GiB at start, 56 GiB now.
