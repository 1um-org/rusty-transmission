// RW-31f (D-697, D-10600 Q6, D-10605): the Rust event loop that replaces libevent's event_base_loop, and `evcompat`, the
// libevent API subset the migrated tests, the daemon and difftest call, re-implemented on it with the bindgen signatures.
// [no-equivalent: Rust-only; our own design (docs/audit/batches/C100/RW-31f-design.md r4, sec. 2.0-2.5), not a 1:1
// module: C lines are quoted as plain comments, as timer_ev.rs does for epoll.c, never as `//|` lines.]
//
// Stage S1 (beside libevent; design addendum S1/S2 sec. 1, D-10607): this module holds the ONE loop object of a native
// base (`LoopCore`: one mio Poll, one Waker, one `state` mutex with the scheduling state `LoopSched`, the per-fd
// registration `fds`, one deadline heap with one arming sequence, one running slot), `EvLoop` (owner of a native base),
// `ActiveEvent` (the Rust form of event_new + event_active) and `evcompat`. The bridge in timer_ev.rs forwards to the
// bridge-facing API below (`arm_timer`, `watch_fd`, `add_io_watch`, ...): EvTimer, FdWatch and the two directions of an
// IoWatch are entries of the one `events` map and their callbacks run as turns of this loop. Since S2 every base is a
// native base (the bridge's libevent machinery is deleted; design addendum S1/S2 sec. 1.6).
//
// Rules (design sec. 2.1-2.4), each written where it is implemented:
// - one pass = [pre-poll activations (snapshot)] [fd callbacks, per fd newest-armed first] [due timers] [activations made
//   in the pass, until none is left] (event.c:1923-2025, 3393);
// - wake protocol, invariant W (sec. 2.3): `polling`, `sleep_until`, `wake_pending` are read and written only under
//   `state`; a producer decides to wake in its own critical section and calls `Waker::wake` after unlocking;
// - one critical section per turn (r4, H6): the existence / `active` check, the `res` take, a one-shot's deletion, the
//   `running` marker and the callback clone happen in ONE `state` section; the callback runs on the clone, no lock held;
// - level re-arm (r4, H2): after the fan-out of EVERY ready fd of a batch, whether or not a callback of it ran, a MOD of
//   the full union when a persistent event on the fd is still inserted (mio registers edge-triggered);
// - a closure registered on a loop may hold a handle of that loop through a bridge watch or timer (timer_ev.rs `Bridge`
//   holds `Arc<LoopCore>`; review S1-r2 P3); `event_base_free` / `EvLoop` drop breaks that cycle by taking the events
//   out (`LoopCore::free`). Removed closures are dropped after `state` is released.
use std::collections::{BTreeMap, BinaryHeap, HashMap, VecDeque};
use std::cmp::Reverse;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Arc, Condvar, Mutex, MutexGuard, Weak};
use std::thread::ThreadId;
use std::time::{Duration, Instant};

fn lk<T>(m: &Mutex<T>) -> MutexGuard<'_, T> {
    m.lock().unwrap_or_else(std::sync::PoisonError::into_inner)
}

// event.h: #define EV_TIMEOUT 0x01 / EV_READ 0x02 / EV_WRITE 0x04 / EV_PERSIST 0x10 (as i16, the callback's `what`)
pub(crate) const TIMEOUT: i16 = 0x01;
const READ: i16 = 0x02;
const WRITE: i16 = 0x04;
const PERSIST: i16 = 0x10;
// event.h: #define EVLOOP_ONCE 0x01 / EVLOOP_NONBLOCK 0x02 / EVLOOP_NO_EXIT_ON_EMPTY 0x04
const LOOP_ONCE: i32 = 0x01;
const LOOP_NONBLOCK: i32 = 0x02;
const LOOP_NO_EXIT_ON_EMPTY: i32 = 0x04;

// The poll's event array starts at INITIAL_NEVENT and doubles, up to MAX_NEVENT, after a poll that filled it, as
// libevent's epoll backend does (the same rule as the bridge, timer_ev.rs:616-621).
// epoll.c:129: #define INITIAL_NEVENT 32
const INITIAL_NEVENT: usize = 32;
// epoll.c:130: #define MAX_NEVENT 4096
const MAX_NEVENT: usize = 4096;
// the Waker's token; fd entry tokens are `seq` values, never this one
const WAKER_TOKEN: mio::Token = mio::Token(usize::MAX);

/// Keys of native bases and evcompat events have this bit set (design sec. 2.5): `1 << 62` on 64-bit targets, not a
/// user-space address on Linux x86-64/aarch64, so a native key never equals a libevent base address. A key is never
/// dereferenced; the registries below map it to its loop.
pub(crate) const KEY_BASE: usize = 1 << (usize::BITS - 2);
// process-wide key counter: a key is never reused (a stale key after a free is a registry miss, never another object)
static NEXT_KEY: AtomicUsize = AtomicUsize::new(1);
fn new_key() -> usize {
    KEY_BASE | NEXT_KEY.fetch_add(1, Ordering::Relaxed)
}
// native bases by key. The registry owns the loop of a base made by evcompat `event_base_new` (the C API has no owner
// object); `event_base_free` (and `Drop for EvLoop`) removes it. No other lock is held while this one is (lock order,
// review M9: `Bridge::for_base` in timer_ev.rs calls `loop_of` before it takes its BRIDGES registry, never under it).
static LOOPS: Mutex<BTreeMap<usize, Arc<LoopCore>>> = Mutex::new(BTreeMap::new());
// evcompat events by key: (their loop, their id in that loop). No other lock is held while this one is.
static EV_KEYS: Mutex<BTreeMap<usize, (Weak<LoopCore>, u64)>> = Mutex::new(BTreeMap::new());

/// The live loop of a native base key (None: never issued or freed). The bridge's native key lookup (addendum 1.4).
pub(crate) fn loop_of(key: usize) -> Option<Arc<LoopCore>> {
    lk(&LOOPS).get(&key).cloned()
}
fn event_of(key: usize) -> Option<(Arc<LoopCore>, u64)> {
    let (w, id) = lk(&EV_KEYS).get(&key).map(|(w, id)| (w.clone(), *id))?;
    Some((w.upgrade()?, id))
}

// ---- scheduling state (design sec. 2.2, 2.3) ----

/// An entry of the active queue (libevent's activequeues; one priority).
pub(crate) enum Activation {
    /// an evcompat event or `ActiveEvent` made active; its result bits live in the event (`EvEvent::active`)
    Event(u64),
    /// `event_base_once` with a NULL or zero tv, or `EvLoop::once_now` (event.c:2076-2081, 2096)
    Once(Box<dyn FnOnce() + Send>),
    /// `event_base_loopexit(base, NULL)`: sets `got_term` when it runs (event_loopexit_cb, event.c:1830-1833)
    Exit,
}

/// The scheduling state of one loop; guarded by the loop's one `state` mutex (invariant W, design sec. 2.3).
#[derive(Default)]
pub(crate) struct LoopSched {
    /// (activation sequence, activation): the sequence marks the pre-poll boundary of a pass (K6)
    pub(crate) active: VecDeque<(u64, Activation)>,
    /// the sequence of the last activation appended (incremented per push, under `state`)
    pub(crate) act_seq: u64,
    pub(crate) got_term: bool,
    pub(crate) running_loop: bool,
    pub(crate) loop_thread: Option<ThreadId>,
    /// the loop is in (or about to enter) a blocking poll
    pub(crate) polling: bool,
    /// the deadline the blocking poll sleeps to (None: no deadline)
    pub(crate) sleep_until: Option<Instant>,
    /// a producer has decided to wake the loop since it last returned from the poll
    pub(crate) wake_pending: bool,
}
impl LoopSched {
    /// The producer step of invariant W, called in the producer's own `state` critical section after it changed the
    /// queue (`activation`) or the heap (`deadline`): true when the caller must call `Waker::wake` after unlocking.
    /// Wakes coalesce: once a wake is pending no other producer wakes until the loop returned from its poll.
    pub(crate) fn wake_needed(&mut self, activation: bool, deadline: Option<Instant>) -> bool {
        let earlier = deadline.is_some_and(|d| self.sleep_until.is_none_or(|s| d < s));
        if self.polling && !self.wake_pending && (activation || earlier) {
            self.wake_pending = true;
            if let Some(d) = deadline {
                self.sleep_until = Some(self.sleep_until.map_or(d, |s| s.min(d)));
            }
            return true;
        }
        false
    }
    /// appends `a` at the tail of the active queue (event.c:3393) with the next activation sequence
    pub(crate) fn push_back(&mut self, a: Activation) {
        self.act_seq += 1;
        self.active.push_back((self.act_seq, a));
    }
}

// ---- events (design sec. 2.2, 2.4, 2.5) ----

