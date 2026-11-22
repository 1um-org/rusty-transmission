// RW-31d phase 2, stage S2: the RPC server's connection core, own design (OWNER ruling D-10301 (B); design
// docs/audit/batches/C97/RW-31d-design.md r4, sections 2, 3, 5, 7 S2, 7.1 and 7.2). Not translated from upstream: no
// `//|` lines here; the HTTP codec it drives is the 1:1 port in rpc_http.rs. Each behaviour of evhttp that the state
// machine reproduces names its http.c function and line (libevent 2.2 as vendored in upstream/third-party/libevent)
// and its row of the design's list 7.1 (B01-B21); each difference is one of the deviation rows DV-1..DV-7 of 7.2.
//
// Written beside the evhttp server and not wired into rpc_server.rs yet (stage S3 switches). The server it serves is
// a `ConnHost`: rpc_server.rs's `Inner` at S3, a test host until then.
//
// Event loop (design sec. 2): no thread of its own. The listener is an `FdWatch` (persistent READ) and each connection
// an `IoWatch` (one-shot READ and WRITE, re-armed here) on the bridge of the session's event base; the pump timer is an
// `EvTimer` of the same base. All of them are created, run and dropped on the session thread (R2): every watch before
// its socket. Watch and timer closures capture only the host's `Arc` weak handle and a `ConnId` (R6: they own no
// bridge object, as the bridge drops them under its `state` lock). No borrow of the server is held across a call into
// the host (R3): `ConnHost::handle_request` runs with the server released, and the connection is found again by id
// afterwards. No unsafe.

use crate::ev_loop::evcompat::event_base;
use crate::rpc_http::*;
use crate::shim::time::milliseconds;
use crate::timer::Timer;
use crate::timer_ev::{EvTimerMaker, FdWatch, IoWatch, IO_READ, IO_WRITE};
use std::collections::BTreeMap;
use std::io::{ErrorKind, Read};
use std::os::fd::AsRawFd;
use std::rc::Rc;
use std::sync::Arc;
use std::thread::ThreadId;
use std::time::{Duration, Instant};

/// A connection's key in the server's table; never reused while the server lives.
pub(crate) type ConnId = u64;

/// The request a handler answers: the connection and the request's number on it. A reply or accessor whose
/// connection is gone, or whose `seq` is not the connection's request in flight, does nothing (B19).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct RequestRef {
    pub(crate) conn: ConnId,
    pub(crate) seq: u64,
}

/// The server object that owns an `HttpServer` (rpc_server.rs's `Inner` from S3 on). All methods run on the session
/// thread.
pub(crate) trait ConnHost: 'static {
    type Weak: HostWeak<Host = Self>;
    /// The weak handle that watch and timer closures capture (an `Arc` clone; R6: nothing else).
    fn weak_handle(&self) -> Arc<Self::Weak>;
    /// Runs `f` on the running server core, None when there is none. Never called re-entrantly by this module: no
    /// call into the host happens inside `f` (R3).
    fn with_http<R>(&self, f: impl FnOnce(&mut HttpServer) -> R) -> Option<R>;
    /// evhttp's generic callback (`http->gencb`, called from `evhttp_handle_request`, http.c 3531): Transmission's
    /// handler. Runs with the server released; it may reply at once, later, or stop the server.
    fn handle_request(&self, req: RequestRef);
}

/// The host's weak handle: `Send + Sync` so that watch closures may hold it; upgraded on the session thread only.
pub(crate) trait HostWeak: Send + Sync + 'static {
    type Host: ConnHost<Weak = Self>;
    fn upgrade(&self) -> Option<Rc<Self::Host>>;
}

/// Bound on the close flush (design sec. 3 step 2a, D-10301 Q11 (a)): `Drop for tr_rpc_server` passes
/// `Instant::now() + CLOSE_FLUSH_CAP`.
pub(crate) const CLOSE_FLUSH_CAP: Duration = Duration::from_secs(1);

// [deviation: rpc_conn.007] READ_BUDGET 256 KiB per readiness, see DV-9
// how many bytes one read readiness takes from the socket at most before the state machine runs (the bufferevent read
// callback also runs per read, not per drained socket); a socket that stays readable is reported again (READ re-armed)
const READ_BUDGET: usize = 256 * 1024;
const READ_CHUNK: usize = 64 * 1024;
// [deviation: rpc_conn.008] DRAIN_BUDGET 4 MiB, see DV-10
// drain-before-close (DV-2) reads at most this much: it never waits, and a peer that keeps sending cannot hold it
const DRAIN_BUDGET: usize = 4 * 1024 * 1024;

