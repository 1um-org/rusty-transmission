// RW-31c W2 (B94, COORD 94) golden tests for the session's peer listener (tr_session::BoundSocket).
// Not translated from upstream; no line format, no ledger row. All tests are G: committed and green on the libevent
// listener event first (D-697), they pass unmodified on the mio-bridge code; see docs/audit/batches/B94/RW-31c-design.md sec. 2.3.
use crate::ev_loop::evcompat::*;
use crate::log::*;
use crate::net::*;
use crate::quark::*;
use crate::session::*;
use crate::sys_net::{sys_accept, CPlain};
use crate::transmission::*;
use crate::utils_ev::evhelpers;
use crate::variant::*;
use std::ffi::c_void;
use std::net::TcpStream;
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

const WAIT: Duration = Duration::from_secs(10);

fn poll(mut f: impl FnMut() -> bool) -> bool {
    let deadline = Instant::now() + WAIT;
    while Instant::now() < deadline {
        if f() {
            return true;
        }
        std::thread::sleep(Duration::from_millis(10));
    }
    f()
}

fn free_port() -> u16 {
    std::net::TcpListener::bind("127.0.0.1:0")
        .unwrap()
        .local_addr()
        .unwrap()
        .port()
}

fn loopback() -> tr_address {
    tr_address::from_string(b"127.0.0.1").unwrap()
}

// ---- BoundSocket on its own lock-enabled base ----

// (listener id, accepted fd) of every callback; the id is the listener's cb_data
static ACCEPTED: Mutex<Vec<(usize, tr_socket_t)>> = Mutex::new(Vec::new());
static NEXT_ID: AtomicUsize = AtomicUsize::new(1);

// the IncomingCallback: accept one connection (as tr_netAccept does) and record it
fn on_incoming(fd: tr_socket_t, cb_data: *mut c_void) {
    let mut ss: libc::sockaddr_storage = CPlain::zeroed();
    let mut len = std::mem::size_of::<libc::sockaddr_storage>() as libc::socklen_t;
    let sock = sys_accept(fd, &mut ss, &mut len);
    ACCEPTED
        .lock()
        .unwrap_or_else(|e| e.into_inner())
        .push((cb_data as usize, sock));
}

fn accepted(id: usize) -> usize {
    ACCEPTED
        .lock()
        .unwrap_or_else(|e| e.into_inner())
        .iter()
        .filter(|(i, s)| *i == id && is_valid_socket(*s))
        .count()
}

fn callbacks(id: usize) -> usize {
    ACCEPTED
        .lock()
        .unwrap_or_else(|e| e.into_inner())
        .iter()
        .filter(|(i, _)| *i == id)
        .count()
}

fn close_accepted(id: usize) {
    let mut all = ACCEPTED.lock().unwrap_or_else(|e| e.into_inner());
    for (_, s) in all.iter().filter(|(i, s)| *i == id && is_valid_socket(*s)) {
        tr_net_close_socket(*s);
    }
    all.retain(|(i, _)| *i != id);
}

struct Base {
    evbase: evhelpers::evbase_unique_ptr,
    finished: Arc<AtomicBool>,
    looper: Option<std::thread::JoinHandle<()>>,
}

impl Base {
    fn new() -> Base {
        crate::utils::tr_lib_init();
        // libevent locking on, as in the daemon, so the listener can be made and dropped while another thread runs the loop
        <dyn crate::session_thread::tr_session_thread>::tr_evthread_init();
        // SAFETY: event_base_new() takes no pointer arguments; the fresh base is owned by nothing else, so the handle takes it over.
        let evbase = unsafe { evhelpers::evbase_unique_ptr::new(event_base_new()) };
        Base {
            evbase,
            finished: Arc::new(AtomicBool::new(false)),
            looper: None,
        }
    }
    fn get(&self) -> *mut event_base {
        self.evbase.get()
    }
    // the event loop on its own thread, until stop()
    fn start_loop(&mut self) {
        let base = self.get() as usize;
        self.finished.store(false, Ordering::SeqCst);
        let finished = self.finished.clone();
        self.looper = Some(std::thread::spawn(move || {
            super::test_fixtures::waitFor__3(
                base as *mut event_base,
                &mut || finished.load(Ordering::SeqCst),
                crate::shim::time::milliseconds(60_000),
            );
        }));
    }
    fn stop_loop(&mut self) {
        self.finished.store(true, Ordering::SeqCst);
        if let Some(t) = self.looper.take() {
            t.join().unwrap();
        }
    }
    // the event loop on this thread for `d`
    fn run_for(&self, d: Duration) {
        super::test_fixtures::waitFor__3(
            self.get(),
            &mut || false,
            crate::shim::time::milliseconds(d.as_millis() as i64),
        );
    }
}

