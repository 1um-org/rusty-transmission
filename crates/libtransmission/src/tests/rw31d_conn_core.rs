// RW-31d phase 2 stage S2: unit tests of the connection core (crates/libtransmission/src/rpc_conn.rs), driven on a
// real session's event base and bridge (session thread, the session's libevent loop), with a test handler instead of
// the RPC server (the core is not wired into rpc_server.rs before S3). New code only; not translated from upstream; no
// line format, no ledger row. Each test names the rows of design 7.1 (B01-B21) and 7.2 (DV-*) it pins
// (docs/audit/batches/C97/RW-31d-design.md r4).
use super::rw31d_common::{parse_response, parse_responses, Response, RpcSession};
use crate::ev_loop::evcompat::event_base;
use crate::quark::*;
use crate::rpc_conn::*;
use crate::rpc_http::*;
use crate::session::tr_session;
use crate::variant::*;
use std::cell::RefCell;
use std::collections::HashMap;
use std::io::{ErrorKind, Read, Write};
use std::net::{Shutdown, TcpStream};
use std::rc::Rc;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{mpsc, Arc};
use std::time::{Duration, Instant};

const WAIT: Duration = Duration::from_secs(10);

type Handler = Box<dyn FnMut(&TestHost, RequestRef) + Send>;

/// What the handler saw of one request (read through `with_request` before the handler ran).
#[derive(Clone, Debug)]
struct Seen {
    req: RequestRef,
    method: Option<Method>,
    uri: Vec<u8>,
    body: Vec<u8>,
    headers: Vec<(Vec<u8>, Vec<u8>)>,
    peer: (Vec<u8>, u16),
}

/// The test server object: owns the core as rpc_server.rs's Inner will (S3).
struct TestHost {
    http: RefCell<Option<HttpServer>>,
    weak: Arc<TestWeak>,
    handler: RefCell<Option<Handler>>,
    seen: RefCell<Vec<Seen>>,
    held: RefCell<Vec<RequestRef>>,
}

/// The weak handle: a key into the session thread's table of hosts (Send + Sync, no count to race on).
struct TestWeak(u64);

thread_local! {
    static HOSTS: RefCell<HashMap<u64, Rc<TestHost>>> = RefCell::new(HashMap::new());
}

static NEXT_HOST: AtomicU64 = AtomicU64::new(1);

impl HostWeak for TestWeak {
    type Host = TestHost;
    fn upgrade(&self) -> Option<Rc<TestHost>> {
        HOSTS.with(|m| m.borrow().get(&self.0).cloned())
    }
}

impl ConnHost for TestHost {
    type Weak = TestWeak;
    fn weak_handle(&self) -> Arc<TestWeak> {
        Arc::clone(&self.weak)
    }
    fn with_http<R>(&self, f: impl FnOnce(&mut HttpServer) -> R) -> Option<R> {
        // a re-entrant call (R3 broken) panics here with BorrowMutError
        self.http.borrow_mut().as_mut().map(f)
    }
    fn handle_request(&self, req: RequestRef) {
        let seen = with_request(self, req, |r, peer| Seen {
            req,
            method: r.type_,
            uri: r.uri.clone().unwrap_or_default(),
            body: r.input_buffer.clone(),
            headers: r.input_headers.0.clone(),
            peer: peer.clone(),
        });
        self.seen
            .borrow_mut()
            .push(seen.expect("the dispatched request is in flight"));
        let h = self.handler.borrow_mut().take();
        if let Some(mut h) = h {
            h(self, req);
            let mut slot = self.handler.borrow_mut();
            if slot.is_none() {
                *slot = Some(h);
            }
        }
    }
}

impl TestHost {
    fn stop(&self) {
        let srv = self.http.borrow_mut().take();
        drop(srv);
    }
    fn conn_count(&self) -> usize {
        self.http
            .borrow()
            .as_ref()
            .map_or(0, HttpServer::conn_count)
    }
    fn conns(&self) -> Vec<(ConnState, Option<(bool, bool)>, usize)> {
        let http = self.http.borrow();
        let Some(srv) = http.as_ref() else {
            return Vec::new();
        };
        srv.conn_ids_for_test()
            .into_iter()
            .filter_map(|id| srv.conn_for_test(id))
            .collect()
    }
}

/// Runs `f` on the session thread with the session's event base and waits for its result.
fn on_session<R: Send + 'static>(
    session: *mut tr_session,
    f: impl FnOnce(*mut event_base) -> R + Send + 'static,
) -> R {
    let (tx, rx) = mpsc::channel();
    let sp = session as usize;
    // SAFETY: the session is live (the fixture closes it only after its last on_session call returned); the closure
    // runs on the session thread, the only place its event base is read, and the caller waits for it below.
    unsafe {
        tr_session::run_in_session_thread(
            session,
            move || {
                let base = (*(sp as *mut tr_session)).event_base();
                let _ = tx.send(f(base));
            },
            (),
        )
    };
    rx.recv_timeout(Duration::from_secs(60))
        .expect("the session thread did not run the closure")
}

