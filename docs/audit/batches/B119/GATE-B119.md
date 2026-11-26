# GATE-B119: DC-05 final verification of B118 (COORD 119, D-12500)

Worktree target/wt/A98-S9, branch B118. Code = B118 baf3b6b98 on C115 dc507e28e (later commits are docs/logs only). Logs under ci-logs/ (`*B119*`). Pre-checks ran on ea3ffbe20; the gates on ea3ffbe20 / 0810efde1 stand by the diff stat (later C115 changes touch test files only).

## Gates
| Gate | Command | Log | Result | Base | Differences / explanation |
|---|---|---|---|---|---|
| Pre-checks | check, clippy, fmt, gen-mods, line-check, devcheck, unsafe count, lint-on (dht too) | B119-pre-*.log (.rc) | PASS | – | all rc 0; devcheck 0 findings; unsafe 2552; lint-on 0 hits |
| G0 | `scripts/ci-inner.sh` (docker) | ci-B119f.log (final), ci-B119.log (earlier, ea3ffbe20) | PASS | A114 | final rc 0, CI PASSED, 2465/0/27 summed (earlier run 2464/0/27), unsafe 2552, SAFETY 2597, devcheck 0. Load at start 22.86 (slip: started after about 1 min of checks) |
| test-names | `scripts/test-names.py` with the HK-57-fixed tool (port 6bbbd8819) | hk57-new-A114-vs-B119f.out, hk57-new-B119f-vs-A114.out | PASS | A114 | MISSING only tr-libdeflate-sys crc32_check_value (D-19073/D-19074); 8 added keys (6 C115 tests, gzip_compress_header_and_trailer, discover_symbol_links); +1 vs ci-B119 = error_string_known_codes restored; old pair cmp identical. The pre-fix tool mislabelled a result block that precedes its own header (0-test binary, ci-B119f.log lines 60-65): HK-57 |
| Full ASan | `scripts/asan.sh test` | asan-B119f-full.log | PASS | port 241 groups | rc 0, build section present, 244 groups; new bug110/bug111/bug113 clean, ip_cache allowed row, 0 sanitizer error lines; load 3.3 |
| New-test loop | C115 script b8600708d | newtests-B119f.log | PASS | – | 90/90 (60 serial + 30 parallel) from per-run lines; load 3.9. ci-logs/newtests-fail/fail-serial-34.log is track C's HK-53 pre-fix evidence (cc8b8cf52), accepted |
| GP | `scripts/difftest-parsers.sh` | GP-B119.log | PASS | gp-B86.log | rc 0, equal |
| GL | `scripts/difftest-lib.sh` | GL-B119.log | PASS | gl-B92.log | rc 0, 580/574/6, 57 unclassified (known), equal |
| GPe | `scripts/difftest-peer.sh` | GPe-B119.log, difftest-peer-p4.log | PASS | gpe-A114g.log | user's approval 2026-11-26 ("ok, do it.", via OWNER); run on B118 81e5332b4 under gpe2.lock, load 3.51 at start, 4.96 at end; rc 0; all 8 modes equal to A114g: compact 2746/2746/0, bitfield 3029/804/2225 (5 classes), clientid 3608/3550/58 (1), mse 2947/2947/0, announce 2968/1823/1145 (3), scrape 2685/2522/163 (1), msgs 1900/1607/293 (7), handshake 1572/1572/0; 0 crashes either side; 0 LTEP-masked records |
| GRPC | `scripts/rpc-diff.sh` | grpc-B119.log | PASS | grpc-A114g-results.json | rc 0, 2944/2701/243, ids equal |
| GK | `scripts/disk-compat.sh all` | gk-B119.log | PASS | A114g | rc 0, 57 pairs / 41 view differences as A114g |
| GS | `scripts/swarm.sh` (gs-*-B119, swarm-p4-*-B119) | gs-*-B119.log | PASS | gs-A114g.console.log | 52/52 PASS, RESULT lines equal to base |
| Loops on 0810efde1 | hang, daemon, race, close, W22, signal parity | hang-B119/summary.txt, close-B119.log, sigparity-B119.log | PASS | – | hang 90/90, daemon 390/390 (per-run lines, HK-51), race 500, close 300, W22 50/50; signal parity rc 1 with only the 6 known lines in each of the four cases |
| Link tests | D-19074 | link-miniupnpc-B119, link-libdeflate-B119 | PASS | – | miniupnpc 3 passed (incl. error_string_known_codes, discover_symbol_links); libdeflate 3 passed (gzip_compress_header_and_trailer, CRC32 0xCBF43926, ISIZE 9) |
| Miri SB / TB | `scripts/miri.sh` (17 A114 modules) | miri-sb-B119, miri-tb-B119 (rc 1, loads 13.05 / 7.42) | PASS (UB expected only) | A114g | this run's rows only (the .tsv is appended). SB: UB 6 (expected bug100 old-form), clean 122, ffi 2, ignored 6, test-failed 20, unsupported 11. TB: UB 3 (expected), clean 120, ffi 2, ignored 6, test-failed 25, unsupported 11. New rows vs A114: see Findings |
| GDC | `scripts/docker-ci.sh` | docker-ci-B119.log | PASS | – | rc 0, DOCKER-CI PASS, 18:52:48-18:59:53: arm64 build ok 41 s smoke PASS, amd64 build ok 91 s smoke PASS, 0 failures each. OWNER-accepted: layers rebuilt (apt and COPY steps executed, only base FROM images CACHED); the cargo step uses BuildKit cache mounts (incremental release build, not a cold compile); labels cd8c5700a (arm64) and 93a6b3e22 (amd64), log-only commits over code baf3b6b98, same source hash 6a6064510368; marked dirty by untracked files |
| amd64 lane | `scripts/amd64-tests.sh` | amd64-tests-B119.log | PASS | G0 | rc 0, AMD64-TESTS PASS passed=2463 failed=0 ignored=27 binaries=66 (= G0 2465 less the 2 known qemu skips SpawnAsyncCwdMissing / MissingExec); throwaway image only |
| Unsafe | `scripts/count-unsafe.sh` | docs/audit/unsafe-final.md | done | – | 2552 / SAFETY 2597 |

