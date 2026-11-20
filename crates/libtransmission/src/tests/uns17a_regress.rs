// UNS-17a regression tests (B79; not translated from upstream, no line format, no ledger row): the UDP announcer owns its mediator.
// - creation takes the mediator by value and asks it for its resolver;
// - an announce reaches the mediator (`announce_ip` at announce, then the connect request through `sendto` on upkeep);
// - dropping the announcer with a request still pending drops the request first and the mediator last, once, and every send
//   happened before the mediator dropped (upstream destroys announcer_udp_ before the session's mediator, session.h field order).
use crate::announcer::*;
use crate::announcer_common::*;
use crate::interned_string::tr_interned_string;
use crate::net::*;
use crate::shim::gtest::*;
use crate::*;
use std::cell::{Cell, RefCell};
use std::rc::Rc;

type Log = Rc<RefCell<Vec<&'static str>>>;

struct LogMediator {
    log_: Log,
    announce_ip_calls_: Rc<Cell<usize>>,
    sent_: Rc<RefCell<Vec<Vec<u8>>>>,
}
impl tr_announcer_udp__Mediator for LogMediator {
    fn sendto(&mut self, buf: &[u8], _addr: &libc::sockaddr_storage) {
        self.log_.borrow_mut().push("send");
        self.sent_.borrow_mut().push(buf.to_vec());
    }
    fn announce_ip(&self) -> Option<tr_address> {
        self.announce_ip_calls_
            .set(self.announce_ip_calls_.get() + 1);
        None
    }
    fn dns_resolver(&self) -> Option<tr_announcer_udp__Resolver> {
        Some(std::sync::Arc::new(
            |ip_protocol: tr_address_type, _name: &[u8], service: u16, _log_name: &[u8]| {
                if ip_protocol == TR_AF_INET {
                    Some(tr_socket_address::new__2(
                        &tr_address::from_string(b"127.0.0.1").unwrap(),
                        tr_port::from_host(service),
                    ))
                } else {
                    None
                }
            },
        ))
    }
}
impl Drop for LogMediator {
    fn drop(&mut self) {
        self.log_.borrow_mut().push("mediator_dropped");
    }
}

/// Dropped with the pending request that captured it.
struct RequestMark(Log);
impl Drop for RequestMark {
    fn drop(&mut self) {
        self.0.borrow_mut().push("request_dropped");
    }
}

struct Fixture {
    log: Log,
    announce_ip_calls: Rc<Cell<usize>>,
    sent: Rc<RefCell<Vec<Vec<u8>>>>,
}
fn fixture() -> (Fixture, Box<dyn tr_announcer_udp__Mediator>) {
    let log: Log = Rc::new(RefCell::new(Vec::new()));
    let announce_ip_calls = Rc::new(Cell::new(0));
    let sent = Rc::new(RefCell::new(Vec::new()));
    let mediator = LogMediator {
        log_: log.clone(),
        announce_ip_calls_: announce_ip_calls.clone(),
        sent_: sent.clone(),
    };
    (
        Fixture {
            log,
            announce_ip_calls,
            sent,
        },
        Box::new(mediator),
    )
}

fn announce_pending(announcer: &mut Box<dyn tr_announcer_udp>, log: &Log) {
    let mut request = tr_announce_request::new();
    request.announce_url = tr_interned_string::new__3(b"udp://127.0.0.1:6969/announce");
    let mark = RequestMark(log.clone());
    announcer.announce(
        &request,
        Some(Box::new(move |_response: &tr_announce_response| {
            let _ = &mark;
        })),
    );
}

/// Upkeep until the connect request has been sent through the mediator (the lookup runs on a thread).
fn upkeep_until_sent(announcer: &mut Box<dyn tr_announcer_udp>, sent: &Rc<RefCell<Vec<Vec<u8>>>>) {
    let deadline = std::time::Instant::now() + std::time::Duration::from_secs(10);
    while sent.borrow().is_empty() {
        assert!(
            std::time::Instant::now() < deadline,
            "no connect request reached the mediator"
        );
        announcer.upkeep();
        std::thread::sleep(std::time::Duration::from_millis(5));
    }
}

#[test]
fn uns17a_create_announce_and_drop_with_a_request_pending() {
    let _lock = global_state_lock();
    crate::utils::tr_timeUpdate(crate::shim::time_now());
    let (fx, mediator) = fixture();
    // creation: by value; nothing sent, nothing dropped yet
    let mut announcer = <dyn tr_announcer_udp>::create(mediator).unwrap();
    assert!(fx.log.borrow().is_empty());
    // an announce goes through the mediator: announce_ip at announce, the connect request on upkeep
    announce_pending(&mut announcer, &fx.log);
    assert_eq!(
        2,
        fx.announce_ip_calls.get(),
        "announce_ip once per address family (the request is queued for IPv4 and IPv6)"
    );
    upkeep_until_sent(&mut announcer, &fx.sent);
    {
        let sent = fx.sent.borrow();
        assert_eq!(
            16,
            sent[0].len(),
            "the connect request (protocol id, action, transaction id)"
        );
        assert_eq!(
            &[0x00, 0x00, 0x04, 0x17, 0x27, 0x10, 0x19, 0x80],
            &sent[0][..8]
        );
    }
    assert!(!announcer.is_idle(), "the request is still pending");
    let n_sends = fx.sent.borrow().len();
    assert!(fx.log.borrow().iter().all(|e| *e == "send"));
    // drop with the request pending: the request goes first, the mediator last and once; no send after the drop starts
    drop(announcer);
    let log = fx.log.borrow();
    let mut expected = vec!["send"; n_sends];
    expected.push("request_dropped");
    expected.push("mediator_dropped");
    assert_eq!(
        expected, *log,
        "sends, then the pending request, then the mediator"
    );
    assert_eq!(
        n_sends,
        fx.sent.borrow().len(),
        "no send after the announcer started to drop"
    );
}
