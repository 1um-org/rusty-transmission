//! Library-required values for the `<random>` paths we use (PORT-02h, D-698).
//! No libstdc++/libc++ testsuite source is present on this machine; the source of each test is the
//! C++ standard paragraph text, quoted as `//|` lines.

use super::*;

//| [rand.predef] (C++ standard, [rand.predef]/1, mt19937):
//|   using mt19937 = mersenne_twister_engine<uint_fast32_t, 32, 624, 397, 31,
//|       0x9908b0df, 11, 0xffffffff, 7, 0x9d2c5680, 15, 0xefc60000, 18, 1812433253>;
//|   Required behavior: The 10000th consecutive invocation of a default-constructed object of type
//|   mt19937 shall produce the value 4123659995.
// default-constructed mt19937 uses default_seed = 5489u ([rand.eng.mers]).
#[test]
fn rand_predef_mt19937_10000th_value() {
    let mut g = std_mt19937::new(5489);
    let mut x: u32 = 0;
    for _ in 0..10000 {
        x = g.operator_call();
    }
    assert_eq!(x, 4123659995u32);
}
