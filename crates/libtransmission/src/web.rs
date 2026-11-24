use crate::*;
//@ rewritten-from: libtransmission/web.h
//@ rewritten-from: libtransmission/web.cc
// RW-09: tr_web on the `curl` crate (PLAN §4: the 1:1 text is retrievable at last-1to1:cc24c5dd).
//
// Design. `tr_web` owns an `Arc<Shared>` and the curl thread. `Shared` holds what both sides touch: the mediator, the
// immutable curl settings, the shutdown deadline (atomic) and, under one mutex, the queue of tasks not started yet and
// the number of tasks that run. Everything libcurl lives on the curl thread, in `Worker`: the `Multi`, the share handle,
// the running transfers (`Easy2Handle<TaskHandler>` keyed by a token) and the pool of idle easy handles per host. The
// libcurl callbacks are `TaskHandler` methods (write, header, open_socket); a bandwidth pause is `WriteError::Pause`.
//
// Threads. A `Task` is built on the caller's thread (NW-B3: the mediator's proxy and bind addresses are read there, before
// the queue lock is taken) and moved to the curl thread through the queue, so it is `Send`; the done function is `Send`
// (UNS-06: the compiler checks what the curl thread may drop). Pending done functions are run, not dropped, at shutdown:
// the deadline turns every running task into a 408 answer and `Mediator::run` hands it to the session thread.
use crate::log::*;
use crate::shim::*;
use crate::utils::*;
use crate::web_utils::*;
use curl::easy::{Easy2, Handler, HttpVersion, IpResolve, WriteError};
use curl::multi::{Easy2Handle, Multi};
use std::collections::{BTreeMap, HashMap, VecDeque};
use std::ffi::c_int;
use std::os::fd::IntoRawFd;
use std::sync::atomic::{AtomicI64, Ordering};
use std::sync::{Arc, Condvar, Mutex, MutexGuard, PoisonError};
use std::time::Duration;

// ---
// web.h

/// The response passed to the fetch done function.
#[derive(Clone, Debug, Default)]
pub struct tr_web__FetchResponse {
    pub status: i64, // http server response, e.g. 200
    pub body: Vec<u8>,
    pub primary_ip: Vec<u8>,
    pub did_connect: bool,
    pub did_timeout: bool,
}
impl tr_web__FetchResponse {
    pub fn new() -> Self {
        Self::default()
    }
}

/// Called when a fetch is done. `Send`: a pending request is dropped on the curl thread when its web object goes away.
pub type tr_web__FetchDoneFunc = Box<dyn FnMut(&tr_web__FetchResponse) + Send>;

#[repr(transparent)]
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Debug, Default)]
pub struct tr_web__FetchOptions__IPProtocol(pub u8);
impl tr_web__FetchOptions__IPProtocol {
    pub const ANY: tr_web__FetchOptions__IPProtocol = tr_web__FetchOptions__IPProtocol(0);
    pub const V4: tr_web__FetchOptions__IPProtocol = tr_web__FetchOptions__IPProtocol(1);
    pub const V6: tr_web__FetchOptions__IPProtocol = tr_web__FetchOptions__IPProtocol(2);
}

/// State owned by a fetch done closure that is touched and dropped only on the session thread, in the run path.
/// If the closure is dropped unrun (web shutdown on the curl thread, a torn-down job queue) the state is leaked, never
/// dropped there, as upstream where it is a raw `done_func_user_data` that nothing frees (UNS-06).
pub struct LeakUnrun<T>(Option<T>);
// SAFETY: moving a `LeakUnrun` to another thread and dropping it there only leaks the state (`Drop` forgets it), so no
// `T` is ever dropped or touched off its thread by the move; the holder reads or takes the state (`Deref`, `take`) only on
// the thread the state belongs to, the session thread in the done closure's run path (the contract above).
unsafe impl<T> Send for LeakUnrun<T> {}
impl<T> LeakUnrun<T> {
    pub fn new(v: T) -> Self {
        Self(Some(v))
    }
    /// Takes the state out; the caller (the run path, on the session thread) then owns and drops it.
    pub fn take(&mut self) -> Option<T> {
        self.0.take()
    }
    /// Drops the state now; call only from the run path on the session thread.
    pub fn release(&mut self) {
        drop(self.0.take());
    }
}
impl<T> Drop for LeakUnrun<T> {
    fn drop(&mut self) {
        // unrun state is leaked, not dropped on whichever thread drops the closure
        std::mem::forget(self.0.take());
    }
}
impl<T> std::ops::Deref for LeakUnrun<T> {
    type Target = T;
    fn deref(&self) -> &T {
        self.0.as_ref().expect("state already released")
    }
}
impl<T> std::ops::DerefMut for LeakUnrun<T> {
    fn deref_mut(&mut self) -> &mut T {
        self.0.as_mut().expect("state already released")
    }
}

