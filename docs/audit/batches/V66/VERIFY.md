# V66: verification of `port` 07a54259 before the libevent-to-mio work (COORD 66, D-690, D-7200)

Worktree target/wt/V66 (detached 07a54259, full upstream/ copy). Code = B64 ac9b6b19 (later commits are docs/logs only). Logs under ci-logs/ (`*V66*`). Machine load average 15-50 on 10 cores during the gates (other tracks ran too).

## Gates
| Gate | Command | Log | Result | Base | Differences / explanation |
|---|---|---|---|---|---|
| Repo | `git fsck --no-dangling`; `git status --ignore-submodules=all`; files of B64, B60, A59, C58, B57 | repo-V66.log | PASS | – | fsck rc 0, no output; 0 tracked files modified at check time; 237 cell files present and equal to HEAD. Plain `git status` prints `fatal: bad object HEAD` from submodule `upstream`: `.git/modules/upstream` has no object database, so gitlink a6d907d9 cannot be resolved; the working-tree files are present and nothing tracked is affected (not fixed) |
| G0 run 1 | `scripts/ci-inner.sh` (docker) | ci-V66.log | PASS | ci-B64r.log 1417/0/12, unsafe 2063 | CI PASSED, 1417/0/12 summed, unsafe 2063, MISSING 0, devcheck 0; per-module unsafe and per-binary `test result:` lines identical to base (only timings differ). .rc written by hand (wrapper killed; log ends CI PASSED) |
| G0 run 2 | same, second time | ci-V66-run2.log | PASS | run 1 | identical counts and per-binary results; no order/timing flake |
| GP | `scripts/difftest-parsers.sh` | difftest-parsers-V66.log | PASS | difftest-parsers-A59-port.log | none (STOCK and ffp-contract tables equal; detail byte-identical after header) |
| GL | `scripts/difftest-lib.sh` + remote runs | difftest-lib-V66.log | PASS | difftest-lib-B64.log | none (all 199 rows equal; remote 580/574/6; the 57 unclassified rows are the known exception) |
| GPe | `scripts/difftest-peer.sh` (release and `--debug`) | difftest-peer-V66.log, -V66-debug.log, -V66-summary.log | PASS | difftest-peer-B64(-summary).log | none; summary byte-identical; bitfield debug-vs-release 912/3029 as known (D-687) |
| GRPC | `BUILD=1 scripts/rpc-diff.sh` | rpc-diff-V66.log | PASS | rpc-diff-B64.log | none: 2944/2690/254/29, every group line equal |
| GK | `scripts/disk-compat.sh all` | disk-compat-V66.log | PASS | disk-compat-A59.log, C58-RW08-p4 | 18 runs exit 0; 57/41 as base; only clock-dependent alt-speed-enabled, timestamps, counters vary (seen in older logs too) |
| GS | `PROJ=swv scripts/swarm.sh <each of 51 listed>` | gs-V66-summary.log, swarm-V66-*.log | PASS except flake | gs-B64-summary.log (22/22) | 50/51 PASS on the first run; all 22 base scenarios equal (rounds too), incl. rs<->ref, move, verify, webseed, tracker, lpd, dht, uTP. `u8-queue` FAIL: flake under load, see Flakes |
| GA | `scripts/asan.sh test` | asan-V66-full.log (rc 123), asan-V66-rerun-*.log, asan-V66-rep-*.log | **FAIL (OWNER-known)** | asan-C46-full.log rc 0 | heap-use-after-free peer_socket.rs:230 <- peer_io.rs:1614 (p6_ub_peer_io_001_tcp_try_read_survives_io_freed_in_can_read; peer_io and non-lib groups; reproduced on re-run); leak ip_cache.rs:498 (38 groups); leak announcer_http.rs:172 (bug40). All on the OWNER list (D-692, A63 D-6940; fix cell COORD 68); same as asan-A63-base-groups.log on 1ed564b9; not bisected per OWNER |
| GM SB | `scripts/miri.sh` (28 modules + remove_test + bandwidth::p6_bandwidth_tests) | miri-V66-sb.log/.tsv, -sb-rerun3000 | PASS (0 UB) | miri-tb-baseline.md (HK-10, 280 rows, UB 16) | 417 rows: clean 156, unsupported 188, ffi 48, ignored 7, timeout 17, other 1, UB 0. rc 1 only from timeouts not in miri-allow.txt; at 3000 s: 3 clean, 6 ffi, 8 still timeout. "other" = Miri's own time shim panic (session_alt_speeds is_active_minute_unrepresentable_time_is_false) |
| GM TB | `MIRI_TREE=1 scripts/miri.sh` (same) | miri-V66-tb.log/.tsv, -tb-rerun3000 | PASS (0 UB) | HK-10 TB UB 32 | clean 125, unsupported 188, ffi 48, ignored 7, timeout 48, other 1, UB 0; HK-10's 28 TB-only UB rows now clean or timeout; at 3000 s: 33 clean, 15 still timeout |
| GDC | `NO_CACHE=1 scripts/docker-ci.sh` | docker-ci-V66.log, docker-build/smoke-V66-<arch>.log | PASS | docker-ci-B64-9e6df11d.log, C58-e40e2016 (NO_CACHE) | arm64 build ok / smoke PASS, amd64 build ok / smoke PASS; 131 ok, 68 CHECK ok, 0 FAIL per arch = B64; label 07a54259 both images. .rc written by hand (log ends DOCKER-CI PASS) |
| amd64 lane | `scripts/amd64-tests.sh` | amd64-tests-V66.log, -full.log | PASS | amd64-tests-B64.log 1414/1/12 | 1415/0/12, 65 binaries; the B64 failure (fixed in ac9b6b19) passes; 2 spawn tests skipped under qemu (known) |
| Image smoke, GW | `scripts/docker-smoke.sh` per arch; `scripts/smoke-webui.sh` | docker-smoke-V66-rerun-<arch>.log, smoke-webui-V66.log | PASS | B64 smoke, smoke-webui-A35.log | none; GW 29 PASS, 0 failures |