type EvFn = Arc<Mutex<Box<dyn FnMut(i32, i16) + Send>>>;
enum EvCb {
    /// event_new / ActiveEvent: may run any number of times; the loop runs it on a clone of the Arc
    Many(EvFn),
    /// event_base_once on an fd or with a non-zero tv: moved out and freed at its turn (event_once_cb, event.c:2034)
    Once(Option<Box<dyn FnOnce(i32, i16) + Send>>),
    /// event_base_loopexit with a non-zero tv: its turn appends `Activation::Exit`
    Exit,
}
// The two entry kinds (addendum 1.3). `Ev`: evcompat events, ActiveEvent, FdWatch, EvTimer: libevent's rules (lazy
// one-shot deletion at the event's own turn, event.c:1647-1651; `add` is a no-op on an inserted or active event,
// event.c:2647-2648). `Io`: one direction of an IoWatch (DEV timer_ev.007; libevent's two non-persistent events of
// tr_peerIo, peer-io.cc:204-205), with the rules of today's bridge io source (timer_ev.rs:839-871, 924-1003): eager
// disarm before any callback of the fd, arm while active, forced MOD at every arming change, no lazy deletion at its
// turn, kept alive by `io_watches`.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Kind {
    Ev,
    Io,
}
struct EvEvent {
    fd: i32,
    // EV_READ | EV_WRITE | EV_PERSIST of event_new (EV_TIMEOUT has no effect there); an EvTimer entry is PERSIST with no
    // fd part (review M1: its re-arming is decided by `Armed.repeat` alone, never by a lazy deletion at its turn)
    what: i16,
    kind: Kind,
    cb: EvCb,
    // the fd part is pending (EVLIST_INSERTED)
    inserted: bool,
    // arming order of the fd part (`seq` at the last event_add that inserted it): newest-armed first, and the `fan_seq`
    // bound of the current pass
    arm_seq: u64,
    // EVLIST_ACTIVE with the result bits (libevent keeps the flag and ev_res apart: event_active(ev, 0, ..) is active)
    active: Option<i16>,
    // an `Activation::Event` of this event is in the queue
    queued: bool,
}
impl EvEvent {
    fn new(fd: i32, what: i16, kind: Kind, cb: EvCb) -> EvEvent {
        EvEvent { fd, what, kind, cb, inserted: false, arm_seq: 0, active: None, queued: false }
    }
    fn persistent(&self) -> bool {
        self.what & PERSIST != 0
    }
    fn interest(&self) -> Option<mio::Interest> {
        if !self.inserted {
            return None;
        }
        match (self.what & READ != 0, self.what & WRITE != 0) {
            (true, true) => Some(mio::Interest::READABLE | mio::Interest::WRITABLE),
            (true, false) => Some(mio::Interest::READABLE),
            (false, true) => Some(mio::Interest::WRITABLE),
            (false, false) => None,
        }
    }
}
// one epoll registration per fd (evmap: one evmap_io per fd), union of the interests of the inserted events on it
struct FdEntry {
    // own token, never reused (a `seq` value): a ready report names the entry, not only the fd
    token: usize,
    // what epoll holds for the fd now (None: not registered)
    registered: Option<mio::Interest>,
    // ids of the inserted events on the fd
    sources: Vec<u64>,
}
struct Armed {
    gen: u64,
    repeat: Option<Duration>,
}
// what the loop thread runs now: the turn of an entry, or an `Activation::Once` closure (K1: once callbacks carry the
// marker too, so `event_base_free` can wait for them)
#[derive(Clone, Copy, PartialEq, Eq)]
enum Running {
    Event(u64),
    Once,
}
// one epoll call of `sync_fd` or `free` (test hook of the epoll call sequence, addendum 7.1): (op, fd, read, write)
#[cfg(test)]
pub(crate) type EpollCall = (&'static str, i32, bool, bool);
#[derive(Default)]
struct CoreState {
    sched: LoopSched,
    events: HashMap<u64, EvEvent>,
    fds: HashMap<i32, FdEntry>,
    fd_by_token: HashMap<usize, i32>,
    // (deadline, arming sequence, event id, generation); an entry is live only while armed[id].gen == gen
    heap: BinaryHeap<Reverse<(Instant, u64, u64, u64)>>,
    armed: HashMap<u64, Armed>,
    seq: u64,
    next_id: u64,
    // the callback the loop thread is running now, and that thread
    running: Option<(Running, ThreadId)>,
    // event_base_free ran: the loop runs no more and accepts nothing
    freed: bool,
    // live IoWatches (Io rule 5): an IoWatch with nothing armed keeps `loop(0)` alive, as the bridge's poll event does
    // today (timer_ev.rs:822-830)
    io_watches: usize,
    // test hook: epoll MODs made by the level re-arm (step 4)
    #[cfg(test)]
    rearm_mods: u64,
    // test hook: every epoll call of this base, in order
    #[cfg(test)]
    epoll_log: Vec<EpollCall>,
    // test hook (HK-41 part c): returns from a blocking poll (one entered with `polling` set), counted in the post-poll
    // section
    #[cfg(test)]
    sleep_returns: u64,
}
impl CoreState {
    fn next_seq(&mut self) -> u64 {
        self.seq += 1;
        self.seq
    }
    // the heap holds one live entry per armed timer: drop the rest once they outnumber the live ones twice over (as the
    // bridge's compact, timer_ev.rs:588-594; called on arming and on every removal of an armed entry)
    fn compact(&mut self) {
        let live = self.armed.len();
        if self.heap.len() - live.min(self.heap.len()) > 2 * live {
            let armed = &self.armed;
            self.heap.retain(|Reverse((_, _, id, gen))| armed.get(id).is_some_and(|a| a.gen == *gen));
        }
    }
    // K2, the removal producer of invariant W (event.c:2870-2878): called in the section that removed an inserted fd
    // part or an IoWatch; true when the caller must wake the polling loop after unlocking (nothing is left to wait for)
    fn removal_wake(&mut self) -> bool {
        if self.sched.polling && !self.sched.wake_pending && !self.have_events() && self.sched.active.is_empty() {
            self.sched.wake_pending = true;
            return true;
        }
        false
    }
    // the earliest live deadline; stale heap entries on top are dropped
    fn next_deadline(&mut self) -> Option<Instant> {
        loop {
            let &Reverse((deadline, _, id, gen)) = self.heap.peek()?;
            if self.armed.get(&id).is_some_and(|a| a.gen == gen) {
                return Some(deadline);
            }
            self.heap.pop();
        }
    }
    fn arm_at(&mut self, id: u64, deadline: Instant, repeat: Option<Duration>) {
        let seq = self.next_seq();
        self.armed.insert(id, Armed { gen: seq, repeat });
        self.heap.push(Reverse((deadline, seq, id, seq)));
        self.compact();
    }
    // event_haveevents (event.c): an inserted fd event or an armed timeout; plus a live IoWatch (Io rule 5)
    fn have_events(&self) -> bool {
        !self.armed.is_empty() || !self.fds.is_empty() || self.io_watches > 0
    }
    // take `id` off the active queue (event_queue_remove_active)
    fn unqueue(&mut self, id: u64) {
        if let Some(ev) = self.events.get_mut(&id) {
            if ev.queued {
                ev.queued = false;
                self.sched.active.retain(|(_, a)| !matches!(a, Activation::Event(x) if *x == id));
            }
        }
    }
}

/// The loop of one native base.
pub(crate) struct LoopCore {
    key: usize,
    registry: mio::Registry,
    // taken out by the running loop for the whole run and put back by `PollGuard` (design sec. 2.1)
    poll: Mutex<Option<(mio::Poll, mio::Events)>>,
    waker: mio::Waker,
    state: Mutex<CoreState>,
    idle: Condvar,
    // test hook: Waker::wake calls
    #[cfg(test)]
    wakes: AtomicUsize,
    // RW-31c test hooks of the io turn (Io rule 6; were the bridge's, timer_ev.rs:605-610): run in `call` for an Io
    // turn after the marker is set and `state` released, before the closure
    #[cfg(test)]
    io_pause: Mutex<Option<(Duration, std::sync::mpsc::Sender<()>)>>,
    #[cfg(test)]
    io_hold: Mutex<Option<(std::sync::mpsc::Sender<()>, crate::timer_ev::IoGate)>>,
    // BUG-98 R98c test hook, per core and per timer id (never a process-wide static, so timers of other tests are not held):
    // `EvTimer::start` runs it right after its arm
    #[cfg(test)]
    start_hold: Mutex<Option<(u64, std::sync::mpsc::Sender<()>, crate::timer_ev::IoGate)>>,
    // BUG-98 S3/S4 test holds, per core, point name and timer id: `EvTimerHandle::drop` ("drop", after its disarm) and `EvTimer::applyChanges` ("apply", before it reads is_running_)
    #[cfg(test)]
    hold_at: Mutex<Vec<(&'static str, u64, std::sync::mpsc::Sender<()>, crate::timer_ev::IoGate)>>,
}

// One turn (r4, H6): what the loop calls, made in the one critical section that checked the event (or popped the once).
enum Turn {
    // (callback, fd, result bits, an Io turn)
    Many(EvFn, i32, i16, bool),
    Once(Box<dyn FnOnce(i32, i16) + Send>, i32, i16),
    // an `Activation::Once` (review M10: routed through `call`, so the RunGuard clears its marker on return and unwind)
    Now(Box<dyn FnOnce() + Send>),
}

// clears `running` (and wakes the threads waiting on it) when the callback returns or panics
struct RunGuard<'a>(&'a LoopCore);
impl Drop for RunGuard<'_> {
    fn drop(&mut self) {
        lk(&self.0.state).running = None;
        self.0.idle.notify_all();
    }
}
// puts the Poll back and ends the run (running_loop, loop_thread, polling) on return and on unwinding (design sec. 2.1)
struct PollGuard<'a> {
    core: &'a LoopCore,
    pe: Option<(mio::Poll, mio::Events)>,
}
impl Drop for PollGuard<'_> {
    fn drop(&mut self) {
        *lk(&self.core.poll) = self.pe.take();
        let mut st = lk(&self.core.state);
        st.sched.running_loop = false;
        st.sched.loop_thread = None;
        st.sched.polling = false;
        st.sched.sleep_until = None;
    }
}

fn duration_of(tv: &libc::timeval) -> Duration {
    // evutil_timerisset / a negative field counts as zero
    let secs = u64::try_from(tv.tv_sec).unwrap_or(0);
    let micros = u64::try_from(tv.tv_usec).unwrap_or(0);
    Duration::from_secs(secs).saturating_add(Duration::from_micros(micros))
}

impl LoopCore {
    fn new(key: usize) -> std::io::Result<Arc<LoopCore>> {
        let poll = mio::Poll::new()?;
        let registry = poll.registry().try_clone()?;
        let waker = mio::Waker::new(poll.registry(), WAKER_TOKEN)?;
        Ok(Arc::new(LoopCore {
            key,
            registry,
            poll: Mutex::new(Some((poll, mio::Events::with_capacity(INITIAL_NEVENT)))),
            waker,
            state: Mutex::new(CoreState::default()),
            idle: Condvar::new(),
            #[cfg(test)]
            wakes: AtomicUsize::new(0),
            #[cfg(test)]
            io_pause: Mutex::new(None),
            #[cfg(test)]
            io_hold: Mutex::new(None),
            #[cfg(test)]
            start_hold: Mutex::new(None),
            #[cfg(test)]
            hold_at: Mutex::new(Vec::new()),
        }))
    }
    fn wake(&self) {
        #[cfg(test)]
        self.wakes.fetch_add(1, Ordering::Relaxed);
        // a failed write leaves the eventfd readable or the loop gone: nothing to do either way
        let _ = self.waker.wake();
    }
    // wait (as libevent's autoblocking event_del, event.c:2789, 2892-2893) while another thread runs the callback `what`
    fn wait_not_running<'a>(&'a self, mut st: MutexGuard<'a, CoreState>, what: Running) -> MutexGuard<'a, CoreState> {
        let me = std::thread::current().id();
        while st.running.is_some_and(|(r, t)| r == what && t != me) {
            st = self.idle.wait(st).unwrap_or_else(std::sync::PoisonError::into_inner);
        }
        st
    }

