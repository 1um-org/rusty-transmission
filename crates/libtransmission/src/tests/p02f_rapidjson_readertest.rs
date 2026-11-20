#![allow(non_snake_case)]
#![allow(clippy::excessive_precision, clippy::approx_constant, clippy::eq_op)]
// PORT-02f: RapidJSON library tests, test/unittest/readertest.cpp (third-party/rapidjson), run against
// `crate::shim::rapidjson`. Expected values are copied from the C++ source (cpp:N = readertest.cpp line N);
// the double and number-error tables are extracted from the C++ rows mechanically (the cpp line is in each row).
//
// Translation notes:
// * The shim's reader always reads through `AutoUTFInputStream`, whose cursor is one code unit ahead of the
//   current character (see `variant_json.rs`, deviation variant_json.003). The C++ tests use `StringStream`, so an
//   error offset that C++ reports as `off` is `min(off + 1, len)` here (the prefetched position, clamped at the end
//   of the input). `auto_offset` applies that to the C++ value; the `s.Tell()` checks (`streamPos`) use the same
//   mapping: `is.Tell() == min(streamPos + 1, len)` (`check_error_pos`).
// * A C++ handler with `Default() { ADD_FAILURE(); return false; }` is a `Rec` handler: the test asserts the exact
//   event list, so any extra or missing event fails.
// * Only `ParseFlags::Default` and `StopWhenDone` exist. The shim reader always validates string encoding, so the
//   `kParseValidateEncodingFlag` cases are run with the default flags.
// * Left out (API not ported): kParseFullPrecisionFlag (all `fullPrecision` branches), kParseInsituFlag and
//   InsituStringStream, kParseIterativeFlag and the pull parser, kParseCommentsFlag, kParseTrailingCommasFlag,
//   kParseNumbersAsStringsFlag (RawNumber), kParseNanAndInfFlag, kParseEscapedApostropheFlag, other encodings as
//   target (UTF16/UTF32/ASCII readers, transcoding), custom streams (CustomStringStream, IStreamWrapper), the
//   private `SkipWhitespace`.
use crate::shim::rapidjson::ParseErrorCode::{self, *};
use crate::shim::rapidjson::{
    AutoUTFInputStream, Handler, JsonOut, MemoryStream, ParseFlags, Reader, SizeType, Writer,
};

#[derive(Clone, Debug, PartialEq)]
enum Ev {
    Null,
    Bool(bool),
    Int(i32),
    Uint(u32),
    Int64(i64),
    Uint64(u64),
    Double(f64),
    Str(Vec<u8>),
    Key(Vec<u8>),
    StartObject,
    EndObject(SizeType),
    StartArray,
    EndArray(SizeType),
}

/// Records every callback (the C++ handlers' `step_` counters and expected-value checks).
#[derive(Default)]
struct Rec {
    ev: Vec<Ev>,
}
impl Handler for Rec {
    fn Null(&mut self) -> bool {
        self.ev.push(Ev::Null);
        true
    }
    fn Bool(&mut self, b: bool) -> bool {
        self.ev.push(Ev::Bool(b));
        true
    }
    fn Int(&mut self, i: i32) -> bool {
        self.ev.push(Ev::Int(i));
        true
    }
    fn Uint(&mut self, u: u32) -> bool {
        self.ev.push(Ev::Uint(u));
        true
    }
    fn Int64(&mut self, i: i64) -> bool {
        self.ev.push(Ev::Int64(i));
        true
    }
    fn Uint64(&mut self, u: u64) -> bool {
        self.ev.push(Ev::Uint64(u));
        true
    }
    fn Double(&mut self, d: f64) -> bool {
        self.ev.push(Ev::Double(d));
        true
    }
    fn String(&mut self, s: &[u8], _copy: bool) -> bool {
        self.ev.push(Ev::Str(s.to_vec()));
        true
    }
    fn StartObject(&mut self) -> bool {
        self.ev.push(Ev::StartObject);
        true
    }
    fn Key(&mut self, s: &[u8], _copy: bool) -> bool {
        self.ev.push(Ev::Key(s.to_vec()));
        true
    }
    fn EndObject(&mut self, n: SizeType) -> bool {
        self.ev.push(Ev::EndObject(n));
        true
    }
    fn StartArray(&mut self) -> bool {
        self.ev.push(Ev::StartArray);
        true
    }
    fn EndArray(&mut self, n: SizeType) -> bool {
        self.ev.push(Ev::EndArray(n));
        true
    }
}

/// A handler that refuses event number `e` of `TerminateHandler<e>` (cpp:1761-1777):
/// 0 Null, 1 Bool, 2 Int, 3 Uint, 4 Int64, 5 Uint64, 6 Double, 8 String, 9 StartObject, 10 Key, 11 EndObject,
/// 12 StartArray, 13 EndArray (7 is RawNumber, which does not exist here).
struct Terminate(i32);
impl Handler for Terminate {
    fn Null(&mut self) -> bool {
        self.0 != 0
    }
    fn Bool(&mut self, _: bool) -> bool {
        self.0 != 1
    }
    fn Int(&mut self, _: i32) -> bool {
        self.0 != 2
    }
    fn Uint(&mut self, _: u32) -> bool {
        self.0 != 3
    }
    fn Int64(&mut self, _: i64) -> bool {
        self.0 != 4
    }
    fn Uint64(&mut self, _: u64) -> bool {
        self.0 != 5
    }
    fn Double(&mut self, _: f64) -> bool {
        self.0 != 6
    }
    fn String(&mut self, _: &[u8], _: bool) -> bool {
        self.0 != 8
    }
    fn StartObject(&mut self) -> bool {
        self.0 != 9
    }
    fn Key(&mut self, _: &[u8], _: bool) -> bool {
        self.0 != 10
    }
    fn EndObject(&mut self, _: SizeType) -> bool {
        self.0 != 11
    }
    fn StartArray(&mut self) -> bool {
        self.0 != 12
    }
    fn EndArray(&mut self, _: SizeType) -> bool {
        self.0 != 13
    }
}

