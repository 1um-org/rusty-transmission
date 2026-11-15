# Phase 3 WIP (whole-system green)

Branch `port`. Start 333bdd3 (Phase 2 closed). Brief: `handover/coord-brief-phase-3.md`. Plan decision D-151. Unit outputs go to `docs/phase3/` and `ci-logs/*-p3-*.log`.

Start state: working tree clean at COORD1 start (stale Phase 2 worker RF5n-1 left nothing uncommitted).

## Units (in order; one at a time, each closed before the next)

| Unit | Content | Worker(s) | Exit criterion | Status |
|---|---|---|---|---|
| U1 | Baseline: `scripts/ci.sh` in Docker, `tools/pass-compare --ctest`, count-stubs, count-unsafe, `cargo test --workspace` totals; compare with VR5n numbers | haiku | E1 | **closed** D-152 (d609f70) |
| U2 | Web UI + remote in Docker: runtime image entry (daemon, remote, upstream `web/public_html`), daemon serves `/transmission/web/` and assets, RPC 409/session-id handshake, `transmission-remote` against it, headless-browser load if cheap; fix only real defects (reviewed) | sonnet | E3 | **closed** D-153 (4f3bb51) |
| U3 | Test parity document `docs/phase3/test-parity.md`: 558+6 matched (log ref); per-test justification of the 53 `libtransmission-app-test` keys (D-020); upstream `DISABLED_` cases and Rust `#[ignore]`s; every `test`-category DEV row; upstream test cases not in the pass list; no weakened/deleted test check | haiku (script) | E2, E4 (D-020) | **closed** D-154 (7959a78) |
| U4 | `tools/devcheck/` in repo: mechanical DEVIATIONS check (id format/uniqueness, both WITHDRAWN forms, file + anchor present, orphan tags, category set, numeric upstream locator in range) + per-slice review bundles (DEV line, rs context, upstream context) | sonnet | E4 | **closed** D-155 (000d994) |
| U5 | DEVIATIONS semantic review in slices from U4 bundles (haiku reviewers, did not write entries; ~100 rows/slice, ≤3 concurrent); COORD rulings | haiku × N | E4 | round 1 **closed** D-156; U5b (second review of the 258 locator-fixed rows) after U6a |
| U6 | Fixes for U4/U5 findings and the carried housekeeping (code tags on ~50 pre-W4 rows, duplicate `peer_mgr.652`, `logic` category rows, function-name locators, inline `unsafe` in assertion macros D-134(b)); then verification (devcheck clean, CI, pass-compare) | sonnet fix, haiku verify | E1, E4 | split D-156: U6a → U6b → U5b → U6c → VR6a/VR6b → RF6; **closed** D-160 |
| U7 | `handover/phase-3.md`: evidence E1-E4, open issues, Phase 4 needs (Miri list: D-106(a), RF5d-2-applied.md, RF5f-2-applied.md, W4 list in `handover/phase-2-wave-4.md`) | COORD | all | **closed** (`handover/phase-3.md`) |

## Log

(append per unit: worker ids, commits, decisions, evidence paths)
- U1 (worker haiku, d609f70): CI PASSED; cargo test 741/0/14; pass-compare 558/558/0/0 + ctest 6/6; stubs 0/0; unsafe 4263/4246/0; line-check 163. Identical to VR5n. Unmatched keys: 53 `libtransmission-app-test` only. Evidence `docs/phase3/U1-baseline.md`, `ci-logs/*-p3-U1.log`. Closed D-152.
- U2 (worker sonnet, 4f3bb51): `scripts/smoke-webui.sh` (Docker) 29 PASS / 0 FAIL: web index + 5 assets byte-equal with correct types, RPC 409 + session-get success, Rust remote -si/-l/-a/-i/-r, clean SIGTERM exit 0. Manual headless chromium screenshot `docs/phase3/U2-webui.png` shows the UI listing the torrent via RPC. No code changes. Runtime image `docker/daemon/Dockerfile` deferred to Phase 5. Closed D-153.
- U3 (worker haiku, 7959a78): `docs/phase3/test-parity.md`: 617 = 558 + 6 passing + 53 app keys justified (D-020); 16 upstream cases outside the pass list (11 DISABLED_ instances mirrored by `#[ignore]`, IPv6 GTEST_SKIP, 4 dns-test cases of an unbuilt file); 12 `#[ignore]` sites = 14 ignored tests; 36 active `test` DEV rows all `same strength`, 0 WEAKER. Carried to U6: `json_test.001` has no `[deviation]` anchor (its setting is in `.cargo/config.toml`); stale locators `crypto_test.003`, `dht_test.001/002/005`, `tr_strbuf.019`. Carried to Phase 4 Miri: `watchdir_test.002` base cast sound only for GenericWatchdir/INotifyWatchdir. Closed D-154.
- U4 (worker sonnet, 000d994): `tools/devcheck/devcheck.py`; report `docs/phase3/U4-devcheck-report.md`; bundles `target/p3-devreview/slice-01..15.md` (not committed; regenerate per `docs/phase3/U4-devcheck.md`). Rulings D-155. U5 started: brief `docs/phase3/devreview/R-common.md`, reports `docs/phase3/devreview/R-NN.md`.
- U5 round 1: R-01..R-15 in `docs/phase3/devreview/`, 173 findings; rulings D-156.
- U6a closed D-157 (877bfa9 + COORD locator apply): devcheck 0 findings. Next: U6b (R-01..R-15 findings) and U5b (second review of the 165 relocated + 16 new rows) — U5b reviewers read only, may run alongside U6b.
- U6b-1 closed, U5b reviews R-B1/R-B2 done (D-158). Next U6b-2 (R-06..R-15 + R-B1/B2), then U6c (housekeeping D-134(b) + any leftovers), U6d verify (devcheck, CI, pass-compare, review of tr_dht.rs change 716dd4b and a sample of the withdrawn rows).
- U6c aef5715, VR6a 785d060, VR6b + RF6 65ff3c0; D-160. Phase 3 closed: `handover/phase-3.md`.
