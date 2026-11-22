// BUG-99 regression test (not translated from upstream; no line format, no ledger row): upstream's `tr_web::Impl::fetch`
// returns at `deadline_exists()` (web.cc:250-253) before any mediator value is read. A fetch that reaches the web after
// shutdown began (an API call racing tr_sessionClose, after the session dropped its ip cache) must therefore not read
// the mediator (the session's mediator would reach `ip_cache_`, which is gone) and must not panic.
use crate::shim::*;
use crate::web::*;
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
use std::sync::Arc;

struct M {
    armed: Arc<AtomicBool>,
    reads: Arc<AtomicUsize>,
}
impl M {
    fn read(&self) {
        if self.armed.load(Ordering::SeqCst) {
            self.reads.fetch_add(1, Ordering::SeqCst);
            panic!("mediator read after the web deadline");
        }
    }
}
impl tr_web__Mediator for M {
    fn bind_address_V4(&self) -> Option<Vec<u8>> {
        self.read();
        None
    }
    fn bind_address_V6(&self) -> Option<Vec<u8>> {
        self.read();
        None
    }
    fn proxyUrl(&self) -> Option<Vec<u8>> {
        self.read();
        None
    }
}

#[test]
fn bug99_fetch_after_deadline_reads_no_mediator_value() {
    let armed = Arc::new(AtomicBool::new(false));
    let reads = Arc::new(AtomicUsize::new(0));
    let mediator = M {
        armed: armed.clone(),
        reads: reads.clone(),
    };
    let mut web = tr_web::create(Box::new(mediator));
    web.startShutdown(milliseconds(10000));
    armed.store(true, Ordering::SeqCst);
    let done = Arc::new(AtomicBool::new(false));
    let d2 = done.clone();
    web.fetch(tr_web__FetchOptions::with_closure(
        b"http://127.0.0.1:9/",
        move |_r: &tr_web__FetchResponse| d2.store(true, Ordering::SeqCst),
        seconds(60),
    ));
    assert_eq!(reads.load(Ordering::SeqCst), 0);
    assert!(
        !done.load(Ordering::SeqCst),
        "a rejected fetch must not run its done function"
    );
    armed.store(false, Ordering::SeqCst);
    drop(web);
}