/// `BaseReaderHandler<>`: every callback keeps the default (continue).
struct Base;
impl Handler for Base {}

struct Outcome {
    ok: bool,
    code: ParseErrorCode,
    offset: usize,
    /// `is.Tell()` after the parse (the C++ `s.Tell()`).
    pos: usize,
}

fn parse_with<H: Handler>(json: &[u8], h: &mut H, flags: ParseFlags) -> Outcome {
    let mut is = AutoUTFInputStream::new(MemoryStream::new(json));
    let mut reader = Reader::new();
    let ok = reader.Parse(&mut is, h, flags);
    Outcome {
        ok,
        code: reader.GetParseErrorCode(),
        offset: reader.GetErrorOffset(),
        pos: is.Tell(),
    }
}

fn events(json: &[u8]) -> Vec<Ev> {
    let mut h = Rec::default();
    let o = parse_with(json, &mut h, ParseFlags::Default);
    assert!(
        o.ok,
        "{:?}: {:?} at {}",
        String::from_utf8_lossy(json),
        o.code,
        o.offset
    );
    h.ev
}

/// The C++ error offset (StringStream) as the AutoUTFInputStream reader reports it.
fn auto_offset(cpp_offset: usize, len: usize) -> usize {
    (cpp_offset + 1).min(len)
}

/// TEST_ERROR / TEST_ARRAY_ERROR: `streamPos = errorOffset` (cpp:1087, 1255).
fn check_error(code: ParseErrorCode, json: &[u8], cpp_offset: usize, what: &str) {
    check_error_pos(code, json, cpp_offset, cpp_offset, what);
}

/// TEST_NUMBER_ERROR / TEST_STRING_ERROR (error code, offset and `s.Tell()` = `streamPos`).
fn check_error_pos(
    code: ParseErrorCode,
    json: &[u8],
    cpp_offset: usize,
    stream_pos: usize,
    what: &str,
) {
    let o = parse_with(json, &mut Base, ParseFlags::Default);
    assert!(!o.ok, "{what}: parse unexpectedly succeeded");
    assert_eq!(o.code, code, "{what}: code");
    assert_eq!(
        o.offset,
        auto_offset(cpp_offset, json.len()),
        "{what}: offset (cpp {cpp_offset})"
    );
    assert_eq!(
        o.pos,
        auto_offset(stream_pos, json.len()),
        "{what}: Tell (cpp streamPos {stream_pos})"
    );
}

/// gtest `EXPECT_DOUBLE_EQ`: equal within 4 units in the last place.
fn double_eq(a: f64, b: f64) -> bool {
    if a.is_nan() || b.is_nan() {
        return false;
    }
    fn biased(d: f64) -> u64 {
        let u = d.to_bits();
        if u & (1 << 63) != 0 {
            (!u).wrapping_add(1)
        } else {
            u | (1 << 63)
        }
    }
    let (x, y) = (biased(a), biased(b));
    (if x >= y { x - y } else { y - x }) <= 4
}

/// `*dtoa(d, buffer) = '\0'` through the public writer.
fn dtoa(d: f64) -> String {
    let mut out: Vec<u8> = Vec::new();
    {
        let mut w = Writer::new(&mut out);
        w.Double(d);
    }
    String::from_utf8(out).unwrap()
}

/// cpp:130 `Random`
struct Random(u32);
impl Random {
    fn call(&mut self) -> u32 {
        self.0 = 214013u32.wrapping_mul(self.0).wrapping_add(2531011);
        self.0
    }
}

// cpp:52 TEST(Reader, ParseTrue)
#[test]
fn Reader_ParseTrue() {
    assert_eq!(events(b"true"), vec![Ev::Bool(true)]);
}

// cpp:60 TEST(Reader, ParseFalse)
#[test]
fn Reader_ParseFalse() {
    assert_eq!(events(b"false"), vec![Ev::Bool(false)]);
}

