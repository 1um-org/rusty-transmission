# VR2: verification of RF2 (Phase 2 Wave 1)

Scope: R06, R07, R08, R10 findings; RF2-applied.md (commit 1d8ca97); build-fix BFB (1588ba3); gap-tag sweep; file history of the signed-off files.

## Finding status

### R06 (transmission.h 1-776)
- `//| };` anonymous enum, no tag: accepted as moot. RULEBOOK.md:17 and D-047a say `{`/`};` of an enum need no tag.
- `<stdint.h>` and `<time.h>` include tags: fixed (`[no-equivalent: #include of C/C++ standard library]`, D-047e).

### R07 (transmission.h 777-1649)
- `tr_error`/`c_char`/`c_void` imports: fixed (transmission.rs:2-3).
- `tr_webseed_view`, `tr_peer_stat`, `tr_stat` new/Default: fixed (Default impls at transmission.rs:1786, 2063, 2582).
- Rulebook notes: not applicable.

### R08 (file_piece_map.rs, utils_ev.rs, timer.rs, timer_ev.rs)
- `CompareToSpan__span_t` and compare/operator_call members: fixed (private).
- `index_span_t` new/Default: **code is fixed** (file_piece_map.rs:59-67 has `new()` and `impl Default`). The RF2 log still says "not applied". The log is wrong and must be corrected. The stated reason (the resize calls need Default) is valid, but it is not the reason the code is as it is.
- unsafe without SAFETY (file_piece_map.rs, split `files_sl`): fixed.
- `else` tag, reserve tag: fixed.
- utils_ev.rs members (001-003 deviations): fixed.
- utils_ev.rs `reset` store-then-delete: **justification accepted** (libstdc++ and libc++ `unique_ptr::reset` store new before deleting old).
- timer.rs free-text tags: **justification accepted**. Current lines use bracket form (`[no-equivalent: pure virtual declaration; ...]`, `body emitted in trait Timer...`). 1.2 has no standard tag for these; report to COORD.
- timer_ev.rs `this_ptr = &mut *this` UB: fixed. Verified at timer_ev.rs:122-139: `Box::into_raw`, `(*this_ptr)` writes, one unsafe block with SAFETY, `Box::from_raw` at end (D-046).
- timer_ev.rs `[gap: this escapes]`: removed (D-046).
- timer_ev.rs `#pragma once`: fixed (`[no-equivalent: include guard]`).
- timer_ev.rs `onTimer`/`handleTimer`/`isRunning` pub: fixed (private).
- timer_ev.rs `[gap: evtimer_add]`: fixed (D-039 expansion to `event_add`).
- timer_ev.rs `extern "C" {` / `}` no tag: **justification accepted** (RULEBOOK.md:17).

### R10 (file_piece_map_test.rs, timer_test.rs)
- `Rc<Cell>` locals and Rc-clone callbacks: fixed. Grep finds no `Rc<` or `Cell` in tests. Callbacks are `move ||` closures over raw pointers (timer_test.rs:174-182 and the rest), D-040.
- `test` closure parameter list: fixed. It is `|interval: milliseconds|` with `timer__p` raw pointer capture (timer_test.rs:345-360). Upstream's `timer` parameter was captured, not a parameter of the translation.
- `DesiredLoops`: fixed (`i32`, `as usize` at comparisons).
- access-specifier tag, `size_t`/`uint` arithmetic (`wrapping_*`), unsigned `++` loops: fixed (spot-checked across both test files).
- Static-assert sum in file_piece_map_test: fixed.
- timer_test.001/.002: withdrawn in DEVIATIONS.md (BFB).

## Gap-tag sweep (1d8ca97)
- Each removed gap maps to a rule (R4.15, R4.22, D-039, D-040). Behaviour is preserved in the code checked:
  - `priorities_` `vec!`→`resize`: same contents.
  - `std::distance`→isize subtraction: same result.
  - `rbegin` (interned_string.rs:200-206): signature changed to `Rev<slice::Iter>`. The old `usize` was a wrong translation. No upstream caller. Accept, but this is a signed-off file: re-read it.
- `wrapping_*` replaces unsigned `-`/`+`: behaviour-preserving, and matches the C++ wrap-around.
- `[no-equivalent: BTreeSet has no capacity]`: accepted (R4.15, deviation file_piece_map.001).
- Deviations added (utils_ev.001-003, lru_cache.002) each carry a rule or D-047 reason.

## Spot checks
- No `//|` line added, removed or changed in any crate file in 1588ba3..1d8ca97 (awk count: none).
- No assertion removed or weakened. Operand changes are the `.len()` and `as usize` conversions and the `wrapping_*` forms. The ASSERT_EQ at transmission/strbuf (nullchar) now uses `cstr_to_sv` with a SAFETY note; the value is still the empty string.
- Every new `unsafe` in the diff has a SAFETY note (checked the added unsafe lines and the lines above them).
- Non-rule changes have deviations: utils_ev.001-003, lru_cache.002, and strbuf_test.001-003 (not in my scope).

## Remaining findings (not fixed, no rule in 1.2)
- lru_cache.rs:169 nested default member initialiser reads outer `static constexpr` (COORD).
- file_piece_map.rs `edge_pieces_.assign` from set range (R4.15 covers only `assign(n, x)`) (COORD).
- interned_string.rs:213 `std::rend` (COORD).
- version.rs:21, 24 unquoted pp-number macro value (COORD).
- tests/timer_test.rs:48, 58 evbase_unique_ptr ctor/null naming (COORD).
- tests/timer_test.rs:67, 359, 415 generic lambdas `[](auto …)` (COORD; translated with a concrete parameter type, gap tagged).
- docs/phase2/w1-reviews/RF2-applied.md: index_span_t line is wrong (code is fixed) and must be corrected.

## Per-file verdicts
| File | Verdict | Note |
|---|---|---|
| transmission.rs | sign-off | R06/R07 fixed |
| block_info.rs | sign-off | BFB glue (R4.21) only change since T02 |
| file_piece_map.rs | sign-off | index_span_t log stale; range-assign gap for COORD |
| timer.rs | sign-off | free-text tags accepted (COORD rule gap) |
| utils_ev.rs | sign-off | deviations 001-003 present |
| timer_ev.rs | sign-off | D-046 form verified |
| tests/block_info_test.rs | sign-off | no change since TT01 (8ef3b18) |
| tests/file_piece_map_test.rs | sign-off | D-040 closures verified |
| tests/timer_test.rs | sign-off | D-040 verified; generic-lambda gaps for COORD |
| tests/values_test.rs | sign-off | last change RF1 (54f9819); CL1 cosmetics ignored |
| tests/history_test.rs | sign-off | unchanged since a1a1ffd |
| tests/peer_msgs_test.rs | sign-off | unchanged since 024c4ac |
| tests/config_dir_lock_test.rs | sign-off | unchanged since ed2cbbf |
| version.rs | sign-off | unchanged since aa1c8b7; gap for COORD |
| history.rs | sign-off | unchanged since 6c2c89a |
| interned_string.rs | sign-off | rbegin signature changed in RF2; re-read recommended |
| lock_file.rs | sign-off | unchanged since f5d0da7 (BFA is build-only) |

## Rejected justifications
None rejected outright. The RF2 log entry for index_span_t is inaccurate (code is fixed) and must be corrected.
