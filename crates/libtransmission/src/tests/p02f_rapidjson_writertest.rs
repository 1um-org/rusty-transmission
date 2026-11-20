#![allow(non_snake_case)]
// PORT-02f: RapidJSON library tests, test/unittest/writertest.cpp (third-party/rapidjson), run against
// `crate::shim::rapidjson`. Expected values are copied from the C++ source (cpp:N = writertest.cpp line N).
//
// Translation notes:
// * `reader.Parse<0>(s, writer)` makes the writer the reader's handler; the shim's `Writer` is not a `Handler`,
//   so `ToWriter` forwards the 13 callbacks (Key -> Key, String -> String, EndObject/EndArray without count).
// * TEST_ROUNDTRIP parses with `kParseFullPrecisionFlag`; the shim has only the normal-precision strtod, so the
//   round trips run with `ParseFlags::Default`. A double the normal-precision strtod rounds differently would fail.
// * AssertException (RAPIDJSON_ASSERT throws) is the shim's `debug_assert!`; those cases are `#[cfg(debug_assertions)]`
//   and expect a panic.
// * Left out (API not ported): StringBuffer/MemoryBuffer (a `Vec<u8>` is the output stream), the `Writer.String(std::string)`
//   overload, Transcode's ASCII/UTF16/UTF32 calls and AutoUTFOutputStream loop (other output encodings not ported), InvalidEncoding,
//   ValidateEncoding, NaN/Inf flags (kWriteNanAndInf*), RawValue, MoveCtor, `writer.Reset`.
use crate::shim::rapidjson::{
    AutoUTFInputStream, Handler, JsonOut, MemoryStream, OutputStream, ParseFlags, Reader, SizeType,
    Writer,
};
use std::panic::{catch_unwind, AssertUnwindSafe};

/// The reader-to-writer event forwarding of `Reader::Parse(s, writer)`.
struct ToWriter<'w, W: JsonOut>(&'w mut W);
impl<W: JsonOut> Handler for ToWriter<'_, W> {
    fn Null(&mut self) -> bool {
        self.0.Null()
    }
    fn Bool(&mut self, b: bool) -> bool {
        self.0.Bool(b)
    }
    fn Int(&mut self, i: i32) -> bool {
        self.0.Int(i)
    }
    fn Uint(&mut self, u: u32) -> bool {
        self.0.Uint(u)
    }
    fn Int64(&mut self, i: i64) -> bool {
        self.0.Int64(i)
    }
    fn Uint64(&mut self, u: u64) -> bool {
        self.0.Uint64(u)
    }
    fn Double(&mut self, d: f64) -> bool {
        self.0.Double(d)
    }
    fn String(&mut self, s: &[u8], _copy: bool) -> bool {
        self.0.String(s)
    }
    fn StartObject(&mut self) -> bool {
        self.0.StartObject()
    }
    fn Key(&mut self, s: &[u8], _copy: bool) -> bool {
        self.0.Key(s)
    }
    fn EndObject(&mut self, _n: SizeType) -> bool {
        self.0.EndObject()
    }
    fn StartArray(&mut self) -> bool {
        self.0.StartArray()
    }
    fn EndArray(&mut self, _n: SizeType) -> bool {
        self.0.EndArray()
    }
}

/// `Reader reader; reader.Parse<flags>(StringStream(json), writer)`; returns whether the parse succeeded.
fn parse_into<W: JsonOut>(json: &[u8], writer: &mut W, flags: ParseFlags) -> bool {
    let mut is = AutoUTFInputStream::new(MemoryStream::new(json));
    Reader::new().Parse(&mut is, &mut ToWriter(writer), flags)
}

/// TEST_ROUNDTRIP(json) (cpp:43): json -> parse -> writer -> json.
fn roundtrip(json: &str) {
    let mut buf: Vec<u8> = Vec::new();
    let mut writer = Writer::new(&mut buf);
    assert!(
        parse_into(json.as_bytes(), &mut writer, ParseFlags::Default),
        "{json}"
    );
    assert!(writer.IsComplete(), "{json}");
    assert_eq!(String::from_utf8(buf).unwrap(), json);
}

