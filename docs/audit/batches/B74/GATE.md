# B74 cell gate (COORD 76, D-8200, D-8201)

Gate A on 4733137c (pre-merge; B74 rebased on port c561de1e + docs). Gate B on e922ce1c (merge of port 781c5593 with A75's code; OWNER ruling D-19009; D-642: G0 + full ASan only).

## Gate A (4733137c)

| Check | Log | Result | Base / note |
|---|---|---|---|
| G0 | ci-logs/ci-B74-G0.log (rc 0) | 1496/0/12 summed | base ci-logs/ci-A73-B82.log 1495/0/12; +1 tests::test_fixtures::hk22_deadline_scale_parse; none missing |
| G0 unsafe | - | 1866 | = base |
| G0 load | - | 1-min 8.2 -> 17.4 | attempt 1 failed for a missing upstream/ copy: ci-logs/ci-B74-G0-attempt1-noupstream.log |
| Full ASan | ci-logs/asan-B74-full.log (rc 0) | 156 groups | base asan-A73-B82-full.log 155 |
| ASan changes | - | new group tests::test_fixtures (clean); libtransmission:non-lib LEAK(harness,rust-project) -> clean | HK-19: non-lib group drops the lib executable |
| ASan re-class | - | harness -> harness-test: tests::bug40_regress (1), tests::move_test (10), tests::rename_test (23), tests::resume_test (1) | HK-19 first-project-frame classifier; all other verdicts equal |
| ASan load | - | 7.1 -> 59.2 | own G0 in parallel |
| GS | ci-logs/swarm-B74-GS.log + swarm-B74-GS-speed.log (rc 0) | 52/52 scenarios, 231/231 rounds | base gs-A73B82 50/51, u8-queue FAIL; u8-queue and u8-queue-verify-race PASS; load 15.1 -> 7.4 |
| GPe | ci-logs/difftest-peer-B74-GPe.log (rc 0) | summary equal to ci-logs/difftest-peer-B72.log on all 8 modes | load 33.3 (own track's G0/ASan) -> 20.2 |
| Cached docker-ci | ci-logs/docker-ci-B74-cached.log (rc 0) | arm64 PASS, amd64 PASS | run because the cell changed files the daemon image copies and hashes: crates/libtransmission/src/tests/{bug15a_regress,peer_msgs_test,test_fixtures}.rs, tools/difftest/run_driver.py, tools/swarm/scen_u8.py; load 19.0 -> 10.7 |
| amd64 tests | ci-logs/amd64-tests-B74-final.log (rc 0) | 1494/0/12 | checkpoint 1486/0/12; load 9.4 -> 4.5 |
| HK-21 evidence | docs/audit/batches/B74/hk21-lowload.md | 10/10 + 3/3 | D-8007 |

## Gate B (e922ce1c)

| Check | Log | Result | Base / note |
|---|---|---|---|
| G0 | ci-logs/ci-B74-G0m.log (rc 0) | 1504/0/12 | base ci-A75.log 1503/0/12; +1 the same test; none missing |
| G0 unsafe | - | 1862 | = base |
| G0 load | - | 4.68 -> 4.50 | |
| Full ASan | ci-logs/asan-B74m-full.log (rc 0) | 158 groups | A75 157 + tests::test_fixtures; verdicts equal to gate A apart from A75's new groups tests::bug80b_regress, tests::rw18_regress; same four re-classed leaks |
| ASan load | - | 6.42 -> 13.33 | |

## Notes

- Commit 10af6ee7-lineage records commit on B74 carries conflict markers in DECISIONS.md, fixed in the next commit (cba07c7d lineage); tree at head is clean.
- Gate runners never copy upstream/.git into a worktree (D-8201, D-19009).
