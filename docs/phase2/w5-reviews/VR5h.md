# VR5h: verification of RF5h-1 (511f031) and RF5h-2 (30bbb83) against D-127, with evidence

Role verifier (R). Base for the diff: 309bb4c (the commit before RF5h-1). Read `git diff 309bb4c 30bbb83` for file_test.rs, web_test.rs, DEVIATIONS.md, and each commit separately. Evidence under the D-064 lock (scratchpad/cargo.lock), foreground, released after each group; test commands under `timeout 1500` in the container. Files edited: this report and ci-logs/*-p2w5-5h-final.log only. No sub-agent.

## Verdicts

| Item | Verdict | Wrong-behaviour | Rule-violation | Cosmetic |
|---|---|---|---|---|
| D-127(a) file_test.rs: 10 fmt-replacement sites tagged and ledgered | SIGN-OFF | 0 | 0 | 0 |
| D-127(a) web_test.rs:92 (web_test.003): own-line tag and row | SIGN-OFF | 0 | 0 | 0 |
| D-127(b) 2 `shim::c_str` fixes | SIGN-OFF | 0 | 0 | 0 |
| D-127(c) 3 `|_this|` fixes | SIGN-OFF | 0 | 0 | 0 |
| `//|` and `//@` stream unchanged | SIGN-OFF | 0 | 0 | 0 |
| No assertion changed | SIGN-OFF | 0 | 0 | 0 |
| DEVIATIONS.md: appended rows only, web_test.002 locator only | SIGN-OFF | 0 | 0 | 0 |

Verdict for sub-wave 5h: **SIGN-OFF**. Open items below concern the ledger and the repo outside 5h; none is a 5h defect.

## Item 1: per-item checks

**(a) fmt-replacement sites, file_test.rs.** The inventory (`grep` for `beprint!|bprint!|bformat!|bwrite!|fmt::`, non-comment lines) finds exactly 10 translated sites, each with an own-line tag directly above the gap tag:

| Tag line | beprint! line | DEV row | Upstream file-test.cc |
|---|---|---|---|
| 557 | 558 | file_test.001 | 304 |
| 701 | 702 | file_test.002 | 390 |
| 1010 | 1011 | file_test.003 | 583 |
| 1078 | 1079 | file_test.004 | 623 |
| 1097 | 1098 | file_test.005 | 633 (combined symlink/hardlink) |
| 1161 | 1162 | file_test.006 | 670 |
| 1536 | 1537 | file_test.007 | 937 |
| 1573 | 1574 | file_test.008 | 958 (hardlink) |
| 2028 | 2029 | file_test.009 | 1217 |
| 2073 | 2074 | file_test.010 | 1244 |

All 10 upstream lines are `fmt::print(stderr, ...)` in upstream/tests/libtransmission/file-test.cc, which has no other `fmt::print` or `printf` site. The DEV rows (DEVIATIONS.md:1179-1188) are `replaced-library` and cite these lines. Each locator equals its tag line. No other `bformat!`/`bwrite!`/`bprint!` site exists in the file. The `shim::B` at 2029 and 2074 is the pre-existing argument wrap.

**(a) web_test.rs (web_test.003).** Tag at web_test.rs:92 on its own line, `beprint!(` at :93 (RF5h-1's trailing tag is gone). The upstream line is web-test.cc:54 (`std::cerr <<`), which matches DEVIATIONS.md:1189 (`web_test.003 | ... | 92 | replaced-library | tests/libtransmission/web-test.cc:54`). web_test.001 (:64) is unchanged. Note: the rulebook maps `std::cerr <<` to `beprint!` as a table rule (docs/rulebook/operators-macros-enums.md:38). The `replaced-library` category follows D-127(a) and matches the log.003 and tr_getopt.001-.004 precedent. It is accepted as the ledger form.

**web_test.002 locator (DEVIATIONS.md:462).** `136, 163, 188` became `137, 164, 189`. Those are the tag lines at web_test.rs:137, :164, :189, each `// [deviation: web_test.002]`. No other field of the row changed.

**(b) `shim::c_str` fixes.** file_test.rs:1137 and :1153: `EXPECT_TRUE!(FileTest::pathContainsNoSymlinks(shim::c_str(&resolved).as_ptr()));`, replacing `tr_pathbuf::new__2((&resolved,)).operator_auto() as *const c_char`. This is the form in docs/rulebook/strings-containers.md:22 and RULEBOOK.md 6.2 (ffi-unsafe). The guard is a temporary within the one call expression, so it outlives the use. Both sites match their `//|` line (`EXPECT_TRUE(pathContainsNoSymlinks(resolved.c_str()));`). No DEV row, which D-093(a) allows for a translation-error fix.

**(c) `|_this|` fixes.** file_test.rs:1200 (pathBasename), :1287 (pathDirname), :1663 (pathNativeSeparators). A grep for the token `this` in each body (1200-1286, 1287-1405, 1663-1696) finds no use. The precedent is pathIsRelative at :710.

**`//|` and `//@` stream.** md5 of the extracted marker lines is equal at 309bb4c and 30bbb83 for both files (file_test.rs `a5629e84...`, web_test.rs `66112a1b...`). The per-commit source diff shows only the intended lines: the 2 `c_str` pairs, the 3 header pairs, and the tag or `beprint!` lines. No `//|` line changed.

**Assertions.** Each `EXPECT_TRUE!` keeps its predicate and expected value. The only change inside an assertion is the argument expression at (b). No `EXPECT_*`/`ASSERT_*` line was added, removed or reordered.

**DEVIATIONS.md.** `git diff 309bb4c 30bbb83 -- DEVIATIONS.md`: 12 added lines (file_test.001-.010, web_test.003, appended after the rpc_server.209 CORRECTION row at :1178, rows :1179-1189) and 1 changed line (web_test.002 locator). No row deleted, no id changed. The duplicate-id count is 157 at 309bb4c and 157 at 30bbb83, so 5h adds no duplicate id.

## Item 2: evidence

All logs are in ci-logs/ with the `-p2w5-5h-final` suffix.

| Step | Command | Result | Log |
|---|---|---|---|
| fmt | `scripts/dev.sh timeout 1500 cargo fmt --all --check` | rc=0 | fmt-p2w5-5h-final.log |
| build | `... cargo build --workspace --all-targets` | rc=0, Finished | build-p2w5-5h-final.log |
| clippy | `... cargo clippy --workspace --all-targets -- -D warnings` | rc=0, Finished | clippy-p2w5-5h-final.log |
| cargo test | `... cargo test --workspace` | rc=0; 637 passed / 0 failed / 9 ignored | cargo-test-p2w5-5h-final.log |
| line-check | `target/host/debug/line-check --upstream upstream` over the 142 translated files | 142 OK, 0 non-OK; self-test good.rs OK (rc 0), altered.rs rc=1 as expected | line-check-p2w5-5h-final.log |
| pass-compare | `tools/pass-compare/pass_compare.py` over 45 test .cc (43 from VR5g + file-test.cc + subprocess-test-program.cc, which has 0 cases) | TOTAL 461 expected / 460 passed / 0 failed / 1 missing / 7 extra; rc=1 only from the missing case below | pass-compare-p2w5-5h-final.log |
| count-unsafe | `scripts/count-unsafe.sh .` | MISSING 0; unsafe=3645 SAFETY=3638 | count-unsafe-p2w5-5h-final.log |
| count-stubs | `scripts/count-stubs.sh .` | stub files=0, forward-stub items=0 | count-stubs-p2w5-5h-final.log |
| devcheck | `python3 -I .../scratchpad/tools/devcheck.py . file_test web_test session` | checked 82 bad 1 (see open item 1) | devcheck-p2w5-5h-final.log |

Notes on the evidence:
- Missing case: `TorrentsPieceSpanTest.exposesFilePieceSpan` (D-110). Per-file: file-test.cc 19/19, web-test.cc 3/3, subprocess-test.cc 6/6.
- The steps were run one by one (the same commands as scripts/ci-inner.sh [a]-[f]). No combined `ci-run` log was produced for 5h.
- No `timeout` binary on the macOS host. Only the container commands use it. The host line-check, count and devcheck commands run without it.

## Open items

1. **devcheck MISMATCH `session_id.005` (session_id.rs:288), not 5h.** The tag was withdrawn by RF4a-1 (7bbb158: "tag removed from the code"), but the DEV row remains at DEVIATIONS.md:605 and the WITHDRAWN row at :613. session_id.rs has not changed since 7bbb158, so the mismatch predates 5h. File_test and web_test devcheck rows are clean (13 checked, 0 bad). For COORD: retire the live DEV row, for example by a WITHDRAWN/CORRECTION row in a later sub-wave. No edit was made here.
2. **Untagged `beprint!` sites outside D-127(a) scope (R5h-1 C2).** serializer.rs:414, 419, 428, 434 and tr_assert.rs:91 carry no `// [deviation: ...]` tag or row. announcer_http.rs has tags at :106, :116, :124 but its other `beprint!` lines carry none. Repo-wide, the rule is in libraries.md §5. For COORD: scope decision for a later sub-wave.
3. **web_test.003 category note (informational).** As noted under item 1, the rulebook maps `std::cerr <<` to `beprint!` as a table rule. The `replaced-library` row follows D-127(a) and the repo precedent, so no change is requested.

## Summary

RF5h-1 and RF5h-2 apply D-127(a)-(c) item by item: 10 + 1 fmt-replacement sites tagged and ledgered with correct upstream lines, 2 `c_str` rule-form fixes, 3 `|_this|` fixes, no `//|`/`//@` change, no assertion change, and an append-only DEVIATIONS.md with one locator update. Evidence at target: fmt, build and clippy clean; cargo test 637/0/9; line-check 142 OK; pass-compare 460/461 (1 missing per D-110); MISSING 0; stubs 0; devcheck clean for file_test and web_test (one pre-existing session_id.005 item, open).