// ---- listener (B21; B01, B02) ----

/// A listening socket, TCP or unix.
pub(crate) struct Listener {
    sock: socket2::Socket,
}

impl Listener {
    /// evhttp_bind_socket_with_handle (http.c 3559): bind_socket(address, port, 1) (rpc_http.rs, the 1:1 port with
    /// make_addrinfo on sys_getaddrinfo), then `listen(fd, 128)`. None when either fails (the socket is closed).
    pub(crate) fn bind_tcp(address: Option<&[u8]>, port: u16) -> Option<Listener> {
        let sock = bind_socket(address, port, true)?;
        Listener::listen(sock)
    }

    /// `listen(fd, 128)` (evhttp_bind_socket_with_handle 3568; also the backlog of Transmission's unix listener) on a
    /// bound socket, made non-blocking (evconnlistener_new does that for the listener, listener.c 166).
    pub(crate) fn listen(sock: socket2::Socket) -> Option<Listener> {
        sock.set_nonblocking(true).ok()?;
        if let Err(e) = sock.listen(128) {
            eprintln!("[warn] evhttp_bind_socket_with_handle: listen: {e}");
            return None;
        }
        Some(Listener { sock })
    }

    /// The bound address (tests read the port of a listener bound to port 0).
    pub(crate) fn local_addr(&self) -> Option<std::net::SocketAddr> {
        self.sock.local_addr().ok()?.as_socket()
    }
}

// ---- connection ----

/// The connection states: evhttp's `EVCON_READING_*` while a request is read, then `EVCON_WRITING`, split in two: the
/// request is with the handler (reading off, evhttp_handle_request 3471) or its reply is being written
/// (evhttp_write_buffer 370).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum ConnState {
    Reading(EvconState),
    InFlight,
    Writing,
}

struct Conn {
    // R2: dropped (deregistered) before `sock` closes; field order and Drop below keep that order
    watch: Option<IoWatch>,
    sock: socket2::Socket,
    // name_from_addr (4356): the numeric host and the port
    peer: (Vec<u8>, u16),
    state: ConnState,
    req: EvhttpRequest,
    seq: u64,
    // the bufferevent's input buffer: read bytes not yet consumed by the codec
    input: Vec<u8>,
    // the bufferevent's output buffer: out[out_pos..] is still to be written
    out: Vec<u8>,
    out_pos: usize,
    // the IoWatch directions armed now (mirror of the bridge's state; a fired direction is disarmed)
    armed: [bool; 2],
    // evcon->read_more_deferred_cb is scheduled (evhttp_start_read_ 2747-2750): parse buffered input on the pump timer
    pump: bool,
    home: ThreadId,
}

impl Conn {
    fn arm(&mut self, dir: usize, on: bool) {
        if self.armed[dir] != on {
            self.armed[dir] = on;
            if let Some(w) = &self.watch {
                w.set_armed(dir, on);
            }
        }
    }

    fn pending_out(&self) -> bool {
        self.out_pos < self.out.len()
    }

    // reads what the socket has (up to READ_BUDGET) into `input`: (eof, error)
    fn fill_input(&mut self) -> (bool, bool) {
        let mut chunk = vec![0u8; READ_CHUNK];
        let mut total = 0;
        while total < READ_BUDGET {
            match (&self.sock).read(&mut chunk) {
                Ok(0) => return (true, false),
                Ok(n) => {
                    self.input.extend_from_slice(&chunk[..n]);
                    total += n;
                }
                Err(e) if e.kind() == ErrorKind::Interrupted => {}
                Err(e) if e.kind() == ErrorKind::WouldBlock => break,
                Err(_) => return (false, true),
            }
        }
        (false, false)
    }

    // writes as much of `out` as the socket takes now; Err on a write error (the connection is then freed)
    fn flush_out(&mut self) -> Result<(), ()> {
        while self.pending_out() {
            match send_nosignal(&self.sock, &self.out[self.out_pos..]) {
                Ok(0) => break,
                Ok(n) => self.out_pos += n,
                Err(e) if e.kind() == ErrorKind::Interrupted => {}
                Err(e) if e.kind() == ErrorKind::WouldBlock => break,
                Err(_) => return Err(()),
            }
        }
        if !self.pending_out() {
            self.out.clear();
            self.out_pos = 0;
        }
        Ok(())
    }
}

