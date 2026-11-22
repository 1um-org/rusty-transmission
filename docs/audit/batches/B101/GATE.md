# B101 gate (COORD 101, track B; RS-05 + RW-19c S0-S3 + BUG-96)

Gated head: **ea48bceb** on branch B101 (base port fc1681f2). Runner 101-GA in target/wt/B101-gate (branch B101g). Load lines: ci-logs/B101g-load.txt.

| Gate | Result | Log | Base | Load start/end |
|---|---|---|---|---|
| fmt (ci.sh step [a]) | FAIL: 22 diff hunks, all in crates/libtransmission/src/tests/rw19c_regress.rs (no other file) | ci-logs/ci-B101g.log | A98g (fmt clean) | 6.11 / 6.11 |
| G0 `scripts/ci.sh` | rc 1 at step [a]; "CI PASSED" not present (0 matches). Steps b-h did not run (ci-inner.sh stops at the first failing step). No G0 counts, no test-names | ci-logs/ci-B101g.log, ci-B101g.rc | A98g-r2 2252/0/12 | 6.11 / 6.11 |
| count-unsafe | 1970 = production 1145 + tests 825 (path split: `/tests/` = tests); matches expectation; vs A98g 1160/788 (1948): production -15, tests +37. Script rc 0 (no missing SAFETY); SAFETY=2029 | ci-logs/count-unsafe-B101g.log | A98g | - |
| devcheck (host python, same script as step [g]) | rc 1, 9 findings, all `c-anchor`; step [g] itself did not run in the container, so not confirmed there | ci-logs/devcheck-B101g.log | - | - |
| Full ASan | NOT RUN (stopped on the fmt failure; head will change with the fmt fix) | - | asan-A98g-full.log | - |

## Findings
- F1: rustfmt fails on rw19c_regress.rs (22 hunks, e.g. line 41, 590). Fix is `cargo fmt` on that one file (formatting only); then re-gate on the new head. G0 and ASan were not run on ea48bceb.
- F2: devcheck on the host reports 9 c-anchor findings (see log); needs a look by the COORD, may be a host-vs-container difference or real.
- Runner slip: one shell `for` loop typed to compute the unsafe split (read-only awk over two logs, no effect on the tree).

## Gate 3 (runner 101-GA2, worktree B101-gate3, branch B101g3, head 48f4172e)

| Gate | Result | Log |
|---|---|---|
| fmt `cargo fmt --all -- --check` | rc 0 | ci-logs/fmt-B101g3.log |
| devcheck (host python) | rc 0, findings 0 (active 1613, withdrawn 299) | ci-logs/devcheck-B101g3.log |
| count-unsafe | TOTAL unsafe=1970 (matches the 1145 + 825 expectation) but script rc 1: MISSING SAFETY directly above `unsafe` at rw19c_regress.rs:125 and :212 (rustfmt moved the `unsafe` onto a later line than its `// SAFETY:`) | ci-logs/count-unsafe-B101g3.log |
| G0 / ASan | NOT RUN: pre-check 3 failed, stop per brief | - |

OWNER conditions, `git diff ea48bceb 48f4172e -- crates scripts tools vendor Cargo.toml Cargo.lock` (5 files: session.rs, stats.rs, transmission.rs, web.rs, rw19c_regress.rs; nothing in scripts/tools/vendor/Cargo):
- (a) rw19c_regress.rs: `rustfmt --edition 2021` on a scratch copy of ea48bceb's file (repo has no rustfmt.toml) gives `cmp` identical to 48f4172e's file (scratch deleted). PASS.
- (b) session.rs, stats.rs, transmission.rs, web.rs: every changed line other than (c) differs only inside a `//` comment, `[DEV id]` -> `[deviation: id]` (10 lines; web.rs:fetch line carries the tag in a trailing comment after code, code part unchanged). PASS.
- (c) session.rs ~6614: `let p = path();` added; call uses `&p`; p lives to the end of the `if` block, after the last use (tr_torrentNew follows), so its drop is no earlier than the old temporary's. PASS.

## Findings (gate 3)
- F1: G0 on ea48bceb failed fmt; pre-checks did not run on the integrated head before the heavy runs (OWNER finding).
- F2: count-unsafe.sh rc 1 on 48f4172e: the rustfmt reflow of rw19c_regress.rs separates `// SAFETY:` from `unsafe` at lines 125 (multi-line call, unsafe on the argument line) and 212 (unsafe on the `(true, unsafe {...})` line, SAFETY above the `found.push(` line). Total count unchanged. Needs a code fix (SAFETY comment placed directly above the line holding `unsafe`) on B101, then re-gate. The first gate's "rc 0" was on the unformatted file.

## Gate 3 re-run (runner 101-GA3, head 8af55900 = 48f4172e + cherry-picks 2974e9e1 9cfddafc)