    // ---- per-fd registration (design sec. 2.4) ----

    // point the epoll registration of `fd` at the union of its inserted events: ADD when not registered, MOD when the
    // union changed or `force` (a MOD re-evaluates readiness: the level behaviour of a re-added libevent event), DEL
    // when empty (the entry goes with its last event). Called under `state`; epoll_ctl never blocks. Err when an ADD or
    // MOD failed.
    fn sync_fd(&self, st: &mut CoreState, fd: i32, force: bool) -> std::io::Result<()> {
        let Some(entry) = st.fds.get(&fd) else { return Ok(()) };
        let want = entry.sources.iter().filter_map(|id| st.events.get(id).and_then(EvEvent::interest)).reduce(|a, b| a | b);
        // Io rule 4: an fd that holds an inserted Io entry is re-registered at every sync (today's `sync_io` MODs
        // whenever registered and something stays armed, timer_ev.rs:866)
        let force = force || entry.sources.iter().any(|id| st.events.get(id).is_some_and(|ev| ev.kind == Kind::Io));
        let token = mio::Token(entry.token);
        #[cfg(test)]
        let op = match (entry.registered, want) {
            (None, Some(_)) => Some("ADD"),
            (Some(old), Some(i)) if old != i || force => Some("MOD"),
            (Some(_), None) => Some("DEL"),
            _ => None,
        };
        let r = match (entry.registered, want) {
            (None, None) => Ok(()),
            (None, Some(i)) => self.registry.register(&mut mio::unix::SourceFd(&fd), token, i),
            (Some(old), Some(i)) if old != i || force => self.registry.reregister(&mut mio::unix::SourceFd(&fd), token, i),
            (Some(_), Some(_)) => Ok(()),
            // the descriptor may already be closed (then epoll dropped it itself): the error is of no interest
            (Some(_), None) => {
                let _ = self.registry.deregister(&mut mio::unix::SourceFd(&fd));
                Ok(())
            }
        };
        #[cfg(test)]
        if let Some(op) = op {
            st.epoll_log.push((op, fd, want.is_some_and(|i| i.is_readable()), want.is_some_and(|i| i.is_writable())));
        }
        let entry = st.fds.get_mut(&fd).expect("fd entry");
        // a failed ADD leaves nothing registered; a failed MOD means the fd is gone from epoll (closed)
        entry.registered = if r.is_ok() { want } else { None };
        if entry.sources.is_empty() {
            let t = entry.token;
            st.fds.remove(&fd);
            st.fd_by_token.remove(&t);
        }
        r
    }
    // the fd part of `id` becomes pending in the tables (arming sequence, the fd's source list), no epoll call; returns
    // its fd
    fn attach_fd(st: &mut CoreState, id: u64) -> i32 {
        let seq = st.next_seq();
        let fd = {
            let ev = st.events.get_mut(&id).expect("event");
            ev.inserted = true;
            ev.arm_seq = seq;
            ev.fd
        };
        if !st.fds.contains_key(&fd) {
            let token = st.next_seq() as usize;
            st.fds.insert(fd, FdEntry { token, registered: None, sources: Vec::new() });
            st.fd_by_token.insert(token, fd);
        }
        st.fds.get_mut(&fd).expect("fd entry").sources.push(id);
        fd
    }
    // the fd part of `id` stops being pending in the tables, no epoll call; its fd when it was inserted
    fn detach_fd(st: &mut CoreState, id: u64) -> Option<i32> {
        let ev = st.events.get_mut(&id)?;
        if !ev.inserted {
            return None;
        }
        ev.inserted = false;
        let fd = ev.fd;
        if let Some(entry) = st.fds.get_mut(&fd) {
            entry.sources.retain(|x| *x != id);
        }
        Some(fd)
    }
    // the fd part of `id` becomes pending (event_add of an fd event that is neither inserted nor active)
    fn insert_fd(&self, st: &mut CoreState, id: u64) -> std::io::Result<()> {
        let fd = Self::attach_fd(st, id);
        let persistent = st.events[&id].persistent();
        // a re-armed one-shot is a MOD even when the union stays (as the bridge's io sources); a persistent re-add with an
        // unchanged union makes no epoll call (design sec. 2.4, H2)
        let r = self.sync_fd(st, fd, !persistent);
        if r.is_err() {
            self.remove_fd(st, id);
        }
        r
    }
    // the fd part of `id` stops being pending (event_del, or a one-shot's deletion at its own turn); true when it was
    // inserted
    fn remove_fd(&self, st: &mut CoreState, id: u64) -> bool {
        let Some(fd) = Self::detach_fd(st, id) else { return false };
        let _ = self.sync_fd(st, fd, false);
        true
    }
    // event_del_nolock_ of `id`: fd part, timeout, active state (event.c:2850-2900); true when an inserted fd part was
    // removed (K2). A removed armed timeout compacts the heap (addendum 1.3, as `Bridge::disarm`).
    fn delete(&self, st: &mut CoreState, id: u64) -> bool {
        let removed = self.remove_fd(st, id);
        if st.armed.remove(&id).is_some() {
            st.compact();
        }
        st.unqueue(id);
        if let Some(ev) = st.events.get_mut(&id) {
            ev.active = None;
        }
        removed
    }

    // ---- turns (r4, H6: one critical section) ----

    // Called in the critical section that found `id` with result bits `res` and took them: deletes a non-persistent
    // event (event.c:1647-1650 `event_del_nolock_` before the callback; a once event is freed), sets the running marker
    // and takes what to call. None when nothing is to be called (an Exit once appends `Activation::Exit` instead).
    fn take_turn(&self, st: &mut CoreState, id: u64, res: i16) -> Option<Turn> {
        let (persistent, kind) = st.events.get(&id).map(|ev| (ev.persistent(), ev.kind))?;
        st.unqueue(id);
        // Io turn rule (review M2): no lazy deletion; fan-out step 1 already disarmed the direction (Io rule 1), and a
        // sibling's re-arm made since (Io rule 2) stays
        if !persistent && kind == Kind::Ev {
            self.remove_fd(st, id);
            st.armed.remove(&id);
        }
        let ev = st.events.get_mut(&id)?;
        ev.active = None;
        let fd = ev.fd;
        let turn = match &mut ev.cb {
            EvCb::Many(cb) => Turn::Many(cb.clone(), fd, res, kind == Kind::Io),
            EvCb::Once(f) => {
                let f = f.take();
                st.events.remove(&id);
                Turn::Once(f?, fd, res)
            }
            EvCb::Exit => {
                st.events.remove(&id);
                st.sched.push_back(Activation::Exit);
                return None;
            }
        };
        st.running = Some((Running::Event(id), std::thread::current().id()));
        Some(turn)
    }
    // runs a turn with no lock held, on the clone taken in its critical section. Called only from `run_loop` (unsafe fn:
    // loop-thread contract) and its steps.
    fn call(&self, turn: Turn) {
        let _running = RunGuard(self);
        match turn {
            Turn::Many(cb, fd, res, io) => {
                #[cfg(test)]
                if io {
                    self.io_test_hooks();
                }
                let _ = io;
                (lk(&cb))(fd, res)
            }
            Turn::Once(f, fd, res) => f(fd, res),
            Turn::Now(f) => f(),
        }
    }
    // the RW-31c pause and hold hooks of an io turn (Io rule 6; were `run_io`'s, timer_ev.rs:984-999)
    #[cfg(test)]
    fn io_test_hooks(&self) {
        let pause = lk(&self.io_pause).clone();
        if let Some((d, tx)) = pause {
            let _ = tx.send(());
            std::thread::sleep(d);
        }
        let hold = lk(&self.io_hold).clone();
        if let Some((tx, gate)) = hold {
            let _ = tx.send(());
            let (m, cv) = &*gate;
            let (_open, _) = cv.wait_timeout_while(lk(m), Duration::from_secs(30), |open| !*open).unwrap_or_else(|e| e.into_inner());
        }
    }

    // ---- the loop (design sec. 2.1) ----

