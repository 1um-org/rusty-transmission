// B67 SH golden tests: pin the observable output of the shim functions touched by RS-14 (fmt, slice::equal_range,
// strings::sv_find*, rapidjson read/write, random, sys, time, from_chars) on the code as it was before the change.
// Each test builds a text of outputs over a wide input table and compares its FNV-1a 64 digest with a recorded value.
use crate::shim::fast_float::from_chars_f64;
use crate::shim::fmt::*;
use crate::shim::random::*;
use crate::shim::rapidjson::*;
use crate::shim::slice::*;
use crate::shim::strings::*;
use crate::shim::sys::*;
use crate::shim::time::*;
use std::fmt::Write as _;
use std::panic::{catch_unwind, AssertUnwindSafe};

fn fnv(s: &str) -> u64 {
    let mut h: u64 = 0xcbf29ce484222325;
    for b in s.bytes() {
        h ^= b as u64;
        h = h.wrapping_mul(0x100000001b3);
    }
    h
}

fn pin(name: &str, text: &str, want: u64) {
    let got = fnv(text);
    assert_eq!(
        got,
        want,
        "{name}: digest {got:#018x} text len {}\n{}",
        text.len(),
        &text[..text.len().min(4000)]
    );
}

fn lossy(b: &[u8]) -> String {
    b.iter()
        .map(|c| format!("{c:02x}"))
        .collect::<Vec<_>>()
        .join("")
}

#[allow(clippy::approx_constant)] // RS-18: 3.14159 is a golden-table input, not a use of pi
fn f64_table() -> Vec<f64> {
    let mut v = vec![
        0.0,
        -0.0,
        1.0,
        -1.0,
        0.5,
        0.1,
        0.3,
        1.5,
        2.5,
        -2.25,
        3.14159,
        100000.0,
        1e15,
        1e16,
        1e17,
        1e21,
        1e22,
        1e23,
        123456789012345680.0,
        0.0001,
        0.00001,
        1.5e-7,
        1e100,
        1e300,
        1e308,
        f64::MAX,
        f64::MIN,
        f64::MIN_POSITIVE,
        5e-324,
        -5e-324,
        2.2250738585072009e-308,
        4.9406564584124654e-324,
        f64::INFINITY,
        f64::NEG_INFINITY,
        f64::NAN,
        -f64::NAN,
        9007199254740993.0,
        0.9999999999999999,
        123456.789e3,
        1.7976931348623157e308,
    ];
    let mut x: u64 = 0x9e3779b97f4a7c15;
    for _ in 0..300 {
        x ^= x << 13;
        x ^= x >> 7;
        x ^= x << 17;
        let d = f64::from_bits(x);
        if d.is_finite() {
            v.push(d);
        }
    }
    v
}

#[test]
fn b67_sh_fmt_float_fixed_locale() {
    let mut s = String::new();
    for &x in &f64_table() {
        let _ = writeln!(s, "{:016x} {}", x.to_bits(), fmt_float(x));
        for p in [0usize, 1, 3, 10] {
            let _ = writeln!(s, " {p} {} {}", fmt_fixed(x, p), fmt_locale_float(x, p));
        }
    }
    pin("fmt_float_fixed_locale", &s, 0x6f1d824feeb29b49);
}

fn panic_msg(f: impl FnOnce() -> Vec<u8>) -> String {
    match catch_unwind(AssertUnwindSafe(f)) {
        Ok(v) => lossy(&v),
        Err(e) => {
            let m = e
                .downcast_ref::<String>()
                .cloned()
                .or_else(|| e.downcast_ref::<&str>().map(|s| s.to_string()))
                .unwrap_or_default();
            format!("PANIC {m}")
        }
    }
}

#[test]
fn b67_sh_fmt_runtime_specs() {
    let formats: &[&str] = &[
        "{a}",
        "{a:}",
        "{a:>8}",
        "{a:<8}",
        "{a:^8}",
        "{a:*^9}",
        "{a:*<9}",
        "{a:->9}",
        "{a:08}",
        "{a:0}",
        "{a:.3}",
        "{a:10.2}",
        "{a:^}",
        "{a:x>3.1}",
        "{a:.0}",
        "{a:5.}",
        "{a:>}",
        "{a:<}",
        "{a:0>5}",
        "{a:#>5}",
        "{a:,^7}",
        "{a:é>4}",
        "{a:00}",
        "{a:08.3}",
        "{a:^1}",
        "{a:>.2}",
        "{a:z}",
        "{a:x}",
        "{a:10x}",
        "{{}}",
        "{{{a}}}",
        "{} {}",
        "{0}{1}",
        "{1}{0}",
        "{:>4}|{:<4}",
        "{s}",
        "{s:>6}",
        "{s:.2}",
        "{s:^7}",
        "{s:é^7}",
        "{n}",
        "{n:>6}",
        "{n:06}",
        "{n:.1}",
        "{n:^9}",
        "a{a}b{s}c{n}d",
        "{a:{}}",
        "{",
        "}",
        "{a",
        "a}b",
        "{zz}",
        "{9}",
        "{a:99999999999999999999}",
        "{a:.99999999999999999999}",
        "{ a }",
        "{a:>8.3x}",
        "\u{e9}{a}",
        "{a:\u{e9}<5}",
        "{:}",
        "{:08}",
    ];
    let args_sets: Vec<Vec<(&str, Box<dyn FmtArg>)>> = vec![
        vec![
            ("a", Box::new(12345i64)),
            ("s", Box::new("héllo")),
            ("n", Box::new(-3.5f64)),
        ],
        vec![
            ("a", Box::new("text")),
            ("s", Box::new(String::from("x"))),
            ("n", Box::new(7u8)),
        ],
        vec![
            ("a", Box::new('c')),
            ("s", Box::new(true)),
            ("n", Box::new(0.1f32)),
        ],
    ];
    let mut s = String::new();
    for fmt in formats {
        for (i, set) in args_sets.iter().enumerate() {
            let args: Vec<(&str, &dyn FmtArg)> = set.iter().map(|(n, b)| (*n, &**b)).collect();
            let r = panic_msg(|| fmt_runtime(fmt.as_bytes(), &args));
            let _ = writeln!(s, "{fmt:?} {i} {r}");
        }
    }
    // raw bytes in the format string and in an argument
    for fmt in [&b"\xA0{a:>6}\xff"[..], b"{a:\xA0>4}", b"plain \xc3\x28"] {
        let a = B(b"\xa0\xff\x00z");
        let r = panic_msg(|| fmt_runtime(fmt, &[("a", &a)]));
        let _ = writeln!(s, "{} {r}", lossy(fmt));
    }
    pin("fmt_runtime_specs", &s, 0xde59b4ef0bcb774b);
}

#[test]
fn b67_sh_fmt_strftime() {
    let ts: [i64; 12] = [
        0,
        1,
        -1,
        86399,
        1_000_000_000,
        1_700_000_000,
        4_102_444_800,
        253_402_300_799,
        -62_135_596_800,
        i64::MAX,
        i64::MIN,
        67_768_036_191_676_799,
    ];
    let fmts = [
        "%Y-%m-%d %H:%M:%S",
        "%a %b %e %j %U %w %y %Z %%",
        "",
        "%s",
        "no conversions",
        "%A %B %p %I",
        "%FT%T%z",
    ];
    let mut s = String::new();
    for f in fmts {
        for t in ts {
            let _ = writeln!(
                s,
                "{f:?} {t} {} {} {} {}",
                fmt_strftime_checked(f, t)
                    .map(|v| lossy(&v))
                    .unwrap_or("none".into()),
                lossy(&fmt_strftime(f, t)),
                fmt_strftime_gmt_checked(f, t)
                    .map(|v| lossy(&v))
                    .unwrap_or("none".into()),
                lossy(&fmt_strftime_gmt(f, t)),
            );
        }
    }
    pin("fmt_strftime", &s, 0x43b1eb63f9c52f45);
}

#[test]
fn b67_sh_equal_range_comparator_trace() {
    let mut s = String::new();
    let mut x: u64 = 12345;
    for round in 0..60 {
        let n = (round * 7) % 40;
        let mut v: Vec<u32> = Vec::new();
        for _ in 0..n {
            x = x
                .wrapping_mul(6364136223846793005)
                .wrapping_add(1442695040888963407);
            v.push(((x >> 33) % 12) as u32);
        }
        if round % 2 == 0 {
            v.sort();
        }
        for key in 0..13u32 {
            let log = std::cell::RefCell::new(String::new());
            let r = equal_range(
                &v,
                &key,
                |a: &u32, k: &u32| {
                    log.borrow_mut().push('l');
                    a < k
                },
                |k: &u32, a: &u32| {
                    log.borrow_mut().push('u');
                    k < a
                },
            );
            let _ = writeln!(s, "{round} {key} {r:?} {}", log.borrow());
        }
    }
    pin("equal_range_trace", &s, 0xf9ac64ee1a47adbb);
}

