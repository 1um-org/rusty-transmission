# B03 wip (track B)

Wave 1: COORD 6, D- block D-1200..D-1299. Plan (dependency order): BUG-05 → BUG-28 → BUG-27 → BUG-04 → BUG-26 → BUG-20. Wave 2: BUG-35, BUG-23 (+ batch GDC).
Unit docs: docs/audit/batches/B03/<unit>.md. Logs: ci-logs/<gate>-B03-<unit>.log. Worktrees target/wt/B03-<unit>, branch B03-<unit>.
Integration waits for HK-06 on `port` (D-623).

| unit | status | branch / commits | evidence |
|---|---|---|---|
| BUG-05 | committed on branch, G0 run in flight, not integrated | B03-BUG-05 37240ac (base d472cab) | GR before: ci-logs/gr-B03-BUG-05-before.log FAILED 1; after log suspect (0 passed, 1 filtered out) |
| BUG-28 | todo | | |
| BUG-27 | todo | | |
| BUG-04 | todo | | |
| BUG-26 | todo | | |
| BUG-20 | todo | | |
| BUG-35 | wave 2 | | |
| BUG-23 | wave 2 | | |