/// A session (RPC server off) with a TestHost serving a listener on its event base.
struct Fx {
    id: u64,
    port: u16,
    rpc: RpcSession,
}

impl Fx {
    fn start(handler: Handler) -> Fx {
        Fx::start_on(handler, || {
            Listener::bind_tcp(Some(b"127.0.0.1"), 0).expect("bind 127.0.0.1:0")
        })
    }

    fn start_on(handler: Handler, listener: impl FnOnce() -> Listener + Send + 'static) -> Fx {
        let rpc = RpcSession::start(|m: &mut tr_variant__Map| {
            m.insert_or_assign(TR_KEY_rpc_enabled, false);
        });
        let id = NEXT_HOST.fetch_add(1, Ordering::Relaxed);
        let port = on_session(rpc.session, move |base| {
            let host = Rc::new(TestHost {
                http: RefCell::new(None),
                weak: Arc::new(TestWeak(id)),
                handler: RefCell::new(Some(handler)),
                seen: RefCell::new(Vec::new()),
                held: RefCell::new(Vec::new()),
            });
            HOSTS.with(|m| m.borrow_mut().insert(id, Rc::clone(&host)));
            let l = listener();
            let port = l.local_addr().map_or(0, |a| a.port());
            let srv = HttpServer::start(&*host, base, l).expect("HttpServer::start");
            *host.http.borrow_mut() = Some(srv);
            port
        });
        Fx { id, port, rpc }
    }

    /// Runs `f` on the session thread with the host.
    fn host<R: Send + 'static>(&self, f: impl FnOnce(&TestHost) -> R + Send + 'static) -> R {
        let id = self.id;
        on_session(self.rpc.session, move |_| {
            let h = HOSTS
                .with(|m| m.borrow().get(&id).cloned())
                .expect("test host");
            f(&h)
        })
    }

    fn seen(&self) -> Vec<Seen> {
        self.host(|h| h.seen.borrow().clone())
    }

    /// Polls `f` on the session thread until it is true (10 s).
    fn wait_until(&self, what: &str, f: impl Fn(&TestHost) -> bool + Send + Sync + 'static) {
        let f = Arc::new(f);
        let end = Instant::now() + WAIT;
        loop {
            let g = Arc::clone(&f);
            if self.host(move |h| g(h)) {
                return;
            }
            assert!(Instant::now() < end, "timed out waiting for: {what}");
            std::thread::sleep(Duration::from_millis(10));
        }
    }

    fn connect(&self) -> TcpStream {
        let s = TcpStream::connect(("127.0.0.1", self.port)).expect("connect");
        s.set_read_timeout(Some(WAIT)).unwrap();
        s
    }
}

impl Drop for Fx {
    fn drop(&mut self) {
        let id = self.id;
        // the core is dropped on the session thread before the session closes (R2, R4)
        on_session(self.rpc.session, move |_| {
            if let Some(h) = HOSTS.with(|m| m.borrow_mut().remove(&id)) {
                h.stop();
            }
        });
    }
}

// ---- handlers ----

fn echo() -> Handler {
    // body "<uri>|<body>"; the URI /close adds `Connection: close` to the reply
    Box::new(|h, r| {
        let (uri, body) = with_request(h, r, |q, _| {
            if q.uri.as_deref() == Some(b"/close") {
                evhttp_add_header(&mut q.output_headers, b"Connection", b"close");
            }
            (q.uri.clone().unwrap_or_default(), q.input_buffer.clone())
        })
        .unwrap();
        let mut out = uri;
        out.push(b'|');
        out.extend_from_slice(&body);
        reply(h, r, 200, None, out);
    })
}

fn hold() -> Handler {
    Box::new(|h, r| h.held.borrow_mut().push(r))
}

fn big(n: usize) -> Handler {
    Box::new(move |h, r| reply(h, r, 200, None, pattern(n)))
}

fn pattern(n: usize) -> Vec<u8> {
    (0..n).map(|i| (i % 251) as u8).collect()
}

// ---- client side ----

/// Reads until `n` complete responses are buffered (Content-Length framed) or the timeout.
fn read_responses(s: &mut TcpStream, n: usize) -> Vec<Response> {
    let mut buf = Vec::new();
    let mut chunk = [0u8; 65536];
    loop {
        let all = parse_responses(&buf);
        if all.len() >= n
            && all.iter().all(|r| {
                r.header("Content-Length")
                    .is_some_and(|l| l.parse() == Ok(r.body.len()))
            })
        {
            return all;
        }
        match s.read(&mut chunk) {
            Ok(0) => return parse_responses(&buf),
            Ok(k) => buf.extend_from_slice(&chunk[..k]),
            Err(e) => panic!("read: {e}; have {:?}", String::from_utf8_lossy(&buf)),
        }
    }
}

