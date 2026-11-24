// RW-31c W3 (B94, COORD 94) tests for tr_peerIo read/write readiness. Not translated from upstream; no line format, no ledger row.
// The tests marked G were committed first and green on the libevent events (D-697); they pass unmodified on the mio-bridge
// io source (except rw31c_peer_io_cross_thread_drop_read_armed_peer_closes, whose arming HK-32b moved to the loop thread). See docs/audit/batches/B94/RW-31c-design.md sec. 3.3.6 and 3.4.
// 2026-11-22 HK-45 (D-647 grant): the 10 goldens' Rec::new() call sites are Rec::owned() (Box::into_raw, lent as &'static, Box::from_raw after the io is gone: a panic leaks instead of freeing); both_ready returns the raw pointer too; no assertion line changed.
// Every io here has no parent bandwidth, so the session's bandwidth pulse never re-arms it: each arming is the test's own.
use super::test_fixtures::*;
use crate::error::tr_error;
use crate::ev_loop::evcompat::{EV_READ, EV_WRITE};
use crate::net::*;
use crate::peer_io::*;
use crate::peer_socket::*;
use crate::session::*;
use crate::shim::gtest::*;
use crate::shim::SharedPtr;
use crate::tr_macros::tr_sha1_digest_t;
use crate::transmission::*;
use crate::*;
use std::ffi::c_void;
use std::io::{ErrorKind, Read, Write};
use std::os::fd::IntoRawFd;
use std::os::unix::net::UnixStream;
use std::sync::atomic::{AtomicBool, AtomicU64, AtomicUsize, Ordering};
use std::sync::{mpsc, Arc, Mutex};
use std::time::{Duration, Instant};

// HK-22: ASan runs scale the wait-for deadlines (never the quiet periods or asserted values)
fn scaled(d: Duration) -> Duration {
    let k = std::env::var("TR_TEST_DEADLINE_SCALE")
        .ok()
        .and_then(|s| s.parse::<u32>().ok())
        .unwrap_or(1)
        .max(1);
    d * k
}

fn wait_until(mut f: impl FnMut() -> bool) -> bool {
    let deadline = Instant::now() + scaled(Duration::from_secs(10));
    while Instant::now() < deadline {
        if f() {
            return true;
        }
        std::thread::sleep(Duration::from_millis(5));
    }
    f()
}

// a period with nothing expected to happen
const QUIET: Duration = Duration::from_millis(300);

// runs `f` on the session thread and returns its result; the caller is not the session thread
fn on_session<T: Send + 'static>(sp: SessionPtr, f: impl FnOnce() -> T + Send + 'static) -> T {
    let (tx, rx) = mpsc::channel::<T>();
    // SAFETY: the session is the live session of the fixture; the call blocks on rx below until the closure has run.
    unsafe {
        tr_session::run_in_session_thread(
            sp.get(),
            move || {
                let _ = tx.send(f());
            },
            (),
        )
    };
    rx.recv_timeout(scaled(Duration::from_secs(20)))
        .expect("session thread did not run the closure")
}

// HK-32b: same body as `rw32_on_loop` in handshake_test.rs (a local copy: moving it to a shared module would change lines of
// handshake_test.rs). Runs `f(args)` on the session (loop) thread and waits for it; a panic of `f` is caught on the loop thread
// (it must not unwind into the extern "C" libevent callback) and resumed on the test thread.
struct RW32Send<T>(T);
// SAFETY: the value is moved to the session thread and used only there while the caller waits; the same holds for the result moved back
unsafe impl<T> Send for RW32Send<T> {}
impl<T> RW32Send<T> {
    fn into_inner(self) -> T {
        self.0
    }
}
fn rw32_on_loop<A: 'static, R: 'static>(
    session: *mut tr_session,
    args: RW32Send<A>,
    f: impl FnOnce(A) -> R + 'static,
) -> R {
    type Outcome<R> = std::thread::Result<R>;
    let (tx, rx) = mpsc::channel::<RW32Send<Outcome<R>>>();
    let f = RW32Send(f);
    // SAFETY: session is the live session of the fixture; the recv below waits for the closure to finish
    // A panic in f must not unwind into the extern "C" libevent callback (abort): catch it here and resume it on the test thread. After a timeout the queued closure may still run later (accepted edge: a 20 s stalled loop already fails the test).
    unsafe {
        tr_session::run_in_session_thread(
            session,
            move || {
                let a = args.into_inner();
                let r =
                    std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| (f.into_inner())(a)));
                let _ = tx.send(RW32Send(r));
            },
            (),
        )
    };
    match rx.recv_timeout(scaled(Duration::from_secs(20))) {
        Ok(r) => match r.into_inner() {
            Ok(v) => v,
            Err(p) => std::panic::resume_unwind(p),
        },
        Err(mpsc::RecvTimeoutError::Timeout) => {
            panic!("HK-32b: the session thread did not run the arming closure")
        }
        Err(mpsc::RecvTimeoutError::Disconnected) => {
            panic!("HK-32b: the arming closure was dropped without running")
        }
    }
}

