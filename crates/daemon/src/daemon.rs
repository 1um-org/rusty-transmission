//@ rewritten-from: daemon/daemon.h
//@ rewritten-from: daemon/daemon.cc
// RW-25: the daemon rewritten on typed state. `DaemonRt` lives in a stable Box (tr_main) and every libevent/signal callback
// on the main thread receives a shared pointer to it; mutable state is in Cell/RefCell fields, so no `&mut` is ever live
// across a re-entry. RW-31e: the RPC callback (session thread) receives only `&StopHandle` (Sync), never `&DaemonRt`. start() builds RAII guards (event base, signal state + poll-fd event, session, pid file) and returns a Result.
// The 1:1 version is `git show <last-1to1>:crates/daemon/src/daemon.rs` (see the RW-25 fixer note).
use crate::*;
use libtransmission::error::*;
use libtransmission::quark::*;
use libtransmission::session::*;
use libtransmission::variant::*;
use std::cell::{Cell, RefCell};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::OnceLock;
use std::ffi::{c_char, c_int, c_short, c_void};
use libtransmission::ev_loop::evcompat::*;
use libtransmission::shim::*;
use libtransmission::shim;
use libtransmission::transmission::*;
use libtransmission::platform::*;
use libtransmission::torrent::*;
use libtransmission::torrent_ctor::*;
use libtransmission::file::*;
use libtransmission::log::*;
use libtransmission::timer_ev::*;
use libtransmission::tr_getopt::*;
use libtransmission::tr_strbuf::*;
use libtransmission::utils::*;
use libtransmission::version::*;
use libtransmission::watchdir::*;

// [deviation: daemon.256] FILE* log_stream_ (nullptr, stderr or an fopen'd file) becomes a safe sink enum; the file is opened in append mode (fopen "a") and written unbuffered, one write per message,
pub(crate) enum LogSink {
    None,
    Stderr,
    File(std::fs::File),
}

/// Process exit code carried out of `init` when the daemon must not start (`-V`, `-d`, usage, bad option).
#[derive(Debug, PartialEq, Eq)]
pub struct Exit(pub i32);

/// Why `start` returned early. The message was already logged; the process exits 1.
#[derive(Debug, PartialEq, Eq)]
pub enum StartError {
    Init,
    ConfigDirContended,
    Unreachable,
}

/// A live session pointer. Copy so it can be captured by the watch-dir handler and the speed probe; the daemon
/// closes the session through `SessionGuard`, after every holder is gone (and directly on the contended start-up path, where no holder exists yet).
// [deviation: daemon.261] BUG-107 (A106): pub, so the new test file can drive the marshalled entries. The pointer stays private.
#[derive(Clone, Copy)]
pub struct SessionRef(*mut tr_session);

// [deviation: daemon.261]
/// A call marshalled to the session thread got no result: the post was refused (no session thread for that session, or its
/// loop closed) or the queued closure was dropped unrun, which drops its sender and ends the wait. Never a hang.
#[derive(Debug, PartialEq, Eq)]
pub struct SessionThreadRefused;

// [deviation: daemon.261]
// BUG-107 (A106, OWNER ruling; the daemon.253 pattern): `f` runs on the session thread (inline when the caller is already
// there) and the caller waits for its result. The daemon forms no `&tr_session` on its own thread: `f` gets the raw
// pointer and borrows through it on the session thread only. A refused post drops `f` unrun on this thread, a queued `f`
// dropped with the loop's queue drops it there; either way the sender goes with it, so `recv` returns `Err` at once.
// The daemon never holds the session lock here, so the wait cannot close a cycle with a queued item that takes it.
fn call_on_session_thread<R: Send + 'static>(session: *mut tr_session, f: impl FnOnce(*mut tr_session) -> R + Send + 'static) -> Result<R, SessionThreadRefused> {
    let (tx, rx) = std::sync::mpsc::channel::<R>();
    let session_p = SessionPtr::new(session);
    // SAFETY: `session` is only the session loop registry key of run_in_session_thread, never dereferenced by it; the closure owns the pointer inert and hands it to `f`, which is the only code that dereferences it, on the session thread.
    unsafe {
        tr_session::run_in_session_thread(
            session,
            move || {
                let _ = tx.send(f(session_p.get()));
            },
            (),
        )
    };
    rx.recv().map_err(|_| SessionThreadRefused)
}

// [deviation: daemon.262]
// BUG-107 G3 (A106, OWNER ruling): the ctor is made, filled and used on the session thread by `f`, in one posted closure,
// then freed there. tr_ctorNew reads session settings (downloadDir, shouldPauseAddedTorrents) and tr_torrentNew writes
// session state, so none of it may run beside the session thread on the daemon's. No `&tr_session` is held on the daemon
// thread: it holds the raw pointer and the channel, nothing else, across the wait.
fn with_new_ctor<R: Send + 'static>(session: SessionRef, f: impl FnOnce(*mut tr_session, &mut tr_ctor) -> R + Send + 'static) -> Result<R, SessionThreadRefused> {
    call_on_session_thread(session.0, move |p| {
        // SAFETY: `p` is the live session (SessionRef note); this closure runs on the session thread, so the shared borrow lasts for the tr_ctorNew call only and races with no writer.
        let mut ctor = tr_ctorNew(unsafe { &*p });
        let r = f(p, &mut ctor);
        tr_ctorFree(ctor);
        r
    })
}

impl SessionRef {
    pub(crate) fn as_ptr(&self) -> *mut tr_session {
        self.0
    }
    // [deviation: daemon.261] the unsafe fn of the test API: a live session, or an address with no session loop registered
    /// # Safety
    /// `session` is a live session, closed only after every use of the returned value has ended, or an address under which no session loop is registered. In the second case only the marshalled methods (`reload_blocklists`, `config_dir_is_contended`, `save_settings`, `on_file_added`) may be used: they post by address and never dereference on the caller, and a miss drops the closure unrun.
    // SAFETY: the caller upholds the `# Safety` contract above.
    pub unsafe fn from_raw(session: *mut tr_session) -> SessionRef {
        SessionRef(session)
    }
    fn set(&self, settings: &tr_variant) {
        // SAFETY: the session is live (a SessionRef is created from the session returned by tr_sessionInit and used only while the SessionGuard that closes it is alive) and settings outlives the call.
        unsafe { tr_sessionSet(self.0, settings) }
    }
    // [deviation: daemon.261] BUG-107 G1: upstream session.cc:1835-1838 reloads on the caller's thread, no lock; here it runs on the session thread (blocklists_ is read there for every peer). false = refused.
    pub fn reload_blocklists(&self) -> bool {
        // SAFETY: `p` is the live session; this runs on the session thread, the contract of tr_sessionReloadBlocklists.
        call_on_session_thread(self.0, |p| unsafe { tr_sessionReloadBlocklists(p) }).is_ok()
    }
    fn config_dir(&self) -> Vec<u8> {
        // SAFETY: the session is live; the returned NUL-terminated directory is owned by it and copied before the call returns.
        unsafe { std::ffi::CStr::from_ptr(tr_sessionGetConfigDir(self.0)) }.to_bytes().to_vec()
    }
    // [deviation: daemon.261] BUG-107: configDirIsContended is a `&self` method, so the call forms a protected `&tr_session`; it runs on the session thread (S is already running here). Err = refused.
    pub fn config_dir_is_contended(&self) -> Result<bool, SessionThreadRefused> {
        // SAFETY: `p` is the live session; this runs on the session thread.
        call_on_session_thread(self.0, |p| unsafe { tr_sessionConfigDirIsContended(p) })
    }
    // [deviation: daemon.261] BUG-107 G2 (and the groups read): upstream session.cc:529 reads settings_ and bandwidth_groups_ on the caller's thread, no lock; here the whole save runs on the session thread. The config dir bytes are copied; `settings` is read through an inert pointer while this call waits. false = refused.
    pub fn save_settings(&self, config_dir: &[u8], settings: &tr_variant) -> bool {
        // A63 RW-17 (port 5cb3cb11): tr_sessionSaveSettings takes the session, the config dir bytes and the settings by reference.
        let dir = config_dir.to_vec();
        let settings_p = SessionPtr::new(settings as *const tr_variant as *mut tr_variant);
        call_on_session_thread(self.0, move |p| {
            // SAFETY: `p` is the live session and `settings_p` points at the caller's settings, which stay alive and unmodified because the caller waits in call_on_session_thread until this closure has finished or been dropped; both borrows are shared and are formed on the session thread.
            unsafe { tr_sessionSaveSettings(&*p, &dir, &*settings_p.get()) }
        })
        .is_ok()
    }
}

/// Saves the settings and closes the session when dropped (shutdown order: save, close).
struct SessionGuard<'a> {
    session: SessionRef,
    rt: &'a DaemonRt,
}

impl Drop for SessionGuard<'_> {
    fn drop(&mut self) {
        if !self.session.save_settings(&self.rt.config_dir, &self.rt.settings) {
            // [deviation: daemon.261]
            tr_logAddError!(__!(b"Couldn't save settings: the session thread did not run the save").to_vec());
        }
        // SAFETY: the session is live and this is its last use; tr_sessionClose frees it.
        unsafe { tr_sessionClose(self.session.0, 15) }; // default argument of tr_sessionClose (transmission.h:258)
        self.rt.session.set(None);
    }
}

/// Owns the daemon's event base (the Rust loop, evcompat); freed when dropped. Only the thread that made it uses it:
/// `EventBase` is `!Send` (raw pointer) and its key is not published (RW-31e), so only the creating thread can dispatch
/// or free it.
pub(crate) struct EventBase {
    // INVARIANT: owned pointer (not a back-pointer) made by event_base_new in EventBase::new and freed only in Drop; the type is !Send, so only the creating thread uses it.
    pub(crate) base: *mut event_base,
}

thread_local! {
    /// RW-31f S4a (design r4 sec. 2.8, H5): the keys of the live `EventBase`s made on this thread. `SigGuard::new` accepts
    /// only a key in this set, so its watch is created on the thread that dispatches and frees the base.
    static THREAD_BASES: RefCell<Vec<usize>> = const { RefCell::new(Vec::new()) };
}