fn read_to_close(s: &mut TcpStream) -> Vec<u8> {
    let mut out = Vec::new();
    s.read_to_end(&mut out).expect("read to the server's close");
    out
}

/// What arrives within `d` (nothing expected).
fn read_for(s: &mut TcpStream, d: Duration) -> Vec<u8> {
    s.set_read_timeout(Some(d)).unwrap();
    let mut chunk = [0u8; 4096];
    let r = match s.read(&mut chunk) {
        Ok(k) => chunk[..k].to_vec(),
        Err(e) if matches!(e.kind(), ErrorKind::WouldBlock | ErrorKind::TimedOut) => Vec::new(),
        Err(e) => panic!("read: {e}"),
    };
    s.set_read_timeout(Some(WAIT)).unwrap();
    r
}

fn get11(target: &str, extra: &str) -> Vec<u8> {
    format!("GET {target} HTTP/1.1\r\nHost: x\r\n{extra}\r\n").into_bytes()
}

// ---- tests ----

/// B17 (evhttp_send_done 2767), B01, B03: keep-alive and close by version and Connection header; the reply head rules
/// of the codec; the TCP peer string.
#[test]
fn rw31d_conn_core_keepalive_and_close_per_version() {
    let fx = Fx::start(echo());
    // HTTP/1.1: two requests on one connection; the second asks to close
    let mut s = fx.connect();
    s.write_all(&get11("/a", "")).unwrap();
    let r = read_responses(&mut s, 1);
    assert_eq!(
        (r[0].status, r[0].body_str().as_str()),
        (200, "/a|"),
        "{r:?}"
    );
    assert_eq!(r[0].header("Content-Length"), Some("3"));
    assert!(r[0].header("Date").is_some());
    assert_eq!(r[0].header("Connection"), None);
    s.write_all(&get11("/b", "Connection: close\r\n")).unwrap();
    let all = parse_responses(&read_to_close(&mut s));
    assert_eq!(all.len(), 1);
    assert_eq!(
        (all[0].body_str().as_str(), all[0].header("Connection")),
        ("/b|", Some("close"))
    );
    // the reply's own `Connection: close` closes as well
    let mut s = fx.connect();
    s.write_all(&get11("/close", "")).unwrap();
    let all = parse_responses(&read_to_close(&mut s));
    assert_eq!((all.len(), all[0].body_str().as_str()), (1, "/close|"));
    // HTTP/1.0 without keep-alive: no Content-Length, body to the close
    let mut s = fx.connect();
    s.write_all(b"GET /c HTTP/1.0\r\n\r\n").unwrap();
    let raw = read_to_close(&mut s);
    let (r, _) = parse_response(&raw, false).unwrap();
    assert_eq!(
        (r.version.as_str(), r.status, r.body_str().as_str()),
        ("HTTP/1.0", 200, "/c|")
    );
    assert_eq!(r.header("Content-Length"), None);
    // HTTP/1.0 with keep-alive: Connection: keep-alive and Content-Length, and the connection stays
    let mut s = fx.connect();
    s.write_all(b"GET /d HTTP/1.0\r\nConnection: keep-alive\r\n\r\n")
        .unwrap();
    let r = read_responses(&mut s, 1);
    assert_eq!(
        (r[0].header("Connection"), r[0].header("Content-Length")),
        (Some("keep-alive"), Some("3"))
    );
    s.write_all(b"GET /e HTTP/1.0\r\nConnection: keep-alive\r\n\r\n")
        .unwrap();
    let r = read_responses(&mut s, 1);
    assert_eq!(r[0].body_str(), "/e|");
    drop(s);
    let seen = fx.seen();
    let uris: Vec<_> = seen
        .iter()
        .map(|x| String::from_utf8_lossy(&x.uri).into_owned())
        .collect();
    assert_eq!(uris, ["/a", "/b", "/close", "/c", "/d", "/e"]);
    assert!(
        seen.iter()
            .all(|x| x.peer.0 == b"127.0.0.1" && x.peer.1 != 0),
        "{seen:?}"
    );
    assert!(seen.iter().all(|x| x.method == Some(Method::Get)));
    // a fresh request number per request
    assert_ne!(seen[0].req.seq, seen[1].req.seq);
    assert_eq!(seen[0].req.conn, seen[1].req.conn);
    fx.wait_until("all connections released", |h| h.conn_count() == 0);
}