## Findings
- Miri new rows vs A114 (homes): TimerTest_destroyedTimersStop = HK-54 (base load row: head 2/3 then 5/6, port 3/3 then 5/6; the :656 assertion is before the destroy, so the counted call came before it: lateness). TimerTest_RW31_timerSetFromInsideCallback = HK-56 (head 0/3, port 0/3 under SB; alternating runs head 5/6, port 4/6): explained row of DEV timer_ev.005, no product change. Six TB rw31f_golden rows (f1e, f1h, l2, l5b, t2, t7) are load rows of the full run at load 7-13, 3/3 alone (HK-54 finding). Logs miri-B119-rows-*, miri-B119-mbase*, miri-B119-head2*/base2* (base runs on branch B119-mbase).
- test-names mislabelling by the old tool = HK-57 (fixed on port in 6bbbd8819).
- Rebase onto port eadd92429 (COORD 122): head 85b5f6d4e; code diff vs baf3b6b98 = announcer_udp_test.rs, bug86_regress.rs, scripts/test-names.py only, each equal to port's (HK-55, HK-57, HK-58). Re-run on 85b5f6d4e: pre-checks fmt/clippy/check rc 0, unsafe 2554 (+2 tests, see unsafe-final.md); modules natively announcer_udp_test 17/0, bug86_regress 20/0; ASan groups of both rc 0. All other gates stand by this diff stat; GPe still held for the user.
- GPe was held for the user (D-19075). It ran on 2026-11-26 after the user's approval: PASS, equal to A114g.

## Refusals and slips
- 119-G2: the GPe command was refused by the classifier. 119-M2: a cp + worktree remove + rmdir compound was refused. 119-G7: a view loop over the docker-ci logs was refused. Wording in the coord-119 handover.
- Slips: base Miri run at load 30; chained uptime/grep calls; G0 at load 22.86.

## Verdict: PASS (GPe included, 2026-11-26)