impl EventBase {
    /// Creates the base (`tr_evthread_init` is a no-op; the base needs no lock set-up) and records its key for this thread.
    pub(crate) fn new() -> Option<EventBase> {
        let base = event_base_new();
        if base.is_null() {
            return None;
        }
        THREAD_BASES.with(|bases| bases.borrow_mut().push(base as usize));
        Some(EventBase { base })
    }
    /// Whether `base` is the key of a live `EventBase` made on the calling thread.
    pub(crate) fn is_this_threads(base: *mut event_base) -> bool {
        THREAD_BASES.with(|bases| bases.borrow().contains(&(base as usize)))
    }
    fn dispatch(&self) -> c_int {
        // SAFETY: evcompat's event_base_dispatch loop-thread contract: `EventBase` is `!Send` and its key is not published, so this is the thread that made the base and the only one that runs it; every callback on the base (watch-dir timer, inotify watch, signal watch, status timer) is registered by start()/run() on this thread and may run here.
        unsafe { event_base_dispatch(self.base) }
    }
}

impl Drop for EventBase {
    fn drop(&mut self) {
        let key = self.base as usize;
        // `try_with`: a base dropped during thread-local teardown has nothing left to remove.
        let _ = THREAD_BASES.try_with(|bases| bases.borrow_mut().retain(|&k| k != key));
        event_base_free(self.base);
    }
}

/// The in-crate tests' status event (evcompat `event_new`); deleted and freed when dropped. Production uses a
/// repeating `EvTimerMaker` timer (RW-31f S4a).
#[cfg(test)]
struct TimerEvent(*mut event);

#[cfg(test)]
impl Drop for TimerEvent {
    fn drop(&mut self) {
        event_del(self.0);
        event_free(self.0);
    }
}

/// The pid file; removed when dropped.
struct PidFile(Vec<u8>);

impl Drop for PidFile {
    fn drop(&mut self) {
        tr_sys_path_remove(shim::strings::c_str(&self.0).as_ptr(), None);
    }
}

/// Everything start() builds. Field order is drop order (events, signals, base, session, pid file), the order of
/// the 1:1 shutdown; start() also drops them explicitly where the output between steps matters.
#[derive(Default)]
struct Live<'a> {
    watchdir: Option<Box<dyn Watchdir>>,
    status: Option<Box<dyn libtransmission::timer::Timer>>,
    sig: Option<crate::daemon_posix::SigGuard>,
    base: Option<EventBase>,
    // INVARIANT: closed only by SessionGuard, after the watchdir handler, status timer and signal watch (the holders) are dropped (Live field order, daemon.rs:980-984).
    session: Option<SessionGuard<'a>>,
    pidfile: Option<PidFile>,
}

/// The stop request (SIGINT, SIGTERM, RPC session-close). Sync: the session thread reaches it through the RPC callback.
/// `request` (signals, main thread) stores the flag and wakes the daemon's mio Poll; the main thread then calls
/// `event_base_loopexit` on its own base in the poll-fd callback (daemon_posix.rs). `request_deferred` (RPC session-close,
/// session thread) only stores the flag; main applies it at its next status tick. It lives in the `DaemonRt` Box, past
/// the session thread's join.
#[derive(Default)]
pub(crate) struct StopHandle {
    pub(crate) requested: AtomicBool,
    pub(crate) waker: OnceLock<mio::Waker>,
}

impl StopHandle {
    // [deviation: daemon.257] RW-31e: no thread but main touches the base; a stop is a flag plus a Waker wake, valid until the DaemonRt drops
    pub(crate) fn request(&self) {
        self.requested.store(true, Ordering::Release);
        if let Some(waker) = self.waker.get() {
            // A failed wake leaves the flag set; it is read on the next poll-fd callback. After the Poll closed, the
            // write goes to the Waker's own eventfd, which nobody watches any more (harmless).
            let _ = waker.wake();
        }
    }

    // [deviation: daemon.259] RW-31e: the RPC session-close only stores the flag (no wake); main stops at its next 1-s status tick, as the reference, so the session thread flushes the 200 first
    pub(crate) fn request_deferred(&self) {
        self.requested.store(true, Ordering::Release);
    }
}

/// The daemon. Built once, boxed, and shared by reference with every main-thread callback.
pub struct DaemonRt {
    pub(crate) config_dir: Vec<u8>,
    pub(crate) settings: tr_variant,
    log_file_name: Option<Vec<u8>>,
    pub(crate) log_stream: RefCell<LogSink>,
    pub(crate) stop: StopHandle,
    pub(crate) session: Cell<Option<SessionRef>>,
    pub(crate) seen_hup: Cell<bool>,
}

impl Default for DaemonRt {
    fn default() -> Self {
        Self {
            config_dir: Vec::new(),
            settings: tr_variant::default(),
            log_file_name: None,
            log_stream: RefCell::new(LogSink::None),
            stop: StopHandle::default(),
            session: Cell::new(None),
            seen_hup: Cell::new(false),
        }
    }
}