// cpp:113 TEST(Reader, ParseNumber_Integer)
#[test]
fn Reader_ParseNumber_Integer() {
    let one = |s: &str, want: Ev| assert_eq!(events(s.as_bytes()), vec![want], "{s}");
    one("0", Ev::Uint(0)); // cpp:124
    one("123", Ev::Uint(123));
    one("2147483648", Ev::Uint(2147483648));
    one("4294967295", Ev::Uint(4294967295));
    one("-123", Ev::Int(-123)); // cpp:129
    one("-2147483648", Ev::Int(0x8000_0000u32 as i32));
    one("4294967296", Ev::Uint64(1 << 32)); // cpp:132
    one("18446744073709551615", Ev::Uint64(0xFFFF_FFFF_FFFF_FFFF));
    one("-2147483649", Ev::Int64(0xFFFF_FFFF_7FFF_FFFFu64 as i64)); // cpp:135
    one(
        "-9223372036854775808",
        Ev::Int64(0x8000_0000_0000_0000u64 as i64),
    );

    // Random test for uint32_t/int32_t (cpp:139-158)
    let mut r = Random(0);
    for _ in 0..100000 {
        let u = r.call();
        one(&u.to_string(), Ev::Uint(u));
        let i = u as i32;
        if i < 0 {
            one(&i.to_string(), Ev::Int(i));
        }
    }
    // Random test for uint64_t/int64_t (cpp:160-183)
    let mut r = Random(0);
    for _ in 0..100000 {
        let mut u = (r.call() as u64) << 32;
        u |= r.call() as u64;
        if u > 4294967295 {
            one(&u.to_string(), Ev::Uint64(u));
        }
        let i = u as i64;
        if i < -2147483648i64 {
            one(&i.to_string(), Ev::Int64(i));
        }
    }
}

/// TEST_DOUBLE with `fullPrecision == false` (cpp:189-206): one `Double` event, same sign, `EXPECT_DOUBLE_EQ`.
fn check_double(s: &str, want: f64, what: &str) {
    let ev = events(s.as_bytes());
    let [Ev::Double(got)] = ev[..] else {
        panic!("{what}: events {ev:?}");
    };
    assert_eq!(
        want.is_sign_negative(),
        got.is_sign_negative(),
        "{what}: sign of {s}"
    );
    assert!(
        double_eq(want, got),
        "{what}: {s}: want {want:e}, got {got:e}"
    );
}

const DOUBLE_ROWS: &[(&str, f64, u32)] = &[
    ("0.0", 0.0, 208),
    ("-0.0", -0.0, 209),
    ("0e100", 0.0, 210),
    ("1.0", 1.0, 211),
    ("-1.0", -1.0, 212),
    ("1.5", 1.5, 213),
    ("-1.5", -1.5, 214),
    ("3.1416", 3.1416, 215),
    ("1E10", 1E10, 216),
    ("1e10", 1e10, 217),
    ("1E+10", 1E+10, 218),
    ("1E-10", 1E-10, 219),
    ("-1E10", -1E10, 220),
    ("-1e10", -1e10, 221),
    ("-1E+10", -1E+10, 222),
    ("-1E-10", -1E-10, 223),
    ("1.234E+10", 1.234E+10, 224),
    ("1.234E-10", 1.234E-10, 225),
    ("1.79769e+308", 1.79769e+308, 226),
    ("2.22507e-308", 2.22507e-308, 227),
    ("-1.79769e+308", -1.79769e+308, 228),
    ("-2.22507e-308", -2.22507e-308, 229),
    ("4.9406564584124654e-324", 4.9406564584124654e-324, 230),
    ("2.2250738585072009e-308", 2.2250738585072009e-308, 231),
    ("2.2250738585072014e-308", 2.2250738585072014e-308, 232),
    ("1.7976931348623157e+308", 1.7976931348623157e+308, 233),
    ("1e-10000", 0.0, 234),
    ("18446744073709551616", 18446744073709551616.0, 235),
    ("-9223372036854775809", -9223372036854775809.0, 236),
    ("0.9868011474609375", 0.9868011474609375, 237),
    ("123e34", 123e34, 238),
    ("45913141877270640000.0", 45913141877270640000.0, 239),
    ("2.2250738585072011e-308", 2.2250738585072011e-308, 240),
    ("1e-00011111111111", 0.0, 241),
    ("-1e-00011111111111", -0.0, 242),
    ("1e-214748363", 0.0, 243),
    ("1e-214748364", 0.0, 244),
    ("1e-21474836311", 0.0, 245),
    ("1.00000000001e-2147483638", 0.0, 246),
    ("0.017976931348623157e+310", 1.7976931348623157e+308, 247),
    ("128.74836467836484838364836483643636483648e-336", 0.0, 248),
    ("0.184467440737095516159", 0.184467440737095516159, 249),
    ("2.2250738585072012e-308", 2.2250738585072014e-308, 255),
    ("2.22507385850720113605740979670913197593481954635164564e-308", 2.2250738585072009e-308, 259),
    ("2.22507385850720113605740979670913197593481954635164565e-308", 2.2250738585072014e-308, 260),
    ("0.999999999999999944488848768742172978818416595458984375", 1.0, 264),
    ("0.999999999999999944488848768742172978818416595458984374", 0.99999999999999989, 265),
    ("0.999999999999999944488848768742172978818416595458984376", 1.0, 266),
    ("1.00000000000000011102230246251565404236316680908203125", 1.0, 268),
    ("1.00000000000000011102230246251565404236316680908203124", 1.0, 269),
    ("1.00000000000000011102230246251565404236316680908203126", 1.00000000000000022, 270),
    ("72057594037927928.0", 72057594037927928.0, 274),
    ("72057594037927936.0", 72057594037927936.0, 275),
    ("72057594037927932.0", 72057594037927936.0, 276),
    ("7205759403792793199999e-5", 72057594037927928.0, 277),
    ("7205759403792793200001e-5", 72057594037927936.0, 278),
    ("9223372036854774784.0", 9223372036854774784.0, 280),
    ("9223372036854775808.0", 9223372036854775808.0, 281),
    ("9223372036854775296.0", 9223372036854775808.0, 282),
    ("922337203685477529599999e-5", 9223372036854774784.0, 283),
    ("922337203685477529600001e-5", 9223372036854775808.0, 284),
    ("10141204801825834086073718800384", 10141204801825834086073718800384.0, 286),
    ("10141204801825835211973625643008", 10141204801825835211973625643008.0, 287),
    ("10141204801825834649023672221696", 10141204801825835211973625643008.0, 288),
    ("1014120480182583464902367222169599999e-5", 10141204801825834086073718800384.0, 289),
    ("1014120480182583464902367222169600001e-5", 10141204801825835211973625643008.0, 290),
    ("5708990770823838890407843763683279797179383808", 5708990770823838890407843763683279797179383808.0, 292),
    ("5708990770823839524233143877797980545530986496", 5708990770823839524233143877797980545530986496.0, 293),
    ("5708990770823839207320493820740630171355185152", 5708990770823839524233143877797980545530986496.0, 294),
    ("5708990770823839207320493820740630171355185151999e-3", 5708990770823838890407843763683279797179383808.0, 295),
    ("5708990770823839207320493820740630171355185152001e-3", 5708990770823839524233143877797980545530986496.0, 296),
    ("2.225073858507201136057409796709131975934819546351645648023426109724822222021076945516529523908135087914149158913039621106870086438694594645527657207407820621743379988141063267329253552286881372149012981122451451889849057222307285255133155755015914397476397983411801999323962548289017107081850690630666655994938275772572015763062690663332647565300009245888316433037779791869612049497390377829704905051080609940730262937128958950003583799967207254304360284078895771796150945516748243471030702609144621572289880258182545180325707018860872113128079512233426288368622321503775666622503982534335974568884423900265498198385487948292206894721689831099698365846814022854243330660339850886445804001034933970427567186443383770486037861622771738545623065874679014086723327636718751234567890123456789012345678901e-308", 2.2250738585072014e-308, 308),
    ("7.450580596923828e-9", 7.450580596923828e-9, 356),
    ("0e100", 0.0, 385),
    ("128.74836467836484838364836483643636483648e-336", 0.0, 388),
    ("6223372036854775296.170151272368547354737253685475529337203685468547752975223373720170151233720097201372368547312337203687203685423685473724737236837236775297525854775297525472975254737236873720170151235473783723677529752585477247372368372368547354737253685475529752", 6223372036854775808.0, 391),
];