/// B14 (evhttp_start_read_ 2735, DV-4), B13 (reading off while in flight, 3471), B19 (stale request reply dropped):
/// two pipelined requests, one in flight at a time; the second is parsed on a later loop turn after the first reply.
#[test]
fn rw31d_conn_core_pipelining_one_in_flight() {
    let fx = Fx::start(hold());
    let mut s = fx.connect();
    let mut two = get11("/one", "");
    two.extend_from_slice(&get11("/two", ""));
    s.write_all(&two).unwrap();
    fx.wait_until("first request dispatched", |h| h.seen.borrow().len() == 1);
    std::thread::sleep(Duration::from_millis(200));
    let (n, conns) = fx.host(|h| (h.seen.borrow().len(), h.conns()));
    assert_eq!(
        n, 1,
        "the second request was parsed while the first is in flight"
    );
    // in flight: nothing armed (READ off, no output), the second request still buffered
    assert_eq!(conns.len(), 1);
    assert_eq!(conns[0].0, ConnState::InFlight);
    assert_eq!(conns[0].1, None);
    assert!(conns[0].2 > 0);
    // reply to the first inside one session-thread call: the second is not parsed inside the reply
    let parsed_inside = fx.host(|h| {
        let r = h.held.borrow()[0];
        reply(h, r, 200, None, b"one".to_vec());
        h.seen.borrow().len()
    });
    assert_eq!(parsed_inside, 1);
    fx.wait_until("second request dispatched", |h| h.seen.borrow().len() == 2);
    fx.host(|h| {
        let (first, second) = (h.held.borrow()[0], h.held.borrow()[1]);
        reply(h, second, 200, None, b"two".to_vec());
        // the first request's reply again: its seq is gone, nothing is written
        reply(h, first, 200, None, b"stale".to_vec());
        // a request ref that names no connection
        reply(
            h,
            RequestRef {
                conn: 999_999,
                seq: second.seq,
            },
            200,
            None,
            b"none".to_vec(),
        );
        assert!(with_request(h, first, |_, _| ()).is_none());
    });
    s.write_all(&get11("/three", "Connection: close\r\n"))
        .unwrap();
    fx.wait_until("third request dispatched", |h| h.seen.borrow().len() == 3);
    fx.host(|h| {
        let r = h.held.borrow()[2];
        reply(h, r, 200, None, b"three".to_vec());
    });
    let all = parse_responses(&read_to_close(&mut s));
    let bodies: Vec<_> = all.iter().map(Response::body_str).collect();
    assert_eq!(bodies, ["one", "two", "three"]);
}

/// B04 (evhttp_read_cb 1132 over partial input): a request and its body written byte by byte give one normal reply.
#[test]
fn rw31d_conn_core_slow_writer_byte_by_byte() {
    let fx = Fx::start(echo());
    let mut s = fx.connect();
    s.set_nodelay(true).unwrap();
    let req = b"POST /slow HTTP/1.1\r\nHost: x\r\nX-Folded: a\r\n b\r\nContent-Length: 5\r\nConnection: close\r\n\r\nhello";
    for b in req.iter() {
        s.write_all(&[*b]).unwrap();
        std::thread::sleep(Duration::from_millis(1));
    }
    let all = parse_responses(&read_to_close(&mut s));
    assert_eq!(all.len(), 1);
    assert_eq!(all[0].body_str(), "/slow|hello");
    let seen = fx.seen();
    assert_eq!(seen.len(), 1);
    assert_eq!(seen[0].method, Some(Method::Post));
    let folded = seen[0]
        .headers
        .iter()
        .find(|(k, _)| k == b"X-Folded")
        .map(|(_, v)| v.clone());
    assert_eq!(folded.as_deref(), Some(&b"a b"[..]));
}

/// B10 (evhttp_handle_chunked_read 906, evhttp_read_trailer 997): a chunked body with chunk sizes and the trailer
/// split across writes; the trailer header reaches the handler's input headers.
#[test]
fn rw31d_conn_core_chunked_body_and_trailer_split() {
    let fx = Fx::start(echo());
    let mut s = fx.connect();
    s.set_nodelay(true).unwrap();
    let parts: [&[u8]; 5] = [
        b"POST /c HTTP/1.1\r\nHost: x\r\nTransfer-Encoding: chunked\r\nConnection: close\r\n\r\n",
        b"3\r\nab",
        b"c\r\n4\r\nd",
        b"efg\r\n0\r\nX-Trailer: yes\r\n",
        b"\r\n",
    ];
    for p in parts {
        s.write_all(p).unwrap();
        std::thread::sleep(Duration::from_millis(50));
    }
    let all = parse_responses(&read_to_close(&mut s));
    assert_eq!(all.len(), 1);
    assert_eq!(all[0].body_str(), "/c|abcdefg");
    let seen = fx.seen();
    assert!(
        seen[0]
            .headers
            .iter()
            .any(|(k, v)| k == b"X-Trailer" && v == b"yes"),
        "{:?}",
        seen[0].headers
    );
}

