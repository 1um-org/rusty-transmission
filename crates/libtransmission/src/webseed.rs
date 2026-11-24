//@ rewritten-from: libtransmission/webseed.h
//@ rewritten-from: libtransmission/webseed.cc
// RW-10 (B60): webseed.rs rewritten. Last 1:1 text: `last-1to1:eba5bb3c`.
//
// The webseed object is owned by its swarm through a `RootCell` handle (a `Box` of the handle in `tr_swarm::webseeds`);
// the object itself lives in the handle's own `Rc<UnsafeCell>` allocation (RW-19b S9). Everything that happens later
// (fetch done, block arrival, data received, the idle timer) reaches it through `Core`, an `Arc` held by the callbacks:
// `Core` keeps the address of the object while it lives (cleared by `Drop`), and `Core::with_peer` is the one place in
// this file that turns it back into `&mut tr_webseed_impl`. The methods that mutate the object take `&mut self` and return `Steps`: the events to
// publish, the fetches to start and the follow-up work, all run by `run_steps` after the borrow has ended, because a
// published event or a fetch can re-enter the webseed (peer manager, inline mediators).
use crate::bandwidth::*;
use crate::bitfield::*;
use crate::block_info::*;
use crate::peer_common::*;
use crate::peer_mgr::*;
use crate::session::*;
use crate::shim::*;
use crate::timer::*;
use crate::torrent::*;
use crate::tr_assert::*;
use crate::tr_buffer::*;
use crate::tr_macros::*;
use crate::tr_strbuf::*;
use crate::transmission::*;
use crate::utils::*;
use crate::web::*;
use crate::web_utils::*;
use crate::*;
use std::ffi::c_void;
use std::cell::UnsafeCell;
use std::collections::HashSet;
use std::rc::Rc;
use std::sync::atomic::{AtomicPtr, Ordering};
use std::sync::{Arc, Mutex};

/// The webseed's event sink. Every event of a webseed is published on the session thread, `ClientGotPieceData` too
/// (BUG-94: upstream publishes it on the curl thread). The peer pointer is the webseed object's address (RW-19b S9,
/// T6/T9).
pub type tr_peer_callback_webseed = tr_peer_callback_generic;

impl tr_webseed {
    pub(crate) fn new(tor_in: &tr_torrent) -> Self {
        Self { base: tr_peer::new(tor_in) }
    }
}

#[repr(C)]
pub struct tr_webseed {
    pub base: tr_peer,
}

pub trait tr_webseed__virtual: crate::peer_common::tr_peer__virtual {
    fn base(&self) -> &tr_webseed;
    fn base_mut(&mut self) -> &mut tr_webseed;
    fn get_view(&self) -> tr_webseed_view;
}

// ---- the connection limiter -------------------------------------------------------------------------------------

#[derive(Clone, Copy, Debug, Default)]
struct ConnectionLimiter {
    n_tasks_: usize,
    n_consecutive_failures_: usize,
    paused_until_: i64,
}

impl ConnectionLimiter {
    const TimeoutIntervalSecs: i64 = 120;
    const MaxConnections: usize = 4;
    const MaxConsecutiveFailures: usize = ConnectionLimiter::MaxConnections;

    fn new() -> Self {
        Self::default()
    }
    fn task_started(&mut self) {
        self.n_tasks_ = self.n_tasks_.wrapping_add(1);
    }
    fn task_finished(&mut self, success: bool) {
        if !success {
            self.task_failed();
        }
        TR_ASSERT!(self.n_tasks_ > 0);
        self.n_tasks_ = self.n_tasks_.wrapping_sub(1);
    }
    fn got_data(&mut self) {
        TR_ASSERT!(self.n_tasks_ > 0);
        self.n_consecutive_failures_ = 0;
        self.paused_until_ = 0;
    }
    fn slots_available(&self) -> usize {
        if self.is_paused() {
            return 0;
        }
        let max = self.max_connections();
        if self.n_tasks_ >= max {
            return 0;
        }
        max.wrapping_sub(self.n_tasks_)
    }
    fn is_paused(&self) -> bool {
        self.paused_until_ > tr_time()
    }
    fn max_connections(&self) -> usize {
        if self.n_consecutive_failures_ > 0 { 1 } else { ConnectionLimiter::MaxConnections }
    }
    fn task_failed(&mut self) {
        TR_ASSERT!(self.n_tasks_ > 0);
        self.n_consecutive_failures_ = self.n_consecutive_failures_.wrapping_add(1);
        if self.n_consecutive_failures_ >= ConnectionLimiter::MaxConsecutiveFailures {
            self.paused_until_ = tr_time() + ConnectionLimiter::TimeoutIntervalSecs;
        }
    }
}

#[derive(Clone, Copy, Debug, Default)]
pub struct tr_webseed_impl__RequestLimit {
    pub max_spans: usize,
    pub max_blocks: usize,
}

// ---- tasks: a slab with a free list ----------------------------------------------------------------------------

struct Task {
    id: u64,
    blocks: tr_block_span_t,
    end_byte: u64,
    loc: tr_block_info__Location,
    // [gap: std::ratio<5,1> growth factor, see tr_buffer.001]
    content: StackBuffer<{ tr_block_info::BlockSize as usize }, u8>,
}

impl Task {
    fn new(id: u64, tor: &tr_torrent, blocks: tr_block_span_t) -> Self {
        let last = blocks.end.wrapping_sub(1);
        Self {
            id,
            blocks,
            end_byte: tor.block_loc(last).byte.wrapping_add(tor.block_size(last) as u64),
            loc: tor.block_loc(blocks.begin),
            content: StackBuffer::new(),
        }
    }
}

/// A task is named by its slot and a never reused id, so a callback of a task that was stopped (and whose slot was
/// handed to a newer task) finds nothing.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct TaskKey {
    slot: usize,
    id: u64,
}

