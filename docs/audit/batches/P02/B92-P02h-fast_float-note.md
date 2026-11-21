# B92 / PORT-02h, sub-item fast_float: library tests migrated (D-698, D-697)

Unit: the own-design shim `crates/libtransmission/src/shim/fast_float.rs` (replaces the C++ library
`upstream/third-party/fast_float`). The library's own tests for the API we use are migrated to Rust in
`crates/libtransmission/src/shim/fast_float_libtests.rs`, included from `fast_float.rs` by
`#[cfg(test)] #[path = "fast_float_libtests.rs"] mod libtests;` (the only change to `fast_float.rs`).
Each migrated test carries the original C++ lines as `//|` comments: contiguous blocks are verbatim copies of the cited
`file:first..last` range of the library (indentation included, one upstream line per `//|` line, no elision; a range
that is not copied is named in a plain `//` comment, e.g. the 923-string list), the single `//| basictest.cpp:N:` lines
carry the file and line of the upstream line they copy. A script (all `//|` lines looked up in
`upstream/third-party/fast_float/tests/*.cpp`) checked 997 lines, 0 differences. Inputs, expected values and expected
error codes are those of the original.

## API used by our callers

Only one path: `fast_float::from_chars(first, last, double&)` with default options (`chars_format::general`),
shim `from_chars_f64(&[u8]) -> FromCharsResult { ptr, ec, value }` and `Errc`.
- `crates/libtransmission/src/utils.rs` `tr_num_parse__2::<f64/f32>` (via `tr_num_parse__Float::from_f64`; the `f32`
  case also goes through the double path, `utils.rs:1959..1966`); `tr_num_parse` for integers uses `from_chars_int`,
  which is not fast_float (`shim/slice.rs` only borrows `Errc`).
- `crates/libtransmission/src/tests/b67_sh_golden.rs` (`b67_sh_fast_float_from_chars`), `tests/utils_test.rs` and
  `tests/b67_ut_golden.rs` through `tr_num_parse`.
No caller uses other widths, char types, `chars_format` values, `parse_options` or `from_chars_advanced`.

## Mapping, upstream test -> Rust test (all in `fast_float_libtests.rs`)

| upstream (upstream/third-party/fast_float/tests/) | Rust test |
|---|---|
| basictest.cpp:155 `parse_zero` (FE_TONEAREST step) | `ff_basictest_parse_zero` |
| basictest.cpp:202 `parse_negative_zero` (FE_TONEAREST step) | `ff_basictest_parse_negative_zero` |
| basictest.cpp:378 `issue8` | `ff_basictest_issue8` |
| basictest.cpp:404 `check_behavior` | `ff_basictest_check_behavior` |
| basictest.cpp:448 `issue19` (many numbers) | `ff_basictest_issue19_many` |
| basictest.cpp:475 `issue19` (`3.14e`) | `ff_basictest_issue19_exponent` |
| basictest.cpp:588 `powers_of_ten` (table 513..586, i = -1000..308) | `ff_basictest_powers_of_ten` |
| basictest.cpp:811..827 `64bit.inf` (15 `verify` lines) | `ff_basictest_64bit_inf` |
| basictest.cpp:829..891 `64bit.general` (61 `verify` lines) | `ff_basictest_64bit_general` |
| example_test.cpp:8..23 `many`, :26..44 `many_loop`, :62..80 `main` | `ff_example_test_main` |
| long_test.cpp:14..46 `test<double>` | `ff_long_test_double` |
| string_test.cpp:61..91 `test<double>` | `ff_string_test_double` |
| string_test.cpp:130..263 `partow_test<double>` (all 923 strings of the list, lines 134..235) | `ff_string_test_partow_double` |
| fixedwidthtest.cpp:36 float64 block | `ff_fixedwidthtest_float64` |
| random_string.cpp:175..245 `tester` (double part) | `ff_random_string_double` |
| short_random_string.cpp:171..239 `tester` (double part) | `ff_short_random_string_double` |
| random64.cpp `random_values` (`%.16e`) | `ff_random64_roundtrip` |
| long_random64.cpp `random_values` (`%.64e`) | `ff_long_random64_roundtrip` |
| exhaustive32_64.cpp `all_32bit_values` (double path, `%.16e`) | `ff_exhaustive32_64_bounded` |
| long_exhaustive32_64.cpp `all_32bit_values` (double path, `%.64e`) | `ff_long_exhaustive32_64_bounded` |
| powersoffive_hardround.cpp:84..134 `tester` | `ff_powersoffive_hardround_double` |

