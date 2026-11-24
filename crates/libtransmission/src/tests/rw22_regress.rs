// RW-22 (A78, D-8420) golden tests for the rpcimpl handler layer. Not translated from upstream; no line format, no ledger
// row. Each case sends one request (JSON-RPC 2.0 or legacy Tr4) through `tr_rpc_request_exec__2` and compares the exact
// response bytes (compact JSON): key order, error codes and strings, the error `data` of a failed handler, and the Tr4
// conversion of keys and values. Written against the unchanged handler code (port 781c5593) and kept unmodified across
// the rewrite. `{ID}` in a request is the id of the fixture torrent.
// A mismatch lists every failing case; with RW22_DUMP=<file> the actual responses are appended there (request TAB response).
use super::test_fixtures::*;
use crate::quark::*;
use crate::rpcimpl::*;
use crate::session::tr_session;
use crate::shim::gtest::*;
use crate::variant::*;
use crate::TEST_F;

pub type Rw22Test = SessionTest;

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

// tracker ids come from a process-wide counter (they depend on which tests ran before): `"id":N,"scrape"` -> `"id":_,"scrape"`
fn mask_tracker_ids(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    let mut rest = text;
    while let Some(pos) = rest.find("\"id\":") {
        let (head, tail) = rest.split_at(pos + 5);
        out.push_str(head);
        let digits = tail.bytes().take_while(u8::is_ascii_digit).count();
        if digits > 0 && tail[digits..].starts_with(",\"scrape\"") {
            out.push('_');
            rest = &tail[digits..];
        } else {
            rest = tail;
        }
    }
    out.push_str(rest);
    out
}

