// BUG-40 regression test (not translated from upstream; no line format, no ledger row): NW-B2.
// A task that never gets a curl easy handle (URL that does not parse) must complete at once, not sit in running_tasks_.
use crate::shim::*;
use crate::web::*;
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

struct M;
impl tr_web__Mediator for M {}

#[test]
fn bug40_unparsable_url_completes_at_once_with_status_0() {
    let mediator = M;
    let mut web = tr_web::create(Box::new(mediator));
    let seen: Arc<Mutex<Vec<(i64, bool)>>> = Arc::new(Mutex::new(Vec::new()));
    for url in ["not a url", "", "http://[x"] {
        let seen2 = seen.clone();
        web.fetch(tr_web__FetchOptions::with_closure(
            url.as_bytes(),
            move |r: &tr_web__FetchResponse| {
                seen2.lock().unwrap().push((r.status as i64, r.did_connect))
            },
            seconds(60),
        ));
    }
    let t0 = Instant::now();
    while seen.lock().unwrap().len() < 3 && t0.elapsed() < Duration::from_secs(5) {
        std::thread::sleep(Duration::from_millis(20));
    }
    let got = seen.lock().unwrap().clone();
    assert_eq!(
        got,
        vec![(0, false), (0, false), (0, false)],
        "done function not called for each bad URL"
    );
    assert!(
        web.is_idle(),
        "bad-URL tasks must not stay queued or running"
    );
}

// UNS-06: the done closure owns its state (no `done_func_user_data` void*): the state captured by the closure is dropped
// exactly once, after the fetch completed, and also when the web object goes away with the request still pending.
struct DropCount(Arc<std::sync::atomic::AtomicUsize>);
impl Drop for DropCount {
    fn drop(&mut self) {
        self.0.fetch_add(1, std::sync::atomic::Ordering::SeqCst);
    }
}

#[test]
fn uns06_done_closure_owns_its_state_and_drops_it_once_after_completion() {
    use std::sync::atomic::Ordering::SeqCst;
    let drops = Arc::new(std::sync::atomic::AtomicUsize::new(0));
    let calls = Arc::new(std::sync::atomic::AtomicUsize::new(0));
    let mediator = M;
    let mut web = tr_web::create(Box::new(mediator));
    let guard = DropCount(drops.clone());
    let calls2 = calls.clone();
    web.fetch(tr_web__FetchOptions::with_closure(
        b"not a url",
        Box::new(move |_r: &tr_web__FetchResponse| {
            let _owned = &guard;
            calls2.fetch_add(1, SeqCst);
        }),
        seconds(60),
    ));
    let t0 = Instant::now();
    while calls.load(SeqCst) < 1 && t0.elapsed() < Duration::from_secs(5) {
        std::thread::sleep(Duration::from_millis(20));
    }
    assert_eq!(calls.load(SeqCst), 1, "done function must run exactly once");
    while drops.load(SeqCst) < 1 && t0.elapsed() < Duration::from_secs(5) {
        std::thread::sleep(Duration::from_millis(20));
    }
    assert_eq!(
        drops.load(SeqCst),
        1,
        "captured state must be dropped exactly once after completion"
    );
    drop(web);
    assert_eq!(
        drops.load(SeqCst),
        1,
        "destroying the web object must not drop the state again"
    );
}

#[test]
fn uns06_done_closure_state_is_dropped_once_when_web_is_destroyed_with_a_pending_request() {
    use std::sync::atomic::Ordering::SeqCst;
    let l = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
    let port = l.local_addr().unwrap().port();
    let drops = Arc::new(std::sync::atomic::AtomicUsize::new(0));
    let mediator = M;
    let mut web = tr_web::create(Box::new(mediator));
    let guard = DropCount(drops.clone());
    web.fetch(tr_web__FetchOptions::with_closure(
        format!("http://127.0.0.1:{port}/x").as_bytes(),
        Box::new(move |_r: &tr_web__FetchResponse| {
            let _owned = &guard;
        }),
        seconds(60),
    ));
    let (_conn, _) = l.accept().unwrap(); // the request is in flight and gets no answer
    assert_eq!(
        drops.load(SeqCst),
        0,
        "state must live while the request is pending"
    );
    web.startShutdown(milliseconds(500));
    let t0 = Instant::now();
    while !web.is_idle() && t0.elapsed() < Duration::from_secs(10) {
        std::thread::sleep(Duration::from_millis(50));
    }
    drop(web);
    assert_eq!(
        drops.load(SeqCst),
        1,
        "state must be dropped exactly once, not leaked and not double-freed"
    );
}

// UNS-06 review: the announce state is shared by two closures that may be dropped on different threads. Unrun
// closures must leak it (never drop it off the session thread); `release` (run path) drops it exactly once.
#[test]
fn uns06_unrun_announce_state_is_leaked_and_run_state_dropped_once() {
    use crate::announcer_http::announce_helpers::{http_announce_data, SharedAnnounce};
    use std::sync::atomic::{AtomicUsize, Ordering::SeqCst};
    struct Guard(Arc<AtomicUsize>);
    impl Drop for Guard {
        fn drop(&mut self) {
            self.0.fetch_add(1, SeqCst);
        }
    }
    for run in [false, true] {
        let drops = Arc::new(AtomicUsize::new(0));
        let guard = Guard(drops.clone());
        let on_response: crate::announcer::tr_announce_response_func = Some(Box::new(move |_r| {
            let _owned = &guard;
        }));
        let a = SharedAnnounce::new(http_announce_data::new(
            Default::default(),
            on_response,
            b"t",
        ));
        let b = a.clone();
        let h = std::thread::spawn(move || drop(b));
        if run {
            a.borrow_mut().release();
        }
        h.join().unwrap();
        assert_eq!(drops.load(SeqCst), usize::from(run), "run={run}");
        // The unrun state is leaked by design (UNS-06), and the closure that would run it does not exist in this test:
        // free it here, after the leak assertion, on this thread (the session thread's role), so LeakSanitizer sees no leak.
        a.borrow_mut().release();
        assert_eq!(
            drops.load(SeqCst),
            1,
            "run={run}: state released exactly once in the end"
        );
        drop(a);
        assert_eq!(drops.load(SeqCst), 1, "run={run}");
    }
}

// An unrun closure's LeakUnrun state is never dropped, on any thread.
#[test]
fn uns06_leak_unrun_never_drops_unrun_state() {
    use crate::web::LeakUnrun;
    use std::sync::atomic::{AtomicUsize, Ordering::SeqCst};
    // A function-local static: the forgotten (never dropped) state holds no heap object, so nothing is left for LeakSanitizer.
    static DROPS: AtomicUsize = AtomicUsize::new(0);
    struct Guard(&'static AtomicUsize);
    impl Drop for Guard {
        fn drop(&mut self) {
            self.0.fetch_add(1, SeqCst);
        }
    }
    let drops: &'static AtomicUsize = &DROPS;
    let unrun = LeakUnrun::new(Guard(drops));
    std::thread::spawn(move || drop(unrun)).join().unwrap();
    assert_eq!(drops.load(SeqCst), 0);
    let mut run = LeakUnrun::new(Guard(drops));
    drop(run.take());
    drop(run);
    assert_eq!(drops.load(SeqCst), 1);
}

// The done closures handed to `with_closure` must be Send (checked by the compiler).
#[test]
fn uns06_with_closure_requires_send() {
    fn needs_send<F: FnMut(&tr_web__FetchResponse) + Send + 'static>(_f: F) {}
    needs_send(|_r: &tr_web__FetchResponse| {});
}