impl Drop for Conn {
    // [deviation: rpc_conn.002] drain-before-close, see DV-2
    // evhttp_connection_free (1221): the watch first (R2), shutdown(fd, SHUT_WR), then close; DV-2: readable input is
    // read and discarded before the close, so unread client bytes do not turn the close into a reset over the reply
    fn drop(&mut self) {
        debug_assert_eq!(
            std::thread::current().id(),
            self.home,
            "R2: an rpc connection dropped off the session thread"
        );
        self.watch = None;
        let _ = self.sock.shutdown(std::net::Shutdown::Write);
        drain_readable(&self.sock);
    }
}

// SIGPIPE (design 1.2 item 19): MSG_NOSIGNAL on Linux; on macOS SO_NOSIGPIPE is set on each accepted socket
fn send_nosignal(sock: &socket2::Socket, buf: &[u8]) -> std::io::Result<usize> {
    #[cfg(any(target_os = "linux", target_os = "android"))]
    let flags = libc::MSG_NOSIGNAL;
    #[cfg(not(any(target_os = "linux", target_os = "android")))]
    let flags = 0;
    sock.send_with_flags(buf, flags)
}

// DV-2 (design 1.2 item 22): read and discard what is readable now, never waiting
fn drain_readable(sock: &socket2::Socket) {
    let _ = sock.set_nonblocking(true);
    let mut chunk = vec![0u8; READ_CHUNK];
    let mut total = 0;
    while total < DRAIN_BUDGET {
        match (&*sock).read(&mut chunk) {
            Ok(0) => break,
            Ok(n) => total += n,
            Err(e) if e.kind() == ErrorKind::Interrupted => {}
            Err(_) => break,
        }
    }
}

// name_from_addr (4356, getnameinfo NI_NUMERICHOST|NI_NUMERICSERV) as evhttp_get_request_connection (4224) calls it:
// [deviation: rpc_conn.006] unix peer is "localhost" port 0 on every platform, see DV-6
// IPv4 dotted, IPv6 compressed (v4-mapped as ::ffff:a.b.c.d); a unix peer has sun_path[0] zeroed first (4235-4240),
// for which glibc gives "localhost" and "0" (B03u, N1 pins it on the evhttp build; DV-6 for platforms that differ)
fn peer_of(addr: &socket2::SockAddr) -> (Vec<u8>, u16) {
    match addr.as_socket() {
        Some(sa) => (sa.ip().to_string().into_bytes(), sa.port()),
        None => (b"localhost".to_vec(), 0),
    }
}

/// What the read path leaves for the caller to do once the server borrow is released.
enum Step {
    Nothing,
    // (*http->gencb)(req, ...) from evhttp_handle_request (3531)
    Dispatch(RequestRef),
}

// ---- the server core ----

/// The listener, the connection table and the pump timer of one running server (design sec. 5: owned by the host on
/// the session thread). Dropping it is evhttp_free (3731, B20): the listener closes, every connection is freed and its
/// pending output dropped.
pub(crate) struct HttpServer {
    // field order is drop order: listener watch, listener socket, connections, pump timer
    listener: Option<(FdWatch, Listener)>,
    conns: BTreeMap<ConnId, Conn>,
    pump: Option<Box<dyn Timer>>,
    base: *mut event_base,
    allowed_methods: u32,
    next_conn: ConnId,
    next_seq: u64,
    home: ThreadId,
}

impl Drop for HttpServer {
    fn drop(&mut self) {
        debug_assert_eq!(
            std::thread::current().id(),
            self.home,
            "R2: the rpc server core dropped off the session thread"
        );
    }
}

impl HttpServer {
    /// Starts serving `listener` on `base` (the session's event base) for `host`, with Transmission's allowed methods
    /// (GET, POST, OPTIONS; evhttp_set_allowed_methods). Session thread only. None when the base is null or a watch or
    /// the timer cannot be made (the listener is then closed).
    pub(crate) fn start<H: ConnHost>(
        host: &H,
        base: *mut event_base,
        listener: Listener,
    ) -> Option<HttpServer> {
        let weak = host.weak_handle();
        let watch = FdWatch::new(
            base,
            listener.sock.as_raw_fd(),
            Box::new(move |_fd| {
                if let Some(h) = weak.upgrade() {
                    on_accept(&*h);
                }
            }),
        )?;
        // [deviation: rpc_conn.004] 0 ms pump timer instead of read_more_deferred_cb, see DV-4
        let mut pump = EvTimerMaker::new(base).create()?;
        let weak = host.weak_handle();
        pump.set_callback(Box::new(move || {
            if let Some(h) = weak.upgrade() {
                on_pump(&*h);
            }
        }));
        Some(HttpServer {
            listener: Some((watch, listener)),
            conns: BTreeMap::new(),
            pump: Some(pump),
            base,
            allowed_methods: RPC_ALLOWED_METHODS,
            next_conn: 1,
            next_seq: 1,
            home: std::thread::current().id(),
        })
    }

