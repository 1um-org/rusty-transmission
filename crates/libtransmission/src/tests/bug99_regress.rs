// BUG-99 regression test (not translated from upstream; no line format, no ledger row): on the close deadline exit
// the ip cache (an `Rc`, non-atomic counts) must be dropped on the session thread, not on the `tr_sessionClose` caller
// thread while the session thread can still run the in-flight query's done closure (`Weak::upgrade`).
use super::test_fixtures::*;
use crate::ip_cache::*;
use crate::session::*;
use crate::shim::gtest::*;
use crate::timer::*;
use crate::transmission::*;
use crate::web::*;
use crate::*;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
use std::thread::ThreadId;
use std::time::{Duration, Instant};

#[derive(Default)]
struct Probe {
    drop_thread: Mutex<Option<ThreadId>>,
    done_thread: Mutex<Option<ThreadId>>,
    cache_gone_at_done: AtomicBool,
    dropped: AtomicBool,
}

// The cache's mediator: redirects the IP query to a local silent server and records the threads.
struct Redirect {
    inner: tr_session__IPCacheMediator,
    url: Vec<u8>,
    probe: Arc<Probe>,
}
impl tr_ip_cache__Mediator for Redirect {
    fn fetch(&self, mut o: tr_web__FetchOptions) {
        o.url = self.url.clone();
        let mut orig = o.done_func.take().expect("done_func");
        let probe = self.probe.clone();
        o.done_func = Some(tr_web__FetchOptions::send_done(
            move |r: &tr_web__FetchResponse| {
                *probe.done_thread.lock().unwrap() = Some(std::thread::current().id());
                // wait (bounded) until the cache is dropped, then a short grace so the closer finishes its implicit weak
                // release: on the base the closer thread then always drops its Rc first, so the failure is deterministic
                let t0 = Instant::now();
                while !probe.dropped.load(Ordering::SeqCst) && t0.elapsed() < Duration::from_secs(5)
                {
                    std::thread::sleep(Duration::from_millis(5));
                }
                std::thread::sleep(Duration::from_millis(50));
                probe
                    .cache_gone_at_done
                    .store(probe.dropped.load(Ordering::SeqCst), Ordering::SeqCst);
                orig(r)
            },
        ));
        self.inner.fetch(o)
    }
    fn settings_bind_addr(&self, t: tr_address_type) -> &[u8] {
        self.inner.settings_bind_addr(t)
    }
    fn timer_maker(&self) -> &dyn TimerMaker {
        self.inner.timer_maker()
    }
}
// runs inside tr_ip_cache's drop, on the thread that drops the cache
impl Drop for Redirect {
    fn drop(&mut self) {
        *self.probe.drop_thread.lock().unwrap() = Some(std::thread::current().id());
        self.probe.dropped.store(true, Ordering::SeqCst);
    }
}

TEST_F!(
    SessionTest,
    bug99_deadline_close_drops_ip_cache_on_session_thread,
    |this| {
        // a server that accepts and never answers: the IP query stays in flight. The fixture's SessionTest init may also
        // fetch the real IP services when the container has a route; that is the fixture's, not this test's, concern
        // (the init cache is replaced below and its in-flight query is harmless: its Weak is dead).
        let listener = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
        listener.set_nonblocking(true).unwrap();
        let port = listener.local_addr().unwrap().port();
        let probe = Arc::new(Probe::default());

        let session = this.session_;
        this.session_ = std::ptr::null_mut();
        let sp = SessionPtr::new(session);
        let (tx, rx) = std::sync::mpsc::channel::<ThreadId>();
        let p2 = probe.clone();
        let url = format!("http://127.0.0.1:{port}/").into_bytes();
        // SAFETY: session is the live session of the fixture; the closure runs on the session thread, and the test waits on rx below before closing
        unsafe {
            tr_session::run_in_session_thread(
                session,
                move || {
                    let sid = std::thread::current().id();
                    let s = sp.get();
                    let new = tr_ip_cache::create(Box::new(Redirect {
                        inner: tr_session__IPCacheMediator::new(s),
                        url,
                        probe: p2,
                    }));
                    // SAFETY: on the session thread, which is the only thread that touches ip_cache_ while the session is open; s is the live session
                    drop(unsafe { (*s).ip_cache_.replace(new.clone()) });
                    new.update_global_addr(TR_AF_INET);
                    drop(new);
                    let _ = tx.send(sid);
                },
                (),
            )
        };
        let sid = rx
            .recv_timeout(Duration::from_secs(10))
            .expect("session thread did not run the closure");
        // the query is in flight once the silent server has accepted it
        let t0 = Instant::now();
        // the accepted stream is kept open until after the close, so the exit is the deadline exit (no EOF for curl)
        let _conn = loop {
            match listener.accept() {
                Ok(c) => break c,
                Err(_) => {
                    assert!(
                        t0.elapsed() < Duration::from_secs(10),
                        "the IP query never connected"
                    );
                    std::thread::sleep(Duration::from_millis(20));
                }
            }
        };

        let t0 = Instant::now();
        // SAFETY: the session and other pointer arguments are live for the call (BUG-55a, SESSION-B2)
        unsafe { tr_sessionClose(session, 1) };
        let took = t0.elapsed();
        eprintln!("tr_sessionClose took {took:?}");
        // the deadline exit was taken (the web deadline is 10 s)
        assert!(took >= Duration::from_millis(900), "closed early: {took:?}");
        // PRIMARY: the cache is dropped on the session thread
        assert_eq!(
            *probe.drop_thread.lock().unwrap(),
            Some(sid),
            "ip cache dropped off the session thread"
        );
        // the late done closure ran, on the session thread, after the cache was gone
        assert_eq!(
            *probe.done_thread.lock().unwrap(),
            Some(sid),
            "done closure did not run on the session thread"
        );
        assert!(
            probe.cache_gone_at_done.load(Ordering::SeqCst),
            "done closure ran before the cache was dropped"
        );
    }
);
