# B92 / PORT-02h, sub-item fast_float: library tests migrated (D-698, D-697)

Unit: the own-design shim `crates/libtransmission/src/shim/fast_float.rs` (replaces the C++ library
`upstream/third-party/fast_float`). The library's own tests for the API we use are migrated to Rust in
`crates/libtransmission/src/shim/fast_float_libtests.rs`, included from `fast_float.rs` by
`#[cfg(test)] #[path = "fast_float_libtests.rs"] mod libtests;` (the only change to `fast_float.rs`).
Each migrated test carries the original C++ lines as `//|` comments with `file:line`; inputs, expected values and
expected error codes are those of the original.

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
| basictest.cpp:811 `64bit.inf` (15 `verify` lines) | `ff_basictest_64bit_inf` |
| basictest.cpp:829 `64bit.general` (61 `verify` lines) | `ff_basictest_64bit_general` |
| example_test.cpp:8 `many`, :27 `many_loop`, :57 `main` | `ff_example_test_main` |
| long_test.cpp `test<double>` | `ff_long_test_double` |
| string_test.cpp:60 `test<double>` | `ff_string_test_double` |
| string_test.cpp:101 `partow_test<double>` (all strings of the list) | `ff_string_test_partow_double` |
| fixedwidthtest.cpp:36 float64 block | `ff_fixedwidthtest_float64` |
| random_string.cpp `tester` (double part) | `ff_random_string_double` |
| short_random_string.cpp `tester` (double part) | `ff_short_random_string_double` |
| random64.cpp / long_random64.cpp `random_values` | `ff_random64_roundtrip` |
| powersoffive_hardround.cpp `tester` | `ff_powersoffive_hardround_double` |

Expected values written as C++ hex floats (`0x1.92bb20990715fp+328`) are `f64::from_bits(...)` of the same value
(Rust has no hex float literal; the original token stays in the `//|` line above). Other expected values are the same
decimal tokens. The harness check of basictest.cpp (`ec`, `ptr == end`, sign, NaN, value) is `verify`.

## Handling of exhaustive / random tests

- Exhaustive (`exhaustive32*.cpp`, `long_exhaustive32*.cpp`): all 2^32 `float` bit patterns, width 32: not migrated.
- Random with strtod oracle (`random_string.cpp`, `short_random_string.cpp`): the C++ generator (wyhash `RandomEngine`,
  `build_random_string`) is ported 1:1, same seed 1234344, `double` half only; bounded to 300,000 strings each (original
  100,000,000). Oracle: `str::parse::<f64>` instead of `strtod_l` (strtod depends on the process locale for `.`,
  and other tests switch locale). The shim itself uses `str::parse` for the value, so this checks the grammar, `ptr` and
  error codes more than the rounding; the rounding is covered by the fixed-value tests and by the strtod oracle in
  `partow` and `powersoffive`.
- `random64.cpp`/`long_random64.cpp` (round trip of random bit patterns): bounded to N = 2^20 (original 2^32; the seed is N,
  as in the original). The text is Rust `{:.16e}` (C `%.16e`: exponent `e-05`; Rust: `e-5`).
- `powersoffive_hardround.cpp`: all 10 x 10,000 values as in the original, oracle `libc::strtod` (strings without `.`,
  locale safe; one `unsafe` call in test code, with a SAFETY comment). `std::mt19937` seeded by `std::random_device` is
  replaced by the wyhash engine with a fixed seed (the original is not reproducible); `dis(gen)` by
  `low + next() % (threshold - low + 1)`.
- `partow_test<double>`: oracle `libc::strtod` (strings without `.`).

## Not migrated, with reason

- basictest.cpp `system_info`: prints build defines, no assertion.
- `rounds_to_nearest`: tests the library internal `detail::rounds_to_nearest()` and `fesetround`.
- `parse_zero`, `parse_negative_zero`: the FE_UPWARD/FE_DOWNWARD/FE_TOWARDZERO steps: Rust std has no `fesetround`; the parse
  does not read the FPU rounding mode (`str::parse` is exact). Only the FE_TONEAREST step and the initial bit check are migrated.
- `supplemental` (basictest.cpp:333): needs the library's `data/` files, compiled out unless `FASTFLOAT_SUPPLEMENTAL_TESTS`.
- `leading_zeroes`, `full_multiplication`: library internals, not API.
- `decimal_point_parsing`, `64bit.decimal_point`, `32bit.decimal_point`, json_fmt.cpp: `parse_options` / `from_chars_advanced` not provided.
- `scientific_only`, `test_fixed_only`: `chars_format::scientific/fixed` not provided.
- `32bit.inf`, `32bit.general`, the float half of every random test, `float32_t` block of fixedwidthtest.cpp, exhaustive32*:
  `float` width not provided (callers use `double`; `f32` goes through `f64`).
- `basic_test` `char16_t` / `char32_t` repeats of every `verify`: other char types not provided.
- `verify_comptime` / `constexptest` (example_test.cpp:48): constexpr evaluation, no Rust equivalent.
- `fast_int.cpp`: integer `from_chars` of fast_float (we use `from_chars_int`, not fast_float).
- `rcppfastfloat_test.cpp`: needs `FASTFLOAT_ALLOWS_LEADING_PLUS` / `FASTFLOAT_SKIP_WHITE_SPACE` options (the shim rejects `+`).
- Other files (`CMakeLists.txt`, `bloat_analysis`, `build_tests`, `installation_tests`, `fortran.cpp`): no parse test.
- `example_test.cpp:many_loop`: kept, but returns the parsed values so `main` can assert them (the original prints only).

## Changes to existing test lines

None. `fast_float.rs` gains 3 lines (the `#[cfg(test)] #[path] mod libtests;` include). No existing test removed or edited.

## Results

`scripts/dev.sh cargo test -p libtransmission --lib shim::fast_float`:
`test result: ok. 23 passed; 0 failed; 0 ignored; 0 measured; 1509 filtered out; finished in 2.20s`
(5 existing shim tests + 18 new `ff_*` tests; 76 `verify` lines in 64bit.inf/general, 632-entry power table, 923 partow strings).
Callers (`-- utils_test b67_sh_fast_float b67_ut`): `test result: ok. 48 passed; 0 failed`.
No migrated test failed on the shim; no crate swap proposed (the shim passes the library tests for the used path).
