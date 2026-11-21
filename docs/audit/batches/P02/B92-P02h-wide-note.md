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

Adaptations (inputs and expectations same values; operation spelled as the shim provides it): `++x` as `+= 1u8`, `x + j` as clone then `+= 50u8`; `>` via big-endian bytes; `<< std::hex` as comparison with the value of the same hex string; the C++ export (significant bytes first, zero padding after) compared after stripping our fixed-width leading zeros and padding; `|` of 2^111 and 31337 as `+=` (no overlapping bits); int512 as uint512 with the decimal expectation given as hex (Python); random loops replaced by one fixed value set with Python expectations.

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

## Counts
10 new tests migrated, 9 upstream test entries mapped (some map to several Rust tests); existing 4 shim tests plus 10 new.

## Test output
`scripts/dev.sh`-equivalent Linux container (dev image): `cargo test -p libtransmission --lib shim::wide`: `test result: ok. 14 passed; 0 failed`. `cargo test -p libtransmission --lib -- handshake peer_mse`: `test result: ok. 25 passed; 0 failed`. No migrated test failed on the shim.

## Changed existing test lines
None.

## Swap
No crate swap proposed; the shim is small and its tests pass. (A `num-bigint` swap would also do the whole job, but it is Cargo.lock work, held by another track.)