fn run_cases(session: *mut tr_session, id: Option<i32>, cases: &[(&str, &str)]) {
    let mut failures = Vec::new();
    let mut dump = String::new();
    for (request, expected) in cases {
        let request = match id {
            Some(id) => request.replace("{ID}", &id.to_string()),
            None => request.to_string(),
        };
        let actual = exec(session, &request);
        dump.push_str(&format!("{request}\t{actual}\n"));
        if mask_tracker_ids(&actual) != mask_tracker_ids(expected) {
            failures.push(format!(
                "request:  {request}\nexpected: {expected}\nactual:   {actual}"
            ));
        }
    }
    if let Ok(path) = std::env::var("RW22_DUMP") {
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
}

// dispatch, request validation, notifications, method lookup (no torrent)
const DISPATCH: &[(&str, &str)] = &[
    (
        r#"{"jsonrpc":"2.0","method":"session_get","params":{"fields":["peer_port"]},"id":[1]}"#,
        r#"{"error":{"code":-32600,"data":{"error_string":"id type must be String, Number, or Null"},"message":"Invalid Request"},"id":null,"jsonrpc":"2.0"}"#,
    ),
    (
        r#"{"jsonrpc":"2.0","method":"no_such_method","id":1}"#,
        r#"{"error":{"code":-32601,"message":"Method not found"},"id":1,"jsonrpc":"2.0"}"#,
    ),
    (
        r#"{"method":"no-such-method","tag":1}"#,
        r#"{"arguments":{},"result":"no method name","tag":1}"#,
    ),
    (r#"{"jsonrpc":"2.0","method":"session_stats"}"#, ""),
    (r#"{"jsonrpc":"2.0","method":"free_space","params":{}}"#, ""),
    (
        r#"{"jsonrpc":"1.0","method":"session_get","id":1}"#,
        r#"{"error":{"code":-32600,"data":{"error_string":"JSON-RPC version is not 2.0"},"message":"Invalid Request"},"id":null,"jsonrpc":"2.0"}"#,
    ),
    (
        r#"[]"#,
        r#"{"error":{"code":-32600,"data":{"error_string":"batch must not be empty"},"message":"Invalid Request"},"id":null,"jsonrpc":"2.0"}"#,
    ),
    (
        r#"7"#,
        r#"{"error":{"code":-32600,"data":{"error_string":"request must be an Array or Object"},"message":"Invalid Request"},"id":null,"jsonrpc":"2.0"}"#,
    ),
    (
        r#"{"jsonrpc":"2.0","method":"queue_move_top","params":{"ids":[999]},"id":"q"}"#,
        r#"{"id":"q","jsonrpc":"2.0","result":{}}"#,
    ),
    (
        r#"{"jsonrpc":"2.0","method":"torrent_start","params":{"ids":[999]},"id":2}"#,
        r#"{"id":2,"jsonrpc":"2.0","result":{}}"#,
    ),
    (
        r#"{"jsonrpc":"2.0","method":"torrent_stop","params":{"ids":"nohash"},"id":3}"#,
        r#"{"id":3,"jsonrpc":"2.0","result":{}}"#,
    ),
    (
        r#"{"method":"torrent-verify","arguments":{"ids":[]},"tag":4}"#,
        r#"{"arguments":{},"result":"success","tag":4}"#,
    ),
    (
        r#"{"method":"torrent-reannounce","arguments":{"ids":[999]},"tag":5}"#,
        r#"{"arguments":{},"result":"success","tag":5}"#,
    ),
    (
        r#"{"jsonrpc":"2.0","method":"torrent_remove","params":{"ids":[99999999999]},"id":6}"#,
        r#"{"id":6,"jsonrpc":"2.0","result":{}}"#,
    ),
];

// session-level handlers: free-space, session-set/get, group-set/get, torrent-add errors
const SESSION: &[(&str, &str)] = &[
    (
        r#"{"jsonrpc":"2.0","method":"free_space","params":{},"id":1}"#,
        r#"{"error":{"code":-32602,"data":{"error_string":"directory path argument is missing"},"message":"Invalid params"},"id":1,"jsonrpc":"2.0"}"#,
    ),
    (
        r#"{"jsonrpc":"2.0","method":"free_space","params":{"path":"a/b"},"id":2}"#,
        r#"{"error":{"code":3,"data":{"error_string":"directory path is not absolute"},"message":"path is not absolute"},"id":2,"jsonrpc":"2.0"}"#,
    ),
    (
        r#"{"jsonrpc":"2.0","method":"free_space","params":{"path":"/nonexistent-rw22/x"},"id":3}"#,
        r#"{"error":{"code":5,"data":{"error_string":"No such file or directory","result":{"path":"/nonexistent-rw22/x","size_bytes":-1,"total_size":-1}},"message":"system error"},"id":3,"jsonrpc":"2.0"}"#,
    ),
    (
        r#"{"method":"free-space","arguments":{"path":"/nonexistent-rw22/x"},"tag":4}"#,
        r#"{"arguments":{"path":"/nonexistent-rw22/x","size-bytes":-1,"totalSize":-1},"result":"No such file or directory","tag":4}"#,
    ),
    (
        r#"{"method":"free-space","arguments":{"path":"rel"},"tag":5}"#,
        r#"{"arguments":{},"result":"directory path is not absolute","tag":5}"#,
    ),
    (
        r#"{"jsonrpc":"2.0","method":"session_set","params":{"peer_port":70000},"id":6}"#,
        r#"{"error":{"code":-32602,"data":{"error_string":"peer_port: value 70000 is out of range"},"message":"Invalid params"},"id":6,"jsonrpc":"2.0"}"#,
    ),
    (
        r#"{"jsonrpc":"2.0","method":"session_set","params":{"speed_limit_down":-5},"id":7}"#,
        r#"{"id":7,"jsonrpc":"2.0","result":{}}"#,
    ),
    (
        r#"{"method":"session-set","arguments":{"peer-limit-global":-1},"tag":8}"#,
        r#"{"arguments":{},"result":"peer_limit_global: value -1 is out of range","tag":8}"#,
    ),
    (
        r#"{"method":"session-set","arguments":{"speed-limit-down":77,"speed-limit-down-enabled":1,"alt-speed-up":12.0,"seedRatioLimit":3},"tag":9}"#,
        r#"{"arguments":{},"result":"success","tag":9}"#,
    ),
    (
        r#"{"method":"session-get","arguments":{"fields":["speed-limit-down","speed-limit-down-enabled","alt-speed-up","seedRatioLimit","seedRatioLimited","rpc-version","rpc-version-minimum","peer-limit-global","no-such-field"]},"tag":10}"#,
        r#"{"arguments":{"alt-speed-up":50,"peer-limit-global":200,"rpc-version":19,"rpc-version-minimum":14,"seedRatioLimit":3.0,"seedRatioLimited":false,"speed-limit-down":77,"speed-limit-down-enabled":true},"result":"success","tag":10}"#,
    ),
    (
        r#"{"jsonrpc":"2.0","method":"session_get","params":{"fields":["speed_limit_down","speed_limit_down_enabled","alt_speed_up","seed_ratio_limit","rpc_version","units"]},"id":11}"#,
        r#"{"id":11,"jsonrpc":"2.0","result":{"alt_speed_up":50,"rpc_version":19,"seed_ratio_limit":3.0,"speed_limit_down":77,"speed_limit_down_enabled":true,"units":{"memory_bytes":1024,"memory_units":["B","KiB","MiB","GiB","TiB"],"size_bytes":1000,"size_units":["B","kB","MB","GB","TB"],"speed_bytes":1000,"speed_units":["B/s","kB/s","MB/s","GB/s","TB/s"]}}}"#,
    ),
    (
        r#"{"jsonrpc":"2.0","method":"group_set","params":{"name":"g1","speed_limit_down":10,"speed_limit_down_enabled":true,"honors_session_limits":false},"id":12}"#,
        r#"{"id":12,"jsonrpc":"2.0","result":{}}"#,
    ),
    (
        r#"{"jsonrpc":"2.0","method":"group_set","params":{"name":"g2","speed_limit_up":-1},"id":13}"#,
        r#"{"id":13,"jsonrpc":"2.0","result":{}}"#,
    ),
    (
        r#"{"jsonrpc":"2.0","method":"group_set","params":{"speed_limit_up":5},"id":14}"#,
        r#"{"error":{"code":-32602,"data":{"error_string":"No group name given"},"message":"Invalid params"},"id":14,"jsonrpc":"2.0"}"#,
    ),
    (
        r#"{"jsonrpc":"2.0","method":"group_get","params":{"group":"g1"},"id":15}"#,
        r#"{"id":15,"jsonrpc":"2.0","result":{"group":[{"honors_session_limits":false,"name":"g1","speed_limit_down":10,"speed_limit_down_enabled":true,"speed_limit_up":0,"speed_limit_up_enabled":false},{"honors_session_limits":true,"name":"g2","speed_limit_down":0,"speed_limit_down_enabled":false,"speed_limit_up":18446744073709552,"speed_limit_up_enabled":false}]}}"#,
    ),
    (
        r#"{"method":"group-get","arguments":{"group":["g1"]},"tag":16}"#,
        r#"{"arguments":{"group":[{"honorsSessionLimits":false,"name":"g1","speed-limit-down":10,"speed-limit-down-enabled":true,"speed-limit-up":0,"speed-limit-up-enabled":false},{"honorsSessionLimits":true,"name":"g2","speed-limit-down":0,"speed-limit-down-enabled":false,"speed-limit-up":18446744073709552,"speed-limit-up-enabled":false}]},"result":"success","tag":16}"#,
    ),
    (
        r#"{"jsonrpc":"2.0","method":"torrent_add","params":{},"id":17}"#,
        r#"{"error":{"code":-32602,"data":{"error_string":"no filename or metainfo specified"},"message":"Invalid params"},"id":17,"jsonrpc":"2.0"}"#,
    ),
    (
        r#"{"method":"torrent-add","arguments":{"metainfo":"!!notbase64"},"tag":18}"#,
        r#"{"arguments":{},"result":"unrecognized info","tag":18}"#,
    ),
    (
        r#"{"jsonrpc":"2.0","method":"torrent_add","params":{"filename":"/nonexistent-rw22/x.torrent","bandwidth_priority":7},"id":19}"#,
        r#"{"error":{"code":-32602,"data":{"error_string":"bandwidth_priority: value 7 is out of range"},"message":"Invalid params"},"id":19,"jsonrpc":"2.0"}"#,
    ),
    (
        r#"{"jsonrpc":"2.0","method":"torrent_add","params":{"filename":"/nonexistent-rw22/x.torrent","peer_limit":70000},"id":20}"#,
        r#"{"error":{"code":-32602,"data":{"error_string":"peer_limit: value 70000 is out of range"},"message":"Invalid params"},"id":20,"jsonrpc":"2.0"}"#,
    ),
    (
        r#"{"jsonrpc":"2.0","method":"torrent_set_location","params":{"ids":[1]},"id":21}"#,
        r#"{"error":{"code":-32602,"data":{"error_string":"no location"},"message":"Invalid params"},"id":21,"jsonrpc":"2.0"}"#,
    ),
    (
        r#"{"jsonrpc":"2.0","method":"torrent_set_location","params":{"ids":[1],"location":"rel/dir"},"id":22}"#,
        r#"{"error":{"code":3,"data":{"error_string":"new location path is not absolute"},"message":"path is not absolute"},"id":22,"jsonrpc":"2.0"}"#,
    ),
];

// torrent-set argument checks and per-setter errors, then torrent-get (object, table, Tr4)
const TORRENT: &[(&str, &str)] = &[
    (
        r#"{"jsonrpc":"2.0","method":"torrent_set","params":{"ids":[{ID}],"bandwidth_priority":2},"id":1}"#,
        r#"{"error":{"code":-32602,"data":{"error_string":"bandwidth_priority: value 2 is out of range"},"message":"Invalid params"},"id":1,"jsonrpc":"2.0"}"#,
    ),
    (
        r#"{"jsonrpc":"2.0","method":"torrent_set","params":{"ids":[{ID}],"peer_limit":65536},"id":2}"#,
        r#"{"error":{"code":-32602,"data":{"error_string":"peer_limit: value 65536 is out of range"},"message":"Invalid params"},"id":2,"jsonrpc":"2.0"}"#,
    ),
    (
        r#"{"jsonrpc":"2.0","method":"torrent_set","params":{"ids":[{ID}],"seed_ratio_mode":3},"id":3}"#,
        r#"{"error":{"code":-32602,"data":{"error_string":"seed_ratio_mode: value 3 is out of range"},"message":"Invalid params"},"id":3,"jsonrpc":"2.0"}"#,
    ),
    (
        r#"{"jsonrpc":"2.0","method":"torrent_set","params":{"ids":[{ID}],"queue_position":-1},"id":4}"#,
        r#"{"error":{"code":-32602,"data":{"error_string":"queue_position: value -1 is out of range"},"message":"Invalid params"},"id":4,"jsonrpc":"2.0"}"#,
    ),
    (
        r#"{"jsonrpc":"2.0","method":"torrent_set","params":{"ids":[{ID}],"sequential_download_from_piece":-1},"id":5}"#,
        r#"{"error":{"code":-32602,"data":{"error_string":"sequential_download_from_piece: value -1 is out of range"},"message":"Invalid params"},"id":5,"jsonrpc":"2.0"}"#,
    ),
    (
        r#"{"jsonrpc":"2.0","method":"torrent_set","params":{"ids":[{ID}],"sequential_download_from_piece":1000000},"id":6}"#,
        r#"{"error":{"code":7,"data":{"error_string":"piece to sequentially download from is outside pieces range"},"message":"piece index out of range"},"id":6,"jsonrpc":"2.0"}"#,
    ),
    (
        r#"{"jsonrpc":"2.0","method":"torrent_set","params":{"ids":[{ID}],"labels":[""]},"id":7}"#,
        r#"{"error":{"code":-32602,"data":{"error_string":"labels cannot be empty"},"message":"Invalid params"},"id":7,"jsonrpc":"2.0"}"#,
    ),
    (
        r#"{"jsonrpc":"2.0","method":"torrent_set","params":{"ids":[{ID}],"labels":["a,b"]},"id":8}"#,
        r#"{"error":{"code":-32602,"data":{"error_string":"labels cannot contain comma (,) character"},"message":"Invalid params"},"id":8,"jsonrpc":"2.0"}"#,
    ),
    (
        r#"{"jsonrpc":"2.0","method":"torrent_set","params":{"ids":[{ID}],"files_wanted":[99]},"id":9}"#,
        r#"{"error":{"code":6,"message":"file index out of range"},"id":9,"jsonrpc":"2.0"}"#,
    ),
    (
        r#"{"jsonrpc":"2.0","method":"torrent_set","params":{"ids":[{ID}],"priority_high":[-1]},"id":10}"#,
        r#"{"error":{"code":6,"message":"file index out of range"},"id":10,"jsonrpc":"2.0"}"#,
    ),
    (
        r#"{"jsonrpc":"2.0","method":"torrent_set","params":{"ids":[{ID}],"tracker_add":["http://rw22.example/announce"]},"id":11}"#,
        r#"{"id":11,"jsonrpc":"2.0","result":{}}"#,
    ),
    (
        r#"{"jsonrpc":"2.0","method":"torrent_set","params":{"ids":[{ID}],"tracker_add":["http://rw22.example/announce"]},"id":12}"#,
        r#"{"error":{"code":1,"message":"error setting announce list"},"id":12,"jsonrpc":"2.0"}"#,
    ),
    (
        r#"{"jsonrpc":"2.0","method":"torrent_set","params":{"ids":[{ID}],"tracker_remove":[99999999999]},"id":13}"#,
        r#"{"error":{"code":2,"data":{"error_string":"tracker id is out of range"},"message":"Invalid tracker list"},"id":13,"jsonrpc":"2.0"}"#,
    ),
    (
        r#"{"jsonrpc":"2.0","method":"torrent_set","params":{"ids":[{ID}],"tracker_replace":[99999999999,"http://x/a"]},"id":14}"#,
        r#"{"error":{"code":2,"data":{"error_string":"tracker id is out of range"},"message":"Invalid tracker list"},"id":14,"jsonrpc":"2.0"}"#,
    ),
    (
        r#"{"jsonrpc":"2.0","method":"torrent_set","params":{"ids":[{ID}],"tracker_list":"not a url"},"id":15}"#,
        r#"{"error":{"code":2,"message":"Invalid tracker list"},"id":15,"jsonrpc":"2.0"}"#,
    ),
    (
        r#"{"jsonrpc":"2.0","method":"torrent_set","params":{"ids":[{ID}],"labels":[""],"files_wanted":[99],"tracker_list":"not a url"},"id":16}"#,
        r#"{"error":{"code":-32602,"data":{"error_string":"labels cannot be empty"},"message":"Invalid params"},"id":16,"jsonrpc":"2.0"}"#,
    ),
    (
        r#"{"method":"torrent-set","arguments":{"ids":[{ID}],"labels":[""]},"tag":17}"#,
        r#"{"arguments":{},"result":"labels cannot be empty","tag":17}"#,
    ),
    (
        r#"{"method":"torrent-set","arguments":{"ids":[{ID}],"peer-limit":70000},"tag":18}"#,
        r#"{"arguments":{},"result":"peer_limit: value 70000 is out of range","tag":18}"#,
    ),
    (
        r#"{"method":"torrent-set","arguments":{"ids":[{ID}],"downloadLimit":100.7,"downloadLimited":1,"seedRatioLimit":2,"seedIdleMode":1,"seedIdleLimit":30,"labels":[" x ","y"],"group":"g9"},"tag":19}"#,
        r#"{"arguments":{},"result":"success","tag":19}"#,
    ),
    (
        r#"{"jsonrpc":"2.0","method":"torrent_get","params":{"ids":[{ID}]},"id":20}"#,
        r#"{"error":{"code":-32602,"data":{"error_string":"no fields specified"},"message":"Invalid params"},"id":20,"jsonrpc":"2.0"}"#,
    ),
    (
        r#"{"jsonrpc":"2.0","method":"torrent_get","params":{"ids":[{ID}],"fields":["bogus"]},"id":21}"#,
        r#"{"error":{"code":-32602,"data":{"error_string":"no fields specified"},"message":"Invalid params"},"id":21,"jsonrpc":"2.0"}"#,
    ),
    (
        r#"{"jsonrpc":"2.0","method":"torrent_get","params":{"ids":[{ID}],"fields":["id","name","bogus","hash_string","total_size","is_private","download_limit","download_limited","seed_ratio_limit","seed_idle_mode","seed_idle_limit","labels","group","peer_limit","trackers","file_count","wanted","priorities"]},"id":22}"#,
        r#"{"id":22,"jsonrpc":"2.0","result":{"torrents":[{"download_limit":100,"download_limited":true,"file_count":3,"group":"g9","hash_string":"fa5794674a18241bec985ddc3390e3cb171345e4","id":1,"is_private":false,"labels":["x","y"],"name":"files-filled-with-zeroes","peer_limit":50,"priorities":[0,0,0],"seed_idle_limit":30,"seed_idle_mode":1,"seed_ratio_limit":2.0,"total_size":1053184,"trackers":[{"announce":"http://www.example.com/announce","id":15,"scrape":"http://www.example.com/scrape","sitename":"example","tier":0},{"announce":"http://rw22.example/announce","id":16,"scrape":"http://rw22.example/scrape","sitename":"rw22","tier":1}],"wanted":[true,true,true]}]}}"#,
    ),
    (
        r#"{"jsonrpc":"2.0","method":"torrent_get","params":{"ids":[{ID}],"format":"table","fields":["id","name","labels","file_count"]},"id":23}"#,
        r#"{"id":23,"jsonrpc":"2.0","result":{"torrents":[["id","name","labels","file_count"],[1,"files-filled-with-zeroes",["x","y"],3]]}}"#,
    ),
    (
        r#"{"method":"torrent-get","arguments":{"ids":[{ID}],"fields":["id","name","hashString","totalSize","isPrivate","downloadLimit","downloadLimited","seedRatioLimit","seedIdleMode","labels","group","peer-limit","trackers","fileStats","wanted","priorities","files"]},"tag":24}"#,
        r#"{"arguments":{"torrents":[{"downloadLimit":100,"downloadLimited":true,"fileStats":[{"bytesCompleted":0,"priority":0,"wanted":true},{"bytesCompleted":0,"priority":0,"wanted":true},{"bytesCompleted":0,"priority":0,"wanted":true}],"files":[{"begin_piece":0,"bytesCompleted":0,"end_piece":32,"length":1048576,"name":"files-filled-with-zeroes/1048576"},{"begin_piece":32,"bytesCompleted":0,"end_piece":33,"length":4096,"name":"files-filled-with-zeroes/4096"},{"begin_piece":32,"bytesCompleted":0,"end_piece":33,"length":512,"name":"files-filled-with-zeroes/512"}],"group":"g9","hashString":"fa5794674a18241bec985ddc3390e3cb171345e4","id":1,"isPrivate":false,"labels":["x","y"],"name":"files-filled-with-zeroes","peer-limit":50,"priorities":[0,0,0],"seedIdleMode":1,"seedRatioLimit":2.0,"totalSize":1053184,"trackers":[{"announce":"http://www.example.com/announce","id":15,"scrape":"http://www.example.com/scrape","sitename":"example","tier":0},{"announce":"http://rw22.example/announce","id":16,"scrape":"http://rw22.example/scrape","sitename":"rw22","tier":1}],"wanted":[1,1,1]}]},"result":"success","tag":24}"#,
    ),
    (
        r#"{"method":"torrent-get","arguments":{"ids":[{ID}],"format":"table","fields":["id","hashString","peer-limit"]},"tag":25}"#,
        r#"{"arguments":{"torrents":[["id","hashString","peer-limit"],[1,"fa5794674a18241bec985ddc3390e3cb171345e4",50]]},"result":"success","tag":25}"#,
    ),
    (
        r#"{"jsonrpc":"2.0","method":"torrent_get","params":{"ids":[{ID},999,"nohash"],"fields":["id"]},"id":26}"#,
        r#"{"id":26,"jsonrpc":"2.0","result":{"torrents":[{"id":1}]}}"#,
    ),
    (
        r#"{"jsonrpc":"2.0","method":"torrent_rename_path","params":{"ids":[{ID},{ID}],"path":"a","name":"b"},"id":27}"#,
        r#"{"error":{"code":-32602,"data":{"error_string":"torrent_rename_path requires 1 torrent"},"message":"Invalid params"},"id":27,"jsonrpc":"2.0"}"#,
    ),
    (
        r#"{"jsonrpc":"2.0","method":"queue_move_bottom","params":{"ids":[{ID}]},"id":28}"#,
        r#"{"id":28,"jsonrpc":"2.0","result":{}}"#,
    ),
    (
        r#"{"jsonrpc":"2.0","method":"torrent_set_location","params":{"ids":[{ID}],"location":"rel/dir","move":true},"id":29}"#,
        r#"{"error":{"code":3,"data":{"error_string":"new location path is not absolute"},"message":"path is not absolute"},"id":29,"jsonrpc":"2.0"}"#,
    ),
];

TEST_F!(Rw22Test, GoldenDispatch, |this| {
    run_cases(this.session_, None, DISPATCH);
});

TEST_F!(Rw22Test, GoldenSession, |this| {
    run_cases(this.session_, None, SESSION);
});

TEST_F!(Rw22Test, GoldenTorrent, |this| {
    let tor = this.zeroTorrentInit(SessionTest__ZeroTorrentState::NoFiles);
    assert!(!tor.is_null());
    // SAFETY: `tor` is the live torrent the fixture just created (moved unsafe: the callee became `unsafe fn`, RS-18)
    let id = unsafe { crate::torrent::torrent_from_ptr(tor) }.id();
    run_cases(this.session_, Some(id), TORRENT);
});

// torrent-get with ids "recently-active" and no usable fields: the error carries the `removed` list the handler had built
// (JSON-RPC `error.data.result`, Tr4 `arguments`). On the JSON-RPC path the id is the snake form "recently_active"
// (kebab is converted only on the legacy Tr4 path); the kebab-id JSON-RPC cases below pin that it matches nothing.
const RECENTLY_ACTIVE: &[(&str, &str)] = &[
    (
        r#"{"jsonrpc":"2.0","method":"torrent_get","params":{"ids":"recently-active"},"id":40}"#,
        r#"{"error":{"code":-32602,"data":{"error_string":"no fields specified"},"message":"Invalid params"},"id":40,"jsonrpc":"2.0"}"#,
    ),
    (
        r#"{"method":"torrent-get","arguments":{"ids":"recently-active"},"tag":41}"#,
        r#"{"arguments":{"removed":[1]},"result":"no fields specified","tag":41}"#,
    ),
    (
        r#"{"jsonrpc":"2.0","method":"torrent_get","params":{"ids":"recently-active","fields":["no_such_field"]},"id":42}"#,
        r#"{"error":{"code":-32602,"data":{"error_string":"no fields specified"},"message":"Invalid params"},"id":42,"jsonrpc":"2.0"}"#,
    ),
    (
        r#"{"method":"torrent-get","arguments":{"ids":"recently-active","fields":[]},"tag":43}"#,
        r#"{"arguments":{"removed":[1]},"result":"no fields specified","tag":43}"#,
    ),
    (
        r#"{"jsonrpc":"2.0","method":"torrent_get","params":{"ids":"recently_active"},"id":45}"#,
        r#"{"error":{"code":-32602,"data":{"error_string":"no fields specified","result":{"removed":[1]}},"message":"Invalid params"},"id":45,"jsonrpc":"2.0"}"#,
    ),
    (
        r#"{"jsonrpc":"2.0","method":"torrent_get","params":{"ids":"recently_active","fields":["no_such_field"]},"id":46}"#,
        r#"{"error":{"code":-32602,"data":{"error_string":"no fields specified","result":{"removed":[1]}},"message":"Invalid params"},"id":46,"jsonrpc":"2.0"}"#,
    ),
    (
        r#"{"jsonrpc":"2.0","method":"torrent_get","params":{"ids":[999]},"id":44}"#,
        r#"{"error":{"code":-32602,"data":{"error_string":"no fields specified"},"message":"Invalid params"},"id":44,"jsonrpc":"2.0"}"#,
    ),
];

TEST_F!(Rw22Test, GoldenTorrentGetRecentlyActive, |this| {
    let tor = this.zeroTorrentInit(SessionTest__ZeroTorrentState::NoFiles);
    assert!(!tor.is_null());
    // SAFETY: `tor` is the live torrent the fixture just created (moved unsafe: the callee became `unsafe fn`, RS-18)
    let id = unsafe { crate::torrent::torrent_from_ptr(tor) }.id();
    let r = exec(
        this.session_,
        &format!(
            r#"{{"jsonrpc":"2.0","method":"torrent_remove","params":{{"ids":[{id}]}},"id":39}}"#
        ),
    );
    assert_eq!(r, r#"{"id":39,"jsonrpc":"2.0","result":{}}"#);
    // the removal is applied on the session thread: wait until the list shows it
    for _ in 0..500 {
        let r = exec(
            this.session_,
            r#"{"method":"torrent-get","arguments":{"ids":"recently-active"},"tag":38}"#,
        );
        if r.contains("\"removed\":[1]") {
            break;
        }
        std::thread::sleep(std::time::Duration::from_millis(10));
    }
    run_cases(this.session_, None, RECENTLY_ACTIVE);
});

// the supported torrent-get keys (one per call, object format) answer with exactly that key; an unknown key is dropped
TEST_F!(Rw22Test, GoldenTorrentGetKeySet, |this| {
    let tor = this.zeroTorrentInit(SessionTest__ZeroTorrentState::NoFiles);
    assert!(!tor.is_null());
    // SAFETY: `tor` is the live torrent the fixture just created (moved unsafe: the callee became `unsafe fn`, RS-18)
    let id = unsafe { crate::torrent::torrent_from_ptr(tor) }.id();
    let mut supported = Vec::new();
    for key in RW22_ALL_KEYS {
        let r = exec(
            this.session_,
            &format!(
                r#"{{"jsonrpc":"2.0","method":"torrent_get","params":{{"ids":[{id}],"fields":["{key}"]}},"id":1}}"#
            ),
        );
        if r.contains("\"torrents\"") {
            assert!(r.contains(&format!("\"{key}\":")), "{key}: {r}");
            supported.push(*key);
        }
    }
    assert_eq!(supported.join(","), RW22_SUPPORTED);
});

const RW22_ALL_KEYS: &[&str] = &[
    "activity_date",
    "added_date",
    "availability",
    "bandwidth_priority",
    "bytes_completed",
    "comment",
    "corrupt_ever",
    "creator",
    "date_created",
    "desired_available",
    "done_date",
    "download_dir",
    "download_limit",
    "download_limited",
    "downloaded_ever",
    "edit_date",
    "error",
    "error_string",
    "eta",
    "eta_idle",
    "file_count",
    "file_stats",
    "files",
    "group",
    "hash_string",
    "have_unchecked",
    "have_valid",
    "honors_session_limits",
    "id",
    "is_finished",
    "is_private",
    "is_stalled",
    "labels",
    "left_until_done",
    "magnet_link",
    "manual_announce_time",
    "max_connected_peers",
    "metadata_percent_complete",
    "name",
    "peer_limit",
    "peers",
    "peers_connected",
    "peers_from",
    "peers_getting_from_us",
    "peers_sending_to_us",
    "percent_complete",
    "percent_done",
    "piece_count",
    "piece_size",
    "pieces",
    "primary_mime_type",
    "priorities",
    "queue_position",
    "rate_download",
    "rate_upload",
    "recheck_progress",
    "seconds_downloading",
    "seconds_seeding",
    "seed_idle_limit",
    "seed_idle_mode",
    "seed_ratio_limit",
    "seed_ratio_mode",
    "sequential_download",
    "sequential_download_from_piece",
    "size_when_done",
    "source",
    "start_date",
    "status",
    "torrent_file",
    "total_size",
    "tracker_list",
    "tracker_stats",
    "trackers",
    "upload_limit",
    "upload_limited",
    "upload_ratio",
    "uploaded_ever",
    "wanted",
    "webseeds",
    "webseeds_sending_to_us",
    "bogus",
    "fields",
    "ids",
    "removed",
    "session_id",
];

const RW22_SUPPORTED: &str = "activity_date,added_date,availability,bandwidth_priority,bytes_completed,comment,corrupt_ever,creator,date_created,desired_available,done_date,download_dir,download_limit,download_limited,downloaded_ever,edit_date,error,error_string,eta,eta_idle,file_count,file_stats,files,group,hash_string,have_unchecked,have_valid,honors_session_limits,id,is_finished,is_private,is_stalled,labels,left_until_done,magnet_link,manual_announce_time,max_connected_peers,metadata_percent_complete,name,peer_limit,peers,peers_connected,peers_from,peers_getting_from_us,peers_sending_to_us,percent_complete,percent_done,piece_count,piece_size,pieces,primary_mime_type,priorities,queue_position,rate_download,rate_upload,recheck_progress,seconds_downloading,seconds_seeding,seed_idle_limit,seed_idle_mode,seed_ratio_limit,seed_ratio_mode,sequential_download,sequential_download_from_piece,size_when_done,source,start_date,status,torrent_file,total_size,tracker_list,tracker_stats,trackers,upload_limit,upload_limited,upload_ratio,uploaded_ever,wanted,webseeds,webseeds_sending_to_us";
