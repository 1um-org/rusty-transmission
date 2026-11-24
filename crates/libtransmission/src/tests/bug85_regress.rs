// BUG-85 (A78, D-19014) golden test. Not translated from upstream; no line format, no ledger row.
// RPC group-set has no range check on speed-limit-down/up (upstream rpcimpl.cc:1936 groupSet). A negative value wraps
// when read back: -1 reads back 18446744073709552 in the reference (4.1.4) and in Rust (UPSTREAM_BUGS row
// UB-rpcimpl-groupset-001, evidence ci-logs/A78-BUG85-reference.log). An unsigned value above i64::MAX reads back
// 18446744073709552 in the reference but 0 in Rust, because of the deliberate deviation DEV variant_json.017
// (BUG-32/JSON-B7, D-3731: such a number parses as a double, which groupSet's value_if::<i64> ignores). The deviation
// stays (D-19014); this test pins both read-backs on the code as it is.
use super::test_fixtures::*;
use crate::rpcimpl::*;
use crate::session::tr_session;
use crate::shim::gtest::*;
use crate::variant::*;
use crate::TEST_F;

pub type Bug85Test = SessionTest;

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

fn check(session: *mut tr_session, request: &str, expected: &str) {
    let actual = exec(session, request);
    assert_eq!(actual, expected, "request: {request}");
}

TEST_F!(Bug85Test, GroupSetSpeedLimitWrap, |this| {
    let s = this.session_;
    // Tr4: -1 wraps to 18446744073709552 (same as the reference)
    check(
        s,
        r#"{"method":"group-set","arguments":{"name":"g1","speed-limit-down":-1,"speed-limit-down-enabled":true},"tag":1}"#,
        r#"{"arguments":{},"result":"success","tag":1}"#,
    );
    check(
        s,
        r#"{"method":"group-get","arguments":{"name":"g1"},"tag":2}"#,
        r#"{"arguments":{"group":[{"honorsSessionLimits":true,"name":"g1","speed-limit-down":18446744073709552,"speed-limit-down-enabled":true,"speed-limit-up":0,"speed-limit-up-enabled":false}]},"result":"success","tag":2}"#,
    );
    check(
        s,
        r#"{"method":"group-set","arguments":{"name":"g2","speed-limit-up":-1},"tag":3}"#,
        r#"{"arguments":{},"result":"success","tag":3}"#,
    );
    check(
        s,
        r#"{"method":"group-get","arguments":{"name":"g2"},"tag":4}"#,
        r#"{"arguments":{"group":[{"honorsSessionLimits":true,"name":"g2","speed-limit-down":0,"speed-limit-down-enabled":false,"speed-limit-up":18446744073709552,"speed-limit-up-enabled":false}]},"result":"success","tag":4}"#,
    );
    // Tr4: u64::MAX is ignored in Rust (DEV variant_json.017); the reference reads back 18446744073709552
    check(
        s,
        r#"{"method":"group-set","arguments":{"name":"g3","speed-limit-down":18446744073709551615},"tag":5}"#,
        r#"{"arguments":{},"result":"success","tag":5}"#,
    );
    check(
        s,
        r#"{"method":"group-get","arguments":{"name":"g3"},"tag":6}"#,
        r#"{"arguments":{"group":[{"honorsSessionLimits":true,"name":"g3","speed-limit-down":0,"speed-limit-down-enabled":false,"speed-limit-up":0,"speed-limit-up-enabled":false}]},"result":"success","tag":6}"#,
    );
    // JSON-RPC
    check(
        s,
        r#"{"jsonrpc":"2.0","method":"group_set","params":{"name":"g4","speed_limit_down":-1,"speed_limit_down_enabled":true},"id":7}"#,
        r#"{"id":7,"jsonrpc":"2.0","result":{}}"#,
    );
    check(
        s,
        r#"{"jsonrpc":"2.0","method":"group_get","params":{"name":"g4"},"id":8}"#,
        r#"{"id":8,"jsonrpc":"2.0","result":{"group":[{"honors_session_limits":true,"name":"g4","speed_limit_down":18446744073709552,"speed_limit_down_enabled":true,"speed_limit_up":0,"speed_limit_up_enabled":false}]}}"#,
    );
    check(
        s,
        r#"{"jsonrpc":"2.0","method":"group_set","params":{"name":"g5","speed_limit_up":-1},"id":9}"#,
        r#"{"id":9,"jsonrpc":"2.0","result":{}}"#,
    );
    check(
        s,
        r#"{"jsonrpc":"2.0","method":"group_get","params":{"name":"g5"},"id":10}"#,
        r#"{"id":10,"jsonrpc":"2.0","result":{"group":[{"honors_session_limits":true,"name":"g5","speed_limit_down":0,"speed_limit_down_enabled":false,"speed_limit_up":18446744073709552,"speed_limit_up_enabled":false}]}}"#,
    );
    check(
        s,
        r#"{"jsonrpc":"2.0","method":"group_set","params":{"name":"g6","speed_limit_down":18446744073709551615},"id":11}"#,
        r#"{"id":11,"jsonrpc":"2.0","result":{}}"#,
    );
    check(
        s,
        r#"{"jsonrpc":"2.0","method":"group_get","params":{"name":"g6"},"id":12}"#,
        r#"{"id":12,"jsonrpc":"2.0","result":{"group":[{"honors_session_limits":true,"name":"g6","speed_limit_down":0,"speed_limit_down_enabled":false,"speed_limit_up":0,"speed_limit_up_enabled":false}]}}"#,
    );
});
