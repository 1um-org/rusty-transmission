// BUG-54 regression tests (not translated from upstream; no line format, no ledger row): the web shutdown deadline
// releases `tr_web::is_idle` (closeImplPart2 waits on it), also when a tracker accepts the connection and never answers.
use super::test_fixtures::*;
use crate::session::*;
use crate::shim::gtest::*;
use crate::shim::*;
use crate::torrent::*;
use crate::torrent_ctor::*;
use crate::transmission::*;
use crate::web::*;
use crate::*;
use std::time::{Duration, Instant};

struct M;
impl tr_web__Mediator for M {}

// A server that accepts and stays silent: the in-flight task has connected and waits for a reply.
fn silent_server() -> (std::net::TcpListener, u16) {
    let l = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
    let port = l.local_addr().unwrap().port();
    (l, port)
}

#[test]
fn bug54_web_deadline_releases_is_idle_with_a_silent_tracker() {
    let (listener, port) = silent_server();
    let mut mediator = M;
    let mut web = tr_web::create(&mut mediator);
    let url = format!("http://127.0.0.1:{port}/announce");
    let done = std::sync::Arc::new(std::sync::atomic::AtomicBool::new(false));
    let done2 = done.clone();
    web.as_mut().unwrap().fetch(tr_web__FetchOptions::new(
        url.as_bytes(),
        Box::new(move |_: &tr_web__FetchResponse| {
            done2.store(true, std::sync::atomic::Ordering::SeqCst)
        }),
        std::ptr::null_mut(),
        seconds(60),
    ));
    // wait until the request is really in flight (connected)
    let (_conn, _) = listener.accept().unwrap();
    assert!(!web.as_ref().unwrap().is_idle());

    let t0 = Instant::now();
    web.as_mut().unwrap().startShutdown(milliseconds(2000));
    let mut idle_after = None;
    while t0.elapsed() < Duration::from_secs(20) {
        if web.as_ref().unwrap().is_idle() {
            idle_after = Some(t0.elapsed());
            break;
        }
        std::thread::sleep(Duration::from_millis(50));
    }
    eprintln!(
        "is_idle after {idle_after:?}, done callback called: {}",
        done.load(std::sync::atomic::Ordering::SeqCst)
    );
    let idle_after = idle_after.expect("tr_web never became idle after its shutdown deadline");
    // deadline 2 s, plus the curl thread's 1 s wait granularity
    assert!(
        idle_after < Duration::from_secs(5),
        "idle only after {idle_after:?}"
    );
    assert!(
        done.load(std::sync::atomic::Ordering::SeqCst),
        "the killed task's done function was not called"
    );
}

// Case (d) of docs/phase6/shutdown-timing.md in one process: a torrent whose tracker accepts the connection and never answers.
// The web deadline (10 s from closeImplPart1) must release closeImplPart2, so tr_sessionClose returns near 10 s, not at its 15 s limit.
TEST_F!(
    SessionTest,
    bug54SessionCloseReturnsAtWebDeadlineWithSilentTracker,
    |this| {
        let (listener, port) = silent_server();
        let magnet = format!(
        "magnet:?xt=urn:btih:fa5794674a18241bec985ddc3390e3cb171345e4&tr=http://127.0.0.1:{port}/announce"
    );
        let mut ctor = tr_ctorNew(this.session());
        // SAFETY: ctor was just returned by tr_ctorNew() and is freed below.
        unsafe { (*ctor).set_metainfo_from_magnet_link(magnet.as_bytes(), None) };
        // SAFETY: as above.
        tr_ctorSetPaused(&mut ctor, TR_FORCE, false);
        // SAFETY: as above.
        let tor = tr_torrentNew(Some(&mut ctor), None);
        tr_ctorFree(ctor);
        EXPECT_NE!(std::ptr::null_mut::<tr_torrent>(), tor);
        // the "started" announce is now in flight on the silent tracker
        let (_conn, _) = listener.accept().unwrap();

        let session = this.session_;
        this.session_ = std::ptr::null_mut();
        let t0 = std::time::Instant::now();
        // SAFETY: the session and other pointer arguments are live for the call (BUG-55a, SESSION-B2)
        unsafe { tr_sessionClose(session, 15) };
        let took = t0.elapsed();
        eprintln!("tr_sessionClose took {took:?}");
        EXPECT_TRUE!(took < std::time::Duration::from_secs(12));
    }
);
