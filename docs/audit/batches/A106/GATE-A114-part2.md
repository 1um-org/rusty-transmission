# A106 gate part 2: lint-on build and differential gates (gate worker 114-G2)

Gated commit 474a8ef5e (worktree target/wt/A106-E2, fast-forwarded from f54e526a8), heavy slot heavyA3. Load = host `uptime` 1-minute figure, start / end of each run. Base logs from port: grpc-A91g (C100 gate: 2944/2701/243), gs-A91g-summary, gpe-A91g, gk-A88g, gl-B92, gp-B86 (as the C100 gate part 3).

| Run | Command | Result vs base | Log | Load start/end | Disk free |
|---|---|---|---|---|---|
| lint-on | `scripts/dev.sh env RUSTFLAGS="-W unsafe_op_in_unsafe_fn" cargo check --workspace --all-targets --message-format short` | rc 0; unsafe_op_in_unsafe_fn lines 0; 4 E0133 warnings, all in crates/tr-dht-sys/tests/link.rs (36, 39, 45, 63), a tr-*-sys crate outside RS-01; none in other crates | ci-logs/lint-on-A114g.log, .rc | 19.08 / 20.77 | 87 GiB |
| GRPC | `BUILD=1 scripts/rpc-diff.sh` | rc 0; 2944 / 2701 identical / 243 differing, 29 classes; the 243 differing ids equal the A91g list (differing_requests ids identical, same as C100) | ci-logs/grpc-A114g.log, -results.json, .console.log, .rc | 20.22 / 20.55 (start above 20: slip, see findings) | 84 GiB |
| GS | `LOG_SUFFIX=-A114g PROJ=swa scripts/swarm.sh <the 52 names>` | rc 0; 52/52 PASS; scenario, status, rounds, passed identical to gs-A91g-summary.log (diff of RESULT lines without time and duration empty) | ci-logs/gs-A114g.console.log, .rc, swarm-p4-<scenario>-A114g.log | 17.87 / 13.19 | 113 GiB |
| GPe | `scripts/difftest-peer.sh` | rc 0; byte-identical to gpe-A91g.log (diff empty) | ci-logs/gpe-A114g.log, .console.log, .rc | 11.70 / 5.86 | 125 GiB |
| GK | `scripts/disk-compat.sh` | rc 0; 57 file pairs with differences, 41 view differences (as base); remaining diff vs gk-A88g.log only timestamps, .progress.mtimes values, and which files are byte-identical vs equal after normalisation (stats.json, resume), same clock-dependent class as C100 | ci-logs/gk-A114g.log, .console.log, .rc | 5.47 / 9.36 | 123 GiB |
| GL | `scripts/difftest-lib.sh` | rc 0; log byte-identical to gl-B92.log (diff empty); 57 unclassified driver differences | ci-logs/gl-A114g.log, .console.log, .rc | 14.88 / 12.92 | 124 GiB |
| GP | `scripts/difftest-parsers.sh` | rc 0; result lines equal to gp-B86.log (debug vs release differences 0 in benc/json/metainfo/magnet); only added lines in the console log are 2 builds' rustc warnings (dropping_copy_types at session.rs:3474, see findings) | ci-logs/gp-A114g.log, .console.log, .rc | 13.38 / 4.80 | 121 GiB |

## Findings
1. GRPC started at load 20.22 (rule: below 20). I started it without re-checking; no failure, so no re-run. The lint-on run started at 19.08 and the GS run at 17.87.
2. The compiler warning `dropping_copy_types` (calls to `std::ptr::drop_in_place` with a pointer to a Copy value, crates/libtransmission/src/session.rs:3474 via macro tr_session_drop_fields, invoked at 6886) appears in the release and debug builds of the GP run and in the lint-on build; also two at crates/libtransmission/src/tests/bug100_miri_model.rs:245 and :289. Warnings only, no gate impact; reported to the COORD.
3. Slips: gpe2.lock and gk.lock release/take were chained in one Bash call with other commands (rmdir gpe2.lock; mkdir gk.lock) instead of each as its own command; the locks were handled correctly.
4. Tracked logs overwritten by the scripts (rpc-diff-p4*, difftest-peer-p4.log, disk-compat-p4*, difftest-lib-p4.log, difftest-parsers-p4.log) were copied to the A114g names first and restored with git checkout. `PROJ=swa scripts/swarm.sh down` run after GS; no swa container left.
