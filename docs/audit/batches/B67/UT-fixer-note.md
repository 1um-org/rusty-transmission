# RS-13 core-utils rustification, fixer note (B67-UT)

Base 84896813. 1:1 modules: only code between unchanged `//|` lines was collapsed.

## Done
- tr_arc4.rs: `for` loops, `slice::swap`, `wrapping_add`, no `i32` promotion casts, `discard` as a counted loop (same stream, golden digest).
- history.rs: `count` `while` -> `for`.
- error.rs: `#[derive(Default)]` (impl Default and manual `new` body removed), `#[repr(C)]` dropped, plain `splice`.
- platform.rs: one `env_nonempty(key) -> Option<Vec<u8>>` helper replaces the six empty-check copies, `LinkedList` -> `Vec`, redundant `use libc;`.
- utils.rs: `tr_num_parse_range` uses `extend(low..=high)` and `sort_unstable()`; `tr_file_read` four identical error logs -> one local `macro_rules!` (per-site line kept).
- bitfield.rs: `getBytesNeeded` -> `div_ceil`, `doPopcount` -> `count_ones`, `as i32` promotion casts removed from u8 ops, `|=`, `&=`, `intersects` as `for`, `#[repr(C)]` dropped (outside A63-BF hunks).
- clients.rs: `format_func` is a plain `fn` (131 table rows without `Some`), `for` loop in the %XX fallback, `#[repr(C)]` dropped.
- `#[repr(C)]` dropped: log.rs tr_log_message, crypto_utils.rs salt shaker and urbg (also `Copy` dropped; no copy site), tests/clients_test.rs LocalTest.
- Unused `use libc;` (error_types.rs, tests/platform_test.rs), dead `use crate::*` (subprocess.rs).

## Skipped
See UT-skipped.md (20 rows): compare_3way and file read/save held, 1:1 hot-spot splits, rewrites R1-R4/UNS-21/25, partition_point (changes results), public API.

## Unsafe per module before -> after
No unsafe added, removed or moved (utils 5->5, bitfield 1->1, platform 1->1, log 6->6, error 1->1, crypto_utils 2->2, clients/tr_arc4/history/subprocess/error_types 0->0; grep counts; count-unsafe total 2047).

## Tests
Golden: tests/b67_ut_golden.rs (10 tests: arc4, history, error, num range, bitfield count/set_span/raw/|=/&=/intersects, client names, platform config dir and web client dir env). Logs ci-logs/gr-B67-UT-golden-before.log (10 passed, unchanged code) and gr-B67-UT-golden-after.log (10 passed).
- check --workspace --all-targets: ci-logs/check-B67-UT.log rc 0, no warnings; clippy -D warnings rc 0; fmt --check rc 0 (fmt-B67-UT.log).
- `cargo test -p libtransmission --lib` filters tr_arc4 history error clients bitfield platform utils crypto log b67_ut subprocess: 137 passed, 4 failed (subprocess spawn tests need the `subprocess-test` bin; after `cargo build -p libtransmission --bins` subprocess: 7 passed, ci-logs/test-B67-UT-subprocess.log).
- release: crypto arc4 b67_ut: 35 passed (ci-logs/test-B67-UT-release.log).

## `//|` check
`git diff 84896813 -- <each touched file> | grep -E '^[-+]\s*//[|@]'` prints nothing.