pub struct tr_web__FetchOptions {
    /// the URL to fetch
    pub url: Vec<u8>,
    /// called with the response when done; it owns its state (captured by the closure), run once and dropped after it ran
    pub done_func: Option<tr_web__FetchDoneFunc>,
    /// if you need to set multiple cookies, set them all using a single option concatenated like this: "name1=content1; name2=content2;"
    pub cookies: Option<Vec<u8>>,
    /// if set, bytes [range->first...range->second] are requested
    pub range: Option<(u64, u64)>,
    /// tag used by `Mediator::clamp` to limit some transfers' bandwidth
    pub speed_limit_tag: Option<i32>,
    /// optionally set the underlying sockets' send/receive buffers' size
    pub sndbuf: Option<i32>,
    pub rcvbuf: Option<i32>,
    /// maximum time to wait before timeout
    pub timeout_secs: seconds,
    /// called periodically by the web internals when data is received; runs on the curl thread (webseeds report to tr_bandwidth)
    pub on_data_received: Option<Box<dyn FnMut(usize) + Send>>,
    /// IP protocol to use when making the request
    pub ip_proto: tr_web__FetchOptions__IPProtocol,
}
impl tr_web__FetchOptions {
    pub const DefaultTimeoutSecs: seconds = seconds(120);

    /// Boxes a done function, the compiler checking that it is `Send` (it may be dropped on the curl thread).
    pub fn send_done<F: FnMut(&tr_web__FetchResponse) + Send + 'static>(f: F) -> tr_web__FetchDoneFunc {
        Box::new(f)
    }
    /// `done_func` owns its state (captured by the closure); it is dropped after it ran, or with the request.
    /// The closure must be `Send`: a pending request is dropped on the curl thread when the web object goes away.
    pub fn with_closure<F: FnMut(&tr_web__FetchResponse) + Send + 'static>(url_in: &[u8], done_func_in: F, timeout_secs_in: seconds) -> Self {
        Self {
            url: url_in.to_vec(),
            done_func: Some(Self::send_done(done_func_in)),
            cookies: None,
            range: None,
            speed_limit_tag: None,
            sndbuf: None,
            rcvbuf: None,
            timeout_secs: timeout_secs_in,
            on_data_received: None,
            ip_proto: tr_web__FetchOptions__IPProtocol::ANY,
        }
    }
}

/// Mediates between `tr_web` and its clients. NB: `tr_web` calls these methods from its own thread (the curl thread; the
/// proxy and bind address ones from the thread that calls `fetch`). Overridden methods should take care to be threadsafe.
pub trait tr_web__Mediator {
    /// the location of the cookie file, or None to not use one
    fn cookieFile(&self) -> Option<Vec<u8>> {
        None
    }
    /// IPv4 user public address string, or None to not use one
    fn bind_address_V4(&self) -> Option<Vec<u8>> {
        None
    }
    /// IPv6 user public address string, or None to not use one
    fn bind_address_V6(&self) -> Option<Vec<u8>> {
        None
    }
    /// the preferred user agent, or None to not use one
    fn userAgent(&self) -> Option<&[u8]> {
        None
    }
    /// the number of bytes that should be allowed. See tr_bandwidth::clamp()
    fn clamp(&self, _bandwidth_tag: i32, byte_count: usize) -> usize {
        byte_count
    }
    /// the preferred proxy url
    fn proxyUrl(&self) -> Option<Vec<u8>> {
        None
    }
    /// invoke the user-provided fetch callback
    fn run(&self, mut func: tr_web__FetchDoneFunc, response: tr_web__FetchResponse) {
        func(&response);
    }
    fn now(&self) -> i64 {
        shim::time_now()
    }
}

pub use crate::session::tr_sessionFetch;

// ---
// web.cc

const BandwidthPauseMsec: u64 = 500;
const DnsCacheTimeoutSecs: u64 = 60 * 60;
const MaxRedirects: u32 = 10;
// https://curl.se/libcurl/c/CURLINFO_RESPONSE_CODE.html: "The stored value will be zero if no server response code has been received"
const NoResponseCode: i64 = 0;
const PartialContentResponseCode: i64 = 206;
// A pending shutdown ends the wait so that the loop reaches the exit check. The timeout keeps libcurl's connection cache
// serviced while no tasks are running.
const IdleUpkeepInterval: Duration = Duration::from_secs(1);

/// The libcurl version number, e.g. 0x080901.
fn get_curl_version() -> u32 {
    static VER: std::sync::LazyLock<u32> = std::sync::LazyLock::new(|| curl::Version::get().version_num());
    *VER
}
// https://github.com/curl/curl/issues/10936
fn check_curl_gh10936() -> bool {
    (0x075700 /* 7.87.0 */..=0x080500 /* 8.5.0 */).contains(&get_curl_version())
}
// https://github.com/curl/curl/issues/6312
fn check_curl_gh6312() -> bool {
    (0x074700 /* 7.71.0 */..=0x074a00 /* 7.74.0 */).contains(&get_curl_version())
}

