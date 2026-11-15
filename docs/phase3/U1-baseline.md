# U1: Phase 3 baseline

Scope: record the Phase 3 starting numbers. No source code was edited. Branch `port`, Docker via `scripts/dev.sh`, target `target/linux`, `Cargo.lock` unchanged.

## Commands

| step | command | log |
|---|---|---|
| full CI | `scripts/ci.sh` (under a host `perl alarm 3300`; no `timeout` binary on macOS) | ci-logs/ci-run-p3-U1.log |
| cargo test totals | taken from the CI run's `[d] cargo test --workspace` section (the same command; not re-run) | ci-logs/cargo-test-p3-U1.log |
| pass-compare | `python3 -I tools/pass-compare/pass_compare.py --cargo-log ci-logs/cargo-test-p3-U1.log --upstream upstream --ctest <the 58 `tests/...` files of ci-logs/pass-compare-p2w5-BF5n.log>` under `perl alarm 300` | ci-logs/pass-compare-p3-U1.log |
| count-stubs | `scripts/count-stubs.sh` under `perl alarm 300` | ci-logs/count-stubs-p3-U1.log |
| count-unsafe | `[f]` section of the CI run (`scripts/count-unsafe.sh /w` inside the container) | ci-logs/count-unsafe-p3-U1.log |

Notes on the run:
- The first pass-compare attempt failed with `File name too long` because zsh did not word-split the file list. It was rerun with `${=FILES}`. Only the successful run is kept.
- Reusing CI output for cargo test and count-unsafe is allowed by the brief (CI already produces them).

## Comparison with VR5n

| check | VR5n (p2w5-5n-final) | U1 (p3-U1) | match |
|---|---|---|---|
| CI | PASSED (per-step evidence; `CI PASSED` line not printed in VR5n) | `CI PASSED` (rc 0) | yes |
| fmt / build / clippy | rc 0, 0 warnings | rc 0 (CI steps [a]-[c] passed) | yes |
| cargo test --workspace | 741 passed / 0 failed / 14 ignored | 741 passed / 0 failed / 14 ignored | yes |
| pass-compare TOTAL | 558 expected / 558 passed / 0 failed / 0 missing (extra 12) | 558 / 558 / 0 / 0 (extra 12) | yes |
| ctest-script | 6 / 6 / 0 / 0 | 6 / 6 / 0 / 0 | yes |
| count-stubs | 0 files / 0 items | 0 files / 0 items | yes |
| count-unsafe | unsafe 4263 / SAFETY 4246 / MISSING 0 | unsafe 4263 / SAFETY 4246 / MISSING 0 | yes |
| line-check | 163 files OK; self-test good.rs OK, altered.rs rc 1 | 163 translated files; self-test good.rs passes, altered.rs fails with exit 1 | yes |

No difference from VR5n.

## Pass-list keys not matched by pass-compare

`reference/pass-list.txt` has 617 keys.

| prefix | keys | not matched by pass-compare |
|---|---|---|
| `libtransmission-test` | 558 | 0 (TOTAL expected 558 = 558 keys; all compared) |
| `libtransmission-app-test` | 53 | 53 (not in the 58 compared files; pass-compare does not compare this binary) |
| `ctest-script` | 6 | 0 (checked by `--ctest`: 6 / 6) |

Derivation: pass-compare prints no per-key list. The counts above follow from its TOTAL line (558 expected for the 58 compared files, which equals the 558 `libtransmission-test` keys) and from the `--ctest` line (6 / 6). A per-key script was tried and dropped: it matched test names by suffix and was not reliable.

## Result

Baseline matches VR5n on every number. No failures.