#[derive(Default)]
struct TaskSlab {
    slots: Vec<Option<Task>>,
    free: Vec<usize>,
    next_id: u64,
}

impl TaskSlab {
    fn insert(&mut self, make: impl FnOnce(u64) -> Task) -> TaskKey {
        self.next_id = self.next_id.wrapping_add(1);
        let task = make(self.next_id);
        let id = task.id;
        let slot = match self.free.pop() {
            Some(slot) => {
                self.slots[slot] = Some(task);
                slot
            }
            None => {
                self.slots.push(Some(task));
                self.slots.len() - 1
            }
        };
        TaskKey { slot, id }
    }
    fn get_mut(&mut self, key: TaskKey) -> Option<&mut Task> {
        self.slots.get_mut(key.slot)?.as_mut().filter(|t| t.id == key.id)
    }
    fn remove(&mut self, key: TaskKey) {
        if self.get_mut(key).is_some() {
            self.slots[key.slot] = None;
            self.free.push(key.slot);
        }
    }
    fn clear(&mut self) {
        self.slots.clear();
        self.free.clear();
    }
    fn is_empty(&self) -> bool {
        self.slots.iter().all(Option::is_none)
    }
}

// ---- Core: what the callbacks hold ------------------------------------------------------------------------------

/// Work to do once the borrow of the webseed has ended.
enum Step {
    Publish(tr_peer_event),
    Fetch(tr_web__FetchOptions),
    /// A block of fetched data, written to the cache on the session thread.
    Block { block: tr_block_index_t, data: Vec<u8> },
    /// The cache write of a fetched block (RW-19b S8a, S9 Q2): after `on_block`'s borrow of the webseed, before its publish.
    CacheWrite { block: tr_block_index_t, data: Vec<u8> },
    /// After the rejection events: the span stops being requested.
    UnsetRequests { begin: tr_block_index_t, end: tr_block_index_t },
    /// After the piece-data event: the connection delivered data.
    GotData,
    Idle,
}
type Steps = Vec<Step>;
/// Steps queued on the session thread by `request_blocks`: the events hold raw pointers (not `Send`), but the steps are
/// made on the session thread, sit in its own queue and run there.
struct QueuedSteps(Steps);
// SAFETY: see the type note; the steps never run on any other thread
unsafe impl Send for QueuedSteps {}

/// The webseed's bandwidth node. A node is an `Arc` of mutex-protected state, and what is not `Send` in it (the weak
/// link to a peer connection) is not touched by the webseed: it only books and reads rates, as the curl thread did
/// before, under the session lock.
struct SendBandwidth(Box<tr_bandwidth>);
// SAFETY: see the type note; every access from here goes through the `Core::bandwidth` mutex
unsafe impl Send for SendBandwidth {}

/// What the curl thread shares with the session thread: the ids of the live tasks, and the connection limiter (which
/// the curl thread no longer touches since BUG-94: `got_data` runs on the session thread). Only ever
/// locked for a short, self-contained step (no other lock and no callback while it is held).
#[derive(Default)]
struct Shared {
    limiter: ConnectionLimiter,
    live: HashSet<u64>,
}

struct Core {
    peer: AtomicPtr<tr_webseed_impl>,
    shared: Mutex<Shared>,
    /// The webseed's bandwidth node: here (not in the object) so the curl thread books data without ever forming a
    /// reference to the object. `Drop` takes it out, so it is released with the webseed as before.
    bandwidth: Mutex<Option<SendBandwidth>>,
    callback: tr_peer_callback_webseed,
    callback_data: usize,
    session: usize,
    tor: usize,
    tor_id: tr_torrent_id_t,
    session_mutex: Arc<RecursiveMutex>,
}

impl Core {
    fn limiter<R>(&self, f: impl FnOnce(&mut ConnectionLimiter) -> R) -> R {
        f(&mut self.shared.lock().unwrap_or_else(|e| e.into_inner()).limiter)
    }
    fn task_live(&self, id: u64) -> bool {
        self.shared.lock().unwrap_or_else(|e| e.into_inner()).live.contains(&id)
    }
    fn bandwidth<R>(&self, f: impl FnOnce(&tr_bandwidth) -> R) -> Option<R> {
        self.bandwidth.lock().unwrap_or_else(|e| e.into_inner()).as_ref().map(|b| f(&b.0))
    }

    /// The one place in this file that turns the stored address back into the object. Session thread (the inline test
    /// mediator would call it on the curl thread, and no webseed test uses one): the curl thread's data callback never
    /// calls it (it uses `Shared` and `bandwidth`); `Drop` clears the address before the object goes. Steps run from
    /// `on_idle` must not free the webseed (true: they are SentRequest and GotRej, which reach only the swarm's wishlist).
    fn with_peer<R>(&self, f: impl FnOnce(&mut tr_webseed_impl) -> R) -> Option<R> {
        let p = self.peer.load(Ordering::Acquire);
        if p.is_null() {
            return None;
        }
        // SAFETY: p is `as_ptr()` of the webseed's `RootCell` (stored in `make_handle`, cleared in `Drop` under the session lock), so its tag comes from the `Rc` allocation through `&UnsafeCell`, which no retag of the swarm's Box reaches (the Box covers the handle only); on the session thread (the inline test mediator would call it on the curl thread, and no webseed test uses one); no reference from `RootCell::get`/`get_mut` and none formed from the published address (GotBlock arm, `has_piece`) is live while `f` runs: those are statement-scoped and none reaches `Core` (`request_blocks` queues its steps); `f` returns its `Steps` before anything is published or fetched, and reaches nothing that touches this webseed or drops its swarm
        Some(f(unsafe { &mut *p }))
    }