/// B11 (evhttp_get_body 2215, evhttp_send_continue 398), B12 (417): 100 Continue only when the body is pending and
/// nothing is buffered; any other Expect value gets the 417 page and the close.
#[test]
fn rw31d_conn_core_expect_100_continue() {
    let fx = Fx::start(echo());
    // head only: 100 Continue first, then the reply once the body is sent
    let mut s = fx.connect();
    s.write_all(b"POST /e HTTP/1.1\r\nHost: x\r\nExpect: 100-continue\r\nContent-Length: 5\r\nConnection: close\r\n\r\n")
        .unwrap();
    let mut got = Vec::new();
    while !got.ends_with(b"\r\n\r\n") {
        let mut b = [0u8; 1];
        assert_eq!(s.read(&mut b).unwrap(), 1, "closed before 100 Continue");
        got.push(b[0]);
    }
    assert_eq!(got, b"HTTP/1.1 100 Continue\r\n\r\n");
    s.write_all(b"hello").unwrap();
    let all = parse_responses(&read_to_close(&mut s));
    assert_eq!(
        (all.len(), all[0].status, all[0].body_str().as_str()),
        (1, 200, "/e|hello")
    );
    // head and body in one write: no 100 Continue
    let mut s = fx.connect();
    s.write_all(b"POST /f HTTP/1.1\r\nHost: x\r\nExpect: 100-continue\r\nContent-Length: 5\r\nConnection: close\r\n\r\nhello")
        .unwrap();
    let all = parse_responses(&read_to_close(&mut s));
    assert_eq!(all.len(), 1, "{all:?}");
    assert_eq!(all[0].status, 200);
    // another expectation: 417 page, Connection: close, the handler is not called
    let mut s = fx.connect();
    s.write_all(b"POST /g HTTP/1.1\r\nHost: x\r\nExpect: something\r\nContent-Length: 5\r\n\r\n")
        .unwrap();
    let all = parse_responses(&read_to_close(&mut s));
    assert_eq!((all.len(), all[0].status), (1, 417), "{all:?}");
    assert_eq!(all[0].header("Connection"), Some("close"));
    assert_eq!(fx.seen().len(), 2);
}

/// B13 (evhttp_handle_request 3465: 501 only after the whole body for a method that reads one), B08 (HEAD reads no
/// body; C04: no Content-Length, the page after the head, close).
#[test]
fn rw31d_conn_core_501_after_body_and_head_with_body() {
    let fx = Fx::start(echo());
    let mut s = fx.connect();
    s.write_all(b"PUT /x HTTP/1.1\r\nHost: x\r\nContent-Length: 6\r\n\r\nabc")
        .unwrap();
    assert!(
        read_for(&mut s, Duration::from_millis(300)).is_empty(),
        "501 before the body was complete"
    );
    s.write_all(b"def").unwrap();
    let raw = read_to_close(&mut s);
    let all = parse_responses(&raw);
    assert_eq!((all.len(), all[0].status), (1, 501), "{all:?}");
    assert_eq!(all[0].header("Connection"), Some("close"));
    assert!(
        all[0]
            .body_str()
            .contains("<TITLE>501 Not Implemented</TITLE>"),
        "{all:?}"
    );
    // HEAD with a body: 501 right after the head, no Content-Length, the page follows the head, then the close
    let mut s = fx.connect();
    s.write_all(b"HEAD / HTTP/1.1\r\nHost: x\r\nContent-Length: 5\r\n\r\nhello")
        .unwrap();
    let raw = read_to_close(&mut s);
    let (r, used) = parse_response(&raw, true).unwrap();
    assert_eq!(
        (r.status, r.header("Connection"), r.header("Content-Length")),
        (501, Some("close"), None)
    );
    let page = b"<HTML><HEAD>\n<TITLE>501 Not Implemented</TITLE>\n</HEAD><BODY>\n<H1>Not Implemented</H1>\n</BODY></HTML>\n";
    assert_eq!(
        &raw[used..],
        &page[..],
        "{:?}",
        String::from_utf8_lossy(&raw)
    );
    assert!(fx.seen().is_empty());
}

/// B05 (evhttp_connection_fail_ 734 -> 400 page), B06 (EOF before a complete request: silent close), B18 (the
/// connections are released and the server still serves).
#[test]
fn rw31d_conn_core_bad_requests_and_eof() {
    let fx = Fx::start(echo());
    let mut s = fx.connect();
    s.write_all(b"illegal request\r\n").unwrap();
    let all = parse_responses(&read_to_close(&mut s));
    assert_eq!(
        (all.len(), all[0].status, all[0].header("Connection")),
        (1, 400, Some("close")),
        "{all:?}"
    );
    let mut s = fx.connect();
    s.write_all(b"POST / HTTP/1.1\r\nHost: x\r\nContent-Length: -1\r\n\r\n")
        .unwrap();
    let all = parse_responses(&read_to_close(&mut s));
    assert_eq!(all[0].status, 400);
    // an incomplete head, then EOF: no reply
    let mut s = fx.connect();
    s.write_all(b"GET / HTTP/1.1\r\nHost: x\r\n").unwrap();
    s.shutdown(Shutdown::Write).unwrap();
    assert!(read_to_close(&mut s).is_empty());
    // an empty connection, then EOF: no reply
    let mut s = fx.connect();
    s.shutdown(Shutdown::Write).unwrap();
    assert!(read_to_close(&mut s).is_empty());
    // EOF in the middle of a body: no reply
    let mut s = fx.connect();
    s.write_all(b"POST / HTTP/1.1\r\nHost: x\r\nContent-Length: 10\r\n\r\nabc")
        .unwrap();
    s.shutdown(Shutdown::Write).unwrap();
    assert!(read_to_close(&mut s).is_empty());
    fx.wait_until("all connections released", |h| h.conn_count() == 0);
    assert!(fx.seen().is_empty());
    let mut s = fx.connect();
    s.write_all(&get11("/ok", "Connection: close\r\n")).unwrap();
    assert_eq!(
        parse_responses(&read_to_close(&mut s))[0].body_str(),
        "/ok|"
    );
}

