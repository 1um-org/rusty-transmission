# VR-b: Phase 4 final verification, differential and swarm suite rerun

Tool input for the coordinator. Run 2026-11-16, host macOS, Docker 29.4.0, both images aarch64. Branch `port`.

## 1. Identity of the binaries

| | HEAD | `target/linux/release/transmission-daemon` sha256 | used for |
|---|---|---|---|
| first pass (all suites except the MSE rerun) | `2ea315e1d1725675f68de32eabe52bae5bafb2a4` | `f7a89d1921b7e81c6ebe33b0d8a810f2f00fc90acb975630f3bc8d7c3b9603eb` | difftest-parsers, difftest-lib, difftest-peer, rpc-diff, disk-compat, swarm (base, U7, U8), real-torrent (3 runs) |
| MSE rerun | `09ca1379bf7ce40cbb3773e8939896e565591f5e` | `14a9e5eb7b4eab1ea9e930eef5d257fd4764fc567817ea2839721378ebbfecdd` | difftest-peer, difftest-lib, swarm base (3), `u7-enc-mixed`, `u7-enc-control`, real-torrent (3) |

HEAD moved during the run. `706cdd5` (the first commit after `2ea315e`) only changes `handover/phase-4-wip.md`. Later commits `7009c8e`, `ebe7218` and others changed `crates/libtransmission/src/shim/wide.rs` (U10d, Knuth division in the MSE Diffie-Hellman `powm`) and added `crates/libtransmission/src/tests/phase4_regress.rs`. `shim::wide` is used only by `peer_mse.rs`, so the first-pass suites that do no MSE were not affected. The MSE-dependent suites were rerun on `09ca137` (section 3). The daemon was rebuilt at `09ca137` before the rerun; the first-pass binary is no longer in `target/`.

Release build: `scripts/dev.sh cargo build --release -p daemon -p utils` (both builds, no errors). The difftest scripts rebuilt their own binaries in their own target dirs (`target/linux-u9a`, `target/linux-u9b`, `target/difftest`).

## 2. Results

"Unit doc" is the number recorded in the unit's own doc. "Rerun" is the MSE rerun at `09ca137`, where it was run.