const NUMBER_ERROR_ROWS: &[(ParseErrorCode, &str, usize, usize, u32)] = &[
    (kParseErrorNumberTooBig, "1e309", 0, 5, 655),
    (kParseErrorNumberMissFraction, "1.", 2, 2, 658),
    (kParseErrorNumberMissFraction, "1.a", 2, 2, 659),
    (kParseErrorNumberMissExponent, "1e", 2, 2, 662),
    (kParseErrorNumberMissExponent, "1e_", 2, 2, 663),
    (kParseErrorNumberTooBig, "1.8e308", 0, 7, 666),
    (kParseErrorNumberTooBig, "5e308", 0, 5, 667),
    (kParseErrorNumberTooBig, "1e309", 0, 5, 668),
    (kParseErrorNumberTooBig, "1.0e310", 0, 7, 669),
    (kParseErrorNumberTooBig, "1.00e310", 0, 8, 670),
    (kParseErrorNumberTooBig, "-1.8e308", 0, 8, 671),
    (kParseErrorNumberTooBig, "-1e309", 0, 6, 672),
    (kParseErrorNumberTooBig, "2e308", 0, 5, 675),
    (kParseErrorNumberTooBig, "8847432036854773723683723677529854735473725368547554755293372036854685477529752529337203685468547770151233720097201372368547312337203687203685423685123372036872036854737247372368372367752975258547752975254729752547372368737201701512354737837236737247372368772473723683723456789012E66", 0, 283, 678),
    (kParseErrorNumberTooBig, "1.79769313486231590772930519078902473361797697894230657273430081157732675805500963132708477322407536021120113879871393357658789768814416622492847430639474124377767893424865485276302219601246094119453082952085005768838150682342462881473913110540827237163350510684586298239947245938479716304835356329624224137216e+308", 0, 315, 693),
    (kParseErrorNumberTooBig, "1000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000001", 0, 310, 739),
];

// cpp:588 TEST(Reader, ParseNumber_NormalPrecisionDouble) = TestParseDouble<false> (cpp:187-586)
#[test]
fn Reader_ParseNumber_NormalPrecisionDouble() {
    for &(s, want, line) in DOUBLE_ROWS {
        check_double(s, want, &format!("cpp:{line}"));
    }
    // '1' followed by 308 '0' (cpp:298-305)
    let n1e308 = format!("1{}", "0".repeat(308));
    check_double(&n1e308, 1E308, "cpp:304");

    // Exhaustively test different exponents with random significant (cpp:320-353)
    let mut r = Random(0);
    for exp in 0u64..2047 {
        for _ in 0..100 {
            let mut u = (exp << 52) | ((r.call() & 0x000F_FFFF) as u64) << 32;
            u |= r.call() as u64;
            let d = f64::from_bits(u);
            check_double(&dtoa(d), d, &format!("cpp:339 exp {exp}"));
        }
    }

    // Issue #340 (cpp:355-382)
    let mut d = 1.0f64;
    for i in 0..324 {
        check_double(&dtoa(d), d, &format!("cpp:366 step {i}"));
        d *= 0.5;
    }
}

