# C100 (RW-31f) S3 checkpoint, part 1 (worker 104-G1)

Head fcb928d9 (branch C100-cp, worktree target/wt/C100-cp, heavy slot heavyC1 held by COORD 104). Runs one after another in `docker run -d` (dev.sh mounts/env), `docker wait`. Base: ci-A98g-r2.log (G0 2252/0/12) and asan-A98g-full.log (211 groups). Load = `uptime` 1/5/15-minute.

| Run | Command | Result | Log | Load start / end | df free |
|---|---|---|---|---|---|
| G0 | `scripts/ci-inner.sh` (swc-c104c-g0) | rc 0, 1 x CI PASSED, steps [a]-[h] present; summed over all `test result:` lines 2334 passed / 0 failed / 12 ignored (65 result lines) vs base 2252/0/12 (68 lines): +82 passed. No rw31d_*/rw31f_* failure. | ci-logs/ci-C104c.log, .rc | 21.53 16.53 15.83 / 4.55 5.75 9.83 (ci-logs/C104c-load-g0.txt) | 59 GiB / 51 GiB |
| test-names | `scripts/test-names.py --base ci-A98g-r2.log --new ci-C104c.log` | rc 1: base=2264 new=2346 missing=3 not_ok=2 (explained below) | ci-logs/test-names-C104c.log, .rc | | |
| Full ASan | `scripts/asan.sh test` (IN_CONTAINER=1, target/linux-asan, ASAN_JOBS=4, ASAN_TEST_TIMEOUT=500; swc-c104c-asan) | rc 0; 212 result groups vs 211 base; 110 non-clean in both with identical per-group class (103 harness, 1+1+2 harness+harness-test, 2 harness-test, 1 rust-project); 0 "ERROR: AddressSanitizer"; rw31f_golden (68 passed) and rw31f_migrated (17 passed) both rc=0 clean, no leak | ci-logs/asan-C104c-full.log, .rc | 4.43 5.70 9.79 / 5.77 10.24 11.03 (ci-logs/C104c-load-asan.txt) | 51 GiB / 47 GiB |

## test-names explanations
- MISSING tr-libevent-sys/link evbuffer_round_trip, evhttp_new_succeeds, zero_timeout_timer_fires_once: the 3 link.rs tests S3 moved out of the workspace (S3 workspace count 2334/0/12, equal to this G0). ASan group pkg:tr-libevent-sys (in base) is accordingly absent.
- NOT-OK unresolved shim::strings::write_tests full_device_write_is_an_error and writes_to_a_regular_file_succeed: known stderr-interleave class (same in C97/C90/C87 gates and the base).

## ASan group diff vs base
- Removed: pkg:tr-libevent-sys (the 3 moved tests). Added: tests::rw31f_golden, tests::rw31f_migrated (both rc=0 clean).

## Findings
- G0 started at 1-minute load 21.53 (> 20, not own jobs; no 30 minute wait was done); it finished rc 0, no timeout, no re-run. ASan started at 4.43.
- No failure or flake of rw31d_*/rw31f_*.

## Part 2 (104-G2, head fcb928d9, target/linux, slot heavyC2)

| run | command | result | log | load start/end | disk |
|---|---|---|---|---|---|
| build | cargo test -p libtransmission -p daemon --no-run (CARGO_TARGET_DIR=/w/target/linux) | ok | ci-logs/C104c-build.tail | 7.24 / 7.24 | 49 GiB free |
| hang loops (90, reduced no-ptrace) | docs/audit/batches/C100/hang-loop.sh, HL_OUT=ci-logs/hang-C104c | 85 runs ok (all with non-zero "N passed"), 0 hang; close_http 5/5 FAIL rc=1 | ci-logs/hang-C104c/, ci-logs/C104c-hl.stdout | 7.24 / 11.98 (container-side 2.28 / 0.48) | n/a |

close_http failure cause: fail-close_http-*.log show "Unexpected argument: rw31e_session_close_always_answers_200" followed by the transmission-daemon usage text. The script's executable resolution for `--test rw31e_daemon` picked the transmission-daemon binary (last "executable" in cargo json output), so the test never ran. This is a gate-input defect (hang-loop.sh), not a test failure; reported to COORD, not re-run.

## Part 2 r2 (gate-input fix, not a re-run of a failing test)

Defect: `resolve_bin` in hang-loop.sh and loops.sh took `tail -1` of cargo's JSON "executable" lines. For `--test rw31e_daemon` that
picked the transmission-daemon binary ("Unexpected argument ..." in ci-logs/hang-C104c/fail-close_http-*.log). In part 2 (hang-C104c)
rw31e_daemon 8/8 "passed" (rc=0, elapsed 1 s, empty test-result brackets) therefore ran the WRONG binary: those 8 runs are INVALID
(the other 77 runs all show a non-zero "test result: ok. N passed"; the 5 close_http failures were the same defect). The lib and rw25 selections
were correct. Fix: select the compiler-artifact whose target kind/name equals the requested test (lib: crate), profile test:true, manifest under
crates/<crate>/; guard: basename must start with the target name else error (script then stops: empty binary path). Commits: C100-cp dac39aae,
C100-D 16e0f9d4.

| run | command | result | log | load start/end | disk |
|---|---|---|---|---|---|
| hang-loop r2 | HL_ONLY="close_http rw31e_daemon" hang-loop.sh (swc-c104c-hl2) | rw31e_daemon 8/8 (6 passed each, 23 s), close_http 5/5 (1 passed each, 56 s), 0 fail, 0 hang, rc 0; correct binaries | ci-logs/hang-C104c-r2/, C104c-hl2.stdout | 3.62 (host 1-min) / 8.17; in-container 1.17 / 1.14 | 50 GiB free |
| loops | loops.sh TAG=C104c (swc-c104c-loops) | hang-C104c-daemon.log 390 runs (300 serial + 90 parallel), all rc=0 hang=no, each with non-zero passed; race 500 rounds rc 0 (1 passed); close 300 rounds rc 0 (1 passed); w22 rc 0 (1 passed, RW31D_CLOSE_ROUNDS=50) | ci-logs/hang-C104c-daemon.log, race-C104c.log, close-C104c.log, w22-C104c.log(.rc), C104c-loops.stdout | host 8.50 / 13.88; in-container 1.57 / 4.35 | |

Note: the race/close tests do not print a round or lost count; "ok" means every round's assertions held. Timeline 2026-11-22 09:50-11:23Z.
Overall: checkpoint hang-loop coverage = 77 valid runs from part 2 + 13 r2 = 90/90, 0 hangs, 0 flakes.
