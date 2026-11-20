#![allow(non_snake_case)]
// PORT-02f: RapidJSON library tests, test/unittest/dtoatest.cpp (third-party/rapidjson), run against
// `crate::shim::rapidjson`. `internal::dtoa` is private to the shim, so each case goes through the public
// `Writer::Double` on a root value, which calls the same `dtoa(d, max_decimal_places)`.
// Expected strings are copied from the C++ source (cpp:N = dtoatest.cpp line N of the row).
use crate::shim::rapidjson::{JsonOut, Writer};

/// `*dtoa(d, buffer, maxDecimalPlaces) = '\0'` through the public writer.
fn dtoa(d: f64, max_decimal_places: Option<i32>) -> String {
    let mut out: Vec<u8> = Vec::new();
    {
        let mut w = Writer::new(&mut out);
        if let Some(m) = max_decimal_places {
            w.SetMaxDecimalPlaces(m);
        }
        assert!(w.Double(d));
    }
    String::from_utf8(out).unwrap()
}

// cpp:25 TEST(dtoa, normal)
#[test]
fn dtoa_normal() {
    let cases: &[(f64, &str, u32)] = &[
        (0.0, "0.0", 32),
        (-0.0, "-0.0", 33),
        (1.0, "1.0", 34),
        (-1.0, "-1.0", 35),
        (1.2345, "1.2345", 36),
        (1.2345678, "1.2345678", 37),
        (0.123456789012, "0.123456789012", 38),
        (1234567.8, "1234567.8", 39),
        (-79.39773355813419, "-79.39773355813419", 40),
        (-36.973846435546875, "-36.973846435546875", 41),
        (0.000001, "0.000001", 42),
        (0.0000001, "1e-7", 43),
        (1e30, "1e30", 44),
        (1.234567890123456e30, "1.234567890123456e30", 45),
        (5e-324, "5e-324", 46),
        (2.225073858507201e-308, "2.225073858507201e-308", 47),
        (2.2250738585072014e-308, "2.2250738585072014e-308", 48),
        (1.7976931348623157e308, "1.7976931348623157e308", 49),
    ];
    for &(d, want, line) in cases {
        assert_eq!(dtoa(d, None), want, "dtoa({d:e}), cpp:{line}");
    }
}

// cpp:54 TEST(dtoa, maxDecimalPlaces); rows are TEST_DTOA(m, d, a)
#[test]
fn dtoa_maxDecimalPlaces() {
    let cases: &[(i32, f64, &str, u32)] = &[
        (3, 0.0, "0.0", 61),
        (1, 0.0, "0.0", 62),
        (3, -0.0, "-0.0", 63),
        (3, 1.0, "1.0", 64),
        (3, -1.0, "-1.0", 65),
        (3, 1.2345, "1.234", 66),
        (2, 1.2345, "1.23", 67),
        (1, 1.2345, "1.2", 68),
        (3, 1.2345678, "1.234", 69),
        (3, 1.0001, "1.0", 70),
        (2, 1.0001, "1.0", 71),
        (1, 1.0001, "1.0", 72),
        (3, 0.123456789012, "0.123", 73),
        (2, 0.123456789012, "0.12", 74),
        (1, 0.123456789012, "0.1", 75),
        (4, 0.0001, "0.0001", 76),
        (3, 0.0001, "0.0", 77),
        (2, 0.0001, "0.0", 78),
        (1, 0.0001, "0.0", 79),
        (3, 1234567.8, "1234567.8", 80),
        (3, 1e30, "1e30", 81),
        (3, 5e-324, "0.0", 82),
        (3, 2.225073858507201e-308, "0.0", 83),
        (3, 2.2250738585072014e-308, "0.0", 84),
        (3, 1.7976931348623157e308, "1.7976931348623157e308", 85),
        (5, -0.14000000000000001, "-0.14", 86),
        (4, -0.14000000000000001, "-0.14", 87),
        (3, -0.14000000000000001, "-0.14", 88),
        (3, -0.10000000000000001, "-0.1", 89),
        (2, -0.10000000000000001, "-0.1", 90),
        (1, -0.10000000000000001, "-0.1", 91),
    ];
    for &(m, d, want, line) in cases {
        assert_eq!(
            dtoa(d, Some(m)),
            want,
            "dtoa({d:e}, maxDecimalPlaces={m}), cpp:{line}"
        );
    }
}
