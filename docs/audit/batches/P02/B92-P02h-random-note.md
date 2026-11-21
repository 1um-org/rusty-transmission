# B92 PORT-02h: shim::random (D-698, D-697)

## API used
- Provided by `crates/libtransmission/src/shim/random.rs`: `std_random_device` (reads /dev/urandom), `std_mt19937` (mersenne_twister_engine, only this engine), `std_uniform_int_distribution_ull` (uniform_int_distribution<unsigned long long> over mt19937, two draws high first), `uniform_int_below<T,W>` (uniform_int_distribution<T>(0, n-1) for u8/u16/u32/u64/usize), `shuffle` (std::shuffle over `tr_urbg<usize>`).
- Callers: `crypto_utils.rs` (tr_rand_int, tr_salt_shaker slice generator: mt19937 + random_device + ull distribution + uniform_int_below), `bandwidth.rs:912` and `peer_mgr.rs:6469` (shim::shuffle), `tests/b67_sh_golden.rs` (mt19937).
- Not provided and not used: mt19937_64, minstd_rand0/minstd_rand, ranlux*, other distributions.
- Followed implementation: libstdc++ 14 (`bits/uniform_int_dist.h`; DEVIATIONS crypto_utils.002/.003, shim.random.001; existing test values generated with g++ 14).

## Sources found
- No libstdc++ or libc++ testsuite source on this machine (searched /opt/homebrew, /usr/local, Xcode CLT and SDKs, OrbStack Linux images: only headers, e.g. `usr/include/c++/14/bits/uniform_int_dist.h`, libc++ `v1/__random/`). `grep` for 4123659995 over those trees and `upstream/`: no hit. gonum (Go) has mt19937 tests, not the C++ library and not used.
- So the source of the migrated test is the C++ standard text [rand.predef], quoted as `//|` lines.

## Mapping
| source | Rust test |
|---|---|
| [rand.predef] mt19937: 10000th output of default-constructed object is 4123659995 | `shim::random::libtests::rand_predef_mt19937_10000th_value` |

## Not migrated
- mt19937_64, minstd_rand0, minstd_rand, ranlux24 etc.: not provided by our shim.
- uniform_int_distribution values, std::shuffle: implementation-defined (standard fixes no outputs); no testsuite source here; the existing `matches_libstdcxx` test keeps the g++ 14 reference values.
- random_device: nondeterministic.

## Counts and changes
- Test output: `test result: ok. 2 passed; 0 failed` (shim::random: 1 existing + 1 new). Existing tests: 1, unchanged. Changed existing test lines: none. random.rs change: the 3 include lines (+ blank) only.