/// The mediator the web object owns (upstream: a reference the caller keeps valid, web.h:176).
struct MediatorRef(Box<dyn tr_web__Mediator + Send + Sync>);
impl MediatorRef {
    fn get(&self) -> &dyn tr_web__Mediator {
        &*self.0
    }
}

/// The data-received callback: called on the curl thread while the transfer runs.
type DataReceivedFn = Box<dyn FnMut(usize) + Send>;

struct Config {
    curl_verbose: bool,
    curl_ssl_verify: bool,
    curl_proxy_ssl_verify: bool,
    curl_avoid_http2: bool, // both related to curl http2 bugs
    curl_ca_bundle: Vec<u8>,
    cookie_file: Vec<u8>,
    user_agent: Vec<u8>,
}

/// A fetch that waits in the queue for the curl thread.
struct Task {
    url: Vec<u8>,
    host: Vec<u8>,
    done_func: Option<tr_web__FetchDoneFunc>,
    cookies: Option<Vec<u8>>,
    range: Option<(u64, u64)>,
    speed_limit_tag: Option<i32>,
    sndbuf: Option<i32>,
    rcvbuf: Option<i32>,
    timeout_secs: seconds,
    on_data_received: Option<DataReceivedFn>,
    ip_proto: tr_web__FetchOptions__IPProtocol,
    // BUG-15a (NW-B3): read from the mediator by `fetch` on the caller's thread, so that the curl thread never calls into the session for them
    proxy_url: Option<Vec<u8>>,
    bind_v4: Option<Vec<u8>>,
    bind_v6: Option<Vec<u8>>,
}
impl Task {
    fn bind_address(&self) -> Option<&Vec<u8>> {
        match self.ip_proto {
            tr_web__FetchOptions__IPProtocol::V4 => self.bind_v4.as_ref(),
            tr_web__FetchOptions__IPProtocol::V6 => self.bind_v6.as_ref(),
            _ => self.bind_v4.as_ref().or(self.bind_v6.as_ref()),
        }
    }
}

struct State {
    queued: VecDeque<Task>,
    /// the number of tasks the curl thread runs (the transfers themselves live on that thread)
    running: usize,
}
impl State {
    fn is_idle(&self) -> bool {
        self.queued.is_empty() && self.running == 0
    }
}

struct Shared {
    mediator: MediatorRef,
    config: Config,
    // if unset: steady-state, all is good
    // if set: do not accept new tasks
    // if set and deadline reached: kill all remaining tasks
    deadline: AtomicI64,
    state: Mutex<State>,
    queued_tasks_cv: Condvar,
}
impl Shared {
    fn lock(&self) -> MutexGuard<'_, State> {
        self.state.lock().unwrap_or_else(PoisonError::into_inner)
    }
    fn deadline_exists(&self) -> bool {
        self.deadline.load(Ordering::SeqCst) != 0
    }
    fn deadline_reached(&self) -> bool {
        self.deadline_exists() && self.deadline.load(Ordering::SeqCst) <= self.mediator.get().now()
    }
}

/// What one transfer needs while libcurl runs it; lives inside the easy handle (the libcurl callbacks reach it).
struct TransferState {
    url: Vec<u8>,
    has_range: bool,
    speed_limit_tag: Option<i32>,
    sndbuf: Option<i32>,
    rcvbuf: Option<i32>,
    on_data_received: Option<DataReceivedFn>,
    body: Vec<u8>,
    /// the status code of the latest response head seen (0 until one arrives): CURLINFO_RESPONSE_CODE as the write callback needs it
    status: i64,
    /// when the transfer was paused for bandwidth (None: not paused)
    paused_at: Option<u64>,
}

/// The libcurl callbacks of every easy handle. The transfer state is replaced for each use of a pooled handle.
struct TaskHandler {
    shared: Arc<Shared>,
    transfer: Option<TransferState>,
}
impl Handler for TaskHandler {
    fn write(&mut self, data: &[u8]) -> Result<usize, WriteError> {
        let bytes_used = data.len();
        let Some(t) = self.transfer.as_mut() else { return Ok(bytes_used) };
        if t.has_range {
            // Test for webservers that don't support partial-content, see GH #4595
            let code = t.status;
            if code != NoResponseCode && code != PartialContentResponseCode {
                tr_logAddWarn!(shim::fmt_runtime(
                    __!(b"Couldn't fetch '{url}': expected HTTP response code {expected_code}, got {actual_code}"),
                    &[("url", &B(&t.url)), ("expected_code", &PartialContentResponseCode), ("actual_code", &code)]
                ));
                // Tell curl to error out. Returning anything that's not `bytes_used` signals an error and causes the
                // transfer to be aborted w/CURLE_WRITE_ERROR.
                return Ok(bytes_used + 1);
            }
        }
        if let Some(tag) = t.speed_limit_tag {
            // If this is more bandwidth than is allocated for this tag, then pause the transfer for a tick. curl will
            // deliver `data` again when the transfer is unpaused.
            if self.shared.mediator.get().clamp(tag, bytes_used) < bytes_used {
                t.paused_at.get_or_insert_with(tr_time_msec);
                return Err(WriteError::Pause);
            }
        }
        t.body.extend_from_slice(data);
        tr_logAddTrace!(bformat!("wrote {} bytes to task {:p}'s buffer", bytes_used, t as *const TransferState));
        if let Some(cb) = t.on_data_received.as_mut() {
            cb(bytes_used);
        }
        Ok(bytes_used)
    }

