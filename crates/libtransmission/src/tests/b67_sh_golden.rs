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
    pin("fmt_runtime_specs", &s, 0xd6d7447430118e5e);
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
