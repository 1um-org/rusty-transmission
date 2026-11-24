// BUG-111 (cell C115; not translated from upstream; no line format, no ledger row). Design: docs/audit/batches/C115/
// BUG-111-design.md (review 115-R3b applied).
// tr_session::new_with_rpc_func spawns the session thread S and then keeps storing fields (announcer_, peer_mgr_, the three
// timers ...) on the constructing thread D; S could run closures (timers, posts, sockets) meanwhile. The fix holds S behind
// a start gate (a posted closure that blocks on a channel) until the constructor's last statement.
// The hook (session::ctor_hooks, test builds only) runs on D right after the session loop is registered (on the fixed code:
// after the gate post) and before the stores. It posts a probe to S that reads three fields by place and sends the triple,
// then waits 500 ms for it. Base: S is ungated, the probe runs at once and reports "all unset" in time: the test fails by an
// assertion on the test thread (no panic on S, no crash signal). Head: the probe sits behind the gate, the wait times out,
// and the probe runs after the constructor ended and sees the three fields set.
// The probe's Receiver lives in the test (shared with the hook), so a late `send` cannot fail on either commit.
use super::test_fixtures::Sandbox;
use crate::log::*;
use crate::quark::*;
use crate::session::*;
use crate::session_thread::SessionLoops;
use crate::transmission::*;
use crate::variant::*;
use crate::*;
use std::sync::mpsc::{channel, Receiver};
use std::sync::{Arc, Mutex, PoisonError};
use std::time::Duration;

type Triple = (bool, bool, bool);

#[test]
fn bug111_session_thread_runs_nothing_while_the_constructor_writes() {
    crate::utils::tr_lib_init();
    let sandbox = Sandbox::new();
    let port = std::net::TcpListener::bind("127.0.0.1:0").unwrap().local_addr().unwrap().port();
    let mut settings = tr_sessionGetDefaultSettings();
    {
        let m = settings.get_if::<tr_variant__Map>().unwrap();
        m.insert_or_assign(TR_KEY_rpc_enabled, false);
        m.insert_or_assign(TR_KEY_peer_port_random_on_start, false);
        m.insert_or_assign(TR_KEY_peer_port, port as i64);
        m.insert_or_assign(TR_KEY_port_forwarding_enabled, false);
        m.insert_or_assign(TR_KEY_dht_enabled, false);
        m.insert_or_assign(TR_KEY_lpd_enabled, false);
        m.insert_or_assign(TR_KEY_message_level, TR_LOG_ERROR.0 as i64);
    }

    let (tx, rx) = channel::<Triple>();
    // the Receiver stays alive for the whole test: the probe's send cannot fail, early or late
    let rx: Arc<Mutex<Receiver<Triple>>> = Arc::new(Mutex::new(rx));
    // None = hook has not run; Some(None) = no probe report within the wait; Some(Some(t)) = reported in time
    let early: Arc<Mutex<Option<Option<Triple>>>> = Arc::new(Mutex::new(None));
    let (rx_h, early_h) = (Arc::clone(&rx), Arc::clone(&early));
    ctor_hooks::set(
        sandbox.path(),
        move |addr| {
            let posted = SessionLoops::post(
                addr,
                Box::new(move || {
                    let s = addr as *const tr_session;
                    // SAFETY: the session is a live Box for the whole test. Field reads by place; on the fixed code they run after
                    // the constructor returned, on the base they run while the constructing thread is parked in this hook (it
                    // waits on this send below), so no write overlaps them.
                    let t = unsafe { ((*s).announcer_.is_some(), !(*s).peer_mgr_.ptr_.is_null(), (*s).now_timer_.is_some()) };
                    let _ = tx.send(t);
                }),
            );
            assert!(posted, "the probe post was refused");
            let got = rx_h.lock().unwrap_or_else(PoisonError::into_inner).recv_timeout(Duration::from_millis(500)).ok();
            *early_h.lock().unwrap_or_else(PoisonError::into_inner) = Some(got);
        },
    );

    let session = tr_sessionInit(sandbox.path(),false, &settings);
    assert!(!session.is_null());

    let early = early.lock().unwrap_or_else(PoisonError::into_inner).take();
    let early = early.expect("the constructor hook never ran");
    // the probe runs after the constructor ended: it sees the fields set
    let late = rx.lock().unwrap_or_else(PoisonError::into_inner).recv_timeout(Duration::from_secs(10));

    // the session is closed before any assert fires: both commits have a live session thread here
    // SAFETY: the session was returned by tr_sessionInit above and is closed exactly once, here
    unsafe { tr_sessionClose(session, 15) };

    assert!(early.is_none(), "S ran a closure while the constructor was still writing (BUG-111): probe saw {early:?}");
    assert_eq!(late, Ok((true, true, true)), "the queued probe must run after the constructor ended and see the fields set");
}
