# COORD 10 handover (track C, cell C10: BUG-50b, 50c, 52, 37, 39, 45) — wave done

State: cell integrated on `port` (fast-forward e91c1d0 -> 83945db, 18 commits, under the port lock). BUG-08 was dropped from the cell (D-1600: peer_msgs.rs in flight on track B) and is still open. target/sched/inflight-C.txt cleared. No locks held. D- block D-1600..D-1699: used D-1600..D-1602, D-1610..D-1619, D-1620..D-1624, D-1630, D-1640..D-1645, D-1650..D-1652, D-1660..D-1664.

Done (unit docs: docs/audit/batches/C10/<unit>.md; GR logs ci-logs/gr-C10-<unit>-{before,after}*.log):
- BUG-50c: helper failures keyed by test id, OnceLock suite setup, fatal fixture checks, RAII cleanup (GR helper_attribution_tests::helper_failure_is_reported_by_its_own_test_only).
- BUG-37: file_capacity.rs mount_for / quota_capacity pure; module declared rewritten per PLAN §4 (D-1645, LEDGER last-1to1:5071772); unsafe 16 -> 4.
- BUG-52: checked pidfile, sigfd_ Option<OwnedFd>, early-exit teardown, "({})", checked /dev/null (GR sigfd_is_closed_once, set_system_error_closes_parenthesis).
- BUG-45: sealed RandBytes, constant-time ssha1, OpenSSL checks, longest-prefix client match (GR Client.bug45_longest_prefix_wins, Crypto.bug45_rand_int_zero_is_zero).
- BUG-50b PARTIAL: B6, B7, B8, B9 (overflow only), B11 (process-wide output_exit_code in utils CLIs), B12, B13, UB-remote-100. OPEN: SHIM-B10 (injective bformat!) and the B9 argument-kind check need macro/signature changes over ~30 files (D-1619, D-1600: defer to BUG-49 or UNS-03).
- BUG-39: discarded checks wrapped, read-only truncate, ResumeHelper built test-side, Arc atomics + ASSERTed waits in move_test. rename_test waits (88, 247) stay EXPECT (void context); rename_test ~709/737 loop checks fail if wrapped (D-1652, real finding for a later unit).
- Batch gate on rebased tip: G0 ci-logs/ci-C10-3.log CI PASSED 867/0/14, unsafe TOTAL 3789 (port before: 3828), devcheck 0, line-check 162 OK. GL ci-logs/difftest-lib-C10-2.log, GPe ci-logs/difftest-peer-C10-2.log: only the BUG-45 -WT-/Mbrst/QVOD ids differ (26 / 58, D-1602). GRPC ci-logs/rpc-diff-C10-2.log 2925/19 same set. GA ci-logs/asan-C10-2.log 0 reports. No docker-ci (B04/B09/B10 incomplete).

Next: BUG-08 (with B04c, after B03 leaves peer_msgs.rs); BUG-50b leftovers; difftest classifiers (tools/difftest, track A files) should label the BUG-45 client differences as known; PLAN unit status column not updated (docs/audit/PLAN*.md was track A's during this wave).

Gotchas:
- Haiku workers write DEV rows devcheck rejects (ids like `clients.bug45-prefix`, no `[deviation:]` anchors) and break `//|` line order; have workers run devcheck + line-check (as ci-inner.sh steps) before reporting. line-check stops at the first mismatch per file, so fixes uncover further sites.
- Lib-only `cargo test -p libtransmission --lib` shows 4 SpawnAsync failures (subprocess-test bin not built); full G0 is fine.
- Workers write logs into $MAIN/ci-logs and also commit copies on branches: at ff-merge the untracked copies block the merge (42 identical files removed one by one). Next time have workers write logs only inside their worktree.
- Gate locks: difftest-peer uses target/gpe2.lock (D-628); target/gpe.lock is stale, leave it. swarm PROJ lowercase (`swc`).
- BUG-50b touched crates/utils/src/create.rs (one line in main), which track A later listed as its file.
- Toolkit for this wave: target/sched/c10-toolkit.md (heavy slots heavyC1/heavyC2).