    /// http->allowed_methods (evhttp_set_allowed_methods); a method outside it gets 501 (B13).
    pub(crate) fn set_allowed_methods(&mut self, methods: u32) {
        self.allowed_methods = methods;
    }

    /// The caller runs on the thread that started this core (the session thread).
    pub(crate) fn is_on_home_thread(&self) -> bool {
        std::thread::current().id() == self.home
    }

    /// Open connections.
    pub(crate) fn conn_count(&self) -> usize {
        self.conns.len()
    }

    /// The bound address of the listener, None once it is closed.
    pub(crate) fn local_addr(&self) -> Option<std::net::SocketAddr> {
        self.listener.as_ref()?.1.local_addr()
    }

    /// Test hook: the state of a connection and what its IoWatch has registered with epoll ((READ, WRITE), None when
    /// nothing is).
    #[cfg(test)]
    pub(crate) fn conn_for_test(
        &self,
        id: ConnId,
    ) -> Option<(ConnState, Option<(bool, bool)>, usize)> {
        let c = self.conns.get(&id)?;
        Some((
            c.state,
            c.watch.as_ref().and_then(|w| w.registered_for_test()),
            c.input.len(),
        ))
    }

    /// Test hook: a core without listener, pump timer or event base, holding one connection (no watch) on one end of
    /// a unix socket pair, with a request in flight. Returns the core, that request and the peer end. Session-less
    /// white-box tests use it to reach the connection and `seq` checks (B19) without a session.
    #[cfg(test)]
    pub(crate) fn with_in_flight_conn_for_test(
    ) -> (HttpServer, RequestRef, std::os::unix::net::UnixStream) {
        let (ours, peer) = std::os::unix::net::UnixStream::pair().expect("socketpair");
        let sock = socket2::Socket::from(std::os::fd::OwnedFd::from(ours));
        let home = std::thread::current().id();
        let (id, seq) = (1, 5);
        let conn = Conn {
            watch: None,
            sock,
            peer: (b"localhost".to_vec(), 0),
            state: ConnState::InFlight,
            req: EvhttpRequest::new_incoming(),
            seq,
            input: Vec::new(),
            out: Vec::new(),
            out_pos: 0,
            armed: [false; 2],
            pump: false,
            home,
        };
        let srv = HttpServer {
            listener: None,
            conns: BTreeMap::from([(id, conn)]),
            pump: None,
            base: std::ptr::null_mut(),
            allowed_methods: RPC_ALLOWED_METHODS,
            next_conn: id + 1,
            next_seq: seq + 1,
            home,
        };
        (srv, RequestRef { conn: id, seq }, peer)
    }

    /// Test hook: the ids of the open connections.
    #[cfg(test)]
    pub(crate) fn conn_ids_for_test(&self) -> Vec<ConnId> {
        self.conns.keys().copied().collect()
    }

    // accept_socket_cb (3541) for every pending connection (B02: the evconnlistener read callback, listener.c
    // listener_read_cb, accepts until EAGAIN)
    fn accept_all<W: HostWeak>(&mut self, weak: &Arc<W>) {
        let Some((_, listener)) = &self.listener else {
            return;
        };
        let mut accepted = Vec::new();
        loop {
            match listener.sock.accept() {
                Ok(a) => accepted.push(a),
                Err(e) if e.kind() == ErrorKind::Interrupted => {}
                // EAGAIN, or an error that listener_read_cb only logs; the listener stays on (persistent READ)
                Err(_) => break,
            }
        }
        for (sock, addr) in accepted {
            self.add_conn(sock, &addr, weak);
        }
    }