const MyName: &[u8] = b"transmission-daemon";
// [deviation: daemon.108] LONG_VERSION_STRING expanded to its reference-build value "4.1.4 (0)" (version.rs)
const Usage: &std::ffi::CStr = c"Transmission 4.1.4 (0)  https://transmissionbt.com/\nA fast and easy BitTorrent client\n\ntransmission-daemon is a headless Transmission session that can be\ncontrolled via transmission-qt, transmission-remote, or its web interface.\n\nUsage: transmission-daemon [options]";
type Arg = tr_option__Arg;
// RS-15: the option codes that have no short letter (and the letters parse_args matches on) by name; the values are the reference's.
const OPT_PAUSED: i32 = 800;
const OPT_LOG_LEVEL: i32 = 810;
const OPT_LOG_ERROR: i32 = 811;
const OPT_LOG_INFO: i32 = 812;
const OPT_LOG_DEBUG: i32 = 813;
const OPT_PREFERRED_TRANSPORTS: i32 = 830;
const OPT_UTP: i32 = 831;
const OPT_NO_UTP: i32 = 832;
const OPT_ENCRYPTION_REQUIRED: i32 = 910;
const OPT_ENCRYPTION_PREFERRED: i32 = 911;
const OPT_ENCRYPTION_TOLERATED: i32 = 912;
const OPT_INCOMPLETE_DIR: i32 = 941;
const OPT_NO_INCOMPLETE_DIR: i32 = 942;
const OPT_DEFAULT_TRACKERS: i32 = 943;
const OPT_GLOBAL_SEEDRATIO: i32 = 953;
const OPT_NO_GLOBAL_SEEDRATIO: i32 = 954;
const OPT_SEQUENTIAL_DOWNLOAD: i32 = 994;
const OPT_NO_SEQUENTIAL_DOWNLOAD: i32 = 995;
const OPT_DUMP_SETTINGS: i32 = b'd' as i32;
const OPT_LOGFILE: i32 = b'e' as i32;
const OPT_FOREGROUND: i32 = b'f' as i32;
const OPT_CONFIG_DIR: i32 = b'g' as i32;
const OPT_VERSION: i32 = b'V' as i32;
// [deviation: daemon.108] the TR_DEFAULT_* and LONG_VERSION_STRING macro pieces of the description strings are expanded to their reference-build values (transmission.rs, version.rs)
const Options: [tr_option; 48] = [
    tr_option { val: b'a' as i32, longName: b"allowed", description: b"Allowed IP addresses. (Default: 127.0.0.1,::1)", shortName: b"a", arg: Arg::Required, argName: b"<list>" },
    tr_option { val: b'b' as i32, longName: b"blocklist", description: b"Enable peer blocklists", shortName: b"b", arg: Arg::None, argName: b"" },
    tr_option { val: b'B' as i32, longName: b"no-blocklist", description: b"Disable peer blocklists", shortName: b"B", arg: Arg::None, argName: b"" },
    tr_option { val: b'c' as i32, longName: b"watch-dir", description: b"Where to watch for new torrent files", shortName: b"c", arg: Arg::Required, argName: b"<directory>" },
    tr_option { val: b'C' as i32, longName: b"no-watch-dir", description: b"Disable the watch-dir", shortName: b"C", arg: Arg::None, argName: b"" },
    tr_option { val: OPT_INCOMPLETE_DIR, longName: b"incomplete-dir", description: b"Where to store new torrents until they're complete", shortName: b"", arg: Arg::Required, argName: b"<directory>" },
    tr_option { val: OPT_NO_INCOMPLETE_DIR, longName: b"no-incomplete-dir", description: b"Don't store incomplete torrents in a different location", shortName: b"", arg: Arg::None, argName: b"" },
    tr_option { val: b'd' as i32, longName: b"dump-settings", description: b"Dump the settings and exit", shortName: b"d", arg: Arg::None, argName: b"" },
    tr_option { val: OPT_DEFAULT_TRACKERS, longName: b"default-trackers", description: b"Trackers for public torrents to use automatically", shortName: b"", arg: Arg::Required, argName: b"<list>" },
    tr_option { val: b'e' as i32, longName: b"logfile", description: b"Dump the log messages to this filename", shortName: b"e", arg: Arg::Required, argName: b"<filename>" },
    tr_option { val: b'f' as i32, longName: b"foreground", description: b"Run in the foreground instead of daemonizing", shortName: b"f", arg: Arg::None, argName: b"" },
    tr_option { val: b'g' as i32, longName: b"config-dir", description: b"Where to look for configuration files", shortName: b"g", arg: Arg::Required, argName: b"<path>" },
    tr_option { val: b'p' as i32, longName: b"port", description: b"RPC port (Default: 9091)", shortName: b"p", arg: Arg::Required, argName: b"<port>" },
    tr_option { val: b't' as i32, longName: b"auth", description: b"Require authentication", shortName: b"t", arg: Arg::None, argName: b"" },
    tr_option { val: b'T' as i32, longName: b"no-auth", description: b"Don't require authentication", shortName: b"T", arg: Arg::None, argName: b"" },
    tr_option { val: b'u' as i32, longName: b"username", description: b"Set username for authentication", shortName: b"u", arg: Arg::Required, argName: b"<username>" },
    tr_option { val: b'v' as i32, longName: b"password", description: b"Set password for authentication", shortName: b"v", arg: Arg::Required, argName: b"<password>" },
    tr_option { val: b'V' as i32, longName: b"version", description: b"Show version number and exit", shortName: b"V", arg: Arg::None, argName: b"" },
    tr_option { val: OPT_LOG_LEVEL, longName: b"log-level", description: b"Must be 'critical', 'error', 'warn', 'info', 'debug', or 'trace'.", shortName: b"", arg: Arg::Required, argName: b"<level>" },
    tr_option { val: OPT_LOG_ERROR, longName: b"log-error", description: b"Deprecated. Use --log-level=error", shortName: b"", arg: Arg::None, argName: b"" },
    tr_option { val: OPT_LOG_INFO, longName: b"log-info", description: b"Deprecated. Use --log-level=info", shortName: b"", arg: Arg::None, argName: b"" },
    tr_option { val: OPT_LOG_DEBUG, longName: b"log-debug", description: b"Deprecated. Use --log-level=debug", shortName: b"", arg: Arg::None, argName: b"" },
    tr_option { val: b'w' as i32, longName: b"download-dir", description: b"Where to save downloaded data", shortName: b"w", arg: Arg::Required, argName: b"<path>" },
    tr_option { val: OPT_PAUSED, longName: b"paused", description: b"Pause all torrents on startup", shortName: b"", arg: Arg::None, argName: b"" },
    tr_option { val: b'o' as i32, longName: b"dht", description: b"Enable distributed hash tables (DHT)", shortName: b"o", arg: Arg::None, argName: b"" },
    tr_option { val: b'O' as i32, longName: b"no-dht", description: b"Disable distributed hash tables (DHT)", shortName: b"O", arg: Arg::None, argName: b"" },
    tr_option { val: b'y' as i32, longName: b"lpd", description: b"Enable local peer discovery (LPD)", shortName: b"y", arg: Arg::None, argName: b"" },
    tr_option { val: b'Y' as i32, longName: b"no-lpd", description: b"Disable local peer discovery (LPD)", shortName: b"Y", arg: Arg::None, argName: b"" },
    tr_option { val: OPT_PREFERRED_TRANSPORTS, longName: b"preferred-transports", description: b"Comma-separated list specifying preference of transport protocols", shortName: b"", arg: Arg::Required, argName: b"<protocol(s)>" },
    tr_option { val: OPT_UTP, longName: b"utp", description: b"*DEPRECATED* Enable \xc2\xb5TP for peer connections", shortName: b"", arg: Arg::None, argName: b"" },
    tr_option { val: OPT_NO_UTP, longName: b"no-utp", description: b"*DEPRECATED* Disable \xc2\xb5TP for peer connections", shortName: b"", arg: Arg::None, argName: b"" },
    tr_option { val: b'P' as i32, longName: b"peerport", description: b"Port for incoming peers (Default: 51413)", shortName: b"P", arg: Arg::Required, argName: b"<port>" },
    tr_option { val: b'm' as i32, longName: b"portmap", description: b"Enable portmapping via NAT-PMP or UPnP", shortName: b"m", arg: Arg::None, argName: b"" },
    tr_option { val: b'M' as i32, longName: b"no-portmap", description: b"Disable portmapping", shortName: b"M", arg: Arg::None, argName: b"" },
    tr_option { val: b'L' as i32, longName: b"peerlimit-global", description: b"Maximum overall number of peers (Default: 200)", shortName: b"L", arg: Arg::Required, argName: b"<limit>" },
    tr_option { val: b'l' as i32, longName: b"peerlimit-torrent", description: b"Maximum number of peers per torrent (Default: 50)", shortName: b"l", arg: Arg::Required, argName: b"<limit>" },
    tr_option { val: OPT_ENCRYPTION_REQUIRED, longName: b"encryption-required", description: b"Encrypt all peer connections", shortName: b"er", arg: Arg::None, argName: b"" },
    tr_option { val: OPT_ENCRYPTION_PREFERRED, longName: b"encryption-preferred", description: b"Prefer encrypted peer connections", shortName: b"ep", arg: Arg::None, argName: b"" },
    tr_option { val: OPT_ENCRYPTION_TOLERATED, longName: b"encryption-tolerated", description: b"Prefer unencrypted peer connections", shortName: b"et", arg: Arg::None, argName: b"" },
    tr_option { val: b'i' as i32, longName: b"bind-address-ipv4", description: b"Where to listen for peer connections", shortName: b"i", arg: Arg::Required, argName: b"<ipv4 addr>" },
    tr_option { val: b'I' as i32, longName: b"bind-address-ipv6", description: b"Where to listen for peer connections", shortName: b"I", arg: Arg::Required, argName: b"<ipv6 addr>" },
    tr_option { val: b'r' as i32, longName: b"rpc-bind-address", description: b"Where to listen for RPC connections", shortName: b"r", arg: Arg::Required, argName: b"<ip addr>" },
    tr_option { val: OPT_GLOBAL_SEEDRATIO, longName: b"global-seedratio", description: b"All torrents, unless overridden by a per-torrent setting, should seed until a specific ratio", shortName: b"gsr", arg: Arg::Required, argName: b"ratio" },
    tr_option { val: OPT_NO_GLOBAL_SEEDRATIO, longName: b"no-global-seedratio", description: b"All torrents, unless overridden by a per-torrent setting, should seed regardless of ratio", shortName: b"GSR", arg: Arg::None, argName: b"" },
    tr_option { val: OPT_SEQUENTIAL_DOWNLOAD, longName: b"sequential-download", description: b"Enable sequential download by default", shortName: b"seq", arg: Arg::None, argName: b"" },
    tr_option { val: OPT_NO_SEQUENTIAL_DOWNLOAD, longName: b"no-sequential-download", description: b"Disable sequential download by default", shortName: b"SEQ", arg: Arg::None, argName: b"" },
    tr_option { val: b'x' as i32, longName: b"pid-file", description: b"Enable PID file", shortName: b"x", arg: Arg::Required, argName: b"<pid-file>" },
    tr_option { val: 0, longName: b"", description: b"", shortName: b"", arg: Arg::None, argName: b"" },
];
const _: () = assert!(Options[Options.len() - 2].val != 0);
fn getConfigDir(args: &[&std::ffi::CStr]) -> Vec<u8> {
    let mut c: i32;
    let mut optarg: Option<&std::ffi::CStr> = None;
    let ind: i32 = tr_optind.load(std::sync::atomic::Ordering::Relaxed);
    while { c = tr_getopt(Usage.to_bytes(), args, &Options, &mut optarg); c != TR_OPT_DONE as i32 } {
        if c == OPT_CONFIG_DIR {
            return optarg.map_or(&b""[..], std::ffi::CStr::to_bytes).to_vec();
        }
    }
    tr_optind.store(ind, std::sync::atomic::Ordering::Relaxed);
    return tr_getDefaultConfigDir(MyName);
}
// [deviation: daemon.262]
// BUG-107 G3: where the ctor's metainfo comes from; owned bytes, so the closure posted to the session thread borrows nothing from the daemon thread.
enum WatchSource {
    File(std::ffi::CString),
    Magnet(Vec<u8>),
}
// [deviation: daemon.262]
enum WatchAdd {
    Retry,
    Failed,
    Added { trash: bool },
}
// [deviation: daemon.262] pub (the test API): the watch-dir handler body, driven by tests with a live session.
pub fn on_file_added(session: SessionRef, dirname: &[u8], basename: &[u8]) -> Watchdir__Action {
    return onFileAdded(session, dirname, basename);
}
fn onFileAdded(session: SessionRef, dirname: &[u8], basename: &[u8]) -> Watchdir__Action {
    let lowercase = tr_strlower(basename);
    let is_torrent = tr_strv_ends_with(&lowercase, sv!(".torrent"));
    let is_magnet = tr_strv_ends_with(&lowercase, sv!(".magnet"));
    if !is_torrent && !is_magnet {
        return Watchdir__Action::Done;
    }
    let filename = tr_pathbuf::from_parts(&[dirname, b"/", basename]);
    // [deviation: daemon.262] BUG-107 G3: upstream (daemon.cc:200) makes the ctor here, on the main thread, and adds the torrent from it. The magnet file is read here (it touches no session); the ctor is then made, filled and added in one closure on the session thread, which reports what happened.
    let source = if is_torrent {
        WatchSource::File(filename.c_str().to_owned())
    } else {
        let mut content: Vec<u8> = Vec::new();
        let mut error = tr_error::new();
        if !tr_file_read(filename.sv(), &mut content, Some(&mut error)) {
        // [deviation: daemon.100]
        tr_logAddWarn!(shim::fmt_runtime(__!(b"Couldn't read '{path}': {error} ({error_code})"), &[("path", &shim::B(basename)), ("error", &shim::B(error.message())), ("error_code", &error.code())]));
            return Watchdir__Action::Retry;
        }
        content.push(0);
        WatchSource::Magnet(content)
    };
    let added = with_new_ctor(session, move |_p, ctor| {
        let ok = match &source {
            WatchSource::File(f) => tr_ctorSetMetainfoFromFile(ctor, f.as_ptr(), None),
            WatchSource::Magnet(content) => tr_ctorSetMetainfoFromMagnetLink(ctor, content.as_ptr() as *const c_char, None),
        };
        if !ok {
            return WatchAdd::Retry;
        }
        if tr_torrentNew(Some(&mut *ctor), None).is_null() {
            return WatchAdd::Failed;
        }
        let mut trash = false;
        let test = tr_ctorGetDeleteSource(Some(&*ctor), Some(&mut trash));
        WatchAdd::Added { trash: test && trash }
    });
    match added {
        Ok(WatchAdd::Retry) => return Watchdir__Action::Retry,
        // a refused post (Err) is reported like a failed add: the file stays where it is
        Ok(WatchAdd::Failed) | Err(SessionThreadRefused) => {
            // [deviation: daemon.101]
            tr_logAddError!(shim::fmt_runtime(__!(b"Couldn't add torrent file '{path}'"), &[("path", &shim::B(basename))]));
        }
        Ok(WatchAdd::Added { trash }) => {
            if trash {
                // [deviation: daemon.102]
                tr_logAddInfo!(shim::fmt_runtime(__!(b"Removing torrent file '{path}'"), &[("path", &shim::B(basename))]));
                let mut error = tr_error::new();
                if !tr_sys_path_remove(filename.c_str().as_ptr(), Some(&mut error)) {
                    // [deviation: daemon.103]
                    tr_logAddError!(shim::fmt_runtime(__!(b"Couldn't remove '{path}': {error} ({error_code})"), &[("path", &shim::B(basename)), ("error", &shim::B(error.message())), ("error_code", &error.code())]));
                }
            } else {
                tr_sys_path_rename(filename.c_str().as_ptr(), tr_pathbuf::from_parts(&[&filename, sv!(".added")]).c_str().as_ptr(), None);
            }
        }
    }
    return Watchdir__Action::Done;
}
fn levelName(level: tr_log_level) -> &'static [u8] {
    match level {
    TR_LOG_CRITICAL => {
        return b"CRT";
    }
    TR_LOG_ERROR => {
        return b"ERR";
    }
    TR_LOG_WARN => {
        return b"WRN";
    }
    TR_LOG_DEBUG => {
        return b"dbg";
    }
    TR_LOG_TRACE => {
        return b"trc";
    }
    _ => {
        return b"inf";
    }
    }
}
fn printMessage(ostream: &LogSink, now: time_point<system_clock>, level: tr_log_level, name: &[u8], message: &[u8], filename: &[u8], line: i64) {
    // [deviation: daemon.104] tr_strbuf<char, 2048> replaced by a Vec<u8> (same bytes; the inline capacity is not reproduced)
    let mut out: Vec<u8> = Vec::new();
    if name.is_empty() {
        // [deviation: daemon.105]
        bwrite!(out, "{} ({}:{})", shim::B(message), shim::B(filename), line);
    } else {
        // [deviation: daemon.106]
        bwrite!(out, "{} {} ({}:{})", shim::B(name), shim::B(message), shim::B(filename), line);
    }
    if !matches!(ostream, LogSink::None) {
        let mut buf = [0u8; 64];
        let timestr: &[u8] = tr_logGetTimeStr(now, &mut buf);
        // [deviation: daemon.107] fmt::print to a FILE* replaced by bformat! and fwrite (libraries.md 5.1)
        let text = bformat!("[{}] {} {}\n", shim::B(timestr), shim::B(levelName(level)), shim::B(&out));
        // D-1612: fmt::print throws on a failed write; the daemon exits non-zero instead.
        // [deviation: daemon.254] D-1612: failed log-stream write recorded for output_exit_code (BUG-50b)
        match ostream {
            LogSink::None => {}
            LogSink::Stderr => shim::strings::c_stderr_write(&text),
            LogSink::File(file) => {
                if std::io::Write::write_all(&mut &*file, &text).is_err() {
                    shim::strings::note_output_failure();
                }
            }
        }
    }
}
fn printMessage__2(ostream: &LogSink, level: tr_log_level, name: &[u8], message: &[u8], filename: &[u8], line: i64) {
    printMessage(ostream, system_clock::now(), level, name, message, filename, line);
}
fn pumpLogMessages(log_stream: &LogSink) {
    let list: Vec<tr_log_message> = tr_logGetQueue_vec();
    for lr in &list {
    printMessage(log_stream, lr.when, lr.level, &lr.name, &lr.message, lr.file, lr.line);
    }
    // [deviation: daemon.256] the sink enum: stderr is LogSink::Stderr.
    if !matches!(log_stream, LogSink::Stderr) {
        if let LogSink::File(file) = log_stream {
            let _ = std::io::Write::flush(&mut &*file);
        }
    }
}