| Suite (command) | Result now | Unit doc | Verdict | Logs (`ci-logs/`) |
|---|---|---|---|---|
| `difftest-parsers.sh` (default, 3000 mutants per mode) | benc 2531/2531 agree; json 2578 agree, 12 differ (8 class B panics, 4 class C FMA); metainfo 2579/2579; magnet 2492/2492. Class A 0. Rust debug-only: json 15, metainfo 27 (class D). FMA-off reference: json 2582 agree, 8 differ | U1: same counts (2531, 2590, 2579, 2492; 12 differ; class A 0; debug 15 and 27) | OK | `difftest-parsers-p4-final.log` |
| `difftest-lib.sh` (seed 20261115) | 14 driver modes: 0 differ, 0 unclassified (pct 6488, ratio 2990, values 3908, clients 1819, addr 556, num 6829, range 401, utf8 5277, dh 137, observable 888, mime 908, transports 302, fpm 627, dht 82). Whole programs: show 442/442, create 20/20, edit 21/21. `transmission-remote`: 577 of 580 agree; 3 differ = A-low (tie order of `-l` rows, open). remote.361 and session.455 agree. Debug vs release: 0 | U9a text: pct 3, clients 11, remote 9 differences (class A1, A2). Those were fixed by U9c; `ci-logs/difftest-lib-p4-u9c.log` shows the same 577/580 result as now. A-low was already open | OK. A1 and A2 stay fixed, A-low unchanged (3 runs) | `difftest-lib-p4-final.log`, `difftest-lib-p4-final-h2.log` (Rerun: same, dh 137/0) |
| `difftest-peer.sh` (seed 20261115) | compact 2746/2746, bitfield 3029, clientid 3608, mse 2947, announce 2968, scrape 2685, msgs 1900, handshake 1572: all agree, 0 Rust crashes or hangs | U9b: identical counts, 0 differences | OK | `difftest-peer-p4-final.log`, `difftest-peer-p4-final-h2.log` (Rerun: same) |
| `rpc-diff.sh` (release, 39 groups in 4 batches; `report`) | 2944 requests, 2942 identical, 2 differ (class B, `malformed.0029` and `.0042`: an id echoed as a double). Groups with 0 differences: all others | U3 release: 2944 / 2942 / 2, class A 0 | OK | `rpc-diff-p4-final.log`, `rpc-diff-p4-final-results.json` |
| `disk-compat.sh all` | all stages exit 0, 0 failed RPC calls, 0 class A. Summary: 56 file pairs with differences, 45 view differences. Line diff against the committed `ci-logs/disk-compat-p4.log` (clock fields ignored) shows only: `progress.mtimes` values, `seconds_active`, and the cold2 random `peer_port` (expected, random port on start). Byte-identical counts unchanged: 14, 15, 23 | U4: class A 0; the same explained classes (D1, D2, D7) | OK. The summary line is new (the committed log has none), so the two totals are not compared number by number | `disk-compat-p4-final.log`, `disk-compat-p4-final-results.json` |
| `swarm.sh rs-to-ref ref-to-rs mixed` (default project) | 5/5 PASS each, 66.9 s, 67.1 s, 88.5 s. Rerun at `09ca137`: 5/5 PASS, 68.0 s, 69.9 s, 87.0 s | U5 table: `mixed` FAIL (F-U5-1, before the fix); U5b: `mixed` PASS 5 of 5 in 5 runs, 86-88 s; rs-to-ref and ref-to-rs PASS 5/5 | OK. `mixed` stays fixed | `swarm-p4-final-{rs-to-ref,ref-to-rs,mixed}.log`; rerun `swarm-p4-final-h2-*.log` |
| U7, 30 scenarios (`PROJ=u7 SWARM_ROUTE=1`): magnet x4 | 4/4 PASS each, 57-60 s | U7: 4/4, 59-63 s | OK | `swarm-p4-final-u7-magnet-*.log` |
| U7: trackers x4 | 4/4 PASS each, 51-52 s | U7: 4/4, 50-53 s | OK | `swarm-p4-final-u7-trk-*.log` |
| U7: PEX x4 | PASS: 1, 1, 2 and 1 rounds, 41-83 s | U7: 1, 1, 2, 1 rounds | OK | `swarm-p4-final-u7-pex-*.log` |
| U7: web seeds x3 | PASS: 3, 3, 2 rounds, 32-42 s | U7: 3, 3, 2 rounds, 33-43 s | OK | `swarm-p4-final-u7-ws-*.log` |
| U7: LPD x4 | 1/1 PASS each, 72 s | U7: 1/1, 72 s | OK | `swarm-p4-final-u7-lpd-*.log` |
| U7: DHT x4 (lab) and `dht-daemons-only` | lab: 1/1 PASS each, 37-39 s; daemons-only: 2/2 PASS, 201 s | U7: same | OK | `swarm-p4-final-u7-dht-*.log` |
| U7: encryption `enc-mixed`, `enc-control` (leecher dials) | 18/18 PASS each, 178 s and 180 s. Rerun at `09ca137`: 18/18 PASS, 142 s and 181 s | U7: 18/18, 120-180 s | OK | `swarm-p4-final-u7-enc-*.log`, `swarm-p4-final-h2-u7-enc-*.log` |
| U7: encryption `enc-mixed-seeddial`, `enc-control-seeddial` | 18/18 PASS each, 281.5 s and 281.9 s | U7: 18/18, 259-280 s | OK (durations about 1 s above the doc range; not a pass criterion) | `swarm-p4-final-u7-enc-*-seeddial.log` |
| U7: transport `mixed`, `control` | 18/18 PASS each, 169 s and 230 s | U7: 18/18, 210-232 s | OK | `swarm-p4-final-u7-transport-*.log` |
| U8 (`PROJ=u8`): move | PASS 3/3, 187.1 s | U8: 2 PASS, 187 s | OK | `swarm-p4-final-u8-move.log` |
| U8: rename | PASS 3/3, 130.4 s | U8: 2 PASS, 128 s | OK | `swarm-p4-final-u8-rename.log` |
| U8: verify | PASS 3/3, 54.0 s | U8: 2 PASS, 55-63 s | OK | `swarm-p4-final-u8-verify.log` |
| U8: remove | PASS 3/3, 143.5 s | U8: 2 PASS, 144 s | OK | `swarm-p4-final-u8-remove.log` |
| U8: queue | PASS 3/3, 379.9 s | U8: 2 PASS, 380 s | OK | `swarm-p4-final-u8-queue.log` |
| U8: speed-down, speed-up | PASS 3/3 each, 167.3 s and 168.2 s | U8: 2 PASS, 167 s each | OK | `swarm-p4-final-u8-speed-{down,up}.log` |
| U8: blocklist | PASS 3/3, 133.1 s | U8: 2 PASS, 124-133 s | OK | `swarm-p4-final-u8-blocklist.log` |
| U8: watch | **FAIL in both runs.** Run 1: 1 of 3 rounds passed; check `daemon exits on session_close` failed for rs1 and ref1 ("RPC still answering after 40 s"). Run 2 (`-rerun`): 2 of 3 rounds passed; same check failed for rs1 only. Container states show `restarts=2` for each DUT in both runs, so the daemons did exit and compose restarted them. The reference daemon fails the same check in run 1 | U8: 2 PASS, 130 s | **REGRESSION (harness)**. Not a Rust defect: the reference fails the same check. Likely cause (not confirmed): the driver misses the RPC-down window when the restart takes about 1.4 s (`restart_daemon` in `tools/swarm/scen_u8.py`, line 806). Needs a harness fix, not done here | `swarm-p4-final-u8-watch.log`, `swarm-p4-final-u8-watch-rerun.log` |
| `real-torrent.sh --local-selftest` (both) | REAL-TORRENT PASS. Reference to 100% in 12.1 s, Rust 12.2 s; 7 of 7 files; SHA-256 identical reference vs Rust; web seed sent 13910016 bytes to Rust. Rerun at `09ca137`: PASS, 12.1 s and 12.2 s | UA: ref 12.1 s, Rust 11.6 s; PASS | OK | `real-torrent-p4-final-both.log`, `real-torrent-p4-final-h2-both.log` |
| `real-torrent.sh --local-selftest --variant seeder` (`IMPL=rust`) | PASS, 12.3 s; 7 of 7 files matched. Rerun: PASS, 12.2 s | UA: PASS, 12.1 s | OK | `real-torrent-p4-final-seeder-rust.log`, `real-torrent-p4-final-h2-seeder-rust.log` |
| `real-torrent.sh --local-selftest --variant webseed` (`IMPL=rust`) | PASS, 3.5 s; web seed sent 31659427 bytes. Rerun: PASS, 3.0 s | UA: PASS, 3.5 s | OK | `real-torrent-p4-final-webseed-rust.log`, `real-torrent-p4-final-h2-webseed-rust.log` |

