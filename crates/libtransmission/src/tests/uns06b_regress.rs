// UNS-06b regression tests (not translated from upstream; no line format, no ledger row): the response phrase of
// `tr_webGetResponseStr` is a safe static C string with the old text for every code, `tr_web__FetchResponse` has the
// four fields of the done-callback contract, and a web object's pending done function is dropped exactly once.
use crate::web::*;
use crate::web_utils::tr_webGetResponseStr;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::Arc;

// The table of upstream web-utils.cc, as it was before UNS-06b (code, text).
const PHRASES: &[(i64, &str)] = &[
    (0, "No Response"),
    (101, "Switching Protocols"),
    (200, "OK"),
    (201, "Created"),
    (202, "Accepted"),
    (203, "Non-Authoritative Information"),
    (204, "No Content"),
    (205, "Reset Content"),
    (206, "Partial Content"),
    (300, "Multiple Choices"),
    (301, "Moved Permanently"),
    (302, "Found"),
    (303, "See Other"),
    (304, "Not Modified"),
    (305, "Use Proxy"),
    (306, " (Unused)"),
    (307, "Temporary Redirect"),
    (400, "Bad Request"),
    (401, "Unauthorized"),
    (402, "Payment Required"),
    (403, "Forbidden"),
    (404, "Not Found"),
    (405, "Method Not Allowed"),
    (406, "Not Acceptable"),
    (407, "Proxy Authentication Required"),
    (408, "Request Timeout"),
    (409, "Conflict"),
    (410, "Gone"),
    (411, "Length Required"),
    (412, "Precondition Failed"),
    (413, "Request Entity Too Large"),
    (414, "Request-URI Too Long"),
    (415, "Unsupported Media Type"),
    (416, "Requested Range Not Satisfiable"),
    (417, "Expectation Failed"),
    (421, "Misdirected Request"),
    (500, "Internal Server Error"),
    (501, "Not Implemented"),
    (502, "Bad Gateway"),
    (503, "Service Unavailable"),
    (504, "Gateway Timeout"),
    (505, "HTTP Version Not Supported"),
];

#[test]
fn uns06b_response_phrases_equal_the_old_c_string_text() {
    for &(code, text) in PHRASES {
        assert_eq!(
            tr_webGetResponseStr(code).to_bytes(),
            text.as_bytes(),
            "code {code}"
        );
    }
}

#[test]
fn uns06b_unknown_codes_are_unknown_error_and_every_phrase_is_static_and_nul_free() {
    for code in [
        -1,
        1,
        99,
        299,
        418,
        422,
        599,
        600,
        1_000_000,
        i64::MIN,
        i64::MAX,
    ] {
        assert_eq!(
            tr_webGetResponseStr(code).to_bytes(),
            b"Unknown Error",
            "code {code}"
        );
    }
    for code in -5..700 {
        let s: &'static std::ffi::CStr = tr_webGetResponseStr(code);
        assert!(!s.to_bytes().is_empty() && !s.to_bytes().contains(&0));
    }
}

#[test]
fn uns06b_fetch_response_is_four_fields_and_new_is_default() {
    let r = tr_web__FetchResponse {
        status: 206,
        body: b"x".to_vec(),
        primary_ip: b"1.2.3.4".to_vec(),
        did_connect: true,
        did_timeout: false,
    };
    let c = r.clone();
    assert_eq!(
        (
            c.status,
            c.body.as_slice(),
            c.primary_ip.as_slice(),
            c.did_connect,
            c.did_timeout
        ),
        (206, &b"x"[..], &b"1.2.3.4"[..], true, false)
    );
    let n = tr_web__FetchResponse::new();
    assert_eq!(
        (
            n.status,
            n.body.len(),
            n.primary_ip.len(),
            n.did_connect,
            n.did_timeout
        ),
        (0, 0, 0, false, false)
    );
}

struct DropCount(Arc<AtomicUsize>);
impl Drop for DropCount {
    fn drop(&mut self) {
        self.0.fetch_add(1, Ordering::SeqCst);
    }
}

struct M;
impl tr_web__Mediator for M {}

#[test]
fn uns06b_web_create_is_a_box_and_a_done_function_state_is_dropped_once() {
    let drops = Arc::new(AtomicUsize::new(0));
    let ran = Arc::new(AtomicUsize::new(0));
    let mediator = M;
    let mut web: Box<tr_web> = tr_web::create(Box::new(mediator));
    let (guard, ran2) = (DropCount(drops.clone()), ran.clone());
    // an unparsable URL completes inline with a failed response; the closure (and its captured state) is consumed
    let options = tr_web__FetchOptions::with_closure(
        b"",
        move |r: &tr_web__FetchResponse| {
            let _keep = &guard;
            assert_ne!(r.status, 200);
            ran2.fetch_add(1, Ordering::SeqCst);
        },
        tr_web__FetchOptions::DefaultTimeoutSecs,
    );
    web.fetch(options);
    drop(web);
    assert_eq!(ran.load(Ordering::SeqCst), 1, "the done function ran once");
    assert_eq!(
        drops.load(Ordering::SeqCst),
        1,
        "its state was dropped once"
    );
}
