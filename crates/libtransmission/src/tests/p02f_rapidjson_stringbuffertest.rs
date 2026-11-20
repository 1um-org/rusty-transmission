#![allow(non_snake_case)]
// PORT-02f: RapidJSON library tests, test/unittest/stringbuffertest.cpp (third-party/rapidjson), run against
// `crate::shim::rapidjson`. `GenericStringBuffer` is not ported: the shim's output stream is `Vec<u8>` implementing
// `OutputStream` (`Put`, `Flush`). Only the cases that apply to that stream are migrated (cpp:N = stringbuffertest.cpp).
use crate::shim::rapidjson::OutputStream;

// cpp:26 TEST(StringBuffer, InitialSize): GetSize/GetLength/GetString of an empty buffer
#[test]
fn StringBuffer_InitialSize() {
    let buffer: Vec<u8> = Vec::new();
    assert_eq!(buffer.len(), 0); // cpp:28-29
    assert_eq!(std::str::from_utf8(&buffer).unwrap(), ""); // cpp:30
}

// cpp:33 TEST(StringBuffer, Put)
#[test]
fn StringBuffer_Put() {
    let mut buffer: Vec<u8> = Vec::new();
    buffer.Put(b'A');
    assert_eq!(buffer.len(), 1); // cpp:37-38
    assert_eq!(std::str::from_utf8(&buffer).unwrap(), "A"); // cpp:39
}
