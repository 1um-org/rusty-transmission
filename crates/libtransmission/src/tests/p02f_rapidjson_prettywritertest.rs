#![allow(non_snake_case)]
// PORT-02f: RapidJSON library tests, test/unittest/prettywritertest.cpp (third-party/rapidjson), run against
// `crate::shim::rapidjson`. Expected values are copied from the C++ source (cpp:N = prettywritertest.cpp line N).
//
// Translation notes: see writertest (the `ToWriter` forwarding handler, `debug_assert!` as AssertException).
// Left out (API not ported): `SetFormatOptions(kFormatSingleLineArray)` (FormatOptions) and
// FileWriteStream (other output stream), the `String(std::string)` overload, RawValue, MoveCtor, NaN/Inf flags
// (kWriteNanAndInfFlag, UTF16 buffer).
use crate::shim::rapidjson::{
    AutoUTFInputStream, Handler, JsonOut, MemoryStream, OutputStream, ParseFlags, PrettyWriter,
    Reader, SizeType,
};
use std::panic::{catch_unwind, AssertUnwindSafe};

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

fn expect_assert(f: impl FnOnce()) {
    assert!(
        catch_unwind(AssertUnwindSafe(f)).is_err(),
        "expected an assertion failure"
    );
}

// cpp:28
const K_JSON: &str = "{\"hello\":\"world\",\"t\":true,\"f\":false,\"n\":null,\"i\":123,\"pi\":3.1416,\"a\":[1,2,3,-1],\"u64\":1234567890123456789,\"i64\":-1234567890123456789}";
// cpp:29-45
const K_PRETTY_JSON: &str = concat!(
    "{\n",
    "    \"hello\": \"world\",\n",
    "    \"t\": true,\n",
    "    \"f\": false,\n",
    "    \"n\": null,\n",
    "    \"i\": 123,\n",
    "    \"pi\": 3.1416,\n",
    "    \"a\": [\n",
    "        1,\n",
    "        2,\n",
    "        3,\n",
    "        -1\n",
    "    ],\n",
    "    \"u64\": 1234567890123456789,\n",
    "    \"i64\": -1234567890123456789\n",
    "}"
);

fn pretty(json: &str, indent: Option<(u8, u32)>) -> String {
    let mut buffer: Vec<u8> = Vec::new();
    {
        let mut writer = PrettyWriter::new(&mut buffer);
        if let Some((c, n)) = indent {
            writer.SetIndent(c, n);
        }
        let mut is = AutoUTFInputStream::new(MemoryStream::new(json.as_bytes()));
        Reader::new().Parse(&mut is, &mut ToWriter(&mut writer), ParseFlags::Default);
    }
    String::from_utf8(buffer).unwrap()
}

// cpp:60 TEST(PrettyWriter, Basic)
#[test]
fn PrettyWriter_Basic() {
    assert_eq!(pretty(K_JSON, None), K_PRETTY_JSON); // cpp:66
}

// cpp:79 TEST(PrettyWriter, SetIndent)
#[test]
fn PrettyWriter_SetIndent() {
    assert_eq!(
        pretty(K_JSON, Some((b'\t', 1))),
        concat!(
            "{\n",
            "\t\"hello\": \"world\",\n",
            "\t\"t\": true,\n",
            "\t\"f\": false,\n",
            "\t\"n\": null,\n",
            "\t\"i\": 123,\n",
            "\t\"pi\": 3.1416,\n",
            "\t\"a\": [\n",
            "\t\t1,\n",
            "\t\t2,\n",
            "\t\t3,\n",
            "\t\t-1\n",
            "\t],\n",
            "\t\"u64\": 1234567890123456789,\n",
            "\t\"i64\": -1234567890123456789\n",
            "}"
        )
    ); // cpp:86-103
}

// cpp:106 TEST(PrettyWriter, String)
#[test]
fn PrettyWriter_String() {
    let mut buffer: Vec<u8> = Vec::new();
    let mut writer = PrettyWriter::new(&mut buffer);
    assert!(writer.StartArray());
    assert!(writer.String(b"Hello\n"));
    assert!(writer.EndArray());
    assert_eq!(
        std::str::from_utf8(&buffer).unwrap(),
        "[\n    \"Hello\\n\"\n]"
    ); // cpp:112
}

/// cpp:129-149 `class OStreamWrapper`: Put/Flush into a stream (a `Vec<u8>` stands in for the std::stringstream).
struct OStreamWrapper<'a> {
    os: &'a mut Vec<u8>,
}
impl OutputStream for OStreamWrapper<'_> {
    fn Put(&mut self, ch: u8) {
        self.os.push(ch);
    }
    fn Flush(&mut self) {}
}