    // evhttp_get_request (4321) and evhttp_get_request_connection (4224), B01: the accepted socket is non-blocking and
    // close-on-exec (socket2 accepts with SOCK_CLOEXEC, as the listener's accept4 flags); the new connection starts in
    // READING_FIRSTLINE with one fresh request (evhttp_associate_new_request_with_connection 4286), read on, write off
    fn add_conn<W: HostWeak>(
        &mut self,
        sock: socket2::Socket,
        addr: &socket2::SockAddr,
        weak: &Arc<W>,
    ) {
        // evhttp_get_request: a connection that cannot be made is closed (the socket drops)
        if sock.set_nonblocking(true).is_err() {
            return;
        }
        // [deviation: rpc_conn.009] SO_NOSIGPIPE per accepted socket on macOS (never compiled in CI), see DV-12
        #[cfg(target_vendor = "apple")]
        if crate::sys_net::sys_setsockopt(
            sock.as_raw_fd(),
            libc::SOL_SOCKET,
            libc::SO_NOSIGPIPE,
            &1i32,
        ) != 0
        {
            return;
        }
        let id = self.next_conn;
        self.next_conn += 1;
        let (r, w) = (Arc::clone(weak), Arc::clone(weak));
        let Some(watch) = IoWatch::new(
            self.base,
            sock.as_raw_fd(),
            Box::new(move |_fd| {
                if let Some(h) = r.upgrade() {
                    on_conn_read(&*h, id);
                }
            }),
            Box::new(move |_fd| {
                if let Some(h) = w.upgrade() {
                    on_conn_write(&*h, id);
                }
            }),
        ) else {
            return;
        };
        let seq = self.next_seq;
        self.next_seq += 1;
        let mut conn = Conn {
            watch: Some(watch),
            sock,
            peer: peer_of(addr),
            state: ConnState::Reading(EvconState::ReadingFirstline),
            req: EvhttpRequest::new_incoming(),
            seq,
            input: Vec::new(),
            out: Vec::new(),
            out_pos: 0,
            armed: [false; 2],
            pump: false,
            home: self.home,
        };
        conn.arm(IO_READ, true);
        self.conns.insert(id, conn);
    }

    // evhttp_connection_free (1221) of a server connection: removed from the table and dropped (Drop for Conn)
    fn free(&mut self, id: ConnId) {
        self.conns.remove(&id);
    }

    // [deviation: rpc_conn.005] one-shot IoWatch READ and WRITE instead of bufferevent enable/disable, see DV-5
    // evhttp_read_cb (1132) on READ readiness; B16 (evhttp_write_buffer 370-388, evhttp_error_cb 1479): while a reply
    // is written, READ stays on for close detection only: bytes are kept unparsed, EOF or an error frees the
    // connection and drops the unwritten output
    fn conn_readable(&mut self, id: ConnId) -> Step {
        let Some(c) = self.conns.get_mut(&id) else {
            return Step::Nothing;
        };
        c.armed[IO_READ] = false;
        // evhttp_read_cb: event_deferred_cb_cancel_(read_more_deferred_cb)
        c.pump = false;
        let (eof, error) = c.fill_input();
        match c.state {
            ConnState::Writing => {
                if eof || error {
                    // evhttp_error_cb -> evhttp_connection_fail_(EOF) -> evhttp_connection_incoming_fail: -1 -> free
                    self.free(id);
                } else {
                    c.arm(IO_READ, true);
                }
                Step::Nothing
            }
            // READ is off while the handler has the request (evhttp_handle_request 3471): nothing fires here
            ConnState::InFlight => Step::Nothing,
            ConnState::Reading(_) => self.process(id, eof || error),
        }
    }