impl Drop for Base {
    fn drop(&mut self) {
        self.stop_loop();
    }
}

fn listen(base: &Base, port: u16) -> (Box<tr_session__BoundSocket>, usize) {
    let id = NEXT_ID.fetch_add(1, Ordering::SeqCst);
    // SAFETY: base is a live event_base that outlives the listener (every test drops the listener first); cb_data is a plain id the callback never dereferences.
    let bs = unsafe {
        tr_session__BoundSocket::new(
            base.get(),
            &loopback(),
            tr_port::from_host(port),
            on_incoming,
            id as *mut c_void,
        )
    };
    (bs, id)
}

fn connect(port: u16) -> std::io::Result<TcpStream> {
    TcpStream::connect(("127.0.0.1", port))
}

// G: one listener stays armed across many incoming connections: 64 connects give 64 callbacks, each accepting one
#[test]
fn rw31c_listener_accepts_a_burst() {
    let mut base = Base::new();
    let port = free_port();
    let (bs, id) = listen(&base, port);
    assert!(is_valid_socket(bs.socket_), "the bind failed");
    base.start_loop();
    let clients: Vec<TcpStream> = (0..64).map(|_| connect(port).unwrap()).collect();
    assert!(
        poll(|| accepted(id) >= 64),
        "accepted {} of 64",
        accepted(id)
    );
    std::thread::sleep(Duration::from_millis(100));
    assert_eq!(callbacks(id), 64, "a callback without a pending connection");
    base.stop_loop();
    drop(bs);
    drop(clients);
    close_accepted(id);
}

// G: a port that cannot be bound gives the inert BoundSocket: no socket, no callback, and its drop is harmless
#[test]
fn rw31c_listener_invalid_socket_is_inert() {
    let base = Base::new();
    let holder = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
    let port = holder.local_addr().unwrap().port();
    let (bs, id) = listen(&base, port);
    assert!(!is_valid_socket(bs.socket_), "bound a port that is in use");
    let _client = connect(port).unwrap(); // reaches `holder`, not the inert listener
    base.run_for(Duration::from_millis(200));
    assert_eq!(callbacks(id), 0);
    drop(bs);
    base.run_for(Duration::from_millis(50));
    assert_eq!(callbacks(id), 0);
}

// G: dropping the listener with a connection pending stops its callbacks (the watch is gone before the socket is closed:
// no callback for the pending connection, none on a later loop round) and closes the socket (a new connect is refused)
#[test]
fn rw31c_listener_drop_stops_callbacks_and_closes() {
    let base = Base::new();
    let port = free_port();
    let (bs, id) = listen(&base, port);
    assert!(is_valid_socket(bs.socket_), "the bind failed");
    let _first = connect(port).unwrap();
    assert!(poll(|| {
        base.run_for(Duration::from_millis(10));
        accepted(id) == 1
    }));
    let _pending = connect(port).unwrap(); // in the backlog, readable, not yet dispatched
    drop(bs);
    base.run_for(Duration::from_millis(300));
    assert_eq!(
        callbacks(id),
        1,
        "a callback after the listener was dropped"
    );
    assert!(connect(port).is_err(), "the listening socket is still open");
    close_accepted(id);
}

