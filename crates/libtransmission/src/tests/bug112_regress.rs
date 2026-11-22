// BUG-112 (cell A106; not translated from upstream; no line format, no ledger row). Design: docs/audit/batches/A106/
// BUG-112-design.md (r2).
// tr_session's constructor used to post the RPC server's start (start_server, queued by tr_rpc_server::new when the
// constructor's dict has rpc-enabled) before it stored the server in `rpc_server_`. A request served by the session
// thread in between read a `None` field: `Option::unwrap` panics in tr_sessionGetAntiBruteForceEnabled (session-get).
// The hook (rpc_server::start_hooks, test builds only, keyed by the RPC port) runs on the constructing thread right
// after start_server was posted. The test sends a session-get from there and expects the reply. Base: the field is still
// `None`, the session thread panics, the client gets no reply, the test fails. Head: the server is stored before the
// start is posted, so the reply is 200. Reachable only by a direct call of the public tr_session::new with
// rpc-enabled (tr_sessionInit passes an empty map), which is what this test does.
use super::rw31d_common::*;
use super::test_fixtures::Sandbox;
use crate::log::*;
use crate::quark::*;
use crate::rpc_server::start_hooks;
use crate::session::*;
use crate::transmission::*;
use crate::variant::*;
use crate::*;
use std::sync::{Arc, Mutex, PoisonError};

#[test]
fn bug112_session_get_while_constructor_holds_after_rpc_start() {
    let sandbox = Sandbox::new();
    let port = free_port();
    let mut settings = tr_sessionGetDefaultSettings();
    {
        let m = settings.get_if::<tr_variant__Map>().unwrap();
        m.insert_or_assign(TR_KEY_rpc_enabled, true);
        m.insert_or_assign(TR_KEY_rpc_port, port as i64);
        m.insert_or_assign(TR_KEY_peer_port, free_port() as i64);
        m.insert_or_assign(TR_KEY_port_forwarding_enabled, false);
        m.insert_or_assign(TR_KEY_dht_enabled, false);
        m.insert_or_assign(TR_KEY_lpd_enabled, false);
        m.insert_or_assign(TR_KEY_message_level, TR_LOG_ERROR.0 as i64);
    }
    // None = the hook has not run; Some(None) = no reply (EOF or the 10 s read timeout); Some(Some(r)) = the reply
    let reply: Arc<Mutex<Option<Option<Response>>>> = Arc::new(Mutex::new(None));
    let reply_in_hook = Arc::clone(&reply);
    start_hooks::set(
        port,
        Box::new(move || {
            let get = |raw: &[u8]| parse_response(&roundtrip(port, raw), false).map(|(r, _)| r);
            let got = get(&http11("GET", "/transmission/rpc", &[], b"")).and_then(|r409| {
                let id = r409.header("X-Transmission-Session-Id")?.to_string();
                get(&http11(
                    "POST",
                    "/transmission/rpc",
                    &[("X-Transmission-Session-Id", id.as_str())],
                    br#"{"method":"session-get","arguments":{"fields":["anti-brute-force-enabled"]}}"#,
                ))
            });
            *reply_in_hook.lock().unwrap_or_else(PoisonError::into_inner) = Some(got);
        }),
    );

    // the direct call is the only way to have the constructor post the start; tr_sessionInit passes an empty map
    let session = tr_session::new(sandbox.path(), &settings);
    assert!(!session.is_null());

    let got = reply.lock().unwrap_or_else(PoisonError::into_inner).take();
    // a failed assert leaves the session open on purpose: on the base the session thread is dead, and tr_sessionClose
    // would wait for it
    let got = got.expect("the start hook never ran (the constructor did not post the RPC start)");
    let r = got.expect("no reply to session-get while the constructor held after the RPC start");
    assert_eq!(r.status, 200, "{r:?}");
    let body: String = r
        .body_str()
        .chars()
        .filter(|c| !c.is_whitespace())
        .collect();
    assert!(body.contains(r#""result":"success""#), "{body}");
    assert!(
        body.contains(r#""anti-brute-force-enabled":false"#),
        "{body}"
    );

    // SAFETY: the session was returned by tr_session::new above and is closed exactly once, here
    unsafe { tr_sessionClose(session, 15) };
}
