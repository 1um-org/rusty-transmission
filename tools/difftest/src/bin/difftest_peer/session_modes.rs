//! Session-backed modes of difftest-peer: the real message dispatcher (tr_peerMsgs::create over a socket
//! pair, as peer-mgr does after a handshake) and the real handshake (as handshake-test.cc does).
//! The C++ half is cpp/driver_peer_session.inc; keep the two in step.

use super::{dump_bf, dump_pex_vec, esc, hex, hexcap};
use libtransmission::bitfield::tr_bitfield;
use libtransmission::crypto_utils::{tr_base64_decode, tr_sha1, tr_sha1_from_string};
use libtransmission::error::tr_error;
use libtransmission::handshake::{
    tr_handshake, tr_handshake__Mediator, tr_handshake__Mediator__TorrentInfo, tr_handshake__Result,
};
use libtransmission::log::TR_LOG_OFF;
use libtransmission::net::{tr_address, tr_port, tr_socket_address, TR_AF_INET, TR_AF_INET6};
use libtransmission::peer_common::tr_peer_event;
use libtransmission::peer_io::tr_peerIo;
use libtransmission::peer_mgr::{tr_peerMgrGetPeers, tr_peer_info, TR_PEERS_INTERESTING};
use libtransmission::peer_mse::DH__private_key_bigend_t;
use libtransmission::peer_msgs::tr_peerMsgs__virtual;
use libtransmission::peer_socket::tr_peer_socket;
use libtransmission::quark::*;
use libtransmission::session::{tr_session, tr_sessionClose, tr_sessionInit, SessionPtr};
use libtransmission::shim;
use libtransmission::timer::TimerMaker;
use libtransmission::torrent::{tr_torrent, tr_torrentNew, tr_torrentRemove};
use libtransmission::torrent_ctor::{
    tr_ctorFree, tr_ctorNew, tr_ctorSetMetainfo, tr_ctorSetPaused,
};
use libtransmission::tr_macros::{tr_peer_id_t, tr_sha1_digest_t};
use libtransmission::transmission::*;
use libtransmission::variant::{tr_variant, tr_variant__Map};
use std::collections::BTreeMap;
use std::ffi::c_void;
use std::fmt::Write as _;
use std::io::Write as _;
use std::sync::{Arc, Condvar, Mutex};
use std::time::Duration;

const ZERO_TORRENT_B64: &str = "ZDg6YW5ub3VuY2UzMTpodHRwOi8vd3d3LmV4YW1wbGUuY29tL2Fubm91bmNlMTA6Y3JlYXRlZCBieTI1OlRyYW5zbWlzc2lvbi8yLjYxICgxMzQwNykxMzpjcmVhdGlvbiBkYXRlaTEzNTg3MDQwNzVlODplbmNvZGluZzU6VVRGLTg0OmluZm9kNTpmaWxlc2xkNjpsZW5ndGhpMTA0ODU3NmU0OnBhdGhsNzoxMDQ4NTc2ZWVkNjpsZW5ndGhpNDA5NmU0OnBhdGhsNDo0MDk2ZWVkNjpsZW5ndGhpNTEyZTQ6cGF0aGwzOjUxMmVlZTQ6bmFtZTI0OmZpbGVzLWZpbGxlZC13aXRoLXplcm9lczEyOnBpZWNlIGxlbmd0aGkzMjc2OGU2OnBpZWNlczY2MDpRiEMYSbRhMVL9e9umo/8KT9ZCS1GIQxhJtGExUv1726aj/wpP1kJLUYhDGEm0YTFS/XvbpqP/Ck/WQktRiEMYSbRhMVL9e9umo/8KT9ZCS1GIQxhJtGExUv1726aj/wpP1kJLUYhDGEm0YTFS/XvbpqP/Ck/WQktRiEMYSbRhMVL9e9umo/8KT9ZCS1GIQxhJtGExUv1726aj/wpP1kJLUYhDGEm0YTFS/XvbpqP/Ck/WQktRiEMYSbRhMVL9e9umo/8KT9ZCS1GIQxhJtGExUv1726aj/wpP1kJLUYhDGEm0YTFS/XvbpqP/Ck/WQktRiEMYSbRhMVL9e9umo/8KT9ZCS1GIQxhJtGExUv1726aj/wpP1kJLUYhDGEm0YTFS/XvbpqP/Ck/WQktRiEMYSbRhMVL9e9umo/8KT9ZCS1GIQxhJtGExUv1726aj/wpP1kJLUYhDGEm0YTFS/XvbpqP/Ck/WQktRiEMYSbRhMVL9e9umo/8KT9ZCS1GIQxhJtGExUv1726aj/wpP1kJLUYhDGEm0YTFS/XvbpqP/Ck/WQktRiEMYSbRhMVL9e9umo/8KT9ZCS1GIQxhJtGExUv1726aj/wpP1kJLUYhDGEm0YTFS/XvbpqP/Ck/WQktRiEMYSbRhMVL9e9umo/8KT9ZCS1GIQxhJtGExUv1726aj/wpP1kJLUYhDGEm0YTFS/XvbpqP/Ck/WQktRiEMYSbRhMVL9e9umo/8KT9ZCS1GIQxhJtGExUv1726aj/wpP1kJLUYhDGEm0YTFS/XvbpqP/Ck/WQktRiEMYSbRhMVL9e9umo/8KT9ZCS1GIQxhJtGExUv1726aj/wpP1kJLOlf5A+Tz30nMBVuNM2hpV3wg/103OnByaXZhdGVpMGVlZQ==";
const V1_HASH: &[u8] = b"fa5794674a18241bec985ddc3390e3cb171345e4";
const MAX_WAIT_SECS: u64 = 20;

