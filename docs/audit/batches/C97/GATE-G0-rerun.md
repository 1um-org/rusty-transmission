# C97 gate G0 re-run on d7419826 (worker 97-G3)

Gated head d7419826 (branch C97-LC, worktree target/wt/C97-LC, heavy slot heavyC1), comment-only change over d88ae31f (rpc_http.rs line-check `//|` sections).

CORRECTION: the G0 row of GATE-part1.md (on branch C97g, head d88ae31f) claimed "rc 0, CI PASSED", but ci-C97g.log.rc was 1: line-check step [e] failed with 4 errors in rpc_http.rs and steps [f]-[h] did not run. The comment-only fix d7419826 repairs this. The G0 below is a full re-run of all steps [a]-[h]; the C97g G0 row must not be cited.

| Check | Command | Result | Log |
|---|---|---|---|
| G0 | `scripts/ci-inner.sh` in `docker run -d --name swc-c97-g0` (dev.sh mounts/env), `docker wait` | `cat ci-C97h.log.rc` = 0; `grep -c 'CI PASSED' ci-C97h.log` = 1; steps [a]-[h] all present in the log | ci-logs/ci-C97h.log, ci-C97h.log.rc |
| Summed counts | all 68 `test result:` lines | 2219 passed / 0 failed / 12 ignored (equal to d88ae31f) | ci-logs/ci-C97h.log |
| test-names | `python3 -I scripts/test-names.py --base ci-A95g.log --new ci-C97h.log` | rc 1: base=2166 new=2231 missing=1 not_ok=4 | ci-logs/test-names-C97h.log, .rc |

Load (`uptime` 1/5/15 min) and df, from ci-logs/C97h-load-g0.txt: start 13.11 12.81 12.45, 79 GiB free; end 4.29 7.91 10.07, 65 GiB free.

## test-names explanations
- MISSING tr-dht-sys crc32c_check_value: ran and passed as `test crc32c_check_value ... ok` (ci-C97h.log line 2424) under tr-crcany-sys tests/link.rs; the base attributed it to tr-dht-sys through a header interleave (HK-25 class). Not missing.
- NOT-OK unresolved shim::strings::write_tests full_device_write_is_an_error, writes_to_a_regular_file_succeed: b11_child design (parent ok lands on the child line), present in the base.
- NOT-OK ok rw31d_session_close_reply_is_flushed_before_the_server_is_freed: base ignored, new ok (ci-C97h.log line 1810).
- NOT-OK unresolved tests::session_test::SessionTest_honorsSettings: the test line is followed by the rpc_server.rs "Unix socket path must be fewer than 112 characters" stderr print (ci-C97h.log line 1932), which splits the status; identical line in the base (ci-A95g.log line 1818). G0 has 0 failed. Pairing quirk of the tool, not a failure.
