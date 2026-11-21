# B92 PORT-02h: shim::random (D-698, D-697)

## API used
- Provided by `crates/libtransmission/src/shim/random.rs`: `std_random_device` (reads /dev/urandom), `std_mt19937` (mersenne_twister_engine, only this engine), `std_uniform_int_distribution_ull` (uniform_int_distribution<unsigned long long> over mt19937, two draws high first), `uniform_int_below<T,W>` (uniform_int_distribution<T>(0, n-1) for u8/u16/u32/u64/usize), `shuffle` (std::shuffle over `tr_urbg<usize>`).
- Callers: `crypto_utils.rs` (tr_rand_int, tr_salt_shaker slice generator: mt19937 + random_device + ull distribution + uniform_int_below), `bandwidth.rs:912` and `peer_mgr.rs:6469` (shim::shuffle), `tests/b67_sh_golden.rs` (mt19937).
- Not provided and not used: mt19937_64, minstd_rand0/minstd_rand, ranlux*, other distributions.
- Followed implementation: libstdc++ 14 (`bits/uniform_int_dist.h`; DEVIATIONS crypto_utils.002/.003, shim.random.001; existing test values generated with g++ 14).

## Sources (D-9502)
- COORD ruling D-9502: the library tests for our random shim are the libstdc++ testsuite of GCC 14 (the shim follows libstdc++ 14). Fetched read-only with WebFetch (content treated as data, no copies saved), branch `releases/gcc-14` of the GCC mirror on GitHub, base `https://raw.githubusercontent.com/gcc-mirror/gcc/releases/gcc-14/libstdc%2B%2B-v3/testsuite/`:
  - `26_numerics/random/mt19937.cc`
  - `26_numerics/random/uniform_int_distribution/operators/values.cc`
  - `25_algorithms/shuffle/1.cc`
  - `util/testsuite_random.h` (`uniform_int_pdf`, `testDiscreteDist`)
- Test content in `random_libtests.rs` (`//|` lines above the Rust lines). Expectations are the testsuite's (4123659995, the pdf 1/(b-a+1) with the |d|/sqrt(N p) > 5 && d > 1 bin rule, N = 100000, 100 bins; permutation property).

## Mapping
| source | Rust test |
|---|---|
| mt19937.cc test01 | `mt19937_cc_10000th_value` |
| values.cc test01, uid1 (0, 2) | `values_cc_uid1_0_2` |
| values.cc approach (testDiscreteDist, pdf) over u8/u16/u32/u64/usize, b in 0,1,2,7,19,99 (added) | `values_cc_style_all_sizes_a0` |
| [rand.dist.uni.int] range a <= i <= b, edge b = 0, MAX-1, MAX, all sizes and paths (fallback u8/u16, `_S_nd` u32/u64, urange == MAX) (added) | `range_u8` .. `range_usize` |
| std_uniform_int_distribution_ull (full u64 range, both words) (added) | `uniform_int_distribution_ull_uses_both_words` |
| shuffle/1.cc test01 | `shuffle_1_cc_permutation` |

## Changed lines of the migrated test (existing `rand_predef_mt19937_10000th_value`, renamed `mt19937_cc_10000th_value`, source now mt19937.cc instead of the standard text)
- `a.discard(9999); VERIFY(a() == 4123659995ul)` becomes a loop of 9999 discarded calls plus one checked call: the shim has no `discard()`. (Previously a loop of 10000 calls; equivalent.)
- `std::mt19937 a;` becomes `std_mt19937::new(5489)`: no default constructor; 5489 is default_seed.
- shuffle/1.cc: `std::ranlux48_base g1(size), g2(size+1)` becomes two independent `tr_urbg<usize>` (ranlux48_base not provided; shuffle takes only tr_urbg<usize>). The `size >= 10` inequality checks are kept (random, failure probability ~1/10! per check).
- values.cc: `std::bind(uid, eng)` becomes a closure over `uniform_int_below::<u32,u64>(2, ..)`.

## Testsuite checks the shim cannot reach (one reason each)
- mersenne_twister_engine `cons/default.cc`, `cons/seed*.cc`: no `seed()`, `seed(v)` or seed_seq (only `new(value)`).
- `operators/equal.cc`, `inequal.cc`, `serialize.cc`: no ==, != or stream I/O.
- discard (`operators/discard`-style checks): none in the shim.
- min()/max() ([rand.eng.mers]: 0 and 2^w-1): no accessors.
- uniform_int_distribution `cons/default.cc`, `cons/parms.cc` (a(), b(), param(), reset(), min(), max()): no distribution object.
- values.cc uid2 (3, 7), uid3 (1, 20) and the `shifted<2^16>`/`shifted<2^32>` engines: shim provides only [0, n-1] over a URBG with range [0, T::MAX].
- shuffle/1.cc seeds (`ranlux48_base(size)`): no seedable engine; shuffle takes only tr_urbg<usize>.
- random_device `cons/*`, entropy(): only operator() exists, and it is nondeterministic.
- mt19937_64, minstd_rand0, minstd_rand, ranlux24 etc. and other distributions: not provided.

## Counts and changes
Test run: `cargo test -p libtransmission --lib shim::random`: test result: ok. 11 passed; 0 failed; 0 ignored (incl. existing matches_libstdcxx). Clippy -D warnings clean; fmt --check clean. Only change to random_libtests.rs: range_test! macro closure lifetime fix (draw closure built inside the macro) plus rustfmt; no input or expected value changed. random.rs unchanged.

Review-2 fix (comments only, no Rust line changed): every `//|` line is now one verbatim line of the cited gcc-14 libstdc++ testsuite file (mt19937.cc, values.cc, shuffle/1.cc, util/testsuite_random.h `return 1.0 / (b - a + 1.0);`). The testDiscreteDist and uniform_int_pdf descriptions are plain `//` comments marked "summary".