/// B09 (evhttp_read_body 1047, no size limit: P17's 3 MiB) with the body arriving over many reads.
#[test]
fn rw31d_conn_core_no_body_limit() {
    let fx = Fx::start(Box::new(|h, r| reply(h, r, 200, None, b"done".to_vec())));
    let body = pattern(3 << 20);
    let mut s = fx.connect();
    s.write_all(
        format!(
            "POST /big HTTP/1.1\r\nHost: x\r\nContent-Length: {}\r\nConnection: close\r\n\r\n",
            body.len()
        )
        .as_bytes(),
    )
    .unwrap();
    s.write_all(&body).unwrap();
    let all = parse_responses(&read_to_close(&mut s));
    assert_eq!(all[0].body_str(), "done");
    let seen = fx.seen();
    assert_eq!(seen.len(), 1);
    assert!(
        seen[0].body == body,
        "body of {} bytes differs",
        seen[0].body.len()
    );
}

/// B15 (evhttp_write_buffer 370, evhttp_write_cb 807: partial writes resume on writability, byte-exact), B16 (READ on
/// during the write, for close detection), B07 (no idle timeout); the IoWatch interest the core keeps: WRITE only
/// while output is pending (an idle writable socket is never armed: no spin), nothing while in flight.
#[test]
fn rw31d_conn_core_slow_reader_partial_writes_and_interest() {
    const N: usize = 32 << 20;
    let fx = Fx::start(big(N));
    let mut s = fx.connect();
    s.write_all(&get11("/big", "")).unwrap();
    fx.wait_until("the reply is being written", |h| {
        h.conns().first().is_some_and(|c| c.0 == ConnState::Writing)
    });
    let conns = fx.host(|h| h.conns());
    assert_eq!(
        conns[0].1,
        Some((true, true)),
        "writing: READ (close detection) and WRITE armed"
    );
    // read slowly at first, then the rest
    let mut raw = Vec::new();
    let mut chunk = vec![0u8; 16 * 1024];
    while raw.len() < 512 * 1024 {
        let k = s.read(&mut chunk).unwrap();
        assert!(k > 0);
        raw.extend_from_slice(&chunk[..k]);
        std::thread::sleep(Duration::from_millis(2));
    }
    loop {
        if let Some((r, used)) = parse_response(&raw, false) {
            if used <= raw.len() {
                assert_eq!(r.status, 200);
                assert!(
                    r.body == pattern(N),
                    "body differs ({} bytes)",
                    r.body.len()
                );
                assert_eq!(used, raw.len());
                break;
            }
        }
        let k = s.read(&mut chunk).unwrap();
        assert!(k > 0, "closed before the end of the reply");
        raw.extend_from_slice(&chunk[..k]);
    }
    // idle keep-alive: READ only, WRITE not armed although the socket is writable
    fx.wait_until("back to reading", |h| {
        h.conns()
            .first()
            .is_some_and(|c| c.0 == ConnState::Reading(EvconState::ReadingFirstline))
    });
    std::thread::sleep(Duration::from_millis(300));
    let conns = fx.host(|h| h.conns());
    assert_eq!(conns[0].1, Some((true, false)));
    // still open after an idle second; the next request is served
    std::thread::sleep(Duration::from_secs(1));
    s.write_all(&get11("/again", "Connection: close\r\n"))
        .unwrap();
    let all = parse_responses(&read_to_close(&mut s));
    assert_eq!((all.len(), all[0].body.len()), (1, N));
}

/// B16 / N7 shape: a request then an immediate half-close: the small reply is written in full (DV-1, eager write),
/// then the EOF frees the connection.
#[test]
fn rw31d_conn_core_half_close_right_after_the_request() {
    let fx = Fx::start(echo());
    let mut s = fx.connect();
    s.write_all(&get11("/h", "")).unwrap();
    s.shutdown(Shutdown::Write).unwrap();
    let all = parse_responses(&read_to_close(&mut s));
    assert_eq!((all.len(), all[0].body_str().as_str()), (1, "/h|"));
    fx.wait_until("connection released", |h| h.conn_count() == 0);
}

