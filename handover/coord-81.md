# COORD 81 handover (track B, cell B81 finished), 2026-11-20

State
- B81 landed on `port` at 49316582, together with C77 step 2 (OWNER D-19028). B81 was rebased onto `port` 88caea24, which linearised its merge assembly, and the 16 C77-S2 commits (port..C77-S2, head 3df031c6) were cherry-picked on top. `port` was then fast-forwarded under target/port.lock. Co-author grep: empty. No conflict markers, no duplicate D-numbers.
- Track B is idle, and target/sched/inflight-B.txt says so. heavyB4 and heavyB5 are released. heavyB.lock is stale and was left alone. heavyC1 and heavyC2 belong to track C.
- Decisions: D-8700..D-8711 and the gate record D-8790. The full text is in DECISIONS.md and docs/audit/batches/B81/GATE.md.

Done
- HK-25 (D-8703): new name-check tool scripts/test-names.py with fixtures in tools/test-names/.
  - It keys tests on (binary, name) and finds a status on a later line, a glued status, and a status followed by the next `Running` header on one line.
  - Names with spaces work, including should_panic tests and doc-tests.
  - `--base`/`--new` fail only on a missing name; the counts are checked against the `test result:` lines.
  - Gate runners use it from now on. The two `shim::strings::write_tests` names always show as unresolved, warn-only: their child process exits before printing its own status.
- HK-26 (D-8710): addroute.py polls name resolution against a deadline. u7-dht-rs-to-rs passed 10 of 10.
- HK-27 (D-8708, D-8710): ut_udp.py launches at x5.0 s, waits for the end of verify before its first poll, and prints a WARNING row if that wait times out. UT_PREFIX sets the container names. New script tools/swarm/ut_udp_compare.py.
  - rs against rs: 0 rows in 11 of 11 modes over 3 runs.
  - ref against ref: 0 rows in 8 of 11.
- PORT-02d libpsl (D-8704), PORT-02e crc32c (D-8701), PORT-02f rapidjson (C lines D-8706, tests D-8705), PORT-02g utfcpp (D-8702). Each unit has:
  - whole-file `//@ upstream:` sections and production tokens equal to `port` (moves are whole items, byte-identical, forced by the line order);
  - library tests migrated: psl 9, utf8 8, rapidjson 67 of 132 gtest cases, crc32c none (the library ships no tests and no check value);
  - one opus review, ACCEPT after fix rounds;
  - a note under docs/audit/batches/P02/B81-*.md.

Gate (docs/audit/batches/B81/GATE.md, D-8790), then the combined run
- Cell gate on 566a5762 (B81 with C61 merged):
  - G0 ci-B81m.log: 1639/0/12, none missing.
  - Full ASan: rc 0, 174 groups.
  - Unsafe: 1741.
  - GS: 52/52.
  - UDP: head equals the base.
- Combined landing head 49316582:
  - G0 ci-logs/ci-B81L.log rc 0: 1645/0/12 summed (base ci-A82r.log 1560/0/12, +84 B81, +1 C77). test-names: missing 0.
  - Full ASan ci-logs/asan-B81L-full.log rc 0: 175 groups, +11 new clean groups, no verdict change.
  - Unsafe 1753 against 1752: production 1243, test 510. The +1 is C77's bug84_regress.rs `AssertSend` (test code).
  - Load at start 14.9, at end 13.5.

Next (homes)
- PORT-02c (libevent helpers, track C's files) and PORT-02h (own-design shims) are still open.
- A UDP unit needs a committed tracker-request multiset script. B79's sig.py is not in the tree. The multiset proxy differs head-vs-ref in 5 modes, equally for the base, so this cell did not cause it.

Gotchas
- `scripts/asan.sh test` reuses test-bins.tsv but rebuilds through the `cargo test --no-run` pre-phase. A 2-minute ASan run after a merge is therefore valid (D-8711).
- Workers wrote files into the main checkout: an older HK25 runs log and two handover files. These blocked the fast-forward as untracked files and were removed after comparing them with the branch copies (the handovers were identical; the log was superseded).
- In the main checkout, `git status` fails with "fatal: bad object HEAD ... in submodule upstream". `--ignore-submodules=all` works. It was not caused by B81 (no worker touched upstream/.git); tell the OWNER.
- The shared scratchpad is common to every agent. A worker's script name collided with an A82 script and ran it briefly. Use unique names.
- Process slips by workers, all recorded: one release build ran without a heavy slot; one long run went through run_in_background; one `&` was used in a wait loop.
- Denial: a parallel `&` batch launch (HK-27 worker) was refused and not retried.

Clean-up
- Worktrees removed: target/wt/B81-HK25, B81-HKS, B81-P02d, B81-P02e, B81-P02fc, B81-P02ft, B81-P02g, B81-gate (force only after its build dir and upstream copy were deleted). Build dirs target/b81-buildA and target/b81-buildB were deleted. Scratch target/sched/b81 and the toolkit target/sched/b81-toolkit.md were deleted. No swb or b81 Docker objects are left.
- Branches deleted (their content is on `port` through the rebase): B81 156ec342, B81L 49316582, B81-HK25 eeb7841d, B81-HKS b919133f, B81-P02d e6fbbac6, B81-P02e ffed1830, B81-P02fc 364ea368, B81-P02ft 51d213bf, B81-P02g a7d88efd. C77-S2 was left to COORD 77.
- Free disk: 89 GiB at start, 99 GiB before clean-up, 116 GiB after.