`git diff 9cfddafc HEAD -- crates scripts tools vendor Cargo.toml Cargo.lock` is empty (code equals B101 9cfddafc). upstream/ present (rsync).

Added OWNER condition (b) extension: `git diff 48f4172e 9cfddafc -- crates` is only the two moved `// SAFETY:` comment lines in rw19c_regress.rs (lines ~123 and ~208; 2 insertions, 2 deletions, comment-only). PASS.

| Gate | Result | Log | Load start/end (1 min) |
|---|---|---|---|
| fmt `cargo fmt --all -- --check` (dev.sh) | rc 0 | ci-logs/B101g3-fmt.log | 17.65 |
| devcheck | rc 0, 0 findings | ci-logs/devcheck-B101g3b.log | - |
| count-unsafe | rc 0, TOTAL unsafe=1970 = production 1145 + tests 825 (path split `/tests/`), SAFETY=2029 | ci-logs/count-unsafe-B101g3b.log | - |
| G0 `scripts/ci.sh` | rc 0 (ci-B101g3.rc), "CI PASSED" 1 match; summed `test result:` 2266 passed / 0 failed / 12 ignored (A98g-r2: 2252/0/12; +12 rw19c +2 BUG-96 = 2266) | ci-logs/ci-B101g3.log, .rc | 19.65 / 17.28 |
| test-names vs ci-A98g-r2 | missing 0; base 2264 new 2278 (14 new, all ok: 12 tests::rw19c_regress, 2 tests::dht_test::DhtTest_BUG96_*); NOT-OK 2 unresolved shim::strings::write_tests (known b11_child class) | ci-logs/test-names-B101g3.log, test-names-B101g3-new.log | - |
| Full ASan `scripts/asan.sh test` | rc 123 (see F1); 212 groups (A98g 211: +1 tests::rw19c_regress); all groups identical to asan-A98g-full.log except rw31d_access (F1) and the new group | ci-logs/asan-B101g3-full.log, .rc | 17.63 / 19.06 |
| ASan new-test leaks | tests::rw19c_regress (12 passed) and tests::dht_test (19 passed, BUG-96 included): only the accepted shim::gtest::begin harness class (gtest.rs:640-642), no other site | ci-logs/asan-B101g3-rw19c.leaks, asan-B101g3-dht.leaks | - |
| ASan re-run tests::rw31d_access | rc 0 clean, 51 passed | ci-logs/asan-B101g3-rw31d-rerun.log, .rc | see B101g3-load.txt |

## Findings (gate 3 re-run)
- F1 (FINDING, passes on re-run): in the full ASan run tests::rw31d_access failed 1 of 51: a48_ip_whitelist_matches_ipv4_mapped_peer, rw31d_common.rs:172 "expected one response, got 0" (ci-logs/asan-fail-tests__rw31d_access-20261122T075054Z.txt). The same group alone re-ran clean 51/51 (rc 0). A98g had it clean. Load was 17-19 during the full run (parallel ASan processes); looks like a timing flake of a network-response test, not in code touched by B101 (code diff vs A98 is RS-05/RW-19c/BUG-96), but not proven. G0 passed the same test.

## Gate 2 (runner 101-GB, GB on ea48bceb; rows in GATE2.md)

| Gate | Result | Log |
|---|---|---|
| GRPC, GS, hang loops, GDC smoke on ea48bceb | GRPC 2701/243 (= A98g), GS 52/52, hang 90/90, GDC arm64 PASS; kept for the final head under D-10706 and docs/audit/batches/B101/GB-diff-conditions.md (f1dac3bf) | docs/audit/batches/B101/GATE2.md, ci-logs/*B101g-* |

## Finding (closed)

Full ASan rc 123 on 9cfddafc = tests::rw31d_access a48_ip_whitelist_matches_ipv4_mapped_peer, rw31d_common.rs:172 "expected one response, got 0". Not B101, not a product defect. Class (a): test-helper defect. Home HK-35 (cell B103).

Cause, shown by B103 (branch B103-rep 57176633, ci-logs/repeat-B103/h1/ on that branch):
- e1: the container has only lo ::1; `getaddrinfo("::", AI_PASSIVE|AI_ADDRCONFIG)` = EAI_ADDRFAMILY (-9), so the RPC server never listens.
- e2: a48 alone skips silently (warn -9 plus a "skipped" line), 5/5.
- e3: port-steal stress 90/100 failures with the identical text and the -9 warn; accepted-and-closed count equals failures (46 + 44); control 0/100.
- Cause of the port steal: `free_port()` (rw31d_common.rs:20-33) releases the port before the server binds it.

Repeat counts at time of writing: 9cfddafc parallel 300/0 fail, serial 50/0.

GB slip (HK-36): GDC try1 with IMAGE_REPO only retagged rusty-transmission/transmission:arm64 and :latest, c8f2e1cecb77 -> d560810d7af5 (see GATE2.md F1).
