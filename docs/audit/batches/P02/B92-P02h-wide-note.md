# B92 PORT-02h, wide-integer (D-698, D-697)

Shim: `crates/libtransmission/src/shim/wide.rs` (own design). New tests: `shim/wide_libtests.rs`, included from wide.rs by `#[cfg(test)] #[path = "wide_libtests.rs"] mod libtests;` (only change to wide.rs).

## API used by callers
- `peer_mse.rs`: `UintWide<N>` (768-bit key, 160-bit private key), `Default`, `from_u64`/`From<u64>`, `from_hex_str`, `from_be_bytes`/`to_be_bytes` (import_bits/export_bits), `<<=`, `>>=`, `+=` (u8/u32/u64), `& u64`, `as_u8`, `as_u64`, `==`, `my_width2`, `powm`.
- Other users are tests only: `tests/b67_sh_golden.rs`, `tests/phase4_regress.rs` (powm, from_hex_str, from_be_bytes).
- Widths: 768, 160 (caller); 256, 128, 64, 70, 8 (tests).

## Mapping (upstream under upstream/third-party/wide-integer/) to Rust (`shim::wide::libtests::`)
| upstream | Rust test |
|---|---|
| examples/example005_powm.cpp:21-32 (run from test_uintwide_t_examples.cpp:30) | libtest_example005_powm |
| test/test_arithmetic.hpp:954 | libtest_arithmetic_powm_3_4_13 |
| test/test_uintwide_t_edge_cases.cpp:925-946 | libtest_edge_powm_zero_and_one_exponent (loop to fixed values) |
| test/test_uintwide_t_edge_cases.cpp:1010-1021 | libtest_edge_powm_zero_exponent_modulus_one (loop to fixed values) |
| test/test_uintwide_t_edge_cases.cpp:1023-1050 | libtest_edge_powm_two (loop to fixed values, 34/42-digit operands) |
| test/test_uintwide_t_spot_values.cpp:435-451 (issue 266 inc) | libtest_spot_issue_266_inc |
| test/test_uintwide_t_spot_values.cpp:20-73 (issue 429) | libtest_spot_issue_429_import_export |
| test/test_uintwide_t_spot_values.cpp:306-433 (issue 316) | libtest_spot_issue_316_import_export_original / _extended |
| test/test_uintwide_t_spot_values.cpp:770-785 | libtest_spot_shift_111_or_31337 |
| examples/example002_shl_shr.cpp:23-29 | libtest_example002_shl_shr (`<<=`, `>>=`) |
| examples/example001a_div_mod.cpp:28-34, spot_values.cpp:1495-1512 (`a % b`) | libtest_example001a_mod_remainder_is_divisor_minus_one (`powm(a, 1, b)`, uint512) |
| test/test_uintwide_t_spot_values.cpp:1546-1571 (`a % b`) | libtest_spot_uint256_mod (`powm(a, 1, b)`) |
| test/test_uintwide_t_spot_values.cpp:1575-1582 (issue 274) | libtest_spot_issue_274_mod_1_and_7 (`powm(a, 1, 1)`, `powm(a, 1, 7)`) |
| examples/example012_rsa_crypto.cpp:384-435 | libtest_example012_rsa_2048_round_trip (`powm(powm(ch, e, n), d, n)`, UintWide<2048>) |
| test/test_uintwide_t_edge_cases.cpp:1740-1765 | libtest_edge_overshift_unsigned (loop to fixed values) |

Adaptations (inputs and expectations same values; operation spelled as the shim provides it): `++x` as `+= 1u8`, `x + j` as clone then `+= 50u8`; `>` via big-endian bytes; `a % b` as `powm(a, 1, b)` (`a % m == powm(a,1,m)`); `a << n`/`a >> n` as `<<=`/`>>=` on a copy; RSA encrypt/decrypt as `powm`; `<< std::hex` as comparison with the value of the same hex string; the C++ export (significant bytes first, zero padding after) compared after stripping our fixed-width leading zeros and padding; `|` of 2^111 and 31337 as `+=` (no overlapping bits); int512 as uint512 with the decimal expectation given as hex (Python); random loops replaced by one fixed value set with Python expectations.