    /// event_base_loop (event.c:1923-2025).
    ///
    /// # Safety
    /// The loop-thread contract: every callback registered on this base may be run on the calling thread (what it
    /// captures may be used there), and no other thread runs the base at the same time. Timers of this base may be
    /// created, started, stopped and reconfigured from any thread meanwhile: EvTimer's own state is atomic or behind a
    /// mutex (BUG-98), so no timer rule is part of this contract.
    // SAFETY: unsafe fn (K8, D-685): the obligation of the loop machinery is stated once, here at its entry; the private
    // steps `run_active`, `dispatch_ready_events`, `fire` and `call` are reached only from this fn. The three entries
    // (`EvLoop::run`, evcompat `event_base_loop` / `event_base_dispatch`) pass their callers' contract on.
    unsafe fn run_loop(&self, flags: i32) -> i32 {
        // event.c:1934-1939: if (base->running_loop) { event_warnx("%s: reentrant invocation. ..."); return -1; }
        {
            let mut st = lk(&self.state);
            if st.freed || st.sched.running_loop {
                return -1;
            }
            // event.c:1941: base->running_loop = 1;
            st.sched.running_loop = true;
            // event.c:1951: base->th_owner_id = EVTHREAD_GET_ID();
            st.sched.loop_thread = Some(std::thread::current().id());
            // event.c:1954: base->event_gotterm = base->event_break = 0;
            st.sched.got_term = false;
        }
        let pe = lk(&self.poll).take();
        let mut guard = PollGuard { core: self, pe };
        if guard.pe.is_none() {
            return -1;
        }
        let mut retval = 0;
        loop {
            let timeout = {
                let mut st = lk(&self.state);
                // K2: the base was freed (from a callback of this loop, or from another thread, which woke the poll):
                // -1, as on a freed base at entry; libevent reports a loop it cannot go on with as an error
                if st.freed {
                    retval = -1;
                    break;
                }
                // event.c:1960-1963: if (base->event_gotterm) { break; }
                if st.sched.got_term {
                    break;
                }
                // event.c:1967-1979: no wait while callbacks are active or with EVLOOP_NONBLOCK, else timeout_next
                let next = st.next_deadline();
                let busy = !st.sched.active.is_empty();
                let timeout = if busy || flags & LOOP_NONBLOCK != 0 {
                    Some(Duration::ZERO)
                } else {
                    next.map(|d| d.saturating_duration_since(Instant::now()))
                };
                // event.c:1981-1986: if (0==(flags&EVLOOP_NO_EXIT_ON_EMPTY) && !event_haveevents(base) && !N_ACTIVE_CALLBACKS(base)) { retval = 1; goto done; }
                if flags & LOOP_NO_EXIT_ON_EMPTY == 0 && !st.have_events() && !busy {
                    retval = 1;
                    break;
                }
                // invariant W: the queue and the heap top were read, and `polling` / `sleep_until` are written, in this
                // one section right before the poll
                let sleeps = timeout != Some(Duration::ZERO);
                st.sched.polling = sleeps;
                st.sched.sleep_until = if sleeps { next } else { None };
                timeout
            };
            // event.c:1992: res = evsel->dispatch(base, tv_p);
            let polled = {
                let (poll, events) = guard.pe.as_mut().expect("poll taken out");
                match poll.poll(events, timeout) {
                    Ok(()) => Ok(()),
                    Err(e) if e.kind() == std::io::ErrorKind::Interrupted => {
                        events.clear();
                        Ok(())
                    }
                    Err(e) => Err(e),
                }
            };
            // the post-poll section
            let (now, due, batch_end, fan_seq, snap_end) = {
                let mut st = lk(&self.state);
                #[cfg(test)]
                if st.sched.polling {
                    st.sleep_returns += 1;
                }
                st.sched.polling = false;
                st.sched.wake_pending = false;
                st.sched.sleep_until = None;
                // event.c:2001: update_time_cache(base); the `now` the timers of this pass are measured against
                let now = Instant::now();
                let due = st.next_deadline().is_some_and(|d| d <= now);
                // K6: the pre-poll snapshot is a boundary in activation sequence, not a count
                (now, due, st.seq, st.seq, st.sched.act_seq)
            };
            if polled.is_err() {
                // event.c:1994-1998: if (res == -1) { retval = -1; goto done; }
                retval = -1;
                break;
            }
            let ready = Self::ready_of(guard.pe.as_mut().expect("poll taken out"));
            // the head of the active queue: the activations made before the poll
            let mut n = self.run_active(Some(snap_end));
            n += self.dispatch_ready_events(&ready, fan_seq);
            // event.c:2003: timeout_process(base); fire gate: only when the earliest deadline is due at the post-poll now
            if due {
                n += self.fire(batch_end, now);
            }
            // event.c:2005-2006: event_process_active(base), until the queue is empty (event.c:1643)
            n += self.run_active(None);
            let empty = lk(&self.state).sched.active.is_empty();
            // event.c:2007-2010: if ((flags & EVLOOP_ONCE) && N_ACTIVE_CALLBACKS(base) == 0 && n != 0) done = 1;
            if flags & LOOP_ONCE != 0 && empty && n != 0 {
                break;
            }
            // event.c:2011-2012: else if (flags & EVLOOP_NONBLOCK) done = 1;
            if n == 0 && flags & LOOP_NONBLOCK != 0 {
                break;
            }
        }
        drop(guard);
        retval
    }
    // (token, r, w) of the poll's events, the Waker's token skipped. libevent's epoll mapping (epoll.c:489-492): EPOLLERR,
    // and EPOLLHUP without EPOLLRDHUP, give EV_READ|EV_WRITE. The event array grows as epoll.c:508-518 (timer_ev.rs:907-919).
    fn ready_of(pe: &mut (mio::Poll, mio::Events)) -> Vec<(usize, bool, bool)> {
        let events = &mut pe.1;
        let mut n = 0;
        let ready: Vec<(usize, bool, bool)> = events
            .iter()
            .inspect(|_| n += 1)
            .filter(|e| e.token() != WAKER_TOKEN)
            .map(|e| (e.token().0, e.is_readable() || e.is_read_closed() || e.is_error(), e.is_writable() || e.is_write_closed() || e.is_error()))
            .collect();
        // epoll.c:508: 	if (res == epollop->nevents && epollop->nevents < MAX_NEVENT) {
        if n >= events.capacity() && events.capacity() < MAX_NEVENT {
            // epoll.c:511: 		int new_nevents = epollop->nevents * 2;
            *events = mio::Events::with_capacity((events.capacity() * 2).min(MAX_NEVENT));
        }
        ready
    }
    // runs the active queue from the front: with `Some(snap_end)` the entries activated at sequence <= snap_end (the
    // pre-poll snapshot, K6: a boundary, so a deletion out of the middle of the queue cannot pull in a later entry),
    // with None until it is empty (entries appended while draining included). Activations made by these callbacks are
    // appended at the tail (event.c:3393). An `Activation::Event` whose event lost its active state is skipped and not
    // counted. Called only from `run_loop` (unsafe fn: loop-thread contract).
    fn run_active(&self, snap_end: Option<u64>) -> i32 {
        let mut n = 0;
        loop {
            let turn = {
                let mut st = lk(&self.state);
                if let Some(end) = snap_end {
                    if !st.sched.active.front().is_some_and(|(seq, _)| *seq <= end) {
                        break;
                    }
                }
                let Some((_, a)) = st.sched.active.pop_front() else { break };
                match a {
                    Activation::Exit => {
                        // event_loopexit_cb (event.c:1830-1833): base->event_gotterm = 1;
                        st.sched.got_term = true;
                        n += 1;
                        continue;
                    }
                    Activation::Once(f) => {
                        // K1 (H6 for once callbacks): the marker is set in the section that pops it
                        st.running = Some((Running::Once, std::thread::current().id()));
                        Turn::Now(f)
                    }
                    Activation::Event(id) => {
                        let Some(ev) = st.events.get_mut(&id) else { continue };
                        ev.queued = false;
                        let Some(res) = ev.active.take() else { continue };
                        match self.take_turn(&mut st, id, res) {
                            Some(turn) => turn,
                            None => {
                                n += 1;
                                continue;
                            }
                        }
                    }
                }
            };
            n += 1;
            self.call(turn);
        }
        n
    }
    // the fd callbacks of one poll (design sec. 2.4, steps 1-4). Called only from `run_loop` (unsafe fn: loop-thread
    // contract).
    fn dispatch_ready_events(&self, ready: &[(usize, bool, bool)], fan_seq: u64) -> i32 {
        let mut n = 0;
        // [deviation: timer_ev.008] across fds, epoll's report order
        for (i, &(token, r, w)) in ready.iter().enumerate() {
            // step 1: every inserted event armed for a ready direction at seq <= fan_seq, newest-armed first
            // (evmap.c:346 head insert, 434 list order); each becomes active with its bits (EVLIST_ACTIVE). The
            // `fan_seq` bound applies to Io entries too (review M8 (a): libevent activates in dispatch, before any
            // callback; recorded as a DEV timer_ev.007 sub-item: today's bridge fires any armed direction)
            let (fd, order) = {
                let mut st = lk(&self.state);
                let Some(&fd) = st.fd_by_token.get(&token) else { continue };
                let ids = st.fds.get(&fd).map(|e| e.sources.clone()).unwrap_or_default();
                let mut order: Vec<(u64, u64)> = Vec::new();
                let mut io = Vec::new();
                for id in ids {
                    let Some(ev) = st.events.get_mut(&id) else { continue };
                    let bits = (if r { ev.what & READ } else { 0 }) | (if w { ev.what & WRITE } else { 0 });
                    if bits != 0 && ev.inserted && ev.arm_seq <= fan_seq {
                        ev.active = Some(ev.active.unwrap_or(0) | bits);
                        order.push((ev.arm_seq, id));
                        if ev.kind == Kind::Io {
                            io.push(id);
                        }
                    }
                }
                // Io rule 1 (eager disarm, timer_ev.rs:930-940; review M8 (b)): every collected Io entry leaves the
                // fd's sources, then ONE forced sync for the fd, before any callback, so a re-arm inside a callback is
                // an ADD or MOD that re-evaluates readiness
                if !io.is_empty() {
                    for id in io {
                        Self::detach_fd(&mut st, id);
                    }
                    let _ = self.sync_fd(&mut st, fd, true);
                }
                order.sort_by(|a, b| b.0.cmp(&a.0));
                (fd, order)
            };
            // steps 2-3: each at its own turn; an earlier callback may have deleted or freed it (then it is skipped)
            for (j, &(_, id)) in order.iter().enumerate() {
                let turn = {
                    let mut st = lk(&self.state);
                    let Some(res) = st.events.get_mut(&id).and_then(|ev| ev.active.take()) else { continue };
                    self.take_turn(&mut st, id, res)
                };
                if let Some(turn) = turn {
                    n += 1;
                    // K7: a panicking callback leaves the rest of the batch runnable (`fan_out_unwound`), then unwinds on
                    if let Err(p) = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| self.call(turn))) {
                        self.fan_out_unwound(&order[j + 1..], fd, token, &ready[i + 1..]);
                        std::panic::resume_unwind(p);
                    }
                }
            }
            // step 4 (r4, H2): for EVERY ready fd entry, whether or not a callback of it ran: when the entry still exists
            // under its own token and a persistent event on it is still inserted, a MOD of the full union, so a fd that
            // is still ready is reported again in the next pass (level-triggered epoll in libevent; mio is edge-triggered)
            let mut st = lk(&self.state);
            let again = st.fds.get(&fd).is_some_and(|e| {
                e.token == token && e.sources.iter().any(|id| st.events.get(id).is_some_and(|ev| ev.inserted && ev.persistent()))
            });
            if again {
                #[cfg(test)]
                {
                    st.rearm_mods += 1;
                }
                let _ = self.sync_fd(&mut st, fd, true);
            }
        }
        n
    }
    // K7: a fan-out callback panicked. `rest` are the entries of the fd collected after it, `rest_ready` the ready fds of
    // the batch not reached yet. In one section: every rest entry that is still active and not queued is put at the
    // FRONT of the active queue in fan-out order (it is on libevent's active queue already; any sequence <= the current
    // `act_seq` keeps the K6 boundary rule: 0), and the current fd and each rest fd whose entry still has its token get a
    // forced MOD (their edges were consumed by the poll; without it they are lost, the reason of H2).
    fn fan_out_unwound(&self, rest: &[(u64, u64)], fd: i32, token: usize, rest_ready: &[(usize, bool, bool)]) {
        let mut st = lk(&self.state);
        for &(_, id) in rest.iter().rev() {
            let Some(ev) = st.events.get_mut(&id) else { continue };
            if ev.active.is_some() && !ev.queued {
                ev.queued = true;
                st.sched.active.push_front((0, Activation::Event(id)));
            }
        }
        let mut again = vec![(token, fd)];
        again.extend(rest_ready.iter().filter_map(|&(t, _, _)| st.fd_by_token.get(&t).map(|&f| (t, f))));
        for (t, f) in again {
            if st.fds.get(&f).is_some_and(|e| e.token == t) {
                let _ = self.sync_fd(&mut st, f, true);
            }
        }
    }
    // the due timers in (deadline, arming order) order (the rules of the bridge's fire, timer_ev.rs:716-763): due at the
    // post-poll `now` within 1 ms, armed at seq <= batch_end (a timer armed in this pass waits for the next one). EvTimer
    // entries and evcompat timeouts share this one heap and arming sequence (K4). Called only from `run_loop` (unsafe fn:
    // loop-thread contract).
    fn fire(&self, batch_end: u64, now: Instant) -> i32 {
        let due_by = now + Duration::from_millis(1);
        let mut n = 0;
        loop {
            let turn = {
                let mut st = lk(&self.state);
                let Some(&Reverse((deadline, seq, id, gen))) = st.heap.peek() else { break };
                if !st.armed.get(&id).is_some_and(|a| a.gen == gen) {
                    st.heap.pop();
                    continue;
                }
                if deadline > due_by || seq > batch_end {
                    break;
                }
                st.heap.pop();
                match st.armed[&id].repeat {
                    // a persistent timeout runs at an interval after the time it was scheduled for, after now if it fell behind
                    Some(every) => {
                        let mut next = deadline + every;
                        if next < now {
                            next = now + every;
                        }
                        st.arm_at(id, next, Some(every));
                    }
                    None => {
                        st.armed.remove(&id);
                    }
                }
                let Some(ev) = st.events.get_mut(&id) else { continue };
                // already active (event_active): EV_TIMEOUT joins its result bits and it runs at its queue turn (event.c:2939-2942)
                if let Some(bits) = ev.active.as_mut() {
                    *bits |= TIMEOUT;
                    continue;
                }
                match self.take_turn(&mut st, id, TIMEOUT) {
                    Some(turn) => turn,
                    None => continue,
                }
            };
            n += 1;
            self.call(turn);
        }
        n
    }

    // ---- producers ----

    // append `a` to the active queue (with the wake rule of invariant W); false when the base is freed
    fn push_activation(&self, a: Activation) -> bool {
        let wake = {
            let mut st = lk(&self.state);
            if st.freed {
                return false;
            }
            st.sched.push_back(a);
            st.sched.wake_needed(true, None)
        };
        if wake {
            self.wake();
        }
        true
    }
    // event_active_nolock_ (event.c:2925-2950)
    fn activate(&self, id: u64, res: i16) {
        let wake = {
            let mut st = lk(&self.state);
            let Some(ev) = st.events.get_mut(&id) else { return };
            match ev.active.as_mut() {
                Some(bits) => {
                    *bits |= res;
                    false
                }
                None => {
                    ev.active = Some(res);
                    if !ev.queued {
                        ev.queued = true;
                        st.sched.push_back(Activation::Event(id));
                    }
                    st.sched.wake_needed(true, None)
                }
            }
        };
        if wake {
            self.wake();
        }
    }
    fn new_event(&self, fd: i32, what: i16, cb: EvCb) -> Option<u64> {
        let mut st = lk(&self.state);
        if st.freed {
            return None;
        }
        st.next_id += 1;
        let id = st.next_id;
        st.events.insert(id, EvEvent::new(fd, what, Kind::Ev, cb));
        Some(id)
    }
    // event_add_nolock_ (event.c:2600-2760) for the subset: fd events take no timeout; a timeout event (no fd part) is
    // armed by `tv` (None: nothing to do)
    fn add(&self, id: u64, tv: Option<Duration>) -> i32 {
        let wake = {
            let mut st = lk(&self.state);
            let Some(ev) = st.events.get(&id) else { return -1 };
            if ev.what & (READ | WRITE) != 0 {
                if tv.is_some() {
                    // read/write timeouts are not in the subset (no caller)
                    crate::tr_logAddDebug!(b"evcompat event_add: a timeout on an fd event is not supported".to_vec());
                    return -1;
                }
                // event.c:2647-2648: only an event that is neither inserted nor active is added to the fd map
                if ev.inserted || ev.active.is_some() {
                    return 0;
                }
                return if self.insert_fd(&mut st, id).is_ok() { 0 } else { -1 };
            }
            let Some(d) = tv else { return 0 };
            // event.c:2692-2704: re-arming a timeout that is active because of a timeout takes it off the active queue
            if ev.active.is_some_and(|bits| bits & TIMEOUT != 0) {
                st.unqueue(id);
                if let Some(ev) = st.events.get_mut(&id) {
                    ev.active = None;
                }
            }
            let persistent = st.events[&id].persistent();
            let deadline = Instant::now() + d;
            st.arm_at(id, deadline, persistent.then_some(d));
            st.sched.wake_needed(false, Some(deadline))
        };
        if wake {
            self.wake();
        }
        0
    }
    // event_del (autoblocking): when another thread runs the event's callback right now, wait for it to return. The
    // removal of the last inserted fd part wakes a polling loop (K2), after the wait.
    fn del(&self, id: u64) -> i32 {
        let mut st = lk(&self.state);
        if !st.events.contains_key(&id) {
            return -1;
        }
        let wake = self.delete(&mut st, id) && st.removal_wake();
        drop(self.wait_not_running(st, Running::Event(id)));
        if wake {
            self.wake();
        }
        0
    }
    // event_free: event_del, then the event is forgotten; its closure is dropped after `state` is released
    fn free_event(&self, id: u64) {
        let mut st = lk(&self.state);
        let wake = self.delete(&mut st, id) && st.removal_wake();
        let removed = st.events.remove(&id);
        drop(self.wait_not_running(st, Running::Event(id)));
        if wake {
            self.wake();
        }
        drop(removed);
    }
    // event_pending (event.c:2375-2410) without the tv part
    pub(crate) fn pending(&self, id: u64, what: i16) -> i32 {
        let st = lk(&self.state);
        let Some(ev) = st.events.get(&id) else { return 0 };
        let mut flags = 0;
        if ev.inserted {
            flags |= ev.what & (READ | WRITE);
        }
        if let Some(bits) = ev.active {
            flags |= bits;
        }
        if st.armed.contains_key(&id) {
            flags |= TIMEOUT;
        }
        i32::from(flags & what & (TIMEOUT | READ | WRITE))
    }
    // event_base_free: registry removal is the caller's. K1 (addendum 2): in ONE section `freed` is set and the active
    // queue, the events (once events included), the timeouts, the fd registrations and the io-watch count are taken
    // out, and the K2 wake of a polling loop is decided; after it no new turn can start (every turn is taken in a
    // section that finds its entry or pops the queue, H6). Then, with no lock held (Condvar), it waits while a callback
    // of this base runs on ANOTHER thread (a turn taken before that section has its marker set in its taking section);
    // on the loop thread itself (a callback freeing its own base) it does not wait. What was taken out is dropped after
    // the last unlock (design sec. 2.7, F9).
    fn free(&self) {
        let me = std::thread::current().id();
        let (queue, events, wake) = {
            let mut st = lk(&self.state);
            st.freed = true;
            for (fd, entry) in std::mem::take(&mut st.fds) {
                if entry.registered.is_some() {
                    #[cfg(test)]
                    st.epoll_log.push(("DEL", fd, false, false));
                    let _ = self.registry.deregister(&mut mio::unix::SourceFd(&fd));
                }
            }
            st.fd_by_token.clear();
            st.armed.clear();
            st.heap.clear();
            st.io_watches = 0;
            let wake = st.sched.polling && !st.sched.wake_pending;
            if wake {
                st.sched.wake_pending = true;
            }
            (std::mem::take(&mut st.sched.active), std::mem::take(&mut st.events), wake)
        };
        if wake {
            self.wake();
        }
        let mut st = lk(&self.state);
        while st.running.is_some_and(|(_, t)| t != me) {
            st = self.idle.wait(st).unwrap_or_else(std::sync::PoisonError::into_inner);
        }
        drop(st);
        drop(queue);
        drop(events);
    }

    // ---- bridge-facing API (addendum 1.4; timer_ev.rs's native branches forward here). Safe, no obligation on the
    // caller: every fn checks its entry and refuses on a freed core (review M6: no entry made, no epoll call). ----

    /// An id from the one id counter of this base (evcompat events, EvTimer ids, watch entries), no entry.
    pub(crate) fn reserve_id(&self) -> u64 {
        let mut st = lk(&self.state);
        st.next_id += 1;
        st.next_id
    }
    /// EvTimer `start`: creates timer entry `id` (no fd part, `what = PERSIST`, review M1) with `make()` when absent,
    /// then arms it `delay` from now, then every `repeat` (None: once); replaces an earlier arming of the same id.
    /// Invariant W producer step. A no-op on a freed core (the caller, `EvTimer::start`, cannot see that: it sets
    /// `is_running_` anyway (stored before the arm, BUG-98), see the timer_ev.rs note and S2-record sec. 7). `make` is called only when the entry is
    /// absent and is dropped under `state` when the entry exists (X4): it must own nothing whose drop takes a lock.
    pub(crate) fn arm_timer(&self, id: u64, delay: Duration, repeat: Option<Duration>, make: impl FnOnce() -> Box<dyn FnMut(i32, i16) + Send>) {
        let wake = {
            let mut st = lk(&self.state);
            if st.freed {
                return;
            }
            st.events.entry(id).or_insert_with(|| EvEvent::new(-1, PERSIST, Kind::Ev, EvCb::Many(Arc::new(Mutex::new(make())))));
            let deadline = Instant::now() + delay;
            st.arm_at(id, deadline, repeat);
            st.sched.wake_needed(false, Some(deadline))
        };
        if wake {
            self.wake();
        }
    }
    /// EvTimer `stop` / drop: the entry is removed (heap compacted); when another thread runs its callback right now,
    /// waits for it to return; the closure is dropped after `state` is released. No wake (a timer-only removal,
    /// event.c:2843-2850).
    pub(crate) fn disarm_timer(&self, id: u64) {
        self.free_event(id);
    }
    /// FdWatch: a persistent READ entry on `fd`, inserted now (ADD); `cb(fd)` runs at its turns. Err when the ADD fails
    /// or the core is freed.
    pub(crate) fn watch_fd(&self, fd: i32, mut cb: Box<dyn FnMut(i32) + Send>) -> std::io::Result<u64> {
        let f: Box<dyn FnMut(i32, i16) + Send> = Box::new(move |fd, _res| cb(fd));
        let (r, failed) = {
            let mut st = lk(&self.state);
            if st.freed {
                return Err(std::io::Error::other("the event base was freed"));
            }
            st.next_id += 1;
            let id = st.next_id;
            st.events.insert(id, EvEvent::new(fd, READ | PERSIST, Kind::Ev, EvCb::Many(Arc::new(Mutex::new(f)))));
            match self.insert_fd(&mut st, id) {
                Ok(()) => (Ok(id), None),
                Err(e) => (Err(e), st.events.remove(&id)),
            }
        };
        drop(failed);
        r
    }
    /// IoWatch: two Io entries on `fd`, `on_read` (READ) and `on_write` (WRITE), nothing armed; the watch keeps the loop
    /// alive (Io rule 5). None on a freed core.
    pub(crate) fn add_io_watch(&self, fd: i32, mut on_read: Box<dyn FnMut(i32) + Send>, mut on_write: Box<dyn FnMut(i32) + Send>) -> Option<(u64, u64)> {
        let r: Box<dyn FnMut(i32, i16) + Send> = Box::new(move |fd, _res| on_read(fd));
        let w: Box<dyn FnMut(i32, i16) + Send> = Box::new(move |fd, _res| on_write(fd));
        let mut st = lk(&self.state);
        if st.freed {
            return None;
        }
        st.next_id += 1;
        let rid = st.next_id;
        st.events.insert(rid, EvEvent::new(fd, READ, Kind::Io, EvCb::Many(Arc::new(Mutex::new(r)))));
        st.next_id += 1;
        let wid = st.next_id;
        st.events.insert(wid, EvEvent::new(fd, WRITE, Kind::Io, EvCb::Many(Arc::new(Mutex::new(w)))));
        st.io_watches += 1;
        Some((rid, wid))
    }
    /// event_add (on) / event_del (off) of one IoWatch direction (Io rules 2-4). On: the fd part is inserted even when
    /// the entry is active (rule 2: an active direction re-armed by its sibling runs at its turn and stays armed); an
    /// inserted one keeps its arming sequence. Off: the fd part is removed and `active` cleared (rule 3), never waits.
    /// Either way it ends in a forced sync of the fd (rule 4, review M4: today's `set_armed` always ends in `sync_io`,
    /// which MODs whenever registered and something stays armed). A no-op on a freed core.
    pub(crate) fn set_io_armed(&self, id: u64, on: bool) {
        let wake = {
            let mut st = lk(&self.state);
            if st.freed {
                return;
            }
            let Some(ev) = st.events.get_mut(&id) else { return };
            let (fd, inserted) = (ev.fd, ev.inserted);
            let mut removed = false;
            if on {
                if !inserted {
                    Self::attach_fd(&mut st, id);
                }
            } else {
                ev.active = None;
                removed = Self::detach_fd(&mut st, id).is_some();
            }
            let _ = self.sync_fd(&mut st, fd, true);
            removed && st.removal_wake()
        };
        if wake {
            self.wake();
        }
    }
    /// FdWatch / IoWatch drop: every entry of `ids` is removed in one section (an IoWatch's two directions leave the fd
    /// together: one sync, as today's single deregister), `io_watches` drops by one for an IoWatch; then it waits while
    /// another thread runs one of their callbacks (one callback at a time); the removal wake (K2) after the wait; the
    /// closures are dropped after `state` is released.
    pub(crate) fn remove_watch(&self, ids: &[u64], io: bool) {
        let me = std::thread::current().id();
        let (removed, wake) = {
            let mut st = lk(&self.state);
            let mut fds = Vec::new();
            for &id in ids {
                if let Some(fd) = Self::detach_fd(&mut st, id) {
                    fds.push(fd);
                }
                if st.armed.remove(&id).is_some() {
                    st.compact();
                }
                st.unqueue(id);
            }
            fds.dedup();
            for &fd in &fds {
                let _ = self.sync_fd(&mut st, fd, io);
            }
            let removed: Vec<EvEvent> = ids.iter().filter_map(|id| st.events.remove(id)).collect();
            let watch_gone = io && !st.freed && st.io_watches > 0;
            if watch_gone {
                st.io_watches -= 1;
            }
            let wake = (!fds.is_empty() || watch_gone) && st.removal_wake();
            while st.running.is_some_and(|(r, t)| t != me && matches!(r, Running::Event(x) if ids.contains(&x))) {
                st = self.idle.wait(st).unwrap_or_else(std::sync::PoisonError::into_inner);
            }
            (removed, wake)
        };
        if wake {
            self.wake();
        }
        drop(removed);
    }
    /// test hook (`queued_for_test`): entries in the deadline heap (live and stale)
    #[cfg(test)]
    pub(crate) fn heap_len(&self) -> usize {
        lk(&self.state).heap.len()
    }
    /// test hook (`registered_for_test`, G11): what epoll holds for this IoWatch: the fd entry's registered interest AND
    /// the watch's inserted directions; None when neither direction is registered
    #[cfg(test)]
    pub(crate) fn io_registered(&self, read_id: u64, write_id: u64) -> Option<(bool, bool)> {
        let st = lk(&self.state);
        let fd = st.events.get(&read_id)?.fd;
        let reg = st.fds.get(&fd)?.registered?;
        let ins = |id: u64| st.events.get(&id).is_some_and(|ev| ev.inserted);
        let (r, w) = (reg.is_readable() && ins(read_id), reg.is_writable() && ins(write_id));
        (r || w).then_some((r, w))
    }
    /// test hook (RW-31c `set_io_pause_for_test`)
    #[cfg(test)]
    pub(crate) fn set_io_pause(&self, pause: Option<(Duration, std::sync::mpsc::Sender<()>)>) {
        *lk(&self.io_pause) = pause;
    }
    /// test hook (RW-31c `set_io_hold_for_test`)
    #[cfg(test)]
    pub(crate) fn set_io_hold(&self, hold: Option<(std::sync::mpsc::Sender<()>, crate::timer_ev::IoGate)>) {
        *lk(&self.io_hold) = hold;
    }
    /// test hook (BUG-98 R98c): with Some((id, tx, gate)), `start` of the timer `id` sends on tx right after its arm and
    /// holds until the gate is open (30 s safety bound); other timers of this core are not touched
    #[cfg(test)]
    pub(crate) fn set_start_hold(&self, hold: Option<(u64, std::sync::mpsc::Sender<()>, crate::timer_ev::IoGate)>) {
        *lk(&self.start_hold) = hold;
    }
    /// test hook (BUG-98 S3/S4): with Some((id, tx, gate)), the code at the named point ("drop", "apply") of timer `id`
    /// sends on tx and holds until the gate is open (30 s safety bound); None clears the point
    #[cfg(test)]
    pub(crate) fn set_hold_at(&self, point: &'static str, hold: Option<(u64, std::sync::mpsc::Sender<()>, crate::timer_ev::IoGate)>) {
        let mut v = lk(&self.hold_at);
        v.retain(|h| h.0 != point);
        if let Some((id, tx, gate)) = hold {
            v.push((point, id, tx, gate));
        }
    }
    #[cfg(test)]
    pub(crate) fn hold_at_hook(&self, point: &'static str, id: u64) {
        let hold = lk(&self.hold_at).iter().find(|h| h.0 == point && h.1 == id).map(|h| (h.2.clone(), Arc::clone(&h.3)));
        if let Some((tx, gate)) = hold {
            let _ = tx.send(());
            let (m, cv) = &*gate;
            let (_open, _) = cv.wait_timeout_while(lk(m), Duration::from_secs(30), |open| !*open).unwrap_or_else(|e| e.into_inner());
        }
    }
    /// the hold of `set_start_hold` (called by `EvTimer::start` after the arm)
    #[cfg(test)]
    pub(crate) fn start_test_hook(&self, id: u64) {
        let hold = lk(&self.start_hold).clone();
        if let Some((hid, tx, gate)) = hold {
            if hid == id {
                let _ = tx.send(());
                let (m, cv) = &*gate;
                let (_open, _) = cv.wait_timeout_while(lk(m), Duration::from_secs(30), |open| !*open).unwrap_or_else(|e| e.into_inner());
            }
        }
    }
    /// A clone of the registry (the native bridge's unused `registry` field: one more descriptor of the same epoll
    /// instance, review M12).
    pub(crate) fn registry_clone(&self) -> std::io::Result<mio::Registry> {
        self.registry.try_clone()
    }
}