pub struct Session {
    // INVARIANT: the harness session; teardown() is called after every use.
    session: *mut tr_session,
    benc: Vec<u8>,
    dir: String,
}

/// Record stream (set by the binary's main, a private copy of the original stdout), so a harness abort still lands there.
pub static REC_FILE: Mutex<Option<std::fs::File>> = Mutex::new(None);

/// A harness failure (timeout or failed syscall): the records would describe a broken setup, so report
/// `STATUS HARNESS` on the record stream and abort. Nothing past this point may run.
pub fn harness_abort(what: &str) -> ! {
    let line = format!("STATUS HARNESS {what}\n");
    if let Ok(mut g) = REC_FILE.lock() {
        if let Some(f) = g.as_mut() {
            let _ = f.write_all(line.as_bytes());
        }
    }
    eprint!("{line}");
    std::process::abort();
}

/// A cell the harness shares with the session thread: the main thread only clones and hands it over, the pointee is
/// created, used and dropped on the session thread (the caller of `on_session` waits for each closure to finish).
struct SessionCell<T>(Arc<Mutex<T>>);
// SAFETY: the contents are only touched while the lock is held, and by design only on the session thread; the main thread
// merely holds or inspects the cell between `on_session` calls, which are synchronous.
unsafe impl<T> Send for SessionCell<T> {}
impl<T> Clone for SessionCell<T> {
    fn clone(&self) -> Self {
        SessionCell(self.0.clone())
    }
}
impl<T> SessionCell<T> {
    fn new(v: T) -> Self {
        #[allow(clippy::arc_with_non_send_sync)]
        SessionCell(Arc::new(Mutex::new(v)))
    }
    fn lock(&self) -> std::sync::LockResult<std::sync::MutexGuard<'_, T>> {
        self.0.lock()
    }
}

/// run `f` on the session thread and wait for it to finish
fn on_session<F: FnOnce() + Send + 'static>(s: &Session, f: F) {
    let pair = Arc::new((Mutex::new(false), Condvar::new()));
    let p2 = pair.clone();
    // SAFETY: s.session is the live session; the closure is 'static and only touches state that the caller keeps alive until we return.
    unsafe {
        tr_session::run_in_session_thread(
            s.session,
            move || {
                f();
                *p2.0.lock().unwrap() = true;
                p2.1.notify_all();
            },
            (),
        );
    }
    let g = pair.0.lock().unwrap();
    let (guard, res) = pair
        .1
        .wait_timeout_while(g, Duration::from_secs(MAX_WAIT_SECS), |d| !*d)
        .unwrap();
    drop(guard);
    if res.timed_out() {
        harness_abort("on_session: session thread did not finish");
    }
}

