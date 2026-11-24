# A106 gate (gate worker 114-G1), gated head 474a8ef5e, branch A106-E3

Heavy slot heavyA2. Load = host `uptime` 1-minute figure. Gate STOPPED after the G0 failure (no re-run, ASan and test-names not run).

| Run | Command | Result vs base | Log | Load start/end | Disk free |
|---|---|---|---|---|---|
| G0 | `scripts/ci-inner.sh` in `docker run -d --name swa-a114-g0` (dev.sh mounts/env), `docker wait` | FAIL: .rc = 101, CI PASSED count 0. Steps [0] gen_mods (103 modules, 184 test modules), [a] fmt, [b] build --workspace --all-targets ran; step [c] `cargo clippy --workspace --all-targets -- -D warnings` failed: 10 errors, "calls to `std::ptr::drop_in_place` with a pointer to a value that implements `Copy` does nothing" at crates/libtransmission/src/session.rs:3474 (macro tr_session_drop_fields, expanded at :6886 via with_tr_session_fields), `could not compile libtransmission (lib) due to 10 previous errors`. No test ran; no summed counts (base 2373/0/12). | ci-logs/ci-A114g.log, .rc (ci-A114g.log.rc) | 18.22 / 19.71 | 83 GiB after |
| unsafe | `scripts/count-unsafe.sh` | rc 0, TOTAL unsafe=2450 SAFETY=2494 (expected 2450); split by `/tests/`: production 1381, tests 1069 | ci-logs/count-unsafe-A114g.log | 20.20 (not a gate run) | - |
| test-names | not run (no new test log) | - | - | - | - |
| Full ASan | not run (gate stopped at G0 failure) | - | - | - | - |

Notes: load before the G0 start was above 20 (21.31, 22.96, 20.66, 20.05) and dropped to 18.84 after ~5 checks. Container swa-a114-g0 removed by name. target/linux kept.

## Run 2 on 0ba2ba9a9 (gate worker 114-G1b), heavy slot heavyA2

First attempt was LOAD-BLOCKED (10 checks, 31.19 down to 26.64); resumed at load 3.06. All runs passed.

| Run | Command | Result vs base | Log | Load start/end | Disk free |
|---|---|---|---|---|---|
| lint-on | `scripts/dev.sh env RUSTFLAGS="-W unsafe_op_in_unsafe_fn" cargo check --workspace --all-targets --message-format short` | rc 0; unsafe_op_in_unsafe_fn lines 0; E0133 4 lines, all crates/tr-dht-sys/tests/link.rs (36, 39, 45, 63), none in other crates | ci-logs/lint-on-A114g2.log | 3.06 / 7.01 | 121 GiB |
| G0 | `scripts/ci-inner.sh` in `docker run -d --name swa-a114-g0b`, `docker wait` | .rc 0, CI PASSED count 1; summed 2458 passed / 0 failed / 27 ignored (cell 2373/0/12: +85 passed, +15 ignored, all new ignored are Miri model cases with reason "run by scripts/miri.sh" or "by design (run with --ignored)": bug100_miri_model 11, bug106_model 2, rw19d_model 2) | ci-logs/ci-A114g2.log, .rc | 6.61 / 2.16 | 118 GiB |
| test-names | `scripts/test-names.py --base ci-B113g.log --new ci-A114g2.log` | rc 0: base=2385 new=2485 missing=0 not_ok=5. Not-ok: libtransmission shim::strings::write_tests (2) and SessionTest_honorsSettings (known stderr-split class, same as base) and daemon bug107_g2_save_waits..., bug107_s1_contended_check_waits... (stderr log lines interleave with the status line, so the name is not parsed; the test binary result line shows 0 failed) | ci-logs/test-names-A114g2.log | - | - |
| unsafe | `scripts/count-unsafe.sh` | rc 0, TOTAL unsafe=2450 SAFETY=2494; production 1381, tests 1069 (as expected) | ci-logs/count-unsafe-A114g2.log | - | - |
| Full ASan | `scripts/asan.sh test` (IN_CONTAINER=1, CARGO_TARGET_DIR=/w/target/linux-asan, ASAN_JOBS=4, ASAN_TEST_TIMEOUT=500, `docker run -d --name swa-a114-asan2`) | rc 0; 241 groups vs base 218; all 218 base rows identical (name, rc, class; 217 clean + ip_cache rc=1 allowed row); 23 new groups, all rc=0 clean (bug95..bug112 regress/model, hk46_regress, rw19c_wave2_regress, rw19d_model/regress); no harness or harness-test class line | ci-logs/asan-A114g2-full.log, .rc | 3.25 / 3.21 | 113 GiB |