#[test]
fn b67_sh_sv_find() {
    let hays: [&[u8]; 8] = [
        b"",
        b"abc",
        b"//a/b//",
        b"hello world",
        b"///",
        b"a/b",
        b"\xff\x00\xfe",
        b"xyzzy",
    ];
    let sets: [&[u8]; 6] = [b"", b"/", b"xyz", b"ab", b"\x00\xff", b"zq"];
    let mut s = String::new();
    for h in hays {
        for c in sets {
            let _ = writeln!(
                s,
                "{} {} {} {} {} {}",
                lossy(h),
                sv_find_first_of(h, c),
                sv_find_first_not_of(h, c),
                sv_find_last_of(h, c),
                sv_find_last_not_of(h, c),
                sv_find(h, c)
            );
        }
        let _ = writeln!(
            s,
            "{} {} {}",
            sv_find(h, &b'a'),
            sv_find(h, &b"o w"[..]),
            sv_find(h, &b"".to_vec())
        );
    }
    pin("sv_find", &s, 0xcf2de605d9e9ba72);
}

#[derive(Default)]
struct Rec {
    ev: Vec<String>,
}
impl Handler for Rec {
    fn Null(&mut self) -> bool {
        self.ev.push("null".into());
        true
    }
    fn Bool(&mut self, b: bool) -> bool {
        self.ev.push(format!("bool {b}"));
        true
    }
    fn Int(&mut self, i: i32) -> bool {
        self.ev.push(format!("int {i}"));
        true
    }
    fn Uint(&mut self, i: u32) -> bool {
        self.ev.push(format!("uint {i}"));
        true
    }
    fn Int64(&mut self, i: i64) -> bool {
        self.ev.push(format!("int64 {i}"));
        true
    }
    fn Uint64(&mut self, i: u64) -> bool {
        self.ev.push(format!("uint64 {i}"));
        true
    }
    fn Double(&mut self, d: f64) -> bool {
        self.ev.push(format!("double {:016x}", d.to_bits()));
        true
    }
    fn String(&mut self, st: &[u8], c: bool) -> bool {
        self.ev.push(format!("str {} {c}", lossy(st)));
        true
    }
    fn Key(&mut self, st: &[u8], _c: bool) -> bool {
        self.ev.push(format!("key {}", lossy(st)));
        true
    }
    fn StartObject(&mut self) -> bool {
        self.ev.push("{".into());
        true
    }
    fn EndObject(&mut self, n: SizeType) -> bool {
        self.ev.push(format!("}} {n}"));
        true
    }
    fn StartArray(&mut self) -> bool {
        self.ev.push("[".into());
        true
    }
    fn EndArray(&mut self, n: SizeType) -> bool {
        self.ev.push(format!("] {n}"));
        true
    }
}

fn parse_log(input: &[u8], max_depth: Option<usize>) -> String {
    let mut eis = AutoUTFInputStream::new(MemoryStream::new(input));
    let mut h = Rec::default();
    let mut r = match max_depth {
        Some(d) => Reader::with_max_depth(d),
        None => Reader::new(),
    };
    let ok = r.parse(&mut eis, &mut h, ParseFlags::StopWhenDone);
    format!(
        "{ok} {:?} {} | {}",
        r.GetParseErrorCode(),
        r.GetErrorOffset(),
        h.ev.join(";")
    )
}

#[test]
fn b67_sh_rapidjson_parse_numbers() {
    let mut inputs: Vec<String> = [
        "0", "-0", "0.0", "-0.0", "1", "-1", "12", "4294967295", "4294967296", "-2147483648", "-2147483649",
        "2147483647", "2147483648", "9223372036854775807", "9223372036854775808", "-9223372036854775808",
        "-9223372036854775809", "18446744073709551615", "18446744073709551616", "99999999999999999999999",
        "1.5", "1e5", "1E5", "1e+5", "1e-5", "1e308", "1e309", "-1e309", "1e-324", "1e-400", "4.9e-324", "2.2250738585072014e-308",
        "2.2250738585072011e-308", "1.7976931348623157e308", "1.7976931348623159e308", "0.1", "123456789012345678901234567890",
        "0.000000000000000000000000000001", "1.00000000000000000000000000000000000001", "3.14159265358979323846264338327950288",
        "9007199254740993", "9007199254740993.0", "1e22", "1e23", "123456.789e3", "00", "01", "-", "1.", ".5", "1e", "1e+", "-e5",
        "1.e5", "0e0", "0e999999", "1e99999999999", "1e-99999999999", "[1,2.5,-3e2]", "{\"a\":1.0,\"b\":[true,null,\"x\"]}",
        "[1,", "[1 2]", "{\"a\"}", "nul", "tru", "\"abc", "\"\\u00e9\\ud83d\\ude00\\q\"", "  ", "", "[]x", "[[[[1]]]]", "-1.5e-3",
        "1e0000000000000000000000000000000000000000000000000000000000000000000001",
        "0.0000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000001e100",
        "5e-324", "2.4703282292062327e-324", "2.4703282292062328e-324", "8.98846567431158e307", "1.8e308",
    ]
    .iter()
    .map(|s| s.to_string())
    .collect();
    let mut x: u64 = 0xdeadbeefcafef00d;
    for _ in 0..400 {
        x ^= x << 13;
        x ^= x >> 7;
        x ^= x << 17;
        let d = f64::from_bits(x);
        if d.is_finite() {
            inputs.push(format!("{d:e}"));
            inputs.push(format!("{d:?}"));
            inputs.push(format!("{:.20}", d.abs().min(1e30)));
        }
        inputs.push(format!("{}", x));
        inputs.push(format!("-{}", x >> 3));
    }
    let mut s = String::new();
    for i in &inputs {
        let _ = writeln!(s, "{i:?} {}", parse_log(i.as_bytes(), None));
    }
    for (i, d) in ["[[[1]]]", "[[[[[1]]]]]", "{\"a\":{\"b\":[1]}}"]
        .iter()
        .zip([Some(2), Some(3), Some(2)])
    {
        let _ = writeln!(s, "{i:?} depth {d:?} {}", parse_log(i.as_bytes(), d));
    }
    pin("rapidjson_parse_numbers", &s, 0x23415c5f9899dea2);
}

/// Handler that records events like `Rec` but returns false at event number `stop` (1-based).
struct StopAt {
    stop: usize,
    n: usize,
}
impl StopAt {
    fn tick(&mut self) -> bool {
        self.n += 1;
        self.n != self.stop
    }
}
impl Handler for StopAt {
    fn Null(&mut self) -> bool {
        self.tick()
    }
    fn Bool(&mut self, _b: bool) -> bool {
        self.tick()
    }
    fn Int(&mut self, _i: i32) -> bool {
        self.tick()
    }
    fn Uint(&mut self, _i: u32) -> bool {
        self.tick()
    }
    fn Int64(&mut self, _i: i64) -> bool {
        self.tick()
    }
    fn Uint64(&mut self, _i: u64) -> bool {
        self.tick()
    }
    fn Double(&mut self, _d: f64) -> bool {
        self.tick()
    }
    fn String(&mut self, _st: &[u8], _c: bool) -> bool {
        self.tick()
    }
    fn Key(&mut self, _st: &[u8], _c: bool) -> bool {
        self.tick()
    }
    fn StartObject(&mut self) -> bool {
        self.tick()
    }
    fn EndObject(&mut self, _n: SizeType) -> bool {
        self.tick()
    }
    fn StartArray(&mut self) -> bool {
        self.tick()
    }
    fn EndArray(&mut self, _n: SizeType) -> bool {
        self.tick()
    }
}