impl Session {
    pub fn setup() -> Session {
        libtransmission::utils::tr_lib_init();
        let dir = format!("/tmp/u9b-rs-{}", std::process::id());
        let _ = std::fs::create_dir_all(format!("{dir}/blocklists"));
        let benc = tr_base64_decode(ZERO_TORRENT_B64.as_bytes());
        let mut settings = tr_variant::make_map(16);
        {
            let m = settings.get_if::<tr_variant__Map>().unwrap();
            m.insert_or_assign(
                TR_KEY_download_dir as tr_quark,
                format!("{dir}/dl").as_bytes(),
            );
            m.insert_or_assign(
                TR_KEY_incomplete_dir as tr_quark,
                format!("{dir}/inc").as_bytes(),
            );
            m.insert_or_assign(TR_KEY_port_forwarding_enabled as tr_quark, false);
            m.insert_or_assign(TR_KEY_dht_enabled as tr_quark, false);
            m.insert_or_assign(TR_KEY_lpd_enabled as tr_quark, false);
            m.insert_or_assign(TR_KEY_utp_enabled as tr_quark, false);
            m.insert_or_assign(TR_KEY_pex_enabled as tr_quark, true);
            m.insert_or_assign(TR_KEY_message_level as tr_quark, i64::from(TR_LOG_OFF.0));
            let port = std::env::var("U9B_PEER_PORT")
                .ok()
                .and_then(|p| p.parse::<i64>().ok())
                .unwrap_or(51413);
            m.insert_or_assign(TR_KEY_peer_port as tr_quark, port);
            m.insert_or_assign(TR_KEY_peer_port_random_on_start as tr_quark, false);
            m.insert_or_assign(TR_KEY_rpc_enabled as tr_quark, false);
        }
        let session = tr_sessionInit(dir.as_bytes(), true, &settings);
        Session { session, benc, dir }
    }

    pub fn teardown(self) {
        // SAFETY: self.session is the live session created by this harness (BUG-55a, SESSION-B2)
        unsafe { tr_sessionClose(self.session, 5) };
        let _ = std::fs::remove_dir_all(&self.dir);
    }

    fn new_torrent(&self, magnet: bool) -> *mut tr_torrent {
        // SAFETY: self.session is the live session of this harness.
        let mut ctor = tr_ctorNew(unsafe { &*self.session });
        let verified = Arc::new((Mutex::new(false), Condvar::new()));
        let c = &mut *ctor;

        if magnet {
            c.set_metainfo_from_magnet_link(V1_HASH, None);
        } else {
            let mut error = tr_error::new();
            tr_ctorSetMetainfo(
                c,
                self.benc.as_ptr() as *const std::ffi::c_char,
                self.benc.len(),
                Some(&mut error),
            );
            let v2 = verified.clone();
            c.set_verify_done_callback(Some(Box::new(move |_tor: *mut tr_torrent| {
                *v2.0.lock().unwrap() = true;
                v2.1.notify_all();
            })));
        }
        tr_ctorSetPaused(c, TR_FORCE, true);
        let tor = tr_torrentNew(Some(c), None);
        tr_ctorFree(ctor);
        if !tor.is_null() && !magnet {
            let g = verified.0.lock().unwrap();
            let (guard, res) = verified
                .1
                .wait_timeout_while(g, Duration::from_secs(MAX_WAIT_SECS), |d| !*d)
                .unwrap();
            drop(guard);
            if res.timed_out() {
                harness_abort("new_torrent: verify did not finish");
            }
        }
        tor
    }

    fn remove_torrent(&self, tor: *mut tr_torrent) {
        let hash = Arc::new(Mutex::new([0u8; 20]));
        let h2 = hash.clone();
        let tor_ptr = SessionPtr::new(tor);
        on_session(self, move || {
            let tor = tor_ptr.get();
            // SAFETY: tor is live until the removal below runs; the info-hash read's reborrow ends with its statement, so
            // no reference to it is live across tr_torrentRemove (its contract)
            unsafe {
                *h2.lock().unwrap() = *(*tor).info_hash();
                tr_torrentRemove(tor, false, None, std::ptr::null_mut());
            }
        });
        let h = *hash.lock().unwrap();
        let sess = self.session as usize;
        for _ in 0..2000 {
            let gone = Arc::new(Mutex::new(false));
            let g2 = gone.clone();
            on_session(self, move || {
                // SAFETY: the session is live; this runs on its thread.
                let s = unsafe { &mut *(sess as *mut tr_session) };
                *g2.lock().unwrap() = s.torrents().get__2(&h).is_null();
            });
            if *gone.lock().unwrap() {
                return;
            }
            std::thread::sleep(Duration::from_millis(2));
        }
        harness_abort("remove_torrent: torrent still present");
    }
}

