# VR-a: Phase 4 final verification (HEAD 2ea315e)

Scope: reproduce the Phase 3 final checks (`docs/phase3/VR6a.md`) at HEAD `2ea315e1d1725675f68de32eabe52bae5bafb2a4` (branch `port`), then re-run the Miri and ASan checks named in `docs/phase4/U2-memcheck.md` for the fixed findings. No source or doc was edited except this file and the logs. Default target `target/linux` (debug). Miri uses `target/linux-nightly`, ASan uses `target/linux-asan`. The VR-b release builds, compose projects and soak containers were not touched. Every command was bounded with `perl -e 'alarm N; exec @ARGV'` (no `timeout` on the macOS host). Logs are under `ci-logs/*-p4-final.log` unless a row says otherwise.

## Results

| # | check | command | result | log |
|---|---|---|---|---|
| 1 | full CI | `scripts/ci.sh` (alarm 590) | **CI PASSED**, rc 0. Steps [a] fmt, [b] build, [c] clippy `-D warnings`, [d] test, [e] line-check, [f] count-unsafe all passed. line-check: 163 translated files OK; self-test good.rs passes, altered.rs exits 1 | `ci-logs/ci-run-p4-final.log` |
| 2 | `cargo test --workspace` totals | taken from the `[d]` section of the CI run (same method as VR6a; not re-run) | **752 passed / 0 failed / 14 ignored** (57 `test result:` lines; libtransmission alone 692 / 0 / 14). Matches expected 752 / 0 / 14 | `ci-logs/cargo-test-p4-final.log` |
| 3 | pass-compare `--ctest` | `python3 -I tools/pass-compare/pass_compare.py --cargo-log <log> --upstream upstream --ctest <58 tests/... files>` (the list of `ci-logs/pass-compare-p2w5-BF5n.log`, unchanged since P3) | **558 / 558 / 0 / 0, extra 16; ctest-script 6 / 6 / 0 / 0.** rc 0. See note A | `ci-logs/pass-compare-p4-final.log` |
| 4a | count-stubs | `scripts/count-stubs.sh` | **0 files / 0 items** | `ci-logs/count-stubs-p4-final.log` |
| 4b | count-unsafe | `scripts/count-unsafe.sh <repo>` | **unsafe 4273 / SAFETY 4257 / MISSING 0** (rc 0). P3 was 4263 / 4247. See note B | `ci-logs/count-unsafe-p4-final.log` |
| 4c | devcheck | `python3 -I tools/devcheck/devcheck.py <repo>` | **0 findings**: 1432 DEV rows, 161 withdrawn, 1271 active (rc 0) | `ci-logs/devcheck-p4-final.log` |
| 5 | web UI smoke | `scripts/smoke-webui.sh` | **29 PASS / 0 FAIL**, `SUMMARY: 0 failure(s)`, rc 0 | `ci-logs/smoke-p4-final.log` |
| 6 | Miri, Stacked Borrows and Tree Borrows, fixed-finding modules | `MIRI_ONLY=<regex> [MIRI_TREE=1] [MIRI_SKIP=<regex>] scripts/miri.sh <modules>`, in 5 chunks per mode (see below) | **No UB in any fixed-finding test** (F-01..F-05, F-07, F-09, N-02, N-03). One UB remains, `IPCacheTest_onResponseIPQuery` (N-01, documented as not fixed in U2b). Totals per mode: 151 runs, clean 129, UB 1, timeout 3, ffi 4, unsupported 14. See note C | `ci-logs/miri-p4-final.log` (per-test lines); `ci-logs/miri-p4.log` (script log, appended) |
| 7 | ASan smoke | `scripts/asan.sh smoke` (build: 41 test binaries) | **0 ASan errors.** Smoke: 29 PASS, 0 FAIL, `SUMMARY: 0 failure(s)`, no `ERROR: AddressSanitizer` / `LeakSanitizer` line, no `smoke-asan.*` report file. The script exited 2; see note D | `ci-logs/asan-p4-final.log`; `ci-logs/asan-p4.log` (script log, appended) |

## Notes

