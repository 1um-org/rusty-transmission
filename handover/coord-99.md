# COORD 99 handover (track B: cell B99 = HK-34, DC-01 preliminary, RW-01), 2026-11-22

State
- B99 landed on `port` a8ba3a3c, fast-forwarded from 94df0eef (C97 on port) by the cell's landing worker under target/port.lock; code equal to the gated code def0ce2f. Records after the landing: the gate record merge, plan statuses and this handover (one commit on top).
- No heavy slot held (heavyB4 and heavyB5 released). No swb Docker objects. Worktrees and branches removed except target/wt/B99-gate and branch B99, which carry this handover; removed right after it lands (see "Clean-up").
- D-numbers used: D-10500 (HK-34), D-10510 (DC-01 preliminary), D-10520 (RW-01 design, later edit kept), D-10530 (cell branch).

Done (gate docs/audit/batches/B99/GATE.md: PASSED)
- HK-34: scripts/test-names.py binds the k-th `Running` header to the k-th `test result:` block, so stderr headers that interleave in a docker log no longer relabel tests. Regression test scripts/tests/test-names-selftest.sh reads ci-logs/ci-C87s.log and ci-logs/ci-A95g.log in place: rc 1 on the old script, rc 0 on the new one. Missing names: C87s 2 -> 0, A95g 1 -> 0. The 7 tools/test-names fixtures give byte-identical output. Plan entry in PLAN-units-hk.md.
- DC-01 PRELIMINARY: tooling tools/dc01/dc01.py and mklog.py (rerun recipe in the dc01.py header). Log docs/audit/dead-code-removal-log.md, marked PRELIMINARY. Raw rustc output in docs/audit/batches/B99/DC-01-rustc.txt.
  - Counts: 537 compiler dead_code items (libtransmission 533, utils 1, tool crates 3); 485 of them confirmed by deletion plus a clean `cargo check`. 194 reviewer names are current, of which 122 are confirmed and 72 not (reasons listed).
  - **Still open in DC-01:** re-derive the list at the DC step after the RS units (today's list is a lower bound, because restoring items by name is conservative); a hand deletion check of the 18 struct/enum/variant/field rows; trait-impl methods, which rustc does not report (only dead-trait cases are covered); 3 tool-crate items (DC-04); the commit and tests-removed columns (DC-02/03).
- RW-01: tr_strbuf rewrite.
  - Design: the NUL is stored inside the Vec; `c_str() -> &CStr` uses `CStr::from_bytes_until_nul`, so no unsafe is needed. One append/from_parts/assign family. Test-only methods are kept with their old signatures (their removal is DC's job). From, Extend, fmt::Write and append_all! were not added (no user).
  - Size: 59 files, of which 7 are track A wave-3 files with 33 one-line call-site edits.
  - Reviews (opus): design review ACCEPT WITH CHANGES; MF-1 (missed hash-string `operator_string_view` call sites) and MF-2 (keep the test-only methods) were applied. Code review ACCEPT WITH CHANGES, 0 MUST-FIX; SF-1 and SF-2 applied (the movedFrom test reads the stored NUL and was shown failing under a mutation in the container).
  - Tests: 10 goldens plus 1 new-code test; 21 of 21 named mutations killed. strbuf_test went from 15 to 26.
  - Deviation rows: DEV tr_strbuf.023 (an overwritten terminator makes c_str() return "") and .024 (compile-only API). Records in docs/audit/batches/B99/RW-01-*.md.
  - **Rebase list for track A** (the 33 W3 lines; line numbers at d88ae31f, valid on port since C97-LC touched no W3 file): docs/audit/batches/B99/RW-01-rebase-list.md.
- Gate summary:
  - G0 re-run on def0ce2f: rc 0, CI PASSED, 2230/0/12 (C97g 2219/0/12, +11 goldens); test-names missing 0.
  - Unsafe: 1908 = production 1150 + tests 758 (base 1150 + 761).
  - Full ASan: rc 0, 210/210 groups identical.
  - GL equal to gl-B92; GRPC 2701/243 equal to C97g2; GS 52/52 equal to C97g2; hang loops 90/90.

Findings
- G0 on C97's gated code failed line-check (rpc_http.rs //| sections). C97's record said rc 0, but its .rc file was 1. Fixed by track C in C97-LC d7419826 (comment-only); B99 was rebased onto it and G0 was re-run.
- GL started at load 23.4 (not ours) and ended at 25.4. There was no failure, but it did not wait for the load to drop below 20.
- The G0 re-run started at load 20.24 (just over the limit); recorded, not re-run.
- The main checkout's `git status` prints "fatal: bad object HEAD / git status --porcelain=2 failed in submodule upstream" (as in coord-96). `--ignore-submodules=all` is clean.

Next
- Track B's next cell: A94 (RS-05) with BUG-95 as its first step, after RW-31f lands.
- Track A rebases wave 3 onto B99 and resolves the 33 call-site lines from the rebase list.

Refused (for the user's list)
- Early landing of B99-L: `cd /Users/amartins/Desktop/1um/rusty-transmission; git rev-parse port; git branch --show-current; git merge --ff-only B99-L 2>&1 | tail -3; git rev-parse port` was denied by the auto mode classifier ("Destructive or Unwanted Actions"). Not retried. The task text had wrongly forbidden the standing ff step and then performed it. The regular landing used `git -C <repo> merge --ff-only B99` on its own and was not refused.

Slips (none affected results)
- 99-G1: one compound `rm -rf` of a scratch dir piped to head; scratch files written to /tmp.
- 99-G3: typed one `until` loop (it only read the .rc file) and stopped it at once.
- 99-G2: typed a no-op `for x in 1; do :; done`.
- 99-5: a BSD `sed -i` left DECISIONS.md-e, which it deleted by explicit path.
- 99-6: reports creating an empty /tmp/x. The /tmp/x found there is dated Nov 19 and holds announcer.rs, so it is not ours; it was left alone.
- COORD: the B99-L landing task text above. I also typed one read-only `for` loop over worktree statuses before the clean-up. Heavy slot B5 was first taken in the same command as an inflight append.

Clean-up
- Worktrees removed: B99-HK34, B99-DC01, B99-L, B99-RW01, B99-gate2 (the last with --force, after `git status` showed only scratch/).
- Branches deleted (their content is on port via cherry-pick or squash): B99-HK34 7e9f5cbe, B99-DC01 8e419587, B99-L 70a1bd28, B99-RW01 2f0c6e39, B99g2 0eb1cae5.
- After this handover lands: worktree target/wt/B99-gate and branch B99 (= port head) are removed.
- No build dirs; no swb containers, volumes, networks or images.
- Disk: 99 GiB free at cell start, 74 GiB before the clean-up, 77 GiB after.
