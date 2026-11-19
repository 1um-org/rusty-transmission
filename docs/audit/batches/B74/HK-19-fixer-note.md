# HK-19 fixer note (B74-A)

Cause: `classify()` called any leak whose first project frame is under `/tests/` a `harness` leak, so a leak made by a test body was silent. The non-lib group (`--bins --tests`) also ran the lib unit-test executable, already run per module.

Changes (scripts only, no production code):
- `scripts/asan-leaks.py`: class decided by the FIRST project frame only. `harness` = fixture files (`shim/gtest.rs`, `test_fixtures`, `/tests/fixtures/`, `/tests/mod.rs`); new `harness-test` = first project frame in another file under `/tests/` or in a function of a test module (`tests::`, `*_tests::`, `*_test::`); else the old rules (production code called from a test stays `rust-project`). `harness-test` is printed with its test name per site.
- `scripts/asan.sh`: `harness-test` accepted like `harness` (rc unaffected), summary shows `LEAK(harness-test:N)` (N = leaked objects); the prebuilt-exe list of a `--bins` selection drops targets of kind `lib`.
- `scripts/tests/asan-leaks-fixture.txt`, `scripts/tests/asan-leaks-selftest.sh`: fixture report with a fixture, a test-body and a production-under-test leak.

Test-change table: none (no existing test changed; the temporary leak in quark_test.rs was reverted, `git diff` empty, `ci-logs/asan-temp-revert-B74-A-3.log`).

Evidence:
1. Self-test: `ci-logs/asan-leaks-before-B74-A-1.log` (old: test body = harness) vs `ci-logs/asan-leaks-after-B74-A-1.log` (harness / harness-test / rust-project).
2. Temporary leak in `tests::quark_test`: `ci-logs/asan-temp-leak-B74-A-2.log` (before: 4096 B silent under harness; after: `== harness-test`, named `...bug34_concurrent_new_quark_is_consistent`); group line in `ci-logs/asan-groups-B74-A-1.log`: `LEAK(harness,harness-test:1)`.
3. Groups run after the fix (`ci-logs/asan-groups-B74-A-1.log`, load in `asan-run-B74-A-1.uptime`): `ip_cache` identical to ci-logs/asan-B72f-full.log (allowed rust-project row BUG-75-unrun matches; LEAK-EXIT rc=1 as before, group verdict pass). `libtransmission:non-lib` now rc=0 clean (B72f: LEAK-EXIT harness,rust-project): its leaks came only from the lib executable, which it no longer runs; it now runs 2 executables (subprocess_test, log_queue). The row `BUG-75c-unrun-whole-lib` in docs/audit/asan-allow.txt (group non-lib) is now unused; not edited (outside this unit's files), a paperwork follow-up may remove it.
4. Coverage: `ci-logs/lib-coverage-B74-A-4.log`: 1292 lib tests; union of the 137 per-module group lists = 1292; no test covered only by the non-lib group, no `lib-rest` group needed.
