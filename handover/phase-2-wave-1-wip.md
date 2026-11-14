# Phase 2 Wave 1 WIP (COORD)

Read PLAN.md, OPERATING_RULES.md, handover/phase-1.md, DECISIONS.md (D-035..), docs/phase1/briefs.md, docs/phase2/w1-briefs.md. Branch `port`. Wave 1 only; do not start Wave 2.

## Scope (D-035)
Modules (18): block_info, config_dir_lock, file, file_capacity, file_piece_map, file_posix (split 2), history, interned_string, lock_file, lru_cache, observable, platform, timer, timer_ev, tr_getopt, transmission (split 2), utils_ev, version.
Tests (11, 81 pass-list cases): block_info_test, config_dir_lock_test, copy_test, file_piece_map_test, getopt_test, history_test, peer_msgs_test, strbuf_test, timer_test, utils_test, values_test.
Re-waved out: subprocess-test-program (→W3), run_transmission_show.cmake (→W5).

## Pipeline
(a) S1 sys audit + GS1 gap sweep; (b) translators T01–T13, test translators TT01–TT05 in parallel; (c) reassemble split files; (d) build-fix layers L0 (haiku trial), LA, LB serially; (e) reviews R01–R11 (haiku, ≤1k lines); (f) review-fix + verification; (g) pass-compare, CI, LEDGER, RULEBOOK 1.1 if needed, handover.

Build layers: L0 = version, history, lru_cache, observable, interned_string + history_test, peer_msgs_test, values_test, strbuf_test. LA = file, file_posix, file_capacity, lock_file, config_dir_lock, platform, tr_getopt + copy_test, config_dir_lock_test, getopt_test, utils_test. LB = transmission (+ D-037 stubs), block_info, file_piece_map, timer, timer_ev, utils_ev + block_info_test, file_piece_map_test, timer_test.