    // [deviation: web.604]
    fn header(&mut self, data: &[u8]) -> bool {
        if let (Some(t), Some(code)) = (self.transfer.as_mut(), status_of_head_line(data)) {
            t.status = code;
        }
        true
    }

    // [deviation: web.603]
    /// Replaces the sockopt callback: the socket is created as libcurl would, then the buffer sizes are suggested
    /// (the results are ignored: they are suggestions rather than hard requirements, and it's OK for them to fail).
    fn open_socket(&mut self, family: c_int, socktype: c_int, protocol: c_int) -> Option<curl_sys::curl_socket_t> {
        let sock = socket2::Socket::new(family.into(), socktype.into(), Some(protocol.into())).ok()?;
        if let Some(t) = &self.transfer {
            if let Some(buf) = t.sndbuf.and_then(|b| usize::try_from(b).ok()) {
                let _ = sock.set_send_buffer_size(buf);
            }
            if let Some(buf) = t.rcvbuf.and_then(|b| usize::try_from(b).ok()) {
                let _ = sock.set_recv_buffer_size(buf);
            }
        }
        Some(sock.into_raw_fd())
    }
}

/// The status code of an HTTP status line ("HTTP/1.1 206 Partial Content", "HTTP/2 200"), None for any other header line.
fn status_of_head_line(line: &[u8]) -> Option<i64> {
    let rest = line.strip_prefix(b"HTTP/")?;
    let after_version = &rest[rest.iter().position(|b| *b == b' ')?..];
    let digits: Vec<u8> = after_version.iter().skip_while(|b| **b == b' ').take_while(|b| b.is_ascii_digit()).copied().collect();
    std::str::from_utf8(&digits).ok()?.parse().ok()
}

/// The libcurl share handle: cookies, DNS, TLS sessions, connections and the public-suffix list are shared by all easy
/// handles of one web object, which all run on the curl thread. Do *not* share the HSTS cache:
/// https://github.com/transmission/transmission/issues/5199
/// The curl crate has no share API, so this is the one raw corner of the file.
struct Share(*mut curl_sys::CURLSH);
impl Share {
    fn new() -> Self {
        // The values of curl_lock_data; the PSL one is not exported by curl-sys. An option an old libcurl does not know is refused and ignored.
        const SHARED: [c_int; 5] = [
            curl_sys::CURL_LOCK_DATA_COOKIE as c_int,
            curl_sys::CURL_LOCK_DATA_DNS as c_int,
            curl_sys::CURL_LOCK_DATA_SSL_SESSION as c_int,
            curl_sys::CURL_LOCK_DATA_CONNECT as c_int,
            6, // CURL_LOCK_DATA_PSL
        ];
        // SAFETY: plain libcurl calls on the handle `curl_share_init` just returned (null is checked); the handle is owned by `Share`.
        unsafe {
            let sh = curl_sys::curl_share_init();
            if !sh.is_null() {
                for data in SHARED {
                    curl_sys::curl_share_setopt(sh, curl_sys::CURLSHOPT_SHARE, data);
                }
            }
            Self(sh)
        }
    }
    fn attach<H>(&self, easy: &Easy2<H>) {
        if !self.0.is_null() {
            // SAFETY: easy.raw() is a live easy handle; the share handle outlives every handle of the worker (field order of `Worker`).
            unsafe { curl_sys::curl_easy_setopt(easy.raw(), curl_sys::CURLOPT_SHARE, self.0) };
        }
    }
}
impl Drop for Share {
    fn drop(&mut self) {
        if !self.0.is_null() {
            // SAFETY: the handle is owned by this guard; every easy handle that used it is gone (field order of `Worker`).
            let status = unsafe { curl_sys::curl_share_cleanup(self.0) };
            TR_ASSERT!(status == curl_sys::CURLSHE_OK);
        }
    }
}

struct Running {
    handle: Easy2Handle<TaskHandler>,
    host: Vec<u8>,
    done_func: Option<tr_web__FetchDoneFunc>,
    timeout_secs: seconds,
}

/// How a running transfer ends.
enum End {
    Finished,
    TimedOut,
}

/// Everything the curl thread owns. The fields are declared in the order they must be dropped: the transfers and the
/// pooled easy handles first, then the multi handle, then the share handle they use.
struct Worker {
    running: BTreeMap<usize, Running>,
    pool: HashMap<Vec<u8>, Vec<Easy2<TaskHandler>>>,
    multi: Multi,
    share: Share,
    shared: Arc<Shared>,
    next_token: usize,
}

