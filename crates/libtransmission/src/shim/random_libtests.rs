//! Library tests for the `<random>` paths we use (PORT-02h, D-698, D-9502).
//! Source: the libstdc++ testsuite of GCC 14 (the shim follows libstdc++ 14), fetched read-only from
//! https://raw.githubusercontent.com/gcc-mirror/gcc/releases/gcc-14/libstdc%2B%2B-v3/testsuite/ (branch releases/gcc-14):
//! 26_numerics/random/mt19937.cc, 26_numerics/random/uniform_int_distribution/operators/values.cc,
//! 25_algorithms/shuffle/1.cc, util/testsuite_random.h. Tests are in the testsuite order, the testsuite lines as `//|`.

use super::*;

// 26_numerics/random/mt19937.cc, test01 (the 10000th invocation of a default-constructed mt19937 produces 4123659995):
//| // 26.4.5 Engines and egine adaptors with predefined parameters [rand.predef]
//| // 26.4.5 [3]
//|   std::mt19937 a;
// default-constructed mt19937 uses default_seed = 5489u ([rand.eng.mers]).
// [changed from the testsuite: the shim has no discard(); a loop of 9999 calls stands in]
//|   a.discard(9999);
#[test]
fn mt19937_cc_10000th_value() {
    let mut a = std_mt19937::new(5489);
    for _ in 0..9999 {
        a.operator_call();
    }
    //|   VERIFY( a() == 4123659995ul );
    assert_eq!(a.operator_call(), 4123659995u32);
}

// ---- testsuite_random.h helpers ----
// summary of util/testsuite_random.h uniform_int_pdf: 0.0 outside [a, b] (and for k < 0), else the last line:
//|       return 1.0 / (b - a + 1.0);
fn uniform_int_pdf(k: i64, a: i64, b: i64) -> f64 {
    if k < 0 || k < a || k > b {
        return 0.0;
    }
    1.0 / ((b - a + 1) as f64)
}

// summary of util/testsuite_random.h testDiscreteDist<BINS = 100, N = 100000>(f, pdf): count[f()] over N draws in
// bins [0, BINS); per bin d = |count - N * p|; p != 0: fail if s = d / sqrt(N * p) > 5 && d > 1; p == 0: fail if count != 0.
fn test_discrete_dist(mut f: impl FnMut() -> usize, pdf: impl Fn(i64) -> f64) {
    const BINS: usize = 100;
    const N: usize = 100000;
    let mut count = [0usize; BINS];
    for _ in 0..N {
        let r = f();
        if r < BINS {
            count[r] += 1;
        }
    }
    for i in 0..BINS {
        let p = pdf(i as i64);
        let status_i;
        if p == 0.0 {
            status_i = count[i] != 0;
        } else {
            let d = (count[i] as f64 - N as f64 * p).abs();
            let s = d / (N as f64 * p).sqrt();
            status_i = (s > 5.0) && (d > 1.0);
        }
        assert!(!status_i, "bin {i}: count {} p {p}", count[i]);
    }
}

// 26_numerics/random/uniform_int_distribution/operators/values.cc, test01 (the a == 0 case):
//|   std::mt19937 eng;
//|   std::uniform_int_distribution<> uid1(0, 2);
//|   auto buid1 = std::bind(uid1, eng);
//|   testDiscreteDist<ARGS>(buid1, [](int n) { return uniform_int_pdf(n, 0, 2); } );
// [uniform_int_distribution<int>(0, 2) over mt19937: urange 2, URBG range 2^32-1, the u32 `_S_nd` path]
#[test]
fn values_cc_uid1_0_2() {
    let mut eng = std_mt19937::new(5489);
    test_discrete_dist(
        || uniform_int_below::<u32, u64>(2, || eng.operator_call()) as usize,
        |n| uniform_int_pdf(n, 0, 2),
    );
}

