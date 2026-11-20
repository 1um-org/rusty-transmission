#![allow(non_snake_case)]
// PORT-02f: RapidJSON library tests, test/unittest/itoatest.cpp (third-party/rapidjson), run against
// `crate::shim::rapidjson`. `internal::u32toa/i32toa/u64toa/i64toa` are not ported: the shim formats integers with
// Rust's `to_string` inside `Writer::Uint/Int/Uint64/Int64`. The C++ test compares each of them with a naive
// reference (`*_naive`, cpp:94-137) over boundary values and 2^n / 10^n sequences (`Verify`, cpp:68-92); here the
// public writer call takes the place of the function under test and is compared with the same naive reference
// (translated line by line). cpp:N = itoatest.cpp line N.
use crate::shim::rapidjson::{JsonOut, Writer};

// cpp:94 u32toa_naive
fn u32toa_naive(mut value: u32) -> String {
    let mut temp = Vec::new();
    loop {
        temp.push((value % 10) as u8 + b'0');
        value /= 10;
        if value == 0 {
            break;
        }
    }
    temp.reverse();
    String::from_utf8(temp).unwrap()
}

// cpp:107 i32toa_naive
fn i32toa_naive(value: i32) -> String {
    let mut u = value as u32;
    let mut s = String::new();
    if value < 0 {
        s.push('-');
        u = (!u).wrapping_add(1);
    }
    s + &u32toa_naive(u)
}

// cpp:116 u64toa_naive
fn u64toa_naive(mut value: u64) -> String {
    let mut temp = Vec::new();
    loop {
        temp.push((value % 10) as u8 + b'0');
        value /= 10;
        if value == 0 {
            break;
        }
    }
    temp.reverse();
    String::from_utf8(temp).unwrap()
}

// cpp:129 i64toa_naive
fn i64toa_naive(value: i64) -> String {
    let mut u = value as u64;
    let mut s = String::new();
    if value < 0 {
        s.push('-');
        u = (!u).wrapping_add(1);
    }
    s + &u64toa_naive(u)
}

fn written<F: FnOnce(&mut Writer<'_, Vec<u8>>) -> bool>(f: F) -> String {
    let mut out: Vec<u8> = Vec::new();
    {
        let mut w = Writer::new(&mut out);
        assert!(f(&mut w));
    }
    String::from_utf8(out).unwrap()
}

/// `Verify<T>` (cpp:68): boundary cases, then 2^n - 1, 2^n, 10^n - 1, 10^n until overflow (with the negations
/// for signed types). `check(v)` plays `VerifyValue` (cpp:57).
macro_rules! verify {
    ($t:ty, $check:expr, $signed:expr) => {{
        let check = $check;
        // Boundary cases (cpp:71-73)
        let zero: $t = 0;
        check(zero);
        check(<$t>::MIN);
        check(<$t>::MAX);
        // 2^n - 1, 2^n, 10^n - 1, 10^n until overflow (cpp:76-91)
        let mut power: $t = 2;
        while power <= 10 {
            let mut i: $t = 1;
            loop {
                check(i.wrapping_sub(1));
                check(i);
                if $signed {
                    check(zero.wrapping_sub(i));
                    check(zero.wrapping_sub(i.wrapping_add(1)));
                }
                let last = i;
                if i > <$t>::MAX / power {
                    break;
                }
                i *= power;
                if last >= i {
                    break;
                }
            }
            power += 8;
        }
    }};
}

// cpp:142 TEST(itoa, u32toa)
#[test]
fn itoa_u32toa() {
    verify!(
        u32,
        |v: u32| assert_eq!(written(|w| w.Uint(v)), u32toa_naive(v), "{v}"),
        false
    );
}

// cpp:146 TEST(itoa, i32toa)
#[test]
fn itoa_i32toa() {
    verify!(
        i32,
        |v: i32| assert_eq!(written(|w| w.Int(v)), i32toa_naive(v), "{v}"),
        true
    );
}

// cpp:150 TEST(itoa, u64toa)
#[test]
fn itoa_u64toa() {
    verify!(
        u64,
        |v: u64| assert_eq!(written(|w| w.Uint64(v)), u64toa_naive(v), "{v}"),
        false
    );
}

// cpp:154 TEST(itoa, i64toa)
#[test]
fn itoa_i64toa() {
    verify!(
        i64,
        |v: i64| assert_eq!(written(|w| w.Int64(v)), i64toa_naive(v), "{v}"),
        true
    );
}
