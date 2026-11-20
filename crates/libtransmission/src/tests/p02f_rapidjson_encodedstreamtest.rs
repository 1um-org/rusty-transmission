#![allow(non_snake_case)]
// PORT-02f: RapidJSON library tests, test/unittest/encodedstreamtest.cpp (third-party/rapidjson), run against
// `crate::shim::rapidjson`. The files are read at test time from `upstream/third-party/rapidjson/bin/encodings`
// (relative to the workspace root, mounted in the container). cpp:N = encodedstreamtest.cpp line N.
//
// Translation notes:
// * `TestAutoUTFInputStream` (cpp:121-160), MemoryStream half only: `AutoUTF<unsigned>::Decode(eis, &actual)` is private
//   to the shim, so the code units `eis` yields (`Take`, one `u32` per unit: byte, UTF-16 unit or UTF-32 unit, as
//   `AutoUTFInputStream` is defined) are decoded here and compared with the UTF-8 decode of `utf8.json`.
// * Left out (API not ported): EncodedInputStream (cpp:254-265), EncodedOutputStream (cpp:289-300) and
//   AutoUTFOutputStream (cpp:302-313) with FileWriteStream/MemoryBuffer/Transcoder, the FileReadStream halves, and the
//   `AutoUTFInputStream(ms, kUTF8)` constructor with a user-defined type (cpp:279-286).
use crate::shim::rapidjson::{AutoUTFInputStream, MemoryStream, UTFType};
use std::path::PathBuf;

fn read_encoding_file(filename: &str) -> Vec<u8> {
    let path: PathBuf = [
        env!("CARGO_MANIFEST_DIR"),
        "..",
        "..",
        "upstream",
        "third-party",
        "rapidjson",
        "bin",
        "encodings",
        filename,
    ]
    .iter()
    .collect();
    std::fs::read(&path)
        .unwrap_or_else(|e| panic!("encodings file {} not found: {e}", path.display()))
}

/// The code points `AutoUTF<unsigned>::Decode` would return, from the units the stream yields.
fn decode_all(eis: &mut AutoUTFInputStream<'_>) -> Vec<u32> {
    let ty = eis.GetType();
    let mut units = Vec::new();
    while eis.Peek() != 0 {
        units.push(eis.Take());
    }
    match ty {
        UTFType::kUTF8 => {
            let bytes: Vec<u8> = units.iter().map(|&u| u as u8).collect();
            String::from_utf8(bytes)
                .unwrap()
                .chars()
                .map(u32::from)
                .collect()
        }
        UTFType::kUTF16LE | UTFType::kUTF16BE => {
            let u16s: Vec<u16> = units.iter().map(|&u| u as u16).collect();
            char::decode_utf16(u16s)
                .map(|c| u32::from(c.unwrap()))
                .collect()
        }
        UTFType::kUTF32LE | UTFType::kUTF32BE => units,
    }
}

/// `TestAutoUTFInputStream(filename, expectHasBOM)`, MemoryStream half (cpp:141-159).
fn test_auto_utf_input_stream(filename: &str, expect_has_bom: bool) {
    let expected: Vec<u32> = String::from_utf8(read_encoding_file("utf8.json"))
        .unwrap()
        .chars()
        .map(u32::from)
        .collect();
    let data = read_encoding_file(filename);
    let mut eis = AutoUTFInputStream::new(MemoryStream::new(&data));
    assert_eq!(eis.HasBOM(), expect_has_bom, "{filename}"); // cpp:147
    let actual = decode_all(&mut eis);
    assert_eq!(actual, expected, "{filename}"); // cpp:150-155
    assert_eq!(eis.Tell(), data.len(), "{filename}"); // cpp:158
}

// cpp:267 TEST_F(EncodedStreamTest, AutoUTFInputStream)
#[test]
fn EncodedStreamTest_AutoUTFInputStream() {
    test_auto_utf_input_stream("utf8.json", false); // cpp:268
    test_auto_utf_input_stream("utf8bom.json", true);
    test_auto_utf_input_stream("utf16le.json", false);
    test_auto_utf_input_stream("utf16lebom.json", true);
    test_auto_utf_input_stream("utf16be.json", false);
    test_auto_utf_input_stream("utf16bebom.json", true);
    test_auto_utf_input_stream("utf32le.json", false);
    test_auto_utf_input_stream("utf32lebom.json", true);
    test_auto_utf_input_stream("utf32be.json", false);
    test_auto_utf_input_stream("utf32bebom.json", true); // cpp:277
}