Notes: containers swa-a114-g0b and swa-a114-asan2 removed by name; tracked ci-logs/asan-p4.log (overwritten by asan.sh) restored with git checkout. One `git checkout -- ci-logs` (directory) was used after the G0 run to restore tracked logs. target/linux and target/linux-asan kept.

## Miri (gate worker 114-G3), heavy slot heavyA2

Script docs/audit/batches/A106/A114g-miri.sh in `docker run -d --name swa-a114-g3miri` (removed), `docker wait`; head f57834a90, nightly-2026-11-10 (miri ac8310ba64), MIRI_JOBS=4, 300 s per test, default seed, built from scratch in target/linux-nightly. Load start 2.58 (16:55), at checks 5.7 to 17.7 (G4 ran beside), end 14.88 (17:45). Part 1 = `scripts/miri.sh` over 17 modules (timer_test, bug95/98/98_panic/103 regress, rw31f_ev_loop_unit/loop_cases/golden, bug100_miri_model, bug102, bug102b, shim::conc, bug108 regress/condvar/mutex, bug106_model, rw19d_model), 167 rows each flavour. Part 2 = the 4 #[ignore]d base models with `--ignored` (form of J1-miri-ignored.sh). Part 3 = bug108 many-seeds 0..64 (h1 default rate; p3 rate 0.02), form of R108c-ms.sh. Logs ci-logs/miri-A114g-{sb,tb}{,-ignored,-seeds}.log (+ .rc, .tsv for part 1).

| Class | SB | TB |
|---|---|---|
| clean | 124 | 127 |
| ignored (native DISABLED cases) | 6 | 6 |
| unsupported / ffi | 11 / 2 | 11 / 2 |
| test-failed | 18 | 18 |
| UB | 6 | 3 |

UB rows are all bug100_miri_model old-form cases, exactly the header's expectation: SB close_old, close_new, close_drop_impl, ctor_roundtrip, fa_transmute, late_old; TB close_old, ctor_roundtrip, late_old. No UB in any fixed form, timer, loop, session-drop regress, shim::conc or bug108 row. Part 2 (expected UB, M-cases): SB 4/4 UB (b106_m5_base_direct_write, b106_race_base_direct_write, rw19d m1, rw19d m5); TB 3 UB (both bug106 base, rw19d m5) and rw19d m1 ok (as the model header says). Part 3: bug108 h1 and p3, seeds 0..64, SB and TB, rc 0 (no FAILING SEED).

test-failed (same 18 names in the order below, SB and TB differ only in which timing-edge rows hit; no Undefined Behavior line in any): timer_test TimerTest_DISABLED_restartWithSameInterval, ..._restartWithDifferentInterval, RW31_earlierDeadlineFiresFirst, repeatingHonorsInterval, singleShotHonorsInterval (+ SB repeatingStop, TB RW31_timerSetFromInsideCallback); rw31f_golden ev_loop_unit (5: socket_wake_does_not_fire_timer_early, waker_coalesces_cross_thread_activations, event_free_races_fan_out_turn, event_free_races_queued_activation, wakes_at_most_one_per_poll_return), loop_cases l12, l8, thread_cases t1, t6, t8, t9, t11. Cause read from the outputs: real-clock expectations or watchdogs missed under Miri slowness with 4 parallel processes ("coalesce did not end within 10s", "T9 did not end within 20s", l8 order ["t60","t20"] vs ["t20","t60"]). Not UB. Not in the cell's earlier Miri logs: those (miri-C61r3, C77) classed the timer_test rows "unsupported: calling a function pointer through the FFI boundary", so timer/rw31f rows now run under Miri (port is a Rust loop) and fail on timing; track B's timeout/timing record applies. No DHT state-file row occurred (not in the module list). Not re-run.

