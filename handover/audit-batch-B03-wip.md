# B03 wip (track B)

Wave 1: COORD 6, then COORD 9 (briefs: handover/b03-unit-worker.md, handover/b03-integrator.md; heavy lock target/heavyB.lock), D- block D-1200..D-1299. Plan (dependency order): BUG-05 → BUG-28 → BUG-27 → BUG-04 → BUG-26 → BUG-20. Wave 2: BUG-35, BUG-23 (+ batch GDC).
Unit docs: docs/audit/batches/B03/<unit>.md. Logs: ci-logs/<gate>-B03-<unit>.log. Worktrees target/wt/B03-<unit>, branch B03-<unit>.
Integration waits for HK-06 on `port` (D-623).

D-626 (user): batch gates. COORD 9 runs all 8 units + batch GDC. Batch branch B03 (worktree target/wt/B03), D-1207. Baseline G0 ci-logs/ci-audit-BUG-46.log (839/0/14, unsafe 3828). D-numbers: 05 D-1203 (+D-1200..1202), 27 D-1204, 26 D-1205, 20 D-1206, 23 D-1208, 35 D-1209, 28 D-1210, 04 D-1211.

| unit | status | branch / commits | evidence |
|---|---|---|---|
| BUG-05 | on B03 (83cbb57) | squashed | gr-B03-BUG-05-{before,after}.log |
| BUG-27 | on B03 (2651e47) | squashed | gr-B03-BUG-27-{before,after}.log |
| BUG-20 | on B03 (87f6d59) | squashed | gr-audit-BUG-20-before.log, gr-B03-BUG-20-after.log |
| BUG-26 | on B03 (4e5530f, incl. line-check fixup) | squashed | gr-B03-BUG-26-{before,after}.log |
| BUG-23 | on B03 (2457c7e, incl. line-check fixup) | squashed | gr-B03-BUG-23-{before,after}.log |
| BUG-35 | on B03 (9a1b33b) after 2 reworks | squashed | gr-B03-BUG-35-{before,after}.log |
| BUG-28 | on B03 (274c863) after review fixes | squashed | gr-B03-BUG-28-{before,after}.log |
| BUG-04 | on B03 (afdc8dd); PW-B6 helper-only test (D-1212) | squashed | gr-B03-BUG-04-{before,after}.log |

Batch gates: handover/b03-batch-gates.md (after all 8 on B03), then GDC (target/gdc.lock), then integrate B03 on port under port.lock.
All 8 on B03 HEAD 63ee727. Pre-gate G0 ci-logs/ci-B03-pre.log failed line-check only (fixed). Batch gates running (2 gate workers): G0/GK/GP and GPe/GRPC/GW/GS.

2026-11-17 later: B03 rebased onto port (B02+B04a) -> HEAD 78fc22e (BUG-28 review fix restored, DEV 471/472 magnet note). First batch G0 (ci-B03-batch.log, pre-rebase) failed count-unsafe MISSING at resume.rs (squash lost b6b6ebd; fixed). GPe pre-rebase: 2724 differences, all intended (docs/audit/batches/B03/gpe-differences.md, untracked). Gates re-running on 78fc22e: A=G0/GK/GP, B=GPe/GRPC/GW/GS. Locks per D-628 (gpe2.lock). Test-file unsafe +13 (announcer_test +2, cache_test +4, peer_msgs_test +3, resume_test +4): record as D-1213 exception at integration. Stash in WT holds a modified ci-logs/difftest-peer-p4.log (drop-safe).

CLOSED 2026-11-17: B03 integrated on port (ff to 90fb11e). See handover/audit-batch-B03.md and handover/coord-9.md.