fn make_socketpair() -> [i32; 2] {
    use std::os::fd::IntoRawFd;
    let (a, b) = match std::os::unix::net::UnixStream::pair() {
        Ok(p) => p,
        Err(_) => harness_abort("socketpair failed"),
    };
    if a.set_nonblocking(true).is_err() || b.set_nonblocking(true).is_err() {
        harness_abort("fcntl O_NONBLOCK failed");
    }
    [a.into_raw_fd(), b.into_raw_fd()]
}

fn send_all(sock: i32, data: &[u8]) {
    let mut off = 0;
    let mut spins = 0;
    while off < data.len() && spins < 20000 {
        // SAFETY: data[off..] is a valid readable range.
        let n = unsafe {
            libc::send(
                sock,
                data[off..].as_ptr() as *const c_void,
                data.len() - off,
                0,
            )
        };
        if n > 0 {
            off += n as usize;
            spins = 0;
        } else {
            spins += 1;
            std::thread::sleep(Duration::from_millis(1));
        }
    }
    if off < data.len() {
        harness_abort("send_all: peer socket stopped accepting data");
    }
}

fn recv_all(sock: i32) -> Vec<u8> {
    let mut out = Vec::new();
    let mut buf = [0u8; 4096];
    loop {
        // SAFETY: buf is a valid writable range of buf.len() bytes.
        let n = unsafe { libc::recv(sock, buf.as_mut_ptr() as *mut c_void, buf.len(), 0) };
        if n <= 0 {
            break;
        }
        out.extend_from_slice(&buf[..n as usize]);
    }
    out
}

/// wait until the session thread has consumed what we sent (`in_session` is its end of the pair), then keep
/// collecting what the peer under test wrote to `ours` until it stays quiet for several rounds
fn settle(
    s: &Session,
    in_session: i32,
    ours: i32,
    out: &mut Vec<u8>,
    io: &SessionCell<shim::SharedPtr<tr_peerIo>>,
    min_out: usize,
) {
    let deadline = std::time::Instant::now() + Duration::from_secs(5);
    let flush = || {
        let io = io.clone();
        move || {
            let g = io.lock().unwrap();
            if !g.is_null() {
                // SAFETY: io is live; this runs on the session thread.
                unsafe { (*g.get()).flush_outgoing_protocol_msgs() };
            }
        }
    };
    let mut last = -1;
    let mut same = 0;
    let mut i = 0;
    while i < 4000 && same < 20 {
        i += 1;
        let mut n: libc::c_int = 0;
        // SAFETY: FIONREAD writes one int.
        unsafe { libc::ioctl(in_session, libc::FIONREAD, &mut n) };
        on_session(s, flush());
        out.extend(recv_all(ours));
        if n == 0 {
            break;
        }
        same = if n == last { same + 1 } else { 0 };
        last = n;
        std::thread::sleep(Duration::from_millis(2));
    }
    let mut quiet = 0;
    let mut rounds = 0;
    // small writes wait for the next bandwidth pulse (500 ms) in a real session; flush them as the pulse would
    while quiet < 5 && rounds < 2000 {
        rounds += 1;
        on_session(s, flush());
        std::thread::sleep(Duration::from_millis(2));
        let got = recv_all(ours);
        let was_empty = got.is_empty();
        out.extend(got);
        // an unoptimised build needs a long time for the Diffie-Hellman step: wait for the reply we know must come
        quiet = if was_empty && (out.len() >= min_out || std::time::Instant::now() > deadline) {
            quiet + 1
        } else {
            0
        };
    }
    if quiet < 5 {
        harness_abort("settle: peer output never went quiet");
    }
}

// ---

struct Ctx {
    log: Mutex<Vec<String>>,
}

fn peer_callback(
    _peer: *mut (dyn tr_peerMsgs__virtual + 'static),
    ev: &tr_peer_event,
    data: *mut c_void,
) {
    // SAFETY: data is the Ctx owned by do_msgs for the lifetime of the msgs object.
    let ctx = unsafe { &*(data as *const Ctx) };
    let mut s = String::new();
    let _ = write!(
        s,
        "EVENT type={} piece={} offset={} length={} err={} port={}",
        ev.r#type.0,
        ev.pieceIndex,
        ev.offset,
        ev.length,
        ev.err,
        ev.port.host()
    );
    if !ev.bitfield.is_null() {
        // SAFETY: the bitfield pointer is the peer's live have_ bitfield for the duration of the callback.
        let bf: &tr_bitfield = unsafe { &*ev.bitfield };
        let _ = write!(s, " bf={}/{}:{}", bf.count(), bf.size(), hexcap(&bf.raw()));
    }
    ctx.log.lock().unwrap().push(s);
}

fn tri(v: Option<bool>) -> &'static str {
    match v {
        Some(true) => "1",
        Some(false) => "0",
        None => "-",
    }
}