// cpp:596 TEST(Reader, ParseNumber_NormalPrecisionError): the C++ only prints the ULP statistics; the parse must
// succeed with one Double event for each of the 1000000 random normal doubles.
#[test]
fn Reader_ParseNumber_NormalPrecisionError() {
    let mut r = Random(0);
    for _ in 0..1_000_000u32 {
        let mut d;
        loop {
            let mut u = (r.call() as u64) << 32;
            u |= r.call() as u64;
            d = f64::from_bits(u);
            if !(d.is_nan() || d.is_infinite() || !d.is_normal()) {
                break;
            }
        }
        let ev = events(dtoa(d).as_bytes());
        assert!(matches!(ev[..], [Ev::Double(_)]), "{d:e}: {ev:?}");
    }
}

// cpp:748 TEST(Reader, ParseNumberError_NormalPrecisionDouble) = TestParseNumberError<false> (cpp:630-746)
#[test]
fn Reader_ParseNumberError_NormalPrecisionDouble() {
    // '1' followed by 309 '0' (cpp:647-654)
    let n1e309 = format!("1{}", "0".repeat(309));
    check_error_pos(
        kParseErrorNumberTooBig,
        n1e309.as_bytes(),
        0,
        310,
        "cpp:653",
    );
    for &(code, s, off, pos, line) in NUMBER_ERROR_ROWS {
        check_error_pos(code, s.as_bytes(), off, pos, &format!("cpp:{line}"));
    }
}

fn one_string(json: &[u8]) -> Vec<u8> {
    let ev = events(json);
    let [Ev::Str(s)] = &ev[..] else {
        panic!("events {ev:?}");
    };
    s.clone()
}

// cpp:783 TEST(Reader, ParseString): the UTF8 rows, parsed without insitu (cpp:794-799); the UTF16/UTF32 rows and the
// insitu half need other encodings / kParseInsituFlag.
#[test]
fn Reader_ParseString() {
    let rows: &[(&[u8], &str)] = &[
        (b"", "\"\""),                                            // cpp:823
        (b"Hello", "\"Hello\""),                                  // cpp:824
        (b"Hello\nWorld", "\"Hello\\nWorld\""),                   // cpp:825
        (b"\"\\/\x08\x0c\n\r\t", "\"\\\"\\\\/\\b\\f\\n\\r\\t\""), // cpp:826
        (b"\x24", "\"\\u0024\""),                                 // cpp:827 Dollar sign U+0024
        (b"\xC2\xA2", "\"\\u00A2\""),                             // cpp:828 Cents sign U+00A2
        (b"\xE2\x82\xAC", "\"\\u20AC\""),                         // cpp:829 Euro sign U+20AC
        (b"\xF0\x9D\x84\x9E", "\"\\uD834\\uDD1E\""),              // cpp:830 G clef sign U+1D11E
    ];
    for &(want, json) in rows {
        assert_eq!(one_string(json.as_bytes()), want, "{json}");
    }
    // Support of null character in string (cpp:856-865)
    let got = one_string(b"\"Hello\\u0000World\"");
    assert_eq!(got, b"Hello\0World");
    assert_eq!(got.len(), 11);
}

// cpp:890 TEST(Reader, ParseString_NonDestructive)
#[test]
fn Reader_ParseString_NonDestructive() {
    let got = one_string(b"\"Hello\\nWorld\"");
    assert_eq!(got, b"Hello\nWorld");
    assert_eq!(got.len(), 11);
}