/// B02 (all pending accepts per readiness) and B18 (idle connections closed by the client are released).
#[test]
fn rw31d_conn_core_burst_accept_and_release() {
    let fx = Fx::start(echo());
    let mut burst: Vec<TcpStream> = (0..50).map(|_| fx.connect()).collect();
    for (i, s) in burst.iter_mut().enumerate() {
        s.write_all(&get11(&format!("/{i}"), "Connection: close\r\n"))
            .unwrap();
    }
    for (i, s) in burst.iter_mut().enumerate() {
        let all = parse_responses(&read_to_close(s));
        assert_eq!(all[0].body_str(), format!("/{i}|"));
    }
    for _ in 0..200 {
        let s = fx.connect();
        drop(s);
    }
    fx.wait_until("idle connections released", |h| h.conn_count() == 0);
    let mut s = fx.connect();
    s.write_all(&get11("/after", "Connection: close\r\n"))
        .unwrap();
    assert_eq!(
        parse_responses(&read_to_close(&mut s))[0].body_str(),
        "/after|"
    );
}

/// B19 (a reply whose client left is written into the void and the connection released; no panic) and B20 (server
/// stop with a request in flight: the connection is freed without a reply; a reply after the stop does nothing).
#[test]
fn rw31d_conn_core_reply_after_client_left_and_after_stop() {
    let fx = Fx::start(hold());
    let mut s = fx.connect();
    s.write_all(&get11("/gone", "")).unwrap();
    fx.wait_until("dispatched", |h| h.seen.borrow().len() == 1);
    drop(s);
    std::thread::sleep(Duration::from_millis(100));
    fx.host(|h| {
        let r = h.held.borrow()[0];
        reply(h, r, 200, None, pattern(1 << 20));
    });
    fx.wait_until("the connection of the client that left is released", |h| {
        h.conn_count() == 0
    });
    // a request in flight, then the server stops
    let mut s = fx.connect();
    s.write_all(&get11("/stop", "")).unwrap();
    fx.wait_until("dispatched", |h| h.seen.borrow().len() == 2);
    fx.host(|h| {
        h.stop();
        let r = h.held.borrow()[1];
        reply(h, r, 200, None, b"late".to_vec());
        assert!(with_request(h, r, |_, _| ()).is_none());
    });
    assert!(read_to_close(&mut s).is_empty());
    assert!(
        TcpStream::connect(("127.0.0.1", fx.port)).is_err(),
        "listener still open after the stop"
    );
}

/// Re-entrancy (design sec. 2, R3): the handler stops the server and then replies; nothing is written, no panic.
#[test]
fn rw31d_conn_core_stop_inside_the_handler() {
    let fx = Fx::start(Box::new(|h, r| {
        h.stop();
        reply(h, r, 200, None, b"x".to_vec());
    }));
    let mut s = fx.connect();
    let mut two = get11("/a", "");
    two.extend_from_slice(&get11("/b", ""));
    s.write_all(&two).unwrap();
    assert!(read_to_close(&mut s).is_empty());
    assert_eq!(fx.seen().len(), 1);
    assert!(TcpStream::connect(("127.0.0.1", fx.port)).is_err());
}

/// B03u (unix listener; the peer is "localhost"/0, the value N1 pins on the evhttp build under glibc).
#[test]
fn rw31d_conn_core_unix_listener_peer() {
    let dir = std::env::temp_dir().join(format!(
        "rw31d-conn-core-{}-{}",
        std::process::id(),
        NEXT_HOST.load(Ordering::Relaxed)
    ));
    std::fs::create_dir_all(&dir).unwrap();
    let path = dir.join("rpc.sock");
    let _ = std::fs::remove_file(&path);
    let p = path.clone();
    let fx = Fx::start_on(echo(), move || {
        let sock =
            socket2::Socket::new(socket2::Domain::UNIX, socket2::Type::STREAM, None).unwrap();
        sock.bind(&socket2::SockAddr::unix(&p).unwrap()).unwrap();
        Listener::listen(sock).expect("listen on the unix socket")
    });
    let mut s = std::os::unix::net::UnixStream::connect(&path).unwrap();
    s.set_read_timeout(Some(WAIT)).unwrap();
    s.write_all(&get11("/u", "Connection: close\r\n")).unwrap();
    let mut raw = Vec::new();
    s.read_to_end(&mut raw).unwrap();
    assert_eq!(parse_responses(&raw)[0].body_str(), "/u|");
    let seen = fx.seen();
    assert_eq!(seen[0].peer, (b"localhost".to_vec(), 0));
    drop(fx);
    let _ = std::fs::remove_file(&path);
    let _ = std::fs::remove_dir(&dir);
}

