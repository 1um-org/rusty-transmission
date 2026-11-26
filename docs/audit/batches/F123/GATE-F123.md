# GATE-F123: final full test before push (COORD 123, D-19089)

Commit under test: 58b65edb9 (= `port` = local `main` after `git fetch . port:main`; code equal to d2f21dd17 and to the B118 gated head). Worktree target/wt/A98-S9 (detached). Logs under ci-logs/ (`*F123*`), every .rc read by COORD 123. Lanes ran in parallel on heavyB5, heavyC1, heavyC2 (gpe2.lock and gk.lock for their gates). Loads are 1-minute `uptime` figures at start / end.

| Gate | Command | Figures (F123) | Baseline | Verdict |
|---|---|---|---|---|
| Pre-checks | fmt, clippy -D warnings, check --all-targets, devcheck, gen-mods --check, `bash scripts/b111-linecheck.sh`, lint-on workspace + dht (`RUSTFLAGS="-W unsafe_op_in_unsafe_fn" cargo check`, own target dir) | 8 × rc 0; devcheck 0 findings (1988 rows, 305 withdrawn); lint-on 0 E0133, 0 unsafe_op_in_unsafe_fn | B119 pre-checks all rc 0 | PASS |
| G0 | `scripts/ci.sh` | rc 0, CI PASSED, 2465/0/27 summed over all test binaries; load 10.36 / 2.65 | B119f 2465/0/27 | PASS |
| test-names | `scripts/test-names.py` vs ci-A114g2.log both ways, and vs ci-B119f.log | output identical to hk57-new-A114-vs-B119f.out / hk57-new-B119f-vs-A114.out (MISSING only tr-libdeflate-sys crc32_check_value, same 8 added keys); vs B119f: 0 missing either way | B119 | PASS |
| Unsafe | `scripts/count-unsafe.sh` | 2554 (1440 + 1114), SAFETY 2599 | 2554 / 2599 (port after HK-55/HK-58) | PASS |
| Full ASan | `scripts/asan.sh test` | rc 0, 244 groups, 0 sanitizer error lines; load 2.26 / 10.50. No "=== asan build" section: see note A | B119f rc 0, 244 groups | PASS (tie shown, note A) |
| GP | `scripts/difftest-parsers.sh` | rc 0, equal from "generate corpus" on; load 3.09 / 5.42 | gp-B86 / GP-B119 | PASS |
| GL | `scripts/difftest-lib.sh` | rc 0, 580/574/6, 57 unclassified (known); load 5.15 / 5.32 | GL-B119 (the worker's gl-B92 compare was a no-op; equality stands on GL-B119) | PASS |
| GRPC | `scripts/rpc-diff.sh` | rc 0, 2944/2701/243, 29 classes; results json vs grpc-A114g-results.json: 5551 lines each, differs only in date, git_head, daemon path (lines 3, 4, 8) and 6 lines (5007, 5024, 5041, 5058, 5305, 5356) that are byte-equal with seconds_active masked (2→1 ref, 14↔13 rust: elapsed run time); load 5.32 / 8.72 | grpc-A114g | PASS |
| GK | `scripts/disk-compat.sh all` (gk.lock) | rc 0, 57 pairs / 41 view differences, filtered log equal to gk-B119; load 8.7 / 14.06 | A114g / gk-B119 | PASS |
| GS | `scripts/swarm.sh` (52 scenarios, PROJ=swb, LOG_SUFFIX=-F123) | rc 0, 52/52 status=PASS, RESULT lines equal to gs-A114g; load 13.33 / 2.12 | gs-A114g | PASS |
| GPe | `scripts/difftest-peer.sh > ci-logs/GPe-F123.log 2>&1` (gpe2.lock) | rc 0; compact 2746/2746/0, bitfield 3029/804/2225 (5), clientid 3608/3550/58 (1), mse 2947/2947/0, announce 2968/1823/1145 (3), scrape 2685/2522/163 (1), msgs 1900/1607/293 (7), handshake 1572/1572/0; 0 crashes; load 2.28 / 12.96 | gpe-A114g / GPe-B119 | PASS |
| Hang loops | docs/audit/batches/A106/hang-loop-a106.sh | overall_rc 0, 31 ids, 270/270 pass, 0 fail, 0 hang; the 11 B119 ids are identical (90/90, same serial/parallel counts); the 20 extra ids (s4_*, a106_bug*, a106_hk46, a106_timer_test) all pass; load 2.23 / 0.45 | B119 90/90 | PASS (superset) |
| Daemon / race / close / W22 | docs/audit/batches/C100/loops.sh (TAG=F123) | rc 0, .fail empty. Daemon 390/390 per-run lines `rc=0 hang=no`. Race, close, W22: each 1 test ok, rc 0; rounds are set by loops.sh env (:48 RW31E_RACE_ROUNDS=500, :51 RW31E_CLOSE_ROUNDS=300, :55 RW31D_CLOSE_ROUNDS=50), read by rw31e_daemon.rs:274 / :240 and rw31d_web_listener.rs:748 (defaults 10 / 20 / 50). The logs show no per-round lines; durations tie them to the round counts: race 496.89 s (B119 461.56 s), close 346.20 s (342.51 s), W22 47.93 s (46.79 s); load 0.41 / 0.09 | B119 390 / 500 / 300 / 50 | PASS |
| Signal parity | docs/audit/batches/A106/sigparity-a114.sh | rc 1, 4 cases DIFF with only the 6 known stdout lines each; log identical to sigparity-B119.log except the head line and the /scr timestamps | sigparity-B119 | PASS |
| Miri SB | `MIRI_EXTRA=-Zmiri-seed=1001 scripts/miri.sh` (17 A114g modules, A106/A114g-miri.sh:8, MIRI_JOBS=4) | rc 1; rows from this run (miri-sb-F123.rows.txt): UB 6, test-failed 17, clean 125, ffi 2, ignored 6, unsupported 11 = 167; load 4.3 / 5.6 | B119 SB: UB 6, test-failed 20, clean 122, ffi 2, ignored 6, unsupported 11 | PASS (note B) |
| Miri TB | same + MIRI_TREE=1 | rc 1; rows (miri-tb-F123.rows.txt): UB 3, test-failed 18, clean 127, ffi 2, ignored 6, unsupported 11 = 167; load 3.91 / 10.96 | B119 TB: UB 3, clean 120, test-failed 25 | PASS (note B) |
| amd64 lane | `scripts/amd64-tests.sh` | rc 0, AMD64-TESTS PASS passed=2463 failed=0 ignored=27 binaries=66; load 12.40 / 6.00 | B119 2463/0/27 | PASS |
| GDC + real-torrent smoke | not re-run | stands on P122b `port` d2f21dd17 (docker-ci NO_CACHE both arches PASS, real-torrent smoke PASS); code unchanged since (d2f21dd17..58b65edb9 touches DECISIONS.md, handover/, ci-logs/ only) | – | stands |

## Notes
A. ASan tie (OWNER ruling). asan.sh builds (:123) only when test-bins.tsv is missing; `--list` (:159) and `--no-run` (:184) recompile what is stale. target/linux-asan/asan-out/warmup.log (mtime 07:20) holds 29 Compiling lines, including libtransmission and daemon, each followed by "Finished `test` profile"; the worktree reflog shows the checkout to 58b65edb9 at 07:18:22; test binaries mtime 07:19-07:20; no dirty source. The binaries were built from 58b65edb9.

B. Miri (OWNER ruling). B119's Miri ran on code baf3b6b98; `git diff --stat baf3b6b98 58b65edb9 -- crates shim` = announcer_udp_test.rs and bug86_regress.rs only (from 0810efde1 also daemon tests and bug110_regress.rs); none is in the 17-module set. Same code, seed, script and module set gave different rows in two runs, so the row differences are run-to-run timing (real clock), not a code effect.
- UB only the expected bug100 rows: SB 6, TB 3 (= baseline). No new failing row except TB TimerTest_destroyedTimersStop at timer_test.rs:656 "0 vs 1", the recorded HK-54 assertion.
- Fail-to-pass rows, open timing findings: SB TimerTest_repeatingStop (HK-47), TimerTest_destroyedTimersStop (HK-54), TimerTest_RW31_timerSetFromInsideCallback (HK-56); TB repeatingStop, rw31f_golden f1e_w/f1h/l2/l5b/t2/t7 (HK-54 load rows), t6.
- HK-56 row alone on head, seed 1001: 3/3 clean (miri-F123-hk56-{1,2,3}.log; rc 1 comes from grep under pipefail, failing rows 0), plus one no-seed control, clean. Mechanism: b is armed from Instant::now() (timer_test.rs:850 → timer_ev.rs:626 → ev_loop.rs:1096); the order flips to a,a,b only when a1 reaches :850 more than 300 ms late. Passing runs took 3.08-3.22 s; B119's failures took 5.17-6.60 s (miri-p4.log:34576/34678/34782/35009). In this run's TB the row failed again, a,a,b in 4.43 s. The involved code is unchanged since B119.
- New fact: seed 1001 does not make the timer rows deterministic.
- bug100 late_old: SB message is now the dangling-pointer variant (sys/alloc/unix.rs:71) instead of the data race (vec/mod.rs:965), same row. The dangling-pointer variant is on record under TB: ci-logs/miri-A114g-tb.log:148, docs/audit/batches/A106/C100b-miri-tb.log:127. Earlier SB records show only the data-race variant. Open timing finding.
- HK-59 (tooling finding): scripts/miri.sh's "=== summary" (:89) counts the whole appended target/linux-nightly/miri-results.tsv, not the current run: this run's SB summary read 169 rows, clean 126, test-failed 18 (2 older rows). The figures above are this run's rows only. Per-test rows go only to ci-logs/miri-p4.log (:76), which gate workers restore. No script change now.

## Refusal
123-5 (Miri rows): refused by the auto-mode classifier, "Destructive or Unwanted Actions". The command was a grep/sed/sort pipeline over target/linux-nightly/miri-out/tests__*.txt and ci-logs/miri-sb-F123.log. It wrote f123-nonfail.txt and f123-fail.txt to the session scratchpad under /private/tmp, a slip against the brief. Not redone in any shell form. Per OWNER ruling the view was taken with the Grep/Read tools and the rows file was written with Write.

## Slips
- Line-check: first call rc 126 (script not executable), re-run as `bash scripts/b111-linecheck.sh`, rc 0; the first log was overwritten.
- Lint-on: the B119 command was not found; it was run as `RUSTFLAGS="-W unsafe_op_in_unsafe_fn" cargo check` with its own target dir.
- Two lanes in one worktree restored the shared tracked logs (ci-logs/amd64-tests.log, ci-logs/miri-p4.log) while the other lane was running. The 07:50:08 restore of miri-p4.log hit the hk56-2 row run (07:49:37-07:51:48): miri-p4-F123-hk56-2.log is partial (200 bytes short). That run's own log miri-F123-hk56-2.log is complete (failing rows=0). The other p4 copies are whole.
- The first ASan worker stopped on the missing build section; Miri was continued by later workers (123-4, 123-5 refused, 123-6).
- Hang loops ran the script's full current set (31 ids, 270 runs), not only B119's 11 ids; the 11 are identical.

## Verdict: PASS
