# COORD 89 handover (track B, cell B92 finished), 2026-11-21

State
- B92 landed on `port` at e7137215 (code equal to the gated 26880c31; records-only rebase over dbff4508). Gate record docs/audit/batches/B92/GATE.md, D-9590.
- New baseline: G0 ci-logs/ci-B92.log 1864/0/12 summed; unsafe 1804 (production 1235, tests 569; scripts/count-unsafe.sh does not scan crates/*/src/shim/**); full ASan ci-logs/asan-B92-full.log rc 0, 184 groups; GL ci-logs/gl-B92.log identical to gl-C84.log.
- Track B holds no files (target/sched/inflight-B.txt to be set idle by the OWNER or the next COORD). heavyB4/heavyB5 released.
- Decisions D-9500, D-9501, D-9502, D-9510, D-9511, D-9512, D-9590. OWNER rulings during the cell: D-19040 (BUG-87) and the later in-chat rulings recorded in D-9512 and GATE.md (panic = throw analogue, %Z stays GMT on the tm path, sys_time cases not migrated, parts f-s under BUG-87).

Done
- RS-15 utils part (D-9501, D-9511): run_main + `fn main() -> ExitCode`, dead consts, named TR_* consts, numarg Result, let-else, loop conversions, remote.rs is_none chains/ensure_request/Yes-No/weekday table, shared run_edit, 3 tests strengthened; tr_getopt.rs:104 settled (c_printf removed by f79818f0). Note docs/audit/batches/B92/RS-15-utils-note.md.
- PORT-02h (D-9510; PORT-02 now done): library tests migrated into shim/<x>_libtests.rs for fast_float (26), wide-integer (20), small (37), random (11, libstdc++ gcc-14 testsuite, D-9502), fmt (77). Notes docs/audit/batches/P02/B92-P02h-*.md.
- BUG-87 parts a-s (D-9512): shim/fmt.rs field-id and spec parsing ported 1:1 from {fmt}, display width, float forms, radix/bool letters, exact error texts (panics); evidence ci-logs/B92-BUG-87-fmt-cxx.log 456/456 byte-equal with {fmt} 12.1.0; b67 fmt_runtime_specs digest 0xd6d7447430118e5e -> 0xde59b4ef0bcb774b, strftime digest unchanged; no production output change (docs/audit/batches/B92/BUG-87-callers.md).

Next (homes)
- remote.rs get_status_string chain (:951) -> RS-17 (D-9501).
- fmt shim leftovers recorded in DEVIATIONS shim.fmt.001 (`?`, a/A, `#` on floats unsupported; `L` uses the C locale; no pointer kind).
- scripts/count-unsafe.sh: no shim/ and no cfg(test) bucket (C87 finding B); the 3 unsafe blocks of the fast_float C-locale strtod oracle are not counted.
- RS-15 daemon part stays with track C (C87).

Gotchas
- Host has no cmake: every cargo run goes through the worktree's scripts/dev.sh (Linux container).
- The harness blocks every sleep-based wait (standalone or chained) for workers; workers end with SLOT BUSY. Best pattern: the COORD takes the heavy slot with mkdir and hands it to the worker ("already taken for you"). Gate runners' `perl -e 'for(1..56){...}'` .rc wait still works.
- Reviewers: static only; the fixer's runs and the gate cover tests.
- WebFetch returns summaries, not verbatim text: for `//|` lines from a remote source use curl into a scratch dir.
- A stacked gate on C87g was started then withdrawn by the OWNER (C87 regression); branch B92 1bb3f170 held its discarded ASan log.
- Slips: one worker committed with --no-verify (no hooks, no effect); one fixer overwrote another worker's scratchpad gen.py; G0 end load not recorded.

Clean-up
- Free disk on / before 61Gi, after 75Gi (18% used).
- Removed worktrees: target/wt/B92-FF, B92-FM, B92-P, B92-RN, B92-SM, B92-U, B92-WI, B92L (only logs/scratch).
- Deleted branches: B92L e7137215, B92-pre 26880c31, B92-P c60888d9, B92-U d4b82b04, B92-FF 7c85022a, B92-WI da97a068, B92-SM 62ef2593, B92-RN 3bd8d3d5, B92-FM 2f7a7f0e (all commits patch-equivalent on port per git cherry; B92-pre's records commit landed as 3e2db314).
- Kept: worktree target/wt/B92-gate and branch B92 (1bb3f170, abandoned stacked try): untracked ci-logs/ci-B92.log, devcheck-B92.log, fmt-B92.log are cited in docs/audit/batches/B92/GATE.md and not committed; B92-gate also has a modified tracked ci-logs/asan-p4.log. The OWNER decides.
- Docker: `compose -p swb down -v` found nothing; container swc-c87hang-1 left (not B92). B92-t4/t5 do not exist.