fn load_settings(config_dir: &[u8]) -> tr_variant {
    let mut app_defaults_map = tr_variant__Map::new__2(6);
    app_defaults_map.try_emplace(TR_KEY_watch_dir, tr_variant::unmanaged_string(sv!("")));
    app_defaults_map.try_emplace(TR_KEY_watch_dir_enabled, false);
    app_defaults_map.try_emplace(TR_KEY_watch_dir_force_generic, false);
    app_defaults_map.try_emplace(TR_KEY_rpc_enabled, true);
    app_defaults_map.try_emplace(TR_KEY_start_paused, false);
    app_defaults_map.try_emplace(TR_KEY_pidfile, tr_variant::unmanaged_string(sv!("")));
    let app_defaults = tr_variant::new__2(app_defaults_map);
    return tr_sessionLoadSettings(config_dir, Some(&app_defaults));
}

// [deviation: daemon.253]
// BUG-15a (SESSION-B4): the raw speed lives in the session's bandwidth tree, which the session thread mutates; the daemon's timer
// runs on another thread, so the read is done on the session thread (in place when already there). 0.0 when the session thread does not answer.
fn raw_speed_on_session_thread(session: SessionRef, dir: tr_direction) -> f64 {
    let (tx, rx) = std::sync::mpsc::channel::<f64>();
    let session_p = SessionPtr::new(session.as_ptr());
    // SAFETY: session is the live session of the daemon; the closure only reads through it, on the session thread.
    unsafe {
        tr_session::run_in_session_thread(
            session.as_ptr(),
            move || {
                let _ = tx.send(tr_sessionGetRawSpeed_KBps((session_p.get() as *const tr_session).as_ref(), dir));
            },
            (),
        )
    };
    rx.recv_timeout(std::time::Duration::from_secs(5)).unwrap_or(0.0)
}

fn set_preferred_transports(settings: &mut tr_variant__Map, mut comma_delimited_protocols: &[u8]) {
    let mut preferred_protocols = tr_variant__Vector::with_capacity(2);
    let mut protocol: &[u8] = b"";
    while tr_strv_sep__4(&mut comma_delimited_protocols, &mut protocol, b',') {
        preferred_protocols.push(tr_variant::new__2(protocol));
    }
    settings.insert_or_assign(TR_KEY_preferred_transports, preferred_protocols);
}
const UtpVal: &[u8] = b"utp";
fn utp(settings: &mut tr_variant__Map) {
    let pt = settings.value_if::<&[u8]>(TR_KEY_preferred_transports);
    if pt.is_some() && pt != Some(UtpVal) {
        settings.erase(TR_KEY_preferred_transports);
    }
    if let Some(pt) = settings.find_if::<tr_variant__Vector>(TR_KEY_preferred_transports) {
        // [deviation: daemon.152] std::none_of becomes !iter().any(...) with the same predicate.
        if !pt.iter().any(|e| e.value_if__2::<&[u8]>() == Some(UtpVal)) {
            // [deviation: daemon.154] emplace at begin becomes insert(0, ...).
            pt.insert(0, tr_variant::unmanaged_string(UtpVal));
        }
    } else {
        settings.insert_or_assign(TR_KEY_utp_enabled, true);
    }
}
fn no_utp(settings: &mut tr_variant__Map) {
    let pt = settings.value_if::<&[u8]>(TR_KEY_preferred_transports);
    if pt == Some(UtpVal) {
        settings.erase(TR_KEY_preferred_transports);
    }
    if let Some(pt) = settings.find_if::<tr_variant__Vector>(TR_KEY_preferred_transports) {
        // [deviation: daemon.153] std::remove_if followed by erase(remove_it, end) becomes Vec::retain with the same predicate.
        pt.retain(|e| e.value_if__2::<&[u8]>() != Some(UtpVal));
    } else {
        settings.insert_or_assign(TR_KEY_utp_enabled, false);
    }
}

/// One value an option writes into the settings map.
#[derive(Clone, Copy)]
enum Set {
    Bool(tr_quark, bool),
    Int(tr_quark, i64),
}

/// Options without an argument, and the settings each one writes (in order). The deprecated log-level flags 811..813
/// are here too; `deprecated_log_flag` names the warning they print.
const TOGGLES: &[(i32, &[Set])] = &[
    (b'b' as i32, &[Set::Bool(TR_KEY_blocklist_enabled, true)]),
    (b'B' as i32, &[Set::Bool(TR_KEY_blocklist_enabled, false)]),
    (b'C' as i32, &[Set::Bool(TR_KEY_watch_dir_enabled, false)]),
    (OPT_NO_INCOMPLETE_DIR, &[Set::Bool(TR_KEY_incomplete_dir_enabled, false)]),
    (OPT_SEQUENTIAL_DOWNLOAD, &[Set::Bool(TR_KEY_sequential_download, true)]),
    (OPT_NO_SEQUENTIAL_DOWNLOAD, &[Set::Bool(TR_KEY_sequential_download, false)]),
    (b'o' as i32, &[Set::Bool(TR_KEY_dht_enabled, true)]),
    (b'O' as i32, &[Set::Bool(TR_KEY_dht_enabled, false)]),
    (b't' as i32, &[Set::Bool(TR_KEY_rpc_authentication_required, true)]),
    (b'T' as i32, &[Set::Bool(TR_KEY_rpc_authentication_required, false)]),
    (b'm' as i32, &[Set::Bool(TR_KEY_port_forwarding_enabled, true)]),
    (b'M' as i32, &[Set::Bool(TR_KEY_port_forwarding_enabled, false)]),
    (OPT_PAUSED, &[Set::Bool(TR_KEY_start_paused, true)]),
    (OPT_ENCRYPTION_REQUIRED, &[Set::Int(TR_KEY_encryption, TR_ENCRYPTION_REQUIRED.0 as i64)]),
    (OPT_ENCRYPTION_PREFERRED, &[Set::Int(TR_KEY_encryption, TR_ENCRYPTION_PREFERRED.0 as i64)]),
    (OPT_ENCRYPTION_TOLERATED, &[Set::Int(TR_KEY_encryption, TR_CLEAR_PREFERRED.0 as i64)]),
    (OPT_NO_GLOBAL_SEEDRATIO, &[Set::Bool(TR_KEY_ratio_limit_enabled, false)]),
    (b'y' as i32, &[Set::Bool(TR_KEY_lpd_enabled, true)]),
    (b'Y' as i32, &[Set::Bool(TR_KEY_lpd_enabled, false)]),
    (OPT_LOG_ERROR, &[Set::Int(TR_KEY_message_level, TR_LOG_ERROR.0 as i64)]),
    (OPT_LOG_INFO, &[Set::Int(TR_KEY_message_level, TR_LOG_INFO.0 as i64)]),
    (OPT_LOG_DEBUG, &[Set::Int(TR_KEY_message_level, TR_LOG_DEBUG.0 as i64)]),
];

