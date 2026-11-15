# Phase 2 Wave 5 handover (remaining core, RPC and programs) — and Phase 2 as a whole

Branch `port`. Start b4591e7 (W4 closed), end at the commit that adds this file. Decisions D-104 to D-150. Per-task log: `handover/phase-2-wave-5-wip.md`. Plan and split: `docs/phase2/w5-plan.md` (D-105), `docs/phase2/w5-splits.md`; briefs `docs/phase2/w5-briefs.md`, `docs/phase2/w5-notes/T5*-common.md` / `TT5*-common.md`, `docs/phase2/w5-build/BF5*-brief.md`, `docs/phase2/w5-reviews/R5*-common.md`. Phase 3 has not been started.

## Exit criterion: met

Wave 5 exit = every wave-5 module and test line-checked, compiling, passing its translated tests, and reviewed, with each sub-wave closed in turn (OPERATING_RULES "Sub-waves"). All 14 sub-waves are closed:

| Sub-wave | Modules / tests | Closed | Final verification |
|---|---|---|---|
| 5a | torrent_ctor, tr_udp, announcer_http; announcer-test, makemeta-test | D-107 | VR5a |
| 5b | resume | D-109 | VR5b |
| 5c | torrent; torrent-queue-test, torrents-test 1-310 | D-113 | VR5c-2, VR5c-3 |
| 5d | session | D-116 | VR5d |
| 5e | settings-test, announcer-udp-test | D-119 | VR5e |
| 5f | rpcimpl; api-compat-test | D-122 | VR5f |
| 5g | rpc_server (last forward stub removed) | D-125 | VR5g |
| 5h | file-test | D-128 | VR5h |
| 5i | rpc-test, session-test | D-131 | VR5i |
| 5j | resume-test, rename-test, handshake-test | D-135 | VR5j, VR5j-2 |
| 5k | blocklist, platform, torrent-magnet, lpd, open-files, move, torrent, torrent-metainfo tests; torrents-test 311-319 | D-139 | VR5k |
| 5l | daemon (`crates/daemon`, bin transmission-daemon) | D-142 | VR5l |
| 5m | utils create, edit, show; run_transmission_show (ctest script) | D-146 | VR5m, VR5m-2 |
| 5n | utils remote (bin transmission-remote) | D-150 | VR5n |

Pipeline per sub-wave: translators on parts of ≤ ~420-450 upstream lines (header/class-body parts first) → COORD reassembly with `//|` counts per part and line-check → test translators (different agents) → build-fix (sonnet for the large modules) → reviewers with explicit rs ranges, every line → COORD rulings → review-fix (sonnet where aliasing) → verification + evidence → LEDGER, wip, commit.

## Evidence (final, VR5n 0392d32; logs `ci-logs/*-p2w5-5n-final.log`, CI `ci-logs/ci-run-p2w5-RF5n-2.log`)

- CI (`ci-inner.sh` in Docker, D-104): **CI PASSED** (fmt, build, clippy `-D warnings`, workspace tests, line-check, count-unsafe).
- `cargo test --workspace`: **741 passed / 0 failed / 14 ignored** (W4 end 544/0/9). The 14 ignored are 11 upstream `DISABLED_` cases (lpd 3, rpc free-space 2, timer 4, watchdir 2) and 3 shim self-tests of the DISABLED mechanism.
- `tools/pass-compare --ctest` vs `reference/pass-list.txt`: **558 expected / 558 passed / 0 failed / 0 missing** (libtransmission-test) **+ 6/6 ctest-script** (transmission-show). W4 end: 367/367.
- line-check: 163 files OK. `scripts/count-unsafe.sh`: unsafe 4263 / SAFETY 4246 / MISSING 0. `scripts/count-stubs.sh`: **0 files / 0 items** (W4 end 5 files / 333 items; the last stub went in 5g).
- Smoke (Docker): `ci-logs/smoke-p2w5-RF5n-2.log` — Rust `transmission-daemon -f` plus Rust `transmission-remote` `-l`, `-si`, `-st`, `-a <torrent> --start-paused`, `-l`, `-t 1 -i`, `-t 1 -r`, and a `stof`-prefix argument, all exit 0 with upstream-shaped output; `ci-logs/smoke-p2w5-RF5m-1.log` (create → edit → show); `ci-logs/smoke-p2w5-BF5l.log` (daemon `--version`, `-d`).
- LEDGER (`LEDGER.csv`, 229 rows): translated, line_checked, compiles, reviewed = `yes` on every row; tests_pass `yes` 160 / `n/a` 69 (headers and modules without an own upstream test). D-150 also corrected 12 stale `no`/`partial` tests_pass rows and a quoting error in the two torrent-queue rows.
- DEVIATIONS.md: 1392 `DEV` lines, 104 `WITHDRAWN` lines (append-only; a withdrawn row keeps its DEV line). UPSTREAM_BUGS.md: 75 UB entries. COORD id-set checks after every BF/RF: no DEV id lost.

## Phase 2 exit (all five waves)

