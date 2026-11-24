// UNS-18 rest (A78, D-8430) golden tests for torrent-add argument handling in rpcimpl (TorrentAddArgs parse). Not translated from
// upstream; no line format, no ledger row. Written against the code before the change and kept unmodified across it. Each case sends
// one request through `tr_rpc_request_exec__2` and compares the exact response bytes (compact JSON). Order matters: the first bad
// numeric argument in check order is the one reported, and the checks run before the download-dir and metainfo checks.
// A mismatch lists every failing case; with UNS18_DUMP=<file> the actual responses are appended there (request TAB response).
use super::test_fixtures::*;
use crate::rpcimpl::*;
use crate::session::tr_session;
use crate::shim::gtest::*;
use crate::variant::*;
use crate::TEST_F;

pub type Uns18Test = SessionTest;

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
    text.unwrap_or_else(|| "<no response>".to_string())
}

const ADD: &[(&str, &str)] = &[
    (
        r#"{"jsonrpc":"2.0","method":"torrent_add","params":{"filename":"/nonexistent-uns18/x.torrent","peer_limit":70000,"bandwidth_priority":7},"id":1}"#,
        r#"{"error":{"code":-32602,"data":{"error_string":"peer_limit: value 70000 is out of range"},"message":"Invalid params"},"id":1,"jsonrpc":"2.0"}"#,
    ),
    (
        r#"{"jsonrpc":"2.0","method":"torrent_add","params":{"filename":"/nonexistent-uns18/x.torrent","bandwidth_priority":7,"sequential_download_from_piece":-1},"id":2}"#,
        r#"{"error":{"code":-32602,"data":{"error_string":"bandwidth_priority: value 7 is out of range"},"message":"Invalid params"},"id":2,"jsonrpc":"2.0"}"#,
    ),
    (
        r#"{"jsonrpc":"2.0","method":"torrent_add","params":{"filename":"/nonexistent-uns18/x.torrent","sequential_download_from_piece":-1,"files_wanted":[0,-1]},"id":3}"#,
        r#"{"error":{"code":-32602,"data":{"error_string":"sequential_download_from_piece: value -1 is out of range"},"message":"Invalid params"},"id":3,"jsonrpc":"2.0"}"#,
    ),
    (
        r#"{"jsonrpc":"2.0","method":"torrent_add","params":{"filename":"/nonexistent-uns18/x.torrent","priority_high":[99999999999],"files_wanted":[0,-1]},"id":4}"#,
        r#"{"error":{"code":-32602,"data":{"error_string":"files_wanted: value -1 is out of range"},"message":"Invalid params"},"id":4,"jsonrpc":"2.0"}"#,
    ),
    (
        r#"{"jsonrpc":"2.0","method":"torrent_add","params":{"filename":"/nonexistent-uns18/x.torrent","priority_low":[-2],"files_unwanted":[-1]},"id":5}"#,
        r#"{"error":{"code":-32602,"data":{"error_string":"files_unwanted: value -1 is out of range"},"message":"Invalid params"},"id":5,"jsonrpc":"2.0"}"#,
    ),
    (
        r#"{"jsonrpc":"2.0","method":"torrent_add","params":{"filename":"/nonexistent-uns18/x.torrent","priority_normal":[4294967296],"priority_high":[-1]},"id":6}"#,
        r#"{"error":{"code":-32602,"data":{"error_string":"priority_high: value -1 is out of range"},"message":"Invalid params"},"id":6,"jsonrpc":"2.0"}"#,
    ),
    (
        r#"{"jsonrpc":"2.0","method":"torrent_add","params":{"filename":"/nonexistent-uns18/x.torrent","priority_normal":[-1],"priority_low":[-2]},"id":7}"#,
        r#"{"error":{"code":-32602,"data":{"error_string":"priority_low: value -2 is out of range"},"message":"Invalid params"},"id":7,"jsonrpc":"2.0"}"#,
    ),
    (
        r#"{"jsonrpc":"2.0","method":"torrent_add","params":{"filename":"/nonexistent-uns18/x.torrent","peer_limit":-1},"id":8}"#,
        r#"{"error":{"code":-32602,"data":{"error_string":"peer_limit: value -1 is out of range"},"message":"Invalid params"},"id":8,"jsonrpc":"2.0"}"#,
    ),
    (
        r#"{"jsonrpc":"2.0","method":"torrent_add","params":{"filename":"/nonexistent-uns18/x.torrent","peer_limit":65535,"bandwidth_priority":-2},"id":9}"#,
        r#"{"error":{"code":-32602,"data":{"error_string":"bandwidth_priority: value -2 is out of range"},"message":"Invalid params"},"id":9,"jsonrpc":"2.0"}"#,
    ),
    (
        r#"{"jsonrpc":"2.0","method":"torrent_add","params":{"filename":"/nonexistent-uns18/x.torrent","bandwidth_priority":-1,"files_unwanted":["x",3]},"id":10}"#,
        r#"{"error":{"code":4,"message":"unrecognized info"},"id":10,"jsonrpc":"2.0"}"#,
    ),
    (
        r#"{"jsonrpc":"2.0","method":"torrent_add","params":{"filename":"x.torrent","download_dir":"rel","peer_limit":70000},"id":11}"#,
        r#"{"error":{"code":-32602,"data":{"error_string":"peer_limit: value 70000 is out of range"},"message":"Invalid params"},"id":11,"jsonrpc":"2.0"}"#,
    ),
    (
        r#"{"jsonrpc":"2.0","method":"torrent_add","params":{"filename":"x.torrent","download_dir":"rel"},"id":12}"#,
        r#"{"error":{"code":3,"data":{"error_string":"download directory path is not absolute"},"message":"path is not absolute"},"id":12,"jsonrpc":"2.0"}"#,
    ),
    (
        r#"{"jsonrpc":"2.0","method":"torrent_add","params":{"metainfo":"!!","download_dir":"/tmp","peer_limit":5,"bandwidth_priority":1,"paused":true,"files_wanted":[0,1],"files_unwanted":[2],"priority_low":[0],"priority_normal":[1],"priority_high":[2],"sequential_download":true,"sequential_download_from_piece":3},"id":13}"#,
        r#"{"error":{"code":4,"message":"unrecognized info"},"id":13,"jsonrpc":"2.0"}"#,
    ),
    (
        r#"{"jsonrpc":"2.0","method":"torrent_add","params":{"metainfo":"!!","labels":["a,b"]},"id":14}"#,
        r#"{"error":{"code":-32602,"data":{"error_string":"labels cannot contain comma (,) character"},"message":"Invalid params"},"id":14,"jsonrpc":"2.0"}"#,
    ),
    (
        r#"{"jsonrpc":"2.0","method":"torrent_add","params":{"metainfo":"!!","labels":["ok",5]},"id":15}"#,
        r#"{"error":{"code":4,"message":"unrecognized info"},"id":15,"jsonrpc":"2.0"}"#,
    ),
    (
        r#"{"jsonrpc":"2.0","method":"torrent_add","params":{"metainfo":"!!","peer_limit":"7","bandwidth_priority":1.5},"id":16}"#,
        r#"{"error":{"code":4,"message":"unrecognized info"},"id":16,"jsonrpc":"2.0"}"#,
    ),
    (
        r#"{"method":"torrent-add","arguments":{"metainfo":"!!","peer-limit":70000,"bandwidthPriority":9},"tag":17}"#,
        r#"{"arguments":{},"result":"peer_limit: value 70000 is out of range","tag":17}"#,
    ),
    (
        r#"{"method":"torrent-add","arguments":{"metainfo":"!!","files-wanted":[0,-5]},"tag":18}"#,
        r#"{"arguments":{},"result":"files_wanted: value -5 is out of range","tag":18}"#,
    ),
    (
        r#"{"method":"torrent-add","arguments":{"filename":"magnet:?xt=urn:btih:zzz","peer-limit":3,"sequential_download_from_piece":-1,"priority-high":[1]},"tag":19}"#,
        r#"{"arguments":{},"result":"sequential_download_from_piece: value -1 is out of range","tag":19}"#,
    ),
    (
        r#"{"method":"torrent-add","arguments":{"metainfo":"!!","download-dir":"","paused":false,"peer-limit":0,"bandwidthPriority":0},"tag":20}"#,
        r#"{"arguments":{},"result":"download directory path is not absolute","tag":20}"#,
    ),
    (
        r#"{"method":"torrent-add","arguments":{"filename":"/nonexistent-uns18/x.torrent","peer-limit":1},"tag":21}"#,
        r#"{"arguments":{},"result":"unrecognized info","tag":21}"#,
    ),
];

TEST_F!(Uns18Test, GoldenTorrentAdd, |this| {
    let mut failures = Vec::new();
    let mut dump = String::new();
    for (request, expected) in ADD {
        let actual = exec(this.session_, request);
        dump.push_str(&format!("{request}\t{actual}\n"));
        if actual != *expected {
            failures.push(format!(
                "request:  {request}\nexpected: {expected}\nactual:   {actual}"
            ));
        }
    }
    if let Ok(path) = std::env::var("UNS18_DUMP") {
        use std::io::Write;
        let mut f = std::fs::OpenOptions::new()
            .create(true)
            .append(true)
            .open(path)
            .unwrap();
        f.write_all(dump.as_bytes()).unwrap();
    }
    assert!(
        failures.is_empty(),
        "{} golden mismatch(es):\n{}",
        failures.len(),
        failures.join("\n\n")
    );
});