## Workstreams
| ID | Task | Model | Status | Output |
|---|---|---|---|---|
| S1 | libevent/libc symbol audit for W1 | haiku/low | done b09c585 (D-038 shim; libc gaps → D-039) | crates/tr-libevent-sys |
| GS1 | `[gap:` sweep report | haiku/low | done c46cc99 (84 tags: 57 tag-only, 17 change, 10 B) | docs/phase2/gap-sweep.md |
| T01 | version, history, lru_cache, observable | haiku/low | done aa1c8b7..ffd00a3 | |
| T02 | block_info, interned_string | haiku/low | done 0d02e9d, 9c7ffa0 | |
| T03 | timer, utils_ev, timer_ev | sonnet/low | done (3 commits; Q3 rule worked on paper) | |
| T04 | file | haiku/low | done 60cebb3 | |
| T05/T06 | file_posix parts 01/02 | sonnet/low | done 8f69bff, a495cf0; reassembled src/file_posix.rs line-check OK | parts/ |
| T07 | file_capacity | haiku/low | done c9faccf (check XFS/HAVE_* branch choices vs docs/config-macros.md in review) | |
| T08 | lock_file, config_dir_lock | haiku/low | done f5d0da7, 9df3ecc | |
| T09 | platform | haiku/low | done be9541e (BUILD_MAC_CLIENT tagged gap: it is undefined on Linux → inactive branch) | |
| T10 | tr_getopt | haiku/low | done a514aeb (setme_optarg → R4.13 per D-043 in LA) | |
| T11 | file_piece_map | haiku/low | done 6a4932b | |
| T12/T13 | transmission.h parts 01/02 | haiku/low | done 0889290, eb3cc6b; reassembled src/transmission.rs line-check OK (214 re-exports) | parts/ |
| TT01 | block_info_test, values_test, history_test, peer_msgs_test | haiku/low | done (8ef3b18..024c4ac) | |
| TT02 | file_piece_map_test | haiku/low | done 2fd1512 (lambdas: apply D-040 in LB) | |
| TT03 | getopt_test, strbuf_test | haiku/low | done a88ac98, 81b27dc, 7265aae (uses i8 for c_char: build-fix must use std::ffi::c_char, arm64) | |
| TT04 | timer_test | haiku/low | done f7b493d (apply D-040 in build-fix LB) | |
| OV1 | fix tools/overloads (definition matching by types; template overloads), regenerate OVERLOADS.tsv | haiku/low | done 97dd560 (file: tr_sys_dir_get_files plain name; tr_sys_path_remove__2 template) | |
| TT05 | utils_test, copy_test, config_dir_lock_test | haiku/low | done 1edc76d, 72ab69b, ed2cbbf | |
| BF0 | build-fix L0 | haiku/low | done 03f42ea: CI PASSED, 18/18 (haiku build-fix trial succeeded) | ci-logs/ci-run-p2w1-L0.log |
| BFA | build-fix LA | haiku/low | done 8746df8: CI PASSED; 42/42 (Copy 1, CDL 7, Getopt 20, Utils 14); file stub removed | ci-logs/ci-run-p2w1-LA.log |
| BFB | build-fix LB (transmission + D-037 stubs, block_info, fpm, timers + 3 tests) | haiku/low | done 1588ba3: 21/21 (BlockInfo 9, FPM 5, Timer 7; 4 DISABLED ignored); stubs 223 items (D-037); stray variant.rs edit discarded (D-049) | ci-logs/ci-run-p2w1-LB.log |
| RE1 | RULEBOOK 1.1 edit from docs/phase2/rulebook-1.1-changes.md | haiku/low | done 06e250c (20/20 items) | RULEBOOK.md |
| RF1 | review-fix: R01–R05, R09, R11 findings + tr_strbuf rename + shim (D-045, sv_find_*) + UB log + config-macros.md | haiku/low | done 54f9819: CI PASSED 240 (2 findings not applied, justified in RF1-applied.md) | docs/phase2/w1-reviews/RF1-applied.md |
| VR1 | verification of RF1 fixes (R01–R05, R09, R11 files) | haiku/low | done a2fc860: 12/12 sign-off; 4 cosmetic left (platform.rs:348 SAFETY placement, strbuf_test.rs:263 tag order, values_test.rs:35/37 indent, stale parts/) → CL1 | docs/phase2/w1-reviews/VR1.md |
| VR2 | verification of RF2 fixes (R06–R08, R10 files) + re-confirm earlier sign-offs | haiku/low | done bce1cd3: 17/17 sign-off |
| CL1 | VR1 cosmetics, delete parts/ (D-051), final CI, pass-compare, stub/unsafe/gap counts | haiku/low | done 28eea90: CI PASSED; pass-compare 139/139 (W1 81/81 + P1 58/58); 6 MISSING SAFETY in fpm_test → CL2 |
| CL2 | fix 6 missing SAFETY notes (fpm_test), re-run CI | haiku/low | done 89982c7: MISSING 0; CI PASSED | ci-logs/*-p2w1-final* | |
| RW1 | RULEBOOK 1.2 compaction (D-050, OWNER directive) | sonnet/low | done c359a38 (core 333 lines, 16 topic files) | RULEBOOK.md, docs/rulebook/ |
| RW2 | rule-by-rule check 1.1 vs 1.2, fix gaps | haiku/low | done 9136f0f (2 fixed; docs/rulebook/check-1.1-vs-1.2.md) | |
| RF2 | review-fix: R06–R08, R10 findings (LB files) + W1 gap-tag sweep for 1.1 R4.15 rows | haiku/low | done 1d8ca97: CI PASSED; 13 gap kinds removed, 7 kinds remain (no rule) | |
| R01–R11 | reviews (R01 file+lock+cdl; R02/R03 file_posix halves; R04 file_capacity+platform; R05 getopt+small headers; R06/R07 transmission.h halves; R08 block_info+fpm+timers; R09–R11 tests) | haiku/low | all done: verdicts in docs/phase2/w1-reviews/; sign-off: lock_file, cdl_test, block_info, timer, version, history, interned_string, block_info_test, values_test, history_test, peer_msgs_test; rest reject → RF pass | docs/phase2/w1-reviews/Rnn.md |

## Status (latest)
- WAVE 1 COMPLETE: see handover/phase-2-wave-1.md. CI PASSED (ci-logs/ci-run-p2w1-final.log), pass-compare 139/139 (W1 81/81), 29/29 files signed off, LEDGER updated.
- L0 and LA green (BF0 03f42ea, BFA 8746df8). Reviews R01–R11 done. RULEBOOK 1.1 change list decided (D-048), RE1 applying it. BFB (LB) done; COORD CI re-run on main tree: CI PASSED, 239 passed (ci-logs/ci-run-p2w1-LB-coord.log). RF1 running.
- Next: RF1 (review-fix for L0+LA files + tr_strbuf rename + shim helpers, build), RF2 (review-fix for LB files, build), then VR1..VRn verification re-reviews (haiku) of the RF diffs, pass-compare, CI, LEDGER, handover.
- Wave start: D-035..D-037 recorded; briefs docs/phase2/w1-briefs.md; effort log docs/phase2-effort.csv.

## Rulebook issues collected (for 1.1)
- T12: C headers `<stddef.h>/<stdint.h>/<time.h>` have no table entry (used `use libc;` + tag); R4.23 does not state enum placement (struct at `};`, consts per enumerator).
- D-038 DISABLED_ tests → §9.1. D-039 libc-missing items → shim::sys (§6.2).
- TT01: nested typedef through alias of class template (`Speed::Units::X` → `Value__Units::<SpeedUnits>::X`); EXPECT_EQ mixed-width operands (cast actual side).
- T08: `(void)` cast of a discarded result has no rule.
- TT04: by-ref capture in stored std::function → D-040; evbase_unique_ptr ctor/null naming (R4.14).
- TT03: `use crate::*;` does not bring `c_char` into scope (worker used `i8`, wrong on arm64); while-with-assignment-in-condition has no rule (`while { c = f(); c != X } {`).
- T03: make_unique of a class with `Box<Self>` ctor (R4.14 vs R4.8) must not double-box; R4.5 trait at `};` leaves inline provided-method body lines without position (tagged); reopened namespace `N__2` needs `use super::N::*;` (§2.3); R4.7 drop-order wording; R4.13 deleter `Option<&mut T>` on opaque C handles awkward.
- T13: R4.23 enum emission position/enumerator tags unstated; `tr_error*` inside fn-pointer types (worker used Option<&mut>, R4.13 says raw); R4.8 "upstream default-constructs" not checkable from a header.
- T02: R4.8 aggregate `Foo{}` vs §2.2 implicit `new()` conflict (used new()); string_view rbegin/rend missing from R4.15.
- T04: OVERLOADS.tsv counted tr_sys_dir_get_files definition as new member (tool bug → OV1; §2.2 wins: plain name); `for(;;)` mapping (R4.10) missing; HasCStr method unspecified in §11.
- T05: config-macros.md lists USE_COPY_FILE_RANGE undefined, but file-posix.cc defines it itself (followed the file).
- T09: BUILD_MAC_CLIENT missing from docs/config-macros.md (undefined in reference build); std::search/std::advance missing from R4.15; `char* buf` byte buffer → *mut u8 vs *mut c_char unclear.
- T11 (and T02): R4.8 `Foo{}` aggregate vs implicit `new()` → 1.1 clarification: when the class has `new()`, `Foo{}` is `Foo::new()`. R4.15 missing: equal_range, distance, max_element, vector::assign(n,x), set::reserve; generic nested struct Default glue.
- T01: std::function called from a const member (observable emit; dev observable.006 &mut self); std::min_element; destructor placement wording (R4.7 vs R4.3); CMake template lines (#cmakedefine).
- TT05: tr_strbuf Arg impl uses `*const u8` where R4.1 says `*const c_char`; second libc header include tag; `<cmath>`; `= {}` default string_view at call sites (`sv!("")`); TR_RATIO_NA typed i8 in transmission.rs (check vs `#define` int).
- R06 (transmission.h 1-776: reject on 1 rule-violation, 0 wrong-behaviour): `};` of an anonymous enum with no Rust: untagged. COORD ruling for 1.1: `{`/`};` lines of an enum or anonymous enum are structural lines (no tag) → finding moot; `already imported` → standard tag `[no-equivalent: C header; libc already imported]`. R4.13 for pointer params in fn-pointer aliases → 1.1: same R4.13 table as parameters (raw unless a row applies; `Option<&mut tr_error>` allowed as for function parameters).
- R10 (fpm_test, timer_test: reject; 0 wrong-behaviour; assertions 48/48, 39/39; 26 rule-violations: D-040 not applied (Rc<Cell>, added params), ~19 R4.18 unwrapped unsigned ops). Ruling for 1.1: D-040 also applies to non-stored `[&]` lambdas whose borrows conflict in Rust.
- R11 (utils/copy reject, cdl_test sign-off; asserts 114/114, 5/5, 16/16): 1 wrong-behaviour (utils_test.rs:146 char overload vs "g"sv), 4 rule-violations. std::os::raw vs std::ffi c_char spelling (same type; 1.1 uses std::ffi).
- R01 (file reject, lock_file sign-off, cdl reject; 0 wrong-behaviour): tr_sys_dir_get_files__2 → plain (OV1); `operator_basic_string_view` (Phase 1 tr_strbuf.rs:534, 12 sites) violates R4.21 → rename to `operator_string_view` in review-fix. for(;;), Drop placement, `(void)expr` → 1.1.
- R09 (strbuf_test, getopt_test reject; 4 others sign-off; asserts all equal): 'block_info_test not in mod.rs' is expected (layer B), not a finding. getopt_test.rs:84/87 raw read past array if EXPECT_LT fails: same as upstream (index UB in upstream test on failure) → review-fix: SAFETY note states it holds when the preceding expectation holds, as upstream; log UB-getopt_test-001 (translated faithfully).
- R07 (transmission.h 777-1649 reject; 0 wrong-behaviour; 4 rule-violations): missing imports (tr_error, c_char, c_void: D-044 → LB build-fix); new()/Default for tr_webseed_view, tr_peer_stat, tr_stat only if upstream default-constructs them (LB/review-fix decides from upstream uses).
- R03 (file_posix 599-1188 reject; 0 wrong-behaviour; 7 rule incl. compile breaks fixed by BFA; unlogged upstream bug file-posix.cc:933-935 switch default falls through to fcntl → log in review-fix). §1.3 should state shim import form (`use crate::shim::*;`).
- R02 (file_posix 1-598 reject; 0 wrong-behaviour): S_ISREG/S_ISDIR inline → shim::sys (D-039); find_last_(not_)of gap tags; suspected upstream bugs at file-posix.cc:397-400/474 to log; config-macros.md wrong on USE_COPY_FILE_RANGE/USE_SENDFILE64 (file defines them itself) → fix doc.
- R04 (file_capacity, platform reject): QCMD missing (D-039, BFA); §11 needs a shim::sys group; config-macros.md: add BUILD_MAC_CLIENT (undefined).
- BFA: `if (auto x = f(); c)` form (bare `{` wrapper or not) unstated → 1.1 R4.10.
- D-045 (bprint via C stdio), D-046 (Q3 into_raw form), D-047 (rulings a–h).
- TT02: std::iota / std::fill on vectors missing from R4.15; [&] lambdas → D-040.
- GS1: 9 distinct class-B gaps (docs/phase2/gap-sweep.md).
