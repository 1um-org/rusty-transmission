# B92 PORT-02h fmt: library tests for the paths of `shim/fmt.rs` (D-697, D-698)

Own design replacing {fmt} (scout.md "Own design, not a 1:1 port"). Tests: `crates/libtransmission/src/shim/fmt_libtests.rs`, included from `fmt.rs` by `#[cfg(test)] #[path = "fmt_libtests.rs"] mod libtests;` (the only change to fmt.rs). Test fns are prefixed `lib_` (names such as `format_to_n` clash with the imported shim fns). Original C++ lines are `//|` comments with upstream file:line; inputs and expected strings are unchanged except the C++ literal suffixes mapped to Rust types (`42ul` to `42u64`, `-42.0l` to `-42.0f64`, `042` to `0o42`).

## API of the shim and its callers
| shim fn | fmt feature | callers |
|---|---|---|
| `fmt_runtime` (+ `FmtArg`) | `fmt::format(fmt::runtime(s), fmt::arg(..))`: `{name}`, `{}`, `{N}`, `{{ }}`, fill/align/0/width/.precision (type letters ignored) | daemon.rs (20), announcer*, port_forwarding*, rpc_server, create.rs, remote.rs, show.rs, torrent.rs ...; callers use only `{name}` without spec |
| `fmt_float` | `{}` on a double | announcer.rs:2269 |
| `fmt_fixed`, `fmt_locale_float` | `{:.Nf}`, `{:.NLf}` | utils.rs (tr_strpercent, size/speed), tests |
| `fmt_locale_int` | `{:L}` on an integer | create.rs (file_count, piece_count) |
| `fmt_alt_octal` | `{:#o}`, `{:#03o}` | variant/permissions (tr_variant of file mode) |
| `fmt_strftime[_gmt][_checked]` | chrono `{:%...}` of a time_t (localtime / gmtime) | utils.rs (`%a %b %d %T %Y`), log.rs (`%FT%R:`, `%S`, `%z`), web/rpc headers |
| `format_to_n` | `fmt::format_to_n` | utils.rs |
No `std::locale` facets, no `fmt::print`, no ostream, no color, no ranges, no `fmt::join`, no compile-time strings are provided.

## Mapping (upstream test to Rust test; all in fmt_libtests.rs)
format-test.cc: escape 544 -> lib_escape; unmatched_braces 559 (the `}` case) -> lib_unmatched_braces_close; no_args 568 -> lib_no_args; args_in_different_positions 570 -> same name; arg_errors 580 (`{0}`) -> lib_arg_errors_index_not_found (ignored, see below); display_width_precision 605 -> same (ignored); named_arg 635 (lines without nested/duplicate/mode-switch) -> lib_named_arg; auto_arg_index 664 -> lib_auto_arg_index and lib_auto_arg_index_not_found (ignored); empty_specs 681; left_align 683, right_align 700, center_align 717, fill 734 (without `{<` errors and `\x80`); zero_flag 883 (ignored); zero_flag_and_align 904 (ignored); width 915 -> lib_width and lib_width_display_columns (ignored); utf8_precision 1205; hash_flag 832 -> lib_hash_flag_plain and lib_hash_flag_alt_octal (`{:#o}` via fmt_alt_octal); format_bool 1298; format_short 1310; format_dec 1360; format_int_locale 1480 (fmt_locale_int); format_float 1484 (second line, fmt_fixed); format_double 1489 (lines for `{}`, `{:}`, `{:f}`, `{:F}` via fmt_float / fmt_fixed); precision_rounding 1554 (fmt_fixed/fmt_float); prettify_float 1574 (double lines, fmt_float); format_nan 1589 -> lib_format_nan_plain, lib_format_nan_width (ignored); format_infinity 1610 -> lib_format_infinity_plain, lib_format_infinity_width; format_char 1651 (`{0}`, `{0:c}` on a char, `{}` of newline); format_unsigned_char 1675; format_cstring 1680 (non-null lines); format_string 1738 (first line); format_to_n 2217 (all lines, `{:s}` written as `{}` in `format_args!`).
chrono-test.cc: `test_time` 262 (called by TEST(chrono_test, tm) 348 with `fmt::gmtime(290088000)`): all 55 `{:%X}` lines -> lib_chrono_test_tm_test_time via `fmt_strftime_gmt(spec, 290088000)`.
Counts: 39 Rust tests added (32 pass, 7 `#[ignore]`d), 364 `//|` lines.