#[test]
fn b67_sh_rapidjson_utf32be() {
    fn enc(text: &str, kind: &str, bom: bool) -> Vec<u8> {
        let mut v = Vec::new();
        let units: Vec<u32> = if kind.starts_with("16") {
            text.encode_utf16().map(u32::from).collect()
        } else {
            text.chars().map(|c| c as u32).collect()
        };
        if bom {
            units_push(&mut v, 0xfeff, kind);
        }
        for u in units {
            units_push(&mut v, u, kind);
        }
        v
    }
    fn units_push(v: &mut Vec<u8>, u: u32, kind: &str) {
        match kind {
            "16le" => v.extend((u as u16).to_le_bytes()),
            "16be" => v.extend((u as u16).to_be_bytes()),
            "32le" => v.extend(u.to_le_bytes()),
            _ => v.extend(u.to_be_bytes()),
        }
    }
    let mut s = String::new();
    let texts = [
        "[1]",
        "[\"abc\"]",
        "[\"\u{e9}\u{20ac}\"]",
        "[\"\u{1f600}\"]",
        "{\"\u{e9}\":\"\u{1f600}x\"}",
        "\"\u{e9}\"",
    ];
    for t in texts {
        for kind in ["16le", "16be", "32le", "32be"] {
            for bom in [true, false] {
                let r = enc(t, kind, bom);
                let _ = writeln!(s, "{kind} {bom} {} | {}", lossy(&r), parse_log(&r, None));
            }
        }
    }
    // truncated and malformed UTF-32BE
    let raws: &[&[u8]] = &[
        b"\x00\x00\xfe\xff",
        b"\x00\x00\xfe\xff\x00\x00\x00[\x00\x00",
        b"\x00\x00\x00[\x00\x00\x00",
        b"\x00\x00\x00\"\x00\x11\x00\x00\x00\"",
        b"\x00\x00\x00\"\xff\xff\xff\xff\x00\x00\x00\"",
        b"\x00\x00\x00\"\x00\x00\xd8\x00\x00\x00\x00\"",
        b"\x00\x00\x00\"\x00\x01\x00\x00\x00\x00\x00\"",
    ];
    for r in raws {
        let _ = writeln!(s, "{} | {}", lossy(r), parse_log(r, None));
    }
    pin("rapidjson_utf32be", &s, 0x280577d4efd9c868);
}

#[test]
fn b67_sh_rapidjson_stop_at() {
    let mut s = String::new();
    let inputs = [
        "{\"a\":[{\"b\":null},true,false,\"s\",1.5e3,-7]}",
        "\"\u{e9}\"",
        "[1,2,3]",
        "[[],{}]",
        "null",
        "true",
        "false",
        "-5",
        "{\"k\":\"v\",\"n\":[0.5,4294967296,-9223372036854775808]}",
    ];
    for i in inputs {
        let mut all = String::new();
        let events = {
            let mut eis = AutoUTFInputStream::new(MemoryStream::new(i.as_bytes()));
            let mut h = Rec::default();
            let mut r = Reader::new();
            r.parse(&mut eis, &mut h, ParseFlags::StopWhenDone);
            h.ev.len()
        };
        for stop in 1..=events + 1 {
            for flags in [ParseFlags::StopWhenDone, ParseFlags::Default] {
                let mut eis = AutoUTFInputStream::new(MemoryStream::new(i.as_bytes()));
                let mut h = StopAt { stop, n: 0 };
                let mut r = Reader::new();
                let ok = r.parse(&mut eis, &mut h, flags);
                let _ = write!(
                    all,
                    "{stop}:{}:{ok}:{:?}:{};",
                    flags == ParseFlags::StopWhenDone,
                    r.GetParseErrorCode(),
                    r.GetErrorOffset()
                );
            }
        }
        let _ = writeln!(s, "{i:?} {events} {all}");
    }
    pin("rapidjson_stop_at", &s, 0x2237dac68f1ae23c);
}

#[test]
fn b67_sh_small_map_insert_paths() {
    use crate::shim::small::UnorderedMap;
    let mut m: UnorderedMap<i32, String> = UnorderedMap::new();
    let mut s = String::new();
    for k in [3, 1, 3, 2, 1, 5, 3, 3, 2] {
        let _ = writeln!(s, "i{k} {:?}", m.insert(k, format!("v{k}{}", m.len())));
        let _ = writeln!(s, "t{k} {}", m.try_emplace(k + 10, format!("t{k}")));
        let _ = writeln!(s, "t{k} {}", m.try_emplace(k, "never".to_string()));
        m.entry_or_default(k + 20).push_str("x");
        m.entry_or_default(k).push('y');
        let _ = writeln!(s, "{:?}", m.iter().collect::<Vec<_>>());
    }
    let mut c: UnorderedMap<String, u32> = UnorderedMap::new();
    *c.entry_or_default("a".into()) += 1;
    *c.entry_or_default("b".into()) += 2;
    *c.entry_or_default("a".into()) += 3;
    let _ = writeln!(s, "{:?} {}", c.iter().collect::<Vec<_>>(), c.len());
    pin("small_map_insert_paths", &s, 0x3e85e64d988d438e);
}

#[test]
fn b67_sh_gtest_float_near_macros() {
    use crate::{ASSERT_DOUBLE_EQ, ASSERT_NEAR, EXPECT_DOUBLE_EQ, EXPECT_FLOAT_EQ, EXPECT_NEAR};
    fn text(f: impl FnOnce() + std::panic::UnwindSafe) -> String {
        match catch_unwind(f) {
            Ok(()) => "passed".to_string(),
            Err(p) => {
                if let Some(s) = p.downcast_ref::<String>() {
                    s.clone()
                } else if let Some(s) = p.downcast_ref::<&str>() {
                    s.to_string()
                } else {
                    "?".to_string()
                }
            }
        }
    }
    let mut s = String::new();
    let mut out = |t: String, l: u32, name: &str| {
        assert!(
            t.contains(&format!("{}:{}: Failure", file!(), l)) || t == "passed",
            "{name} {t}"
        );
        let _ = writeln!(
            s,
            "{name} {}",
            t.replace(&format!("{}:{}", file!(), l), "@")
        );
    };
    let l1 = line!() + 3;
    let t1 = text(|| {
        crate::shim::gtest::run_test("S", "dbl1", || {
            EXPECT_DOUBLE_EQ!(1.0, 2.0; "extra ", 5);
        })
    });
    out(t1, l1, "dbl");
    let l2 = line!() + 3;
    let t2 = text(|| {
        crate::shim::gtest::run_test("S", "dbl2", || {
            EXPECT_DOUBLE_EQ!(f64::NAN, f64::NAN);
        })
    });
    out(t2, l2, "dblnan");
    let l3 = line!() + 3;
    let t3 = text(|| {
        crate::shim::gtest::run_test("S", "adbl", || {
            ASSERT_DOUBLE_EQ!(0.1 + 0.2, 0.4);
            EXPECT_DOUBLE_EQ!(9.0, 8.0);
        })
    });
    out(t3, l3, "adbl");
    let l4 = line!() + 3;
    let t4 = text(|| {
        crate::shim::gtest::run_test("S", "flt", || {
            EXPECT_FLOAT_EQ!(1.0f32, 1.5f32; "m");
        })
    });
    out(t4, l4, "flt");
    let l5 = line!() + 3;
    let t5 = text(|| {
        crate::shim::gtest::run_test("S", "fltok", || {
            EXPECT_FLOAT_EQ!(1.0f32, 1.0000001f32);
        })
    });
    out(t5, l5, "fltok");
    let l7 = line!() + 3;
    let t7 = text(|| {
        crate::shim::gtest::run_test("S", "near1", || {
            EXPECT_NEAR!(1.0, 1.5, 0.25; "n", 1);
        })
    });
    out(t7, l7, "near");
    let l8 = line!() + 3;
    let t8 = text(|| {
        crate::shim::gtest::run_test("S", "anear", || {
            ASSERT_NEAR!(2.0, 5.0, 1.0);
            EXPECT_NEAR!(0.0, 9.0, 1.0);
        })
    });
    out(t8, l8, "anear");
    let l9 = line!() + 3;
    let t9 = text(|| {
        crate::shim::gtest::run_test("S", "nearnan", || {
            EXPECT_NEAR!(f64::NAN, 1.0, 1.0);
        })
    });
    out(t9, l9, "nearnan");
    pin("gtest_float_near", &s, 0xa9a9bb4f263f429f);
}