/// Options with a string argument: the key it is stored under, and the `*_enabled` key that is switched on with it.
const STRING_OPTS: &[(i32, tr_quark, Option<tr_quark>)] = &[
    (b'a' as i32, TR_KEY_rpc_whitelist, Some(TR_KEY_rpc_whitelist_enabled)),
    (b'c' as i32, TR_KEY_watch_dir, Some(TR_KEY_watch_dir_enabled)),
    (OPT_INCOMPLETE_DIR, TR_KEY_incomplete_dir, Some(TR_KEY_incomplete_dir_enabled)),
    (OPT_DEFAULT_TRACKERS, TR_KEY_default_trackers, None),
    (b'u' as i32, TR_KEY_rpc_username, None),
    (b'v' as i32, TR_KEY_rpc_password, None),
    (b'w' as i32, TR_KEY_download_dir, None),
    (b'i' as i32, TR_KEY_bind_address_ipv4, None),
    (b'I' as i32, TR_KEY_bind_address_ipv6, None),
    (b'r' as i32, TR_KEY_rpc_bind_address, None),
    (b'x' as i32, TR_KEY_pidfile, None),
];

/// Options with a number argument; an argument that does not parse (or is out of range) leaves the setting alone.
#[derive(Clone, Copy)]
enum Num {
    U16,
    NonNegative,
}

const NUMBER_OPTS: &[(i32, tr_quark, Num)] = &[
    (b'p' as i32, TR_KEY_rpc_port, Num::U16),
    (b'P' as i32, TR_KEY_peer_port, Num::U16),
    (b'L' as i32, TR_KEY_peer_limit_global, Num::NonNegative),
    (b'l' as i32, TR_KEY_peer_limit_per_torrent, Num::NonNegative),
];

fn deprecated_log_flag(c: i32) -> Option<&'static str> {
    match c {
        OPT_LOG_ERROR => Some("error"),
        OPT_LOG_INFO => Some("info"),
        OPT_LOG_DEBUG => Some("debug"),
        _ => None,
    }
}

/// Applies one parsed option to the settings map. Returns false when `c` is not an option that touches the map.
fn apply_option(map: &mut tr_variant__Map, c: i32, optsv: &[u8]) -> bool {
    if let Some(level) = deprecated_log_flag(c) {
        beprint!("WARN: --log-{} is deprecated. Use --log-level={}\n", level, level);
    }
    if let Some((_, sets)) = TOGGLES.iter().find(|(val, _)| *val == c) {
        for set in *sets {
            match *set {
                Set::Bool(key, v) => map.insert_or_assign(key, v),
                Set::Int(key, v) => map.insert_or_assign(key, v),
            };
        }
        return true;
    }
    if let Some((_, key, enabled)) = STRING_OPTS.iter().find(|(val, _, _)| *val == c) {
        map.insert_or_assign(*key, optsv);
        if let Some(enabled) = enabled {
            map.insert_or_assign(*enabled, true);
        }
        return true;
    }
    if let Some((_, key, kind)) = NUMBER_OPTS.iter().find(|(val, _, _)| *val == c) {
        match kind {
            Num::U16 => {
                if let Some(v) = tr_num_parse::<u16>(optsv, None, 10) {
                    map.insert_or_assign(*key, v);
                }
            }
            Num::NonNegative => {
                if let Some(v) = tr_num_parse::<i64>(optsv, None, 10).filter(|v| *v >= 0) {
                    map.insert_or_assign(*key, v);
                }
            }
        }
        return true;
    }
    match c {
        OPT_GLOBAL_SEEDRATIO => {
            if let Some(ratio_limit) = tr_num_parse__2::<f64>(optsv, None) {
                map.insert_or_assign(TR_KEY_ratio_limit, ratio_limit);
            }
            map.insert_or_assign(TR_KEY_ratio_limit_enabled, true);
        }
        OPT_LOG_LEVEL => {
            if let Some(level) = tr_logGetLevelFromKey(optsv) {
                // [deviation: daemon.158] tr_log_level has no tr_variant__Val impl; its integer value is stored as i64.
                map.insert_or_assign(TR_KEY_message_level, level.0 as i64);
            } else {
                // [deviation: daemon.157] std::cerr output with fmt::runtime becomes beprint! over shim::fmt_runtime (libraries.md §5.1).
                beprint!("{}\n", shim::B(&shim::fmt_runtime(__!(b"Couldn't parse log level '{level}'"), &[("level", &shim::B(optsv))])));
            }
        }
        OPT_PREFERRED_TRANSPORTS => set_preferred_transports(map, optsv),
        OPT_UTP => utp(map),
        OPT_NO_UTP => no_utp(map),
        _ => return false,
    }
    true
}

/// The once-a-second status tick (main, on the daemon loop): the status update, then a pending stop.
fn status_tick(rt: &DaemonRt) {
    rt.periodic_update();
    // [deviation: daemon.259] a pending RPC stop takes effect here (main, same-thread Waker wake; the signal watch loop-exits)
    if rt.stop.requested.load(Ordering::Acquire) {
        rt.stop.request();
    }
}

/// The in-crate tests' status event callback (evcompat `event_new`, as start() used before RW-31f S4a).
// SAFETY: the loop calls this with the arg the test registered: a leaked ('static) DaemonRt, which outlives the event.
#[cfg(test)]
unsafe extern "C" fn periodic_update_cb(_fd: shim::sys::evutil_socket_t, _what: c_short, arg: *mut c_void) {
    // SAFETY: arg is the leaked ('static) DaemonRt the test registered with this callback, so it is non-null, aligned and live for the whole shared borrow.
    status_tick(unsafe { &*(arg as *const DaemonRt) });
}

fn on_rpc_callback(_session: *mut tr_session, r#type: tr_rpc_callback_type, _tor: *mut tr_torrent, arg: *mut c_void) -> tr_rpc_callback_status {
    if r#type == TR_RPC_SESSION_CLOSE {
        // [upstream-bug: UB-daemon-001] this runs before the session-close reply is written; the stop waits for main's next status tick so the reply is flushed before tr_sessionClose frees the RPC server
        // SAFETY: arg is the StopHandle given as RPC user data (tr_sessionInitWithRPCCallback in start); it is a field of the DaemonRt in its stable Box, which outlives the session thread (joined in tr_sessionClose). StopHandle is Sync.
        unsafe { &*(arg as *const StopHandle) }.request_deferred();
    }
    TR_RPC_OK
}

/// BUG-89 test hook (debug builds only, never in a release binary): holds main for TR_DAEMON_BUG89_GAP_MS ms right after
/// tr_sessionInit returns, so crates/daemon/tests/bug89_daemon.rs can send a session-close while the RPC server already
/// answers and start-up is not finished. Unset or unparsable: no wait.
#[cfg(debug_assertions)]
fn bug89_test_gap() {
    if let Some(ms) = std::env::var("TR_DAEMON_BUG89_GAP_MS").ok().and_then(|v| v.parse::<u64>().ok()) {
        std::thread::sleep(std::time::Duration::from_millis(ms));
    }
}

impl DaemonRt {
    pub(crate) fn log(&self, level: tr_log_level, message: &[u8]) {
        printMessage__2(&self.log_stream.borrow(), level, MyName, message, file!().as_bytes(), line!() as i64);
    }

    /// (Re)opens the log file in append mode and makes it the log sink; the old file sink is closed by its drop.
    fn reopen_log_file(&self, filename: &[u8]) -> bool {
        // [deviation: daemon.256] fopen(filename, "a") becomes OpenOptions append+create (same flags, mode 0666 before umask).
        let new_stream = std::fs::OpenOptions::new().append(true).create(true).open(<std::ffi::OsStr as std::os::unix::ffi::OsStrExt>::from_bytes(filename));
        match new_stream {
            Err(open_err) => {
                let err = open_err.raw_os_error().unwrap_or(0);
                // [deviation: daemon.150] fmt::format with named arguments becomes shim::fmt_runtime with the same named fields (libraries.md §5.1); message bytes identical.
                let errmsg = shim::fmt_runtime(__!(b"Couldn't open '{path}': {error} ({error_code})"), &[("path", &shim::B(filename)), ("error", &shim::B(&tr_strerror(err))), ("error_code", &err)]);
                // [deviation: daemon.150] fmt::print(stderr) becomes beprint! (libraries.md §5.1).
                beprint!("{}\n", shim::B(&errmsg));
                false
            }
            Ok(file) => {
                // [deviation: daemon.256] a File old sink is closed when dropped; Stderr and None are not.
                *self.log_stream.borrow_mut() = LogSink::File(file);
                true
            }
        }
    }

    fn report_status(&self) {
        let Some(session) = self.session.get() else { return };
        // [deviation: daemon.109] sd_notify/sd_notifyf expand to nothing (WITH_SYSTEMD=OFF), so there are no macros here.
        // sd_notify STATUS lines are compiled out without WITH_SYSTEMD (daemon.cc:63-64); the speeds are still read, as in the 1:1 code.
        let _up: f64 = raw_speed_on_session_thread(session, TR_UP);
        let _dn: f64 = raw_speed_on_session_thread(session, TR_DOWN);
    }

    pub(crate) fn periodic_update(&self) {
        pumpLogMessages(&self.log_stream.borrow());
        self.report_status();
    }