fn dump_pool(rec: &mut String, tor: *mut tr_torrent) {
    for af in [TR_AF_INET, TR_AF_INET6] {
        // SAFETY: tor is a live torrent of the running session; the reference lives for this call only (BUG-55b).
        let pex = tr_peerMgrGetPeers(unsafe { &*tor }, af.0, TR_PEERS_INTERESTING, 1000);
        let _ = writeln!(rec, "POOL{}", if af == TR_AF_INET { 4 } else { 6 });
        dump_pex_vec(rec, &pex);
    }
}

type MsgsPtr = shim::SharedPtr<dyn tr_peerMsgs__virtual>;

struct MsgsState {
    _io: shim::SharedPtr<tr_peerIo>,
    info: libtransmission::peer_mgr::PeerInfoPtr,
    msgs: MsgsPtr,
}

pub fn do_msgs(s: &mut Session, d: &[u8], rec: &mut String) {
    if d.is_empty() {
        rec.push_str("STATUS SHORT\n");
        return;
    }
    let flags = d[0];
    let wire = &d[1..];
    let magnet = flags & 1 != 0;
    let tor = s.new_torrent(magnet);
    if tor.is_null() {
        rec.push_str("STATUS NOTORRENT\n");
        return;
    }
    let sp = make_socketpair();
    let addr = tr_socket_address::new__2(
        &tr_address::from_string(b"127.0.0.1").unwrap(),
        tr_port::from_host(8080),
    );
    let ctx = Box::new(Ctx {
        log: Mutex::new(Vec::new()),
    });
    let ctx_p = &*ctx as *const Ctx as usize;
    let mut peer_id: tr_peer_id_t = [0; 20];
    peer_id.copy_from_slice(b"-XX0001-u9bu9bu9bu9b");
    let state: SessionCell<Option<MsgsState>> = SessionCell::new(None);
    let io_cell: SessionCell<shim::SharedPtr<tr_peerIo>> =
        SessionCell::new(shim::SharedPtr::default());
    let io_c = io_cell.clone();
    let st2 = state.clone();
    let sess = s.session as usize;
    let tor_p = tor as usize;
    let fd0 = sp[0];
    on_session(s, move || {
        // SAFETY: session and torrent are live; this runs on the session thread.
        let session = sess as *mut tr_session;
        let tor = unsafe { &mut *(tor_p as *mut tr_torrent) };
        let sock = unsafe { tr_peer_socket::new__2(&*session, &addr, fd0) };
        let io =
            tr_peerIo::new_incoming(session, unsafe { Some(&(*session).top_bandwidth_) }, sock);
        unsafe {
            (*io.get()).set_supports_fext(flags & 2 != 0);
            (*io.get()).set_supports_ltep(flags & 4 != 0);
            (*io.get()).set_supports_dht(flags & 8 != 0);
        }
        let info = std::rc::Rc::new(std::cell::RefCell::new(tr_peer_info::new__2(
            *addr.address(),
            0,
            TR_PEER_FROM_INCOMING,
            Box::new(tr_port::new),
        )));
        let msgs = <dyn tr_peerMsgs__virtual>::create(
            tor,
            info.clone(),
            io.clone(),
            peer_id,
            Some(peer_callback),
            ctx_p as *mut c_void,
        );
        // the bandwidth pulse (every 500 ms) would enable the io; do it now
        unsafe {
            (*io.get()).set_enabled(TR_UP, true);
            (*io.get()).set_enabled(TR_DOWN, true);
        }
        *io_c.lock().unwrap() = io.clone();
        *st2.lock().unwrap() = Some(MsgsState {
            _io: io,
            info,
            msgs,
        });
    });

    let mut out = Vec::new();
    send_all(sp[1], wire);
    settle(s, sp[0], sp[1], &mut out, &io_cell, 0);
    if flags & 16 != 0 {
        let st3 = state.clone();
        on_session(s, move || {
            let g = st3.lock().unwrap();
            // SAFETY: msgs is live; this runs on the session thread.
            unsafe {
                libtransmission::peer_msgs::tr_peerMsgsImpl::pulse(
                    (*g.as_ref().unwrap().msgs.get_unsized()).as_msgs_impl(),
                )
            };
        });
        settle(s, sp[0], sp[1], &mut out, &io_cell, 0);
    }

    rec.push_str("STATUS OK\n");
    let out_rec = Arc::new(Mutex::new(String::new()));
    let o2 = out_rec.clone();
    let st4 = state.clone();
    on_session(s, move || {
        let mut rec = String::new();
        // SAFETY: tor is live; accessed on the session thread.
        let tor = tor_p as *mut tr_torrent;
        let g = st4.lock().unwrap();
        let g = g.as_ref().unwrap();
        // SAFETY: msgs and info are live, accessed on the session thread.
        let msgs = unsafe { &*g.msgs.get_unsized() };
        let base = msgs.base_peer_msgs();
        // SAFETY: ctx outlives the msgs object.
        let ctx = unsafe { &*(ctx_p as *const Ctx) };
        for l in ctx.log.lock().unwrap().iter() {
            rec.push_str(l);
            rec.push('\n');
        }
        let _ = writeln!(
            rec,
            "MSGS choked={} interested={} peer_choked={} peer_interested={} disc={} up={} down={} ua={}",
            i32::from(base.client_is_choked()),
            i32::from(base.client_is_interested()),
            i32::from(base.peer_is_choked()),
            i32::from(base.peer_is_interested()),
            i32::from(base.is_disconnecting()),
            i32::from(base.is_active(TR_UP)),
            i32::from(base.is_active(TR_DOWN)),
            esc(base.user_agent().sv())
        );
        dump_bf(&mut rec, "HAVE", msgs.has());
        let info = g.info.borrow();
        let _ = writeln!(
            rec,
            "INFO seed={} upload_only={} utp={} enc={} holepunch={} connectable={} port={} pexflags={} prio={}",
            i32::from(info.is_seed()),
            i32::from(info.is_upload_only()),
            tri(info.supports_utp()),
            tri(*info.prefers_encryption()),
            tri(*info.supports_holepunch()),
            tri(*info.is_connectable()),
            info.listen_port().host(),
            info.pex_flags(),
            info.get_canonical_priority()
        );
        let _ = writeln!(
            rec,
            "TOR has_metainfo={} pieces={} known_connectable={}",
            // SAFETY: tor is live.
            i32::from(unsafe { (*tor).has_metainfo() }),
            unsafe { (*tor).piece_count() },
            tr_peer_info::known_connectable_count()
        );
        dump_pool(&mut rec, tor);
        *o2.lock().unwrap() = rec;
    });
    let _ = writeln!(rec, "OUT {} {}", out.len(), hex(&out));
    rec.push_str(&out_rec.lock().unwrap());

    let st5 = state.clone();
    let io5 = io_cell.clone();
    on_session(s, move || {
        *st5.lock().unwrap() = None;
        io5.lock().unwrap().reset();
    });
    libtransmission::net::tr_net_close_socket(sp[1]);
    s.remove_torrent(tor);
    drop(ctx);
}