impl Worker {
    // [deviation: web.601]
    fn new(shared: Arc<Shared>) -> Self {
        Self { running: BTreeMap::new(), pool: HashMap::new(), multi: Multi::new(), share: Share::new(), shared, next_token: 0 }
    }

    /// The pooled easy handle of the task's host, or a new one.
    fn get_easy(&mut self, host: &[u8]) -> Easy2<TaskHandler> {
        match self.pool.get_mut(host).and_then(Vec::pop) {
            Some(easy) => easy,
            None => Easy2::new(TaskHandler { shared: self.shared.clone(), transfer: None }),
        }
    }

    /// Sets up the easy handle for the task and adds it to the multi handle; a task that cannot be added ends at once.
    fn start(&mut self, mut task: Task) {
        let mut easy = self.get_easy(&task.host);
        self.init_easy(&mut easy, &task);
        let mut body = Vec::new();
        if let Some((first, last)) = task.range {
            // preallocate the response body buffer
            let _ = body.try_reserve(usize::try_from(last.wrapping_add(1).wrapping_sub(first)).unwrap_or(0));
        }
        easy.get_mut().transfer = Some(TransferState {
            url: task.url.clone(),
            has_range: task.range.is_some(),
            speed_limit_tag: task.speed_limit_tag,
            sndbuf: task.sndbuf,
            rcvbuf: task.rcvbuf,
            on_data_received: task.on_data_received.take(),
            body,
            status: NoResponseCode,
            paused_at: None,
        });
        let token = self.next_token;
        self.next_token = self.next_token.wrapping_add(1);
        match self.multi.add2(easy) {
            Ok(mut handle) => {
                let _ = handle.set_token(token);
                self.running.insert(token, Running { handle, host: task.host, done_func: task.done_func.take(), timeout_secs: task.timeout_secs });
            }
            Err(_) => {
                // [deviation: web.607]
                // libcurl refused the handle (the handle is gone with the error): the task can never run, so it ends like a failed connect
                self.complete(task.done_func.take(), tr_web__FetchResponse::new());
            }
        }
    }

    fn init_easy(&self, e: &mut Easy2<TaskHandler>, task: &Task) {
        let cfg = &self.shared.config;
        self.share.attach(e);
        let _ = e.dns_cache_timeout(Duration::from_secs(DnsCacheTimeoutSecs));
        let _ = e.autoreferer(true);
        let _ = e.accept_encoding("");
        let _ = e.follow_location(true);
        let _ = e.max_redirections(MaxRedirects);
        let _ = e.ip_resolve(match task.ip_proto {
            tr_web__FetchOptions__IPProtocol::V4 => IpResolve::V4,
            tr_web__FetchOptions__IPProtocol::V6 => IpResolve::V6,
            _ => IpResolve::Any,
        });
        // A new or reset handle has no CA file and path of its own, which is what an unverified transfer wants
        if !cfg.curl_ssl_verify {
            let _ = e.ssl_verify_host(false);
            let _ = e.ssl_verify_peer(false);
        } else if !cfg.curl_ca_bundle.is_empty() {
            let _ = e.cainfo(as_path(&cfg.curl_ca_bundle));
        }
        if !cfg.curl_proxy_ssl_verify {
            let _ = e.proxy_ssl_verify_host(false);
            let _ = e.proxy_ssl_verify_peer(false);
        } else if !cfg.curl_ca_bundle.is_empty() {
            set_bytes_opt(e, curl_sys::CURLOPT_PROXY_CAINFO, &cfg.curl_ca_bundle);
        }
        if !cfg.user_agent.is_empty() {
            set_bytes_opt(e, curl_sys::CURLOPT_USERAGENT, &cfg.user_agent);
        }
        // [deviation: web.605]
        let _ = e.timeout(Duration::from_secs(u64::try_from(task.timeout_secs.count()).unwrap_or(0)));
        set_bytes_opt(e, curl_sys::CURLOPT_URL, &task.url);
        let _ = e.verbose(cfg.curl_verbose);
        if let Some(addr) = task.bind_address() {
            set_bytes_opt(e, curl_sys::CURLOPT_INTERFACE, addr);
        }
        if let Some(cookies) = &task.cookies {
            set_bytes_opt(e, curl_sys::CURLOPT_COOKIE, cookies);
        }
        if !cfg.cookie_file.is_empty() {
            let _ = e.cookie_file(as_path(&cfg.cookie_file));
        }
        // a null proxy (none from the mediator) lets libcurl use its own defaults: what a new or reset handle does
        if let Some(proxy_url) = &task.proxy_url {
            set_bytes_opt(e, curl_sys::CURLOPT_PROXY, proxy_url);
        }
        if let Some((first, last)) = task.range {
            // don't bother asking the server to compress webseed fragments
            let _ = e.accept_encoding("identity");
            let _ = e.http_content_decoding(false);
            // set the range request
            let _ = e.range(&format!("{first}-{last}"));
        }
        if cfg.curl_avoid_http2 {
            let _ = e.http_version(HttpVersion::V11);
        }
    }

