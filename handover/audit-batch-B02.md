# Batch B02 handover: harness, Miri TB baseline, tools audit

Status: done. Gate run for the whole batch: one run (D-626).

## Units closed (port commits)

| Unit | Commit(s) | Note |
|---|---|---|
| HK-07 | bc7a403, 24e8f21 | |
| BUG-53, BUG-61 | 5b8c695..1eca8c8 | D-1416 |
| HK-08 | de0c727, eb688fa | soak-long stop waits on soaklong-* containers |
| BUG-57 | fd4da8e | |
| BUG-56 | 6959ada | |
| BUG-58 | 311e4eb | |
| BUG-59 | 9b6d525 | |
| BUG-60 | 2612bf8 | |
| HK-10 | 5bc3581 | TB Miri baseline against fresh SB run (D-1402, D-1407) |
| Records | 061d0e6, 1c6ceb2 | D-1405, D-1406, D-1416, D-1417 |
| Logs | 816a3a5 | batch end gate logs |

HK-12 was closed earlier by COORD 3 (not in this batch's commits).

## Gate evidence (batch gate, against the B02 tree)

- G0 (`ci-logs/ci-B02-batch.log`): CI PASSED. Unit tests 841 passed, 0 failed, 14 ignored (summed over all `test result` lines). Unsafe: 3828 total, 3818 with SAFETY note, MISSING 0. Devcheck: 1486 DEV rows, 170 withdrawn, 1316 active, findings 0. cargo deny advisories ok.
- GL (`ci-logs/GL-B02-batch.log`): C++ and Rust QueueInterval_ms=1000, SaveInterval_ms=360000, result agree; unclassified driver differences 0.
- GP (`ci-logs/GP-B02-batch.log`): benc, json, metainfo, magnet counts as logged; debug vs release differences recorded in the log, no new classes.
- GPe (`ci-logs/GPe-B02-batch.log`): scrape 2685/2685 agree; msgs 1900/1900; handshake 1572/1572; records agreeing only after masking LTEP `v`: 0.
- GL, GP, GPe: results identical to the p6-VR logs; the only differing lines are cargo build timings and the "Compiling" lines.
- u10d (`ci-logs/u10d-B02-batch.log`): checked 6000 cases, 0 mismatches, rc 0.
- GRPC (`ci-logs/rpc-diff-B02-batch.log`): 2944 requests, 2925 identical, 19 differing, 3 classes.
- GK (`ci-logs/disk-compat-B02-batch.log`): 57 file pairs with differences, 41 view differences (was 42; the cold2 peer_port difference is gone).
- GS swarm (`ci-logs/swarm-B02-batch-*.log`): all scenarios PASS (u7 dht and trk in all four ref/rs directions, tracker-smoke, tracker-smoke-utp, ut-udp-normal ref and rs). Compose project name PROJ=swa (compose rejects uppercase).
- Soak, 10 min, both entry points (`ci-logs/soak-B02-batch-short.log`, `ci-logs/analyse-soak-B02-batch-short.txt`): time_to_exit 2.06 to 2.97 s, spread 0.91 s. Container exits rc=0.
- u11 (`ci-logs/u11-B02-batch.log`): 95 runs, 95 ok, 0 stalls, 0 failed. PASS.
- docker-ci (`ci-logs/docker-ci-B02.log`): DOCKER-CI PASS; linux/amd64 PASS, linux/arm64 PASS; rc 0.

The gate soaks used MAIN's `target/linux/release` daemon binary. B02 has no product-code change.

## Deferred

- BUG-53 and BUG-61: "code-checked only" items (see `docs/audit/batches/B02/BUG-53.md` and `docs/audit/batches/B02/BUG-61.md`): the HARNESS abort path and the Rust fd-1-closed path. Not exercised by a run. BUG-53 libpsl link test path: open question, not resolved in this batch.
- BUG-59: the B25 order fixture is not built.
- HK-10: 28 TB-only rows remain (`docs/audit/miri-tb-baseline.md`), no TB verdict for them yet.
- D-1417: the user's long soak in `target/soak-long` is uncollected and untouched. The gate soak above is separate.

## Next batch needs

- The user's long soak result (`target/soak-long`) when collected.
- Resolution of the 28 TB-only Miri rows and the B25 order fixture before the BUG-59 closure is final.
- Pick up the B03 units (remote input and data loss) from `docs/audit/PLAN.md`.