// ---

struct MediatorMock {
    // INVARIANT: the harness session (set up by Session::setup, closed by teardown()); the mock is a local Box of the handshake mode.
    session: *mut tr_session,
    torrents: BTreeMap<tr_sha1_digest_t, tr_handshake__Mediator__TorrentInfo>,
    private_key: DH__private_key_bigend_t,
}

impl tr_handshake__Mediator for MediatorMock {
    fn torrent(&self, info_hash: &tr_sha1_digest_t) -> Option<tr_handshake__Mediator__TorrentInfo> {
        self.torrents.get(info_hash).copied()
    }
    fn torrent_from_obfuscated(
        &self,
        obfuscated: &tr_sha1_digest_t,
    ) -> Option<tr_handshake__Mediator__TorrentInfo> {
        self.torrents
            .values()
            .find(|info| *obfuscated == tr_sha1::digest((b"req2".as_slice(), info.info_hash)))
            .copied()
    }
    fn timer_maker(&self) -> &dyn TimerMaker {
        // SAFETY: session is live for the whole run.
        unsafe { (*self.session).timerMaker() }
    }
    fn allows_dht(&self) -> bool {
        false
    }
    fn pad(&self, setme: &mut [u8]) -> usize {
        setme[..10].fill(b' ');
        10
    }
    fn private_key(&self) -> DH__private_key_bigend_t {
        self.private_key
    }
    fn set_utp_failed(
        &mut self,
        _info_hash: &tr_sha1_digest_t,
        _socket_address: &tr_socket_address,
    ) {
    }
}