// values.cc, a != 0 cases: not reachable, the shim provides only [0, n-1]:
//|   std::uniform_int_distribution<> uid2(3, 7);
//|   auto buid2 = std::bind(uid2, eng);
//|   testDiscreteDist<ARGS>(buid2, [](int n) { return uniform_int_pdf(n, 3, 7); } );
//|   std::uniform_int_distribution<> uid3(1, 20);
//|   auto buid3 = std::bind(uid3, eng);
//|   testDiscreteDist<ARGS>(buid3, [](int n) { return uniform_int_pdf(n, 1, 20); } );
//|   shifted<(std::uint64_t(1) << 16)> s16e;
//|   auto buid4 = std::bind(uid3, s16e);
//|   testDiscreteDist<ARGS>(buid4, [](int n) { return uniform_int_pdf(n, 1, 20); } );
//|   shifted<(std::uint64_t(1) << 32)> s32e;
//|   auto buid5 = std::bind(uid3, s32e);
//|   testDiscreteDist<ARGS>(buid5, [](int n) { return uniform_int_pdf(n, 1, 20); } );
// (uid3 over `shifted<1<<16>` / `shifted<1<<32>` engines: the shim takes only a URBG whose range is [0, T::MAX].)

// Same check, same testDiscreteDist, over every integer size and code path of uniform_int_below
// (values.cc only reaches u32; the pdf is the standard's 1/(b-a+1), [rand.dist.uni.int]), a == 0.
#[test]
fn values_cc_style_all_sizes_a0() {
    for b in [0u32, 1, 2, 7, 19, 99] {
        let mut eng = std_mt19937::new(5489);
        test_discrete_dist(
            || uniform_int_below::<u8, u16>(b as u8, || eng.operator_call() as u8) as usize,
            |n| uniform_int_pdf(n, 0, b as i64),
        );
        let mut eng = std_mt19937::new(5489);
        test_discrete_dist(
            || uniform_int_below::<u16, u32>(b as u16, || eng.operator_call() as u16) as usize,
            |n| uniform_int_pdf(n, 0, b as i64),
        );
        let mut eng = std_mt19937::new(5489);
        test_discrete_dist(
            || uniform_int_below::<u32, u64>(b, || eng.operator_call()) as usize,
            |n| uniform_int_pdf(n, 0, b as i64),
        );
        let mut eng = std_mt19937::new(5489);
        test_discrete_dist(
            || {
                uniform_int_below::<u64, u128>(b as u64, || {
                    std_uniform_int_distribution_ull(&mut eng)
                }) as usize
            },
            |n| uniform_int_pdf(n, 0, b as i64),
        );
        let mut eng = std_mt19937::new(5489);
        test_discrete_dist(
            || {
                uniform_int_below::<usize, u128>(b as usize, || {
                    std_uniform_int_distribution_ull(&mut eng) as usize
                }) as usize
            },
            |n| uniform_int_pdf(n, 0, b as i64),
        );
    }
}

// [rand.dist.uni.int]/1: the distribution produces integers i, a <= i <= b. Edge cases b = 0, b = MAX - 1
// and b = MAX (the `urange == T::MAX` path), every integer size; not in values.cc.
macro_rules! range_test {
    ($name:ident, $T:ty, $W:ty, $draw:expr) => {
        #[test]
        fn $name() {
            let mut eng = std_mt19937::new(5489);
            let mut draw = || ($draw)(&mut eng);
            let max = <$T>::MAX;
            for b in [0 as $T, 1, 2, 3, 100 as $T, max / 2, max - 1, max] {
                let mut seen_hi = false;
                for _ in 0..5000 {
                    let v = uniform_int_below::<$T, $W>(b, &mut draw);
                    assert!(v <= b, "b={b} v={v}");
                    if b > 0 && v > b / 2 {
                        seen_hi = true;
                    }
                }
                if b > 0 {
                    assert!(seen_hi, "b={b}: upper half never drawn");
                }
                if b == 0 {
                    assert_eq!(uniform_int_below::<$T, $W>(0, &mut draw), 0);
                }
            }
        }
    };
}
range_test!(range_u8, u8, u16, |e: &mut std_mt19937| e.operator_call()
    as u8);