#[test]
fn b67_sh_rapidjson_write_doubles() {
    let mut s = String::new();
    for &x in &f64_table() {
        for places in [324, 1, 2, 5, 15, 17, 20] {
            let mut out: Vec<u8> = Vec::new();
            let mut w = Writer::new(&mut out);
            w.SetMaxDecimalPlaces(places);
            let ok = w.Double(x);
            let mut out2: Vec<u8> = Vec::new();
            let mut pw = PrettyWriter::new(&mut out2);
            pw.SetMaxDecimalPlaces(places);
            pw.StartArray();
            pw.Double(x);
            pw.Double(-x);
            pw.EndArray();
            let _ = writeln!(
                s,
                "{:016x} {places} {ok} {} | {}",
                x.to_bits(),
                lossy(&out),
                lossy(&out2)
            );
        }
    }
    // writer structure: nesting, pretty and compact, strings, ints
    for pretty in [false, true] {
        let mut out: Vec<u8> = Vec::new();
        {
            let mut run = |w: &mut dyn JsonOut| {
                w.StartObject();
                w.Key(b"a");
                w.StartArray();
                w.Int(-5);
                w.Uint(7);
                w.Int64(i64::MIN);
                w.Uint64(u64::MAX);
                w.Bool(true);
                w.Null();
                w.String(b"q\"\\\n\x01\xc3\xa9");
                w.StartObject();
                w.EndObject();
                w.StartArray();
                w.EndArray();
                w.EndArray();
                w.Key(b"b");
                w.StartObject();
                w.Key(b"c");
                w.Double(1.5);
                w.EndObject();
                w.EndObject();
            };
            if pretty {
                run(&mut PrettyWriter::new(&mut out));
            } else {
                run(&mut Writer::new(&mut out));
            }
        }
        let _ = writeln!(s, "{pretty} {}", lossy(&out));
    }
    pin("rapidjson_write_doubles", &s, 0xab2be6cf7b7b034b);
}

#[test]
fn b67_sh_fast_float_from_chars() {
    let mut s = String::new();
    let inputs = [
        "0",
        "-0",
        "1",
        "-1.5",
        "1e308",
        "1e309",
        "-1e309",
        "1e-324",
        "1e-400",
        "5e-324",
        "2.2250738585072014e-308",
        "nan",
        "inf",
        "-inf",
        "infinity",
        "NaN",
        "INF",
        "+1",
        "+",
        "-",
        ".5",
        "5.",
        "1e",
        "1e+",
        "0x10",
        "1_0",
        " 1",
        "1 ",
        "12abc",
        "1.7976931348623157e308",
        "1.7976931348623159e308",
        "123456789012345678901234567890",
        "0.000000000000000000000000000001",
        "9007199254740993",
        "1e22",
        "1e23",
        "8.98846567431158e307",
        "2.4703282292062327e-324",
        "2.4703282292062328e-324",
        "1.00000000000000000000000000000000000001",
        "",
        "00001.5",
        "1e0000000000000000000000000000001",
        "1E5",
        "-0e5",
    ];
    for i in inputs {
        let r = from_chars_f64(i.as_bytes());
        let _ = writeln!(s, "{i:?} {r:?}");
    }
    let mut x: u64 = 77;
    for _ in 0..500 {
        x ^= x << 13;
        x ^= x >> 7;
        x ^= x << 17;
        let d = f64::from_bits(x);
        if d.is_finite() {
            let t = format!("{d:e}");
            let r = from_chars_f64(t.as_bytes());
            let _ = writeln!(s, "{t} {r:?}");
        }
    }
    pin("fast_float_from_chars", &s, 0xd58b3c442c28e3a6);
}

#[test]
fn b67_sh_from_chars_int() {
    let mut s = String::new();
    let inputs = [
        "",
        "0",
        "-0",
        "1",
        "-1",
        "127",
        "128",
        "-128",
        "-129",
        "255",
        "256",
        "32767",
        "32768",
        "65535",
        "65536",
        "2147483647",
        "2147483648",
        "-2147483648",
        "-2147483649",
        "4294967295",
        "4294967296",
        "9223372036854775807",
        "9223372036854775808",
        "-9223372036854775808",
        "-9223372036854775809",
        "18446744073709551615",
        "18446744073709551616",
        "99999999999999999999999999",
        "+1",
        "- 1",
        "--1",
        "1x",
        "ff",
        "FF",
        "zz",
        "ZZ",
        "0x10",
        "1_0",
        " 1",
        "007",
        "-",
        "a",
        "1.5",
    ];
    for i in inputs {
        for base in [2, 8, 10, 16, 36] {
            let r8 = from_chars_int::<i8>(i.as_bytes(), base);
            let ru8 = from_chars_int::<u8>(i.as_bytes(), base);
            let r32 = from_chars_int::<i32>(i.as_bytes(), base);
            let ru32 = from_chars_int::<u32>(i.as_bytes(), base);
            let r64 = from_chars_int::<i64>(i.as_bytes(), base);
            let ru64 = from_chars_int::<u64>(i.as_bytes(), base);
            let mut keep: i32 = 77;
            let k = from_chars_int_into(i.as_bytes(), base, &mut keep);
            let _ = writeln!(
                s,
                "{i:?} {base} {r8:?} {ru8:?} {r32:?} {ru32:?} {r64:?} {ru64:?} {k:?} {keep}"
            );
        }
    }
    pin("from_chars_int", &s, 0x58bb2c5bed5ca739);
}

#[test]
fn b67_sh_mt19937_and_sys_time() {
    let mut s = String::new();
    for seed in [0u32, 1, 5489, 0xdeadbeef, u32::MAX] {
        let mut g = std_mt19937::new(seed);
        for _ in 0..1300 {
            let _ = write!(s, "{} ", g.operator_call());
        }
        s.push('\n');
    }
    for m in 0..=0o177777u32 {
        let _ = write!(
            s,
            "{}{}",
            S_ISREG(m as libc::mode_t) as u8,
            S_ISDIR(m as libc::mode_t) as u8
        );
    }
    s.push('\n');
    for n in [i64::MIN, -1, 0, 1, 1000, i64::MAX] {
        let _ = write!(
            s,
            "{:?} {:?} {:?} {:?} ",
            nanoseconds(n).to_std(),
            microseconds(n).to_std(),
            milliseconds(n).to_std(),
            seconds(n).to_std()
        );
        let _ = write!(s, "{:?} {:?} ", minutes(n).to_std(), hours(n).to_std());
    }
    pin("mt19937_sys_time", &s, 0x271483e4527bb740);
}

// ---- round 2: conc (lock/unlock/relock/owns_lock, recursion depth, wait timeouts, promise states) ----
mod conc_golden {
    use super::*;
    use crate::shim::conc::*;
    use std::sync::Arc;
    use std::thread;

    fn other_thread_can_lock(m: &Arc<RecursiveMutex>) -> bool {
        let m2 = m.clone();
        thread::spawn(move || m2.try_lock().is_some())
            .join()
            .unwrap()
    }

