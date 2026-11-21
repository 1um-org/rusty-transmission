# B83 gate (COORD 85, D-9190)

Landing head: B83L, code e958a99a = B83 units + BUG-86b + BUG-86c rebased onto `port` b04c6882 (C84, A86 landed); records-only rebase onto later `port` at landing (D-642). Base for the landing gate: G0 ci-logs/ci-A86s2.log 1695/0/12, unsafe 1801 (production 1238, tests 563), full ASan ci-logs/asan-A86s-full.log rc 0, 180 groups (D-19037).

| Gate item | Head | Result | Log | Load start/end |
|---|---|---|---|---|
| fmt, devcheck | e958a99a | clean, 0 findings | (in worker report) | - |
| G0 | e958a99a | rc 0, 1718/0/12 summed (base 1695 + 23 new: B83 units 12, BUG-86b 2, BUG-86c 9); test-names missing 0 (warn-only: 2 shim::strings::write_tests, SessionTest_honorsSettings split by interleaved output in base and head alike) | ci-logs/ci-B83L.log, ci-logs/test-names-B83L.log | ~13 / 2.4 |
| Unsafe | e958a99a | 1804 (production 1235, tests 569); production -3 vs base (RS-06a 1 removed, RW-21 adds 2 removed), tests +6 (BUG-86b 2, BUG-86c 2, BUG-86c rpc callback 2; tr_sessionSetRPCCallback is an unsafe fn) | ci-logs/count-unsafe-B83L.log | - |
| Full ASan | e958a99a | rc 0, 184 groups (180 + 4 new), no verdict change; new groups rs06_server_api_compat clean, rs06_rpcimpl_golden / rs07b_sitename_golden / rs07b_trackerstats_golden LEAK(harness) (accepted class) | ci-logs/asan-B83L-full.log | 2.5 / 12 |
| G0 (A85 base) | d991f256 | rc 0, 1684/0/12 (base ci-A85.log 1661 + 23); test-names missing 1 = parse artefact (crc32c_check_value present in both logs: ci-A85.log:1743, ci-B83r.log:1865) | ci-logs/ci-B83r.log | 3.8 / 4.2 |
| Unsafe (A85 base) | d991f256 | 1802 (production 1260, tests 542) | ci-logs/count-unsafe-B83r.log | - |
| GRPC | d991f256 | 2944/2690/254/29, groups equal; only daemon-stop exit codes 0 vs 137 differ in assert-seed-idle-mode / assert-seed-ratio-mode rows with equal request counts (known stop timing, ~4 of 56 older logs show :0) | ci-logs/rpc-diff-B83r.log | 3.6 / 19.5 |
| Full ASan (A85 base) | d991f256 | rc 0, 181 groups, no verdict change | ci-logs/asan-B83r-full.log | 15.1 / 23.4 |
| GS | d991f256 | 52/52, no re-run | ci-logs/swarm-B83r-summary.txt | 20.6 (over 20, own ASan tail) / 17.9; peaks 25-30 |
| G0 (B81 base) | 2b1142b5 | rc 0, 1657/0/12 (base 1645 + 12) | ci-logs/ci-B83.log | 3.42 / 3.24 |
| GRPC (B81 base) | 2b1142b5 | 2944/2690/254/29 | ci-logs/rpc-diff-B83.log | 3.10 / 4.86 |
| Full ASan (B81 base) | 2b1142b5 | rc 0, 179 groups, no verdict change | ci-logs/asan-B83-full.log | 4.2 / 17.9 |
| GS (B81 base) | 2b1142b5 | 52/52, no re-run | ci-logs/swarm-B83-summary.txt | 2.3 to 33.3 per scenario |
| UDP (B81 method) | 2b1142b5 | (a) head vs head 0 rows in 5/11 modes; (b) head vs base 25902279 0 rows in 3/11, same magnitude as (a); (c) head vs ref equal to base vs ref in every mode with a B83 figure. Read as run-to-run noise: no announcer UDP file changed in B83; noisier than B81 (B81 (a) 0 in 10/11). UDP started at load 23.2 (slip) | ci-logs/B83-gate-udp-compare.txt | 23.2 / - |
| Checkpoint docker-ci | 25902279 | cached, both platforms PASS (arm64 build 21 s smoke 144 s; amd64 build 58 s smoke 155 s); amd64-tests PASS 1643/0/12, 66 binaries | ci-logs/docker-ci-B83cp.log, ci-logs/amd64-tests-B83cp.log | 14.05 / 25.85 |
| BUG-54 case (d) | checkpoint image sha256:e580aa70 (25902279) | PASS, close 10.48 s, exit 0 | ci-logs/docker-B83-BUG54-d.log | 9.72 / 13.49 |
| Swarm DNS race | 25902279 | u7-pex-rs-receives 20/20 in a row, u7-enc-control-seeddial 5/5, u7-magnet-rs-to-ref 5/5 | ci-logs/swarm-B83-dns-summary.txt | 2.6-19.9 |

## Units
| Unit | Decision | Commits (pre-rebase ids) | Review |
|---|---|---|---|
| RS-06 rpcimpl part | D-9101 | ac9fc4cf, 9eb01ed4 | RS-06a-review1 ACCEPT (lows fixed) |
| RS-06 rpc_server + api_compat part | D-9110 | 655e13bd, 0c7c258c | RS-06b-review1 FIX -> fixed (F1-F4) |
| RS-07 skip (-1 -> Option at RPC) | D-9130 | 3ccd5ad5, a8e32e9b | RS-07b-review1 FIX -> fixed |
| RW-21 adds | D-9131 | f881fda5 | RW-21-review1 ACCEPT |
| Swarm addroute DNS race | D-9120 | 40662266 | swarm-dns-review1 ACCEPT |
| BUG-86b (D-19032) | D-9140 | add33365, 31c0726e | BUG-86b-review1 FIX -> review2 ACCEPT |
| BUG-86c (D-19033) | D-9150 | 282188b7 | BUG-86c-review1 ACCEPT (nits fixed in 76669160 / d991f256) |
Reviews: docs/audit/batches/B83/reviews/.

## Findings and slips
- UDP comparison noisier than B81 at higher load; head-vs-head noise equals head-vs-base; no UDP file changed. No home needed; the next UDP unit should run below load 20.
- GRPC stop exit-code flip (0 vs 137) in two seed-mode rows: known harness stop timing, equal request counts.
- Swarm driver still does one-shot name lookups after the daemons are ready (swarm.py:115, scen_u7.py:142-155, :759, :862): low risk, optional retry (no unit).
- Slips: UDP started at load 23.2 and GS at 20.6 without the 30-min wait; a fixer's command contained `rm -rf /dev/null` (no effect); a fixer deleted its build dir with a relative path (`rm -rf target`, only its own dir); worker 85-6 found heavyB5 already gone at its `rmdir` (another worker's slot use overlapped).
- Denied (auto-mode classifier), not retried in the same form: `cp -cR upstream/. target/wt/B83-W/upstream/` (worker 85-3); it then used `rsync -a --exclude=/.git upstream/ target/wt/B83-W/upstream/`, the D-19031 form.
- OWNER items done: BUG-86b (D-19032), BUG-86c with upstream comparison and RPC sweep (D-19033), BUG-54 case (d) on the checkpoint image.
