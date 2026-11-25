# Unsafe report (DC-05)

- Head: B118 0810efde1, on C115 612520652
- Date: 2026-11-25
- Unit: COORD 119, DC-05
- Source of counts: `ci-logs/B119-pre-unsafe.log` (`TOTAL unsafe=2552 SAFETY=2597`) and the count-unsafe section of `ci-logs/ci-B119.log` (lines 3696 onward, same rows).
- Method: `scripts/count-unsafe.sh` scans `crates/` only. Shim and tr-*-sys crates are outside the scan (see the last section).

## Summary

| Measure | Count | Method |
|---|---|---|
| Total `unsafe` (scanned) | 2554 | `TOTAL` line of count-unsafe (B122 re-run, `ci-logs/B122-pre-unsafe.log`) |
| SAFETY notes | 2599 | `TOTAL` line of count-unsafe (B122 re-run) |
| Production | 1440 | Sum of per-file rows, production files (57 files) |
| Tests | 1114 | Sum of per-file rows, test files (112 files) |
| shim/ (approximate) | 82 unsafe, 64 SAFETY | Plain grep, comment-only lines skipped; not in the script's scan |

Production/tests split method: a file counts as a test file when its path has a `tests/` or `test/` directory, or its name ends in `_test.rs`, `_regress.rs`, `_model.rs` or `_libtests.rs`, or it contains `test` in its name. Every other file is production. The split gives 1440 production and 1114 tests (B122 re-run; 1112 before the rebase), which matches the worker figure. SAFETY sums by the same split: 1458 production, 1141 tests (total 2599; 2597 before the rebase).

Per crate and kind (the same split):

| Crate / area | Files | unsafe | SAFETY |
|---|---|---|---|
| daemon (production) | 2 | 33 | 33 |
| utils (production) | 4 | 5 | 5 |
| libtransmission src (production) | 51 | 1402 | 1420 |
| libtransmission tests | 112 | 1114 | 1141 |

## Before and after

| Point | Total unsafe | Production | Tests | Reason for change |
|---|---|---|---|---|
| A106 landing (D-19069) | 2450 | 1381 | 1069 | Base |
| C115 (RS-18) | 2563 | | | +113 through the callers' blocks: RS-18 turns 43 pointer-argument functions into `unsafe fn` (D-19069 (5)) |
| B118 after DC-01..DC-04 | 2552 | 1440 | 1112 | -11 from the DC-01..DC-03 removals |
| B118 rebased onto port eadd92429 (COORD 122, head 85b5f6d4e) | 2554 | 1440 | 1114 | +2 in tests/bug86_regress.rs (lines 117 and 429, per-test counter statics) |

Note: the production/tests split for C115 is not in the sources, so it is left blank.

The +2 come from `crates/libtransmission/src/tests/bug86_regress.rs` (lines 117 and 429), which picked up the per-test counter statics that `port` landed through HK-55/HK-58; this is test code only, and the rebased B118 head 85b5f6d4e carries it. The announcer_udp_test.rs count is unchanged at 4.

## RS-01 lint blocks

- Pass 1 (A105): `unsafe_op_in_unsafe_fn` added 106 unsafe blocks inside unsafe fns (peer_msgs.rs +44, tr_utp.rs +28, port_forwarding.rs +15, peer_mgr.rs +14, tests/rw18_regress.rs +5). Source: `DECISIONS.md` D-11101 (line 1052).
- Pass 2 (A106), test files: 32 `unsafe_op_in_unsafe_fn` hits, of which 9 are lint blocks (dht 4, ev_loop_unit 3, loop_cases 2) and 23 are a file-level allow in rw31f_migrated.rs. Unsafe went 2441 -> 2450. Source: `DECISIONS.md` D-12000 (line 1122) and D-12001 (line 1121).

## Per-module table (count-unsafe rows, top groups)

| Module | Files | unsafe | SAFETY |
|---|---|---|---|
| libtransmission/src (production) | 51 | 1402 | 1420 |
| libtransmission/src/tests | 112 | 1114 | 1141 |
| daemon/src | 2 | 33 | 33 |
| utils/src | 4 | 5 | 5 |

## Top 20 files (count-unsafe output)

| # | File | unsafe | SAFETY |
|---|---|---|---|
| 1 | crates/libtransmission/src/session.rs | 293 | 298 |
| 2 | crates/libtransmission/src/torrent.rs | 222 | 217 |
| 3 | crates/libtransmission/src/peer_mgr.rs | 193 | 198 |
| 4 | crates/libtransmission/src/peer_io.rs | 134 | 135 |
| 5 | crates/libtransmission/src/tests/rw18_regress.rs | 115 | 115 |
| 6 | crates/libtransmission/src/tests/session_test.rs | 115 | 115 |
| 7 | crates/libtransmission/src/peer_msgs.rs | 79 | 83 |
| 8 | crates/libtransmission/src/announcer.rs | 73 | 73 |
| 9 | crates/libtransmission/src/tests/rw31f_ev_loop_unit.rs | 47 | 47 |
| 10 | crates/libtransmission/src/tr_dht.rs | 44 | 51 |
| 11 | crates/libtransmission/src/tr_utp.rs | 40 | 40 |
| 12 | crates/libtransmission/src/tests/rw31c_peer_io.rs | 39 | 39 |
| 13 | crates/libtransmission/src/tests/bug86_regress.rs | 38 | 38 |
| 14 | crates/libtransmission/src/tests/peer_msgs_test.rs | 35 | 35 |
| 15 | crates/libtransmission/src/rpcimpl.rs | 33 | 33 |
| 16 | crates/libtransmission/src/tests/rw19c_regress.rs | 32 | 32 |
| 17 | crates/libtransmission/src/tests/rw31f_migrated.rs | 32 | 32 |
| 18 | crates/libtransmission/src/sys_net.rs | 30 | 30 |
| 19 | crates/libtransmission/src/tests/cache_session_thread_test.rs | 25 | 25 |
| 20 | crates/libtransmission/src/port_forwarding.rs | 24 | 24 |

Funnels: by file name only (not verified against code), tr_dht.rs, tr_utp.rs and sys_net.rs look like FFI boundary files, and they are in the top 20. session.rs, torrent.rs and peer_mgr.rs are the largest files and are not named as FFI.

## shim/ (approximate, not scanned)

`crates/libtransmission/src/shim/` is not scanned by `scripts/count-unsafe.sh`. Plain grep for `\bunsafe\b`, comment-only lines skipped: 82 unsafe, 64 SAFETY lines (SAFETY figure from the COORD brief, not re-counted here).

| File | unsafe |
|---|---|
| ptr.rs | 22 |
| conc.rs | 15 |
| fmt_libtests.rs | 12 |
| locale.rs | 7 |
| fmt.rs | 6 |
| strings.rs | 6 |
| slice.rs | 5 |
| fast_float_libtests.rs | 5 |
| sys.rs | 4 |

The tr-*-sys crates (for example tr-dht-sys, tr-utp-sys, tr-miniupnpc-sys) are not scanned either, so their unsafe is not in any figure above.
