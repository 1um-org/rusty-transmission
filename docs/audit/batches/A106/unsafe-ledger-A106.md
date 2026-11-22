# A106 unsafe ledger: reconciliation of scripts/count-unsafe.sh along the cell (110-P4, COORD 110)

Script: `scripts/count-unsafe.sh` (counts `unsafe` keywords in crates/*/src/**/*.rs; excludes crates/*/src/shim/** and crates/tr-*-sys; crates/*/tests/ is not scanned). Base of the reconciliation: A106 I5 head fdbc0fdea, total 2397. End: A106 head 07f4899e5 (I7), total 2416. Difference +19.

## Totals along the cell (as recorded by the integrators and unit runs)
| Point | Total | Delta |
| I5 head fdbc0fdea | 2397 | |
| J1 run (BUG-106/103B form B tests + fix) | 2403 | +6 |
| D108 on its own base | 2363 -> 2366 | +3 (three test files) |
| C109 (BUG-109) | 2397 -> 2403 | +6 |
| I6 (J1, D108, C109, J2 integrated) | 2416 | +19 |
| I7 (J3, D112 added) | 2416 | 0 (-1 +1) |

The I6 note "sum of unit deltas ~2415" is explained: J1 alone is +6 (2403); HK-46 (test `hk46_regress.rs`, +1) was integrated with J1 at I6, so J1 + HK-46 = +7. 7 + 3 + 6 + 3 = 19.

## Per-unit deltas, production vs test (script totals)
| Unit | Production | Test | Evidence (file, delta from the per-file listing, base fdbc0fdea -> head) |
| BUG-106 / BUG-103 form B (J1) | +1 | +5 | torrent.rs 203 -> 204 (`let (ctor, dup) = unsafe { (&mut *ctor_p.get(), dup_p.get().as_mut()) }`, form B add on the session thread); tests/bug106_regress.rs +5 (`git diff -U0 943a13a0f^ b3cf49722`: 2 single-line sites plus 3 `unsafe {` blocks) |
| HK-46 | 0 | +1 | tests/hk46_regress.rs +1 (one `unsafe {`; commit 245cf956c) |
| BUG-108 (D108, parts 1-3) | 0 counted (shim not counted: 7 -> 13, +6: `unsafe impl Sync` for Mutex, Condvar, Promise and the three UnsafeCell reads, conc.rs) | +3 | tests/bug108_regress.rs +1, bug108_condvar_regress.rs +1, bug108_mutex_regress.rs +1 |
| BUG-109 (C109) | -1 | +7 | session.rs -1 (an `unsafe {` block removed, commits aed42f73b^..42c8ec3ef); tests/bug109_regress.rs +7 |
| BUG-107 (J2) | +3 | +0 counted (daemon/tests/bug107_session_thread.rs holds 6 `unsafe` lines, outside the script's scope) | daemon.rs 20 -> 23 (+7 added, -4 removed lines: from_raw, SessionRef reload and config-dir closures, SaveSettings, LoadTorrents, ctor) |
| BUG-101 H1 (J3) | -1 | 0 (bug101_h1_regress.rs has no unsafe) | session.rs -1 (`unsafe { bandwidth_group_helpers::bandwidthGroupRead(session, config_dir) }` removed from the call site, df33863c6^..cda8bb14b) |
| BUG-112 (D112) | 0 | +1 | tests/bug112_regress.rs +1 (`unsafe { tr_sessionClose(session, 15) }`); no production file changes its count (0..566c2a26b session.rs has no unsafe line change) |
| RS-01, RS-05, BUG-95, BUG-97..BUG-100, BUG-102..BUG-104, RW-19c, RW-19d, HK-39 | already in the 2397 (I5 head) | | not in this reconciliation |

## Sum
Production: +1 (BUG-106) -1 (BUG-109) +3 (BUG-107) -1 (BUG-101 H1) = +2. Test: +5 +1 +3 +7 +1 = +17. Total +19. 2397 + 19 = 2416. The difference is zero.

Per-file check (the live script run on `git archive fdbc0fdea crates/libtransmission/src crates/daemon/src` against the head; the other crates are unchanged, base total there 2392 + 5 = 2397): daemon.rs 20 -> 23 (+3); session.rs 292 -> 290 (-2); torrent.rs 203 -> 204 (+1); new test files bug106_regress 5, bug108_condvar_regress 1, bug108_mutex_regress 1, bug108_regress 1, bug109_regress 7, bug112_regress 1, hk46_regress 1 (+17). Sum +19; head TOTAL unsafe=2416, SAFETY=2462, no missing SAFETY line.

## Notes
- The shim count is apart from the script: shim unsafe 7 -> 13 (BUG-108: +2 in the first commit set, +2 and +2 for the Condvar and Mutex parts, per the DEV shim.conc rows).
- BUG-107's daemon test lines are outside the script (crates/daemon/tests/); they are listed here for completeness, 6 lines, each with its SAFETY line.
- Lint blocks (RS-01 / D-685) are booked apart later, after the rebase.
- Method limits: a plain `git diff -U0` line grep over a commit range is not reliable for torrent.rs in J1's range (commit b3cf49722 ran rustfmt over the whole file; restored by e4fe1865 at I6), so the per-file listing of the script is the authority; the ranges above were used for attribution only.