// cpp:908 TEST(Reader, ParseString_Error): UTF8 input (the shim reader always validates).
#[test]
fn Reader_ParseString_Error() {
    // Invalid escape character in string (cpp:935)
    check_error_pos(
        kParseErrorStringEscapeInvalid,
        b"[\"\\a\"]",
        2,
        3,
        "cpp:935",
    );
    // Incorrect hex digit after \\u escape in string (cpp:938)
    check_error_pos(
        kParseErrorStringUnicodeEscapeInvalidHex,
        b"[\"\\uABCG\"]",
        2,
        7,
        "cpp:938",
    );
    // Quotation in \\u escape in string (Issue #288) (cpp:941-942)
    check_error_pos(
        kParseErrorStringUnicodeEscapeInvalidHex,
        b"[\"\\uaaa\"]",
        2,
        7,
        "cpp:941",
    );
    check_error_pos(
        kParseErrorStringUnicodeEscapeInvalidHex,
        b"[\"\\uD800\\uFFF\"]",
        2,
        13,
        "cpp:942",
    );
    // The surrogate pair in string is invalid (cpp:945-946)
    check_error_pos(
        kParseErrorStringUnicodeSurrogateInvalid,
        b"[\"\\uD800X\"]",
        2,
        8,
        "cpp:945",
    );
    check_error_pos(
        kParseErrorStringUnicodeSurrogateInvalid,
        b"[\"\\uD800\\uFFFF\"]",
        2,
        14,
        "cpp:946",
    );
    // Single low surrogate pair in string is invalid (cpp:949)
    check_error_pos(
        kParseErrorStringUnicodeSurrogateInvalid,
        b"[\"\\udc4d\"]",
        2,
        8,
        "cpp:949",
    );
    // Missing a closing quotation mark in string (cpp:952)
    check_error_pos(
        kParseErrorStringMissQuotationMark,
        b"[\"Test]",
        7,
        7,
        "cpp:952",
    );

    // http://www.cl.cam.ac.uk/~mgk25/ucs/examples/UTF-8-test.txt

    // 3.1 Unexpected continuation bytes (cpp:959-968): error code only
    for c in 0x80u8..=0xBF {
        let o = parse_with(&[b'[', b'"', c, b'"', b']'], &mut Base, ParseFlags::Default);
        assert_eq!(o.code, kParseErrorStringInvalidEncoding, "cpp:963 c={c:#x}");
    }
    // 3.2 Lonely start characters, 3.5 Impossible bytes (cpp:971-988)
    for c in 0xC0u8..=0xFF {
        let stream_pos = match c {
            0xC0..=0xC1 => 3,
            0xC2..=0xDF => 4,
            0xE0..=0xEF => 5,
            0xF0..=0xF4 => 6,
            _ => 3,
        }; // cpp:975-984
        check_error_pos(
            kParseErrorStringInvalidEncoding,
            &[b'[', b'"', c, b' ', b'"', b']'],
            2,
            stream_pos,
            &format!("cpp:986 c={c:#x}"),
        );
    }
    // 3.6 Lonely start characters near the end of the input (cpp:991-1006)
    for c in 0xC0u8..=0xFF {
        let stream_pos = match c {
            0xC0..=0xC1 => 2,
            0xC2..=0xDF => 3,
            0xE0..=0xF4 => 4,
            _ => 2,
        }; // cpp:995-1002
        check_error_pos(
            kParseErrorStringInvalidEncoding,
            &[b'"', c, b'"'],
            1,
            stream_pos,
            &format!("cpp:1004 c={c:#x}"),
        );
    }

    // TEST_STRINGENCODING_ERROR rows (cpp:1011-1034): UTF8 input must give kParseErrorStringInvalidEncoding
    let bad_utf8: &[&[u8]] = &[
        b"[\"\xC0\xAF\"]",         // 4.1 cpp:1011
        b"[\"\xE0\x80\xAF\"]",     // cpp:1012
        b"[\"\xF0\x80\x80\xAF\"]", // cpp:1013
        b"[\"\xC1\xBF\"]",         // 4.2 cpp:1016
        b"[\"\xE0\x9F\xBF\"]",     // cpp:1017
        b"[\"\xF0\x8F\xBF\xBF\"]", // cpp:1018
        b"[\"\xC0\x80\"]",         // 4.3 cpp:1021
        b"[\"\xE0\x80\x80\"]",     // cpp:1022
        b"[\"\xF0\x80\x80\x80\"]", // cpp:1023
        b"[\"\xED\xA0\x80\"]",     // 5.1 cpp:1028
        b"[\"\xED\xAD\xBF\"]",     // cpp:1029
        b"[\"\xED\xAE\x80\"]",     // cpp:1030
        b"[\"\xED\xAF\xBF\"]",     // cpp:1031
        b"[\"\xED\xB0\x80\"]",     // cpp:1032
        b"[\"\xED\xBE\x80\"]",     // cpp:1033
        b"[\"\xED\xBF\xBF\"]",     // cpp:1034
    ];
    for &e in bad_utf8 {
        let o = parse_with(e, &mut Base, ParseFlags::Default);
        assert_eq!(o.code, kParseErrorStringInvalidEncoding, "{e:x?}");
    }
    // Malformed UTF-16 (cpp:1037-1038) and UTF-32 (cpp:1041) sequences: the C++ reads them with a fixed UTF16/UTF32
    // reader; here the input is detected as UTF-16LE / UTF-32LE by AutoUTFInputStream (first four bytes).
    let utf16 = |units: &[u16]| -> Vec<u8> { units.iter().flat_map(|u| u.to_le_bytes()).collect() };
    for units in [
        [
            b'[' as u16,
            b'"' as u16,
            0xDC00,
            0xDC00,
            b'"' as u16,
            b']' as u16,
        ],
        [
            b'[' as u16,
            b'"' as u16,
            0xD800,
            0xD800,
            b'"' as u16,
            b']' as u16,
        ],
    ] {
        let o = parse_with(&utf16(&units), &mut Base, ParseFlags::Default);
        assert_eq!(o.code, kParseErrorStringInvalidEncoding, "{units:x?}");
    }
    let utf32: Vec<u8> = [b'[' as u32, b'"' as u32, 0x110000, b'"' as u32, b']' as u32]
        .iter()
        .flat_map(|u| u.to_le_bytes())
        .collect();
    let o = parse_with(&utf32, &mut Base, ParseFlags::Default);
    assert_eq!(o.code, kParseErrorStringInvalidEncoding, "cpp:1041");
}

// cpp:1064 TEST(Reader, ParseEmptyArray)
#[test]
fn Reader_ParseEmptyArray() {
    assert_eq!(events(b"[ ] "), vec![Ev::StartArray, Ev::EndArray(0)]);
}