// ---- owner API (design sec. 2.1, 2.2, 2.6) ----

/// The owner of a native base: `Drop` is `event_base_free`. The base's key (`base()`) is what the evcompat functions and,
/// from the bridge integration on, `EvTimerMaker`/`FdWatch`/`IoWatch` take.
pub struct EvLoop {
    core: Arc<LoopCore>,
}
impl EvLoop {
    /// A new native base, registered under a fresh key.
    pub fn new() -> std::io::Result<EvLoop> {
        let key = new_key();
        let core = LoopCore::new(key)?;
        lk(&LOOPS).insert(key, core.clone());
        Ok(EvLoop { core })
    }
    /// The base's key (never dereferenced).
    pub fn base(&self) -> *mut evcompat::event_base {
        std::ptr::without_provenance_mut(self.core.key)
    }
    /// event_base_loop on this base (design sec. 2.1): -1 when a loop of this base already runs (re-entrant or on
    /// another thread) or after it was freed; 1 when it ended because nothing was left; else 0.
    ///
    /// # Safety
    /// The loop-thread contract: every callback registered on this base may be run on the calling thread (what it
    /// captures may be used there), and no other thread runs the base at the same time. Timers of this base may be
    /// created, started, stopped and reconfigured from any thread meanwhile: EvTimer's own state is atomic or behind a
    /// mutex (BUG-98), so no timer rule is part of this contract. (The second half is also
    /// checked at run time: a concurrent run returns -1.)
    // SAFETY: unsafe fn (D-10603, K8): the callbacks registered on this base run on the calling thread; only the caller
    // can vouch that this is allowed (the loop-thread contract in # Safety), so the obligation stays with it and is
    // passed on to `run_loop`, whose contract it is.
    pub unsafe fn run(&self, flags: i32) -> i32 {
        // SAFETY: the caller's loop-thread contract (# Safety) is passed on to `run_loop`, whose contract it is: callbacks registered on this base may run on this thread and no other thread runs the base.
        unsafe { self.core.run_loop(flags) }
    }
    /// event_base_loopexit(base, NULL): an immediate activation; the loop ends after the queue it is in has run.
    pub fn loopexit(&self) -> i32 {
        if self.core.push_activation(Activation::Exit) { 0 } else { -1 }
    }
    /// event_base_once(base, -1, EV_TIMEOUT, .., NULL): `f` runs once, on the loop thread, in the next pass.
    pub fn once_now(&self, f: Box<dyn FnOnce() + Send>) -> i32 {
        if self.core.push_activation(Activation::Once(f)) { 0 } else { -1 }
    }
    /// Whether the calling thread runs this loop now.
    pub fn am_in_loop_thread(&self) -> bool {
        lk(&self.core.state).sched.loop_thread == Some(std::thread::current().id())
    }
}
/// Dropping the owner is `event_base_free`: it waits while a callback of this base runs on another thread (as
/// libevent's event_del, which event_base_free applies to every pending event, event.c:874-877, 2887-2894); it must not
/// be dropped on a thread that holds something such a callback waits for.
impl Drop for EvLoop {
    fn drop(&mut self) {
        evcompat::event_base_free(self.base());
    }
}