Expected values written as C++ hex floats (`0x1.92bb20990715fp+328`) are `f64::from_bits(...)` of the same value
(Rust has no hex float literal; the original token stays in the `//|` line above). Other expected values are the same
decimal tokens. The harness check of basictest.cpp (`ec`, `ptr == end`, sign, NaN, value) is `verify`.

## Handling of exhaustive / random tests

- Exhaustive double path (`exhaustive32_64.cpp`, `long_exhaustive32_64.cpp`): `double v = float(w)` for all 2^32
  patterns, parsed from `%.16e` / `%.64e`: migrated bounded to 2^20 patterns, `w = i * 4097 mod 2^32` (odd stride, all
  distinct, exponent and low mantissa bits vary), same checks (ec ok or out_of_range, NaN, sign, equality).
- Exhaustive float width (`exhaustive32.cpp`, `long_exhaustive32.cpp`, `exhaustive32_midpoint.cpp`): `float` result type,
  not provided: not migrated.
- Random with strtod oracle (`random_string.cpp`, `short_random_string.cpp`): the C++ generator (wyhash `RandomEngine`,
  `build_random_string`) is ported 1:1, same seed 1234344, `double` half only; bounded to 300,000 strings each (original
  100,000,000). Oracle: C `strtod` under a thread-local "C" locale (`newlocale` + `uselocale` in the test thread,
  restored and freed on drop), the same locale `strtod_l(.., c_locale)` uses in the original. The thread locale
  overrides the process `setlocale` that the `shim/locale.rs` tests set, so those tests cannot disturb it; the shim
  parses through `str::parse` but the oracle is the C library, so the value comparison is not circular. The oracle must
  consume the whole string (the original only checks `st != pr`; all generated strings are well formed).
- `random64.cpp` / `long_random64.cpp` (round trip of random bit patterns): bounded to N = 2^20 (original 2^32; the seed
  is N, as in the original). `%.16e` and `%.64e` text via Rust `{:.*e}` (C: exponent `e-05`; Rust: `e-5`).
- `powersoffive_hardround.cpp`: all 10 x 10,000 values as in the original, oracle `libc::strtod` (strings without `.`,
  locale safe; one `unsafe` call in test code, with a SAFETY comment). `std::mt19937` seeded by `std::random_device` is
  replaced by the wyhash engine with a fixed seed (the original is not reproducible); `dis(gen)` by
  `low + next() % (threshold - low + 1)` (the modulo bias is negligible for these ranges).
- `partow_test<double>`: oracle `libc::strtod` (strings without `.`).
- Unsafe in test code: `strtod_c`, `CLocaleGuard` (newlocale/uselocale/freelocale), `strtod_from_string`; each with a
  SAFETY comment.

## Not migrated, with reason

- basictest.cpp `system_info`: prints build defines, no assertion.
- `rounds_to_nearest`: tests the library internal `detail::rounds_to_nearest()` and `fesetround`.
- `parse_zero`, `parse_negative_zero`: the FE_UPWARD/FE_DOWNWARD/FE_TOWARDZERO steps: Rust std has no `fesetround`; the parse
  does not read the FPU rounding mode (`str::parse` is exact). Only the FE_TONEAREST step and the initial bit check are migrated.