## 3. Regressions

1. **`u8-watch` FAIL (2 of 2 runs).** Verdict is a harness failure; the daemon restarted each time. Doc says PASS. Evidence: `ci-logs/swarm-p4-final-u8-watch.log` lines 77 and 84 (`CHECK FAILED ... RPC still answering after 40 s`), and the same in `swarm-p4-final-u8-watch-rerun.log`. The reference daemon fails the same check (ref1, run 1). Open: fix the restart check in `tools/swarm/scen_u8.py` (`restart_daemon`), then rerun `PROJ=u8 scripts/swarm.sh u8-watch`.

No Rust regression was found in any other suite.

## 4. Open items, not regressions

- A-low (`transmission-remote -l` row order for equal `addedDate` with more than 16 torrents, 3 runs) is still open, as recorded in U9a/U9c.
- The first pass covers the other suites at `2ea315e`. Their daemon code is identical to `09ca137` except for `shim::wide` (MSE DH), which the MSE rerun covers; the base swarm and encryption cells pass on `09ca137`. A full rerun at `09ca137` (about 1.5 h) would remove this caveat if the coordinator wants it.

## 5. Cleanup

- No containers, volumes or networks of this run remain (checked after the last run; `docker ps -a` and `docker network ls` show only the soak and other-project objects).
- `diskcompat-net` (internal, created 2026-11-15 by the U4 run) was reused by `disk-compat.sh` and is left in place. It has no containers, and the script recreates it when absent.
- Tracked `ci-logs/*-p4.log` files that the scripts overwrite were restored with `git checkout` after each run. The new results sit under the `-final` names listed above.