/// RW-31f S2 (design r4 sec. 2.6): `EvLoop::once_now` by base key, for the thread that runs a loop it does not own (the
/// session thread gets the key, as upstream's session_thread_func gets the `event_base*`). -1 on an unknown or freed
/// base; `f` is then dropped on the calling thread, never run.
pub fn once_now(base: *mut evcompat::event_base, f: Box<dyn FnOnce() + Send>) -> i32 {
    match loop_of(base as usize) {
        Some(core) if core.push_activation(Activation::Once(f)) => 0,
        _ => -1,
    }
}

/// The Rust form of `event_new(base, -1, 0, cb, arg)` + `event_active`: a callback that runs on the loop thread once per
/// activation; activations made while it is active coalesce (event.c:2939-2942). Dropping it is `event_free`: it waits
/// for a run of the callback on another thread (never when dropped from the callback itself).
pub struct ActiveEvent {
    core: Arc<LoopCore>,
    id: u64,
}
impl ActiveEvent {
    /// None when the loop was freed.
    pub fn new(lp: &EvLoop, mut cb: Box<dyn FnMut() + Send>) -> Option<ActiveEvent> {
        let f: Box<dyn FnMut(i32, i16) + Send> = Box::new(move |_, _| cb());
        let id = lp.core.new_event(-1, 0, EvCb::Many(Arc::new(Mutex::new(f))))?;
        Some(ActiveEvent { core: lp.core.clone(), id })
    }
    /// event_active(ev, 0, 0); a call from another thread wakes the loop (design sec. 2.3).
    pub fn activate(&self) {
        self.core.activate(self.id, 0);
    }
}
impl Drop for ActiveEvent {
    fn drop(&mut self) {
        self.core.free_event(self.id);
    }
}