    // the state dispatch of evhttp_read_cb (1132-1160) over the buffered input (B04): evhttp_read_firstline (2274),
    // evhttp_read_header (2296), evhttp_read_body (1047), evhttp_read_trailer (997), ported in rpc_http.rs
    fn process(&mut self, id: ConnId, eof: bool) -> Step {
        let Some(c) = self.conns.get_mut(&id) else {
            return Step::Nothing;
        };
        let ConnState::Reading(mut st) = c.state else {
            return Step::Nothing;
        };
        let act = match st {
            EvconState::ReadingFirstline => {
                evhttp_read_firstline(&mut st, &mut c.req, &mut c.input, &mut c.out)
            }
            EvconState::ReadingHeaders => {
                evhttp_read_header(&mut st, &mut c.req, &mut c.input, &mut c.out)
            }
            EvconState::ReadingBody => evhttp_read_body(&mut st, &mut c.req, &mut c.input),
            EvconState::ReadingTrailer => evhttp_read_trailer(&mut c.req, &mut c.input),
        };
        c.state = ConnState::Reading(st);
        match act {
            ReadAction::More => {
                if eof {
                    // evhttp_error_cb (1479-1508), READING_BODY: an EOF-delimited body ends here
                    if st == EvconState::ReadingBody && !c.req.chunked && c.req.ntoread < 0 {
                        return self.connection_done(id);
                    }
                    // B06: evhttp_connection_fail_(EVREQ_HTTP_EOF) (734) -> incoming_fail returns -1: freed, no reply
                    return self.fail(id, EvhttpRequestError::Eof);
                }
                // B11: a 100 Continue line that evhttp_get_body wrote (evhttp_send_continue 398) goes out now; its
                // write completion only turns WRITE off (evhttp_send_continue_done 392)
                if c.flush_out().is_err() {
                    self.free(id);
                    return Step::Nothing;
                }
                c.arm(IO_WRITE, c.pending_out());
                c.arm(IO_READ, true);
                Step::Nothing
            }
            // evhttp_connection_done (824), incoming branch
            ReadAction::Done => self.connection_done(id),
            // B05: evhttp_connection_fail_ (734)
            ReadAction::Fail(e) => self.fail(id, e),
            // B12: evhttp_get_body (2215) case OTHER: evhttp_send_error(req, 417, NULL)
            ReadAction::SendError(code) => {
                evhttp_send_error(&mut c.req, code, None, &mut c.out);
                self.start_write(id);
                Step::Nothing
            }
            // evhttp_request_free_auto after REQUEST_CANCELED (no chunk callback is set: not reached)
            ReadAction::Canceled => {
                self.free(id);
                Step::Nothing
            }
        }
    }

    // evhttp_connection_fail_ (734) for an incoming connection: reading and writing off, then
    // evhttp_connection_incoming_fail (657): -1 frees the connection without a reply (B06), 0 runs the request
    // callback, evhttp_handle_request, which sends the error page for req->response_code (B05)
    fn fail(&mut self, id: ConnId, error: EvhttpRequestError) -> Step {
        let Some(c) = self.conns.get_mut(&id) else {
            return Step::Nothing;
        };
        c.arm(IO_READ, false);
        c.arm(IO_WRITE, false);
        if evhttp_connection_incoming_fail(&mut c.req, error) == -1 {
            self.free(id);
            return Step::Nothing;
        }
        self.handle_request(id)
    }

    // evhttp_connection_done (824), incoming branch: state EVCON_WRITING, then the request callback
    fn connection_done(&mut self, id: ConnId) -> Step {
        self.handle_request(id)
    }

    // evhttp_handle_request (3465), B13: reading off while the request is handled; a request without a method or URI
    // gets the error page of its response code, a method outside allowed_methods 501 (only now, after the whole body
    // for a method that reads one); otherwise the generic callback runs once the borrow is released
    fn handle_request(&mut self, id: ConnId) -> Step {
        let allowed = self.allowed_methods;
        let Some(c) = self.conns.get_mut(&id) else {
            return Step::Nothing;
        };
        c.arm(IO_READ, false);
        c.state = ConnState::InFlight;
        match evhttp_handle_request(&mut c.req, allowed) {
            HandleRequest::SendError(code) => {
                evhttp_send_error(&mut c.req, code, None, &mut c.out);
                self.start_write(id);
                Step::Nothing
            }
            HandleRequest::Gencb => Step::Dispatch(RequestRef {
                conn: id,
                seq: c.seq,
            }),
        }
    }

    // [deviation: rpc_conn.001] eager write, see DV-1
    // evhttp_write_buffer (370), B15/B16: the reply is in `out`; WRITE on while output is pending, READ on for close
    // detection. DV-1: one write is tried at once (evhttp writes on the next loop turn)
    fn start_write(&mut self, id: ConnId) {
        let Some(c) = self.conns.get_mut(&id) else {
            return;
        };
        c.state = ConnState::Writing;
        if c.flush_out().is_err() {
            self.free(id);
            return;
        }
        if c.pending_out() {
            c.arm(IO_WRITE, true);
            c.arm(IO_READ, true);
        } else {
            self.send_done(id);
        }
    }