    /// Hands the response to the mediator (it runs the done function) and takes the task out of the running count.
    fn complete(&self, done_func: Option<tr_web__FetchDoneFunc>, response: tr_web__FetchResponse) {
        if let Some(func) = done_func {
            self.shared.mediator.get().run(func, response);
        }
        let mut st = self.shared.lock();
        st.running = st.running.saturating_sub(1);
    }

    /// Ends the transfer: reads its result, removes it from the multi handle, runs its done function and pools the easy handle.
    fn end(&mut self, token: usize, how: End) {
        let Some(Running { mut handle, host, done_func, timeout_secs }) = self.running.remove(&token) else { return };
        let mut response = tr_web__FetchResponse::new();
        match how {
            End::Finished => {
                response.status = handle.response_code().map_or(0, i64::from);
                let req_bytes_sent = handle.request_size().unwrap_or(0);
                let total_time = handle.total_time().unwrap_or_default();
                response.did_connect = response.status > 0 || req_bytes_sent > 0;
                response.did_timeout = response.status == 0 && total_time.as_secs_f64() >= timeout_secs.count() as f64;
                response.primary_ip = handle.primary_ip().ok().flatten().unwrap_or("").as_bytes().to_vec();
            }
            End::TimedOut => {
                response.status = 408; // request timed out
                response.did_timeout = true;
            }
        }
        if let Some(t) = handle.get_mut().transfer.take() {
            response.body = t.body;
        }
        let removed = self.multi.remove2(handle);
        self.complete(done_func, response);
        if let Ok(mut easy) = removed {
            // keep the easy handle for the next fetch to this host
            easy.reset();
            self.pool.entry(host).or_default().push(easy);
        }
    }

    fn resume_paused_tasks(&mut self) {
        let now = tr_time_msec();
        for running in self.running.values_mut() {
            let due = running.handle.get_ref().transfer.as_ref().and_then(|t| t.paused_at).is_some_and(|at| at.wrapping_add(BandwidthPauseMsec) < now);
            if due {
                // N.B. The pause mark *MUST* be cleared before unpausing, because unpausing may call the write
                // callback synchronously, which might pause the transfer again.
                if let Some(t) = running.handle.get_mut().transfer.as_mut() {
                    t.paused_at = None;
                }
                let _ = running.handle.unpause_write();
            }
        }
    }

    /// The thread started by `tr_web::create` runs this function.
    fn run(&mut self) {
        let mut repeats: u32 = 0;
        loop {
            if self.shared.deadline_reached() {
                while let Some(token) = self.running.keys().next().copied() {
                    self.end(token, End::TimedOut);
                }
            }

            let queued = {
                let shared = self.shared.clone();
                let mut st = shared.lock();
                // is_idle() tests under the lock, deadline_exists() is atomic: a store of the deadline is made under the lock too
                if st.is_idle() && !shared.deadline_exists() {
                    st = shared.queued_tasks_cv.wait_timeout_while(st, IdleUpkeepInterval, |st| st.is_idle() && !shared.deadline_exists()).unwrap_or_else(PoisonError::into_inner).0;
                }
                if shared.deadline_exists() && st.is_idle() {
                    break;
                }
                // add queued tasks (the running count rises under the lock, so the web object never looks idle in between)
                let queued = std::mem::take(&mut st.queued);
                st.running += queued.len();
                queued
            };
            for task in queued {
                self.start(task);
            }

            self.resume_paused_tasks();

            // Adapted from https://curl.se/libcurl/c/curl_multi_wait.html docs. 'numfds' being zero means either a
            // timeout or no file descriptors to wait for. Try timeout on first occurrence, then assume no file
            // descriptors and no file descriptors to wait for means wait for 100 milliseconds.
            let numfds = self.multi.wait(&mut [], Duration::from_millis(1000)).unwrap_or(0);
            if numfds == 0 {
                repeats = repeats.wrapping_add(1);
                if repeats > 1 {
                    std::thread::sleep(Duration::from_millis(100));
                }
            } else {
                repeats = 0;
            }

            // nonblocking update of the tasks
            let _ = self.multi.perform();

            // process any tasks that just finished
            let mut finished = Vec::new();
            self.multi.messages(|msg| {
                if msg.result().is_some() {
                    if let Ok(token) = msg.token() {
                        finished.push(token);
                    }
                }
            });
            for token in finished {
                self.end(token, End::Finished);
            }
        }
    }
}

// the bytes up to the first NUL, as a C string: what C++ `std::string::c_str()` hands libcurl
fn url_cstring(url: &[u8]) -> std::ffi::CString {
    let end = url.iter().position(|&b| b == 0).unwrap_or(url.len());
    std::ffi::CString::new(&url[..end]).unwrap_or_default()
}
// A string option byte-exact: the crate's setters take a `&str`, which would turn a non-UTF-8 byte into U+FFFD
fn set_bytes_opt<H>(e: &Easy2<H>, opt: curl_sys::CURLoption, value: &[u8]) {
    let c = url_cstring(value);
    // SAFETY: e.raw() is a live easy handle; `opt` is a string option (URL, USERAGENT, COOKIE, PROXY, INTERFACE, PROXY_CAINFO) that takes a NUL-terminated string, which libcurl copies before returning.
    unsafe { curl_sys::curl_easy_setopt(e.raw(), opt, c.as_ptr()) };
}
fn as_path(bytes: &[u8]) -> &std::path::Path {
    std::path::Path::new(<std::ffi::OsStr as std::os::unix::ffi::OsStrExt>::from_bytes(bytes))
}