    #[test]
    fn b67_sh_conc_trace() {
        let mut s = String::new();
        // Mutex guard state machine
        let m = Mutex::new();
        {
            let mut g = m.lock();
            let _ = writeln!(s, "m1 {} {}", g.owns_lock(), m.try_lock().is_some());
            g.unlock();
            g.unlock();
            let _ = writeln!(s, "m2 {} {}", g.owns_lock(), m.try_lock().is_some());
            g.relock();
            g.relock();
            let _ = writeln!(s, "m3 {} {}", g.owns_lock(), m.try_lock().is_some());
            g.unlock();
            let g2 = m.lock();
            let _ = writeln!(s, "m4 {} {}", g.owns_lock(), g2.owns_lock());
            drop(g);
            let _ = writeln!(s, "m5 {}", m.try_lock().is_some());
            drop(g2);
            let _ = writeln!(s, "m6 {}", m.try_lock().is_some());
        }
        // Recursive mutex depth
        let rm = Arc::new(RecursiveMutex::new());
        let mut gs = Vec::new();
        for i in 0..4 {
            gs.push(rm.lock());
            let _ = writeln!(s, "r{i} {}", other_thread_can_lock(&rm));
        }
        for i in 0..4 {
            gs.pop();
            let _ = writeln!(s, "rp{i} {}", other_thread_can_lock(&rm));
        }
        {
            let mut a = rm.lock();
            let b = rm.try_lock().expect("reentrant");
            let _ = writeln!(s, "rg1 {} {}", a.owns_lock(), b.owns_lock());
            a.unlock();
            a.unlock();
            let _ = writeln!(s, "rg2 {} {}", a.owns_lock(), other_thread_can_lock(&rm));
            a.relock();
            a.relock();
            let _ = writeln!(s, "rg3 {} {}", a.owns_lock(), other_thread_can_lock(&rm));
            drop(b);
            let _ = writeln!(s, "rg4 {}", other_thread_can_lock(&rm));
            drop(a);
            let _ = writeln!(s, "rg5 {}", other_thread_can_lock(&rm));
        }
        // raw guard over Arc
        {
            let mut g = RecursiveRawGuard::new(rm.clone());
            let g2 = RecursiveRawGuard::new(rm.clone());
            let _ = writeln!(
                s,
                "ra1 {} {} {}",
                g.owns_lock(),
                g2.owns_lock(),
                other_thread_can_lock(&rm)
            );
            g.unlock();
            g.unlock();
            let _ = writeln!(s, "ra2 {} {}", g.owns_lock(), other_thread_can_lock(&rm));
            drop(g2);
            let _ = writeln!(s, "ra3 {}", other_thread_can_lock(&rm));
            g.relock();
            g.relock();
            let _ = writeln!(s, "ra4 {} {}", g.owns_lock(), other_thread_can_lock(&rm));
        }
        let _ = writeln!(s, "ra5 {}", other_thread_can_lock(&rm));
        let _ = writeln!(s, "rr2 {}", other_thread_can_lock(&rm));
        // SharedMutex
        let sm = SharedMutex::new();
        {
            let _r = sm.lock_shared();
            let _ = writeln!(s, "s1 {}", sm.try_lock().is_some());
        }
        let _ = writeln!(s, "s2 {}", sm.try_lock().is_some());
        // lock_all over each pair type
        {
            let (a, b) = lock_all(&m, &*rm);
            let _ = writeln!(s, "la {} {}", a.owns_lock(), b.owns_lock());
        }
        // Condvar waits with timeouts
        let cv = Condvar::new();
        let mut l = m.lock();
        let _ = writeln!(
            s,
            "w1 {} {}",
            cv.wait_for(&mut l, milliseconds(5), || false),
            l.owns_lock()
        );
        let _ = writeln!(
            s,
            "w2 {} {}",
            cv.wait_for(&mut l, milliseconds(0), || true),
            l.owns_lock()
        );
        let _ = writeln!(s, "w3 {}", cv.wait_for(&mut l, milliseconds(-3), || false));
        let mut n = 0;
        let _ = writeln!(
            s,
            "w4 {} {n}",
            cv.wait_for(&mut l, milliseconds(30), || {
                n += 1;
                n >= 1
            })
        );
        cv.wait(&mut l, || true);
        drop(l);
        let rl = RecursiveMutex::new();
        let g = rl.lock();
        let t0 = std::time::Instant::now();
        let notified = cv.wait_any_for(&rl, milliseconds(15));
        let _ = writeln!(
            s,
            "wa1 {notified} {}",
            t0.elapsed() >= std::time::Duration::from_millis(15)
        );
        let _ = writeln!(s, "wa2 {}", rl.try_lock().is_some());
        drop(g);
        // wait_any / wait_any_for woken by a notifier
        let cv = Arc::new(Condvar::new());
        let rl = Arc::new(RecursiveMutex::new());
        let go = Arc::new(std::sync::atomic::AtomicUsize::new(0));
        for variant in 0..2 {
            go.store(0, std::sync::atomic::Ordering::SeqCst);
            let (cv2, rl2, go2) = (cv.clone(), rl.clone(), go.clone());
            let g = rl.lock();
            let h = thread::spawn(move || {
                while go2.load(std::sync::atomic::Ordering::SeqCst) == 0 {
                    thread::yield_now();
                }
                let _g = rl2.lock();
                cv2.notify_one();
            });
            go.store(1, std::sync::atomic::Ordering::SeqCst);
            let r = if variant == 0 {
                cv.wait_any(&rl);
                true
            } else {
                cv.wait_any_for(&rl, seconds(30))
            };
            let _ = writeln!(s, "wn{variant} {r}");
            drop(g);
            h.join().unwrap();
        }
        // Future / Promise states
        let mut p = Promise::<i32>::new();
        let f = p.get_future();
        let _ = writeln!(s, "p1 {}", f.wait_for(milliseconds(1)));
        p.set_value(5);
        let _ = writeln!(s, "p2 {}", f.wait_for(milliseconds(1)));
        let r = catch_unwind(AssertUnwindSafe(|| p.set_value(6)));
        let _ = writeln!(s, "p3 {}", panic_text(r.err()));
        let _ = writeln!(s, "p4 {}", f.get());
        let mut p = Promise::<i32>::new();
        let _f1 = p.get_future();
        let r = catch_unwind(AssertUnwindSafe(|| p.get_future()));
        let _ = writeln!(s, "p5 {}", panic_text(r.err()));
        let mut p = Promise::<i32>::new();
        let f = p.get_future();
        drop(p);
        let _ = writeln!(s, "p6 {}", f.wait_for(milliseconds(1)));
        let r = catch_unwind(AssertUnwindSafe(|| f.get()));
        let _ = writeln!(s, "p7 {}", panic_text(r.err()));
        let mut p = Promise::<i32>::new();
        let f = p.get_future();
        p.set_value(9);
        drop(p);
        let _ = writeln!(s, "p8 {}", f.get());
        pin("conc_trace", &s, 0x2086b78fe68c4b78);
    }

    fn panic_text(e: Option<Box<dyn std::any::Any + Send>>) -> String {
        match e {
            None => "none".into(),
            Some(e) => e
                .downcast_ref::<&str>()
                .map(|s| s.to_string())
                .or_else(|| e.downcast_ref::<String>().cloned())
                .unwrap_or_else(|| "?".into()),
        }
    }
}

// ---- round 2: ptr, utf8, rapidjson errors and writers, sys, strings, time, wide, gtest ----
mod round2_golden {
    use super::*;
    use crate::shim::ptr::*;
    use crate::shim::slice::from_chars_int;
    use crate::shim::utf8::utf8_replace_invalid;
    use crate::shim::wide::{powm, UintWide};
    use std::sync::atomic::{AtomicUsize, Ordering};
    use std::sync::Arc;

    fn ptext(e: Option<Box<dyn std::any::Any + Send>>) -> String {
        match e {
            None => "none".into(),
            Some(e) => e
                .downcast_ref::<&str>()
                .map(|s| s.to_string())
                .or_else(|| e.downcast_ref::<String>().cloned())
                .unwrap_or_else(|| "?".into()),
        }
    }

