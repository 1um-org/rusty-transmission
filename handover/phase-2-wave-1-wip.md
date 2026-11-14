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
| BFA | build-fix LA | sonnet/low | running | ci-logs/ci-run-p2w1-LA.log |
| R01–R11 | reviews (R01 file+lock+cdl; R02/R03 file_posix halves; R04 file_capacity+platform; R05 getopt+small headers; R06/R07 transmission.h halves; R08 block_info+fpm+timers; R09–R11 tests) | haiku/low | running | docs/phase2/w1-reviews/Rnn.md |

## Status (latest)
- All translators and test translators done. BF0 (L0, haiku trial) running. Reviews R01–R11 running in parallel on the translations (verification re-review of build-fix diffs comes after).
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
- TT02: std::iota / std::fill on vectors missing from R4.15; [&] lambdas → D-040.
- GS1: 9 distinct class-B gaps (docs/phase2/gap-sweep.md).