    // evhttp_write_cb (807) on WRITE readiness: more of the output; once it is empty the write callback runs:
    // evhttp_send_done after a reply, evhttp_send_continue_done (WRITE off) after a 100 Continue
    fn conn_writable(&mut self, id: ConnId) {
        let Some(c) = self.conns.get_mut(&id) else {
            return;
        };
        c.armed[IO_WRITE] = false;
        if c.flush_out().is_err() {
            // evhttp_error_cb (BEV_EVENT_WRITING|ERROR) -> evhttp_connection_fail_ -> incoming_fail -1 -> free
            self.free(id);
            return;
        }
        if c.pending_out() {
            c.arm(IO_WRITE, true);
            return;
        }
        if c.state == ConnState::Writing {
            self.send_done(id);
        }
    }

    // evhttp_send_done (2767), B17: close when HTTP/1.0 without keep-alive or the request or the reply says
    // `Connection: close`; otherwise evhttp_associate_new_request_with_connection (4286) and evhttp_start_read_ (2735):
    // a fresh request, READING_FIRSTLINE, write off, read on, and buffered bytes parsed on a later loop turn (B14,
    // DV-4: the 0 ms pump timer stands for read_more_deferred_cb), never inside the reply
    fn send_done(&mut self, id: ConnId) {
        let Some(c) = self.conns.get_mut(&id) else {
            return;
        };
        if evhttp_send_done_need_close(&c.req) {
            self.free(id);
            return;
        }
        c.req = EvhttpRequest::new_incoming();
        c.seq = self.next_seq;
        self.next_seq += 1;
        c.state = ConnState::Reading(EvconState::ReadingFirstline);
        c.arm(IO_WRITE, false);
        c.arm(IO_READ, true);
        if !c.input.is_empty() {
            c.pump = true;
            if let Some(t) = self.pump.as_mut() {
                t.start_single_shot(milliseconds(0));
            }
        }
    }

    // evhttp_send_reply (http.c) on the request in flight: head and body into the output, then evhttp_write_buffer
    fn reply(&mut self, req: RequestRef, code: i32, reason: Option<&[u8]>, body: Vec<u8>) {
        let Some(c) = self.conns.get_mut(&req.conn) else {
            return;
        };
        if c.seq != req.seq || c.state != ConnState::InFlight {
            return;
        }
        evhttp_send_reply(&mut c.req, code, reason, body, &mut c.out);
        self.start_write(req.conn);
    }

    // evhttp_deferred_read_cb: the read callback over the buffered input, if the connection still waits for it
    fn pump_one(&mut self, id: ConnId) -> Step {
        let Some(c) = self.conns.get_mut(&id) else {
            return Step::Nothing;
        };
        if !std::mem::take(&mut c.pump) {
            return Step::Nothing;
        }
        self.process(id, false)
    }

    /// Steps 2b-2d of the close flush (design sec. 3): the listener closes (watch first), the pump timer stops,
    /// reading stops on every connection, connections without pending output are freed now; those with pending output
    /// leave the table, their watches dropped, for `CloseFlush::run`. The server is left listener- and
    /// connection-less.
    pub(crate) fn begin_close(&mut self) -> CloseFlush {
        self.listener = None;
        self.pump = None;
        let mut pending = Vec::new();
        for (_, mut c) in std::mem::take(&mut self.conns) {
            c.arm(IO_READ, false);
            c.arm(IO_WRITE, false);
            if c.pending_out() {
                c.watch = None;
                pending.push(c);
            }
        }
        CloseFlush { conns: pending }
    }
}

/// The connections with pending output at session close (design sec. 3 step 2e, DV-3), out of the server: no watch,
/// no server borrow.
pub(crate) struct CloseFlush {
    conns: Vec<Conn>,
}

impl CloseFlush {
    /// Connections still to be flushed.
    pub(crate) fn len(&self) -> usize {
        self.conns.len()
    }

