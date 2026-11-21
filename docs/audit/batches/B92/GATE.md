# B92 gate (COORD 89, D-9590)

Landing head: B92L, code 26880c31 (based on `port` 2375a2d4; units merged from B92-P c60888d9, B92-U d4b82b04, B92-FF 7c85022a, B92-WI da97a068, B92-SM 62ef2593, B92-RN 3bd8d3d5, B92-FM 2f7a7f0e; records 26880c31). Base: G0 ci-logs/ci-B83L.log 1718/0/12, unsafe 1804 (production 1235, tests 569), full ASan ci-logs/asan-B83L-full.log rc 0, 184 groups.

| Gate item | Head | Result | Log | Load start/end |
|---|---|---|---|---|
| fmt, devcheck | 26880c31 | clean, 0 findings | ci-logs/fmt-B92.log, ci-logs/devcheck-B92.log | - |
| G0 | 26880c31 | rc 0, 1864/0/12 summed (base 1718 + 146: fast_float 21, wide 16, small 35, random 10, fmt 63, utils 1, by unit reports); test-names missing 0 (warn-only: 2 shim::strings::write_tests, same as base, D-8703) | ci-logs/ci-B92.log, ci-logs/test-names-B92.log | 6.74 / not recorded (slip) |
| Unsafe | 26880c31 | 1804 (production 1235, tests 569), equal to base; scripts/count-unsafe.sh skips crates/*/src/shim/**, so the 3 unsafe blocks of the fast_float C-locale strtod oracle (shim/fast_float_libtests.rs) are not counted (known gap, docs/audit/batches/C87/gate-findings.md B on branch C87g); utils unsafe unchanged | ci-logs/count-unsafe-B92.log | - |
| Full ASan | 26880c31 | rc 0, 184 groups, no verdict change vs base (shim group 277 passed/0/2 ignored) | ci-logs/asan-B92-full.log | 17.23 / 35.19 |
| GL | 26880c31 | byte-identical to gl-C84.log (lib-remote equal; modes num/dh/clients/mime/transports/fpm/observable also exercise the changed shims) | ci-logs/gl-B92.log, ci-logs/gl-C84.log | 4.16 / 14.75 |
| Stacked try on C87g (OWNER, withdrawn) | 294511e9 | ASan rc 0, 184 groups logged at 1bb3f170 on branch B92 (not landed); G0 rc 0 unsummed; discarded | - | - |

## Units
| Unit | Decision | Commits | Review |
|---|---|---|---|
| RS-15 utils | D-9501, D-9511 | d4b82b04 | U-review1..3 |
| PORT-02h fast_float, wide, small, random, fmt | D-9510 | c60888d9, 7c85022a, da97a068, 62ef2593, 3bd8d3d5, 2f7a7f0e | FF 2 rounds, WI 2, SM 2, RN 2, FM 2 |
| BUG-87 parts a-s | OWNER D-19040 and later rulings, D-9512 | in 2f7a7f0e / records | B87 1-4; evidence ci-logs/B92-BUG-87-fmt-cxx.log 456/456 |
| PORT-02 entry | paperwork | 26880c31 | - |
Reviews: target/sched/b92/ (not committed).

## Findings and slips
- Harness blocks sleep-based waits (workers reported SLOT BUSY; D-9500); host has no cmake (D-9500).
- Worker B92-U4 committed d4b82b04 with --no-verify (no hooks installed, no effect).
- A fast_float fixer overwrote another worker's scratchpad gen.py.
- Reviewer and fixer worktree runs started at loads up to ~30 (worker unit tests, not gates).
- G0 end load not recorded.
- BUG-87 migrated-test mapping error (sys_time cases on the tm entry), ruled by the OWNER.