## Flakes (failed, then passed on re-run; each explained)
| Item | Evidence | Explanation |
|---|---|---|
| GS u8-queue | FAIL in 7 runs on 07a54259/1ed564b9/14b9c10f, then 07a54259 1 PASS + 1 FAIL; P4-era 26b3f20 today 2 PASS + 1 FAIL (swarm-V66-*u8-queue*, V66-*load*.txt) | load-dependent first-start order among queued torrents; the C++ reference flips too; scenario code unchanged since 26b3f20; not a Rust regression. Harness needs a settle wait (owed, harness work) |
| GA peer_msgs_test (rc 134) | full + rerun failed (phase4_ltep_handshake_v_is_static_text 10 s recv timeout; once rw13a_send_ut_metadata_request_and_reject_bytes); reps 2/3 ASan, 7/7 plain; same libtransmission code ac9b6b19 6/6 in V66-b2 | timeouts under ASan at load 40+; not bisectable (passes on every commit when quieter) |
| GA timer_test, handshake_test, quark_test (timeout), pkg:difftest rc 101 | full run only; reps 3/3 ASan, 10/10 plain | under ASan at load 40+; failing names lost (outputs overwritten by re-runs), difftest cause unknown |
| G0, GP, GL, GPe, GRPC, GK, GM, GDC | – | no flakes |

## Tests kept (ci-logs/tests-kept-V66.md; old = ci-p6-u0-wt.log + ci-p6-u0a-baseline.log, first runs after `port-1to1-baseline`)
Old 776 (762 + 14 ignored), today 1429 (1417 + 12 ignored); 772 identical, 4 gone; ignored 14 -> 12 (two DISABLED timer tests now run and pass; nothing newly ignored). ci-V66 name set = ci-B64r.
| Old test | Today | Commit | Class |
|---|---|---|---|
| tr-curl-sys link::global_init_easy_init_and_version | utils tests/rw24_curl_link.rs | fc645863 (RW-24, D-7010) | moved |
| tr-libdeflate-sys gzip_round_trip | gzip_round_trip_compressible + _incompressible | 5b8c6957 | table/split |
| libtransmission shim::global::tests::lazy_once_and_mutable | none | bc9a760f (A56 UNS-01, D-6240) | REMOVED with the deleted `UnsafeGlobal` type |
| libtransmission shim::global::tests::non_sync_payload_in_static | none (became a compile_fail doctest in 60d5b99d, deleted with the file) | 60d5b99d, bc9a760f (D-6240, BUG-15b note) | REMOVED with the deleted type |
The last two are recorded (D-6240), but they are removals, not renames or moves, outside the DC units: an OWNER ruling is needed on whether they meet "no test removed".

## Other observations
- Tracked `ci-logs/asan-p4.log` in the main checkout gained one line ("=== asan smoke PASS", 10:59), written by an asan smoke run in the main checkout, not V66's (V66 ran in its worktree). Left as found.
- Hand-written .rc files (G0 run 1, docker-ci, Miri SB): a worker's 590 s alarm killed the shell wrapper and the container finished on its own. The verdict comes from each log's final line.

## Verdict: FAIL
The FAIL comes from GA, and only from the OWNER-known items, reproduced with V66 logs (UAF peer_io.rs:1614, leaks ip_cache.rs:498 and announcer_http.rs:172). bug25 and bug21 did not show (G0 twice clean), and u8-speed-down passed. Every other gate is clean: repository, G0 x2, GP, GL, GPe, GRPC, GK, GS (one load flake, explained), GM SB+TB (0 UB), NO_CACHE docker-ci on both platforms, amd64 lane, image smoke, GW. Open for the OWNER: the 2 recorded test removals (D-6240).