fn expect_assert(f: impl FnOnce()) {
    assert!(
        catch_unwind(AssertUnwindSafe(f)).is_err(),
        "expected an assertion failure"
    );
}

// cpp:30 TEST(Writer, Compact)
#[test]
fn Writer_Compact() {
    let s = b"{ \"hello\" : \"world\", \"t\" : true , \"f\" : false, \"n\": null, \"i\":123, \"pi\": 3.1416, \"a\":[1, 2, 3] } ";
    let mut buffer: Vec<u8> = Vec::new();
    let mut writer = Writer::new(&mut buffer);
    assert!(parse_into(s, &mut writer, ParseFlags::Default));
    assert!(writer.IsComplete()); // cpp:39
    assert_eq!(
        std::str::from_utf8(&buffer).unwrap(),
        "{\"hello\":\"world\",\"t\":true,\"f\":false,\"n\":null,\"i\":123,\"pi\":3.1416,\"a\":[1,2,3]}"
    ); // cpp:37
    assert_eq!(buffer.len(), 77); // cpp:38
}

// cpp:54 TEST(Writer, Root)
#[test]
fn Writer_Root() {
    for j in ["null", "true", "false", "0", "\"foo\"", "[]", "{}"] {
        roundtrip(j); // cpp:55-61
    }
}

// cpp:64 TEST(Writer, Int)
#[test]
fn Writer_Int() {
    for j in ["[-1]", "[-123]", "[-2147483648]"] {
        roundtrip(j); // cpp:65-67
    }
}

// cpp:70 TEST(Writer, UInt)
#[test]
fn Writer_UInt() {
    for j in ["[0]", "[1]", "[123]", "[2147483647]", "[4294967295]"] {
        roundtrip(j); // cpp:71-75
    }
}

// cpp:78 TEST(Writer, Int64)
#[test]
fn Writer_Int64() {
    for j in ["[-1234567890123456789]", "[-9223372036854775808]"] {
        roundtrip(j); // cpp:79-80
    }
}

// cpp:83 TEST(Writer, Uint64)
#[test]
fn Writer_Uint64() {
    for j in ["[1234567890123456789]", "[9223372036854775807]"] {
        roundtrip(j); // cpp:84-85
    }
}

// cpp:88 TEST(Writer, String); the RAPIDJSON_HAS_STDSTRING block (cpp:93-100) is a C++ overload and is left out
#[test]
fn Writer_String() {
    roundtrip("[\"Hello\"]"); // cpp:89
    roundtrip("[\"Hello\\u0000World\"]"); // cpp:90
    roundtrip("[\"\\\"\\\\/\\b\\f\\n\\r\\t\"]"); // cpp:91
}

// cpp:103 TEST(Writer, Issue_889)
#[test]
fn Writer_Issue_889() {
    let mut buffer: Vec<u8> = Vec::new();
    let mut writer = Writer::new(&mut buffer);
    writer.StartArray();
    writer.String(b"Hello");
    writer.EndArray();
    assert!(writer.IsComplete()); // cpp:113
    assert_eq!(std::str::from_utf8(&buffer).unwrap(), "[\"Hello\"]"); // cpp:112
}

// cpp:116 TEST(Writer, ScanWriteUnescapedString): the C++ varies the buffer alignment (cpp:122-126); the writer here
// has no alignment-dependent scan, so the same document is round-tripped 32 times.
#[test]
fn Writer_ScanWriteUnescapedString() {
    let json = "[\" \\\"0123456789ABCDEF\"]"; // cpp:117
    for _ in 0..32 {
        roundtrip(json);
    }
}

// cpp:129 TEST(Writer, Double)
#[test]
fn Writer_Double() {
    for j in [
        "[1.2345,1.2345678,0.123456789012,1234567.8]", // cpp:130
        "0.0",                                         // cpp:131
        "-0.0",                                        // cpp:132 Issue #289
        "1e30",                                        // cpp:133
        "1.0",                                         // cpp:134
        "5e-324",                                      // cpp:135 Min subnormal positive double
        "2.225073858507201e-308",                      // cpp:136 Max subnormal positive double
        "2.2250738585072014e-308",                     // cpp:137 Min normal positive double
        "1.7976931348623157e308",                      // cpp:138 Max double
    ] {
        roundtrip(j);
    }
}

