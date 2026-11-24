// RS-06a golden tests for the rpcimpl handlers restructured by the rustification (queue-move/start helpers, torrent-get field
// and format parsing, free-space and torrent-set-location guards, batch loop). Not translated from upstream; no line format.
// The expected strings were captured by running this file on the unchanged rpcimpl.rs (base 25902279, RS06_DUMP=<file>)
// and kept unmodified for the rewrite. `{ID}` is the id of the fixture torrent. Each case sends one request (JSON-RPC 2.0 or
// legacy Tr4) and compares the exact compact response bytes ("" = the handler sends no response).
use super::test_fixtures::*;
use crate::rpcimpl::*;
use crate::session::tr_session;
use crate::shim::gtest::*;
use crate::variant::*;
use crate::TEST_F;

pub type Rs06RpcimplTest = SessionTest;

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

const CASES: &[(&str, &str)] = &[
    (
        r#"{"jsonrpc":"2.0","method":"queue_move_top","params":{"ids":[{ID}]},"id":101}"#,
        r#"{"id":101,"jsonrpc":"2.0","result":{}}"#,
    ),
    (
        r#"{"method":"queue-move-top","arguments":{"ids":[{ID}]},"tag":102}"#,
        r#"{"arguments":{},"result":"success","tag":102}"#,
    ),
    (
        r#"{"jsonrpc":"2.0","method":"queue_move_top","params":{"ids":[999999]},"id":103}"#,
        r#"{"id":103,"jsonrpc":"2.0","result":{}}"#,
    ),
    (
        r#"{"jsonrpc":"2.0","method":"queue_move_up","params":{"ids":[{ID}]},"id":104}"#,
        r#"{"id":104,"jsonrpc":"2.0","result":{}}"#,
    ),
    (
        r#"{"method":"queue-move-up","arguments":{"ids":[{ID}]},"tag":105}"#,
        r#"{"arguments":{},"result":"success","tag":105}"#,
    ),
    (
        r#"{"jsonrpc":"2.0","method":"queue_move_up","params":{"ids":[999999]},"id":106}"#,
        r#"{"id":106,"jsonrpc":"2.0","result":{}}"#,
    ),
    (
        r#"{"jsonrpc":"2.0","method":"queue_move_down","params":{"ids":[{ID}]},"id":107}"#,
        r#"{"id":107,"jsonrpc":"2.0","result":{}}"#,
    ),
    (
        r#"{"method":"queue-move-down","arguments":{"ids":[{ID}]},"tag":108}"#,
        r#"{"arguments":{},"result":"success","tag":108}"#,
    ),
    (
        r#"{"jsonrpc":"2.0","method":"queue_move_down","params":{"ids":[999999]},"id":109}"#,
        r#"{"id":109,"jsonrpc":"2.0","result":{}}"#,
    ),
    (
        r#"{"jsonrpc":"2.0","method":"queue_move_bottom","params":{"ids":[{ID}]},"id":110}"#,
        r#"{"id":110,"jsonrpc":"2.0","result":{}}"#,
    ),
    (
        r#"{"method":"queue-move-bottom","arguments":{"ids":[{ID}]},"tag":111}"#,
        r#"{"arguments":{},"result":"success","tag":111}"#,
    ),
    (
        r#"{"jsonrpc":"2.0","method":"queue_move_bottom","params":{"ids":[999999]},"id":112}"#,
        r#"{"id":112,"jsonrpc":"2.0","result":{}}"#,
    ),
    (
        r#"{"jsonrpc":"2.0","method":"torrent_start","params":{"ids":[{ID}]},"id":113}"#,
        r#"{"id":113,"jsonrpc":"2.0","result":{}}"#,
    ),
    (
        r#"{"method":"torrent-start","arguments":{"ids":[{ID}]},"tag":114}"#,
        r#"{"arguments":{},"result":"success","tag":114}"#,
    ),
    (
        r#"{"jsonrpc":"2.0","method":"torrent_start","params":{"ids":[999999]},"id":115}"#,
        r#"{"id":115,"jsonrpc":"2.0","result":{}}"#,
    ),
    (
        r#"{"jsonrpc":"2.0","method":"torrent_start_now","params":{"ids":[{ID}]},"id":116}"#,
        r#"{"id":116,"jsonrpc":"2.0","result":{}}"#,
    ),
    (
        r#"{"method":"torrent-start-now","arguments":{"ids":[{ID}]},"tag":117}"#,
        r#"{"arguments":{},"result":"success","tag":117}"#,
    ),
    (
        r#"{"jsonrpc":"2.0","method":"torrent_start_now","params":{"ids":[999999]},"id":118}"#,
        r#"{"id":118,"jsonrpc":"2.0","result":{}}"#,
    ),
    (
        r#"{"jsonrpc":"2.0","method":"torrent_stop","params":{"ids":[{ID}]},"id":119}"#,
        r#"{"id":119,"jsonrpc":"2.0","result":{}}"#,
    ),
    (
        r#"{"method":"torrent-stop","arguments":{"ids":[{ID}]},"tag":120}"#,
        r#"{"arguments":{},"result":"success","tag":120}"#,
    ),
    (
        r#"{"jsonrpc":"2.0","method":"torrent_stop","params":{"ids":[999999]},"id":121}"#,
        r#"{"id":121,"jsonrpc":"2.0","result":{}}"#,
    ),
    (
        r#"{"jsonrpc":"2.0","method":"torrent_get","params":{"ids":[{ID}],"format":"table","fields":["id","name","queue_position"]},"id":122}"#,
        r#"{"id":122,"jsonrpc":"2.0","result":{"torrents":[["id","name","queue_position"],[1,"files-filled-with-zeroes",0]]}}"#,
    ),
    (
        r#"{"method":"torrent-get","arguments":{"ids":[{ID}],"format":"table","fields":["id","name","queuePosition"]},"tag":123}"#,
        r#"{"arguments":{"torrents":[["id","name","queuePosition"],[1,"files-filled-with-zeroes",0]]},"result":"success","tag":123}"#,
    ),
    (
        r#"{"jsonrpc":"2.0","method":"torrent_get","params":{"ids":[{ID}],"format":"object","fields":["id","name","queue_position"]},"id":124}"#,
        r#"{"id":124,"jsonrpc":"2.0","result":{"torrents":[{"id":1,"name":"files-filled-with-zeroes","queue_position":0}]}}"#,
    ),
    (
        r#"{"method":"torrent-get","arguments":{"ids":[{ID}],"format":"object","fields":["id","name","queuePosition"]},"tag":125}"#,
        r#"{"arguments":{"torrents":[{"id":1,"name":"files-filled-with-zeroes","queuePosition":0}]},"result":"success","tag":125}"#,
    ),
    (
        r#"{"jsonrpc":"2.0","method":"torrent_get","params":{"ids":[{ID}],"format":"bogus","fields":["id","name","queue_position"]},"id":126}"#,
        r#"{"id":126,"jsonrpc":"2.0","result":{"torrents":[{"id":1,"name":"files-filled-with-zeroes","queue_position":0}]}}"#,
    ),
    (
        r#"{"method":"torrent-get","arguments":{"ids":[{ID}],"format":"bogus","fields":["id","name","queuePosition"]},"tag":127}"#,
        r#"{"arguments":{"torrents":[{"id":1,"name":"files-filled-with-zeroes","queuePosition":0}]},"result":"success","tag":127}"#,
    ),
    (
        r#"{"jsonrpc":"2.0","method":"torrent_get","params":{"ids":[{ID}],"format":"table","fields":["id",7,"no_such_field","name","id"]},"id":128}"#,
        r#"{"id":128,"jsonrpc":"2.0","result":{"torrents":[["id","name","id"],[1,"files-filled-with-zeroes",1]]}}"#,
    ),
    (
        r#"{"jsonrpc":"2.0","method":"torrent_get","params":{"ids":[{ID},999999],"format":"table","fields":["id"]},"id":129}"#,
        r#"{"id":129,"jsonrpc":"2.0","result":{"torrents":[["id"],[1]]}}"#,
    ),
    (
        r#"{"jsonrpc":"2.0","method":"torrent_get","params":{"format":"object","fields":["id","hash_string"]},"id":130}"#,
        r#"{"id":130,"jsonrpc":"2.0","result":{"torrents":[{"hash_string":"fa5794674a18241bec985ddc3390e3cb171345e4","id":1}]}}"#,
    ),
    (
        r#"{"jsonrpc":"2.0","method":"torrent_set_location","params":{"ids":[{ID}]},"id":131}"#,
        r#"{"error":{"code":-32602,"data":{"error_string":"no location"},"message":"Invalid params"},"id":131,"jsonrpc":"2.0"}"#,
    ),
    (
        r#"{"jsonrpc":"2.0","method":"torrent_set_location","params":{"ids":[{ID}],"location":"relative/dir"},"id":132}"#,
        r#"{"error":{"code":3,"data":{"error_string":"new location path is not absolute"},"message":"path is not absolute"},"id":132,"jsonrpc":"2.0"}"#,
    ),
    (
        r#"{"method":"torrent-set-location","arguments":{"ids":[{ID}]},"tag":133}"#,
        r#"{"arguments":{},"result":"no location","tag":133}"#,
    ),
    (
        r#"{"method":"torrent-set-location","arguments":{"ids":[{ID}],"location":"rel"},"tag":134}"#,
        r#"{"arguments":{},"result":"new location path is not absolute","tag":134}"#,
    ),
    (
        r#"{"jsonrpc":"2.0","method":"free_space","params":{},"id":135}"#,
        r#"{"error":{"code":-32602,"data":{"error_string":"directory path argument is missing"},"message":"Invalid params"},"id":135,"jsonrpc":"2.0"}"#,
    ),
    (
        r#"{"jsonrpc":"2.0","method":"free_space","params":{"path":"relative/dir"},"id":136}"#,
        r#"{"error":{"code":3,"data":{"error_string":"directory path is not absolute"},"message":"path is not absolute"},"id":136,"jsonrpc":"2.0"}"#,
    ),
    (
        r#"{"jsonrpc":"2.0","method":"free_space","params":{"path":"/this/path/does/not/exist"},"id":137}"#,
        r#"{"error":{"code":5,"data":{"error_string":"No such file or directory","result":{"path":"/this/path/does/not/exist","size_bytes":-1,"total_size":-1}},"message":"system error"},"id":137,"jsonrpc":"2.0"}"#,
    ),
    (
        r#"{"method":"free-space","arguments":{"path":"/this/path/does/not/exist"},"tag":138}"#,
        r#"{"arguments":{"path":"/this/path/does/not/exist","size-bytes":-1,"totalSize":-1},"result":"No such file or directory","tag":138}"#,
    ),
    (
        r#"{"method":"free-space","arguments":{},"tag":139}"#,
        r#"{"arguments":{},"result":"directory path argument is missing","tag":139}"#,
    ),
    (
        r#"[{"jsonrpc":"2.0","method":"free_space","params":{},"id":140},{"jsonrpc":"2.0","method":"queue_move_top","params":{"ids":[{ID}]},"id":141},{"jsonrpc":"2.0","method":"queue_move_top","params":{"ids":[{ID}]}},{"jsonrpc":"2.0","method":"no_such_method","params":{},"id":142},5]"#,
        r#"[{"error":{"code":-32602,"data":{"error_string":"directory path argument is missing"},"message":"Invalid params"},"id":140,"jsonrpc":"2.0"},{"id":141,"jsonrpc":"2.0","result":{}},{"error":{"code":-32601,"message":"Method not found"},"id":142,"jsonrpc":"2.0"},{"error":{"code":-32600,"data":{"error_string":"request must be an Object"},"message":"Invalid Request"},"id":null,"jsonrpc":"2.0"}]"#,
    ),
    (
        r#"[{"jsonrpc":"2.0","method":"torrent_get","params":{"ids":[{ID}],"fields":["id"]},"id":141},{"jsonrpc":"2.0","method":"free_space","params":{"path":"x"},"id":142}]"#,
        r#"[{"id":141,"jsonrpc":"2.0","result":{"torrents":[{"id":1}]}},{"error":{"code":3,"data":{"error_string":"directory path is not absolute"},"message":"path is not absolute"},"id":142,"jsonrpc":"2.0"}]"#,
    ),
];