// cpp:1074 TEST(Reader, ParseArray)
#[test]
fn Reader_ParseArray() {
    assert_eq!(
        events(b"[1, 2, 3, 4]"),
        vec![
            Ev::StartArray,
            Ev::Uint(1),
            Ev::Uint(2),
            Ev::Uint(3),
            Ev::Uint(4),
            Ev::EndArray(4)
        ]
    );
}

// cpp:1084 TEST(Reader, ParseArray_Error)
#[test]
fn Reader_ParseArray_Error() {
    // Missing a comma or ']' after an array element (cpp:1100-1102)
    check_error(
        kParseErrorArrayMissCommaOrSquareBracket,
        b"[1",
        2,
        "cpp:1100",
    );
    check_error(
        kParseErrorArrayMissCommaOrSquareBracket,
        b"[1}",
        2,
        "cpp:1101",
    );
    check_error(
        kParseErrorArrayMissCommaOrSquareBracket,
        b"[1 2]",
        3,
        "cpp:1102",
    );
    // Array cannot have a trailing comma (without kParseTrailingCommasFlag) (cpp:1106)
    check_error(kParseErrorValueInvalid, b"[1,]", 3, "cpp:1106");
}

/// ParseObjectHandler's expected sequence (cpp:1111-1153): 20 steps, 7 members, 3 elements.
fn parse_object_events() -> Vec<Ev> {
    let k = |s: &str| Ev::Key(s.as_bytes().to_vec());
    vec![
        Ev::StartObject,
        k("hello"),
        Ev::Str(b"world".to_vec()),
        k("t"),
        Ev::Bool(true),
        k("f"),
        Ev::Bool(false),
        k("n"),
        Ev::Null,
        k("i"),
        Ev::Uint(123),
        k("pi"),
        Ev::Double(3.1416),
        k("a"),
        Ev::StartArray,
        Ev::Uint(1),
        Ev::Uint(2),
        Ev::Uint(3),
        Ev::EndArray(3),
        Ev::EndObject(7),
    ]
}

// cpp:1155 TEST(Reader, ParseObject): the "Normal" half (cpp:1169-1176); the insitu half needs kParseInsituFlag.
#[test]
fn Reader_ParseObject() {
    let json = b"{ \"hello\" : \"world\", \"t\" : true , \"f\" : false, \"n\": null, \"i\":123, \"pi\": 3.1416, \"a\":[1, 2, 3] } ";
    let got = events(json);
    assert_eq!(got.len(), 20); // cpp:1175
    let want = parse_object_events();
    for (g, w) in got.iter().zip(&want) {
        match (g, w) {
            (Ev::Double(a), Ev::Double(b)) => assert!(double_eq(*a, *b)), // EXPECT_DOUBLE_EQ (cpp:1133)
            _ => assert_eq!(g, w),
        }
    }
}

// cpp:1189 TEST(Reader, Parse_EmptyObject)
#[test]
fn Reader_Parse_EmptyObject() {
    assert_eq!(events(b"{ } "), vec![Ev::StartObject, Ev::EndObject(0)]);
}

// cpp:1222 TEST(Reader, Parse_MultipleRoot) = TestMultipleRoot<kParseStopWhenDoneFlag> (cpp:1209-1220)
#[test]
fn Reader_Parse_MultipleRoot() {
    let mut is = AutoUTFInputStream::new(MemoryStream::new(b"{}[] a"));
    let mut reader = Reader::new();
    let mut h = Rec::default();
    assert!(reader.Parse(&mut is, &mut h, ParseFlags::StopWhenDone));
    assert_eq!(h.ev.len(), 2);
    assert!(reader.Parse(&mut is, &mut h, ParseFlags::StopWhenDone));
    assert_eq!(h.ev.len(), 4);
    assert_eq!(is.Take(), u32::from(b' '));
    assert_eq!(is.Take(), u32::from(b'a'));
}

// cpp:1267 TEST(Reader, ParseDocument_Error)
#[test]
fn Reader_ParseDocument_Error() {
    // The document is empty (cpp:1269-1271)
    check_error(kParseErrorDocumentEmpty, b"", 0, "cpp:1269");
    check_error(kParseErrorDocumentEmpty, b" ", 1, "cpp:1270");
    check_error(kParseErrorDocumentEmpty, b" \n", 2, "cpp:1271");
    // The document root must not follow by other values (cpp:1274-1277)
    check_error(kParseErrorDocumentRootNotSingular, b"[] 0", 3, "cpp:1274");
    check_error(kParseErrorDocumentRootNotSingular, b"{} 0", 3, "cpp:1275");
    check_error(
        kParseErrorDocumentRootNotSingular,
        b"null []",
        5,
        "cpp:1276",
    );
    check_error(kParseErrorDocumentRootNotSingular, b"0 {}", 2, "cpp:1277");
}

// cpp:1280 TEST(Reader, ParseValue_Error)
#[test]
fn Reader_ParseValue_Error() {
    check_error(kParseErrorValueInvalid, b"nulL", 3, "cpp:1282");
    check_error(kParseErrorValueInvalid, b"truE", 3, "cpp:1283");
    check_error(kParseErrorValueInvalid, b"falsE", 4, "cpp:1284");
    check_error(kParseErrorValueInvalid, b"a]", 0, "cpp:1285");
    check_error(kParseErrorValueInvalid, b".1", 0, "cpp:1286");
}

