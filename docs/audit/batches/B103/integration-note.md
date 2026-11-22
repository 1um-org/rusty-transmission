# B103 integration onto A105 (3a2f1ce3)

Cherry-picked in order: RS-17 (3a751201..d3873502, 7 commits), HK-35 (1714f815, c1154f58), HK-36 (631fa5c7, 77ecc6d2), HK-37 (fc0acb1b).

Conflicts: one. docs/audit/PLAN-units-hk.md at fc0acb1b: the HK-35/HK-36 entries (already applied) and the new HK-37 entry were added at the same place; both kept (HK-35, HK-36, HK-37 in order, no duplicates). No code conflict; no track A line (resume_test.rs:956, lint blocks) was overwritten.

Checks: rw31d_common.rs equals c1154f58's file; handover/ equals 3a2f1ce3's; none of C100's granted test lines (announcer_udp_test.rs:52, timer_test.rs:16, test_fixtures.rs:33) are in a changed hunk.

## Rebase onto C100-R 15212a09 (worker 103-I3)

Rebased B103-int (13 commits) with `git rebase --onto 15212a09 3a2f1ce3`. No conflicts: no hunk was resolved by hand. Checked after the rebase: no diff hunk against 15212a09 touches a C100-held test line (timer_test.rs:16, test_fixtures.rs:33, announcer_udp_test.rs:52, dht_test.rs:57, rw31d_conn_core.rs:20, scripts/miri.sh 26 and 42, and the other lines in inflight-C.txt); no change under handover/; changed paths only in the allowed set; no conflict markers.