pub struct tr_web {
    shared: Arc<Shared>,
    curl_thread: Option<std::thread::JoinHandle<()>>,
}

impl tr_web {
    /// The libcurl version number the web layer runs on (announcer_http's workaround for libcurl before 7.77.0 reads it).
    pub fn curl_version_num() -> u32 {
        get_curl_version()
    }

    // [deviation: web.613] upstream's `create(Mediator&)` (web.h:176) takes a reference the caller keeps valid; here the web object owns the mediator (RW-19c S4, A106)
    /// The web object owns its mediator; the mediator must be `Send + Sync` because the curl thread calls `now`, `clamp`
    /// and `run`.
    pub fn create(mediator: Box<dyn tr_web__Mediator + Send + Sync>) -> Box<tr_web> {
        let curl_version_num = get_curl_version();
        if curl_version_num == 0x080901 {
            tr_logAddWarn!(__!(b"Consider upgrading your curl installation.").to_vec());
            tr_logAddWarn!(shim::fmt_runtime(__!(b"curl {curl_version} is prone to SIGPIPE crashes. {details_url}"), &[("curl_version", &B(b"8.9.1")), ("details_url", &B(b"https://github.com/transmission/transmission/issues/7035"))]));
        }
        if curl_version_num == 0x080B01 {
            tr_logAddWarn!(__!(b"Consider upgrading your curl installation.").to_vec());
            tr_logAddWarn!(shim::fmt_runtime(__!(b"curl {curl_version} is prone to an eventfd double close vulnerability that might cause SIGABRT crashes for the transmission-daemon systemd service. {details_url}"), &[("curl_version", &B(b"8.11.1")), ("details_url", &B(b"https://curl.se/docs/CVE-2025-0665.html"))]));
        }

        let curl_ca_bundle = tr_env_get_string(b"CURL_CA_BUNDLE", b"");
        let curl_ssl_verify = !tr_env_key_exists_cstr(c"TR_CURL_SSL_NO_VERIFY");
        if curl_ssl_verify {
            let bundle: &[u8] = if curl_ca_bundle.is_empty() { b"none" } else { &curl_ca_bundle };
            tr_logAddInfo!(shim::fmt_runtime(__!(b"Will verify tracker certs using envvar CURL_CA_BUNDLE: {bundle}"), &[("bundle", &B(bundle))]));
            tr_logAddInfo!(__!(b"NB: this only works if you built against libcurl with openssl or gnutls, NOT nss").to_vec());
            tr_logAddInfo!(__!(b"NB: Invalid certs will appear as 'Could not connect to tracker' like many other errors").to_vec());
        }

        let config = Config {
            curl_verbose: tr_env_key_exists_cstr(c"TR_CURL_VERBOSE"),
            curl_ssl_verify,
            curl_proxy_ssl_verify: !tr_env_key_exists_cstr(c"TR_CURL_PROXY_SSL_NO_VERIFY"),
            curl_avoid_http2: check_curl_gh10936() || check_curl_gh6312(),
            curl_ca_bundle,
            cookie_file: mediator.cookieFile().unwrap_or_default(),
            user_agent: mediator.userAgent().map(<[u8]>::to_vec).unwrap_or_default(),
        };
        let mediator = MediatorRef(mediator);
        let shared = Arc::new(Shared { mediator, config, deadline: AtomicI64::new(0), state: Mutex::new(State { queued: VecDeque::new(), running: 0 }), queued_tasks_cv: Condvar::new() });
        let thread_shared = shared.clone();
        // [deviation: web.614] BUG-110: upstream's curl thread is a std::thread, so an exception leaving its function ends the
        // process (std::terminate). The Rust thread would end with the panic discarded at the join in `Drop`, leaving every later fetch
        // queued. The catch at the closure boundary writes one line naming the thread, then aborts (the form of BUG-109, session_thread.018).
        let curl_thread = std::thread::spawn(move || {
            let r = std::panic::catch_unwind(std::panic::AssertUnwindSafe(move || Worker::new(thread_shared).run()));
            if let Err(payload) = r {
                // the payload is never dropped (its Drop could panic again, outside this catch)
                std::mem::forget(payload);
                use std::io::Write;
                let _ = writeln!(std::io::stderr(), "transmission: a panic on the curl thread ({:?}); aborting the process (upstream: std::terminate)", std::thread::current().id());
                std::process::abort()
            }
        });
        Box::new(tr_web { shared, curl_thread: Some(curl_thread) })
    }