    #[test]
    fn b67_sh_ptr_trace() {
        let mut s = String::new();
        let n: SharedPtr<i32> = SharedPtr::null();
        let w0: WeakPtr<i32> = WeakPtr::new();
        let _ = writeln!(
            s,
            "n {} {} {} {} {} {:?} {:?}",
            n.is_null(),
            n.is_some(),
            n.use_count(),
            n.get().is_null(),
            w0.expired(),
            n,
            w0
        );
        let _ = writeln!(s, "n2 {} {}", w0.lock().is_null(), w0.use_count());
        let a = make_shared(5i32);
        let b = a.clone();
        let w = a.downgrade();
        let w2 = WeakPtr::from(&a);
        let _ = writeln!(
            s,
            "a {} {} {} {} {} {:?} {:?} {}",
            a.use_count(),
            a.ptr_eq(&b),
            a == b,
            w.use_count(),
            w.expired(),
            a,
            w2,
            5 + a.get().is_null() as i32
        );
        let l = w.lock();
        let _ = writeln!(s, "l {} {}", l.use_count(), l.is_some());
        drop(l);
        drop(a);
        let _ = writeln!(s, "a2 {} {}", b.use_count(), w.expired());
        drop(b);
        let _ = writeln!(
            s,
            "a3 {} {} {} {}",
            w.expired(),
            w.use_count(),
            w.lock().is_null(),
            w2.lock().is_null()
        );
        // reset
        let mut c = make_shared(String::from("x"));
        let cw = c.downgrade();
        c.reset();
        let _ = writeln!(s, "r {} {} {}", c.is_null(), cw.expired(), c.use_count());
        let d = SharedPtr::<i32>::default();
        let _ = writeln!(
            s,
            "d {} {}",
            d.ptr_eq(&SharedPtr::null()),
            d.ptr_eq(&make_shared(1))
        );
        // from_box, from_arc, into_arc
        let bx: Box<i32> = Box::new(9);
        let addr = &*bx as *const i32;
        let fb = SharedPtr::from_box(bx);
        let _ = writeln!(
            s,
            "fb {} {} {}",
            fb.get() as *const i32 == addr,
            fb.use_count(),
            fb.downgrade().use_count()
        );
        let fb2 = fb.clone();
        let _ = writeln!(s, "fb2 {} {}", fb.ptr_eq(&fb2), fb.ptr_eq(&make_shared(9)));
        let r = catch_unwind(AssertUnwindSafe(|| fb.into_arc()));
        let _ = writeln!(s, "fb3 {}", ptext(r.err()));
        let dynbox: Box<dyn std::fmt::Debug + Send + Sync> = Box::new(7u8);
        let fd = SharedPtr::from_box(dynbox);
        let _ = writeln!(s, "fd {} {}", fd.use_count(), fd.get_unsized().is_null());
        let r = catch_unwind(AssertUnwindSafe(|| SharedPtr::<i32>::null().get_unsized()));
        let _ = writeln!(s, "fd2 {}", ptext(r.err()));
        let arc = Arc::new(std::cell::UnsafeCell::new(3i32));
        let fa = SharedPtr::from_arc(arc.clone());
        let _ = writeln!(s, "fa {} {}", fa.use_count(), Arc::strong_count(&arc));
        let got = fa.into_arc();
        let _ = writeln!(s, "fa2 {} {}", got.is_some(), Arc::strong_count(&arc));
        let _ = writeln!(s, "fa3 {}", SharedPtr::<i32>::null().into_arc().is_none());
        // deleter
        let log = Arc::new(AtomicUsize::new(0));
        let l2 = log.clone();
        let dp = SharedPtr::with_deleter(41i32, move |v| {
            l2.store((*v + 1) as usize, Ordering::SeqCst);
        });
        let dp2 = dp.clone();
        let dw = dp.downgrade();
        let _ = writeln!(
            s,
            "dp {} {} {}",
            dp.use_count(),
            dw.use_count(),
            dw.expired()
        );
        let r = catch_unwind(AssertUnwindSafe(|| dp.clone().into_arc()));
        let _ = writeln!(s, "dp1 {} {}", ptext(r.err()), log.load(Ordering::SeqCst));
        drop(dp);
        let _ = writeln!(
            s,
            "dp2 {} {} {}",
            dp2.use_count(),
            log.load(Ordering::SeqCst),
            dw.lock().use_count()
        );
        drop(dp2);
        let _ = writeln!(
            s,
            "dp3 {} {} {}",
            dw.expired(),
            dw.use_count(),
            log.load(Ordering::SeqCst)
        );
        let _ = writeln!(s, "dp4 {}", dw.lock().is_null());
        // cyclic
        let cy = make_shared_cyclic(
            |w: &WeakPtr<(
                i32,
                std::sync::Mutex<Option<WeakPtr<(i32, std::sync::Mutex<Option<()>>)>>>,
            )>| {
                let _ = w.expired();
                (1, std::sync::Mutex::new(None))
            },
        );
        let _ = writeln!(s, "cy {}", cy.use_count());
        let mut inside_expired = None;
        let cb = SharedPtr::from_box_cyclic(|w: &WeakPtr<i32>| {
            inside_expired = Some((w.expired(), w.use_count(), w.lock().is_null()));
            Box::new(4)
        });
        let _ = writeln!(s, "cb {:?} {}", inside_expired, cb.use_count());
        pin("ptr_trace", &s, 0xd98e1d3e911fb1de);
    }

    #[test]
    fn b67_sh_utf8_replace_invalid() {
        let mut s = String::new();
        fn run_at(s: &mut String, b: &[u8]) {
            for rep in [0xFFFDu32, 0x3F, 0x80, 0x7FF, 0x800, 0x10000, 0x10FFFF] {
                let _ = writeln!(
                    s,
                    "{} {rep:x} {}",
                    lossy(b),
                    lossy(&utf8_replace_invalid(b, rep))
                );
            }
        }
        // every 1- and 2-byte combination
        for a in 0..=255u8 {
            run_at(&mut s, &[a]);
        }
        let mut x = 0u32;
        for a in 0..=255u8 {
            for b in (0..=255u8).step_by(1) {
                x += 1;
                if x % 3 == 0 {
                    run_at(&mut s, &[a, b]);
                }
            }
        }
        // 3- and 4-byte sequences over class representatives
        let reps = [
            0x00u8, 0x41, 0x7f, 0x80, 0x9f, 0xa0, 0xbf, 0xc0, 0xc1, 0xc2, 0xdf, 0xe0, 0xe1, 0xed,
            0xef, 0xf0, 0xf1, 0xf4, 0xf5, 0xf7, 0xf8, 0xff,
        ];
        for &a in &reps {
            for &b in &reps {
                for &c in &reps {
                    run_at(&mut s, &[a, b, c]);
                    for &d in &reps {
                        let _ =
                            writeln!(s, "{}", lossy(&utf8_replace_invalid(&[a, b, c, d], 0xFFFD)));
                        let _ = writeln!(
                            s,
                            "{}",
                            lossy(&utf8_replace_invalid(&[b'a', a, b, c, d, b'z'], 0x3F))
                        );
                    }
                }
            }
        }
        for t in [
            "",
            "plain ascii",
            "caf\u{e9} \u{20ac} \u{1f600} end",
            "\u{10ffff}\u{ffff}\u{7ff}\u{800}\u{10000}",
        ] {
            let mut v = t.as_bytes().to_vec();
            run_at(&mut s, &v);
            for cut in 0..v.len() {
                run_at(&mut s, &v[..cut]);
            }
            v.extend_from_slice(&[0xf0, 0x9f, 0x98]);
            run_at(&mut s, &v);
        }
        run_at(&mut s, &[0xed, 0xa0, 0x80]);
        run_at(&mut s, &[0xed, 0xbf, 0xbf]);
        run_at(&mut s, &[0xf4, 0x90, 0x80, 0x80]);
        run_at(&mut s, &[0xc0, 0x80]);
        run_at(&mut s, &[0xe0, 0x80, 0x80]);
        run_at(&mut s, &[0xf0, 0x80, 0x80, 0x80]);
        run_at(&mut s, &[0xf0, 0x8f, 0xbf, 0xbf]);
        pin("utf8_replace_invalid", &s, 0xeb3c0419b02053ca);
    }

    fn drive<W: JsonOut>(w: &mut W, kind: usize) {
        match kind {
            0 => {
                w.StartObject();
                w.Key(b"a");
                w.Int(-1);
                w.Key(b"b");
                w.StartArray();
                w.Uint(1);
                w.Int64(i64::MIN);
                w.Uint64(u64::MAX);
                w.Double(1.5);
                w.Double(f64::NAN);
                w.Double(f64::INFINITY);
                w.Double(-0.0);
                w.Bool(true);
                w.Bool(false);
                w.Null();
                w.EndArray();
                w.Key(b"c");
                w.StartObject();
                w.EndObject();
                w.Key(b"d");
                w.StartArray();
                w.EndArray();
                w.Key(b"e\"\\\n\t\r\x08\x0c\x01\x1f\x7f\xc3\xa9");
                w.String(b"v\"\\/\n\x00\x1b\xff");
                w.Key(b"f");
                w.StartArray();
                w.StartArray();
                w.StartObject();
                w.Key(b"g");
                w.StartArray();
                w.Int(1);
                w.EndArray();
                w.EndObject();
                w.EndArray();
                w.EndArray();
                w.EndObject();
            }
            1 => {
                w.StartArray();
                w.EndArray();
            }
            2 => {
                w.StartObject();
                w.EndObject();
            }
            3 => {
                w.String(b"root");
            }
            4 => {
                w.Double(123.456);
            }
            5 => {
                w.StartArray();
                w.Int(1);
                w.Int(2);
                w.StartArray();
                w.Int(3);
                w.EndArray();
                w.EndArray();
            }
            _ => {
                w.SetMaxDecimalPlaces(2);
                w.StartArray();
                for d in [
                    0.0,
                    1.0,
                    0.125,
                    1e-5,
                    123456.789,
                    1e21,
                    1e22,
                    5e-324,
                    1.7976931348623157e308,
                    -2.5e-7,
                ] {
                    w.Double(d);
                }
                w.EndArray();
            }
        }
    }