    fn publish(&self, event: &tr_peer_event) {
        let p = self.peer.load(Ordering::Acquire);
        if let (Some(callback), false) = (self.callback, p.is_null()) {
            // SAFETY: `p` is the live webseed peer (non-null, checked above) and `callback_data` the swarm registered with it; moved unsafe: the callback type became `unsafe fn` (RS-18)
            unsafe { callback(p as *mut (dyn tr_peer__virtual + 'static), event, self.callback_data as *mut c_void) };
        }
    }

    /// `tr_session::run_in_session_thread` for this webseed's session: inline on the session thread, queued from any
    /// other. Callers: `run_steps`' `Block` step (session thread) and `on_data_received` (curl thread; BUG-94).
    fn run_in_session_thread(&self, f: impl FnOnce() + Send + 'static) {
        // the unit tests' `Core` (`rw10_slab_tests::test_core`) has no session: there the work runs inline
        #[cfg(test)]
        if self.session == 0 {
            return f();
        }
        // SAFETY: `self.session` is the session of this webseed's torrent, and it and its `session_thread_` are live for every call: `run_steps` runs on the session thread (from a done function, a queued closure or the idle timer, all of which run before the session thread is joined and the session freed) (an inline test mediator, P10, would run it on the curl thread: the next clause); `on_data_received` runs on the curl thread, which is joined when the session's `web_` drops, before its `session_thread_` and before the session is freed (field order); every call is made while the webseed is live (`on_data_received` after `task_live` under the session lock, which `Drop` clears under the same lock; `Step::Block` from steps `with_peer` returned), so before the session's teardown drops `peer_mgr_`; the field is used through a place (session.052, as the done hand-off session.603); `f` is `Send + 'static`, owns its data (an `Arc<Core>` and plain values), and runs on the session thread or is dropped unrun after the join
        unsafe { tr_session::run_in_session_thread(self.session as *mut tr_session, f, ()) };
    }
}

fn run_steps(core: &Arc<Core>, steps: Steps) {
    for step in steps {
        match step {
            Step::Publish(event) => core.publish(&event),
            Step::Fetch(options) => {
                // SAFETY: the session outlives the torrent and so every webseed task, as upstream; raw receiver, no `&mut tr_session` is held (D-115(a1))
                unsafe { tr_session::fetch(core.session as *mut tr_session, options) };
            }
            Step::Block { block, data } => {
                let core2 = core.clone();
                // the closure owns its data and finds the webseed through `Core`
                core.run_in_session_thread(move || {
                    if let Some(steps) = core2.with_peer(|ws| ws.on_block(block, data)) {
                        run_steps(&core2, steps);
                    }
                });
            }
            // [deviation: webseed.016]
            Step::CacheWrite { block, data } => {
                let _ = tr_session::cache_write_block(core.session as *mut tr_session, core.tor_id, block, Some(Box::new(data)));
            }
            Step::UnsetRequests { begin, end } => {
                core.with_peer(|ws| ws.base.base.active_requests.unset_span(begin as usize, end as usize));
            }
            Step::GotData => core.limiter(|l| l.got_data()),
            Step::Idle => on_idle(core),
        }
    }
}

fn on_idle(core: &Arc<Core>) {
    let Some(tr_webseed_impl__RequestLimit { max_spans, max_blocks }) = core.with_peer(|ws| if ws.is_banned_ { None } else { Some(ws.max_available_reqs()) }).flatten() else {
        return;
    };
    if max_spans == 0 || max_blocks == 0 {
        return;
    }
    let peer = core.peer.load(Ordering::Acquire);
    // [deviation: webseed.011]
    // SAFETY: tor is the torrent this webseed belongs to and outlives it, as upstream; the peer manager reads the peer through the pointer, which is why no `&mut` to the webseed is live here (D-089 R1), and the webseed is reached through its root cell, not the swarm's Box; the `_raw` form forms no reference to the torrent or the peer that lives across the call (RW-15f item 5)
    let mut spans = unsafe { tr_peerMgrGetNextRequests_raw(core.tor as *const tr_torrent, peer as *const dyn crate::peer_common::tr_peer__virtual, max_blocks) };
    if spans.len() > max_spans {
        spans.resize(max_spans, Default::default());
    }
    if let Some(steps) = core.with_peer(|ws| ws.request_spans(&spans)) {
        run_steps(core, steps);
    }
}

// ---- the root cell -----------------------------------------------------------------------------------------------

/// The webseed's own allocation (RW-19b S9, UNS-06b (d)): the object lives in its own allocation, so retags of the Box
/// that owns the handle (moves, `&mut **webseed`) cover the handle only, and the address `Core` keeps (`as_ptr`) stays
/// valid. No `Clone`: the handle has one owner (the swarm's Box, or a test's), on the session thread.
// [deviation: webseed.014]
pub(crate) struct RootCell<T>(Rc<UnsafeCell<T>>);

impl<T> RootCell<T> {
    pub(crate) fn new(v: T) -> Self {
        Self(Rc::new(UnsafeCell::new(v)))
    }
    pub(crate) fn as_ptr(&self) -> *mut T {
        self.0.get()
    }
    pub(crate) fn get(&self) -> &T {
        // SAFETY: references to the object come only from: `get`/`get_mut` (borrowck keeps them apart); the address `Core` keeps (`as_ptr`), turned into a `&mut` by `Core::with_peer` and by the swarm's GotBlock arm reached from `Core::publish` (peer_mgr.rs blocks_sent_to_client/blame writes), and into a `&` by the `has_piece` closure of `tr_peerMgrGetNextRequests_raw` (from `on_idle`), each statement-scoped on the session thread and none while a `get`/`get_mut` borrow is live; and `Drop`, which `Rc` runs only when the one handle is dropped, so no borrow from it is live. The forwards below hand `get`'s borrow to their callers (`base`, `has`), which use it within one expression (peer_mgr.rs add_strike, maybe_add_strike, the mediator's has_piece fold, count_active_webseeds, tr_peerMgrWebseed)
        unsafe { &*self.0.get() }
    }
    pub(crate) fn get_mut(&mut self) -> &mut T {
        // SAFETY: as `get`, with `&mut self`: no `get` borrow is live; the address paths (`Core::with_peer`, the GotBlock arm via `Core::publish`, the `has_piece` read from `on_idle`) are statement-scoped on the session thread and none runs while this borrow (handed to the caller by `base_mut`, used within one expression in peer_mgr.rs add_strike/maybe_add_strike) is live
        unsafe { &mut *self.0.get() }
    }
}

// ---- the webseed -------------------------------------------------------------------------------------------------

#[repr(C)]
struct tr_webseed_impl {
    pub base: tr_webseed,
    core: Arc<Core>,
    is_banned_: bool,
    have_: tr_bitfield,
    idle_timer_: Option<Box<dyn Timer>>,
    tasks: TaskSlab,
    base_url_c_str: shim::CStrTemp,
    base_url: Vec<u8>,
    // INVARIANT: the torrent of the owning swarm; the webseed is dropped with the swarm before freeTorrent frees the torrent. Core.session is live until the curl thread is joined (closeImplPart2).
    tor: *mut tr_torrent,
}

impl tr_webseed_impl {
    const IdleTimerInterval: seconds = seconds(2);

    pub fn new(tor_in: *mut tr_torrent, url: &[u8], callback_in: tr_peer_callback_webseed, callback_data_in: *mut c_void) -> Self {
        // SAFETY: raw torrent pointer from the swarm that owns the webseed; the torrent is live for the call and outlives the webseed; shared: only reads, and no write is live (T5: the got-metainfo emit holds a protected `&` to a torrent field)
        let tor: &tr_torrent = unsafe { &*tor_in };
        let session = tor.session;
        // SAFETY: the torrent's session is live and outlives the torrent, as upstream; only its mutex and timer maker are used here; shared: only reads, and no write is live
        let session_ref: &tr_session = unsafe { &*session };
        let core = Arc::new(Core {
            peer: AtomicPtr::new(std::ptr::null_mut()),
            shared: Mutex::new(Shared::default()),
            bandwidth: Mutex::new(Some(SendBandwidth(tr_bandwidth::new_shared(Some(tor.bandwidth__2()), false)))),
            callback: callback_in,
            callback_data: callback_data_in as usize,
            session: session as usize,
            tor: tor_in as usize,
            tor_id: tor.id(),
            session_mutex: session_ref.session_mutex_.clone(),
        });
        let idle_core = core.clone();
        let idle_timer = session_ref.timerMaker().create__2(Box::new(move || on_idle(&idle_core)));
        let mut this = Self {
            base: tr_webseed::new(tor),
            core: core.clone(),
            is_banned_: false,
            have_: tr_bitfield::new(tor.piece_count() as usize),
            idle_timer_: idle_timer,
            tasks: TaskSlab::default(),
            // [deviation: webseed.006]
            base_url_c_str: shim::c_str(url),
            base_url: url.to_vec(),
            tor: tor_in,
        };
        this.have_.set_has_all();
        this.idle_timer_.as_mut().unwrap().start_repeating(milliseconds::from(Self::IdleTimerInterval));
        this
    }

    /// Moves the object into its root cell, then publishes the cell's address to `Core` (RW-19b S9).
    fn make_handle(ws: Self) -> RootCell<Self> {
        let cell = RootCell::new(ws);
        cell.get().core.peer.store(cell.as_ptr(), Ordering::Release);
        cell
    }

    // The torrent is a separate object: the borrow is not tied to `self`, so tasks can be changed while it is read.
    fn tor<'a>(&self) -> &'a tr_torrent {
        // SAFETY: the torrent owns the swarm that owns this webseed, so it outlives it, as upstream
        unsafe { &*self.tor }
    }

    fn get_piece_speed(&self, now: u64, dir: tr_direction) -> tr_peer__Speed {
        if dir == TR_DOWN { self.core.bandwidth(|b| b.get_piece_speed(now, dir)).unwrap_or_else(tr_peer__Speed::new) } else { tr_peer__Speed::new() }
    }

    fn get_view(&self) -> tr_webseed_view {
        let is_downloading = !self.tasks.is_empty();
        let speed = self.get_piece_speed(tr_time_msec(), TR_DOWN);
        tr_webseed_view { url: self.base_url_c_str.as_ptr(), is_downloading, download_bytes_per_second: speed.base_quantity() }
    }

    fn active_req_count(&self, dir: tr_direction) -> usize {
        if dir == TR_CLIENT_TO_PEER { self.base.base.active_requests.count() } else { 0 }
    }

    fn display_name(&self) -> Vec<u8> {
        if let Some(parsed) = tr_urlParse(&self.base_url) {
            // [deviation: webseed.001]
            let host: &[u8] = parsed.host;
            return bformat!("{}:{}", shim::B(host), parsed.port);
        }
        self.base_url.clone()
    }

    fn stop(&mut self) {
        self.idle_timer_.as_mut().unwrap().stop();
        // the callbacks of the running tasks find nothing and drop their answers
        self.tasks.clear();
        self.core.shared.lock().unwrap_or_else(|e| e.into_inner()).live.clear();
    }

    fn ban(&mut self) {
        self.is_banned_ = true;
        self.stop();
    }

    fn max_available_reqs(&self) -> tr_webseed_impl__RequestLimit {
        let n_slots = self.core.limiter(|l| l.slots_available());
        if n_slots == 0 {
            return tr_webseed_impl__RequestLimit::default();
        }
        let tor = self.tor();
        if !tor.is_running() || tor.is_done() {
            return tr_webseed_impl__RequestLimit::default();
        }
        const PreferredBlocksPerTask: usize = 64;
        tr_webseed_impl__RequestLimit { max_spans: n_slots, max_blocks: n_slots.wrapping_mul(PreferredBlocksPerTask) }
    }

    /// New tasks for the spans: each span is marked requested and `SentRequest` is published first, then its first fetch is queued.
    fn request_spans(&mut self, block_spans: &[tr_block_span_t]) -> Steps {
        let mut steps = Steps::new();
        let tor = self.tor();
        if self.is_banned_ || !tor.is_running() || tor.is_done() {
            return steps;
        }
        for span in block_spans {
            let tor = self.tor();
            let key = {
                let tasks = &mut self.tasks;
                tasks.insert(|id| Task::new(id, tor, *span))
            };
            self.core.shared.lock().unwrap_or_else(|e| e.into_inner()).live.insert(key.id);
            // Upstream order: this matches upstream's observable order (upstream webseed.cc:281-284 calls request_next_chunk
            // before set_span/publish, but upstream web.cc fetch always queues, so the result always arrives after SentRequest).
            // Here a bad URL completes inline, so the publish must come first.
            self.base.base.active_requests.set_span(span.begin as usize, span.end as usize, true);
            steps.push(Step::Publish(tr_peer_event::SentRequest(self.tor().block_info(), *span)));
            self.request_next_chunk(key, &mut steps);
        }
        steps
    }

    fn remove_task(&mut self, key: TaskKey) {
        self.tasks.remove(key);
        self.core.shared.lock().unwrap_or_else(|e| e.into_inner()).live.remove(&key.id);
    }

    fn request_next_chunk(&mut self, key: TaskKey, steps: &mut Steps) {
        let (content_size, loc_byte, end_byte) = {
            let Some(task) = self.tasks.get_mut(key) else { return };
            (task.content.size() as u64, task.loc.byte, task.end_byte)
        };
        let tor = self.tor();
        let downloaded_loc = tor.byte_loc(loc_byte.wrapping_add(content_size));
        let crate::file_piece_map::tr_file_piece_map__file_offset_t { index: file_index, offset: file_offset } = tor.file_offset(downloaded_loc);
        let left_in_file = tor.file_size(file_index).wrapping_sub(file_offset);
        let left_in_task = end_byte.wrapping_sub(downloaded_loc.byte);
        let this_chunk = std::cmp::min(left_in_file, left_in_task);
        TR_ASSERT!(this_chunk > 0);
        let tag = tor.id();
        let mut url = tr_urlbuf::new();
        makeUrl(&self.base_url, tor.file_subpath(file_index), &mut url);
        self.core.limiter(|l| l.task_started());
        let (done_core, data_core) = (self.core.clone(), self.core.clone());
        let mut options = tr_web__FetchOptions::with_closure(
            url.sv(),
            move |r: &tr_web__FetchResponse| on_partial_data_fetched(&done_core, key, r),
            tr_web__FetchOptions::DefaultTimeoutSecs,
        );
        options.range = Some((file_offset, file_offset.wrapping_add(this_chunk).wrapping_sub(1)));
        options.speed_limit_tag = Some(tag);
        options.on_data_received = Some(Box::new(move |n_bytes: usize| on_data_received(&data_core, key, n_bytes)));
        steps.push(Step::Fetch(options));
    }

    fn on_rejection(&mut self, block_span: tr_block_span_t) -> Steps {
        let mut steps = Steps::new();
        let block_info = self.tor().block_info();
        for block in block_span.begin..block_span.end {
            if self.base.base.active_requests.test(block as usize) {
                steps.push(Step::Publish(tr_peer_event::GotRejected(block_info, block)));
            }
        }
        steps.push(Step::UnsetRequests { begin: block_span.begin, end: block_span.end });
        steps
    }

    fn partial_data_fetched(&mut self, key: TaskKey, success: bool, body: &[u8]) -> Steps {
        // a task that was stopped has no entry: its answer is dropped
        let Some(task) = self.tasks.get_mut(key) else { return Steps::new() };
        let span = tr_block_span_t { begin: task.loc.block, end: task.blocks.end };
        self.core.limiter(|l| l.task_finished(success));
        if !success {
            let steps = self.on_rejection(span);
            self.remove_task(key);
            return steps;
        }
        let Some(task) = self.tasks.get_mut(key) else { return Steps::new() };
        task.content.add_slice(body);
        let mut steps = self.use_fetched_blocks(key);
        let Some(task) = self.tasks.get_mut(key) else { return steps };
        if task.loc.byte < task.end_byte {
            self.request_next_chunk(key, &mut steps);
            return steps;
        }
        TR_ASSERT!(task.content.empty());
        TR_ASSERT!(task.loc.byte == task.end_byte);
        self.remove_task(key);
        steps.push(Step::Idle);
        steps
    }

    /// Cuts the whole blocks out of the task's buffer; the ones the torrent still lacks become `Block` steps.
    fn use_fetched_blocks(&mut self, key: TaskKey) -> Steps {
        let mut steps = Steps::new();
        // [deviation: webseed.009]
        let _lock = RecursiveRawGuard::new(self.core.session_mutex.clone());
        let tor = self.tor();
        let Some(task) = self.tasks.get_mut(key) else { return steps };
        loop {
            let block_size = tor.block_size(task.loc.block);
            if task.content.size() < block_size as usize {
                break;
            }
            if tor.has_block(task.loc.block) {
                task.content.drain(block_size as usize);
            } else {
                // small::max_size_vector throws std::length_error above its maximum (R5.2)
                assert!(block_size as usize <= tr_block_info::BlockSize as usize, "make_size: max_size exceeded in small_vector");
                let mut data = vec![0u8; block_size as usize];
                task.content.to_slice(data.as_mut_slice());
                steps.push(Step::Block { block: task.loc.block, data });
            }
            task.loc = tor.byte_loc(task.loc.byte.wrapping_add(block_size as u64));
            TR_ASSERT!(task.loc.byte <= task.end_byte);
            TR_ASSERT!(task.loc.byte == task.end_byte || task.loc.block_offset == 0);
        }
        steps
    }

    /// On the session thread: a fetched block goes to the cache and `GotBlock` is published (both as steps, after this
    /// borrow of the webseed ends, in upstream's order: unset, write, publish; RW-19b S8a).
    fn on_block(&mut self, block: tr_block_index_t, data: Vec<u8>) -> Steps {
        let mut steps = Steps::new();
        let (tor_id, session) = (self.core.tor_id, self.core.session as *mut tr_session);
        // SAFETY: the session outlives the torrent and so the webseed; a shared reference for the lookup only, on the session thread
        if tr_torrentFindFromId(unsafe { &*session }, tor_id).is_some() {
            self.base.base.active_requests.unset(block as usize);
            // [deviation: webseed.016]
            steps.push(Step::CacheWrite { block, data });
            steps.push(Step::Publish(tr_peer_event::GotBlock(self.tor().block_info(), block)));
        }
        steps
    }
}

impl Drop for tr_webseed_impl {
    fn drop(&mut self) {
        // [deviation: webseed.013]
        // BUG-72: under the session lock, like the curl thread's data callback (`on_data_received`), so a callback that
        // passed the liveness check finishes its bandwidth booking and hand-off before the address is cleared, the
        // bandwidth node taken and the object freed (since BUG-94 the callback publishes nothing on the curl thread)
        let _lock = RecursiveRawGuard::new(self.core.session_mutex.clone());
        self.stop();
        self.core.peer.store(std::ptr::null_mut(), Ordering::Release);
        // the bandwidth node goes with the webseed, as before
        self.core.bandwidth.lock().unwrap_or_else(|e| e.into_inner()).take();
    }
}

// the fetch callbacks: they hold `Core` and the task key only

/// Done function of a task's fetch. In production the session's web mediator runs it on the session thread; only a
/// test mediator that keeps the default inline `run` calls it on the curl thread. It takes the session lock either
/// way (recursive), so `with_peer` never forms its `&mut` against a concurrent `Drop` or callback.
fn on_partial_data_fetched(core: &Arc<Core>, key: TaskKey, response: &tr_web__FetchResponse) {
    // [deviation: webseed.013]
    let _lock = RecursiveRawGuard::new(core.session_mutex.clone());
    let success = response.status == 206;
    if let Some(steps) = core.with_peer(|ws| ws.partial_data_fetched(key, success, &response.body)) {
        run_steps(core, steps);
    }
}

/// Data callback of the curl thread, under the session lock. It forms no reference to the webseed object, the torrent or
/// the session's counters (the hand-off uses only the session's `session_thread_` field, through a place, as the web
/// mediator's done hand-off does): the task's liveness and the bandwidth node live in `Core` behind their own mutexes,
/// and the piece-data event (which the swarm turns into torrent and session counters) and `got_data` run on the session
/// thread, in upstream's order and ahead of the task's done function, which the web mediator queues after the data
/// (BUG-94). Lock order: the session lock, then the work-queue mutex and libevent's base lock in `event_active`;
/// libevent runs callbacks with the base lock released, so no session-thread path holds it and then takes the session
/// lock. Cost: one boxed queue item and one loop wake-up per write callback (upstream: none).
fn on_data_received(core: &Arc<Core>, key: TaskKey, n_bytes: usize) {
    if n_bytes == 0 {
        return;
    }
    // [deviation: webseed.010]
    // [upstream-bug: UB-webseed-001] upstream reads `dead` before it takes the lock (webseed.cc:410-415); here the
    // liveness check runs under the session lock, the same lock `Drop` clears `live` under
    let _lock = RecursiveRawGuard::new(core.session_mutex.clone());
    if !core.task_live(key.id) {
        return;
    }
    let now = tr_time_msec();
    core.bandwidth(|b| {
        b.notify_bandwidth_consumed(TR_DOWN, n_bytes, false, now);
        b.notify_bandwidth_consumed(TR_DOWN, n_bytes, true, now);
    });
    // [deviation: webseed.015]
    // [upstream-bug: UB-peer_mgr-001] upstream publishes the event and calls `got_data` here, on the curl thread
    // (webseed.cc:250-257, :415-416); the swarm's handler then writes torrent and session counters that the session
    // thread uses without the session lock. Here both run on the session thread; the event is built there, so the
    // closure owns only an `Arc<Core>` and a byte count.
    let core2 = core.clone();
    core.run_in_session_thread(move || run_steps(&core2, vec![Step::Publish(tr_peer_event::GotPieceData(n_bytes as u32)), Step::GotData]));
}

fn makeUrl(base_url: &[u8], name: &[u8], out: &mut tr_urlbuf) {
    // [deviation: webseed.004]
    out.append(&base_url);
    if tr_strv_ends_with(base_url, sv!("/")) && !name.is_empty() {
        tr_urlPercentEncode(out, name, false);
    }
}

// ---- the peer interface -----------------------------------------------------------------------------------------

impl tr_webseed__virtual for RootCell<tr_webseed_impl> {
    fn base(&self) -> &tr_webseed {
        &self.get().base
    }
    fn base_mut(&mut self) -> &mut tr_webseed {
        &mut self.get_mut().base
    }
    fn get_view(&self) -> tr_webseed_view {
        self.get().get_view()
    }
}

/// The swarm's handle forwards the peer interface to the object (each call statement-scoped); the published
/// `*mut dyn tr_peer__virtual` is the object's own impl below. `maybe_cancel_block_request` keeps the trait default, as
/// the object does.
impl tr_peer__virtual for RootCell<tr_webseed_impl> {
    fn base(&self) -> &tr_peer {
        tr_peer__virtual::base(self.get())
    }
    fn base_mut(&mut self) -> &mut tr_peer {
        tr_peer__virtual::base_mut(self.get_mut())
    }
    fn get_piece_speed(&self, now: u64, direction: tr_direction) -> tr_peer__Speed {
        tr_peer__virtual::get_piece_speed(self.get(), now, direction)
    }
    fn display_name(&self) -> Vec<u8> {
        tr_peer__virtual::display_name(self.get())
    }
    fn has(&self) -> &tr_bitfield {
        tr_peer__virtual::has(self.get())
    }
    fn active_req_count(&self, dir: tr_direction) -> usize {
        tr_peer__virtual::active_req_count(self.get(), dir)
    }
    fn request_blocks(&mut self, block_spans: &[tr_block_span_t]) {
        tr_peer__virtual::request_blocks(self.get_mut(), block_spans)
    }
    fn ban(&mut self) {
        tr_peer__virtual::ban(self.get_mut())
    }
}

impl tr_peer__virtual for tr_webseed_impl {
    fn base(&self) -> &tr_peer {
        &self.base.base
    }
    fn base_mut(&mut self) -> &mut tr_peer {
        &mut self.base.base
    }
    fn get_piece_speed(&self, now: u64, direction: tr_direction) -> tr_peer__Speed {
        tr_webseed_impl::get_piece_speed(self, now, direction)
    }
    fn display_name(&self) -> Vec<u8> {
        tr_webseed_impl::display_name(self)
    }
    fn has(&self) -> &tr_bitfield {
        &self.have_
    }
    fn active_req_count(&self, dir: tr_direction) -> usize {
        tr_webseed_impl::active_req_count(self, dir)
    }
    fn request_blocks(&mut self, block_spans: &[tr_block_span_t]) {
        // the trait gives the peer manager's `&mut self`, which stays live until we return: only the mutation happens
        // here, and the steps (fetches, events: they can complete inline and re-enter the webseed) are queued on the
        // session thread, so they run after the caller's borrow has ended
        let steps = self.request_spans(block_spans);
        if steps.is_empty() {
            return;
        }
        let core = self.core.clone();
        let session = core.session as *mut tr_session;
        let queued = QueuedSteps(steps);
        // SAFETY: the session outlives the torrent and so the webseed; the closure owns its data and finds the webseed through `Core`, which returns None once the webseed is gone (the steps are then dropped)
        unsafe { tr_session::queue_session_thread(session, move || {
            let queued = queued;
            run_steps(&core, queued.0)
        }) };
    }
    fn ban(&mut self) {
        tr_webseed_impl::ban(self)
    }
}

impl tr_webseed {
    // INVARIANT: tor_in is live; the swarm owns the returned webseed.
    pub fn create(torrent: *mut tr_torrent, url: &[u8], callback: tr_peer_callback_webseed, callback_data: *mut c_void) -> Option<Box<dyn tr_webseed__virtual>> {
        Some(Box::new(tr_webseed_impl::make_handle(tr_webseed_impl::new(torrent, url, callback, callback_data))) as Box<dyn tr_webseed__virtual>)
    }
    /// RW-15f item 6: a webseed whose events go to `swarm` (a copy of the swarm's allocation root) through
    /// `tr_swarm::peer_callback_webseed`; the pair cannot be mismatched. `Core` keeps the address as `usize`, as `create`.
    pub fn create_for_swarm(torrent: *mut tr_torrent, url: &[u8], swarm: std::ptr::NonNull<tr_swarm>) -> Option<Box<dyn tr_webseed__virtual>> {
        Self::create(torrent, url, Some(tr_swarm::peer_callback_webseed), swarm.as_ptr().cast::<c_void>())
    }
}

/// Test seam of the BUG-72 regression test: a webseed and the curl thread's data callback for one of its live tasks, as
/// a closure to run on another thread.
#[cfg(test)]
pub(crate) fn bug72_create(tor: *mut tr_torrent, callback: tr_peer_callback_webseed) -> (Box<dyn tr_webseed__virtual>, Box<dyn FnOnce() + Send>) {
    let ws = tr_webseed_impl::make_handle(tr_webseed_impl::new(tor, b"http://127.0.0.1:1/", callback, std::ptr::null_mut()));
    let core = ws.get().core.clone();
    let key = TaskKey { slot: 0, id: 777_777 };
    core.limiter(|l| l.task_started());
    core.shared.lock().unwrap().live.insert(key.id);
    (Box::new(ws) as Box<dyn tr_webseed__virtual>, Box::new(move || on_data_received(&core, key, 1)))
}

#[cfg(test)]
mod rw10_slab_tests {
    use super::*;

    fn task(id: u64) -> Task {
        let blocks = tr_block_span_t { begin: 0, end: 1 };
        Task { id, blocks, end_byte: 0, loc: tr_block_info__Location::new(), content: StackBuffer::new() }
    }

    #[test]
    fn a_reused_slot_does_not_answer_to_the_key_of_the_task_before_it() {
        let mut slab = TaskSlab::default();
        let a = slab.insert(task);
        let b = slab.insert(task);
        assert_ne!(a.slot, b.slot);
        slab.remove(a);
        assert!(slab.get_mut(a).is_none());
        let c = slab.insert(task);
        assert_eq!(c.slot, a.slot, "the freed slot is reused");
        assert_ne!(c.id, a.id);
        assert!(slab.get_mut(a).is_none(), "the old key finds nothing in the reused slot");
        assert!(slab.get_mut(c).is_some() && slab.get_mut(b).is_some());
        assert!(!slab.is_empty());
        slab.remove(b);
        slab.remove(b);
        slab.remove(c);
        assert!(slab.is_empty());
        assert_eq!(slab.free.len(), 2, "removing twice does not free a slot twice");
    }

    #[test]
    fn clear_drops_every_task_and_old_keys_stay_dead() {
        let mut slab = TaskSlab::default();
        let a = slab.insert(task);
        slab.clear();
        assert!(slab.is_empty() && slab.get_mut(a).is_none());
        let b = slab.insert(task);
        assert!(slab.get_mut(a).is_none() && slab.get_mut(b).is_some());
    }

    #[test]
    fn the_limiter_pauses_after_four_failures_and_a_success_resets_it() {
        let mut l = ConnectionLimiter::new();
        assert_eq!(l.slots_available(), 4);
        for _ in 0..4 {
            l.task_started();
        }
        assert_eq!(l.slots_available(), 0);
        l.task_finished(false);
        assert_eq!(l.max_connections(), 1);
        l.task_finished(false);
        l.task_finished(false);
        l.task_finished(false);
        assert_eq!(l.slots_available(), 0, "paused for 120 s after four consecutive failures");
        l.paused_until_ = 0;
        l.task_started();
        l.got_data();
        assert_eq!(l.max_connections(), 4);
    }

    fn test_core() -> Arc<Core> {
        Arc::new(Core {
            peer: AtomicPtr::new(std::ptr::null_mut()),
            shared: Mutex::new(Shared::default()),
            bandwidth: Mutex::new(Some(SendBandwidth(tr_bandwidth::new_shared(None, false)))),
            callback: None,
            callback_data: 0,
            session: 0,
            tor: 0,
            tor_id: 0,
            session_mutex: Arc::new(RecursiveMutex::new()),
        })
    }

    /// The curl thread's callback runs while the session thread adds and removes tasks and reads the speed. The callback
    /// reaches only `Shared` and the bandwidth mutex, never the object (which this test does not even have), so the
    /// interleaving is race free. Miri (Stacked or Tree Borrows) or TSan would flag the old design if this test ran
    /// against it, but the old path needed a whole `tr_webseed_impl`; here they would only confirm the mutex use.
    #[test]
    fn data_received_races_with_task_insert_and_remove_on_the_session_thread() {
        let core = test_core();
        core.limiter(|l| l.task_started());
        let stable = TaskKey { slot: 0, id: 1 };
        core.shared.lock().unwrap().live.insert(stable.id);
        let curl = {
            let core = core.clone();
            std::thread::spawn(move || {
                for i in 0..5000u64 {
                    on_data_received(&core, stable, 100);
                    on_data_received(&core, TaskKey { slot: 1, id: 2 + (i % 50) }, 100);
                }
            })
        };
        let mut slab = TaskSlab::default();
        for i in 0..5000u64 {
            let key = slab.insert(task);
            core.shared.lock().unwrap().live.insert(1000 + key.id);
            let _ = core.bandwidth(|b| b.get_piece_speed(tr_time_msec(), TR_DOWN).base_quantity());
            slab.remove(key);
            core.shared.lock().unwrap().live.remove(&(1000 + key.id));
            if i % 100 == 0 {
                core.shared.lock().unwrap().live.clear();
                core.shared.lock().unwrap().live.insert(stable.id);
            }
        }
        curl.join().unwrap();
        // a dead key leaves the limiter alone; the live one resets it
        core.limiter(|l| l.paused_until_ = i64::MAX);
        on_data_received(&core, TaskKey { slot: 9, id: 999_999 }, 1);
        assert_eq!(core.limiter(|l| l.paused_until_), i64::MAX);
        core.shared.lock().unwrap().live.insert(stable.id);
        on_data_received(&core, stable, 1);
        assert_eq!(core.limiter(|l| l.paused_until_), 0);
    }

    /// UB-webseed-001: the curl thread checks the task's liveness only once it holds the session lock (upstream checks
    /// `dead` first, webseed.cc:410, then locks, :415). A task stopped under the lock while the callback waits for it
    /// must find nothing: no bandwidth booked, no limiter reset.
    #[test]
    fn ub_webseed_001_data_received_checks_liveness_under_the_session_lock() {
        let core = test_core();
        core.limiter(|l| l.task_started());
        let key = TaskKey { slot: 0, id: 1 };
        core.shared.lock().unwrap().live.insert(key.id);
        core.limiter(|l| l.paused_until_ = i64::MAX);
        let lock = RecursiveRawGuard::new(core.session_mutex.clone());
        let (tx, rx) = std::sync::mpsc::channel::<()>();
        let curl = {
            let core = core.clone();
            std::thread::spawn(move || {
                let _ = tx.send(());
                on_data_received(&core, key, 100);
            })
        };
        rx.recv().unwrap();
        // the curl thread now waits for the lock (port order) or is already past the check (upstream order)
        std::thread::sleep(std::time::Duration::from_millis(200));
        core.shared.lock().unwrap().live.remove(&key.id);
        drop(lock);
        curl.join().unwrap();
        assert_eq!(core.limiter(|l| l.paused_until_), i64::MAX, "a task stopped under the lock reset the limiter");
        assert_eq!(core.bandwidth(|b| b.get_piece_speed(tr_time_msec(), TR_DOWN).base_quantity()), Some(0));
    }
}

// [gap: Rust-only] UNS-03 test seam: makeUrl into a fresh tr_urlbuf, so the S0 golden below stays unmodified while the
// output API of makeUrl changes (only this seam follows the API).
#[cfg(test)]
pub(crate) fn uns03_make_url(base_url: &[u8], name: &[u8]) -> Vec<u8> {
    let mut url = tr_urlbuf::new();
    makeUrl(base_url, name, &mut url);
    url.sv().to_vec()
}

/// UNS-03 S0 golden: the webseed request URL (makeUrl), pinned on base 18dc8d67 before the percent-encode and
/// tr_url_parsed_t<'a> changes; never edited afterwards.
#[cfg(test)]
mod uns03_golden {
    use super::*;

    #[test]
    fn make_url_with_and_without_trailing_slash() {
        assert_eq!(uns03_make_url(b"http://ws.example/files/", b"dir a/b&c?d#e%f.bin"), b"http://ws.example/files/dir%20a/b&c?d#e%f.bin".to_vec());
        assert_eq!(uns03_make_url(b"http://ws.example/files/", "x\u{e9}y [1]".as_bytes()), b"http://ws.example/files/x%C3%A9y%20[1]".to_vec());
        assert_eq!(uns03_make_url(b"http://ws.example/one.bin", b"ignored name"), b"http://ws.example/one.bin".to_vec());
        assert_eq!(uns03_make_url(b"http://ws.example/files/", b""), b"http://ws.example/files/".to_vec());
    }
}