    /// Parses argv into the settings. `Err(Exit)` when the daemon must exit instead of starting.
    fn parse_args(&mut self, args: &[&std::ffi::CStr], dump_settings: &mut bool, foreground: &mut bool) -> Result<(), Exit> {
        *dump_settings = false;
        *foreground = false;
        if self.settings.get_if::<tr_variant__Map>().is_none() {
            return Err(Exit(0));
        }
        tr_optind.store(1, std::sync::atomic::Ordering::Relaxed);
        let mut optarg: Option<&std::ffi::CStr> = None;
        // [deviation: daemon.156] the while condition that assigns c becomes loop with an explicit return.
        loop {
            let c = tr_getopt(Usage.to_bytes(), args, &Options, &mut optarg);
            if c == TR_OPT_DONE as i32 {
                return Ok(());
            }
            // The option argument as a string view (empty when none).
            let optsv: &[u8] = optarg.map_or(&b""[..], std::ffi::CStr::to_bytes);
            // [deviation: daemon.155] char case labels become their integer code points (named OPT_* constants).
            match c {
                OPT_DUMP_SETTINGS => *dump_settings = true,
                OPT_LOGFILE => {
                    if self.reopen_log_file(optsv) {
                        self.log_file_name = Some(optsv.to_vec());
                    }
                }
                OPT_FOREGROUND => *foreground = true,
                OPT_CONFIG_DIR => {} // handled by getConfigDir
                OPT_VERSION => {
                    // [deviation: daemon.159] fprintf(stderr) becomes beprint! (libraries.md §5.1).
                    // [deviation: daemon.255] D-1612: -V write errors are recorded, so a failed stderr write exits 1 (BUG-50b)
                    beprint!("{} {}\n", shim::B(MyName), shim::B(LONG_VERSION_STRING));
                    return Err(Exit(0));
                }
                c if c == TR_OPT_UNK as i32 => {
                    // [deviation: daemon.159] fprintf(stderr) becomes beprint! (libraries.md §5.1).
                    beprint!("Unexpected argument: {} \n", shim::B(optsv));
                    tr_getopt_usage(shim::strings::c_str(MyName).to_bytes(), Usage.to_bytes(), &Options);
                    return Err(Exit(1));
                }
                _ => {
                    let Some(map) = self.settings.get_if::<tr_variant__Map>() else { return Err(Exit(0)) };
                    if !apply_option(map, c, optsv) {
                        tr_getopt_usage(shim::strings::c_str(MyName).to_bytes(), Usage.to_bytes(), &Options);
                        return Err(Exit(0));
                    }
                }
            }
        }
    }

    /// Reloads the settings (SIGHUP); deferred until the session exists.
    pub(crate) fn reconfigure(&self) {
        let Some(session) = self.session.get() else {
            tr_logAddInfo!(__!(b"Deferring reload until session is fully started.").to_vec());
            self.seen_hup.set(true);
            return;
        };
        // reopen the logfile to allow for log rotation
        if let Some(name) = &self.log_file_name {
            self.reopen_log_file(name);
        }
        let config_dir = session.config_dir();
        // [deviation: daemon.160] fmt::format(fmt::runtime(...)) with a named argument becomes shim::fmt_runtime (libraries.md §5.1).
        tr_logAddInfo!(shim::fmt_runtime(__!(b"Reloading settings from '{path}'"), &[("path", &shim::B(&config_dir))]));
        session.set(&load_settings(&config_dir));
        if !session.reload_blocklists() {
            // [deviation: daemon.261]
            tr_logAddError!(__!(b"Couldn't reload the blocklists: the session thread did not run the reload").to_vec());
        }
    }

    /// Ends the event loop at once (SIGINT, SIGTERM; the RPC session-close goes through StopHandle::request_deferred).
    /// RW-31e: a request (StopHandle::request); the main thread loop-exits its own base, so a stop after the base is freed touches nothing.
    pub(crate) fn stop(&self) {
        self.stop.request();
    }

    /// Waits up to `patience` for another process to release the config dir lock, polling every `retry_interval`
    /// (the 1:1 do-while: the first check is before the message, every later one after a sleep).
    fn wait_for_config_lock(&self, patience: std::time::Duration, retry_interval: std::time::Duration) {
        let deadline = std::time::Instant::now() + patience;
        if !libtransmission::config_dir_lock::tr_configDirIsContended(&self.config_dir) {
            return;
        }
        // [deviation: daemon.202]
        self.log(TR_LOG_INFO, &libtransmission::shim::fmt_runtime(__!(b"Waiting for another process to release '{path}'"), &[("path", &libtransmission::shim::B(&self.config_dir))]));
        loop {
            std::thread::sleep(retry_interval);
            if !(libtransmission::config_dir_lock::tr_configDirIsContended(&self.config_dir) && std::time::Instant::now() < deadline) {
                break;
            }
        }
    }

    /// Runs the daemon: builds the guards, runs the event loop, tears down in the 1:1 order
    /// (watch dir, status event, signals, base, then save + close the session, then the pid file).
    pub fn start(&self) -> Result<(), StartError> {
        let mut live = Live::default();
        let Some(map) = self.settings.get_if__2::<tr_variant__Map>() else {
            self.log(TR_LOG_ERROR, b"Unreachable code, please file a bug report");
            return Err(StartError::Unreachable);
        };
        // setup event state
        // RW-31e: libevent threading is initialised before the base (RW-31f: tr_evthread_init is a no-op now; the row is withdrawn in S5)
        <dyn libtransmission::session_thread::tr_session_thread>::tr_evthread_init();
        live.base = EventBase::new();
        // errno is captured where the failure happens, before any guard drop can touch it
        let mut error_code = libtransmission::shim::errno();
        if let Some(base) = &live.base {
            match crate::daemon_posix::SigGuard::new(base.base, self, &[libc::SIGHUP, libc::SIGINT, libc::SIGTERM]) {
                Ok(sig) => live.sig = Some(sig),
                Err(code) => error_code = code,
            }
        }
        if live.sig.is_none() {
            // [deviation: daemon.201]
            let errmsg = libtransmission::shim::fmt_runtime(__!(b"Couldn't initialize daemon: {error} ({error_code})"), &[("error", &libtransmission::shim::B(&tr_strerror(error_code))), ("error_code", &error_code)]);
            self.log(TR_LOG_ERROR, &errmsg);
            return Err(StartError::Init);
        }
        const LOCK_PATIENCE: std::time::Duration = std::time::Duration::from_secs(15);
        const LOCK_RETRY_INTERVAL: std::time::Duration = std::time::Duration::from_secs(1);
        self.wait_for_config_lock(LOCK_PATIENCE, LOCK_RETRY_INTERVAL);
        // [deviation: daemon.260] BUG-89 (UB-daemon-002): the RPC callback is passed to the init, so it is set before the RPC
        // server (started inside the init) can answer; upstream calls tr_sessionSetRPCCallback after tr_sessionInit returned.
        // `self.stop` is a field of the daemon in its stable Box, which outlives the session (the guard, or the contended
        // path below, closes the session, joining its thread, before start returns).
        let stop_arg = &self.stop as *const StopHandle as *mut c_void;
        let session = SessionRef(tr_sessionInitWithRPCCallback(&self.config_dir, true, &self.settings, Some(on_rpc_callback), stop_arg));
        #[cfg(debug_assertions)]
        bug89_test_gap();
        // [deviation: daemon.203]
        tr_logAddInfo!(libtransmission::shim::fmt_runtime(__!(b"Loading settings from '{path}'"), &[("path", &libtransmission::shim::B(&self.config_dir))]));
        let contended = session.config_dir_is_contended();
        if contended != Ok(false) {
            // [deviation: daemon.204]
            let errmsg = libtransmission::shim::fmt_runtime(__!(b"Another process is already using '{path}'."), &[("path", &libtransmission::shim::B(&self.config_dir))]);
            // [deviation: daemon.261] a refused post (Err) is its own error and exit, StartError::Init; the close below is the same for both
            if contended.is_err() {
                self.log(TR_LOG_ERROR, b"Couldn't check the config dir lock: the session thread did not answer");
            } else {
                self.log(TR_LOG_ERROR, &errmsg);
            }
            // SAFETY: the session was just created and is closed only here (a contended or unanswering session is never saved).
            unsafe { tr_sessionClose(session.0, 1) };
            return Err(if contended.is_err() { StartError::Init } else { StartError::ConfigDirContended });
        }
        if !session.save_settings(&self.config_dir, &self.settings) {
            // [deviation: daemon.261]
            self.log(TR_LOG_ERROR, b"Couldn't save settings: the session thread did not run the save");
        }
        live.session = Some(SessionGuard { session, rt: self });
        let pidfile_name = map.value_if::<&[u8]>(TR_KEY_pidfile).unwrap_or(b"");
        if !pidfile_name.is_empty() {
            let out = std::process::id().to_string();
            // [deviation: daemon.252] pidfile write and close are checked; on failure the file is removed (BUG-52, A14-B12)
            match write_pidfile(pidfile_name, out.as_bytes()) {
                Ok(()) => {
                    // [deviation: daemon.205]
                    tr_logAddInfo!(libtransmission::shim::fmt_runtime(__!(b"Saved pidfile '{path}'"), &[("path", &libtransmission::shim::B(pidfile_name))]));
                    live.pidfile = Some(PidFile(pidfile_name.to_vec()));
                }
                Err(failure) => {
                    if failure.created {
                        let _ = std::fs::remove_file(<std::ffi::OsStr as std::os::unix::ffi::OsStrExt>::from_bytes(pidfile_name));
                    }
                    // [deviation: daemon.206]
                    tr_logAddError!(libtransmission::shim::fmt_runtime(__!(b"Couldn't save '{path}': {error} ({error_code})"), &[("path", &libtransmission::shim::B(pidfile_name)), ("error", &libtransmission::shim::B(failure.error.message())), ("error_code", &failure.error.code())]));
                }
            }
        }
        if map.value_if::<bool>(TR_KEY_rpc_authentication_required).unwrap_or(false) {
            tr_logAddInfo!(__!(b"Requiring authentication").to_vec());
        }
        self.session.set(Some(session));
        if self.seen_hup.get() {
            self.reconfigure();
        }
        self.run(&mut live, map, session);

        // [deviation: daemon.254] printf to C stdout becomes bprint! (the same C stdout stream, D-045); a failed write is recorded for output_exit_code
        bprint!("Closing transmission session...");
        live.watchdir = None;
        live.status = None;
        live.sig = None;
        live.base = None;
        live.session = None; // saves the settings, closes the session
        pumpLogMessages(&self.log_stream.borrow());
        // [deviation: daemon.254] printf to C stdout becomes bprint! (the same C stdout stream, D-045); a failed write is recorded for output_exit_code
        bprint!(" done.\n");
        live.pidfile = None;
        Ok(())
    }