    #[test]
    fn b67_sh_rapidjson_writers_structures() {
        let mut s = String::new();
        for kind in 0..7 {
            let mut out: Vec<u8> = Vec::new();
            {
                let mut w = Writer::new(&mut out);
                drive(&mut w, kind);
                let _ = write!(s, "{} {} ", w.IsComplete(), w.GetMaxDecimalPlaces());
                w.Flush();
            }
            let _ = writeln!(s, "C{kind} {}", lossy(&out));
            for (ch, cnt) in [(b' ', 4u32), (b'\t', 1), (b' ', 2), (b' ', 0)] {
                let mut out: Vec<u8> = Vec::new();
                let mut w = PrettyWriter::new(&mut out);
                if (ch, cnt) != (b' ', 4) {
                    w.SetIndent(ch, cnt);
                }
                drive(&mut w, kind);
                let _ = write!(s, "{} ", w.IsComplete());
                let _ = writeln!(s, "P{kind} {ch} {cnt} {}", lossy(&out));
            }
        }
        // incomplete documents
        let mut out: Vec<u8> = Vec::new();
        let mut w = Writer::new(&mut out);
        let _ = write!(s, "{} ", w.IsComplete());
        w.StartArray();
        let _ = writeln!(s, "{}", w.IsComplete());
        let _ = writeln!(s, "{}", lossy(&out));
        // many doubles, shortest output
        let mut x: u64 = 0x1234_5678_9abc_def1;
        let mut out: Vec<u8> = Vec::new();
        {
            let mut w = Writer::new(&mut out);
            w.StartArray();
            for i in 0..3000 {
                x ^= x << 13;
                x ^= x >> 7;
                x ^= x << 17;
                let d = if i % 3 == 0 {
                    f64::from_bits(x)
                } else if i % 3 == 1 {
                    (x % 1_000_000) as f64 / 1000.0
                } else {
                    (x >> 12) as f64 * 1e-7
                };
                if i % 7 == 0 {
                    w.SetMaxDecimalPlaces((x % 30) as i32 + 1);
                }
                w.Double(d);
            }
            w.EndArray();
        }
        let _ = writeln!(s, "{}", String::from_utf8_lossy(&out));
        pin("rapidjson_writers", &s, 0x6d1b13e766ab10a4);
    }

    #[test]
    fn b67_sh_rapidjson_parse_errors() {
        let inputs: &[&str] = &[
            "",
            " ",
            "\t\n\r ",
            "x",
            "nul",
            "nulx",
            "n",
            "t",
            "tru",
            "trux",
            "f",
            "fals",
            "falsx",
            "null x",
            "[1] 2",
            "{} {}",
            "[",
            "[1",
            "[1,",
            "[1,]",
            "[,1]",
            "[1 2]",
            "[1;2]",
            "{",
            "{\"a",
            "{\"a\"",
            "{\"a\":",
            "{\"a\":1",
            "{\"a\":1,",
            "{\"a\":1,}",
            "{a:1}",
            "{1:1}",
            "{\"a\" 1}",
            "{\"a\";1}",
            "{\"a\":1 \"b\":2}",
            "{\"a\":1;}",
            "{,}",
            "[}",
            "{]",
            "\"",
            "\"abc",
            "\"abc\\",
            "\"\\x\"",
            "\"\\u\"",
            "\"\\u12\"",
            "\"\\u12G4\"",
            "\"\\ud800\"",
            "\"\\ud800x\"",
            "\"\\ud800\\x\"",
            "\"\\ud800\\u0041\"",
            "\"\\udc00\"",
            "\"\\ud800\\udc00\"",
            "\"\\uD83D\\uDE00\"",
            "\"\\u0000\"",
            "\"a\u{1}b\"",
            "\"a\nb\"",
            "\"\\\"\\\\\\/\\b\\f\\n\\r\\t\"",
            "\"\u{e9}\u{20ac}\u{1f600}\"",
            "-",
            "-x",
            "+1",
            ".5",
            "1.",
            "1.e1",
            "1e",
            "1e+",
            "1e-",
            "1ex",
            "0x1",
            "01",
            "-01",
            "1.5.5",
            "1e5e5",
            "1e309",
            "-1e309",
            "1e308",
            "1e-309",
            "1e999999999999",
            "1e-999999999999",
            "123456789012345678901234567890e280",
            "1e308x",
            "[1e309]",
            "{\"k\":1e309}",
            "[[[1]]",
            "[[[1]]]]",
            "[1,2,3,4,5,6,7,8,9,10]",
            "{\"a\":[{\"b\":null},true,false,\"s\",1.5e3,-7]}",
            "  [ 1 , 2 ]  ",
            "[\"a\",\"b\",",
            "[\"a\"\"b\"]",
            "nullnull",
            "[null,]",
            "[tru]",
            "[nul]",
            "{\"a\":tru}",
            "{\"a\":\"x\\q\"}",
            "{\"a\":\"\\ud800\"}",
            "{\"\\u00e9\":1}",
            "-0",
            "-0.0",
            "-0e0",
            "0e",
            "0.",
            "0.e",
            "00",
            "-00",
            "4294967296",
            "-2147483649",
            "18446744073709551616",
            "-9223372036854775809",
        ];
        let mut s = String::new();
        for i in inputs {
            let _ = writeln!(
                s,
                "{i:?} | {} || {}",
                parse_log(i.as_bytes(), None),
                parse_log(i.as_bytes(), Some(2))
            );
        }
        // raw byte inputs: invalid encodings, BOMs, UTF-16/32
        let raws: &[&[u8]] = &[
            b"\"\xff\"",
            b"\"\xc3\"",
            b"\"\xc3(\"",
            b"\"\xe2\x82\"",
            b"\"\xf0\x9f\x98\"",
            b"\"\xed\xa0\x80\"",
            b"\"\xc0\x80\"",
            b"\"\x80\"",
            b"\"\xf4\x90\x80\x80\"",
            b"\"\xe0\x80\x80\"",
            b"[\"a\xffb\"]",
            b"{\"\xff\":1}",
            b"\xef\xbb\xbf[1]",
            b"\xef\xbb\xbf",
            b"\xef\xbb",
            b"\xff\xfe[\x00",
            b"\xff\xfe[\x001\x00]\x00",
            b"\xfe\xff\x00[\x001\x00]",
            b"\xff\xfe\x00\x00[\x00\x00\x00]\x00\x00\x00",
            b"[\x001\x00]\x00",
            b"\x00[\x001\x00]",
            b"\"\x00",
            b"[1,\x002]",
        ];
        for r in raws {
            let _ = writeln!(s, "{} | {}", lossy(r), parse_log(r, None));
        }
        pin("rapidjson_parse_errors", &s, 0xb23f69a607767ba3);
    }

    #[test]
    fn b67_sh_sys_in6_and_helpers() {
        use crate::shim::sys::*;
        let mut s = String::new();
        let mut addrs: Vec<[u8; 16]> = vec![[0; 16], [0xff; 16]];
        let mut lo = [0u8; 16];
        lo[15] = 1;
        addrs.push(lo);
        lo[15] = 2;
        addrs.push(lo);
        lo[14] = 1;
        lo[15] = 1;
        addrs.push(lo);
        for b0 in [0u8, 0x20, 0xfc, 0xfe, 0xff] {
            for b1 in [0u8, 0x7f, 0x80, 0xb0, 0xbf, 0xc0, 0xff] {
                let mut a = [0u8; 16];
                a[0] = b0;
                a[1] = b1;
                addrs.push(a);
                a[15] = 1;
                addrs.push(a);
            }
        }
        for b10 in [0u8, 0xfe, 0xff] {
            for b11 in [0u8, 0xfe, 0xff] {
                for lead in [0u8, 1] {
                    let mut a = [0u8; 16];
                    a[0] = lead;
                    a[10] = b10;
                    a[11] = b11;
                    a[12..].copy_from_slice(&[1, 2, 3, 4]);
                    addrs.push(a);
                }
            }
        }
        for i in 0..16 {
            let mut a = [0u8; 16];
            a[i] = 1;
            addrs.push(a);
            let mut b = [0u8; 16];
            b[i] = 0xff;
            addrs.push(b);
        }
        for a in &addrs {
            let x = libc::in6_addr { s6_addr: *a };
            let _ = writeln!(
                s,
                "{} {} {} {} {} {}",
                lossy(a),
                IN6_IS_ADDR_UNSPECIFIED(&x) as u8,
                IN6_IS_ADDR_LOOPBACK(&x) as u8,
                IN6_IS_ADDR_MULTICAST(&x) as u8,
                IN6_IS_ADDR_LINKLOCAL(&x) as u8,
                IN6_IS_ADDR_V4MAPPED(&x) as u8
            );
        }
        for (c, t) in [(0, 0), (1, 2), (0x80, 0x1ff), (-1, -1), (255, 256)] {
            let _ = writeln!(s, "{}", QCMD(c, t));
        }
        let _ = writeln!(
            s,
            "{} {} {}",
            QIF_DQBLKSIZE_BITS, INET_ADDRSTRLEN, INET6_ADDRSTRLEN
        );
        pin("sys_in6", &s, 0x18ea312369aa1a79);
    }

