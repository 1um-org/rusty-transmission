# A106 gate (gate worker 114-G1), gated head 474a8ef5e, branch A106-E3

Heavy slot heavyA2. Load = host `uptime` 1-minute figure. Gate STOPPED after the G0 failure (no re-run, ASan and test-names not run).

| Run | Command | Result vs base | Log | Load start/end | Disk free |
|---|---|---|---|---|---|
| G0 | `scripts/ci-inner.sh` in `docker run -d --name swa-a114-g0` (dev.sh mounts/env), `docker wait` | FAIL: .rc = 101, CI PASSED count 0. Steps [0] gen_mods (103 modules, 184 test modules), [a] fmt, [b] build --workspace --all-targets ran; step [c] `cargo clippy --workspace --all-targets -- -D warnings` failed: 10 errors, "calls to `std::ptr::drop_in_place` with a pointer to a value that implements `Copy` does nothing" at crates/libtransmission/src/session.rs:3474 (macro tr_session_drop_fields, expanded at :6886 via with_tr_session_fields), `could not compile libtransmission (lib) due to 10 previous errors`. No test ran; no summed counts (base 2373/0/12). | ci-logs/ci-A114g.log, .rc (ci-A114g.log.rc) | 18.22 / 19.71 | 83 GiB after |
| unsafe | `scripts/count-unsafe.sh` | rc 0, TOTAL unsafe=2450 SAFETY=2494 (expected 2450); split by `/tests/`: production 1381, tests 1069 | ci-logs/count-unsafe-A114g.log | 20.20 (not a gate run) | - |
| test-names | not run (no new test log) | - | - | - | - |
| Full ASan | not run (gate stopped at G0 failure) | - | - | - | - |

Notes: load before the G0 start was above 20 (21.31, 22.96, 20.66, 20.05) and dropped to 18.84 after ~5 checks. Container swa-a114-g0 removed by name. target/linux kept.