// cpp:151 TEST(PrettyWriter, OStreamWrapper)
#[test]
fn PrettyWriter_OStreamWrapper() {
    let mut ss: Vec<u8> = Vec::new();
    {
        let mut os = OStreamWrapper { os: &mut ss };
        let mut writer = PrettyWriter::new(&mut os);
        let mut is = AutoUTFInputStream::new(MemoryStream::new(K_JSON.as_bytes()));
        Reader::new().Parse(&mut is, &mut ToWriter(&mut writer), ParseFlags::Default);
    }
    assert_eq!(std::str::from_utf8(&ss).unwrap(), K_PRETTY_JSON); // cpp:162
}

// cpp:211 TEST(PrettyWriter, InvalidEventSequence)
#[cfg(debug_assertions)]
#[test]
fn PrettyWriter_InvalidEventSequence() {
    // {]  (cpp:213)
    {
        let mut buffer: Vec<u8> = Vec::new();
        let mut writer = PrettyWriter::new(&mut buffer);
        writer.StartObject();
        expect_assert(|| {
            writer.EndArray();
        });
        assert!(!writer.IsComplete());
    }
    // [}  (cpp:222)
    {
        let mut buffer: Vec<u8> = Vec::new();
        let mut writer = PrettyWriter::new(&mut buffer);
        writer.StartArray();
        expect_assert(|| {
            writer.EndObject();
        });
        assert!(!writer.IsComplete());
    }
    // { 1:  (cpp:231)
    {
        let mut buffer: Vec<u8> = Vec::new();
        let mut writer = PrettyWriter::new(&mut buffer);
        writer.StartObject();
        expect_assert(|| {
            writer.Int(1);
        });
        assert!(!writer.IsComplete());
    }
    // { 'a' }  (cpp:240)
    {
        let mut buffer: Vec<u8> = Vec::new();
        let mut writer = PrettyWriter::new(&mut buffer);
        writer.StartObject();
        writer.Key(b"a");
        expect_assert(|| {
            writer.EndObject();
        });
        assert!(!writer.IsComplete());
    }
    // { 'a':'b','c' }  (cpp:250)
    {
        let mut buffer: Vec<u8> = Vec::new();
        let mut writer = PrettyWriter::new(&mut buffer);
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

// cpp:262 TEST(PrettyWriter, NaN): the default-flags part only (cpp:268-269)
#[test]
fn PrettyWriter_NaN() {
    let mut buffer: Vec<u8> = Vec::new();
    let mut writer = PrettyWriter::new(&mut buffer);
    assert!(!writer.Double(f64::NAN)); // cpp:269
}

// cpp:281 TEST(PrettyWriter, Inf): the default-flags part only (cpp:287-293)
#[test]
fn PrettyWriter_Inf() {
    let mut buffer: Vec<u8> = Vec::new();
    {
        let mut writer = PrettyWriter::new(&mut buffer);
        assert!(!writer.Double(f64::INFINITY)); // cpp:288
    }
    {
        let mut writer = PrettyWriter::new(&mut buffer);
        assert!(!writer.Double(f64::NEG_INFINITY)); // cpp:292
    }
}

// cpp:305 TEST(PrettyWriter, Issue_889)
#[test]
fn PrettyWriter_Issue_889() {
    let mut buffer: Vec<u8> = Vec::new();
    let mut writer = PrettyWriter::new(&mut buffer);
    writer.StartArray();
    writer.String(b"Hello");
    writer.EndArray();
    assert!(writer.IsComplete()); // cpp:315
    assert_eq!(std::str::from_utf8(&buffer).unwrap(), "[\n    \"Hello\"\n]"); // cpp:314
}

// cpp:342 TEST(PrettyWriter, Issue_1336)
#[test]
fn PrettyWriter_Issue_1336() {
    let t = |f: fn(&mut PrettyWriter<'_, Vec<u8>>) -> bool, expected: &str| {
        let mut buffer: Vec<u8> = Vec::new();
        let mut writer = PrettyWriter::new(&mut buffer);
        f(&mut writer);
        assert!(writer.IsComplete());
        assert_eq!(std::str::from_utf8(&buffer).unwrap(), expected);
    };
    t(|w| w.Bool(false), "false"); // cpp:353
    t(|w| w.Bool(true), "true");
    t(|w| w.Int(0), "0");
    t(|w| w.Uint(0), "0");
    t(|w| w.Int64(0), "0");
    t(|w| w.Uint64(0), "0");
    t(|w| w.Double(0.0), "0.0");
    t(|w| w.String(b"Hello"), "\"Hello\""); // cpp:360
    t(|w| w.Null(), "null"); // cpp:365-367
}