## RF10: harness fixes (U8 watch restart check, ASan smoke exit code)

Daemon code under `crates/` is not touched. Branch `port`, local commit only.

### 1. `tools/swarm/scen_u8.py`: `u8-watch` restart check

- Problem (section 2, row "U8: watch"): the check `daemon exits on session_close` waited for RPC silence. The restart takes 0.6-1.6 s here, so a 0.3 s poll often never saw the RPC down, and the check failed for both implementations although both had restarted (`restarts=2` in the container states).
- Change: `restart_daemon` now reads the RPC session id (`X-Transmission-Session-Id`, drawn by each daemon process at start) before `session_close`, then polls it through a fresh `Rpc` until it differs from the old one (40 s limit). A changed id means a new process. RPC silence is recorded only as information (`<dut>.restart_rpc_silence_seen`). The check name is unchanged. `Rpc` is added to the import from `swarm`. Nothing else in the scenario is changed.
- Runs: `PROJ=u8 scripts/swarm.sh u8-watch` with `LOG_SUFFIX=-rf10-{1,2,3}`, binaries `target/linux/release` (unchanged). Each run: 3 of 3 rounds PASS (rs1, ref1, compare), so both implementations pass 3/3.

| run | result | duration | session id changes seen (rs1, ref1) | log (`ci-logs/`) |
|---|---|---|---|---|
| 1 | PASS 3/3 | 130.1 s | rs1: 2 restarts; ref1: 2 restarts | `swarm-p4-u8-watch-rf10-1.log` |
| 2 | PASS 3/3 | 130.8 s | rs1: 2 restarts; ref1: 2 restarts | `swarm-p4-u8-watch-rf10-2.log` |
| 3 | PASS 3/3 | 131.8 s | rs1: 2 restarts; ref1: 2 restarts | `swarm-p4-u8-watch-rf10-3.log` |

Each run ended with no `u8-` containers or networks left (`docker ps -a`, `docker network ls`). The soak containers were not touched.

### 2. `scripts/asan.sh smoke`: exit code

- Problem (VR-a check 7): the last command of the smoke branch was `ls "$out"/smoke-asan.*`. With no ASan report the glob is unmatched and `ls` fails, so the script exited non-zero on a clean run.
- Change: the exit status of `smoke-webui.sh` is kept (`PIPESTATUS`), the report files are counted with `nullglob` and listed, and the script exits 0 only when the smoke run returns 0 and there are no report files. It exits 1 on a smoke failure or on any `smoke-asan.*` report (ASan or LSan). The report-list loop uses the `${arr[@]+...}` form so that an empty array is safe under `set -u`.
- Verification: no ASan build was run (not requested, and a full build exceeds the time budget). Dry check: the smoke branch was extracted from the script and run with a stubbed `smoke-webui.sh` exit code and stub report files:

| smoke rc | reports | new exit | old (HEAD) exit |
|---|---|---|---|
| 0 | 0 | 0 | 1 on macOS `ls` (2 on Linux, VR-a) |
| 1 | 0 | 1 | |
| 0 | 1 | 1 | |
| 2 | 2 | 1 | |

The dry check ran with the host bash (3.2). The container bash, which runs the real script, was not exercised.
