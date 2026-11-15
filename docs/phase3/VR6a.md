# VR6a: Phase 3 final verification

Scope: reproduce the U1 baseline commands and the U2 smoke test at HEAD `aef5715` (branch `port`). No source edited. Logs in `ci-logs/*-p3-final.log`.

## Results vs U1

| check | U1 (p3-U1) | VR6a (p3-final) | match |
|---|---|---|---|
| CI | CI PASSED | CI PASSED (rc 0) | yes |
| cargo test --workspace | 741 / 0 / 14 | 741 / 0 / 14 | yes |
| pass-compare TOTAL | 558 / 558 / 0 / 0 (extra 12) | 558 / 558 / 0 / 0 (extra 12) | yes |
| ctest-script | 6 / 6 / 0 / 0 | 6 / 6 / 0 / 0 | yes |
| count-stubs | 0 files / 0 items | 0 files / 0 items | yes |
| count-unsafe | unsafe 4263 / SAFETY 4246 / MISSING 0 | unsafe 4263 / SAFETY 4247 / MISSING 0 | no (SAFETY +1; meets the >= 4246 bar, MISSING 0) |
| line-check | 163 files | 163 files; self-test good.rs passes, altered.rs exit 1 | yes |
| devcheck | 0 findings | 0 findings (1416 DEV rows, 161 withdrawn, 1255 active) | yes |
| smoke-webui | 29 PASS / 0 FAIL | 29 PASS / 0 FAIL | yes |

## Notes
- `timeout` is not installed on macOS. As in U1, commands were bounded with `perl -e 'alarm N; exec @ARGV'` (3300 s for CI, 300 s for pass-compare and count-stubs, 600 s for devcheck, 1200 s for smoke).
- cargo test totals were taken from the `[d] cargo test --workspace` section of the CI log (`ci-logs/cargo-test-p3-final.log`), as U1 did, not re-run separately. count-unsafe is the `[f]` section of the CI log.
- The pass-compare `--ctest` list is the 58 `tests/...` files of `ci-logs/pass-compare-p2w5-BF5n.log`.
- SAFETY count 4247 versus 4246 in U1: the SAFETY-note count rose by one while unsafe stayed at 4263 and MISSING stayed 0. The CI gate (`MISSING` must be 0) passes. This is a recorded difference, not a failure.
- Smoke started and stopped its own daemon. Unrelated third-party containers on the host were already in a restart loop before and after; their uptime differs only because time passed. No container was started or stopped by this verification.

## Result
All checks match U1 except the SAFETY count (4247 vs 4246), which still satisfies the stated bar (>= 4246, MISSING 0). No failures.