**A. pass-compare and the CI log.** The first run, on the raw `[d]` section, exited 1: `ctest-script` 5 / 6, missing `transmission-show-ubuntu-hybrid`. Cause: in the CI log the line `test transmission_show_ubuntu_hybrid ...` is interleaved with the output of `Doc-tests daemon`, so the `ok` is on a later line. The test itself passed: the binary's own result line is `6 passed; 0 failed`. To get a clean per-test line, `scripts/dev.sh cargo test -p utils --test run_transmission_show` was re-run (6 / 6 `ok`, log `ci-logs/cargo-test-p4-utils-rerun.log`). pass-compare was then run on `ci-logs/cargo-test-p4-pc-input.log`, which is the CI `[d]` section followed by that re-run. The CI log itself was not edited. Extra count went from 12 (P3) to 16: `clients-test` +1, `peer-msgs-test` +1, `utils-test` +2. `extra` is informational (exit 0 is gated on expected cases). The names behind the extra counts were not traced; `clients.015` (U9c) and the new `ltep_handshake_v_via_socketpair` helper in `peer_msgs_test.rs` (U9b) are the likely sources.

**B. count-unsafe.** unsafe rose by 10 (4263 to 4273) and SAFETY by 10 (4247 to 4257) since P3. MISSING stays 0, so the gate passes. The increase is not analysed here.

**C. Miri.** Chunks, all with the `scripts/miri.sh` defaults (`MIRI_TIMEOUT` 300 s, 6 jobs), SB first, then `MIRI_TREE=1`:
1. `variant_test serializer_tests`
2. `makemeta_test torrent_metainfo_test torrents_test tr_peer_info_test`
3. `torrent_files_test completion_test file_piece_map_test ip_cache_test` (skip `CompletionTest_sizeWhenDone|CompletionTest_wantNone`)
4. `net_test clients_test api_compat_test` (skip `Client_clientForIdFuzz|ApiCompatTest_canConvertRpc`)
5. the four skipped tests, run alone.

Per-test SB result (151 runs): 129 clean; UB 1; timeout 3; ffi 4; unsupported 14.
Per-test TB result (151 runs): 129 clean; UB 1; timeout 3; ffi 4; unsupported 14.

- The UB in both modes is `tests::ip_cache_test::IPCacheTest_onResponseIPQuery`, which is N-01 (not in the U2b fix set). SB: `ip_cache.rs:827:29`, "not granting access ... strongly protected". TB: `ip_cache.rs:719:10`, "reborrow ... is forbidden". U2b recorded SB at line 826 and TB at 718; the lines have moved, the finding is the same.
- Timeouts (budget exceeded, not UB): `VariantTest_variantFromBufFuzz`, `CompletionTest_sizeWhenDone`, `Client_clientForIdFuzz`.
- `unsupported` is the `fcntl: unsupported command 0x25` wall (session lock) and `ffi` is `localtime` / `strtoul`, both documented U2 limits.
- No UB was reported for F-01 (`variant_test`, `serializer_tests`), F-02 (`makemeta_test`, `torrent_metainfo_test`), F-03 (`tr_peer_info_test`, `net_test`), F-04 (`torrent_files_test`), F-05 (`torrents_test`), F-07 (`completion_test`, `file_piece_map_test`, `ip_cache_test` except N-01), F-09 (`net_test`), N-02 (`clients_test`), N-03 (`api_compat_test`).
- `miri-results*.tsv` are append-only, so the per-run lines were taken by line offset. The script's own `summary` lines in `ci-logs/miri-p4.log` cover the whole file, not this run; the per-test numbers above are the ones to use.

**D. ASan exit code.** `scripts/asan.sh` runs with `set -o pipefail`, and its last statement is `ls "$out"/smoke-asan.* | tee`. With no report file, `ls` exits 2 and the pipeline returns 2. The smoke itself passed (29 PASS, `SUMMARY: 0 failure(s)`, the daemon stopped cleanly on SIGTERM with exit 0), and the `ls` found no report, so the exit code is the empty-report case, not a failure. Not changed here.

## Other observations

- `crates/libtransmission/transmission-test-*` sandbox directories exist untracked in the working tree. They are leftovers of test sandboxes that were not removed (fixture `createSandbox` names). They are not committed by this check.
- Other untracked and modified files in the tree (VR-b and soak outputs, `scripts/u10c.sh`, `tools/u10c/`) belong to other workers and were not committed here.

## Result

- Checks 1, 2, 4, 5 and 7 pass with the expected numbers (7: 0 ASan errors; its exit code is explained in note D).
- Check 3 passes after the log re-run described in note A. The first run failed on a log-capture artifact, stated plainly above.
- Check 6: no UB in any fixed-finding test in either mode. The one remaining UB (N-01) is the known unfixed finding.