    /// Watch dir, torrent load, status timer and the event loop. A failure to create the status event or to run the
    /// loop is logged and falls through to the normal shutdown (as the `goto CLEANUP` of the 1:1 code did).
    // [deviation: daemon.200] `goto CLEANUP` becomes an early return from run(); start() then runs the shutdown.
    fn run<'a>(&'a self, live: &mut Live<'a>, map: &tr_variant__Map, session: SessionRef) {
        let base = live.base.as_ref().map_or(std::ptr::null_mut(), |b| b.base);
        if map.value_if::<bool>(TR_KEY_watch_dir_enabled).unwrap_or(false) {
            let force_generic = map.value_if::<bool>(TR_KEY_watch_dir_force_generic).unwrap_or(false);
            let dir = map.value_if::<&[u8]>(TR_KEY_watch_dir).unwrap_or(b"");
            if !dir.is_empty() {
                // [deviation: daemon.207]
                tr_logAddInfo!(libtransmission::shim::fmt_runtime(__!(b"Watching '{path}' for new torrent files"), &[("path", &libtransmission::shim::B(dir))]));
                let handler: libtransmission::watchdir::Watchdir__Callback = Box::new(move |dirname: &[u8], basename: &[u8]| onFileAdded(session, dirname, basename));
                let mut timer_maker = libtransmission::timer_ev::EvTimerMaker::new(base);
                live.watchdir = if force_generic { <dyn libtransmission::watchdir::Watchdir>::create_generic(dir, handler, &mut timer_maker, <dyn libtransmission::watchdir::Watchdir>::generic_rescan_interval() /* default argument of Watchdir::create_generic (watchdir.h:60) */) } else { <dyn libtransmission::watchdir::Watchdir>::create(dir, handler, &mut timer_maker, base) };
            }
        }
        {
            let start_paused = map.value_if::<bool>(TR_KEY_start_paused).unwrap_or(false);
            // [deviation: daemon.262] BUG-107 G3: the ctor is made, set and used on the session thread (tr_sessionLoadTorrents runs inline there)
            let loaded = with_new_ctor(session, move |p, ctor| {
                if start_paused {
                    libtransmission::torrent_ctor::tr_ctorSetPaused(ctor, libtransmission::transmission::TR_FORCE, true);
                }
                // SAFETY: `p` is the live session and ctor a live tr_ctor; this runs on the session thread, as tr_sessionLoadTorrents requires.
                unsafe { tr_sessionLoadTorrents(p, ctor) }
            });
            if loaded.is_err() {
                // [deviation: daemon.262]
                self.log(TR_LOG_ERROR, b"Couldn't load the torrents: the session thread did not run the load");
            }
        }
        // RW-31f S4a: the status event is a repeating 1-s EvTimerMaker timer on the daemon base (upstream: event_new with
        // EV_PERSIST + event_add of one second); its closure runs status_tick on main, inside dispatch below.
        let Some(mut status) = libtransmission::timer_ev::EvTimerMaker::new(base).create() else {
            let error_code = libtransmission::shim::errno();
            // [deviation: daemon.208]
            tr_logAddError!(libtransmission::shim::fmt_runtime(__!(b"Couldn't create event: {error} ({error_code})"), &[("error", &libtransmission::shim::B(&tr_strerror(error_code))), ("error_code", &error_code)]));
            return;
        };
        // [deviation: timer.002] BUG-95: the timer callback must be Send; the pointer travels as a SendPtr (a bare address)
        let rt = libtransmission::shim::SendPtr::new(self as *const DaemonRt as *mut DaemonRt);
        status.set_callback(Box::new(move || {
            // SAFETY: `live` is a local of start(&self) and outlives the timer; the timer is dropped before it returns, at `live.status = None;` (the explicit teardown block, which runs before `live` itself goes out of scope), so `self` is live whenever the closure can run. The closure runs only on main, the daemon loop thread, inside EventBase::dispatch (the timer's base is the daemon base); DaemonRt is used through shared references only (Cell/RefCell fields, main only).
            status_tick(unsafe { &*rt.get() });
        }));
        // [deviation: daemon.209] RW-31f S4a: the 1:1 event_add failure ("Couldn't add event") has no path: arming the timer cannot fail (S5 rewords or withdraws the row)
        libtransmission::timer::Timer::start_repeating(&mut *status, libtransmission::shim::milliseconds(1000)); // 1 second
        live.status = Some(status);
        if live.base.as_ref().map_or(-1, EventBase::dispatch) == -1 {
            let error_code = libtransmission::shim::errno();
            // [deviation: daemon.210]
            tr_logAddError!(libtransmission::shim::fmt_runtime(__!(b"Couldn't launch daemon event loop: {error} ({error_code})"), &[("error", &libtransmission::shim::B(&tr_strerror(error_code))), ("error_code", &error_code)]));
        }
    }

    /// Reads the settings and arguments. `Err(Exit)` when the daemon must not start (`-V`, `-d`, usage, bad option).
    pub fn init(&mut self, args: &[&std::ffi::CStr], foreground: &mut bool) -> Result<(), Exit> {
        self.config_dir = getConfigDir(args);
        self.settings = load_settings(&self.config_dir);
        // [deviation: daemon.213] C++ leaves it indeterminate; parse_args writes it
        let mut dump_settings = false;
        self.parse_args(args, &mut dump_settings, foreground)?;
        if *foreground && matches!(*self.log_stream.borrow(), LogSink::None) {
            // [deviation: daemon.256] stderr is LogSink::Stderr.
            *self.log_stream.borrow_mut() = LogSink::Stderr;
        }
        if dump_settings {
            // [deviation: daemon.211]
            bprint!("{}\n", libtransmission::shim::B(&tr_variant_serde::json().to_string(&self.settings)));
            return Err(Exit(0));
        }
        Ok(())
    }

    pub fn handle_error(&self, error: &tr_error) {
        // [deviation: daemon.212]
        let errmsg = bformat!("Couldn't daemonize: {} ({})", libtransmission::shim::B(error.message()), error.code());
        self.log(TR_LOG_ERROR, &errmsg);
    }
}

/// Why the pid file could not be saved. `created` tells whether the file was opened, so the caller removes it.
pub(crate) struct PidFileFailure {
    pub(crate) created: bool,
    pub(crate) error: tr_error,
}

/// Writes `pid` to the pid file at `path` (BUG-52, A14-B12). Fails when the file cannot be opened, written in full, or closed.
pub(crate) fn write_pidfile(path: &[u8], pid: &[u8]) -> Result<(), PidFileFailure> {
    let mut error = tr_error::new();
    let path = shim::strings::c_str(path);
    let fp: tr_sys_file_t = tr_sys_file_open(path.as_ptr(), (TR_SYS_FILE_WRITE.0 as i32) | (TR_SYS_FILE_CREATE.0 as i32) | (TR_SYS_FILE_TRUNCATE.0 as i32), 0o666, Some(&mut error));
    if fp == TR_BAD_SYS_FILE {
        return Err(PidFileFailure { created: false, error });
    }
    let mut written: u64 = 0;
    // [deviation: daemon.280] BUG-114: a short write is continued until the whole pid is written or a write makes no progress
    let mut wrote = tr_sys_file_write(fp, pid, Some(&mut written), Some(&mut error));
    while wrote && written > 0 && written < pid.len() as u64 {
        let mut more: u64 = 0;
        wrote = tr_sys_file_write(fp, &pid[written as usize..], Some(&mut more), Some(&mut error));
        if more == 0 {
            break;
        }
        written = written.wrapping_add(more);
    }
    let closed = tr_sys_file_close(fp, Some(&mut error));
    if wrote && closed && written == pid.len() as u64 {
        return Ok(());
    }
    if error.message().is_empty() {
        error.set(libc::ENOSPC, b"short write to pidfile".to_vec());
    }
    Err(PidFileFailure { created: true, error })
}

fn tr_main(args: &[&std::ffi::CStr]) -> i32 {
    tr_lib_init();
    tr_locale_set_global(c"");
    let mut foreground = false;
    // The daemon lives in a Box: its address is handed to libevent (status event, poll-fd callback); the RPC callback gets `&rt.stop`. It must not move.
    let mut rt = Box::new(DaemonRt::default());
    if let Err(Exit(code)) = rt.init(args, &mut foreground) {
        return code;
    }
    match rt.spawn(foreground) {
        Ok(code) => code,
        Err(error) => {
            rt.handle_error(&error);
            1
        }
    }
}

// Entry point: tr_main is called from `fn main` with the process arguments.
pub fn main() -> std::process::ExitCode {
    let args: Vec<std::ffi::CString> = std::env::args_os().map(|arg| std::ffi::CString::new(std::os::unix::ffi::OsStringExt::into_vec(arg)).unwrap()).collect();
    let cargs: Vec<&std::ffi::CStr> = args.iter().map(|arg| arg.as_c_str()).collect();
    let code = tr_main(&cargs);
    // D-1612: a failed write to stdout/stderr turns success into EXIT_FAILURE.
    // [deviation: daemon.254] D-1612: a failed stdout/stderr/log write makes the exit status 1 (BUG-50b)
    // RS-15: the status leaves through `ExitCode` (every code is 0 or 1) instead of `process::exit`.
    std::process::ExitCode::from(libtransmission::shim::strings::output_exit_code(code) as u8)
}

#[cfg(all(test, target_os = "linux"))]
mod pidfile_tests {
    use super::*;