Base comparison (SB only, base 00537e42c in worktree A106-AS, script A114g-miri-base.sh, same flags, 4 jobs, 300 s; load 12.56 start, 4.71 end; logs ci-logs/miri-A114g-base-sb.{log,log.rc,tsv}; the first attempt in a bare detached worktree had no upstream/ and ran 0 rows). The base run covers 19 names (the 18 head rows plus timerSetFromInsideCallback, a TB-only head failure). Base vs head SB, per row:

| Row | Base SB | Head SB |
|---|---|---|
| TimerTest_DISABLED_restartWithSameInterval | test-failed | test-failed |
| TimerTest_DISABLED_restartWithDifferentInterval | test-failed | test-failed |
| TimerTest_RW31_earlierDeadlineFiresFirst | test-failed | test-failed |
| TimerTest_repeatingHonorsInterval | test-failed | test-failed |
| TimerTest_singleShotHonorsInterval | test-failed | test-failed |
| TimerTest_repeatingStop | clean | test-failed |
| ev_loop_unit: socket_wake_does_not_fire_timer_early, waker_coalesces_cross_thread_activations, event_free_races_fan_out_turn, event_free_races_queued_activation, wakes_at_most_one_per_poll_return (5 rows) | test-failed (all 5) | test-failed (all 5) |
| loop_cases l12, l8 | test-failed | test-failed |
| thread_cases t1, t9 | test-failed | test-failed |
| thread_cases t6, t8, t11 | UB: data race, timer_ev.rs:341:9 (non-atomic write on the test thread vs non-atomic write on a loop thread) | test-failed |
| (TimerTest_RW31_timerSetFromInsideCallback, TB-only on head) | clean | clean (SB) |

So 14 of the 18 head failures are not the cell's: the same test-failed on the base (timing, same class). One head row (repeatingStop) was clean on base and failed on head (timing-sensitive; no UB line). Three rows (t6, t8, t11) are UB (data race at timer_ev.rs:341) on base and test-failed (no UB) on head. Head has no UB in these modules.

### TimerTest_repeatingStop under Miri SB, alone (114-G3, load 2.6 to 3.6)

Test body (timer_test.rs 571-617): repeating timer, Interval 200 ms; `sleepMsec(Interval/2)` (a waitFor__3 loop pump with an exact, unscaled deadline); `EXPECT_EQ(0, n_calls)` (line 606, a count assertion); `stop()`; `sleepMsec(Interval)`; `EXPECT_EQ(0, n_calls)` (line 615, stop semantics). The head SB full-run log kept no output for the row (the miri.sh log only cats UB/leak rows), so the assertion is quoted from the first alone head run (ci-logs/miri-A114g-rs-head-1.log): `timer_test.rs:606: Failure, Expected: (0usize) == (n_calls.get()), actual: 0 vs 1`, and `timer_test.rs:615: Failure, ... actual: 0 vs 1` (2 failures, run finished in 2.59 s). Runs (script A114g-miri-rs.sh; logs ci-logs/miri-A114g-rs-{head,base}-{1,2,3}.log + .rc): head (0ba2ba9a9 code) rc 101, 0, 0; base (00537e42c) rc 0, 0, 0.

Reading: line 615 shows n_calls still 1, not 2, so no callback ran after stop(); both failures are the same single tick, which fired before stop() at 100 ms into a 200 ms interval. That happens when the 100 ms pump overran past the 200 ms deadline (Miri slowness, no elapsed time is logged to prove it) or the timer fired early. Class: L (lateness) is the likely reading, not proven: the count assertion at 606 is only a proxy for "the first sleep stayed under 200 ms", stop semantics (615) show no callback after stop, there is no missed-tick and no extra-tick-after-stop evidence. Not shown to be C: head failed 1 of 3 and base 0 of 3, which is too few runs to tell a head regression from schedule noise (same test failed in the 4-job head run, passed in 2 of 3 alone runs). A deterministic check would log the pump's elapsed time; not done.
