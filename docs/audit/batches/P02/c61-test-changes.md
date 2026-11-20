# P02: test changes of C61 and of the 1:1 baseline (D-697 list)

## Sources
- C61 base: `git merge-base port C61` = 7ef247e7 (full 7ef247e7c822f9840b29257403962f47daee553b)
- C61 tip: b402ec30 (29 commits base..C61; 435 files changed, mostly docs, ci-logs, vendor/mio)
- port head at time of writing: ccb86919 (C61 is not on port)
- baseline tag `port-1to1-baseline`: 31c323be
- Method: `git diff` base..C61 over crates/ and tools/, `git log -S` per changed line to find the commit, `#[test]` / TEST! / TEST_F! name comparison per file. Read-only git only.
- Test code files touched by C61: crates/daemon/tests/rw25_daemon.rs (new), crates/daemon/tests/golden/rw25_dump_settings.json (new), crates/libtransmission/src/tests/net_test.rs, crates/libtransmission/src/tests/timer_test.rs, and `#[cfg(test)]` modules in crates/daemon/src/daemon.rs, crates/daemon/src/daemon_posix.rs, crates/libtransmission/src/peer_socket.rs, crates/libtransmission/src/tr_udp.rs. Other src files C61 touches (rpc_server.rs, session.rs, tr_lpd.rs, timer_ev.rs, sys_net.rs, utils_ev.rs) have diff hunks only outside their test modules (checked by hunk position against the `#[cfg(test)]` line).

## Part 1: C61

### 1. Removed tests
None removed by name. Per-file `#[test]`/TEST count: net_test.rs 40 -> 42, timer_test.rs 14 -> 28, rpc_server.rs 13/13, session.rs 4/4, tr_lpd.rs 10/10, tr_udp.rs 8/8, peer_socket.rs 4/4. In the daemon crate one test moved:

| test | base location | C61 location | commit | status |
|---|---|---|---|---|
| `sigfd_is_closed_once` | crates/daemon/src/daemon.rs:2302 (mod sigfd_tests, line 2297) | crates/daemon/src/daemon_posix.rs:199 (mod sigfd_tests, line 190) | 245e86d5 (RW-25); order restored by C77 (D-697 review c77-1a) | MOVED with the daemon rewrite (same name); body rewritten onto `SigGuard`. 245e86d5 dropped the second close path and opened the later pipe after the only close, which made the check unfalsifiable; C77 restored the old order (cleanup, later open, owner Drop, check). Not removed. daemon.rs gets a new test `stop_after_base_is_freed_is_a_noop` in its place (count 2 -> 2) |

Flag: no removal. The move is the one item the owner may want to look at, because the test body was rewritten (the `tr_daemon::cleanup_signals` and `daemon.sigfd_` it exercised no longer exist).

### 2. Changed or deleted lines in tests that existed at base
Line numbers are C61 (base in brackets).