    // BUG-52 (A14-B12): a pid file that cannot be written in full must be reported as not saved.
    #[test]
    fn write_pidfile_reports_full_device() {
        let failure = write_pidfile(b"/dev/full", b"12345").expect_err("a full device must fail");
        assert!(failure.created);
        assert!(!failure.error.message().is_empty());
    }
}

#[cfg(test)]
mod ev_base_tests {
    use super::*;

    // RW-25 fix-up: the published base is cleared before the free, so the RPC session-close callback
    // (session thread, during tr_sessionClose) skips loopexit instead of using a freed base.
    // RW-31e: no base is published any more; stop() is a request (flag + Waker) and touches no base.
    #[test]
    fn stop_after_base_is_freed_is_a_noop() {
        let rt = DaemonRt::default();
        let base = EventBase::new().expect("event base");
        let sig = crate::daemon_posix::SigGuard::new(base.base, &rt, &[]).expect("sig guard");
        assert!(rt.stop.waker.get().is_some());
        rt.stop(); // live base: sets the flag and wakes the Poll (no loopexit off-dispatch)
        drop(sig);
        drop(base);
        assert!(rt.stop.requested.load(Ordering::Acquire));
        rt.stop(); // freed base: must not touch it
    }
}

// RW-31e (C87): a stop from another thread (the RPC session-close path) ends the daemon loop, and stops racing the
// teardown are harmless. No test here installs an action for HUP, INT or TERM or spawns `tr-signals` (`&[]` signals).
#[cfg(test)]
mod rw31e_tests {
    use super::*;
    use crate::daemon_posix::SigGuard;
    use std::sync::atomic::AtomicUsize;
    use std::sync::mpsc;
    use std::time::{Duration, Instant};

    // The leaked DaemonRt of the dispatcher thread, kept reachable for LeakSanitizer (one per test).
    static LEAKED: AtomicUsize = AtomicUsize::new(0);
    static LEAKED_TICK: AtomicUsize = AtomicUsize::new(0);

    // One-shot zero-timeout event: sends the stop handle once dispatch is running (review 3, note 3).
    // SAFETY: arg is the Box<(Sender, &StopHandle)> given to event_base_once by the test; libevent calls this exactly once.
    unsafe extern "C" fn send_addr(_fd: shim::sys::evutil_socket_t, _what: c_short, arg: *mut c_void) {
        // SAFETY: see above; the Box is reclaimed here, once.
        let b = unsafe { Box::from_raw(arg as *mut (mpsc::Sender<&'static StopHandle>, &'static StopHandle)) };
        let _ = b.0.send(b.1);
    }

    // Before RW-31e the cross-thread event_base_loopexit queued on a base that was not notifiable, so dispatch stayed in
    // epoll_wait (FAIL by the 10-s timeout, ci-logs/gr-C87-RW-31e-before.log). Now the stop wakes the daemon's mio Poll.
    // RW-31e session_close fix: the immediate stop from another thread is `request()` (the wake path); the RPC callback
    // now defers to the status tick (rpc_stop_takes_effect_at_the_next_status_tick).
    #[test]
    fn stop_from_another_thread_ends_the_loop() {
        let (addr_tx, addr_rx) = mpsc::channel::<&'static StopHandle>();
        let (rc_tx, rc_rx) = mpsc::channel::<c_int>();
        // The dispatcher is never joined: a hang fails the test by the timeout below and is left to process exit.
        std::thread::spawn(move || {
            // As start() does. The pass does not depend on it: the stop arrives through the Waker, not a base notify.
            <dyn libtransmission::session_thread::tr_session_thread>::tr_evthread_init();
            // DaemonRt is !Sync: only this thread ever holds `&DaemonRt`; the test thread gets `&StopHandle`.
            let rt: &'static DaemonRt = Box::leak(Box::new(DaemonRt::default()));
            LEAKED.store(rt as *const DaemonRt as usize, Ordering::SeqCst);
            let base = EventBase::new().expect("event base");
            let sig = SigGuard::new(base.base, rt, &[]).expect("sig guard");
            let arg = Box::into_raw(Box::new((addr_tx, &rt.stop)));
            let zero = libc::timeval { tv_sec: 0, tv_usec: 0 };
            // SAFETY: base is live; send_addr reclaims arg exactly once; zero outlives the call.
            let once = unsafe { event_base_once(base.base, -1, EV_TIMEOUT as c_short, Some(send_addr), arg as *mut c_void, &zero as *const libc::timeval as *const _) };
            assert_eq!(once, 0);
            let rc = base.dispatch();
            drop(sig);
            drop(base);
            let _ = rc_tx.send(rc);
        });
        let stop = addr_rx.recv_timeout(Duration::from_secs(10)).expect("dispatcher did not start");
        std::thread::sleep(Duration::from_millis(200));
        let t_stop = Instant::now();
        stop.request();
        let rc = rc_rx.recv_timeout(Duration::from_secs(10)).expect("dispatch did not return within 10 s");
        assert_eq!(rc, 0, "dispatch returned {rc} (1 = no events)");
        assert!(t_stop.elapsed() < Duration::from_secs(2), "{:?}", t_stop.elapsed());
    }

    // RW-31e session_close fix (fix A): the RPC session-close (on_rpc_callback, another thread) only stores the flag; the
    // loop ends at the production 1-s status event's first tick, not at once, so the session thread can flush the 200
    // before tr_sessionClose drops the RPC server (the reference's order and timing). Before the fix the Waker woke main
    // at once and dispatch returned about 200 ms after the status event was added. The 900-ms bound leaves room for
    // libevent's coarse monotonic clock.
    #[test]
    fn rpc_stop_takes_effect_at_the_next_status_tick() {
        let (addr_tx, addr_rx) = mpsc::channel::<&'static StopHandle>();
        let (rc_tx, rc_rx) = mpsc::channel::<(c_int, Instant, Instant)>();
        // The dispatcher is never joined: a hang fails the test by the timeout below and is left to process exit.
        std::thread::spawn(move || {
            <dyn libtransmission::session_thread::tr_session_thread>::tr_evthread_init();
            // DaemonRt is !Sync: only this thread ever holds `&DaemonRt`; the test thread gets `&StopHandle`.
            let rt: &'static DaemonRt = Box::leak(Box::new(DaemonRt::default()));
            LEAKED_TICK.store(rt as *const DaemonRt as usize, Ordering::SeqCst);
            let base = EventBase::new().expect("event base");
            let sig = SigGuard::new(base.base, rt, &[]).expect("sig guard");
            // As start(): the status event with periodic_update_cb and the daemon as its argument.
            // SAFETY: base is live; rt is leaked ('static) and so outlives the event; the TimerEvent guard frees the event before the base.
            let ev = unsafe { event_new(base.base, -1, EV_PERSIST as c_short, Some(periodic_update_cb), rt as *const DaemonRt as *mut c_void) };
            assert!(!ev.is_null());
            let status = TimerEvent(ev);
            let arg = Box::into_raw(Box::new((addr_tx, &rt.stop)));
            let zero = libc::timeval { tv_sec: 0, tv_usec: 0 };
            // SAFETY: base is live; send_addr reclaims arg exactly once; zero outlives the call.
            let once = unsafe { event_base_once(base.base, -1, EV_TIMEOUT as c_short, Some(send_addr), arg as *mut c_void, &zero as *const libc::timeval as *const _) };
            assert_eq!(once, 0);
            let one_sec = libc::timeval { tv_sec: 1, tv_usec: 0 };
            let t_add = Instant::now();
            // SAFETY: status.0 is the live event created above; one_sec outlives the call.
            assert_eq!(unsafe { event_add(status.0, &one_sec as *const libc::timeval as *const _) }, 0);
            let rc = base.dispatch();
            let t_return = Instant::now();
            drop(status);
            drop(sig);
            drop(base);
            let _ = rc_tx.send((rc, t_add, t_return));
        });
        let stop = addr_rx.recv_timeout(Duration::from_secs(10)).expect("dispatcher did not start");
        std::thread::sleep(Duration::from_millis(200));
        let t_stop = Instant::now();
        on_rpc_callback(std::ptr::null_mut(), TR_RPC_SESSION_CLOSE, std::ptr::null_mut(), stop as *const StopHandle as *mut c_void);
        let (rc, t_add, t_return) = rc_rx.recv_timeout(Duration::from_secs(10)).expect("dispatch did not return within 10 s");
        assert_eq!(rc, 0, "dispatch returned {rc} (1 = no events)");
        let after_add = t_return.duration_since(t_add);
        let after_stop = t_return.duration_since(t_stop);
        assert!(after_add >= Duration::from_millis(900), "the RPC stop ended the loop before the first status tick: {after_add:?} after the add, {after_stop:?} after the stop");
        assert!(after_stop < Duration::from_secs(3), "{after_stop:?}");
    }

    struct SetOnDrop<'a>(&'a AtomicBool);
    impl Drop for SetOnDrop<'_> {
        fn drop(&mut self) {
            self.0.store(true, Ordering::Release);
        }
    }

    // DEV daemon.257: stop requests racing the teardown (SigGuard and base dropped) and continuing after it. Each round has
    // a fresh DaemonRt (fresh StopHandle, empty OnceLock); late requests hit the round's own Waker eventfd. Pinned under ASan.
    #[test]
    fn stop_racing_teardown_is_harmless() {
        <dyn libtransmission::session_thread::tr_session_thread>::tr_evthread_init();
        for round in 0..200 {
            let rt = DaemonRt::default();
            let done = AtomicBool::new(false);
            std::thread::scope(|s| {
                let stop = &rt.stop;
                let done_ref = &done;
                s.spawn(move || {
                    while !done_ref.load(Ordering::Acquire) {
                        stop.request();
                        std::thread::yield_now();
                    }
                });
                let _done = SetOnDrop(&done);
                let base = EventBase::new().expect("event base");
                let sig = SigGuard::new(base.base, &rt, &[]).expect("sig guard");
                let rc = base.dispatch();
                drop(sig);
                drop(base);
                assert_eq!(rc, 0, "round {round}");
            });
        }
    }
}