// cpp:160 TEST(Writer, Transcode): only the first call, TestTranscode<UTF8<> >(json) (cpp:164, helper cpp:143-157), is
// migrated: parse -> Writer -> buffer, then parse the buffer -> Writer -> buffer2 and compare with json. The
// ASCII/UTF16/UTF32 calls (cpp:167-173) and the AutoUTFOutputStream loop (cpp:175-196) need output encodings the shim lacks.
#[test]
fn Writer_Transcode() {
    let json = "{\"hello\":\"world\",\"t\":true,\"f\":false,\"n\":null,\"i\":123,\"pi\":3.1416,\"a\":[1,2,3],\"dollar\":\"\x24\",\"cents\":\"\u{a2}\",\"euro\":\"\u{20ac}\",\"gclef\":\"\u{1d11e}\"}"; // cpp:161
    let mut buffer: Vec<u8> = Vec::new();
    {
        let mut writer = Writer::new(&mut buffer);
        assert!(parse_into(
            json.as_bytes(),
            &mut writer,
            ParseFlags::Default
        ));
    }
    let mut buffer2: Vec<u8> = Vec::new();
    {
        let mut writer2 = Writer::new(&mut buffer2);
        assert!(parse_into(&buffer, &mut writer2, ParseFlags::Default));
    }
    assert_eq!(std::str::from_utf8(&buffer2).unwrap(), json); // cpp:156
}

/// cpp:198-218 `class OStreamWrapper`: Put/Flush into a stream (a `Vec<u8>` stands in for the std::stringstream).
struct OStreamWrapper<'a> {
    os: &'a mut Vec<u8>,
}
impl OutputStream for OStreamWrapper<'_> {
    fn Put(&mut self, ch: u8) {
        self.os.push(ch); // os_.put(c)
    }
    fn Flush(&mut self) {}
}

// cpp:221 TEST(Writer, OStreamWrapper)
#[test]
fn Writer_OStreamWrapper() {
    let s = b"{ \"hello\" : \"world\", \"t\" : true , \"f\" : false, \"n\": null, \"i\":123, \"pi\": 3.1416, \"a\":[1, 2, 3], \"u64\": 1234567890123456789, \"i64\":-1234567890123456789 } ";
    let mut ss: Vec<u8> = Vec::new();
    {
        let mut os = OStreamWrapper { os: &mut ss };
        let mut writer = Writer::new(&mut os);
        parse_into(s, &mut writer, ParseFlags::Default);
    }
    assert_eq!(
        std::str::from_utf8(&ss).unwrap(),
        "{\"hello\":\"world\",\"t\":true,\"f\":false,\"n\":null,\"i\":123,\"pi\":3.1416,\"a\":[1,2,3],\"u64\":1234567890123456789,\"i64\":-1234567890123456789}"
    ); // cpp:233
}

// cpp:236 TEST(Writer, AssertRootMayBeAnyValue)
#[test]
fn Writer_AssertRootMayBeAnyValue() {
    let t = |f: fn(&mut Writer<'_, Vec<u8>>) -> bool| {
        let mut buffer: Vec<u8> = Vec::new();
        let mut writer = Writer::new(&mut buffer);
        assert!(f(&mut writer));
    };
    t(|w| w.Bool(false)); // cpp:243
    t(|w| w.Bool(true));
    t(|w| w.Null());
    t(|w| w.Int(0));
    t(|w| w.Uint(0));
    t(|w| w.Int64(0));
    t(|w| w.Uint64(0));
    t(|w| w.Double(0.0));
    t(|w| w.String(b"foo")); // cpp:251
}

// cpp:255 TEST(Writer, AssertIncorrectObjectLevel)
#[cfg(debug_assertions)]
#[test]
fn Writer_AssertIncorrectObjectLevel() {
    let mut buffer: Vec<u8> = Vec::new();
    let mut writer = Writer::new(&mut buffer);
    writer.StartObject();
    writer.EndObject();
    expect_assert(|| {
        writer.EndObject();
    });
}

