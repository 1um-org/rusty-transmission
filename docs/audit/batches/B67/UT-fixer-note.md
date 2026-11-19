# RS-13 core-utils rustification, fixer note (B67-UT)

Base 84896813. 1:1 modules: only code between unchanged `//|` lines was collapsed.

## Done
- tr_arc4.rs: `for` loops, `slice::swap`, `wrapping_add`, no `i32` promotion casts, `discard` as a counted loop (same stream, golden digest).
- history.rs: `count` `while` -> `for`.
- error.rs: `#[derive(Default)]` (impl Default and manual `new` body removed), `#[repr(C)]` dropped, plain `splice`.
- platform.rs: one `env_nonempty(key) -> Option<Vec<u8>>` helper replaces the six empty-check copies, `LinkedList` -> `Vec`, redundant `use libc;`.
- utils.rs: `tr_num_parse_range` uses `extend(low..=high)` and `sort_unstable()`; `tr_file_read` four identical error logs -> one local `macro_rules!` (per-site line kept).
- bitfield.rs (COORD waiver, review defect 2: bitfield.rs was declared in inflight-B outside A63-BF's hunks, D-683 pattern; the edits stay, B67 hunks are outside A63's 807-865): `getBytesNeeded` -> `div_ceil`, `doPopcount` -> `count_ones`, `as i32` promotion casts removed from u8 ops, `|=`, `&=`, `intersects` as `for`, `#[repr(C)]` dropped (outside A63-BF hunks).
- clients.rs: `format_func` is a plain `fn` (131 table rows without `Some`), `for` loop in the %XX fallback, `#[repr(C)]` dropped.
- `#[repr(C)]` dropped: log.rs tr_log_message, crypto_utils.rs salt shaker and urbg (also `Copy` dropped; no copy site), tests/clients_test.rs LocalTest.
- Unused `use libc;` (error_types.rs, tests/platform_test.rs), dead `use crate::*` (subprocess.rs).

## Skipped
See UT-skipped.md: compare_3way and file read/save held, 1:1 hot-spot splits, rewrites R1-R4/UNS-21/25, partition_point (changes results), public API.

## Unsafe per module before -> after
No unsafe added, removed or moved in production code (utils 5->5, bitfield 1->1, platform 1->1, log 6->6, error 1->1, crypto_utils 2->2, clients/tr_arc4/history/subprocess/error_types 0->0; grep counts). Round 0 had put 2 `unsafe` blocks in the golden test env guard (count-unsafe total 2045 at base -> 2047); fix round 1 removed them (shared EnvGuard): total 2045 -> 2047 -> 2045.

## Tests
Golden: tests/b67_ut_golden.rs (10 tests: arc4, history, error, num range, bitfield count/set_span/raw/|=/&=/intersects, client names, platform config dir and web client dir env). Logs ci-logs/gr-B67-UT-golden-before.log (10 passed, unchanged code) and gr-B67-UT-golden-after.log (10 passed).
- check --workspace --all-targets: ci-logs/check-B67-UT.log rc 0, no warnings; clippy -D warnings rc 0; fmt --check rc 0 (fmt-B67-UT.log).
- `cargo test -p libtransmission --lib` filters tr_arc4 history error clients bitfield platform utils crypto log b67_ut subprocess: 137 passed, 4 failed (subprocess spawn tests need the `subprocess-test` bin; after `cargo build -p libtransmission --bins` subprocess: 7 passed, ci-logs/test-B67-UT-subprocess.log).
- release: crypto arc4 b67_ut: 35 passed (ci-logs/test-B67-UT-release.log).

## `//|` check
`git diff 84896813 -- <each touched file> | grep -E '^[-+]\s*//[|@]'` prints nothing.

## Fix round 1
- Defect 1: tests/b67_ut_golden.rs uses the shared `utils_test::EnvGuard` (process-wide re-entrant lock) through a small `EnvGuards` wrapper; no local `unsafe`. count-unsafe 2047 -> 2045.
- Defect 2: COORD waiver recorded above (bitfield.rs edits stay).
- Defect 3: target/sched/b67/UT-files.txt now lists error_types.rs, subprocess.rs, tests/clients_test.rs, tests/platform_test.rs and every ripple/test file edited in this round.
- Golden tests added first (run on unchanged code, `ci-logs/gr-B67-UT-golden2-before.log`, 14 passed; after `ci-logs/gr-B67-UT-golden2-after.log`, 14 passed): `b67_compare_3way_values` (int/bool/f64 NaN/String), `b67_compare_callers_values` (tr_address, tr_socket_address), `b67_compare_failed_values` (all 64 combinations pinned), `b67_wishlist_candidate_compare_values`.
- `tr_compare_3way -> Ordering`: utils.rs body returns `Ordering::Less/Greater/Equal`; the 26 caller lines (announcer.rs 9, announcer_common.rs 3, net.rs 3, peer_mgr.rs 7, peer_mgr_wishlist.rs 4) changed in place only: `val != 0` -> `val.is_ne()`, `return val` -> `return val as i32`, `-val` -> `val.reverse() as i32`. The `compare` fns keep their `i32` returns (see skipped row). No C61/A63 branch touches these files.
- Dead stores: two in utils.rs (`tr_num_parse`, `tr_num_parse__2`: `val` initial values, replaced by a `// [gap: ...]` line and `let val`). The third (`tr_truncd` buffer) was already gone with BUG-44.
- log.rs: dead `const Fmt` removed (gap line), dead `HasTmGmtoff` else branch removed (`fmt_strftime("%z", ..)` directly).
- crypto_utils.rs: `impl Iterator` for `tr_salt_shaker` and `tr_urbg` (additive, `next` = `operator_call`); `use crate::crypto_utils_fallback::*;` deleted.
- clients.rs: `strint(sv, base)` derives the span from the slice (8 call lines `&id[a..a+span]`; the `//|` calls untouched).
- Tests: `while` -> `for` in crypto_test (8), utils_test (1), clients_test (1), subprocess_test_program (2); clients_test comment fixed (upstream prints the first 8 bytes with `%XX`). No assertion changed.
- bin/subprocess-test.rs: all crate-wide `allow`s removed; only `clippy::needless_return, clippy::needless_range_loop` are restored (the only findings on that bin).
- Items re-checked and kept as rows with concrete reasons: tr_strpercent match, crypto_utils_openssl.rs zero-length guard (required: null buffer, length 0), base64AllocSize (goes with U8), utils_test duplicate assertion and dead reassignment, observable/lru_cache items, stale reasons reworded. UT-skipped.md rows: see file.
- Checks (slot heavyB4): `cargo check --workspace --all-targets` rc 0, no warnings (ci-logs/check-B67-UT-r1.log); clippy -D warnings rc 0; fmt --check rc 0; after `cargo build -p libtransmission --bins`: `cargo test -p libtransmission --lib` filters history 2, error 29, clients 13, bitfield 16, platform 10, utils 39, crypto 22, log 8, subprocess 7, announcer 50, net 57, peer_mgr 43, wishlist 45, b67_ 14: all passed (ci-logs/test-B67-UT-r1.log, test-B67-UT-r1-log.log; the tr_arc4 module is pinned by the golden test); release crypto 22 passed (test-B67-UT-r1-release.log).
- `//|`/`//@` check after the round: `git diff 84896813 -- <each touched file> | grep -E '^[-+]\s*//[|@]'` prints nothing.
