// BUG-112 (cell A106; not translated from upstream; no line format, no ledger row). Design: docs/audit/batches/A106/
// BUG-112-design.md (r2).
// tr_session's constructor used to post the RPC server's start (start_server, queued by tr_rpc_server::new when the
// constructor's dict has rpc-enabled) before it stored the server in `rpc_server_`; a session-get served in between read
// a `None` field and panicked. Current design (BUG-111, DEV session.641/642): a start gate holds the session thread
// until the constructor returns. The hook (rpc_server::start_hooks, test builds only, keyed by the RPC port) runs on the
// constructing thread right after start_server was posted. There the test checks that the RPC listener is NOT up (a
// connect is refused) because the gate still holds. After tr_session::new returns, the gate is released and a
// session-get must answer 200. Without the gate the listener comes up while the hook runs and the test fails.
// Reachable only by a direct call of the public tr_session::new with rpc-enabled (tr_sessionInit passes an empty map).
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
    // [deviation: session.642] D-647 grant (BUG-111, session.641): the start gate holds the session thread until the constructor returns, so while
    // the hook runs on the constructing thread the RPC listener is not bound. None = the hook has not run;
    // Some(true) = a connect to the RPC port was refused (the listener is not up); Some(false) = it connected.
    let refused: Arc<Mutex<Option<bool>>> = Arc::new(Mutex::new(None));
    let refused_in_hook = Arc::clone(&refused);
    start_hooks::set(
        port,
        Box::new(move || {
            // bounded wait: without the gate the session thread binds the listener within a few ms
            let mut up = false;
            for _ in 0..40 {
                match std::net::TcpStream::connect(("127.0.0.1", port)) {
                    Ok(_) => {
                        up = true;
                        break;
                    }
                    Err(e) if e.kind() == std::io::ErrorKind::ConnectionRefused => {}
                    Err(e) => panic!("unexpected connect error while probing the RPC port: {e}"),
                }
                std::thread::sleep(std::time::Duration::from_millis(25));
            }
            *refused_in_hook.lock().unwrap_or_else(PoisonError::into_inner) = Some(!up);
        }),
    );

    // the direct call is the only way to have the constructor post the start; tr_sessionInit passes an empty map
    let session = tr_session::new(sandbox.path(), &settings);
    assert!(!session.is_null());

    let held = refused.lock().unwrap_or_else(PoisonError::into_inner).take();
    let held = held.expect("the start hook never ran (the constructor did not post the RPC start)");
    assert!(
        held,
        "the RPC listener was up while the constructor still held the start gate"
    );

    // after the constructor returned the gate is released: the start runs and a session-get succeeds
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
    let r = got.expect("no reply to session-get after the constructor returned");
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