// G: the old listener is dropped and a new one bound on the same port while the loop runs on another thread; only the new
// one sees the next connection
#[test]
fn rw31c_listener_rebind_same_port_while_loop_runs() {
    let mut base = Base::new();
    let port = free_port();
    let (old, old_id) = listen(&base, port);
    assert!(is_valid_socket(old.socket_), "the bind failed");
    base.start_loop();
    let _a = connect(port).unwrap();
    assert!(poll(|| accepted(old_id) == 1));
    drop(old);
    let (new, new_id) = listen(&base, port);
    assert!(
        is_valid_socket(new.socket_),
        "the rebind on the same port failed"
    );
    let _b = connect(port).unwrap();
    assert!(poll(|| accepted(new_id) == 1));
    std::thread::sleep(Duration::from_millis(100));
    assert_eq!(callbacks(old_id), 1);
    assert_eq!(callbacks(new_id), 1);
    base.stop_loop();
    drop(new);
    close_accepted(old_id);
    close_accepted(new_id);
}

// ---- the session's own listener ----

fn on_session<T: Send + 'static>(session: usize, f: impl FnOnce() -> T + Send + 'static) -> T {
    let (tx, rx) = std::sync::mpsc::channel::<T>();
    // SAFETY: session is the live test session; the call blocks on rx below until the closure has run.
    unsafe {
        tr_session::run_in_session_thread(
            session as *mut tr_session,
            move || {
                let _ = tx.send(f());
            },
            (),
        )
    };
    rx.recv_timeout(Duration::from_secs(20))
        .expect("session thread did not run the closure")
}

fn incoming_handshakes(session: usize) -> usize {
    on_session(session, move || {
        // SAFETY: session is the live test session and this runs on its thread, which owns the peer manager.
        unsafe {
            (*(*(session as *mut tr_session)).peer_mgr_.ptr_)
                .incoming_handshakes
                .len()
        }
    })
}

// G: a TCP connection to the session's peer port is accepted by the listener and handed to addIncoming (an incoming
// handshake per connection), for many connections in a row
#[test]
fn rw31c_listener_session_hands_connections_to_add_incoming() {
    let _g = crate::shim::gtest::global_state_lock(); // [BUG-69] session init/close change process-global state
    crate::utils::tr_lib_init();
    let dir = std::env::temp_dir().join(format!("rw31c-listener-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    let dir = dir.to_str().unwrap().to_string();
    let port = free_port();
    let mut settings = tr_sessionGetDefaultSettings();
    {
        let map = settings.get_if::<tr_variant__Map>().unwrap();
        map.insert_or_assign(TR_KEY_port_forwarding_enabled, false);
        map.insert_or_assign(TR_KEY_dht_enabled, false);
        map.insert_or_assign(TR_KEY_lpd_enabled, false);
        map.insert_or_assign(TR_KEY_rpc_enabled, false);
        map.insert_or_assign(TR_KEY_message_level, TR_LOG_ERROR.0 as i64);
        map.insert_or_assign(TR_KEY_peer_port_random_on_start, false);
        map.insert_or_assign(TR_KEY_peer_port, port as i64);
        map.insert_or_assign(TR_KEY_bind_address_ipv4, b"127.0.0.1".as_slice());
        map.insert_or_assign(TR_KEY_download_dir, dir.as_bytes());
        map.insert_or_assign(TR_KEY_incomplete_dir, dir.as_bytes());
    }
    let session = tr_sessionInit(dir.as_bytes(), false, &settings);
    let s = session as usize;
    // SAFETY: the session is live until tr_sessionClose below; the listener field is set by init and only read here.
    let bound = unsafe {
        (*session)
            .bound_ipv4_
            .as_ref()
            .map(|b| is_valid_socket(b.socket_))
    };
    let mut clients = Vec::new();
    let mut counts = Vec::new();
    if bound == Some(true) {
        assert_eq!(incoming_handshakes(s), 0);
        for n in 1..=16usize {
            clients.push(connect(port).unwrap());
            let ok = poll(|| incoming_handshakes(s) >= n);
            counts.push((n, ok));
        }
    }
    let total = if bound == Some(true) {
        incoming_handshakes(s)
    } else {
        0
    };
    drop(clients);
    // SAFETY: the session is live; it is closed exactly once.
    unsafe { tr_sessionClose(session, 5) };
    let _ = std::fs::remove_dir_all(&dir);
    assert_eq!(bound, Some(true), "the session did not bind its peer port");
    assert!(
        counts.iter().all(|(_, ok)| *ok),
        "connections not handed to addIncoming: {:?}",
        counts
    );
    assert_eq!(total, 16);
}
