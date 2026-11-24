// RS-07b / RW-21 golden tests for the two rpcimpl reads of a stored tr_url_parsed_t field: the `sitename` of
// torrent-get `trackers` and the scheme check isCurlURL of torrent-add `filename`. Not translated from upstream; no line format.
// The expected values were captured by running this file on the unchanged rpcimpl.rs (head ac9fc4cf, RS07B_DUMP=<file>; "" = fetch queued, no immediate response)
// and kept unmodified for the rewrite.
use super::test_fixtures::*;
use crate::rpcimpl::*;
use crate::session::tr_session;
use crate::shim::gtest::*;
use crate::variant::*;
use crate::TEST_F;

pub type Rs07bSitenameTest = SessionTest;

fn exec(session: *mut tr_session, request: &str) -> String {
    let out: std::sync::Arc<std::sync::Mutex<Option<Vec<u8>>>> = Default::default();
    let out2 = out.clone();
    // SAFETY: `session` is the live session the test passes in; the call returns before the test ends it (moved unsafe: the callee became `unsafe fn`, RS-18)
    unsafe {
        tr_rpc_request_exec__2(
            session,
            request.as_bytes(),
            Some(Box::new(move |_s: *mut tr_session, resp: tr_variant| {
                let mut serde_tmp = tr_variant_serde::json();
                let serde = serde_tmp.inplace().compact();
                *out2.lock().unwrap() = Some(serde.to_string(&resp));
            })),
        )
    };
    let text = out
        .lock()
        .unwrap()
        .as_ref()
        .map(|v| String::from_utf8_lossy(v).to_string());
    text.unwrap_or_default()
}

/// Every `"sitename":"..."` value of a response, in order (the tracker ids are process-global counters, so they are not compared).
fn sitenames(resp: &str) -> Vec<String> {
    let key = "\"sitename\":\"";
    let mut out = Vec::new();
    let mut rest = resp;
    while let Some(i) = rest.find(key) {
        rest = &rest[i + key.len()..];
        let end = rest.find('"').unwrap();
        out.push(rest[..end].to_string());
        rest = &rest[end..];
    }
    out
}

const TRACKER_LIST: &str = "http://www.example.com/announce\\n\\nhttp://a.b.co.uk:8080/announce\\nhttp://tracker.example.org/announce\\n\\nhttp://192.168.1.5:6969/announce\\n\\nhttp://[::1]:80/announce\\n\\nudp://tracker.opentrackers.org:1337/announce\\n\\nhttp://localhost/announce\\n\\nhttps://Tracker.Example.COM:443/announce";

const EXPECTED_SITENAMES: &[&str] = &[
    "example",
    "b",
    "example",
    "192.168.1.5",
    "[::1]",
    "opentrackers",
    "localhost",
    "Example",
];

const FILENAMES: &[&str] = &[
    "http://127.0.0.1:1/x.torrent",
    "https://127.0.0.1:1/x.torrent",
    "ftp://127.0.0.1:1/x.torrent",
    "sftp://127.0.0.1:1/x.torrent",
    "udp://127.0.0.1:1/x.torrent",
    "HTTP://127.0.0.1:1/x.torrent",
    "magnet:?xt=urn:btih:fa5794674a18241bec985ddc3390e3cb171345e4",
    "/nonexistent/path/x.torrent",
    "gopher://127.0.0.1:1/x",
    "http:/x",
    "http://",
    "://x",
];

const EXPECTED_ADD: &[&str] = &[
    r#""#,
    r#""#,
    r#""#,
    r#""#,
    r#"{"arguments":{},"result":"unrecognized info","tag":104}"#,
    r#"{"arguments":{},"result":"unrecognized info","tag":105}"#,
    r#"{"arguments":{"torrent-duplicate":{"hashString":"fa5794674a18241bec985ddc3390e3cb171345e4","id":1,"name":"files-filled-with-zeroes"}},"result":"success","tag":106}"#,
    r#"{"arguments":{},"result":"unrecognized info","tag":107}"#,
    r#"{"arguments":{},"result":"unrecognized info","tag":108}"#,
    r#""#,
    r#""#,
    r#"{"arguments":{},"result":"unrecognized info","tag":111}"#,
];

TEST_F!(Rs07bSitenameTest, GoldenSitenameAndScheme, |this| {
    let tor = this.zeroTorrentInit(SessionTest__ZeroTorrentState::NoFiles);
    assert!(!tor.is_null());
    // SAFETY: `tor` is the live torrent the fixture just created (moved unsafe: the callee became `unsafe fn`, RS-18)
    let id = unsafe { crate::torrent::torrent_from_ptr(tor) }.id();
    let set = format!(
        r#"{{"jsonrpc":"2.0","method":"torrent_set","params":{{"ids":[{id}],"tracker_list":"{TRACKER_LIST}"}},"id":1}}"#
    );
    let set_resp = exec(this.session_, &set);
    let get = format!(
        r#"{{"jsonrpc":"2.0","method":"torrent_get","params":{{"ids":[{id}],"fields":["id","trackers"]}},"id":2}}"#
    );
    let get_resp = exec(this.session_, &get);
    let legacy = format!(
        r#"{{"method":"torrent-get","arguments":{{"ids":[{id}],"fields":["id","trackers"]}},"tag":3}}"#
    );
    let legacy_resp = exec(this.session_, &legacy);
    let names = sitenames(&get_resp);
    let mut add = Vec::new();
    for (i, f) in FILENAMES.iter().enumerate() {
        let req = format!(
            r#"{{"method":"torrent-add","arguments":{{"filename":"{f}"}},"tag":{}}}"#,
            100 + i
        );
        add.push(exec(this.session_, &req));
    }
    if let Ok(path) = std::env::var("RS07B_DUMP") {
        use std::io::Write;
        let mut f = std::fs::OpenOptions::new()
            .create(true)
            .append(true)
            .open(path)
            .unwrap();
        writeln!(
            f,
            "SET\t{set_resp}\nNAMES\t{names:?}\nLEGACY\t{:?}",
            sitenames(&legacy_resp)
        )
        .unwrap();
        for (f_, a) in FILENAMES.iter().zip(&add) {
            writeln!(f, "ADD\t{f_}\t{a}").unwrap();
        }
        return;
    }
    assert_eq!(set_resp, r#"{"id":1,"jsonrpc":"2.0","result":{}}"#);
    assert_eq!(names, EXPECTED_SITENAMES);
    assert_eq!(sitenames(&legacy_resp), EXPECTED_SITENAMES);
    for ((f, a), want) in FILENAMES.iter().zip(&add).zip(EXPECTED_ADD) {
        assert_eq!(a, want, "filename {f}");
    }
});