// ---- test hooks ----
#[cfg(test)]
pub(crate) mod test_hooks {
    use super::*;
    fn core(base: *mut evcompat::event_base) -> Arc<LoopCore> {
        loop_of(base as usize).expect("a live native base")
    }
    /// epoll MODs made by the level re-arm (step 4) on this base so far
    pub(crate) fn rearm_mods(base: *mut evcompat::event_base) -> u64 {
        lk(&core(base).state).rearm_mods
    }
    /// Waker::wake calls on this base so far
    pub(crate) fn wakes(base: *mut evcompat::event_base) -> usize {
        core(base).wakes.load(Ordering::Relaxed)
    }
    /// the loop of this base is in its blocking poll
    pub(crate) fn polling(base: *mut evcompat::event_base) -> bool {
        lk(&core(base).state).sched.polling
    }
    /// returns of the loop of this base from a blocking poll (entered with `polling` set) so far (HK-41 part c)
    pub(crate) fn sleep_returns(base: *mut evcompat::event_base) -> u64 {
        lk(&core(base).state).sleep_returns
    }
    /// the Poll is in the base (no loop has it taken out)
    pub(crate) fn poll_present(base: *mut evcompat::event_base) -> bool {
        lk(&core(base).poll).is_some()
    }
    /// a loop of this base runs now
    pub(crate) fn running_loop(base: *mut evcompat::event_base) -> bool {
        lk(&core(base).state).sched.running_loop
    }
    /// (events, fd entries, armed timeouts, queued activations) of this base
    pub(crate) fn counts(base: *mut evcompat::event_base) -> (usize, usize, usize, usize) {
        let c = core(base);
        let st = lk(&c.state);
        (st.events.len(), st.fds.len(), st.armed.len(), st.sched.active.len())
    }
    /// the token of the fd entry of `fd` (None: no entry)
    pub(crate) fn fd_token(base: *mut evcompat::event_base, fd: i32) -> Option<usize> {
        lk(&core(base).state).fds.get(&fd).map(|e| e.token)
    }
    /// the epoll calls made on `fd` of this base so far, in order: (op, fd, read, write) of the resulting interest
    pub(crate) fn epoll_log(base: *mut evcompat::event_base, fd: i32) -> Vec<EpollCall> {
        lk(&core(base).state).epoll_log.iter().filter(|c| c.1 == fd).copied().collect()
    }
    /// live IoWatches of this base
    pub(crate) fn io_watches(base: *mut evcompat::event_base) -> usize {
        lk(&core(base).state).io_watches
    }
}

// ---- evcompat (design sec. 2.5) ----

/// The libevent subset on native bases, with the bindgen signatures of crates/tr-libevent-sys (so `as i16`, `as c_short`
/// and `as i32` casts in the callers compile unchanged). Keys only: `event_base` and `event` are zero-sized opaque types,
/// a pointer to one is a registry key that is never dereferenced.
// [deviation: ev_loop.001]
// [deviation: ev_loop.002]
pub mod evcompat {
    use super::{event_of, lk, loop_of, new_key, Activation, EvCb, LoopCore, EV_KEYS, LOOPS, PERSIST, READ, WRITE};
    use std::ffi::{c_int, c_short, c_void};
    use std::marker::{PhantomData, PhantomPinned};
    use std::sync::Arc;

    /// Opaque base key (zero-sized, `!Send`, `!Sync`, `!Unpin`, like a bindgen opaque type).
    #[repr(C)]
    pub struct event_base {
        _p: [u8; 0],
        _m: PhantomData<(*mut u8, PhantomPinned)>,
    }
    /// Opaque event key (zero-sized, `!Send`, `!Sync`, `!Unpin`).
    #[repr(C)]
    pub struct event {
        _p: [u8; 0],
        _m: PhantomData<(*mut u8, PhantomPinned)>,
    }
    pub type timeval = libc::timeval;
    pub type evutil_socket_t = c_int;
    // SAFETY: a type, not an operation: the callback type of the bindgen signature (event_callback_fn); calls of it
    // happen only in the two callback blocks of event_new and event_base_once below.
    pub type event_callback_fn = Option<unsafe extern "C" fn(evutil_socket_t, c_short, *mut c_void)>;

    pub const EV_TIMEOUT: u32 = 1;
    pub const EV_READ: u32 = 2;
    pub const EV_WRITE: u32 = 4;
    pub const EV_SIGNAL: u32 = 8;
    pub const EV_PERSIST: u32 = 16;
    pub const EV_ET: u32 = 32;
    pub const EV_CLOSED: u32 = 128;
    pub const EVLOOP_ONCE: u32 = 1;
    pub const EVLOOP_NONBLOCK: u32 = 2;
    pub const EVLOOP_NO_EXIT_ON_EMPTY: u32 = 4;

    fn key_ptr<T>(key: usize) -> *mut T {
        std::ptr::without_provenance_mut(key)
    }
    fn read_tv(tv: Option<&timeval>) -> Option<std::time::Duration> {
        tv.map(super::duration_of)
    }

