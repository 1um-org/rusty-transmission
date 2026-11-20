# COORD 76 handover (track B, cell B74 finished), 2026-11-20

State
- B74 is on `port` at 984efcf4 (fast-forward; merge e922ce1c of port 781c5593 into B74 per D-19009; records 984efcf4). Units: HK-19, HK-21 (+21b), HK-22, HK-23, HK-24. HK-22b written in docs/audit/PLAN-units-hk.md (open, not worked). Decisions D-8007, D-8200, D-8201.
- Track B idle; target/sched/inflight-B.txt says so. Heavy locks heavyB4/heavyB5 released; heavyB.lock (stale) left alone.

Gate evidence (docs/audit/batches/B74/GATE.md)
- Gate A on 4733137c: G0 ci-B74-G0.log 1496/0/12 (base ci-A73-B82 1495/0/12, +1 hk22_deadline_scale_parse, none missing), unsafe 1866; full ASan asan-B74-full.log rc 0, 156 groups; GS swarm-B74-GS(.log, -speed.log) 52/52; GPe difftest-peer-B74-GPe.log = B72; cached docker-ci-B74-cached.log PASS arm64+amd64 (cell changed crates/ test files and tools/ files the image copies/hashes); amd64-tests-B74-final.log 1494/0/12.
- Gate B on e922ce1c (after A75 code): G0 ci-B74-G0m.log 1504/0/12 (base ci-A75 1503/0/12), unsafe 1862 (= base); full ASan asan-B74m-full.log rc 0, 158 groups.
- ASan changes vs base: new group tests::test_fixtures (clean); libtransmission:non-lib LEAK(harness,rust-project) -> clean; re-classed harness -> harness-test: bug40_regress (1), move_test (10), rename_test (23), resume_test (1).
- HK-21: low-load table docs/audit/batches/B74/hk21-lowload.md 10/10 + 3/3, diagnosis HK-21-diagnosis.md (no product bug).

Permission denial (for the user, D-19009), word for word:
  cd /Users/amartins/Desktop/1um/rusty-transmission/target/wt/B74-A && git commit --no-verify -C 10af6ee7 2>&1; echo "rc=$?"
  Cause: a gate runner copied upstream/.git (gitfile `gitdir: ../.git/modules/upstream`) into the worktree, so git failed there; the rebase was aborted, the file removed, port merged instead. Not retried.

Gotchas / findings
- B74 history holds one records commit with conflict markers in DECISIONS.md (rebase by B74-R's paperwork, `sed -i` on macOS), fixed in the next commit; tree is clean.
- GPe of gate A started at 1-min load 33.3 (own track's G0/ASan in parallel); A ASan at 7.1 ended at 59.2 for the same reason.
- One `test result:` line in ci logs is interleaved with cargo output; sum with `grep -oE '[0-9]+ passed; [0-9]+ failed; [0-9]+ ignored'`.
- `git status` in the main checkout reports "bad object HEAD" for submodule upstream (pre-existing; `--ignore-submodules=all` works).
- Lows from COORD 74 still open: HK-24 recv without timeout; HK-23 retry overwrite (:133), Rust mid-record crash rc 0; HK-21b first snapshot not in max_dl; HK-19 --inlining=false, no source manifest.

Clean-up done
- Worktrees removed: target/wt/B74-A, B74-A19r, B74-B, B74-C, B74-D (B74-dci removed earlier by COORD 74). Scratch target/sched/b74 removed after notes went to docs/audit/batches/B74/. No swb Docker objects left.
- Branches deleted: B74 984efcf4, B74-A ed99db22, B74-B 5dfbe2b1, B74-C 5b35fab3, B74-D 0069db64, B74-A19r b3bf8118.
- Free disk: 104 GiB at start, 83 GiB before clean-up, 96 GiB after.
