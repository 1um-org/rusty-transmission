#![allow(non_snake_case)]
// PORT-02f: RapidJSON library tests, test/unittest/jsoncheckertest.cpp (third-party/rapidjson), run against
// `crate::shim::rapidjson`. The corpus is read at test time from `upstream/third-party/rapidjson/bin/jsonchecker`
// (relative to the workspace root, mounted in the container); a missing file fails the test (cpp:82-86 does the same
// for the fail files). cpp:N = jsoncheckertest.cpp line N.
//
// Translation notes: `GenericDocument::Parse` (stack-based parsing, default flags) is `Reader::Parse` with a handler
// that accepts everything (`NoOpHandler`, cpp:51). Left out: the `kParseIterativeFlag` parse and the iterative
// pull-parsing loop (cpp:93-106, 126-139): iterative parsing is not ported.
use crate::shim::rapidjson::{AutoUTFInputStream, Handler, MemoryStream, ParseFlags, Reader};
use std::path::PathBuf;

struct NoOpHandler;
impl Handler for NoOpHandler {}

fn read_file(filename: &str) -> Vec<u8> {
    let path: PathBuf = [
        env!("CARGO_MANIFEST_DIR"),
        "..",
        "..",
        "upstream",
        "third-party",
        "rapidjson",
        "bin",
        "jsonchecker",
        filename,
    ]
    .iter()
    .collect();
    std::fs::read(&path)
        .unwrap_or_else(|e| panic!("jsonchecker file {} not found: {e}", path.display()))
}

fn has_parse_error(json: &[u8]) -> bool {
    let mut is = AutoUTFInputStream::new(MemoryStream::new(json));
    !Reader::new().Parse(&mut is, &mut NoOpHandler, ParseFlags::Default)
}

// cpp:69 TEST(JsonChecker, Reader)
#[test]
fn JsonChecker_Reader() {
    // jsonchecker/failXX.json (cpp:73-109)
    for i in 1..=33 {
        if i == 1 {
            // fail1.json is valid in rapidjson, which has no limitation on type of root element (RFC 7159).
            continue;
        }
        if i == 18 {
            // fail18.json is valid in rapidjson, which has no limitation on depth of nesting.
            continue;
        }
        let filename = format!("fail{i}.json");
        let json = read_file(&filename);
        assert!(has_parse_error(&json), "{filename}"); // cpp:91
    }

    // passX.json (cpp:112-142)
    for i in 1..=3 {
        let filename = format!("pass{i}.json");
        let json = read_file(&filename);
        assert!(!has_parse_error(&json), "{filename}"); // cpp:124
    }
}