PLAN §4 Phase 2 exit per wave ("every module is line-checked, compiling, passing, and reviewed") is met for every wave: W1 `handover/phase-2-wave-1.md`, W2 `phase-2-wave-2.md`, W3 `phase-2-wave-3.md`, W4 `phase-2-wave-4.md`, W5 this file. Every LEDGER row of the upstream scope (libtransmission, daemon, utils and their tests; `libtransmission-app` out of scope, D-020) is translated, line-checked, compiling and reviewed; every translated test passes; the workspace is green under CI at the end of Phase 2 with zero forward stubs.

## Stubs

None. `crates/libtransmission/src/stubs/` is gone (5g), lib.rs has no `#[path = "stubs…"]`, count-stubs 0/0.

## Open issues and carried items

- **Process hygiene:** one idle `cat` shell (PID 57940, started 10:44 by an earlier session's command) is still alive; killing it was refused to this COORD by the permission classifier. It holds nothing (no lock, no container). Workers left background shells in 5m; briefs since forbid background/wait loops.
- **Phase 4 Miri list** (Stacked Borrows candidates): D-106(a), additions in RF5d-2-applied.md, RF5f-2-applied.md, plus the W4 list in `handover/phase-2-wave-4.md`.
- **RULEBOOK 1.5 candidates** (not folded in; RULEBOOK changes are the orchestrator's): D-106(b)/(e), D-124 (`use libc;` repo-wide, anonymous-namespace §1.1 row), D-130(b) (RPC fold `[deviation: test]` tags), D-131/D-135 items, D-149(e): `if let Some(x)` for `if (auto x = e)` and let-else for null-guards (used in rpcimpl, remote), `impl Default` holding the literal for utils config structs, `#[must_use]`/`pub` inside anonymous namespaces in create/edit/show, plain unsigned `+= 1` in create/show, direct `std::slice::from_raw_parts` in blocklist/peer_mgr/tr_buffer/handshake_test; D-150: line-check-preserving moves of `//|` lines relative to Rust lines are allowed.
- **Housekeeping for the Phase 3 DEVIATIONS review:** ~50 pre-W4 active DEV rows without a code tag (`docs/phase2/w4-reviews/RF4g-2-applied.md`); inline `unsafe` in assertion macros in older test files (announce_list_test 25, net_test 7, strbuf_test 3, others; D-134(b)); duplicate id `peer_mgr.652` appears twice in DEVIATIONS.md (pre-W5); many older upstream locators name functions instead of `<file>:<line>`; devcheck (scratchpad tool, not in the repo) does not parse the short `WITHDRAWN id | text` form (serializer.001, session_id.005, torrents.001, handshake.150 show as bad) and has a parser quirk at handshake.201 (D-131(2)). A repo copy of devcheck under `tools/` would help Phase 3.
- **Harness behaviour:** some haiku reviewers' harnesses refuse to write report files; the COORD stored their replies (R5h-1, R5c-7, R5n-1). Build lock `cargo.lock`, `target/linux` (D-104); `timeout` on every test command.

## What Phase 3 needs (PLAN §4 Phase 3: whole-system green)

1. **Full workspace builds with no stubs:** done (count-stubs 0/0, CI PASSED). Phase 3 should re-run it at its own start as the baseline.
2. **Every reference pass-list test has a passing Rust counterpart; any skipped or changed test needs written justification:** 558/558 libtransmission-test + 6/6 ctest-script pass. Open: the 53 `libtransmission-app-test` keys of `reference/pass-list.txt` are out of scope (D-020: `libtransmission-app` is outside PLAN §1); Phase 3 must state that justification in its exit evidence. The 11 upstream `DISABLED_` cases are ignored exactly as upstream skips them; the test-side changes made during build-fix are DEV rows of category `test` (list them for the justification).
3. **The Rust daemon starts, serves the web UI, and answers `transmission-remote`:** starts and answers `transmission-remote` (5n smoke). Not yet shown: serving the web UI. The prebuilt web client is in `upstream/web/public_html` (index.html, transmission-app.js/.css); point `TRANSMISSION_WEB_HOME` at it (or copy it to `<config-dir>/public_html`) in the Docker image and check `GET /transmission/web/` returns index.html and the assets, then load it in a browser or with curl against the RPC.
4. **Exit: `DEVIATIONS.md` reviewed end to end** (1392 DEV rows across all waves): check every active row has its code tag and a numeric upstream locator, categories are in the §8 set, WITHDRAWN rows are consistent, and the housekeeping items above are resolved or ruled.
5. Suggested split for Phase 3 COORD(s): (a) baseline CI + pass-compare + count scripts; (b) web-UI serving check in Docker (and a Docker image entry for daemon + web assets); (c) test-parity justification document (app-test, DISABLED_, `test` DEV rows); (d) DEVIATIONS end-to-end review in slices by module prefix (haiku reviewers with a script check, as RF4g-2/VR4g did), then fixes; (e) optional consistency pass over the RULEBOOK 1.5 candidates once the orchestrator rules on them.