range_test!(range_u16, u16, u32, |e: &mut std_mt19937| e.operator_call()
    as u16);
range_test!(range_u32, u32, u64, |e: &mut std_mt19937| e.operator_call());
range_test!(range_u64, u64, u128, |e: &mut std_mt19937| {
    std_uniform_int_distribution_ull(e)
});
range_test!(
    range_usize,
    usize,
    u128,
    |e: &mut std_mt19937| std_uniform_int_distribution_ull(e) as usize
);

// std_uniform_int_distribution_ull: range is all of u64, nothing beyond the type to check; both words
// contribute (high word first), checked for the 64-bit spread.
#[test]
fn uniform_int_distribution_ull_uses_both_words() {
    let mut eng = std_mt19937::new(5489);
    let (mut hi_set, mut lo_set) = (0u32, 0u32);
    for _ in 0..200 {
        let v = std_uniform_int_distribution_ull(&mut eng);
        hi_set |= (v >> 32) as u32;
        lo_set |= v as u32;
    }
    assert_eq!(hi_set, u32::MAX);
    assert_eq!(lo_set, u32::MAX);
}

// 25_algorithms/shuffle/1.cc, test01 (permutation property; sizes 0..50):
//|   for (unsigned size = 0; size < 50; ++size)
//|     {
//|       std::vector<int> vref(size);
//|       std::iota(vref.begin(), vref.end(), 0);
//|       std::vector<int> v1(vref), v2(vref);
//|       std::ranlux48_base g1(size), g2(size + 1);
//|       std::shuffle(v1.begin(), v1.end(), g1);
//|       std::shuffle(v2.begin(), v2.end(), g2);
// [changed: ranlux48_base is not provided; two independent tr_urbg<usize> stand in (the only URBG shuffle takes)]
#[test]
fn shuffle_1_cc_permutation() {
    let mut g1 = crate::crypto_utils::tr_urbg::<usize>::default();
    let mut g2 = crate::crypto_utils::tr_urbg::<usize>::default();
    for size in 0..50usize {
        let vref: Vec<i32> = (0..size as i32).collect();
        let mut v1 = vref.clone();
        let mut v2 = vref.clone();
        shuffle(&mut v1, &mut g1);
        shuffle(&mut v2, &mut g2);
        //|       if (size >= 10)
        //| 	{
        //| 	  VERIFY( !std::equal(v1.begin(), v1.end(), vref.begin()) );
        //| 	  VERIFY( !std::equal(v2.begin(), v2.end(), vref.begin()) );
        //| 	  VERIFY( !std::equal(v1.begin(), v1.end(), v2.begin()) );
        //| 	}
        if size >= 10 {
            assert_ne!(v1, vref);
            assert_ne!(v2, vref);
            assert_ne!(v1, v2);
        }
        //|       for (unsigned ind = 0; ind < size; ++ind)
        //| 	{
        //| 	  auto it1 = std::find(v1.begin(), v1.end(), vref[ind]);
        //| 	  auto it2 = std::find(v2.begin(), v2.end(), vref[ind]);
        //| 	  VERIFY( it1 != v1.end() );
        //| 	  VERIFY( it2 != v2.end() );
        //| 	  v1.erase(it1);
        //| 	  v2.erase(it2);
        //| 	}
        //|       VERIFY( v1.empty() );
        //|       VERIFY( v2.empty() );
        for x in &vref {
            let p1 = v1.iter().position(|y| y == x);
            let p2 = v2.iter().position(|y| y == x);
            assert!(p1.is_some());
            assert!(p2.is_some());
            v1.remove(p1.unwrap());
            v2.remove(p2.unwrap());
        }
        assert!(v1.is_empty());
        assert!(v2.is_empty());
    }
}
