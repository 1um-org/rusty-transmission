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
    let mut mediator = M;
    let mut web = tr_web::create(&mut mediator);
    let seen: Arc<Mutex<Vec<(i64, bool)>>> = Arc::new(Mutex::new(Vec::new()));
    for url in ["not a url", "", "http://[x"] {
        let seen2 = seen.clone();
        web.as_mut().unwrap().fetch(tr_web__FetchOptions::new(
            url.as_bytes(),
            Box::new(move |r: &tr_web__FetchResponse| {
                seen2.lock().unwrap().push((r.status as i64, r.did_connect))
            }),
            std::ptr::null_mut(),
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
        web.as_ref().unwrap().is_idle(),
        "bad-URL tasks must not stay queued or running"
    );
}