// an io handle that crosses to and from the session thread; the io itself is touched only there (or as the test states)
struct Held(SharedPtr<tr_peerIo>);
// SAFETY: the handle is only moved between the test thread and the session thread; every deref of the io happens inside an
// on_session closure (or, in the cross-thread tests, where the test says why), as upstream's handshake test does.
unsafe impl Send for Held {}
impl Held {
    #[allow(clippy::mut_from_ref)]
    fn io(&self) -> &mut tr_peerIo {
        // SAFETY: the handle keeps the io alive; callers are on the session thread (see the type note).
        unsafe { &mut *self.0.get() }
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Action {
    Nothing,
    FreeIo,
    DisableWrite,
    Reconnect,
}

// what the io callbacks saw; user_data of the io
struct Rec {
    log: Mutex<Vec<String>>,
    // consume what was read (ReadState::Now) or leave it in the buffer (ReadState::Later)
    consume: AtomicBool,
    reads: AtomicUsize,
    consumed: AtomicUsize,
    action: Mutex<Action>,
    holder: Mutex<Option<Held>>,
    // log every read ("r:<bytes>"); off for the bulk tests
    log_reads: AtomicBool,
}

impl Rec {
    fn new() -> &'static Rec {
        Box::leak(Box::new(Rec {
            log: Mutex::new(Vec::new()),
            consume: AtomicBool::new(true),
            reads: AtomicUsize::new(0),
            consumed: AtomicUsize::new(0),
            action: Mutex::new(Action::Nothing),
            holder: Mutex::new(None),
            log_reads: AtomicBool::new(true),
        }))
    }
    fn log(&self) -> Vec<String> {
        self.log.lock().unwrap_or_else(|e| e.into_inner()).clone()
    }
    fn push(&self, s: String) {
        self.log.lock().unwrap_or_else(|e| e.into_inner()).push(s);
    }
    fn ud(&'static self) -> *mut c_void {
        self as *const Rec as *mut c_void
    }
    fn set_action(&self, a: Action) {
        *self.action.lock().unwrap_or_else(|e| e.into_inner()) = a;
    }
}

fn can_read(io: *mut tr_peerIo, ud: *mut c_void, _piece: &mut usize) -> ReadState {
    // SAFETY: ud is the leaked Rec of the test; io is the live io that calls back (can_read_wrapper holds a reference).
    let (rec, io_ref) = unsafe { (&*(ud as *const Rec), &mut *io) };
    rec.reads.fetch_add(1, Ordering::SeqCst);
    let consume = rec.consume.load(Ordering::SeqCst);
    if consume {
        let mut buf = vec![0u8; io_ref.read_buffer_size()];
        io_ref.read_bytes(&mut buf);
        rec.consumed.fetch_add(buf.len(), Ordering::SeqCst);
        if rec.log_reads.load(Ordering::SeqCst) {
            rec.push(format!("r:{}", String::from_utf8_lossy(&buf)));
        }
    }
    let action = std::mem::replace(
        &mut *rec.action.lock().unwrap_or_else(|e| e.into_inner()),
        Action::Nothing,
    );
    match action {
        Action::Nothing => {}
        // the last reference goes here; can_read_wrapper's keep_alive (or, after W3, the io closure) still holds one
        Action::FreeIo => drop(rec.holder.lock().unwrap_or_else(|e| e.into_inner()).take()),
        Action::DisableWrite => io_ref.set_enabled(TR_UP, false),
        Action::Reconnect => {
            let ok = io_ref.reconnect();
            rec.push(format!("reconnect:{ok}"));
        }
    }
    if consume {
        ReadState::Now
    } else {
        ReadState::Later
    }
}

fn did_write(_io: *mut tr_peerIo, n: usize, _is_piece_data: bool, ud: *mut c_void) {
    // SAFETY: ud is the leaked Rec of the test.
    let rec = unsafe { &*(ud as *const Rec) };
    rec.push(format!("w:{n}"));
}

fn got_error(_io: *mut tr_peerIo, error: &tr_error, ud: *mut c_void) {
    // SAFETY: ud is the leaked Rec of the test.
    let rec = unsafe { &*(ud as *const Rec) };
    rec.push(format!("e:{}", error.code()));
}

fn addr() -> tr_socket_address {
    tr_socket_address::from_string(b"127.0.0.1:51413").unwrap()
}

fn pair() -> (UnixStream, UnixStream) {
    let (ours, peer) = UnixStream::pair().unwrap();
    ours.set_nonblocking(true).unwrap();
    peer.set_nonblocking(true).unwrap();
    (ours, peer)
}

// on the session thread: an incoming io on `fd` with the test callbacks
fn make_io(session: *mut tr_session, fd: i32, rec: &'static Rec) -> Held {
    // SAFETY: session is the live session (callers are on its thread); the fd is handed over to the io.
    let socket = unsafe { tr_peer_socket::new__2(&*session, &addr(), fd) };
    let io = tr_peerIo::new_incoming(session, None, socket);
    EXPECT_FALSE!(io.is_null());
    let held = Held(io);
    held.io()
        .set_callbacks(Some(can_read), Some(did_write), Some(got_error), rec.ud());
    held
}

fn pending(sp: SessionPtr, held: &Arc<Mutex<Option<Held>>>) -> i16 {
    let h = held.clone();
    on_session(sp, move || {
        h.lock()
            .unwrap()
            .as_ref()
            .map_or(0, |h| h.io().pending_events())
    })
}

fn drop_on_session(sp: SessionPtr, held: Held) {
    on_session(sp, move || drop(held));
}

// read from the peer end until `n` bytes have come or the deadline passed
fn peer_read(peer: &mut UnixStream, n: usize) -> Vec<u8> {
    let mut got = Vec::new();
    let mut buf = [0u8; 4096];
    wait_until(|| {
        match peer.read(&mut buf) {
            Ok(k) => got.extend_from_slice(&buf[..k]),
            Err(e) if e.kind() == ErrorKind::WouldBlock => {}
            Err(_) => return true,
        }
        got.len() >= n
    });
    got
}

// true once the peer end sees end of file (the io closed its socket)
fn peer_sees_eof(peer: &mut UnixStream) -> bool {
    let mut buf = [0u8; 64];
    wait_until(|| matches!(peer.read(&mut buf), Ok(0)))
}

// write all of `data` from the peer end (non-blocking), as fast as the io reads it
fn peer_write_all(peer: &mut UnixStream, data: &[u8]) -> bool {
    let mut off = 0;
    wait_until(|| {
        while off < data.len() {
            match peer.write(&data[off..]) {
                Ok(k) => off += k,
                Err(e) if e.kind() == ErrorKind::WouldBlock => return false,
                Err(_) => return true,
            }
        }
        true
    }) && off == data.len()
}

// ---- goldens (G) ----

// G: a read callback disarms READ; with the input buffer full (RcvBuf) the callback reads nothing and does not re-arm, so
// no callback comes until READ is enabled again, and then the rest of the data is reported (level behaviour)
TEST_F!(
    SessionTest,
    rw31c_peer_io_read_is_one_shot_until_reenabled,
    |this| {
        let sp = SessionPtr::new(this.session_);
        let p = Box::into_raw(Rec::owned());
        // SAFETY: p is freed (Box::from_raw) below, after the io that calls back into it is gone; a panic before that leaks the Rec instead of freeing storage a callback can still reach
        let rec: &'static Rec = unsafe { &*p };
        rec.consume.store(false, Ordering::SeqCst);
        rec.log_reads.store(false, Ordering::SeqCst);
        let (ours, mut peer) = pair();
        let fd = ours.into_raw_fd();
        let held = Arc::new(Mutex::new(Some(on_session(sp, move || {
            make_io(sp.get(), fd, rec)
        }))));
        let h = held.clone();
        on_session(sp, move || {
            h.lock()
                .unwrap()
                .as_ref()
                .unwrap()
                .io()
                .set_enabled(TR_DOWN, true)
        });
        const TOTAL: usize = 300 * 1024;
        const RCV_BUF: usize = 256 * 1024;
        let data = vec![b'a'; TOTAL];
        let writer = std::thread::spawn(move || {
            let ok = peer_write_all(&mut peer, &data);
            (ok, peer)
        });
        let size = |held: &Arc<Mutex<Option<Held>>>| {
            let h = held.clone();
            on_session(sp, move || {
                h.lock().unwrap().as_ref().unwrap().io().read_buffer_size()
            })
        };
        EXPECT_TRUE!(wait_until(
            || size(&held) == RCV_BUF && pending(sp, &held) & EV_READ as i16 == 0
        ));
        let reads = rec.reads.load(Ordering::SeqCst);
        std::thread::sleep(QUIET);
        // no callback re-armed READ: nothing more was read, and can_read was not called again
        EXPECT_EQ!(RCV_BUF, size(&held));
        EXPECT_EQ!(0, pending(sp, &held) & EV_READ as i16);
        EXPECT_EQ!(reads, rec.reads.load(Ordering::SeqCst));
        // empty the buffer and enable READ again: the data still in the socket is reported
        let h = held.clone();
        on_session(sp, move || {
            let g = h.lock().unwrap();
            let io = g.as_ref().unwrap().io();
            rec.consume.store(true, Ordering::SeqCst);
            let n = io.read_buffer_size();
            io.read_buffer_discard(n);
            io.set_enabled(TR_DOWN, true);
        });
        let (ok, peer) = writer.join().unwrap();
        EXPECT_TRUE!(ok);
        EXPECT_TRUE!(wait_until(
            || rec.consumed.load(Ordering::SeqCst) == TOTAL - RCV_BUF
        ));
        drop_on_session(sp, held.lock().unwrap().take().unwrap());
        drop(peer);
        // SAFETY: p is from Box::into_raw above; the io that called back into it is gone
        drop(unsafe { Box::from_raw(p) });
    }
);

// G: a write callback disarms WRITE; bytes queued later (below the flush timer's 128-byte floor) are not written until
// WRITE is enabled again
TEST_F!(
    SessionTest,
    rw31c_peer_io_write_is_one_shot_until_reenabled,
    |this| {
        let sp = SessionPtr::new(this.session_);
        let p = Box::into_raw(Rec::owned());
        // SAFETY: p is freed (Box::from_raw) below, after the io that calls back into it is gone; a panic before that leaks the Rec instead of freeing storage a callback can still reach
        let rec: &'static Rec = unsafe { &*p };
        let (ours, mut peer) = pair();
        let fd = ours.into_raw_fd();
        let held = Arc::new(Mutex::new(Some(on_session(sp, move || {
            make_io(sp.get(), fd, rec)
        }))));
        let h = held.clone();
        on_session(sp, move || {
            h.lock()
                .unwrap()
                .as_ref()
                .unwrap()
                .io()
                .write_bytes(&[b'1'; 10], false)
        });
        std::thread::sleep(QUIET);
        EXPECT_EQ!(Vec::<String>::new(), rec.log());
        let h = held.clone();
        on_session(sp, move || {
            h.lock()
                .unwrap()
                .as_ref()
                .unwrap()
                .io()
                .set_enabled(TR_UP, true)
        });
        EXPECT_TRUE!(wait_until(|| rec.log().len() == 1));
        EXPECT_EQ!(vec!["w:10".to_string()], rec.log());
        EXPECT_TRUE!(wait_until(|| pending(sp, &held) & EV_WRITE as i16 == 0));
        let h = held.clone();
        on_session(sp, move || {
            h.lock()
                .unwrap()
                .as_ref()
                .unwrap()
                .io()
                .write_bytes(&[b'2'; 10], false)
        });
        std::thread::sleep(QUIET);
        EXPECT_EQ!(vec!["w:10".to_string()], rec.log());
        let h = held.clone();
        on_session(sp, move || {
            h.lock()
                .unwrap()
                .as_ref()
                .unwrap()
                .io()
                .set_enabled(TR_UP, true)
        });
        EXPECT_TRUE!(wait_until(|| rec.log().len() == 2));
        EXPECT_EQ!(vec!["w:10".to_string(), "w:10".to_string()], rec.log());
        let got = peer_read(&mut peer, 20);
        EXPECT_EQ!([[b'1'; 10], [b'2'; 10]].concat(), got);
        drop_on_session(sp, held.lock().unwrap().take().unwrap());
        // SAFETY: p is from Box::into_raw above; the io that called back into it is gone
        drop(unsafe { Box::from_raw(p) });
    }
);

// both directions ready in one round, armed in the order given; returns the callback log
fn both_ready(
    sp: SessionPtr,
    first: tr_direction,
    action: Action,
) -> (Vec<String>, &'static Rec, *mut Rec, UnixStream) {
    let p = Box::into_raw(Rec::owned());
    // SAFETY: the caller frees p (Box::from_raw) after the io it parked in rec.holder is gone; a panic before that leaks the Rec instead of freeing storage a callback can still reach
    let rec: &'static Rec = unsafe { &*p };
    rec.set_action(action);
    let (ours, mut peer) = pair();
    peer.write_all(b"x").unwrap();
    let fd = ours.into_raw_fd();
    let second = if first == TR_UP { TR_DOWN } else { TR_UP };
    on_session(sp, move || {
        let held = make_io(sp.get(), fd, rec);
        // 10 bytes: below the flush timer's floor, so only the write callback sends them
        held.io().write_bytes(&[b'o'; 10], false);
        held.io().set_enabled(first, true);
        held.io().set_enabled(second, true);
        *rec.holder.lock().unwrap() = Some(held);
    });
    let expect = if action == Action::Nothing { 2 } else { 1 };
    EXPECT_TRUE!(wait_until(|| rec.log().len() >= expect));
    std::thread::sleep(QUIET);
    (rec.log(), rec, p, peer)
}

// G: with both directions ready in one round, the direction armed later runs first (libevent evmap: a newly added event
// goes to the head of the fd's list, evmap.c:346, and the list is activated in order, evmap.c:434)
TEST_F!(
    SessionTest,
    rw31c_peer_io_both_ready_later_armed_runs_first,
    |this| {
        let sp = SessionPtr::new(this.session_);
        let (log, rec, p, _peer) = both_ready(sp, TR_DOWN, Action::Nothing);
        EXPECT_EQ!(vec!["w:10".to_string(), "r:x".to_string()], log);
        let held = rec.holder.lock().unwrap().take().unwrap();
        drop_on_session(sp, held);
        // SAFETY: p is from Box::into_raw above; the io that called back into it is gone
        drop(unsafe { Box::from_raw(p) });
        let (log, rec, p, _peer) = both_ready(sp, TR_UP, Action::Nothing);
        EXPECT_EQ!(vec!["r:x".to_string(), "w:10".to_string()], log);
        let held = rec.holder.lock().unwrap().take().unwrap();
        drop_on_session(sp, held);
        // SAFETY: p is from Box::into_raw above; the io that called back into it is gone
        drop(unsafe { Box::from_raw(p) });
    }
);

// G: the read callback frees the io while its write direction is ready in the same round: the write callback does not
// run and nothing touches the freed io (ASan)
TEST_F!(
    SessionTest,
    rw31c_peer_io_freed_in_read_cb_skips_write_cb,
    |this| {
        let sp = SessionPtr::new(this.session_);
        let (log, rec, p, mut peer) = both_ready(sp, TR_UP, Action::FreeIo);
        EXPECT_EQ!(vec!["r:x".to_string()], log);
        EXPECT_TRUE!(rec.holder.lock().unwrap().is_none());
        // the io closed its socket in its destructor
        EXPECT_TRUE!(peer_sees_eof(&mut peer));
        // a failed EXPECT above must not free the io off the session thread inside the Rec's drop
        let leftover = rec.holder.lock().unwrap().take();
        if let Some(h) = leftover {
            drop_on_session(sp, h);
        }
        // SAFETY: p is from Box::into_raw above; the io that called back into it is gone
        drop(unsafe { Box::from_raw(p) });
    }
);

// G: the read callback disables WRITE while the write direction is ready in the same round: the write callback does not run
TEST_F!(
    SessionTest,
    rw31c_peer_io_write_disabled_in_read_cb_does_not_fire,
    |this| {
        let sp = SessionPtr::new(this.session_);
        let (log, rec, p, mut peer) = both_ready(sp, TR_UP, Action::DisableWrite);
        EXPECT_EQ!(vec!["r:x".to_string()], log);
        let held = rec.holder.lock().unwrap().take().unwrap();
        let h = Arc::new(Mutex::new(Some(held)));
        EXPECT_EQ!(0, pending(sp, &h) & EV_WRITE as i16);
        // the 10 bytes were not sent
        EXPECT_EQ!(Vec::<u8>::new(), {
            let mut buf = [0u8; 64];
            match peer.read(&mut buf) {
                Ok(k) => buf[..k].to_vec(),
                Err(_) => Vec::new(),
            }
        });
        drop_on_session(sp, h.lock().unwrap().take().unwrap());
        // SAFETY: p is from Box::into_raw above; the io that called back into it is gone
        drop(unsafe { Box::from_raw(p) });
    }
);

fn accept_within(listener: &std::net::TcpListener) -> Option<std::net::TcpStream> {
    listener.set_nonblocking(true).unwrap();
    let mut got = None;
    wait_until(|| {
        if let Ok((s, _)) = listener.accept() {
            got = Some(s);
        }
        got.is_some()
    });
    got
}

// G: the read callback reconnects the io (handshake.rs does so on a failed encrypted handshake): the rest of the old
// socket's round is dropped, the new socket gets the pending events again and its data is reported
TEST_F!(
    SessionTest,
    rw31c_peer_io_reconnect_inside_read_cb,
    |this| {
        let sp = SessionPtr::new(this.session_);
        let p = Box::into_raw(Rec::owned());
        // SAFETY: p is freed (Box::from_raw) below, after the io that calls back into it is gone; a panic before that leaks the Rec instead of freeing storage a callback can still reach
        let rec: &'static Rec = unsafe { &*p };
        let listener = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
        let port = listener.local_addr().unwrap().port();
        let held = on_session(sp, move || {
            let sa =
                tr_socket_address::from_string(format!("127.0.0.1:{port}").as_bytes()).unwrap();
            let hash = tr_sha1_digest_t::default();
            // SAFETY: `sp.get()` is the live session of the fixture (moved unsafe: the callee became `unsafe fn`, RS-18)
            let io = unsafe { tr_peerIo::new_outgoing(sp.get(), None, &sa, &hash, false, false) };
            EXPECT_FALSE!(io.is_null());
            let held = Held(io);
            held.io()
                .set_callbacks(Some(can_read), Some(did_write), Some(got_error), rec.ud());
            held
        });
        let mut conn1 = accept_within(&listener).expect("first connection");
        conn1.write_all(b"x").unwrap();
        rec.set_action(Action::Reconnect);
        let held = Arc::new(Mutex::new(Some(held)));
        let h = held.clone();
        on_session(sp, move || {
            let g = h.lock().unwrap();
            let io = g.as_ref().unwrap().io();
            // 10 bytes queued for the old socket; close() in reconnect drops them
            io.write_bytes(&[b'o'; 10], false);
            io.set_enabled(TR_UP, true);
            io.set_enabled(TR_DOWN, true);
        });
        let mut conn2 = accept_within(&listener).expect("second connection");
        EXPECT_TRUE!(wait_until(|| rec.log().len() >= 2));
        conn2.write_all(b"y").unwrap();
        EXPECT_TRUE!(wait_until(|| rec.log().len() >= 3));
        std::thread::sleep(QUIET);
        EXPECT_EQ!(
            vec![
                "r:x".to_string(),
                "reconnect:true".to_string(),
                "r:y".to_string()
            ],
            rec.log()
        );
        // the old socket was closed
        conn1
            .set_read_timeout(Some(scaled(Duration::from_secs(10))))
            .unwrap();
        let mut buf = [0u8; 16];
        EXPECT_EQ!(0, conn1.read(&mut buf).unwrap_or(usize::MAX));
        drop_on_session(sp, held.lock().unwrap().take().unwrap());
        // SAFETY: p is from Box::into_raw above; the io that called back into it is gone
        drop(unsafe { Box::from_raw(p) });
    }
);

// G: an io dropped with READ armed and its fd number reused at once by a new io: only the new io is called back
TEST_F!(
    SessionTest,
    rw31c_peer_io_fd_number_reused_after_close,
    |this| {
        let sp = SessionPtr::new(this.session_);
        let (pa, pb) = (Box::into_raw(Rec::owned()), Box::into_raw(Rec::owned()));
        // SAFETY: both are freed (Box::from_raw) below, after the ios that call back into them are gone; a panic before that leaks them instead of freeing storage a callback can still reach
        let (rec_a, rec_b): (&'static Rec, &'static Rec) = unsafe { (&*pa, &*pb) };
        let (ours_a, mut peer_a) = pair();
        peer_a.write_all(b"a").unwrap();
        let fd_a = ours_a.into_raw_fd();
        let (held_b, mut peer_b, same_fd) = on_session(sp, move || {
            let a = make_io(sp.get(), fd_a, rec_a);
            a.io().set_enabled(TR_DOWN, true);
            drop(a);
            let (ours_b, peer_b) = pair();
            let fd_b = ours_b.into_raw_fd();
            let b = make_io(sp.get(), fd_b, rec_b);
            b.io().set_enabled(TR_DOWN, true);
            (b, peer_b, fd_b == fd_a)
        });
        // the number is normally reused (lowest free descriptor); a parallel test may have taken it, which only weakens the case
        let _ = same_fd;
        peer_b.write_all(b"b").unwrap();
        EXPECT_TRUE!(wait_until(|| rec_b.log().len() == 1));
        std::thread::sleep(QUIET);
        EXPECT_EQ!(vec!["r:b".to_string()], rec_b.log());
        EXPECT_EQ!(Vec::<String>::new(), rec_a.log());
        EXPECT_TRUE!(peer_sees_eof(&mut peer_a));
        drop_on_session(sp, held_b);
        drop(peer_b);
        // SAFETY: pa and pb are from Box::into_raw above; the ios that called back into them are gone
        drop(unsafe { (Box::from_raw(pa), Box::from_raw(pb)) });
    }
);

// G: 100 ios ready at once (more than the poll's initial 32 events): all are served
TEST_F!(
    SessionTest,
    rw31c_peer_io_more_ready_than_initial_nevent,
    |this| {
        let sp = SessionPtr::new(this.session_);
        const N: usize = 100;
        let p = Box::into_raw(Rec::owned());
        // SAFETY: p is freed (Box::from_raw) below, after the io that calls back into it is gone; a panic before that leaks the Rec instead of freeing storage a callback can still reach
        let rec: &'static Rec = unsafe { &*p };
        let mut peers = Vec::new();
        let mut fds = Vec::new();
        for _ in 0..N {
            let (ours, mut peer) = pair();
            peer.write_all(b"x").unwrap();
            fds.push(ours.into_raw_fd());
            peers.push(peer);
        }
        let helds = on_session(sp, move || {
            let helds: Vec<Held> = fds
                .into_iter()
                .map(|fd| make_io(sp.get(), fd, rec))
                .collect();
            for h in &helds {
                h.io().set_enabled(TR_DOWN, true);
            }
            helds
        });
        EXPECT_TRUE!(wait_until(|| rec.log().len() == N));
        std::thread::sleep(QUIET);
        EXPECT_EQ!(vec!["r:x".to_string(); N], rec.log());
        on_session(sp, move || drop(helds));
        drop(peers);
        // SAFETY: p is from Box::into_raw above; the io that called back into it is gone
        drop(unsafe { Box::from_raw(p) });
    }
);

fn set_linger_zero(fd: i32) {
    let l = libc::linger {
        l_onoff: 1,
        l_linger: 0,
    };
    // SAFETY: fd is a live socket of the caller; the option value is a plain struct that outlives the call.
    let rc = unsafe {
        libc::setsockopt(
            fd,
            libc::SOL_SOCKET,
            libc::SO_LINGER,
            &l as *const libc::linger as *const c_void,
            std::mem::size_of::<libc::linger>() as libc::socklen_t,
        )
    };
    assert_eq!(0, rc);
}

// on the session thread: an io on an already connected or connecting TCP fd, 10 bytes queued, only WRITE armed
fn write_only_io(sp: SessionPtr, fd: i32, rec: &'static Rec) -> Held {
    on_session(sp, move || {
        let held = make_io(sp.get(), fd, rec);
        held.io().write_bytes(&[b'o'; 10], false);
        held.io().set_enabled(TR_UP, true);
        held
    })
}

// G (r2, sec. 3.1 step 1): an io with only WRITE armed sees (a) a reset connection and (b) a refused connect through its
// write callback, which reports the error through the usual try_write path
TEST_F!(
    SessionTest,
    rw31c_peer_io_write_only_armed_sees_reset_and_refused_connect,
    |this| {
        use std::os::fd::AsRawFd;
        let sp = SessionPtr::new(this.session_);
        // (a) reset: the peer closes with SO_LINGER 0 (RST) before WRITE is armed
        let listener = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
        let client = std::net::TcpStream::connect(listener.local_addr().unwrap()).unwrap();
        let server = accept_within(&listener).expect("accepted");
        server.set_nonblocking(true).unwrap();
        set_linger_zero(client.as_raw_fd());
        drop(client);
        std::thread::sleep(Duration::from_millis(100));
        let pa = Box::into_raw(Rec::owned());
        // SAFETY: pa is freed (Box::from_raw) below, after the io that calls back into it is gone; a panic before that leaks the Rec instead of freeing storage a callback can still reach
        let rec_a: &'static Rec = unsafe { &*pa };
        let held_a = write_only_io(sp, server.into_raw_fd(), rec_a);
        EXPECT_TRUE!(wait_until(|| rec_a
            .log()
            .iter()
            .any(|s| s.starts_with("e:"))));
        let log_a = rec_a.log();
        EXPECT_TRUE!(log_a.iter().all(|s| s.starts_with("e:")));
        EXPECT_TRUE!(
            log_a
                .iter()
                .any(|s| s == &format!("e:{}", libc::ECONNRESET)
                    || s == &format!("e:{}", libc::EPIPE))
        );
        drop_on_session(sp, held_a);
        // SAFETY: pa is from Box::into_raw above; the io that called back into it is gone
        drop(unsafe { Box::from_raw(pa) });
        // (b) refused: a non-blocking connect to a closed local port, still in progress when WRITE is armed
        let closed_port = std::net::TcpListener::bind("127.0.0.1:0")
            .unwrap()
            .local_addr()
            .unwrap()
            .port();
        // SAFETY: plain socket calls on a descriptor this test owns; the address is a local sockaddr_in that outlives the call.
        let fd = unsafe {
            let fd = libc::socket(libc::AF_INET, libc::SOCK_STREAM | libc::SOCK_NONBLOCK, 0);
            assert!(fd >= 0);
            let sin = libc::sockaddr_in {
                sin_family: libc::AF_INET as libc::sa_family_t,
                sin_port: closed_port.to_be(),
                sin_addr: libc::in_addr {
                    s_addr: u32::from_be_bytes([127, 0, 0, 1]).to_be(),
                },
                sin_zero: [0; 8],
            };
            let rc = libc::connect(
                fd,
                &sin as *const libc::sockaddr_in as *const libc::sockaddr,
                std::mem::size_of::<libc::sockaddr_in>() as libc::socklen_t,
            );
            let err = std::io::Error::last_os_error().raw_os_error();
            assert!(
                rc == -1 && err == Some(libc::EINPROGRESS),
                "connect: rc {rc} errno {err:?}"
            );
            fd
        };
        let pb = Box::into_raw(Rec::owned());
        // SAFETY: pb is freed (Box::from_raw) below, after the io that calls back into it is gone; a panic before that leaks the Rec instead of freeing storage a callback can still reach
        let rec_b: &'static Rec = unsafe { &*pb };
        let held_b = write_only_io(sp, fd, rec_b);
        EXPECT_TRUE!(wait_until(|| rec_b
            .log()
            .iter()
            .any(|s| s.starts_with("e:"))));
        let log_b = rec_b.log();
        EXPECT_TRUE!(log_b.iter().all(|s| s.starts_with("e:")));
        EXPECT_TRUE!(log_b.contains(&format!("e:{}", libc::ECONNREFUSED)));
        drop_on_session(sp, held_b);
        // SAFETY: pb is from Box::into_raw above; the io that called back into it is gone
        drop(unsafe { Box::from_raw(pb) });
    }
);

// aborts the process (a test hang has no result line) when an iteration makes no progress for 10 s (scaled)
struct Watchdog {
    beat: Arc<AtomicU64>,
    done: Arc<AtomicBool>,
    t0: Instant,
    thread: Option<std::thread::JoinHandle<()>>,
}
impl Watchdog {
    fn new(what: &'static str) -> Watchdog {
        let beat = Arc::new(AtomicU64::new(0));
        let done = Arc::new(AtomicBool::new(false));
        let t0 = Instant::now();
        let (b, d) = (beat.clone(), done.clone());
        let limit = scaled(Duration::from_secs(10)).as_millis() as u64;
        let thread = std::thread::spawn(move || {
            while !d.load(Ordering::SeqCst) {
                std::thread::sleep(Duration::from_millis(50));
                let now = t0.elapsed().as_millis() as u64;
                if now.saturating_sub(b.load(Ordering::SeqCst)) > limit {
                    eprintln!(
                        "{what}: an iteration made no progress for {limit} ms; aborting (hang)"
                    );
                    std::process::abort();
                }
            }
        });
        Watchdog {
            beat,
            done,
            t0,
            thread: Some(thread),
        }
    }
    fn beat(&self) {
        self.beat
            .store(self.t0.elapsed().as_millis() as u64, Ordering::SeqCst);
    }
}
impl Drop for Watchdog {
    fn drop(&mut self) {
        self.done.store(true, Ordering::SeqCst);
        if let Some(t) = self.thread.take() {
            let _ = t.join();
        }
    }
}

// G (r3, sec. 3.3.6): the handshake_test shape. An io made on the test thread with its callbacks cleared and READ armed; the
// test closes the peer end and at once drops the io on the test thread while the session loop runs. 1000 iterations under
// a watchdog. On the libevent code event_free waits for a running callback; the data race of UB-peer_io-002 is not a memory
// error, so this stays green there and pins only "no deadlock, no use after free" (ASan, in the Linux container).
TEST_F!(
    SessionTest,
    rw31c_peer_io_cross_thread_drop_read_armed_peer_closes,
    |this| {
        let session = this.session_;
        let dog = Watchdog::new("rw31c_peer_io_cross_thread_drop_read_armed_peer_closes");
        for _ in 0..1000 {
            dog.beat();
            let (ours, peer) = pair();
            // SAFETY: session is the live session of the fixture; the fd is handed over to the io (as handshake_test does).
            let socket = unsafe { tr_peer_socket::new__2(&*session, &addr(), ours.into_raw_fd()) };
            let io = tr_peerIo::new_incoming(session, None, socket);
            // HK-32b: the io is armed on the loop thread (the test thread only made and will drop it, which is the point of the test).
            let io_ptr = RW32Send(io.get());
            rw32_on_loop(session, io_ptr, |io_ptr| {
                // SAFETY: the test thread holds `io` and waits in rw32_on_loop, so the object is alive.
                let io_ref = unsafe { &mut *io_ptr };
                io_ref.clear_callbacks();
                io_ref.set_enabled(TR_DOWN, true);
            });
            drop(peer);
            drop(io);
        }
        dog.beat();
    }
);

// ---- new code only (W3) ----

// a Rec the test owns (the goldens used the leaking Rec::new until HK-45): freed by the test once no callback can reach it
impl Rec {
    fn owned() -> Box<Rec> {
        Box::new(Rec {
            log: Mutex::new(Vec::new()),
            consume: AtomicBool::new(true),
            reads: AtomicUsize::new(0),
            consumed: AtomicUsize::new(0),
            action: Mutex::new(Action::Nothing),
            holder: Mutex::new(None),
            log_reads: AtomicBool::new(true),
        })
    }
    fn ud_owned(&self) -> *mut c_void {
        self as *const Rec as *mut c_void
    }
}

// a weak handle polled by a helper thread, which only reads the atomic strong count (as peer_io.rs's AssertSend does)
struct SendWeak(crate::shim::WeakPtr<tr_peerIo>);
// SAFETY: WeakPtr::expired reads the atomic strong count of the Arc; the helper never upgrades or derefs the io.
unsafe impl Send for SendWeak {}

// the io closure counters of the session (loop) thread: [failed upgrade, last reference dropped in the closure]
fn branches(sp: SessionPtr) -> [usize; 2] {
    on_session(sp, tr_peerIo::rw31c_io_closure_branches_for_test)
}

// made and dropped on the test thread, armed on the loop thread (HK-32b): an incoming io on a fresh socketpair with the test callbacks set and READ
// armed; the bridge pause hook is set once per test (first io); the peer end has one byte written, so READ fires
fn armed_io_with_callbacks(
    session: *mut tr_session,
    rec: &Rec,
    bridge: &mut Option<Arc<crate::timer_ev::Bridge>>,
    install_hook: &dyn Fn(&crate::timer_ev::Bridge),
) -> (SharedPtr<tr_peerIo>, UnixStream) {
    let (ours, mut peer) = pair();
    // SAFETY: session is the live session of the fixture; the fd is handed over to the io (as handshake_test does).
    let socket = unsafe { tr_peer_socket::new__2(&*session, &addr(), ours.into_raw_fd()) };
    let io = tr_peerIo::new_incoming(session, None, socket);
    // HK-32b: the io is armed on the loop thread (rw32_on_loop). The io, the bridge slot and the hook outlive the call, which
    // waits for the closure; the hook's lifetime is erased only to move it into the 'static closure.
    let ud = RW32Send(rec.ud_owned());
    let io_ptr = RW32Send(io.get());
    let bridge_ptr = RW32Send(bridge as *mut Option<Arc<crate::timer_ev::Bridge>>);
    // SAFETY: see above; the pointer is used only inside the call below, which waits for the closure to finish (except after a timeout: the accepted edge of rw32_on_loop).
    let hook = RW32Send(unsafe {
        std::mem::transmute::<
            &dyn Fn(&crate::timer_ev::Bridge),
            &'static dyn Fn(&crate::timer_ev::Bridge),
        >(install_hook)
    });
    rw32_on_loop(
        session,
        RW32Send((io_ptr, ud, bridge_ptr, hook)),
        move |args| {
            let (io_ptr, ud, bridge_ptr, hook) = args;
            let (io_ptr, bridge_ptr) = (io_ptr.into_inner(), bridge_ptr.into_inner());
            // SAFETY: io keeps the object alive (the test thread holds it and waits, except after a timeout: the accepted edge of rw32_on_loop); bridge points to the caller's slot, used by the loop thread only while the caller waits (same exception).
            let (io_ref, bridge) = unsafe { (&mut *io_ptr, &mut *bridge_ptr) };
            io_ref.set_callbacks(
                Some(can_read),
                Some(did_write),
                Some(got_error),
                ud.into_inner(),
            );
            if bridge.is_none() {
                let b = io_ref
                    .io_watch_for_test()
                    .expect("a TCP io has a bridge io source")
                    .bridge_for_test()
                    .clone();
                (hook.into_inner())(&b);
                *bridge = Some(b);
            }
            io_ref.set_enabled(TR_DOWN, true);
        },
    );
    peer.write_all(b"x").unwrap();
    (io, peer)
}

// new code only (r3/r4, sec. 3.3.6; the libevent code deadlocks in this shape, sec. 3.3.2): as the cross-thread golden, but
// the callbacks stay set, so a closure that got a strong reference takes the session lock in can_read_wrapper. The bridge
// pause hook signals when dispatch ENTERS the running window of the read closure, and the test acts only after that signal.
// Even iterations drop the io at once (the closure's upgrade fails and it returns; the drop waits for it with the session
// lock held: no deadlock, as the closure takes no lock). Odd iterations hold the session lock until the closure has upgraded,
// drop the handle and release the lock (the closure holds the last reference and the io's Drop runs inside it, on the loop
// thread). 1000 iterations under the watchdog; both counters must move.
TEST_F!(
    SessionTest,
    rw31c_peer_io_cross_thread_drop_with_callbacks_set_no_deadlock,
    |this| {
        let session = this.session_;
        let sp = SessionPtr::new(session);
        let before = branches(sp);
        let rec_box = Rec::owned();
        let rec: &Rec = &rec_box;
        rec.log_reads.store(false, Ordering::SeqCst);
        let (tx, rx) = mpsc::channel::<()>();
        let gate: crate::timer_ev::IoGate =
            Arc::new((Mutex::new(false), std::sync::Condvar::new()));
        let mut bridge = None;
        let dog = Watchdog::new("rw31c_peer_io_cross_thread_drop_with_callbacks_set_no_deadlock");
        for i in 0..1000 {
            dog.beat();
            while rx.try_recv().is_ok() {}
            *gate.0.lock().unwrap() = false;
            let (io, peer) = armed_io_with_callbacks(session, rec, &mut bridge, &|b| {
                b.set_io_hold_for_test(Some((tx.clone(), gate.clone())))
            });
            // the closure is now held inside its running window, before its upgrade
            rx.recv_timeout(scaled(Duration::from_secs(10)))
                .expect("the read closure of the io did not run");
            if i % 2 == 0 {
                // the last handle goes while the closure is held: its upgrade then fails on every even iteration. The
                // drop waits for the running closure, so a helper opens the gate once the strong count is 0.
                let weak = SendWeak(crate::shim::WeakPtr::from(&io));
                let g = gate.clone();
                let opener = std::thread::spawn(move || {
                    let weak = weak;
                    let deadline = Instant::now() + scaled(Duration::from_secs(10));
                    while !weak.0.expired() && Instant::now() < deadline {
                        std::thread::sleep(Duration::from_millis(1));
                    }
                    *g.0.lock().unwrap() = true;
                    g.1.notify_all();
                });
                drop(io);
                opener.join().unwrap();
            } else {
                // SAFETY: session is the live session of the fixture; the guard is dropped below on this thread.
                let lock = unsafe { tr_session::unique_lock(session) };
                // the gate opens only now, so the closure upgrades after the lock is taken and then waits for it in
                // can_read_wrapper
                *gate.0.lock().unwrap() = true;
                gate.1.notify_all();
                EXPECT_TRUE!(wait_until(|| io.use_count() == 2));
                drop(io);
                drop(lock);
            }
            drop(peer);
        }
        dog.beat();
        // the closure of the last (odd) iteration ends after the last reference is dropped in it: counted once per odd iteration
        EXPECT_TRUE!(wait_until(|| branches(sp)[1] >= before[1] + 500));
        if let Some(b) = &bridge {
            b.set_io_hold_for_test(None);
        }
        let after = branches(sp);
        // failed upgrade (io dropped while the closure was held) and last reference dropped inside the closure
        EXPECT_TRUE!(after[0] > before[0]);
        EXPECT_TRUE!(after[1] > before[1]);
        // no closure can reach rec now: every io is gone and the last closure has returned
        drop(rec_box);
    }
);

// new code only (r4, sec. 3.3.6; second deterministic case): the test thread takes the session lock, waits until the read
// closure has upgraded its weak handle (it then waits for that lock in can_read_wrapper), drops its handle and releases the
// lock. The callback runs, and the io's Drop runs inside the closure on the loop thread, where remove_io does not wait
// for its own thread (a self-wait would hang: watchdog).
TEST_F!(
    SessionTest,
    rw31c_peer_io_drop_in_closure_on_loop_thread,
    |this| {
        let session = this.session_;
        let sp = SessionPtr::new(session);
        let before = branches(sp);
        let rec_box = Rec::owned();
        let rec: &Rec = &rec_box;
        let (tx, rx) = mpsc::channel::<()>();
        let mut bridge = None;
        let dog = Watchdog::new("rw31c_peer_io_drop_in_closure_on_loop_thread");
        let (io, mut peer) = armed_io_with_callbacks(session, rec, &mut bridge, &|b| {
            b.set_io_pause_for_test(Some((Duration::from_millis(200), tx.clone())))
        });
        rx.recv_timeout(scaled(Duration::from_secs(10)))
            .expect("the read closure of the io did not run");
        // SAFETY: session is the live session of the fixture; the guard is dropped below on this thread.
        let lock = unsafe { tr_session::unique_lock(session) };
        EXPECT_TRUE!(wait_until(|| io.use_count() == 2));
        EXPECT_EQ!(0, rec.reads.load(Ordering::SeqCst));
        drop(io);
        drop(lock);
        dog.beat();
        EXPECT_TRUE!(wait_until(|| rec.reads.load(Ordering::SeqCst) == 1));
        // the io's Drop closed its socket
        EXPECT_TRUE!(peer_sees_eof(&mut peer));
        dog.beat();
        if let Some(b) = &bridge {
            b.set_io_pause_for_test(None);
        }
        // counted on the loop thread: the last reference was the closure's, so Drop ran there, inside the closure
        let after = branches(sp);
        EXPECT_EQ!(before[0], after[0]);
        EXPECT_EQ!(before[1] + 1, after[1]);
        EXPECT_EQ!(vec!["r:x".to_string()], rec.log());
        // the socket closed in the io's Drop after can_read returned (peer_sees_eof), so no callback can reach rec now
        drop(rec_box);
    }
);
