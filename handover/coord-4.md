# COORD 4 handover (B01 wave 2, interrupted before wave end)

State: HK-11 and UNS-00 closed on `port`. HK-06 committed on branch B01-HK-06 (cf4b9df, worktree target/wt/HK-06), NOT integrated: a haiku follow-up worker was still changing `scripts/asan.sh` exit gating (accepted LSan leak classes via read-only scripts/asan-leaks.py; new docs/audit/asan-allow.txt) when COORD 4 was ended. GDC not run; handover/audit-batch-B01.md and the PLAN.md status column not written.

Done: HK-11 8fa9c29 + 6288c80 (D-1000, D-1001; review PASS; devcheck 0). UNS-00 9d57d8a + 5531415 (D-1002; review PASS; ci-logs/ci-B01-UNS-00.log --network none CI PASSED 836/0/14, unsafe 3830; deny-inject exit 1; daemon image builds offline). Live table: handover/audit-batch-B01-wip.md "Wave 2".

Next: check branch B01-HK-06 for the asan commit (evidence ci-logs/asan-B01-HK-06*.log, HK-06.md); review (different agent), integrate under port.lock with a DECISIONS line (D-1003: Miri known sites M-02/N-01/F-08 listed KNOWN via docs/audit/miri-allow.txt, not counted; asan leak gating), devcheck, remove worktree + target dir by explicit path. Then GDC both platforms holding target/gdc.lock, handover/audit-batch-B01.md, PLAN.md unit status. D- block D-1000..D-1099, next free D-1003.

Gotchas: HK-06 ci-B01-HK-06.log ran before its later smoke/asan edits (scripts only). Full asan run not done (narrowed to tests::buffer_test). HK-11: worklist-4.1.x.md differs on HEAD by 18 lines of Phase-6 line motion (D-1001); regeneration deferred. Dev image rusty-transmission/dev:latest now carries cargo-deny 0.21.0; CI step [h] needs it. docker-ci.sh host_hash covers Cargo.toml/Cargo.lock/crates only (vendor/ not in it).