| # | file:line | test | commit | class | old -> new |
|---|---|---|---|---|---|
| 1 | crates/libtransmission/src/tests/timer_test.rs:47-48 (base 46) | TimerTest::SetUp (fixture of all 14 old TimerTests) | 13fcfc46 | call form | added `<dyn crate::session_thread::tr_session_thread>::tr_evthread_init();` (libevent locking on, so timers can be dropped from other threads). Pure addition to the fixture, no old line removed, no expectation touched |
| 2 | timer_test.rs:676-677 (base 675-678) | BUG16a_failedEventAddKeepsTimerStopped | 13fcfc46 | call form | removed the reclaim of the libevent event: `let ev = (*timer).take_event_for_test();` and `libc::free(ev.cast());` -> comment "RW-31b: a timer has no libevent event of its own any more"; `drop(Box::from_raw(timer));` and `EXPECT_FALSE!(running)` unchanged. Reason: EvTimer no longer owns an event (test hook `take_event_for_test` deleted from timer_ev.rs) |
| 3 | crates/libtransmission/src/peer_socket.rs:549 (base 549) | handle_tests::drop_closes_the_descriptor | 7f5d760d | assertion/expectation (ignore attribute) | `#[cfg_attr(miri, ignore = "close goes through native libevent evutil_closesocket ...")]` -> `#[cfg_attr(miri, ignore = "close was a native libevent evutil_closesocket ... (now libc close; ignore kept until a Miri re-run ...)")]`. Ignore stays, only the reason text changed |
| 4 | peer_socket.rs:560 (base 560) | handle_tests::move_leaves_none_and_closes_once | 7f5d760d | assertion/expectation (ignore attribute) | same text change as 3; ignore kept |
| 5 | crates/libtransmission/src/tr_udp.rs:735-737 (base 728-731) | p6_u13_tests (the event_add_or_close failure test, IPv4 socket) | 13fcfc46 | call form (the assert line changes representation only) | `let mut ev = evhelpers::event_unique_ptr::default();` -> `let mut ev: Option<FdWatch> = None;` and `assert!(ev.get().is_null());` -> `assert!(ev.is_none());`. Same expectation (no watch after a failed add); the assert line is listed because it is an assert |
| 6 | crates/daemon/src/daemon_posix.rs:183-186 (base 373-) | error_tests::redirect_stdio_reports_missing_path | 245e86d5 | call form | `let mut error = tr_error::new(); assert!(!redirect_stdio(c"/nonexistent-bug52/none", &mut error)); assert!(!error.message().is_empty());` -> `let error = redirect_stdio(Path::new("/nonexistent-bug52/none")).expect_err("a missing path must fail"); assert!(!error.message().is_empty());`. redirect_stdio now returns Result; same input, same expectation (failure with a non-empty message) |
| 7a | daemon_posix.rs:198-214 (was daemon.rs:2302-2316) | sigfd_is_closed_once (moved) | 245e86d5 | call form | owner: `let mut daemon = tr_daemon::default(); daemon.sigfd_ = Some(sig_r.into());` -> `let daemon = DaemonRt::default(); let mut sig: Option<SigGuard> = Some(SigGuard { ev: null_mut(), fd: sig_r.into() });`. Reason: `tr_daemon.sigfd_` no longer exists; production owner is `Live.sig: Option<SigGuard>` (daemon.rs:168) and the daemon object is `DaemonRt` |
| 7b | same | sigfd_is_closed_once | 245e86d5 | call form | cleanup path: `unsafe { tr_daemon::cleanup_signals(&mut daemon, null_mut()) }` -> `drop(sig.take())`. Reason: `cleanup_signals` no longer exists; production cleanup is `live.sig = None` (daemon.rs:803). Null event kept (no-event branch of `SigGuard::drop`) |
| 7c | same | sigfd_is_closed_once | 245e86d5, restored by C77 | assertion/expectation | 245e86d5 opened the later pipe after the only close and removed the second close path (`drop(daemon)`), so the `read_exact` check could not fail. C77 restored the 1:1 order: cleanup, later pipe, then the owner Drop path `drop(sig); drop(daemon);`, then the check. Net change vs base: none in order or expectation |
| 7d | same | sigfd_is_closed_once | 245e86d5, restored by C77 | assertion/expectation (message) | `read_exact` message "fd of a later pipe was closed by Drop" -> "closed by a second close" (245e86d5) -> restored to "fd of a later pipe was closed by Drop" (C77). Net change vs base: none |
| 7e | same | sigfd_is_closed_once | 245e86d5, C77 | comment | "cleanup_signals and Drop both close sigfd_; the second close hits a reused fd" -> comment naming the new cleanup (`live.sig = None`) and Drop paths (`Live`, `DaemonRt`). Reason: old names gone |
| 8 | timer_test.rs:773-795 (new test RW31_repeatingAndSingleShotInterleave, not in base; changed after C61 tip by C77) | TimerTest::RW31_repeatingAndSingleShotInterleave | C77 (D-8301) | timing value (tolerance) | `r.start_repeating(milliseconds(40))` -> `milliseconds(300)`; `s.start_single_shot(milliseconds(100))` -> `milliseconds(750)`; comment 'deadline 100 ms ... 40 ms and 80 ms repeats ... 160 ms' -> 'deadline 750 ms ... 300 ms and 600 ms repeats ... 900 ms'; kept the old second comment line and added the new lines (reason, citing ci-logs/C69-timer-compare.txt). Reason: intervals scaled 7.5x (ratio 2.5 kept). The test fails only if the first repeat fires after the second one's deadline: the bridge then re-arms it at now+interval (timer_ev.rs, repeat arm in fire), so tolerated lateness of r1 = one interval, 40 ms -> 300 ms (lateness of r1). Measured max 84.4 ms (ci-logs/C69-timer-compare.txt). Earlier failure: 1 in 30 in C69-head-par-run11-full.log (`["r"]` vs `["r","r"]`). All EXPECT_EQ/ordering lines, the 4-repeat wait, the 5000 ms deadline and the 120 ms quiet sleep are unchanged |
| 9 | timer_test.rs:824-852 (RW31_timerSetFromInsideCallback, not in base; changed after C61 tip by C77) | TimerTest::RW31_timerSetFromInsideCallback | C77 (D-8303) | timing value (tolerance) | `b.start_single_shot(milliseconds(20))` -> `milliseconds(200)`; `a.start_repeating(milliseconds(50))` -> `milliseconds(500)`; comment 'a at 50 ms, b 20 ms later, a again at 100 ms' -> 'a at 500 ms, b 200 ms later, a again at 1000 ms'; added a 3-line comment. Reason: failed 1 in 600 under load; the order a,a,b is the correct deadline order if a1 runs later than interval_a - delay_b (30 ms); now 300 ms vs measured max 84.4 ms (ci-logs/C69-timer-compare.txt, target/sched/c77-1c-analysis.md). All EXPECT_EQ lines, the 5000 ms wait and the 150 ms sleep are unchanged |
| 10 | crates/daemon/src/daemon.rs:947 (base same body) | daemon.rs `write_pidfile_reports_full_device` | 245e86d5 (RW-25) | call form | `let mut error = tr_error::new(); let mut created = false; assert!(!write_pidfile(c"/dev/full".as_ptr(), b"12345", &mut error, &mut created)); assert!(created); assert!(!error.message().is_empty());` -> `let failure = write_pidfile(b"/dev/full", b"12345").expect_err("a full device must fail"); assert!(failure.created); assert!(!failure.error.message().is_empty());`. write_pidfile returns Result<_, failure{created, error}>; same input, same three expectations (fails, created, non-empty message) |
| 11 | timer_test.rs:773-798 and 827-858 (C77 rebase round 3 head; both tests not in base) | TimerTest::RW31_repeatingAndSingleShotInterleave, TimerTest::RW31_timerSetFromInsideCallback | C77 (D-8306) | timing value (scale) | Interleave: added `let k = i64::from(test_deadline_scale());` and a 2-line comment; `start_repeating(milliseconds(300))` -> `milliseconds(300 * k)`; `start_single_shot(milliseconds(750))` -> `milliseconds(750 * k)`; 4-repeat wait deadline `milliseconds(5000)` -> `milliseconds(5000 * k)`; quiet sleep `sleepMsec(milliseconds(120))` -> `milliseconds(120 * k)`. SetFromInsideCallback: added `let k = ...` and a 2-line comment; `b.start_single_shot(milliseconds(200))` -> `milliseconds(200 * k)`; `a.start_repeating(milliseconds(500))` -> `milliseconds(500 * k)`; wait deadline `milliseconds(5000)` -> `milliseconds(5000 * k)`; sleep `milliseconds(150)` -> `milliseconds(150 * k)`. Reason: D-19007 asked the margins to scale with TR_TEST_DEADLINE_SCALE (HK-22, now on `port`); every timing value of a test is multiplied by the same k, so the ratios (2.5, 500/200), the order and the tolerated lateness (300*k ms) keep their relation, and the wait deadline (otherwise 4*300*k > 5000 at k = 5) still covers the last fire. All EXPECT_EQ / order lines byte-identical; k = 1 gives the old values. RW31_timerArmedInCallbackUsesCurrentTime unchanged: its margin is structural (b >= a2 + 20 ms whatever the lateness), not a tolerance |