## Not migrated, with reasons
- edge_cases.cpp:301-416 (test_various_edge_operations): Boost control values, `backend()` access, negative shift counts; no such API in the shim.
- edge_cases.cpp `test_import_bits` (2127), `test_export_bits` (2446): Boost-controlled random loops, chunk-size and lsv-first options the shim lacks (spot cases above cover the msv-first 8-bit path we use).
- edge_cases.cpp:863-1072 sqrt/cbrt/rootk/pow lines: operations not provided.
- edge_cases.cpp:1074-1440 primes, gcd, ostream/to_string, 1439+ isolated cases, 1810 to/from chars: operations not provided (no division, gcd, string output).
- test_arithmetic.hpp:954-971 other powm lines: overload and expression-template variants of the same call, int/uint mixes; the shim has one signature (first form migrated).
- test_arithmetic.hpp rest, boost_backend*.cpp, float_convert, int_convert, n_binary_ops*, n_base*: Boost.Multiprecision comparison, random-driven, signed types or conversions not provided.
- spot_values.cpp:649-675 (pow 0/1/2), 676-700 octal, 627 bad string input, 96-300 issues 342/339/145/362: `pow`, octal, string parse errors, signed types, subtraction/modInverse not provided.
- xtra_from_issue_335.cpp: decimal ostream of uint256 max; no decimal output in the shim.
- spot_values.cpp:453-470 (issue 266 dec): `--` not provided.
- fuzzing/test_fuzzing_powm.cpp: libFuzzer compare against Boost.

## Not migrated, added after review 1 (one line each)
- examples other than 002, 001a, 005, 012: 000, 000a, 001 (mul), 003, 003a, 004, 005a (pow/mul), 006, 007, 008, 008a, 009*, 010/011 (sub/mul/div on uint48/uint24), 013, 014: operations not provided (mul, pow, sub, div, sqrt, string output) or no shim-API content; run from test_uintwide_t_examples.cpp:22-45.
- example001a / spot_values 1495-1512, 1546-1571: the quotient `a / b` and `a * b` lines: no `/`, no public `*` in the shim.
- example012: `is_prime`, `n == p * q`, `rsa.get_d()` key generation: no primality, no `*`, no modInverse in the shim.
- edge_cases.cpp:1766-1800 (overshift, signed) and 1590-1625 (negative shift counts): signed types and negative shift counts not provided.
- spot_values.cpp:472-553 (issue 234 conversions), 600-623 and 1256-1300 (PR 130, signed limits), 792-873 (issue 234: uint80 conversions, `*=`, `/`, signed `|`), 1468-1493 (issue 63: signed 320, long long): signed types, conversions, `*=`, `/` not provided.
- spot_values.cpp:875-900 (lcm), 1310-1356 (lcm/gcd): lcm/gcd not provided.
- spot_values.cpp:904-1056 (issues 186/181), 1058-1092 (issue 90), 1094-1122 (issue 145): construction and conversion rules, decimal strings, digit separators, negative values; the shim parses hex only.
- spot_values.cpp:1125-1254 (issue 154): `numeric_limits` not provided.
- spot_values.cpp:1358-1466 (issues 111/108): signed types and decimal ostream not provided.
- edge_cases.cpp:680-861 (test_ops_n_half_by_n_half): Boost/half-type comparisons; the `>>` loops at 779-805 compare two widths of the shim's own type with random inputs (self-comparison, no fixed expectation).
- edge_cases.cpp:2636-2780: backend/container types not provided.

## Counts
16 new tests migrated (10 first round, 6 after review 1); existing 4 shim tests plus 16 new.

## Test output
`scripts/dev.sh`-equivalent Linux container (dev image): `cargo test -p libtransmission --lib shim::wide`: `test result: ok. 20 passed; 0 failed` (round 2, commit 4afefaa7: 4 existing + 16 migrated; clippy and fmt clean). `cargo test -p libtransmission --lib -- handshake peer_mse`: `test result: ok. 25 passed; 0 failed`. No migrated test failed on the shim.

## Swap
No crate swap proposed; the shim is small and its tests pass. (A `num-bigint` swap would also do the whole job, but it is Cargo.lock work, held by another track.)

## Changed existing test lines
None in the first round. After review 1 and review 2:
Formatting only (`cargo fmt`, whitespace/line wrapping of existing statements in wide_libtests.rs; no value, input or expectation changed), plus the `//|` comment lines of libtest_edge_powm_zero_and_one_exponent and libtest_spot_issue_429_import_export made verbatim (comments, review finding 6).