// cpp:1289 TEST(Reader, ParseObject_Error)
#[test]
fn Reader_ParseObject_Error() {
    // Missing a name for object member (cpp:1291-1299)
    for (s, line) in [
        ("{1}", 1291),
        ("{:1}", 1292),
        ("{null:1}", 1293),
        ("{true:1}", 1294),
        ("{false:1}", 1295),
        ("{1:1}", 1296),
        ("{[]:1}", 1297),
        ("{{}:1}", 1298),
        ("{xyz:1}", 1299),
    ] {
        check_error(
            kParseErrorObjectMissName,
            s.as_bytes(),
            1,
            &format!("cpp:{line}"),
        );
    }
    // Missing a colon after a name of object member (cpp:1302-1303)
    check_error(kParseErrorObjectMissColon, b"{\"a\" 1}", 5, "cpp:1302");
    check_error(kParseErrorObjectMissColon, b"{\"a\",1}", 4, "cpp:1303");
    // Must be a comma or '}' after an object member (cpp:1306)
    check_error(
        kParseErrorObjectMissCommaOrCurlyBracket,
        b"{\"a\":1]",
        6,
        "cpp:1306",
    );
    // Object cannot have a trailing comma (without kParseTrailingCommasFlag) (cpp:1310)
    check_error(kParseErrorObjectMissName, b"{\"a\":1,}", 7, "cpp:1310");
    // This tests that MemoryStream is checking the length in Peek() (cpp:1313-1319): `MemoryStream ms("{\"a\"", 1)`
    let o = parse_with(&b"{\"a\""[..1], &mut Base, ParseFlags::StopWhenDone);
    assert!(!o.ok);
    assert_eq!(o.code, kParseErrorObjectMissName);
}

// cpp:1754 TEST(Reader, BaseReaderHandler_Default)
#[test]
fn Reader_BaseReaderHandler_Default() {
    let json = b"[null, true, -1, 1, -1234567890123456789, 1234567890123456789, 3.14, \"s\", { \"a\" : 1 }]";
    assert!(parse_with(json, &mut Base, ParseFlags::Default).ok);
}

// cpp:1788 TEST(Reader, ParseTerminationByHandler)
#[test]
fn Reader_ParseTerminationByHandler() {
    let rows: [(i32, &str, u32); 16] = [
        (0, "[null", 1789),
        (1, "[true", 1790),
        (1, "[false", 1791),
        (2, "[-1", 1792),
        (3, "[1", 1793),
        (4, "[-1234567890123456789", 1794),
        (5, "[1234567890123456789", 1795),
        (6, "[0.5]", 1796),
        // RawNumber() is never called
        (8, "[\"a\"", 1798),
        (9, "[{", 1799),
        (10, "[{\"a\"", 1800),
        (11, "[{}", 1801),
        (11, "[{\"a\":1}", 1802), // non-empty object
        (12, "{\"a\":[", 1803),
        (13, "{\"a\":[]", 1804),
        (13, "{\"a\":[1]", 1805), // non-empty array
    ];
    for (e, json, line) in rows {
        let o = parse_with(json.as_bytes(), &mut Terminate(e), ParseFlags::Default);
        assert!(!o.ok, "cpp:{line}");
        assert_eq!(o.code, kParseErrorTermination, "cpp:{line}");
    }
}

// cpp:1859 TEST(Reader, InlineCommentsAreDisabledByDefault)
#[test]
fn Reader_InlineCommentsAreDisabledByDefault() {
    let json = b"{/* Inline comment. */\"hello\" : \"world\", \"t\" : true, \"f\" : false, \"n\": null, \"i\":123, \"pi\": 3.1416, \"a\":[1, 2, 3] }";
    assert!(!parse_with(json, &mut Rec::default(), ParseFlags::Default).ok); // cpp:1866
    let json = b"{\"hello\" : /* Multiline comment starts here\n continues here\n and ends here */\"world\", \"t\" :true , \"f\" : false, \"n\": null, \"i\":123, \"pi\": 3.1416, \"a\":[1, 2, 3] }";
    assert!(!parse_with(json, &mut Rec::default(), ParseFlags::Default).ok); // cpp:1878
}

// cpp:1882 TEST(Reader, OnelineCommentsAreDisabledByDefault)
#[test]
fn Reader_OnelineCommentsAreDisabledByDefault() {
    let json = b"{// One-line comment\n\"hello\" : \"world\", \"t\" : true , \"f\" : false, \"n\": null, \"i\":123, \"pi\": 3.1416, \"a\":[1, 2, 3] }";
    assert!(!parse_with(json, &mut Rec::default(), ParseFlags::Default).ok); // cpp:1888
}

// cpp:2368 TEST(Reader, EscapedApostrophe): the default-flags half (cpp:2376-2382); kParseEscapedApostropheFlag is not ported.
#[test]
fn Reader_EscapedApostrophe() {
    let json = b" { \"foo\": \"bar\\'buzz\" } ";
    let o = parse_with(json, &mut Base, ParseFlags::Default);
    assert!(!o.ok);
    assert_eq!(o.code, kParseErrorStringEscapeInvalid); // cpp:2378
    assert_eq!(o.offset, auto_offset(14, json.len())); // cpp:2379
}