Other lines in test files: net_test.rs has additions only (42 lines, 2 tests); timer_test.rs other changes are additions (364 lines). No pre-existing assert, expected value, timeout or tolerance in these files was changed.

### 3. Added tests (counts)
| file | added tests |
|---|---|
| crates/libtransmission/src/tests/timer_test.rs | 14 (RW31_* golden and bridge tests; 6 golden pinned on libevent first, 8 added with the bridge/review fixes); +1 by C77 (D-8303): RW31_timerArmedInCallbackUsesCurrentTime (pins DEV timer_ev.005) |
| crates/libtransmission/src/tests/net_test.rs | 2 (rw31a_evutil_socket_helpers, rw31a_is_ip_address_with_optional_port_table) |
| crates/daemon/tests/rw25_daemon.rs (new file) | 7 `#[test]` + golden crates/daemon/tests/golden/rw25_dump_settings.json |
| crates/daemon/src/daemon.rs (cfg(test)) | 1 (stop_after_base_is_freed_is_a_noop) |
| crates/daemon/src/daemon_posix.rs (cfg(test)) | 0 new (sigfd_is_closed_once arrives by move) |
| total | 24 |

### Verdict (C61)
removed 0 (1 test moved with a rewritten body: sigfd_is_closed_once), changed call-form 6 listed items (#1, #2, #5, #6, #7, #10), assertion/expectation 2 (#3, #4: ignore reason text only, ignore kept). Total listed items 8. No test removed. #7 (sigfd_is_closed_once) lost its effective check in 245e86d5 (second close path dropped, later pipe reordered); restored by C77, net change vs base is call form only (7a, 7b, 7e).

## Part 2: baseline short form (tag port-1to1-baseline vs port)

Pointer: /Users/amartins/Desktop/1um/rusty-transmission/ci-logs/tests-kept-V66.md (776 baseline names; 772 present, 2 renamed/moved, 2 removed). Not redone.

### (a) Decision rows for the 2 removed tests
- `shim::global::tests::lazy_once_and_mutable` and `non_sync_payload_in_static`: neither name appears in DECISIONS.md, DEVIATIONS.md, UPSTREAM_BUGS.md or LEDGER.csv (grep on `port`).
- Covering row exists by subject: DECISIONS.md D-6240 (COORD 56): "UNS-01 rest done: shim/global.rs removed with its Rc test and its compile_fail doctest (commit 82379136) ... The tests and doctest belonged to the removed type, so they go with it". Also LEDGER.csv row UNS-01 (rest: delete shim/global.rs) and docs/audit/batches/A56/UNS-01-rest-note.md. Note the commit id differs from V66's bc9a760f (82379136 in D-6240); likely a rebase, not checked.
- Under D-697 these two are test removals; D-6240 predates D-697 and does not say "no replacement test". No deviation row (DEVIATIONS.md has none). Flag for PORT-02.

### (b) Further baseline tests lost between 07a54259 and port head
Grep-based, over crates/ and tools/ (`#[test]` fn names after the attribute, plus TEST!/TEST_F!/TEST_P! suite.name). 95 files at the tag hold baseline tests (721 grep-visible names). Names found at 07a54259 but absent at port: 0 (1298 names at 07a54259, 1299 at port). Baseline names absent at port: the same 3 as V66 (the 2 removed, plus gzip_round_trip which was split into two cases). No further disappearance.

### (c) Changed lines in pre-existing tests, tag -> port (heuristic)
Heuristic: lines removed or replaced between the tag and port (`git diff -U0`) in test files (any `/tests/` dir, `*_test.rs`) and, for src files, in lines after the first `#[cfg(test)]` of the tag version. A removed line containing assert / expect / EXPECT / ASSERT / `#[ignore` / `ignore =` / timeout counts as assertion/expectation; every other removed line counts as call form (including comments and blank lines). Added lines are not counted separately. It over-counts call form (reformatting, comments) and can misclassify; it is a screen, not a review. peer_mgr_wishlist_test.rs (3642 call-form lines) is almost certainly a mass rewrite or reformat and needs a manual look.

Totals: 62 files, 5498 call-form lines, 552 assertion/expectation lines.

| file | call form | assertion/expectation |
|---|---|---|

(lt/ = crates/libtransmission/src/.)

10 files with the most assertion-style changed lines, and the commits that touched each (`git log --format=%h port-1to1-baseline..port -- <file>`):

| file | assertion lines | commits |
|---|---|---|
| lt/tests/peer_mgr_wishlist_test.rs | 182 | ec3902e4, 75849437, 3539e074, cf57b788, b0cbd151, f7532766 |
| lt/tests/rename_test.rs | 32 | dbaaa0f2, 2819c4b0, 9dbda94b, 4f4f37b1, cf57b788, a12c6e14, 96722855, ef01c2cc, 8e59ce7a, dc133064, eb7b0b25, f79818f0 |
| lt/tests/completion_test.rs | 30 | 3839a956, 6d98f1a5, 772b7c15, 7e818b0e, 471f57d3 |
| lt/tests/dht_test.rs | 25 | 544b712a, 80fa77de, 26e94ca9, 04c993e7, f802d227, 71621c8f, a0069bf3, 7d8fc6eb, 7a542898, f4c00e42 |
| lt/tests/torrents_test.rs | 24 | 3839a956, 4f4f37b1, cf57b788, 45ee52ed, b5e01215, f79818f0 |
| lt/tests/timer_test.rs | 22 | d1a464e9, b5e01215, 34335bd2, a0069bf3, 11a858cc |
| lt/tests/file_piece_map_test.rs | 21 | 2819c4b0, 772b7c15, cfd07b67, 0be402b1 |
| lt/tests/handshake_test.rs | 19 | bbf8c36f, 829e6355, fefa3176, daa39789, 35022ee5, 791641bb, e11917f1, 7efe50b1 |
| lt/tests/strbuf_test.rs | 17 | f79818f0, 60321d75, 0a2d8273 |
| lt/tests/announcer_udp_test.rs | 16 | d9802852, 6bdb0cf4, 5f5fba74, 52bdd71d, b215a599, f3d76779, 2819c4b0, dd047678, 03043ec2, 441034e5, 34335bd2, 791641bb |

### Verdict (baseline)
Tests removed since the tag: 2 (shim::global lazy_once_and_mutable, non_sync_payload_in_static), both with a subject-removal row (D-6240) but no test-named row; nothing further lost up to port head; (c) is a heuristic screen of 552 assertion-style and 5498 call-form changed lines in 62 files, not a per-line review. A per-line list for the baseline is PORT-02's job.