    /// A new native base; null when the poll cannot be created (libevent returns NULL).
    pub fn event_base_new() -> *mut event_base {
        let key = new_key();
        match LoopCore::new(key) {
            Ok(core) => {
                lk(&LOOPS).insert(key, core);
                key_ptr(key)
            }
            Err(_) => std::ptr::null_mut(),
        }
    }
    /// Removes the base from the registry, then frees its events, once events, queue and registrations outside the
    /// lock (design sec. 2.7). The keys of its events become registry misses. A miss does nothing.
    ///
    /// Waits while a callback of this base runs on another thread (as libevent's event_del, which event_base_free
    /// applies to every pending event, event.c:874-877, 2887-2894); it must not be called on a thread that holds
    /// something such a callback waits for. When it returns, no callback of the base runs or will run. Called from a
    /// callback of the base itself it does not wait: that loop returns -1 at the top of its next pass.
    pub fn event_base_free(base: *mut event_base) {
        let Some(core) = lk(&LOOPS).remove(&(base as usize)) else { return };
        core.free();
        let w = Arc::downgrade(&core);
        lk(&EV_KEYS).retain(|_, (e, _)| !e.ptr_eq(&w));
    }
    /// event_base_loop. -1 on an unknown base, a re-entrant or concurrent run; 1 when nothing was left; else 0.
    ///
    /// # Safety
    /// The loop-thread contract: every callback registered on this base may be run on the calling thread (what it
    /// captures may be used there), and no other thread runs the base at the same time. Timers of this base may be
    /// created, started, stopped and reconfigured from any thread meanwhile: EvTimer's own state is atomic or behind a
    /// mutex (BUG-98), so no timer rule is part of this contract.
    // SAFETY: unsafe fn (D-10603): it enters the loop with a raw base key; which thread may run the callbacks registered on
    // the base only the caller can vouch for (the loop-thread contract in # Safety), so the obligation stays with it.
    pub unsafe fn event_base_loop(base: *mut event_base, flags: c_int) -> c_int {
        match loop_of(base as usize) {
            // SAFETY: the caller's loop-thread contract (# Safety) is passed on to `run_loop`, whose contract it is: callbacks registered on this base may run on this thread and no other thread runs the base.
            Some(core) => unsafe { core.run_loop(flags) },
            None => -1,
        }
    }
    /// event_base_dispatch = event_base_loop(base, 0).
    ///
    /// # Safety
    /// As `event_base_loop`: the loop-thread contract.
    // SAFETY: unsafe fn (D-10603): it enters the loop with a raw base key; which thread may run the callbacks registered on
    // the base only the caller can vouch for (the loop-thread contract in # Safety), so the obligation stays with it.
    pub unsafe fn event_base_dispatch(base: *mut event_base) -> c_int {
        match loop_of(base as usize) {
            // SAFETY: the caller's loop-thread contract (# Safety) is passed on to `run_loop`, whose contract it is: callbacks registered on this base may run on this thread and no other thread runs the base.
            Some(core) => unsafe { core.run_loop(0) },
            None => -1,
        }
    }
    /// event_base_loopexit (event.c:1844-1847): NULL or zero tv: an immediate activation; else a one-shot timeout whose
    /// turn appends it. -1 on an unknown base.
    ///
    /// # Safety
    /// `tv` is null, or aligned and valid for reads of one `timeval` for the duration of the call.
    // SAFETY: unsafe fn (D-10603): it reads the caller's `*const timeval`, whose validity only the caller can vouch for
    // (# Safety); the one read below carries its own note.
    // [deviation: ev_loop.005]
    pub unsafe fn event_base_loopexit(base: *mut event_base, tv: *const timeval) -> c_int {
        let Some(core) = loop_of(base as usize) else { return -1 };
        // SAFETY: the caller's contract: tv is null, or aligned and valid for reads of one timeval during this call.
        let d = read_tv(unsafe { tv.as_ref() });
        match d.filter(|d| !d.is_zero()) {
            None => {
                if core.push_activation(Activation::Exit) {
                    0
                } else {
                    -1
                }
            }
            Some(d) => match core.new_event(-1, 0, EvCb::Exit) {
                Some(id) => core.add(id, Some(d)),
                None => -1,
            },
        }
    }
    /// event_base_got_exit: the last run of the base ended by a loopexit (reset when a run starts).
    pub fn event_base_got_exit(base: *mut event_base) -> c_int {
        loop_of(base as usize).map_or(0, |core| c_int::from(lk(&core.state).sched.got_term))
    }
    /// Always 0: `event_base_loopbreak` is not provided.
    // [deviation: ev_loop.004]
    pub fn event_base_got_break(_base: *mut event_base) -> c_int {
        0
    }
    /// event_new. Null on an unknown base, or when `what` has `EV_SIGNAL`, `EV_ET` or `EV_CLOSED`, or `cb` is None (the
    /// subset has no backend for them; no caller).
    ///
    /// # Safety
    /// `cb` may be called with `fd`, the result bits and `arg` on the base's loop thread (the thread admitted by the
    /// loop-thread contract of `event_base_loop`), any number of times until `event_free(ev)` returns; `arg` must be
    /// valid for that and may be used on that thread.
    // SAFETY: unsafe fn (D-10603): it stores a C callback and its raw `arg`, which the loop thread later calls; their
    // validity and thread use only the caller can vouch for (# Safety); the one call carries its own note.
    // [deviation: ev_loop.003]
    pub unsafe fn event_new(base: *mut event_base, fd: c_int, what: c_short, cb: event_callback_fn, arg: *mut c_void) -> *mut event {
        let Some(core) = loop_of(base as usize) else { return std::ptr::null_mut() };
        let unsupported = (EV_SIGNAL | EV_ET | EV_CLOSED) as c_short;
        let Some(cb) = cb.filter(|_| what & unsupported == 0) else {
            crate::tr_logAddDebug!(b"evcompat event_new: EV_SIGNAL, EV_ET, EV_CLOSED or a NULL callback are not supported".to_vec());
            return std::ptr::null_mut();
        };
        let arg = arg as usize;
        let f: Box<dyn FnMut(i32, i16) + Send> = Box::new(move |fd, res| {
            // SAFETY: contract of event_new: cb may be called with fd, the result bits and arg on the loop thread until
            // event_free(ev) returned, and arg is valid for that; this closure runs only as a turn of the loop.
            unsafe { cb(fd, res, arg as *mut c_void) }
        });
        let Some(id) = core.new_event(fd, what & (READ | WRITE | PERSIST), EvCb::Many(Arc::new(std::sync::Mutex::new(f)))) else {
            return std::ptr::null_mut();
        };
        let key = new_key();
        lk(&EV_KEYS).insert(key, (Arc::downgrade(&core), id));
        key_ptr(key)
    }
    /// event_base_once (event.c:2051-2109). -1 on an unknown base, a NULL callback, `EV_SIGNAL|EV_PERSIST`, a bad
    /// combination (no event bits), or an fd once with a timeout (not in the subset). A pure timeout with a NULL or zero
    /// tv is an immediate activation; with a non-zero tv a one-shot timeout; an fd once is a one-shot fd event. Each is
    /// freed after its callback or by `event_base_free`.
    ///
    /// # Safety
    /// `cb` may be called once with `fd`, the result bits and `arg` on the base's loop thread (the thread admitted by
    /// the loop-thread contract of `event_base_loop`) until it ran or the base was freed; `arg` must be valid for that
    /// and may be used on that thread; `tv` is null, or aligned and valid for reads of one `timeval` for the duration of the call.
    // SAFETY: unsafe fn (D-10603): it stores a C callback and its raw `arg`, which the loop thread later calls; their
    // validity and thread use only the caller can vouch for (# Safety); the one call carries its own note.
    // [deviation: ev_loop.006]
    pub unsafe fn event_base_once(base: *mut event_base, fd: c_int, what: c_short, cb: event_callback_fn, arg: *mut c_void, tv: *const timeval) -> c_int {
        let Some(core) = loop_of(base as usize) else { return -1 };
        let Some(cb) = cb else { return -1 };
        // event.c:2066-2067: if (events & (EV_SIGNAL|EV_PERSIST)) return (-1);
        if what & (EV_SIGNAL | EV_PERSIST) as c_short != 0 {
            return -1;
        }
        // SAFETY: the caller's contract: tv is null, or aligned and valid for reads of one timeval during this call.
        let d = read_tv(unsafe { tv.as_ref() });
        let arg = arg as usize;
        let call = move |fd: i32, res: i16| {
            // SAFETY: contract of event_base_once: cb may be called once with fd, the result bits and arg on the loop
            // thread, and arg is valid for that; this closure runs at most once, only as a turn of the loop.
            unsafe { cb(fd, res, arg as *mut c_void) }
        };
        let kinds = (EV_TIMEOUT | EV_SIGNAL | EV_READ | EV_WRITE | EV_CLOSED) as c_short;
        // event.c:2077: if ((events & (EV_TIMEOUT|EV_SIGNAL|EV_READ|EV_WRITE|EV_CLOSED)) == EV_TIMEOUT) {
        if what & kinds == EV_TIMEOUT as c_short {
            match d.filter(|d| !d.is_zero()) {
                // event.c:2080-2085, 2096: event_active_nolock_(&eonce->ev, EV_TIMEOUT, 1);
                None => {
                    // K9 (a): evtimer_assign (event.c:2074): the callback gets fd -1, as the non-zero tv path below
                    if core.push_activation(Activation::Once(Box::new(move || call(-1, EV_TIMEOUT as i16)))) {
                        0
                    } else {
                        -1
                    }
                }
                Some(d) => match core.new_event(-1, 0, EvCb::Once(Some(Box::new(call)))) {
                    Some(id) => core.add(id, Some(d)),
                    None => -1,
                },
            }
        } else if what & (EV_READ | EV_WRITE) as c_short != 0 {
            if d.is_some() {
                crate::tr_logAddDebug!(b"evcompat event_base_once: a timeout on an fd once is not supported".to_vec());
                return -1;
            }
            let Some(id) = core.new_event(fd, what & (READ | WRITE), EvCb::Once(Some(Box::new(call)))) else { return -1 };
            let r = core.add(id, None);
            if r != 0 {
                core.free_event(id);
            }
            r
        } else {
            // event.c:2091-2094: /* Bad event combination */ return (-1);
            -1
        }
    }
    /// event_add. Fd events: NULL tv makes the directions pending (a no-op when the event is pending or active,
    /// event.c:2647-2648); a non-NULL tv returns -1 (not in the subset). Timeout events: `tv` arms the timeout (NULL:
    /// nothing). -1 on an unknown event.
    ///
    /// # Safety
    /// `tv` is null, or aligned and valid for reads of one `timeval` for the duration of the call.
    // SAFETY: unsafe fn (D-10603): it reads the caller's `*const timeval`, whose validity only the caller can vouch for
    // (# Safety); the one read below carries its own note.
    pub unsafe fn event_add(ev: *mut event, tv: *const timeval) -> c_int {
        let Some((core, id)) = event_of(ev as usize) else { return -1 };
        // SAFETY: the caller's contract: tv is null, or aligned and valid for reads of one timeval during this call.
        let d = read_tv(unsafe { tv.as_ref() });
        core.add(id, d)
    }
    /// event_del: the event stops being pending and active; when another thread runs its callback right now, waits
    /// for it to return (event.c:2789). -1 on an unknown event.
    pub fn event_del(ev: *mut event) -> c_int {
        match event_of(ev as usize) {
            Some((core, id)) => core.del(id),
            None => -1,
        }
    }
    /// event_free: event_del, then the key is forgotten. A miss does nothing.
    pub fn event_free(ev: *mut event) {
        let Some((core, id)) = event_of(ev as usize) else { return };
        lk(&EV_KEYS).remove(&(ev as usize));
        core.free_event(id);
    }
    /// event_active: makes the event active with `res` (OR'ed in when it already is). A miss does nothing.
    pub fn event_active(ev: *mut event, res: c_int, _ncalls: c_short) {
        if let Some((core, id)) = event_of(ev as usize) {
            core.activate(id, res as i16);
        }
    }
    /// event_pending: the pending and active bits of `what`. Never reads or writes `tv`: a non-null `tv` is ignored
    /// (libevent would write the timeout into it; no caller passes one). 0 on an unknown event.
    pub fn event_pending(ev: *const event, what: c_short, tv: *mut timeval) -> c_int {
        if !tv.is_null() {
            crate::tr_logAddDebug!(b"evcompat event_pending: the tv argument is ignored".to_vec());
        }
        match event_of(ev as usize) {
            Some((core, id)) => core.pending(id, what),
            None => 0,
        }
    }
}