// cpp:263 TEST(Writer, AssertIncorrectArrayLevel)
#[cfg(debug_assertions)]
#[test]
fn Writer_AssertIncorrectArrayLevel() {
    let mut buffer: Vec<u8> = Vec::new();
    let mut writer = Writer::new(&mut buffer);
    writer.StartArray();
    writer.EndArray();
    expect_assert(|| {
        writer.EndArray();
    });
}

// cpp:271 TEST(Writer, AssertIncorrectEndObject)
#[cfg(debug_assertions)]
#[test]
fn Writer_AssertIncorrectEndObject() {
    let mut buffer: Vec<u8> = Vec::new();
    let mut writer = Writer::new(&mut buffer);
    writer.StartObject();
    expect_assert(|| {
        writer.EndArray();
    });
}

// cpp:278 TEST(Writer, AssertIncorrectEndArray) (the C++ body is the same as AssertIncorrectEndObject: StartObject, EndArray)
#[cfg(debug_assertions)]
#[test]
fn Writer_AssertIncorrectEndArray() {
    let mut buffer: Vec<u8> = Vec::new();
    let mut writer = Writer::new(&mut buffer);
    writer.StartObject();
    expect_assert(|| {
        writer.EndArray();
    });
}

// cpp:285 TEST(Writer, AssertObjectKeyNotString)
#[cfg(debug_assertions)]
#[test]
fn Writer_AssertObjectKeyNotString() {
    let t = |f: fn(&mut Writer<'_, Vec<u8>>) -> bool| {
        let mut buffer: Vec<u8> = Vec::new();
        let mut writer = Writer::new(&mut buffer);
        writer.StartObject();
        expect_assert(|| {
            f(&mut writer);
        });
    };
    t(|w| w.Bool(false)); // cpp:293
    t(|w| w.Bool(true));
    t(|w| w.Null());
    t(|w| w.Int(0));
    t(|w| w.Uint(0));
    t(|w| w.Int64(0));
    t(|w| w.Uint64(0));
    t(|w| w.Double(0.0));
    t(|w| w.StartObject());
    t(|w| w.StartArray()); // cpp:302
}

// cpp:306 TEST(Writer, AssertMultipleRoot): `writer.Reset(buffer)` is not ported; a fresh writer on a fresh buffer
// is the same state. The commented-out Double(3.14) line (cpp:325) is not run in C++ either.
#[cfg(debug_assertions)]
#[test]
fn Writer_AssertMultipleRoot() {
    {
        let mut buffer: Vec<u8> = Vec::new();
        let mut writer = Writer::new(&mut buffer);
        writer.StartObject();
        writer.EndObject();
        expect_assert(|| {
            writer.StartObject();
        }); // cpp:312
    }
    {
        let mut buffer: Vec<u8> = Vec::new();
        let mut writer = Writer::new(&mut buffer);
        writer.Null();
        expect_assert(|| {
            writer.Int(0);
        }); // cpp:316
    }
    {
        let mut buffer: Vec<u8> = Vec::new();
        let mut writer = Writer::new(&mut buffer);
        writer.String(b"foo");
        expect_assert(|| {
            writer.StartArray();
        }); // cpp:320
    }
    {
        let mut buffer: Vec<u8> = Vec::new();
        let mut writer = Writer::new(&mut buffer);
        writer.StartArray();
        writer.EndArray();
    }
}

// cpp:328 TEST(Writer, RootObjectIsComplete)
#[test]
fn Writer_RootObjectIsComplete() {
    let mut buffer: Vec<u8> = Vec::new();
    let mut writer = Writer::new(&mut buffer);
    assert!(!writer.IsComplete());
    writer.StartObject();
    assert!(!writer.IsComplete());
    writer.String(b"foo"); // cpp:334
    assert!(!writer.IsComplete());
    writer.Int(1);
    assert!(!writer.IsComplete());
    writer.EndObject();
    assert!(writer.IsComplete());
}