    pub fn fetch(&self, options: tr_web__FetchOptions) { // [deviation: web.612] upstream's `void fetch(FetchOptions&&)` is non-const (web.h:96); the Rust form takes `&self` because the task queue is behind the shared state's lock, so a nested fetch from a done function forms only a shared borrow (RW-19c S3)
        let shared = &*self.shared;
        // BUG-99: upstream's fetch reads no mediator value before this test (the mediator reads happen in Task's constructor,
        // after it), so a fetch that arrives once shutdown has begun never reaches the mediator. The Rust form reads the
        // mediator before the lock ([deviation: web.611]), so the test is made here first too; the locked test below stays.
        // The late callers are the session's own API calls racing tr_sessionClose, after the session dropped its ip cache.
        // upstream web.cc:250-253: if (deadline_exists()) // no new tasks once shutdown has begun { return; }
        if shared.deadline_exists() {
            return;
        }
        // [deviation: web.611]
        // BUG-15a (NW-B3): the mediator values are read here, before the queue lock is taken (the mediator may take the
        // session lock; is_idle takes the queue lock under it)
        let med = shared.mediator.get();
        let (proxy_url, bind_v4, bind_v6) = (med.proxyUrl(), med.bind_address_V4(), med.bind_address_V6());
        let host = tr_urlParse(&options.url).map(|parsed| parsed.host.to_vec());

        let mut st = shared.lock();
        if shared.deadline_exists() {
            // no new tasks once shutdown has begun
            return;
        }
        let tr_web__FetchOptions { url, done_func, cookies, range, speed_limit_tag, sndbuf, rcvbuf, timeout_secs, on_data_received, ip_proto } = options;
        let Some(host) = host else {
            // [deviation: web.610]
            // BUG-40 (NW-B2): a URL that does not parse can never be driven by libcurl; it completes at once with status 0
            // and did_connect false, outside the lock (the done function may call fetch)
            drop(st);
            if let Some(func) = done_func {
                med.run(func, tr_web__FetchResponse::new());
            }
            return;
        };
        st.queued.push_back(Task {
            url,
            host,
            done_func,
            cookies,
            range,
            speed_limit_tag,
            sndbuf,
            rcvbuf,
            timeout_secs,
            on_data_received: on_data_received,
            ip_proto,
            proxy_url,
            bind_v4,
            bind_v6,
        });
        shared.queued_tasks_cv.notify_one();
    }

    /// Notify tr_web that it's going to be destroyed soon. New fetch() tasks will be rejected, but already-running tasks
    /// are left alone so that they can finish until the deadline.
    pub fn startShutdown(&mut self, deadline: milliseconds) {
        // Set the deadline under the mutex. The curl thread tests the deadline to decide whether to sleep. An
        // unsynchronized store could land between that test and the sleep and go unnoticed.
        {
            let _st = self.shared.lock();
            self.shared.deadline.store(self.shared.mediator.get().now() + duration_cast::<seconds>(deadline).count(), Ordering::SeqCst);
        }
        self.shared.queued_tasks_cv.notify_one();
    }

    pub fn is_idle(&self) -> bool {
        self.shared.lock().is_idle()
    }
}

// startShutdown(0) itself starts an immediate shutdown before joining the curl thread; the members are then destroyed
impl Drop for tr_web {
    fn drop(&mut self) {
        self.startShutdown(milliseconds(0));
        if let Some(thread) = self.curl_thread.take() {
            // a curl thread that panicked has nothing left to clean up here, and a panic in drop would abort
            let _ = thread.join();
        }
    }
}

#[cfg(test)]
mod rw09_head_line_tests {
    use super::status_of_head_line;

    #[test]
    fn url_bytes_are_kept_up_to_the_first_nul() {
        assert_eq!(super::url_cstring(b"http://h/a\xffb").as_bytes(), b"http://h/a\xffb");
        assert_eq!(super::url_cstring(b"http://h/\0x").as_bytes(), b"http://h/");
        assert_eq!(super::url_cstring(b"").as_bytes(), b"");
    }

    #[test]
    fn status_lines_give_their_code_and_other_header_lines_none() {
        assert_eq!(status_of_head_line(b"HTTP/1.1 206 Partial Content\r\n"), Some(206));
        assert_eq!(status_of_head_line(b"HTTP/1.0 200 OK\r\n"), Some(200));
        assert_eq!(status_of_head_line(b"HTTP/2 200 \r\n"), Some(200));
        assert_eq!(status_of_head_line(b"HTTP/2 404\r\n"), Some(404));
        assert_eq!(status_of_head_line(b"HTTP/1.1 100 Continue\r\n"), Some(100));
        assert_eq!(status_of_head_line(b"HTTP/1.1\r\n"), None);
        assert_eq!(status_of_head_line(b"HTTP/1.1 abc\r\n"), None);
        assert_eq!(status_of_head_line(b"Content-Length: 5\r\n"), None);
        assert_eq!(status_of_head_line(b"\r\n"), None);
        assert_eq!(status_of_head_line(b""), None);
    }
}