/// DV-3, design sec. 3 steps 2b-2e: the close flush primitive S4 calls from `Drop for tr_rpc_server` (session thread,
/// CLOSE_FLUSH_CAP). A reading client gets its whole pending reply and the close; a client that does not read
/// bounds the flush at the cap; idle connections and the listener close at once.
#[test]
fn rw31d_conn_core_close_flush_bounded() {
    const N: usize = 16 << 20;
    // (1) only reading clients: the flush ends as soon as the output is written
    let fx = Fx::start(hold());
    let mut reader = fx.connect();
    reader.write_all(&get11("/r", "")).unwrap();
    let mut idle = fx.connect();
    fx.wait_until("dispatched", |h| {
        h.seen.borrow().len() == 1 && h.conn_count() == 2
    });
    let t = std::thread::spawn(move || read_to_close(&mut reader));
    let (took, left) = fx.host(|h| {
        let r = h.held.borrow()[0];
        reply(h, r, 200, None, pattern(N));
        let start = Instant::now();
        flush_for_close(h, Instant::now() + CLOSE_FLUSH_CAP);
        (start.elapsed(), h.conn_count())
    });
    assert_eq!(left, 0);
    assert!(
        took < Duration::from_millis(900),
        "flush took {took:?} with a reading client"
    );
    let raw = t.join().unwrap();
    let (r, used) = parse_response(&raw, false).unwrap();
    assert!(
        r.body == pattern(N) && used == raw.len(),
        "reading client got {} bytes",
        raw.len()
    );
    assert!(
        read_to_close(&mut idle).is_empty(),
        "idle connection not closed by the flush"
    );
    assert!(
        TcpStream::connect(("127.0.0.1", fx.port)).is_err(),
        "listener open after the flush"
    );
    drop(fx);
    // (2) a client that never reads: the flush returns at the cap and the client then sees a cut reply and the close
    const M: usize = 64 << 20;
    let fx = Fx::start(hold());
    let mut stuck = fx.connect();
    stuck.write_all(&get11("/s", "")).unwrap();
    fx.wait_until("dispatched", |h| h.seen.borrow().len() == 1);
    let (took, pending) = fx.host(|h| {
        let r = h.held.borrow()[0];
        reply(h, r, 200, None, pattern(M));
        let start = Instant::now();
        let flush = h
            .http
            .borrow_mut()
            .as_mut()
            .map(HttpServer::begin_close)
            .unwrap();
        let pending = flush.len();
        flush.run(Instant::now() + CLOSE_FLUSH_CAP);
        (start.elapsed(), pending)
    });
    assert_eq!(pending, 1);
    assert!(
        took >= Duration::from_millis(950) && took < Duration::from_millis(1800),
        "flush took {took:?}"
    );
    let raw = read_to_close(&mut stuck);
    assert!(
        raw.len() < M,
        "a non-reading client cannot have got the whole reply ({} bytes)",
        raw.len()
    );
    assert!(raw.starts_with(b"HTTP/1.1 200 OK\r\n"));
}

/// B21: bind_socket / make_addrinfo (rpc_http.rs, the 1:1 port on sys_getaddrinfo): SO_REUSEADDR and SO_KEEPALIVE on
/// the bound socket, the first result only, an unbound socket for (NULL, 0), failure on a busy port and on a name
/// that cannot be passed to getaddrinfo.
#[test]
fn rw31d_conn_core_bind_socket_make_addrinfo() {
    let ai = make_addrinfo(Some(b"127.0.0.1"), 8080).unwrap();
    assert_eq!(ai[0], "127.0.0.1:8080".parse().unwrap());
    let any = make_addrinfo(None, 51413).unwrap();
    assert!(
        !any.is_empty()
            && any
                .iter()
                .all(|a| a.ip().is_unspecified() && a.port() == 51413),
        "{any:?}"
    );
    assert!(make_addrinfo(Some(b"\xff\xfe"), 80).is_none());
    let s = bind_socket(Some(b"127.0.0.1"), 0, true).unwrap();
    assert!(s.reuse_address().unwrap());
    assert!(s.keepalive().unwrap());
    let a = s.local_addr().unwrap().as_socket().unwrap();
    assert_eq!(a.ip(), std::net::IpAddr::from([127, 0, 0, 1]));
    let s2 = bind_socket(Some(b"127.0.0.1"), 0, false).unwrap();
    assert!(!s2.reuse_address().unwrap());
    let unbound = bind_socket(None, 0, true).unwrap();
    assert_eq!(unbound.local_addr().unwrap().as_socket().unwrap().port(), 0);
    let l = Listener::bind_tcp(Some(b"127.0.0.1"), 0).unwrap();
    let port = l.local_addr().unwrap().port();
    assert!(
        Listener::bind_tcp(Some(b"127.0.0.1"), port).is_none(),
        "second listener on a busy port"
    );
}