TEST_F!(Rs06RpcimplTest, GoldenHandlers, |this| {
    let tor = this.zeroTorrentInit(SessionTest__ZeroTorrentState::NoFiles);
    assert!(!tor.is_null());
    // SAFETY: `tor` is the live torrent the fixture just created (moved unsafe: the callee became `unsafe fn`, RS-18)
    let id = unsafe { crate::torrent::torrent_from_ptr(tor) }.id();
    let mut failures = Vec::new();
    let mut dump = String::new();
    for (request, expected) in CASES {
        let request = request.replace("{ID}", &id.to_string());
        let actual = exec(this.session_, &request);
        dump.push_str(&format!("{request}\t{actual}\n"));
        if actual != *expected {
            failures.push(format!(
                "request:  {request}\nexpected: {expected}\nactual:   {actual}"
            ));
        }
    }
    if let Ok(path) = std::env::var("RS06_DUMP") {
        use std::io::Write;
        let mut f = std::fs::OpenOptions::new()
            .create(true)
            .append(true)
            .open(path)
            .unwrap();
        f.write_all(dump.as_bytes()).unwrap();
    }
    // remove the fixture torrent before the assert so a mismatch does not leak it
    // SAFETY: tor is a live torrent of the test with no reference to it live across the call (the fn's contract)
    unsafe { crate::torrent::tr_torrentRemove(tor, false, None, std::ptr::null_mut()) };
    assert!(
        failures.is_empty(),
        "{} golden mismatch(es):\n{}",
        failures.len(),
        failures.join("\n\n")
    );
});
