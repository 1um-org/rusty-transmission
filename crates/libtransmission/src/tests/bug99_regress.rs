// BUG-99 regression test (not translated from upstream; no line format, no ledger row): on the close deadline exit
// the ip cache (an `Rc`, non-atomic counts) must be dropped on the session thread, not on the `tr_sessionClose` caller
// thread while the session thread can still run the in-flight query's done closure (`Weak::upgrade`).
use super::test_fixtures::*;
use crate::ip_cache::*;
use crate::net::*;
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

// OPEN-1 (docs/audit/batches/A106/BUG-99-ip-cache-readers.md): the getters a late setSettings reaches after closeImplPart2 took
// `ip_cache_` must return the no-data value (no panic). The take is done here on the session thread; the cache is put back before
// the fixture's own close (closeImplPart1/2 `expect` it, being before the real take).
fn with_cache_taken<R: Send + 'static>(
    this: &mut SessionTest,
    f: impl FnOnce(*mut tr_session) -> R + Send + 'static,
) -> std::thread::Result<R> {
    let sp = SessionPtr::new(this.session_);
    let (tx, rx) = std::sync::mpsc::channel::<std::thread::Result<R>>();
    // SAFETY: session is the live session of the fixture; the closure runs on the session thread and the call waits on rx below.
    unsafe {
        tr_session::run_in_session_thread(
            this.session_,
            move || {
                let s = sp.get();
                // SAFETY: on the session thread, the only thread that touches ip_cache_ while the session is open; s is live
                let taken = unsafe { (*s).ip_cache_.take() };
                let r = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| f(s)));
                // SAFETY: as above
                unsafe { (*s).ip_cache_ = taken };
                let _ = tx.send(r);
            },
            (),
        )
    };
    rx.recv_timeout(Duration::from_secs(20))
        .expect("session thread did not run the closure")
}

// ip-cache.h:142 `has_ip_protocol_ = { true, true }`
TEST_F!(
    SessionTest,
    bug99_has_ip_protocol_after_take_is_true,
    |this| {
        let r = with_cache_taken(this, |s| {
            // SAFETY: s is the live session, on its thread
            let s = unsafe { &*s };
            (
                s.has_ip_protocol(TR_AF_INET),
                s.has_ip_protocol(TR_AF_INET6),
            )
        });
        assert_eq!(r.expect("has_ip_protocol panicked"), (true, true));
    }
);

// ip-cache.h:133 `source_addr_` is an empty optional
TEST_F!(
    SessionTest,
    bug99_source_address_after_take_is_none,
    |this| {
        let r = with_cache_taken(this, |s| {
            // SAFETY: s is the live session, on its thread
            let s = unsafe { &*s };
            (s.source_address(TR_AF_INET), s.source_address(TR_AF_INET6))
        });
        let (a4, a6) = r.expect("source_address panicked");
        assert!(a4.is_none() && a6.is_none());
    }
);

// ip-cache.cc:201-205: a valid configured address of the right family, else any(type)
TEST_F!(
    SessionTest,
    bug99_bind_address_after_take_follows_settings,
    |this| {
        let r = with_cache_taken(this, |s| {
            // SAFETY: s is the live session, on its thread
            let s = unsafe { &mut *s };
            let saved = std::mem::take(&mut s.settings_.bind_address_ipv4);
            // the setting is restored on every exit, including a panic in bind_address (re-raised after the restore)
            let r = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
                let any4 = s.bind_address(TR_AF_INET);
                s.settings_.bind_address_ipv4 = b"127.0.0.1".to_vec();
                let set4 = s.bind_address(TR_AF_INET);
                s.settings_.bind_address_ipv4 = b"::1".to_vec(); // wrong family: any
                let wrong4 = s.bind_address(TR_AF_INET);
                s.settings_.bind_address_ipv4 = Vec::new();
                let v6 = s.bind_address(TR_AF_INET6); // reaches source_address (None) too
                (any4, set4, wrong4, v6)
            }));
            s.settings_.bind_address_ipv4 = saved;
            r.unwrap_or_else(|e| std::panic::resume_unwind(e))
        });
        let (any4, set4, wrong4, v6) = r.expect("bind_address panicked");
        assert!(any4 == tr_address::any(TR_AF_INET));
        assert!(set4 == tr_address::from_string(b"127.0.0.1").unwrap());
        assert!(wrong4 == tr_address::any(TR_AF_INET));
        assert_eq!(v6.r#type, TR_AF_INET6);
    }
);
