# C100 (RW-31f) final gate, COORD 108, worker 108-G1

Part G0 on head 4d2fb2ff (branch C100-F, worktree target/wt/C100-F, heavy slot heavyC1, upstream already rsynced). Base: part 1 of GATE-final.md on 15212a09 (ci-C104g.log, 2371/0/12). Load = `uptime` 1-minute figure; ci-logs/C108g-load-g0.txt holds uptime and df at start and end.

| Run | Command | Result | Log | Load start/end | Disk free |
|---|---|---|---|---|---|
| G0 | `scripts/ci-inner.sh` (the ci.sh body) in `docker run -d --name swc-c108g-g0` (dev.sh mounts/env, output to ci-logs/ci-C108g.log), `docker wait` rc 0 | .rc = 0, `grep -c "CI PASSED"` = 1, steps [a]-[h] all present; summed over all `test result:` lines 2372 passed / 0 failed / 12 ignored (base 2371/0/12: +1 passed); step [f] TOTAL unsafe=2143 SAFETY=2203 (expected 2143) | ci-logs/ci-C108g.log, .rc | 19.28 / 27.10 | 84 GiB / 68 GiB |
| test-names | `scripts/test-names.py --base ci-C104g.log (from C100-g 4a9b1d98) --new ci-C108g.log` | rc 1: base=2383 new=2384 missing=0 not_ok=3 | ci-logs/test-names-C108g.log, .rc | - | - |

## Delta vs base (by name)
- Exact-name diff of `test ... ` lines: one new name, tests::rw31f_golden::ev_loop_unit::ev_loop_wakes_at_most_one_per_poll_return (HK-41; ok). Nothing missing. HK-42/HK-43 and the Miri cfg changes add no names to the normal run.
- NOT-OK unresolved (3), same as base: shim::strings::write_tests full_device_write_is_an_error and writes_to_a_regular_file_succeed, tests::session_test::SessionTest_honorsSettings (stderr splits the status line; counted ok in the sums).
- unsafe 2143 = base 2142 + 1 (test-code unsafe in rw31f_ev_loop_unit.rs, HK-41 part d).

## Findings
- No failure, no re-run, no rw31d_*/rw31f_* failure. G0 started at 19.28 (<20; at the first look 20.78, re-checked once to 19.91).
- Container swc-c108g-g0 removed by name.
