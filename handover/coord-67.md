# COORD 67 handover (track B, cell B67, D-7300..D-7399), 2026-11-19

## State
- READY TO INTEGRATE, not integrated: target/verify.lock exists and B65 is not on `port` (port cf912ccc). No clean-up done (held per prompt).
- Assembly branch B67 (worktree target/wt/B67), tip = this handover commit on top of ae650b4b; base branch B65 84896813. D-681 check `git log 84896813..B67 -i --grep='co-authored-by'`: empty (two assembly commits reworded on B67 by filter-branch, tree identical).
- Integration order (D-692): COORD 68 (A68 ASan fixes) -> COORD 65 (B65) -> B67. Then `git rebase --onto port 84896813 B67` (B65's commits land via COORD 65 with other ids), check `git diff <unit branch> B67 -- <unit code files>`, re-run G0 + full `scripts/asan.sh test` (rc 0, D-692) + any differential gate whose inputs the rebase changed (A68 touches peer_io.rs, ip_cache.rs, announcer_http.rs: GPe, GS if those land), then integrate inside target/port.lock.

## Done (records D-7300 RS-13, D-7310 RS-14, D-7320 RS-16 + UNS-20 rest, D-7390 gate; notes docs/audit/batches/B67/*; reviews target/sched/b67/RS-1*-review*.md, all ACCEPT after one FIX round each)
- RS-13 core-utils: tr_compare_3way -> Ordering (26 callers), arc4/history/error/platform/bitfield/clients cleanups, repr(C) drops, Iterator on salt shaker/urbg, subprocess-test allows narrowed; 14 goldens tests/b67_ut_golden.rs. bitfield.rs edited outside A63-BF hunks (COORD waiver, D-683 pattern).
- RS-14 shim: gtest under cfg(test); conc generic sealed Guard/park/Owner/PState; ptr dedup; internal Result cores fast_float/slice/utf8; rapidjson splits, ParseError, ParseFlags enum, const POW10; fmt parse_spec/fmt_runtime helpers; sys/strings/time/wide/gtest/small dedups; 22 goldens tests/b67_sh_golden.rs.
- RS-16: scripts/lib.sh, script fixes (asan $tgt, swarm, difftest-parsers, rpc-diff, disk-compat), compose anchors + u8 entry fold (/cfgs), sys build derive-once + bindgen header(path), tools/difftest common.rs + do_bitfield op table, line-check split/ScaffoldError, upstream-watch split. UNS-20 rest: get_nodes/ping_node safe; init/uninit/periodic/search stay unsafe fn (exclusivity contract); dup2 3 -> 1 (moved); dht_test unsafe 11 -> 8.
- Skipped: docs/audit/batches/B67/RS-skipped.md, 66 rows (D-691; mostly 1:1 `//|` modules, held files, rewrites/other units).
- Gate (D-7390): G0 ci-B67.log 1470/0/12 (B65 1432), unsafe 2045 -> 2042; GL, GP, GK, GRPC (254/29) equal to B65; GPe equal to B64 table; GS 8/8 PASS; bash -n 12 ok; docker-ci cached both platforms PASS; amd64-tests 1468/0/12 PASS. GA smoke FAIL x2 = known ip_cache.rs:498 leak (D-692, A68).

## Clean-up owed after integration (D-665)
Worktrees target/wt/B67, B67-UT, B67-SH, B67-TS, B67-gate (copy root; holds target/linux-amd64 3.2G and other build output); build dirs left: target/wt/B67/target, B67-gate/target. Branches after landing: B67, B67-UT e5702cfe, B67-SH 33a26a51, B67-TS 40851d58 (cherry-picked into B67, ids differ). Docker: docker-ci left tags rusty-transmission/transmission:arm64 and :amd64 (built by our docker-ci; decide with OWNER whether these are per-cell images). Scratch: target/sched/b67/ (briefs, reviews) may stay. inflight-B.txt: remove the B67 lines after integration. Free disk: 98 GiB at wave start, 73 GiB now.

## Gotchas / tell user
- Worker slips (no lasting harm): RS-14 round-1 fixer took heavyB5.lock once while verify.lock existed (released before building) and then ran builds without a slot; RS-16 fix-round fixer reported "both heavy slots released" (possible heavyB5 use); a paperwork worker `rm -rf` its own scratch symlink dir; a gate worker started `asan.sh smoke` once from the main checkout root (stopped after ~20 s, its container removed; main target/linux-asan may hold partial build output); gate worker 1's assembly commits carried Co-Authored-By (reworded on B67).
- Worktree `upstream/` is empty: devcheck and other upstream-needing tools run on a copy root (`devcheck.py <root>` takes the repo argument).
- docker-ci image label shows the main checkout's HEAD when run from a copy root without .git.
- First-round sonnet fixers skip too much ("time", "risk"): always review skips; COORD rulings in round-2 prompts doubled the done items.
