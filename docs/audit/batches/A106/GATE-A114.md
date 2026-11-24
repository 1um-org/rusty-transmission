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
