# B103 integration onto A105 (3a2f1ce3)

Cherry-picked in order: RS-17 (3a751201..d3873502, 7 commits), HK-35 (1714f815, c1154f58), HK-36 (631fa5c7, 77ecc6d2), HK-37 (fc0acb1b).

Conflicts: one. docs/audit/PLAN-units-hk.md at fc0acb1b: the HK-35/HK-36 entries (already applied) and the new HK-37 entry were added at the same place; both kept (HK-35, HK-36, HK-37 in order, no duplicates). No code conflict; no track A line (resume_test.rs:956, lint blocks) was overwritten.

Checks: rw31d_common.rs equals c1154f58's file; handover/ equals 3a2f1ce3's; none of C100's granted test lines (announcer_udp_test.rs:52, timer_test.rs:16, test_fixtures.rs:33) are in a changed hunk.