## Scanned, not migrated (reason per group)
Scanned: all 138 TEST() blocks of format-test.cc (list by `grep -n '^TEST' format-test.cc`), all 45 of base-test.cc, all of chrono-test.cc.
- format-test.cc uint128_test, float_test, util_test, memory_buffer_test (57-534), digits2_alignment, exception_from_lib: fmt internals (buffers, allocators, bit_cast, format_system_error): not provided.
- unmatched_braces (`{`, `{0{}`), arg_errors (other lines), many_args (20+ args, packed-args limits), fill errors, width/precision overflow errors ("number is too big"; a 2147483648 width would allocate 2 GiB in the shim), precision (error lines, `.2` on ints): messages and checks of invalid format strings are not provided (shim panics with its own text; callers pass literals).
- named_arg: nested `{:{width}}`, `{:.{precision}}`, manual/automatic mode switch and duplicate-name errors; auto_arg_index (nested `{:.{}}` and mode-switch errors): not provided. runtime_width, runtime_precision, named_arg_udl, unpacked_args, compile_time_string: nested/dynamic specs or C++ only.
- left/right/center_align, fill, width lines with `o`/`x` types, pointers (`void*`), `{:6c}` on int, `{:#6}`: type letters and pointers are not provided (type letters are ignored).
- plus_sign, minus_sign, space_sign, hash_flag (b, x, B, X, float `#`), format_bin/hex/oct, debug_presentation (`?`), format_int, precision (floats: g/e/a, general `{:.3}`), format_double (`g`, `e`, `a`, `{:L}` shortest), format_long_double, large_precision: sign flags, radix types, debug and float presentation types are not provided (only `f` fixed via fmt_fixed).
- format_float/prettify_float `float` (f32) lines: fmt_float is f64 only (shortest f32 digits differ).
- format_nan/infinity lines with `+`, space, `F`, `0`: sign flag and case types not provided.
- format_pointer, write_uintptr_fallback, format_volatile_char, format_enum_class, format_cstring null pointer, format_string `?`/`x`, string_view tests, custom/formatter tests (format_custom, format_to_custom, nested_formatter, adl, format_as, strong_enum, formatter_*), ustring, xchar: C++ type system, not provided.
- format_examples, print, big_print, locking_formatter, variadic, bytes, group_digits_view, format_message_example, to_string, output_iterators, fill_via_appender, formatted_size, format_to*, vformat_to, char_traits_not_ambiguous, back_insert_slicing, writer, invalid_glibc_buffer, bitint, format_int_test, test_formatters_enabled: output sinks and C++ API (format_int, fmt::print, iterators); the shim has only `format_to_n` (migrated).
- format_facet, format_facet_separator, format_facet_grouping, format_locale, format_named_arg_with_locale, format_int_locale beyond `1234`: custom `std::locale` facets; the shim reads the process locale (`localeconv`), the existing `grouping_logic` test covers grouping.
- base-test.cc (all TEST blocks, e.g. format_args, string_arg, constexpr_parse_*, is_formattable, format_to, format_byte): fmt::detail internals, buffer classes, concepts: not provided.
- chrono-test.cc other than test_time: durations, time_points, weekday, year_month_day, locale, glibc_extensions, out_of_range, `fmt::gmtime` itself: only the `std::tm` strftime path is provided; format_tm / format_tm_past / format_tm_future / tm_align need a `std::tm` input or `{:30%..}` padding (fmt_strftime takes a time_t, no padding); the `%z`/`%Z` lines of TEST(tm) need a hand-set tm_gmtoff/tm_zone; `{}` default of a tm is not provided.
- args-test, assert-test, color-test, compile-*, enforce-checks, format-impl-test, gtest-extra*, header-only, module, no-builtin-types, noexcept, os-test, ostream-test, perf-sanity, posix-mock, printf-test, ranges*, scan-test, std-test, unicode-test, xchar-test: not provided (dynamic arg stores, color, os/ostream/printf/ranges/std types, scan).

## Failing on the shim (kept as `#[ignore]` with reason; need BUG numbers; test not changed, shim not fixed)
1. lib_arg_errors_index_not_found (format-test.cc:580 `{0}`) and lib_auto_arg_index_not_found (:664 `{}`): no argument; shim panics `argument index out of range`, fmt says `argument not found`.
2. lib_display_width_precision (:605) `{:.5}` of three cats: shim counts chars (gives all three), fmt counts display columns (two cats).
3. lib_width_display_columns (:915 `{:*^6}` of the clown emoji, `{:*^8}` of CJK): shim width counts chars, fmt counts columns. (`{:*^5}` is also affected.)
4. lib_zero_flag (:883 `{0:05}` of -42): shim gives `00-42`, fmt `-0042` (zero fill before the sign; also -42.0 `{0:07}`).
5. lib_zero_flag_and_align (:904 `{:<05}` of 42): shim gives `42000`, fmt `42   ` (with an explicit align the 0 must be ignored).
6. lib_format_nan_width (:1589 `{:<7}` of NaN): fmt_runtime prints the argument with Rust Display, `NaN    ` instead of `nan    `. (inf is fine.)
Callers use none of these paths (their specs are `{name}` only), so the production impact is nil today; fmt_runtime falls short of the documented spec grammar. A swap onto a crate that does the whole job is not proposed: callers need `{name}` runtime formats of `&[u8]` with bescape, which no crate gives.

## Result and changes
`scripts/dev.sh cargo test -p libtransmission --lib shim::fmt`: `test result: ok. 46 passed; 0 failed; 7 ignored` (14 existing + 32 new pass; 7 new ignored; `-- --ignored` gives 7 failed + 1 passed for the 8 ignored at that time, infinity then un-ignored).
Changed existing test lines: none. fmt.rs: 4 lines added (the `mod libtests` include).
