# RC1: test count reconciliation, Wave 2 (387) to sub-wave 3a (433)

Sources: `ci-logs/cargo-test-p2w2-final.log`, `ci-logs/counts-p2w2.txt`, `handover/phase-2-wave-2.md`, `ci-logs/cargo-test-p2w3-3a.log`, `docs/phase2/w3-reviews/VC3a.md` Part 2. Counts were taken with grep/awk over the logs (no log excerpts pasted).

## Conclusion

- **No test was lost.** Every test that passed in W2 passes at 3a with the same status. The 387 to 433 change is +46 passing tests, all new in the `libtransmission` lib unittests binary, plus 2 new ignored `DISABLED_` tests.
- **Same basis.** Both figures are the sum of every `test result:` line in the log (all test binaries, link smoke tests and doc-tests). VC3a.md Part 2 says the two figures use "different basis". That is wrong: the same summation gives 387 for W2 and 433 for 3a.
- `ci-logs/counts-p2w2.txt` holds only DEV/UB counts (246 / 41). It does not hold the test count; the 387 comes from the test log itself.

## Basis of 387 (W2)

`ci-logs/cargo-test-p2w2-final.log` has 46 `test result:` lines (test binaries and doc-tests; 0 failed). Summed:

| Source | passed | ignored |
|---|---|---|
| libtransmission lib unittests (`running 343 tests`) | 338 | 5 |
| line-check lib unittests | 15 | 0 |
| line-check `tests/cli.rs` | 10 | 0 |
| all other result lines (`tests/link.rs` smoke tests of the sys crates and libtransmission, 0-test binaries, doc-tests) | 24 | 0 |
| **Total** | **387** | **5** |

Per-test lines: 392 = 387 ok + 5 ignored. The 5 ignored are the W2 `DISABLED_` tests: `ShimDemo_DISABLED_ignored_is_generated`, `TimerTest_DISABLED_repeatingThenSingleShot`, `TimerTest_DISABLED_restartWithDifferentInterval`, `TimerTest_DISABLED_restartWithSameInterval`, `TimerTest_DISABLED_singleShotStop`.

## Like-for-like (W2 vs 3a)

| | W2 | 3a | delta |
|---|---|---|---|
| `test result:` lines | 46 | 47 | +1 (new `src/bin/subprocess-test.rs`, 0 tests) |
| passed (sum) | 387 | 433 | +46 |
| failed | 0 | 0 | 0 |
| ignored | 5 | 7 | +2 |
| libtransmission lib unittests | 338 / 5 ignored | 384 / 7 ignored | +46 / +2 |
| all other binaries | same | same | 0 |

Per-test names: 392 (W2) and 440 (3a) status lines. Status comparison by name:

- Passed in W2, not passed in 3a: **0** (see the one name below, which is a log artifact).
- Status changes (ok to ignored, or the reverse): **0**.
- Failures: **0** in both logs.
- Names new at 3a: 48 = 46 passing + 2 ignored.

New passing tests (46), all in the lib binary and all W3 translations:

- `tests::` 32: `buffer_test` 3, `ip_cache_test` 5, `serializer_tests` 15, `subprocess_test` 6, `web_test` 3.
- `shim::` 14: `shim::conc` 4 (`condvar_any_with_shim_mutex`, `packaged_task_delivers_value`, `packaged_task_panic_breaks_promise`, `raw_lock_unlock_across_calls`), `shim::gtest` 4 (`Shim_ParamFixture_doubles_0/1`, `helper_thread_failure_fails_the_test`, `helper_thread_pass_is_silent`), `shim::ptr` 6 (`deleter_runs_once_after_last_owner`, `from_box_dyn_pointee`, `from_box_keeps_address`, `from_box_owns_value`, `into_arc_rejects_box`, `into_arc_rejects_deleter`).

New ignored tests (2): `shim::gtest::tests::Shim_ParamFixture_DISABLED_never_runs_0` and `..._1`.

Check: 387 + 46 = 433; 5 + 2 = 7. Lib: 338 + 46 = 384.

## The one apparent loss: `encode_decode_roundtrip`

- It is in `crates/tr-libb64-sys/tests/link.rs:4` (one test, one binary).
- In W2 its line is clean: `test encode_decode_roundtrip ... ok` (log line 471), then `test result: ok. 1 passed`.
- In 3a the status is interleaved with cargo's output for the next binary: `test encode_decode_roundtrip ...      Running unittests src/lib.rs (...tr-libdeflate-sys...)` (log line 525), then `ok` (527), then `test result: ok. 1 passed` (528). The status line is there, but the name and status are split across lines, so a line-based name match misses it.
- Both runs report the libb64 `tests/link.rs` binary with 1 passed. The test passes at 3a.

## Notes

- The 3a binary list adds `src/bin/subprocess-test.rs` (declared in `crates/libtransmission/Cargo.toml:29-30`). It has 0 tests, so it does not change any total.
- Cargo interleaves output from parallel test binaries, so any future count script should key on the `test result:` lines, and the per-test status check should accept a status token on a later line.