// cpp:342 TEST(Writer, RootArrayIsComplete)
#[test]
fn Writer_RootArrayIsComplete() {
    let mut buffer: Vec<u8> = Vec::new();
    let mut writer = Writer::new(&mut buffer);
    assert!(!writer.IsComplete());
    writer.StartArray();
    assert!(!writer.IsComplete());
    writer.String(b"foo");
    assert!(!writer.IsComplete());
    writer.Int(1);
    assert!(!writer.IsComplete());
    writer.EndArray();
    assert!(writer.IsComplete());
}

// cpp:356 TEST(Writer, RootValueIsComplete)
#[test]
fn Writer_RootValueIsComplete() {
    let t = |f: fn(&mut Writer<'_, Vec<u8>>) -> bool| {
        let mut buffer: Vec<u8> = Vec::new();
        let mut writer = Writer::new(&mut buffer);
        assert!(!writer.IsComplete());
        f(&mut writer);
        assert!(writer.IsComplete());
    };
    t(|w| w.Null()); // cpp:365
    t(|w| w.Bool(true));
    t(|w| w.Bool(false));
    t(|w| w.Int(0));
    t(|w| w.Uint(0));
    t(|w| w.Int64(0));
    t(|w| w.Uint64(0));
    t(|w| w.Double(0.0));
    t(|w| w.String(b"")); // cpp:373
}

// cpp:433 TEST(Writer, InvalidEventSequence)
#[cfg(debug_assertions)]
#[test]
fn Writer_InvalidEventSequence() {
    // {]  (cpp:435)
    {
        let mut buffer: Vec<u8> = Vec::new();
        let mut writer = Writer::new(&mut buffer);
        writer.StartObject();
        expect_assert(|| {
            writer.EndArray();
        });
        assert!(!writer.IsComplete());
    }
    // [}  (cpp:444)
    {
        let mut buffer: Vec<u8> = Vec::new();
        let mut writer = Writer::new(&mut buffer);
        writer.StartArray();
        expect_assert(|| {
            writer.EndObject();
        });
        assert!(!writer.IsComplete());
    }
    // { 1:  (cpp:453)
    {
        let mut buffer: Vec<u8> = Vec::new();
        let mut writer = Writer::new(&mut buffer);
        writer.StartObject();
        expect_assert(|| {
            writer.Int(1);
        });
        assert!(!writer.IsComplete());
    }
    // { 'a' }  (cpp:462)
    {
        let mut buffer: Vec<u8> = Vec::new();
        let mut writer = Writer::new(&mut buffer);
        writer.StartObject();
        writer.Key(b"a");
        expect_assert(|| {
            writer.EndObject();
        });
        assert!(!writer.IsComplete());
    }
    // { 'a':'b','c' }  (cpp:472)
    {
        let mut buffer: Vec<u8> = Vec::new();
        let mut writer = Writer::new(&mut buffer);
        writer.StartObject();
        writer.Key(b"a");
        writer.String(b"b");
        writer.Key(b"c");
        expect_assert(|| {
            writer.EndObject();
        });
        assert!(!writer.IsComplete());
    }
}

// cpp:484 TEST(Writer, NaN): the default-flags part only (cpp:490-492, 499-500); kWriteNanAndInfFlag is not ported.
#[test]
fn Writer_NaN() {
    let nan = f64::NAN;
    let mut buffer: Vec<u8> = Vec::new();
    let mut writer = Writer::new(&mut buffer);
    assert!(!writer.Double(nan)); // cpp:491
}

// cpp:515 TEST(Writer, Inf): the default-flags part only (cpp:521-527); kWriteNanAndInfFlag is not ported.
#[test]
fn Writer_Inf() {
    let mut buffer: Vec<u8> = Vec::new();
    {
        let mut writer = Writer::new(&mut buffer);
        assert!(!writer.Double(f64::INFINITY)); // cpp:522
    }
    {
        let mut writer = Writer::new(&mut buffer);
        assert!(!writer.Double(f64::NEG_INFINITY)); // cpp:526
    }
}