    #[test]
    fn b67_sh_strings_needles_and_cstr() {
        use crate::shim::strings::*;
        let mut s = String::new();
        let hays: [&[u8]; 6] = [b"", b"a", b"abcabc", b"//x//", b"\xff\x00a", b"aaa"];
        let v: Vec<u8> = b"bc".to_vec();
        for h in hays {
            let _ = writeln!(
                s,
                "{} {} {} {} {} {} {} {} {} {} {} {}",
                lossy(h),
                sv_find(h, &b'a'),
                sv_find(h, &b'z'),
                sv_find(h, b"bc"),
                sv_find(h, &v),
                sv_find(h, &&b"c"[..]),
                sv_find(h, &[b'a', b'a']),
                sv_starts_with(h, &b'a') as u8,
                sv_starts_with(h, b"ab") as u8,
                sv_starts_with(h, &v) as u8,
                sv_ends_with(h, &b'c') as u8,
                sv_ends_with(h, &[b'/', b'/']) as u8
            );
            let _ = writeln!(
                s,
                "{} {} {} {}",
                sv_ends_with(h, &v) as u8,
                sv_ends_with(h, &&b""[..]) as u8,
                sv_starts_with(h, &Vec::<u8>::new()) as u8,
                sv_find(h, &Vec::<u8>::new())
            );
            let _ = writeln!(
                s,
                "{:?} {:?}",
                lossy(c_str(h).to_bytes()),
                lossy(h.c_str().to_bytes())
            );
            let hv = h.to_vec();
            let _ = writeln!(s, "{:?}", lossy(hv.c_str().to_bytes()));
        }
        pin("strings_needles", &s, 0x58a261745e26a0a2);
    }

    #[test]
    fn b67_sh_time_and_wide_and_ulp() {
        let mut s = String::new();
        let vals = [
            i64::MIN,
            i64::MIN + 1,
            -1_000_000_000_001,
            -1,
            0,
            1,
            999,
            1_000_001,
            i64::MAX / 3,
            i64::MAX - 1,
            i64::MAX,
        ];
        for &a in &vals {
            for &b in &[i64::MIN, -3, 0, 7, i64::MAX] {
                let _ = write!(
                    s,
                    "{:?} {:?} {:?} {:?} ",
                    (milliseconds(a) + milliseconds(b)).count(),
                    (seconds(a) - seconds(b)).count(),
                    (minutes(a) * b).count(),
                    nanoseconds::from(microseconds(a)).count()
                );
                let _ = write!(
                    s,
                    "{:?} {:?} ",
                    duration_cast::<seconds>(milliseconds(a)).count(),
                    duration_cast::<hours>(nanoseconds(b)).count()
                );
                let tp = time_point::<steady_clock>::new(nanoseconds(a));
                let mut t2 = tp + nanoseconds(b);
                t2 -= microseconds(b / 1000);
                t2 += seconds(b / 1_000_000_000);
                let _ = writeln!(
                    s,
                    "{} {} {}",
                    (tp - seconds(b)).time_since_epoch().count(),
                    t2.time_since_epoch().count(),
                    (t2 - tp).count()
                );
            }
            let _ = writeln!(
                s,
                "{:?} {:?} {:?} {} {}",
                hours(a).to_std(),
                seconds(a).to_std(),
                minutes(a).to_std(),
                seconds(a).count(),
                system_clock::to_time_t(time_point::<system_clock>::new(nanoseconds(a)))
            );
            let _ = writeln!(s, "{:?}", milliseconds::from_count(a).count());
        }
        // wide
        type W = UintWide<256>;
        let mut x: u64 = 0x9e3779b97f4a7c15;
        let mut next = || {
            x ^= x << 13;
            x ^= x >> 7;
            x ^= x << 17;
            x
        };
        for i in 0..200usize {
            let a = W::from_u64(next());
            let mut b = W::from(next());
            b <<= (i * 7) % 300;
            b += next();
            let mut c = b.clone();
            c >>= (i * 5) % 290;
            let m = {
                let mut m = W::from_u64(next() | 1);
                m <<= (i % 4) * 64;
                m += 3u64;
                m
            };
            let e = W::from_u64(next() % 5000);
            let r = powm(&a, &e, &m);
            let _ = writeln!(
                s,
                "{:?} {:?} {:?} {:?} {} {}",
                lossy(&a.to_be_bytes()),
                lossy(&b.to_be_bytes()),
                lossy(&c.to_be_bytes()),
                lossy(&r.to_be_bytes()),
                r.is_zero(),
                r.as_u64()
            );
        }
        let mut z = W::from_u64(u64::MAX);
        z <<= 256;
        let _ = writeln!(s, "{} {}", z.is_zero(), W::from_u64(5).as_u8());
        let mut z = W::from_u64(u64::MAX);
        z >>= 300;
        let _ = writeln!(s, "{}", z.is_zero());
        let h = W::from_hex_str("0xdeadbeefcafebabe0123456789abcdef");
        let _ = writeln!(s, "{}", lossy(&h.to_be_bytes()));
        let _ = writeln!(
            s,
            "{}",
            lossy(&W::from_be_bytes(&[1, 2, 3, 4, 5, 6, 7, 8, 9, 10]).to_be_bytes())
        );
        let one = UintWide::<64>::from_u64(1);
        let _ = writeln!(
            s,
            "{}",
            lossy(
                &powm(
                    &UintWide::<64>::from_u64(0),
                    &UintWide::<64>::from_u64(0),
                    &one
                )
                .to_be_bytes()
            )
        );
        let _ = writeln!(
            s,
            "{}",
            lossy(
                &powm(
                    &UintWide::<64>::from_u64(0),
                    &UintWide::<64>::from_u64(0),
                    &UintWide::<64>::from_u64(7)
                )
                .to_be_bytes()
            )
        );
        // gtest ULP
        use crate::shim::gtest::{double_almost_eq, float_almost_eq};
        let ds = [
            0.0f64,
            -0.0,
            1.0,
            -1.0,
            f64::MIN_POSITIVE,
            5e-324,
            -5e-324,
            f64::MAX,
            f64::MIN,
            f64::INFINITY,
            f64::NEG_INFINITY,
            f64::NAN,
            1e300,
            0.1 + 0.2,
            0.3,
        ];
        for &a in &ds {
            for &b in &ds {
                let _ = write!(s, "{}", double_almost_eq(a, b) as u8);
            }
            for k in [1i64, 3, 4, 5, 6] {
                let b = f64::from_bits((a.to_bits() as i64).wrapping_add(k) as u64);
                let c = f64::from_bits((a.to_bits() as i64).wrapping_sub(k) as u64);
                let _ = write!(
                    s,
                    " {}{}",
                    double_almost_eq(a, b) as u8,
                    double_almost_eq(c, a) as u8
                );
            }
            s.push('\n');
        }
        let fs = [
            0.0f32,
            -0.0,
            1.0,
            -1.0,
            f32::MIN_POSITIVE,
            1e-45,
            -1e-45,
            f32::MAX,
            f32::MIN,
            f32::INFINITY,
            f32::NEG_INFINITY,
            f32::NAN,
            0.1 + 0.2,
            0.3,
        ];
        for &a in &fs {
            for &b in &fs {
                let _ = write!(s, "{}", float_almost_eq(a, b) as u8);
            }
            for k in [1i32, 3, 4, 5, 6] {
                let b = f32::from_bits((a.to_bits() as i32).wrapping_add(k) as u32);
                let c = f32::from_bits((a.to_bits() as i32).wrapping_sub(k) as u32);
                let _ = write!(
                    s,
                    " {}{}",
                    float_almost_eq(a, b) as u8,
                    float_almost_eq(c, a) as u8
                );
            }
            s.push('\n');
        }
        let _ = from_chars_int::<u8>(b"1", 10);
        pin("time_wide_ulp", &s, 0x84d4d2ff668939f7);
    }
}