pub fn do_handshake(s: &mut Session, d: &[u8], rec: &mut String) {
    if d.is_empty() {
        rec.push_str("STATUS SHORT\n");
        return;
    }
    let flags = d[0];
    let wire = &d[1..];
    let modes = [
        TR_CLEAR_PREFERRED,
        TR_ENCRYPTION_PREFERRED,
        TR_ENCRYPTION_REQUIRED,
        TR_CLEAR_PREFERRED,
    ];
    let mut our_id: tr_peer_id_t = [0; 20];
    our_id.copy_from_slice(b"-TR4140-u9bu9bu9bu9b");
    let mut mediator = Box::new(MediatorMock {
        session: s.session,
        torrents: BTreeMap::new(),
        private_key: [0; 20],
    });
    if flags & 16 == 0 {
        let abcde = tr_sha1::digest((b"abcde".as_slice(),));
        mediator.torrents.insert(
            abcde,
            tr_handshake__Mediator__TorrentInfo {
                info_hash: abcde,
                client_peer_id: our_id,
                id: 100,
                is_done: true,
                is_running: flags & 4 == 0,
            },
        );
        let ubuntu = tr_sha1_from_string(b"2c6b6858d61da9543d4231a71db4b1c9264b0685").unwrap();
        mediator.torrents.insert(
            ubuntu,
            tr_handshake__Mediator__TorrentInfo {
                info_hash: ubuntu,
                client_peer_id: our_id,
                id: 101,
                is_done: flags & 8 != 0,
                is_running: true,
            },
        );
    }
    let key = tr_base64_decode(b"0EYKCwBWQ4Dg9kX3c5xxjVtBDKw=");
    mediator.private_key.copy_from_slice(&key[..20]);

    let outgoing = flags & 32 != 0;
    let mut sp = if outgoing {
        [-1, -1]
    } else {
        make_socketpair()
    };
    let mut addr = tr_socket_address::new__2(
        &tr_address::from_string(b"127.0.0.1").unwrap(),
        tr_port::from_host(8080),
    );
    let want_hash: tr_sha1_digest_t = if flags & 64 != 0 {
        tr_sha1::digest((b"abcde".as_slice(),))
    } else {
        tr_sha1_from_string(b"2c6b6858d61da9543d4231a71db4b1c9264b0685").unwrap()
    };
    let listener = if outgoing {
        let l = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
        let port = l.local_addr().unwrap().port();
        addr = tr_socket_address::new__2(
            &tr_address::from_string(b"127.0.0.1").unwrap(),
            tr_port::from_host(port),
        );
        Some(l)
    } else {
        None
    };
    type Res = SessionCell<Option<tr_handshake__Result>>;
    let result: Res = SessionCell::new(None);
    let io_cell: SessionCell<shim::SharedPtr<tr_peerIo>> =
        SessionCell::new(shim::SharedPtr::default());
    let hs_cell: SessionCell<Option<Box<tr_handshake>>> = SessionCell::new(None);
    let sess = s.session as usize;
    let med_p = &mut *mediator as *mut MediatorMock as usize;
    // the low two flag bits pick the encryption mode (the C++ driver's Modes[] index)
    let mode_idx = flags & 3;
    let mode = modes[usize::from(mode_idx)];
    let (r2, i2, h2, fd0) = (result.clone(), io_cell.clone(), hs_cell.clone(), sp[0]);
    on_session(s, move || {
        // SAFETY: session is live; this runs on its thread.
        let session = sess as *mut tr_session;
        let parent = unsafe { Some(&(*session).top_bandwidth_) };
        let io = if outgoing {
            // SAFETY: `session` is live (checked above) and this runs on its thread.
            unsafe { tr_peerIo::new_outgoing(session, parent, &addr, &want_hash, false, false) }
        } else {
            let sock = unsafe { tr_peer_socket::new__2(&*session, &addr, fd0) };
            tr_peerIo::new_incoming(session, parent, sock)
        };
        let r3 = r2.clone();
        let hs = tr_handshake::new(
            med_p as *mut MediatorMock as *mut dyn tr_handshake__Mediator,
            io.clone(),
            mode,
            Box::new(move |res: &tr_handshake__Result| -> bool {
                *r3.lock().unwrap() = Some(res.clone());
                true
            }),
        );
        unsafe {
            (*io.get()).set_enabled(TR_UP, true);
            (*io.get()).set_enabled(TR_DOWN, true);
        }
        *i2.lock().unwrap() = io;
        *h2.lock().unwrap() = Some(hs);
    });

    if let Some(l) = listener {
        let mut pfd = libc::pollfd {
            fd: std::os::fd::AsRawFd::as_raw_fd(&l),
            events: libc::POLLIN,
            revents: 0,
        };
        // SAFETY: one valid pollfd.
        if unsafe { libc::poll(&mut pfd, 1, 3000) } <= 0 {
            rec.push_str("STATUS NOACCEPT\n");
            let (h5, i5) = (hs_cell.clone(), io_cell.clone());
            on_session(s, move || {
                *h5.lock().unwrap() = None;
                i5.lock().unwrap().reset();
            });
            return;
        }
        let (stream, _) = l.accept().unwrap();
        stream.set_nonblocking(true).unwrap();
        sp[1] = std::os::fd::IntoRawFd::into_raw_fd(stream);
    }

    let mut out = Vec::new();
    if flags & 128 == 0 {
        send_all(sp[1], wire);
        settle(s, sp[0], sp[1], &mut out, &io_cell, 0);
    } else {
        // known replies in an encrypted exchange: our Ya (96 bytes) when we connect out; our Yb (96 bytes) when
        // a peer connects in; our HASH('req1') etc. after the peer's Yb when we connect out
        let enc = mode_idx == 1 || mode_idx == 2;
        if outgoing {
            settle(
                s,
                sp[0],
                sp[1],
                &mut out,
                &io_cell,
                if enc { 96 } else { 0 },
            ); // our Ya
        }
        send_all(sp[1], &wire[..wire.len().min(96)]);
        let want = if wire.len() >= 96 && enc {
            if outgoing {
                96 + 30
            } else {
                96
            }
        } else {
            0
        };
        settle(s, sp[0], sp[1], &mut out, &io_cell, want);
        send_all(sp[1], &wire[wire.len().min(96)..]);
        settle(s, sp[0], sp[1], &mut out, &io_cell, 0);
    }

    rec.push_str("STATUS OK\n");
    let out_rec = Arc::new(Mutex::new(String::new()));
    let (o2, r4, i4) = (out_rec.clone(), result.clone(), io_cell.clone());
    on_session(s, move || {
        let mut rec = String::new();
        let res = r4.lock().unwrap();
        let io = i4.lock().unwrap();
        match res.as_ref() {
            None => rec.push_str("RESULT pending\n"),
            Some(r) => {
                let _ = writeln!(
                    rec,
                    "RESULT connected={} read_anything={} peer_id={} same_io={}",
                    i32::from(r.is_connected),
                    i32::from(r.read_anything_from_peer),
                    r.peer_id.map_or_else(|| "-".to_string(), |p| hex(&p)),
                    i32::from(r.io == *io)
                );
            }
        }
        // SAFETY: io is live, accessed on the session thread.
        let io = unsafe { &*io.get() };
        let _ = writeln!(
            rec,
            "IO hash={} fext={} ltep={} dht={} enc={} utp={} incoming={}",
            hex(io.torrent_hash()),
            i32::from(io.supports_fext()),
            i32::from(io.supports_ltep()),
            i32::from(io.supports_dht()),
            i32::from(io.is_encrypted()),
            i32::from(io.is_utp()),
            i32::from(io.is_incoming())
        );
        *o2.lock().unwrap() = rec;
    });
    let _ = writeln!(rec, "OUT {} {}", out.len(), hex(&out));
    rec.push_str(&out_rec.lock().unwrap());
    let (h5, r5, i5) = (hs_cell.clone(), result.clone(), io_cell.clone());
    on_session(s, move || {
        *h5.lock().unwrap() = None;
        *r5.lock().unwrap() = None;
        i5.lock().unwrap().reset();
    });
    libtransmission::net::tr_net_close_socket(sp[1]);
    drop(mediator);
}