- `supplemental` (basictest.cpp:333): needs the library's `data/` files, compiled out unless `FASTFLOAT_SUPPLEMENTAL_TESTS`.
- `leading_zeroes`, `full_multiplication`: library internals, not API.
- `decimal_point_parsing`, `64bit.decimal_point`, `32bit.decimal_point`, json_fmt.cpp: `parse_options` / `from_chars_advanced` not provided.
- `scientific_only`, `test_fixed_only`: `chars_format::scientific/fixed` not provided.
- `32bit.inf`, `32bit.general`, the float half of every random test, `float32_t` block of fixedwidthtest.cpp,
  `exhaustive32.cpp`, `long_exhaustive32.cpp`, `exhaustive32_midpoint.cpp`: `float` width not provided (callers use
  `double`; `f32` goes through `f64`). `exhaustive32_64.cpp` and `long_exhaustive32_64.cpp` are double-path and migrated.
- `example_comma_test.cpp`: `parse_options{chars_format::general, ','}` and `from_chars_advanced` are not provided.
- `fortran.cpp`: a parse test of `chars_format::fortran` through `from_chars_advanced`; neither is provided.
- `basic_test` `char16_t` / `char32_t` repeats of every `verify`: other char types not provided.
- `verify_comptime` / `constexptest` (example_test.cpp:48): constexpr evaluation, no Rust equivalent.
- `fast_int.cpp`: integer `from_chars` of fast_float (we use `from_chars_int`, not fast_float).
- `rcppfastfloat_test.cpp`: needs `FASTFLOAT_ALLOWS_LEADING_PLUS` / `FASTFLOAT_SKIP_WHITE_SPACE` options (the shim rejects `+`).
- Other files (`CMakeLists.txt`, `bloat_analysis`, `build_tests`, `installation_tests`): no parse test.
- `example_test.cpp:many_loop`: kept, but returns the parsed values so `main` can assert them (the original prints only).

## Changes to existing test lines

Changed in this fix round (tests of this unit, written in the first round; no pre-existing test of `fast_float.rs`
or any other file is touched, none removed; `fast_float.rs` gains 4 lines: the `#[cfg(test)] #[path] mod libtests;`
include and one blank line):
- `random_string_tester`: the expected value was `text.parse::<f64>()` (circular with the shim); now `strtod` in the
  thread-local C locale (`CLocaleGuard`, `strtod_from_string`), plus an assertion that it consumed the whole string.
- `ff_random64_roundtrip`: body moved into `random_values(n, digits)` (same loop), called with 16; new
  `ff_long_random64_roundtrip` calls it with 64 (`%.64e`).
- `//|` comments: every block regenerated as a verbatim contiguous upstream range (the former blocks were condensed or
  elided with `...`); cited ranges corrected (e.g. `append_zeros` 637..641, `verify` 698..702, `issue8` 378..402,
  `check_behavior` 404..410, `issue19` 475..483, table 513..587, `powers_of_ten` 588..605, `64bit.general`
  829..891, `many` 8..23, `many_loop` 26..44, `main` 62..80, long_test 14..46, string_test 61..91 and 130..263,
  fixedwidthtest 34..55, RandomEngine 43..87, `build_random_string` 89..131, tester 175..245, random64 11..113,
  powersoffive 84..134); the 76 `//| basictest.cpp:N:` lines keep the upstream indentation after the prefix; the
  block inside `RandomEngine` (`next_ranged_int`) now includes the comment lines 64..68 of the original.
No Rust test code line other than the two listed above was changed.

## Results

`scripts/dev.sh cargo test -p libtransmission --lib shim::fast_float`:
`test result: ok. 26 passed; 0 failed; 0 ignored; 0 measured; 1509 filtered out; finished in 9.63s`
(5 existing shim tests + 21 `ff_*` tests incl. `ff_long_*`; 76 `verify` lines in 64bit.inf/general, 632-entry power table, 923 partow strings).
Compiled first time after fix round 2: no loop N lowered (run is under 30 s). Under ASan expect ~3-5x (about 30-50 s).
`cargo clippy -p libtransmission --lib --tests -- -D warnings`: clean. `cargo fmt --all --check`: clean.
Changed lines in this compile round: none (no compile, clippy or fmt fix was needed).
Callers (`-- utils_test b67_sh_fast_float b67_ut`): `test result: ok. 48 passed; 0 failed`.
No migrated test failed on the shim; no crate swap proposed (the shim passes the library tests for the used path).