    /// Writes the pending output until every buffer is empty or `deadline` passes (never waiting once all are
    /// empty), on a private, short-lived `mio::Poll` (WRITABLE); one non-blocking write each if the poll cannot be
    /// made. Then every connection is shut down for writing, drained (DV-2) and closed. Session thread only.
    pub(crate) fn run(mut self, deadline: Instant) {
        if let Some(c) = self.conns.first() {
            debug_assert_eq!(
                std::thread::current().id(),
                c.home,
                "the close flush runs on the session thread"
            );
        }
        // what is not written now fails or waits for writability
        let mut live: Vec<usize> = Vec::new();
        for (i, c) in self.conns.iter_mut().enumerate() {
            if c.flush_out().is_ok() && c.pending_out() {
                live.push(i);
            }
        }
        if !live.is_empty() {
            if let Ok(mut poll) = mio::Poll::new() {
                live.retain(|&i| {
                    let fd = self.conns[i].sock.as_raw_fd();
                    poll.registry()
                        .register(
                            &mut mio::unix::SourceFd(&fd),
                            mio::Token(i),
                            mio::Interest::WRITABLE,
                        )
                        .is_ok()
                });
                let mut events = mio::Events::with_capacity(64);
                while !live.is_empty() {
                    let now = Instant::now();
                    if now >= deadline {
                        break;
                    }
                    match poll.poll(&mut events, Some(deadline - now)) {
                        Ok(()) => {}
                        Err(e) if e.kind() == ErrorKind::Interrupted => continue,
                        Err(_) => break,
                    }
                    for ev in events.iter() {
                        let i = ev.token().0;
                        let Some(c) = self.conns.get_mut(i) else {
                            continue;
                        };
                        if c.flush_out().is_err() || !c.pending_out() {
                            let fd = c.sock.as_raw_fd();
                            let _ = poll.registry().deregister(&mut mio::unix::SourceFd(&fd));
                            live.retain(|&j| j != i);
                        }
                    }
                }
                // the poll closes before the sockets do
                drop(poll);
            }
        }
        // Drop for Conn: shutdown(SHUT_WR), drain, close
        self.conns.clear();
    }
}

// ---- callbacks and the host-facing calls (session thread; no server borrow across a call into the host) ----

fn run_step<H: ConnHost>(host: &H, step: Option<Step>) {
    if let Some(Step::Dispatch(req)) = step {
        host.handle_request(req);
    }
}

fn on_accept<H: ConnHost>(host: &H) {
    let weak = host.weak_handle();
    host.with_http(|srv| srv.accept_all(&weak));
}

fn on_conn_read<H: ConnHost>(host: &H, id: ConnId) {
    let step = host.with_http(|srv| srv.conn_readable(id));
    run_step(host, step);
}

fn on_conn_write<H: ConnHost>(host: &H, id: ConnId) {
    host.with_http(|srv| srv.conn_writable(id));
}

// the pump timer: every connection with a scheduled deferred read, each found again by id after a call-out
fn on_pump<H: ConnHost>(host: &H) {
    let ids: Vec<ConnId> = host
        .with_http(|srv| {
            srv.conns
                .iter()
                .filter(|(_, c)| c.pump)
                .map(|(id, _)| *id)
                .collect()
        })
        .unwrap_or_default();
    for id in ids {
        let step = host.with_http(|srv| srv.pump_one(id));
        run_step(host, step);
    }
}

/// evhttp_send_reply on `req`: dropped without a write when the connection is gone or `req` is not its request in
/// flight (B19). Writes at once (DV-1); the next request on the connection is parsed on a later loop turn.
pub(crate) fn reply<H: ConnHost>(
    host: &H,
    req: RequestRef,
    code: i32,
    reason: Option<&[u8]>,
    body: Vec<u8>,
) {
    host.with_http(|srv| srv.reply(req, code, reason, body));
}

/// Runs `f` on the request in flight and its peer (host, port), None when `req` is not in flight any more. `f` must
/// not call back into the host (it runs under the server borrow).
pub(crate) fn with_request<H: ConnHost, R>(
    host: &H,
    req: RequestRef,
    f: impl FnOnce(&mut EvhttpRequest, &(Vec<u8>, u16)) -> R,
) -> Option<R> {
    host.with_http(|srv| {
        let c = srv.conns.get_mut(&req.conn)?;
        (c.seq == req.seq && c.state == ConnState::InFlight).then(|| f(&mut c.req, &c.peer))
    })
    .flatten()
}

// [deviation: rpc_conn.003] session-close flush, 1 s cap, see DV-3
/// The close flush of design sec. 3 (steps 2b-2e) for `Drop for tr_rpc_server` (S4): session thread only, bounded
/// by `deadline` (`Instant::now() + CLOSE_FLUSH_CAP`). The server borrow is released before the bounded write.
pub(crate) fn flush_for_close<H: ConnHost>(host: &H, deadline: Instant) {
    if let Some(flush) = host.with_http(HttpServer::begin_close) {
        flush.run(deadline);
    }
}
