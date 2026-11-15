# Phase 3 WIP (whole-system green)

Branch `port`. Start 333bdd3 (Phase 2 closed). Brief: `handover/coord-brief-phase-3.md`. Plan decision D-151. Unit outputs go to `docs/phase3/` and `ci-logs/*-p3-*.log`.

Start state: working tree clean at COORD1 start (stale Phase 2 worker RF5n-1 left nothing uncommitted).

## Units (in order; one at a time, each closed before the next)

| Unit | Content | Worker(s) | Exit criterion | Status |
|---|---|---|---|---|
| U1 | Baseline: `scripts/ci.sh` in Docker, `tools/pass-compare --ctest`, count-stubs, count-unsafe, `cargo test --workspace` totals; compare with VR5n numbers | haiku | E1 | **closed** D-152 (d609f70) |
| U2 | Web UI + remote in Docker: runtime image entry (daemon, remote, upstream `web/public_html`), daemon serves `/transmission/web/` and assets, RPC 409/session-id handshake, `transmission-remote` against it, headless-browser load if cheap; fix only real defects (reviewed) | sonnet | E3 | todo |
| U3 | Test parity document `docs/phase3/test-parity.md`: 558+6 matched (log ref); per-test justification of the 53 `libtransmission-app-test` keys (D-020); upstream `DISABLED_` cases and Rust `#[ignore]`s; every `test`-category DEV row; upstream test cases not in the pass list; no weakened/deleted test check | haiku (script) | E2, E4 (D-020) | todo |
| U4 | `tools/devcheck/` in repo: mechanical DEVIATIONS check (id format/uniqueness, both WITHDRAWN forms, file + anchor present, orphan tags, category set, numeric upstream locator in range) + per-slice review bundles (DEV line, rs context, upstream context) | sonnet | E4 | todo |
| U5 | DEVIATIONS semantic review in slices from U4 bundles (haiku reviewers, did not write entries; ~100 rows/slice, ≤3 concurrent); COORD rulings | haiku × N | E4 | todo |
| U6 | Fixes for U4/U5 findings and the carried housekeeping (code tags on ~50 pre-W4 rows, duplicate `peer_mgr.652`, `logic` category rows, function-name locators, inline `unsafe` in assertion macros D-134(b)); then verification (devcheck clean, CI, pass-compare) | sonnet fix, haiku verify | E1, E4 | todo |
| U7 | `handover/phase-3.md`: evidence E1-E4, open issues, Phase 4 needs (Miri list: D-106(a), RF5d-2-applied.md, RF5f-2-applied.md, W4 list in `handover/phase-2-wave-4.md`) | COORD | all | todo |

## Log

(append per unit: worker ids, commits, decisions, evidence paths)
- U1 (worker haiku, d609f70): CI PASSED; cargo test 741/0/14; pass-compare 558/558/0/0 + ctest 6/6; stubs 0/0; unsafe 4263/4246/0; line-check 163. Identical to VR5n. Unmatched keys: 53 `libtransmission-app-test` only. Evidence `docs/phase3/U1-baseline.md`, `ci-logs/*-p3-U1.log`. Closed D-152.
