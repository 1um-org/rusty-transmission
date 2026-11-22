use crate::*;
use crate::shim::sys::*;
use crate::shim::time::*;
use std::cmp::Reverse;
use std::collections::{BinaryHeap, HashMap};
use std::ffi::{c_char, c_short, c_void};
//@ upstream: libtransmission/timer-ev.h
//| // This file Copyright © Mnemosyne LLC.
//| // It may be used under GPLv2 (SPDX: GPL-2.0-only), GPLv3 (SPDX: GPL-3.0-only),
//| // or any future license endorsed by Mnemosyne LLC.
//| // License text can be found in the licenses/ folder.
//|
//| #pragma once
// [no-equivalent: include guard]
//|
//| #include <memory>
// [no-equivalent: #include of C++ standard library]
//|
//| #include "libtransmission/timer.h"
use crate::timer::*;
//|
//| extern "C"
// [no-equivalent: linkage specification]
//| {
//|     struct event_base;
// [no-equivalent: forward declaration]
//| }
//|
//| namespace libtransmission
// [no-equivalent: namespace flattened]
//| {
// [no-equivalent: namespace flattened]
//|
//| class EvTimerMaker final : public TimerMaker
//| {
//| public:
// [no-equivalent: access specifier]
//|     explicit EvTimerMaker(event_base* base) noexcept
//|         : event_base_{ base }
//|     {
impl EvTimerMaker {
    pub fn new(base: *mut event_base) -> Self {
        let mut this = Self { event_base_: base };
//|     }
        this
    }
}
//|
//|     [[nodiscard]] std::unique_ptr<Timer> create() override;
// [no-equivalent: declaration; definition in source section]
//|
//| private:
// [no-equivalent: access specifier]
//|     event_base* const event_base_;
// [no-equivalent: field; see struct EvTimerMaker below]
//| };
#[repr(C)]
#[derive(Clone, Copy, Debug)]
pub struct EvTimerMaker {
    event_base_: *mut event_base,
}
impl TimerMaker for EvTimerMaker {
    fn create(&self) -> Option<Box<dyn Timer>> {
        EvTimerMaker::create(self)
    }
}
//|
//| } // namespace libtransmission
// [no-equivalent: namespace flattened]

//@ upstream: libtransmission/timer-ev.cc
//| // This file Copyright © Mnemosyne LLC.
//| // It may be used under GPLv2 (SPDX: GPL-2.0-only), GPLv3 (SPDX: GPL-3.0-only),
//| // or any future license endorsed by Mnemosyne LLC.
//| // License text can be found in the licenses/ folder.
//|
//| #include <chrono>
// [no-equivalent: #include of C++ standard library]
//| #include <functional>
// [no-equivalent: #include of C++ standard library]
//| #include <memory>
// [no-equivalent: #include of C++ standard library]
//| #include <utility>
// [no-equivalent: #include of C++ standard library]
//|
//| #ifdef _WIN32
// [no-equivalent-block: out-of-scope platform]
//| #include <ws2tcpip.h>
//| #else
// [no-equivalent: preprocessor directive]
//| #include <sys/time.h>
use libc;
//| #endif
// [no-equivalent: preprocessor directive]
//|
//| #include <event2/event.h>
use tr_libevent_sys::*;
//|
//| #include "libtransmission/timer.h"
use crate::timer::*;
//| #include "libtransmission/timer-ev.h"
// [no-equivalent: header of this module is in the same file]
//| #include "libtransmission/tr-assert.h"
use crate::tr_assert::*;
//| #include "libtransmission/utils-ev.h"
use crate::utils_ev::*;
//|
//| using namespace std::literals;
// [no-equivalent: using-directive]
//|
//| namespace libtransmission
// [no-equivalent: namespace flattened]
//| {
// [no-equivalent: namespace flattened]
//|
//| class EvTimer final : public Timer
//| {
//| public:
// [no-equivalent: access specifier]
//|     explicit EvTimer(struct event_base* base)
//|         : base_{ base }
//|     {
impl EvTimer {
    // [deviation: timer_ev.003] BUG-43a (DHT-UDP-B2): returns the leaked root pointer; the owner handle (EvTimerHandle) and the bridge's deadline queue both hold this one pointer, and the Box is rebuilt only in the handle's Drop
    // RW-31b: the timer is an id in the bridge of its event_base (no libevent event of its own); a null base has no bridge and never starts
    pub fn new_raw(base: *mut event_base) -> *mut Self {
        let bridge = if base.is_null() { None } else { Some(Bridge::for_base(base)) };
        let id = bridge.as_ref().map_or(0, |b| b.next_id());
        let this_ptr: *mut Self = Box::into_raw(Box::new(Self {
            self_: std::ptr::null_mut(),
            interval_: milliseconds(100),
            is_repeating_: false,
            is_running_: false,
            callback_: None,
            running_alive_: std::ptr::null(),
            base_: base,
            bridge_: bridge,
            id_: id,
        }));
        // SAFETY: this_ptr is the box leaked above and nothing else refers to it yet.
        unsafe { (*this_ptr).self_ = this_ptr };
//|     }
        this_ptr
    }
}
//|
//|     EvTimer(EvTimer&&) = delete;
// [no-equivalent: deleted special member]
//|     EvTimer(EvTimer const&) = delete;
// [no-equivalent: deleted special member]
//|     EvTimer& operator=(EvTimer&&) = delete;
// [no-equivalent: deleted special member]
//|     EvTimer& operator=(EvTimer const&) = delete;
// [no-equivalent: deleted special member]
//|
//|     ~EvTimer() override = default;
// [no-equivalent: destructor is implicit]
//|
//|     void stop() override
//|     {
impl EvTimer {
    pub fn stop(&mut self) {
//|         if (!is_running_)
//|         {
        if !self.is_running_ {
//|             return;
            return;
//|         }
        }
//|
//|         event_del(evtimer_.get());
        // RW-31b: the timer leaves the bridge's deadline queue (a stale queue entry is skipped when it comes up)
        if let Some(bridge) = &self.bridge_ {
            bridge.disarm(self.id_);
        }
//|
//|         is_running_ = false;
        self.is_running_ = false;
//|     }
    } }
//|
//|     void start() override
//|     {
impl EvTimer {
    pub fn start(&mut self) {
//|         if (is_running_)
//|         {
        if self.is_running_ {
//|             return;
            return;
//|         }
        }
//|
//|         using namespace std::chrono;
// [no-equivalent: using-directive]
//|         auto const secs = duration_cast<seconds>(interval_);
        let secs = duration_cast::<seconds>(self.interval_);
//|         auto tv = timeval{};
// [deviation: timer_ev.003] BUG-43a: zero-initialised through a struct literal (no unsafe zeroed)
        let mut tv = libc::timeval { tv_sec: 0, tv_usec: 0 };
//|         tv.tv_sec = secs.count();
        tv.tv_sec = secs.count() as libc::time_t;
//|         tv.tv_usec = static_cast<decltype(tv.tv_usec)>(duration_cast<microseconds>(interval_ - secs).count());
        tv.tv_usec = duration_cast::<microseconds>(self.interval_ - milliseconds::from(secs)).count() as libc::suseconds_t;
//|         evtimer_add(evtimer_.get(), &tv);
        // [deviation: timer_ev.001] BUG-16a (DHT-UDP-B10): a timer without a base is never started, and is_running_ is set only when it is armed
        let Some(bridge) = &self.bridge_ else {
            tr_logAddError!(bformat!("EvTimer: the timer has no event base; not started"));
            return;
        };
        let repeat = if self.is_repeating_ { Some(std::time::Duration::from_micros(duration_cast::<microseconds>(self.interval_).count().max(0) as u64)) } else { None };
        bridge.arm(self.id_, self.self_ as usize, std::time::Duration::from_micros(duration_cast::<microseconds>(self.interval_).count().max(0) as u64), repeat);
//|
//|         is_running_ = true;
        self.is_running_ = true;
//|     }
    } }
//|
//|     void set_callback(std::function<void()> callback) override
//|     {
impl EvTimer {
    pub fn set_callback(&mut self, callback: Box<dyn FnMut()>) {
//|         callback_ = std::move(callback);
        self.callback_ = Some(callback);
//|     }
    } }
//|
//|     [[nodiscard]] std::chrono::milliseconds interval() const noexcept override
//|     {
impl EvTimer {
    pub fn interval(&self) -> milliseconds {
//|         return interval_;
        return self.interval_;
//|     }
    } }
//|
//|     void set_interval(std::chrono::milliseconds interval) override
//|     {
impl EvTimer {
    pub fn set_interval(&mut self, interval: milliseconds) {
//|         TR_ASSERT_MSG(interval.count() > 0 || !is_repeating(), "repeating timers must have a positive interval");
        TR_ASSERT_MSG!(interval.count() > 0 || !self.is_repeating(), b"repeating timers must have a positive interval");
//|
//|         if (interval_ == interval)
//|         {
        if self.interval_ == interval {
//|             return;
            return;
//|         }
        }
//|
//|         interval_ = interval;
        self.interval_ = interval;
//|         applyChanges();
        self.applyChanges();
//|     }
    } }
//|
//|     [[nodiscard]] bool is_repeating() const noexcept override
//|     {
impl EvTimer {
    pub fn is_repeating(&self) -> bool {
//|         return is_repeating_;
        return self.is_repeating_;
//|     }
    } }
//|
//|     void set_repeating(bool repeating) override
//|     {
impl EvTimer {
    pub fn set_repeating(&mut self, repeating: bool) {
//|         if (is_repeating_ == repeating)
//|         {
        if self.is_repeating_ == repeating {
//|             return;
            return;
//|         }
        }
//|
//|         is_repeating_ = repeating;
        self.is_repeating_ = repeating;
//|         applyChanges();
        self.applyChanges();
//|     }
    } }
//|
//| private:
// [no-equivalent: access specifier]
//|     [[nodiscard]] static constexpr short events(bool is_repeating) noexcept
//|     {
//|         return static_cast<short>(EV_TIMEOUT | (is_repeating ? EV_PERSIST : 0));
//|     }
// [no-equivalent: libevent event flags; the bridge keeps a repeat interval instead, see Bridge::arm]
//|
//|     void applyChanges()
//|     {
impl EvTimer {
    fn applyChanges(&mut self) {
//|         auto const old_events = event_get_events(evtimer_.get());
//|         auto const new_events = events(is_repeating());
//|         auto const was_running = isRunning();
        let was_running = self.isRunning();
//|
//|         if (was_running)
//|         {
        if was_running {
//|             stop();
            self.stop();
//|         }
        }
//|
//|         if (new_events != old_events)
//|         {
//|             [[maybe_unused]] auto const val = event_assign(evtimer_.get(), base_, -1, new_events, &EvTimer::onTimer, this);
//|             TR_ASSERT(val == 0);
//|         }
//|
//|         if (was_running)
//|         {
        if was_running {
//|             start();
            self.start();
//|         }
        }
//|     }
    } }
//|
//|     static void onTimer(evutil_socket_t /*unused*/, short /*unused*/, void* vself)
//|     {
//|         static_cast<EvTimer*>(vself)->handleTimer();
//|     }
// [no-equivalent: the bridge calls handleTimer directly when a deadline expires, see Bridge::fire]
//|
//|     void handleTimer()
//|     {
impl EvTimer {
    // SAFETY: `this` is the live timer whose event fired; it stays valid for the call except that the callback itself may drop it (BUG-83: Drop clears `alive`, and then `this` is not touched after the call).
    unsafe fn handleTimer(this: *mut Self) {
//|         is_running_ = is_repeating_;
        (*this).is_running_ = (*this).is_repeating_;
        // re-entrant fire while this timer's callback runs: skipped (BUG-83)
        if !(*this).running_alive_.is_null() {
            return;
        }
//|
//|         TR_ASSERT(callback_);
        TR_ASSERT!((*this).callback_.is_some());
//|         callback_();
        // [deviation: timer_ev.006] BUG-83 (Rust-only): the callback is taken out of the timer for the call and put back (or freed) after it returns, so a callback that drops its own timer (the handshake timeout) is not freed while it runs
        let Some(mut callback) = (*this).callback_.take() else {
            return;
        };
        let alive = std::cell::Cell::new(true);
        (*this).running_alive_ = &alive;
        callback();
        if alive.get() {
            (*this).running_alive_ = std::ptr::null();
            // a callback that set a new callback keeps the new one; the old one is freed here
            if (*this).callback_.is_none() {
                (*this).callback_ = Some(callback);
            }
        }
        // otherwise the timer was dropped by its own callback: `this` is gone and only the callback Box is left to free, here
//|     }
    } }
//|
//|     [[nodiscard]] constexpr bool isRunning() const noexcept
//|     {
impl EvTimer {
    pub(crate) fn isRunning(&self) -> bool {
//|         return is_running_;
        return self.is_running_;
//|     }
    } }
//|
//|     std::chrono::milliseconds interval_ = 100ms;
// [no-equivalent: field; see struct EvTimer below]
//|     bool is_repeating_ = false;
// [no-equivalent: field; see struct EvTimer below]
//|     bool is_running_ = false;
// [no-equivalent: field; see struct EvTimer below]
//|     std::function<void()> callback_;
// [no-equivalent: field; see struct EvTimer below]
//|
//|     struct event_base* const base_;
// [no-equivalent: field; see struct EvTimer below]
//|     evhelpers::event_unique_ptr const evtimer_{ event_new(base_, -1, events(is_repeating_), &EvTimer::onTimer, this) };
// [no-equivalent: field; see struct EvTimer below]
//| };
#[repr(C)]
pub struct EvTimer {
    self_: *mut EvTimer,
    interval_: milliseconds,
    is_repeating_: bool,
    is_running_: bool,
    callback_: Option<Box<dyn FnMut()>>,
    // BUG-83: while handleTimer runs the callback (taken out of callback_), points at its stack flag that Drop clears, so the callback is freed by handleTimer after it returns, never by the timer's own drop from inside it
    running_alive_: *const std::cell::Cell<bool>,
    base_: *mut event_base,
    // RW-31b: replaces evtimer_; the bridge of base_ (None for a null base) and this timer's id in it
    bridge_: Option<Arc<Bridge>>,
    id_: u64,
}
impl Drop for EvTimer {
    fn drop(&mut self) {
        // disarm first: it waits while another thread runs this timer's callback (BUG-83)
        if let Some(bridge) = &self.bridge_ {
            bridge.disarm(self.id_);
        }
        // SAFETY: after disarm (which waits while another thread runs this callback, and whose mutex orders that thread's reset of running_alive_ to null before this read), running_alive_ is null or points at the live `alive` flag of a handleTimer frame of this thread, up the stack; handleTimer resets it to null before its frame ends whenever the timer is still alive.
        unsafe {
            if let Some(alive) = self.running_alive_.as_ref() {
                alive.set(false);
            }
        }
    }
}
// [deviation: timer_ev.003] BUG-43a (DHT-UDP-B2): the owner-side handle. It holds only the raw root pointer of the EvTimer (the same pointer libevent holds as userdata), so moving or reborrowing the handle never invalidates the pointer libevent calls back with.
pub struct EvTimerHandle {
    root: *mut EvTimer,
}
impl EvTimerHandle {
    pub fn new(base: *mut event_base) -> Self {
        Self { root: EvTimer::new_raw(base) }
    }
}
impl Drop for EvTimerHandle {
    fn drop(&mut self) {
        // SAFETY: root came from Box::into_raw in EvTimer::new_raw and is reclaimed exactly once, here.
        unsafe { drop(Box::from_raw(self.root)) }
    }
}
impl EvTimerHandle {
    fn with<R>(&self, f: impl FnOnce(&mut EvTimer) -> R) -> R {
        // SAFETY: root is live until this handle is dropped; the &mut EvTimer lives only for the call of f, which never runs the timer callback.
        unsafe { f(&mut *self.root) }
    }
}
impl Timer for EvTimerHandle {
    fn stop(&mut self) {
        self.with(|t| t.stop())
    }
    fn start(&mut self) {
        self.with(|t| t.start())
    }
    fn set_callback(&mut self, callback: Box<dyn FnMut()>) {
        self.with(|t| t.set_callback(callback))
    }
    fn interval(&self) -> milliseconds {
        self.with(|t| t.interval())
    }
    fn set_interval(&mut self, interval: milliseconds) {
        self.with(|t| t.set_interval(interval))
    }
    fn is_repeating(&self) -> bool {
        self.with(|t| t.is_repeating())
    }
    fn set_repeating(&mut self, repeating: bool) {
        self.with(|t| t.set_repeating(repeating))
    }
}
//|
//| std::unique_ptr<Timer> EvTimerMaker::create()
//| {
impl EvTimerMaker {
    // [deviation: timer.001] RW-19 S5 (RW-17b): `&self` (upstream non-const override); it only reads event_base_
    pub fn create(&self) -> Option<Box<dyn Timer>> {
//|     return std::make_unique<EvTimer>(event_base_);
        return Some(Box::new(EvTimerHandle::new(self.event_base_)) as Box<dyn Timer>);
//| }
    } }
//|
//| } // namespace libtransmission
// [no-equivalent: namespace flattened]

// ---------------------------------------------------------------------------------------------------------------------
// RW-31b (PD-7): the libevent/mio bridge. [no-equivalent: Rust-only; the C++ code keeps one libevent event per timer and per socket]
//
// ONE Bridge per event_base for the whole process (a registry of Weak handles keyed by the base pointer); every EvTimer and FdWatch holds an
// Arc to it, from whatever thread it was made on. All state sits behind one Mutex and callbacks run with no lock held. libevent stays the
// outer driver:
// - ONE persistent libevent EV_READ event on the mio Poll's epoll fd (added only while sockets are registered). When it fires the Bridge
//   polls with a zero timeout and calls each ready socket's closure. mio is edge-triggered, so after each callback the socket is
//   re-registered, which makes epoll report it again while it is still readable: the level-triggered behaviour of EV_READ|EV_PERSIST.
// - ONE libevent timer event, re-armed (under the state lock: event_add never waits, and the delete is event_del_noblock) to the earliest deadline of a
//   BinaryHeap queue. When it fires, every timer whose deadline has passed runs in (deadline, arming order) order, on the loop thread.
//   A timer armed inside a callback waits for the next round, as in libevent.
// - Like libevent's event_del, disarm (stop, drop) and remove_source from a thread other than the one running that very callback wait
//   until the callback has returned; from inside the callback itself they do not wait.
// - RW-31c W3: an io source (IoWatch, tr_peerIo) is one-shot READ and WRITE on one socket, registered with epoll only while a
//   direction is armed; a fired direction is disarmed before its callback, and nothing is re-registered after it.
use std::sync::atomic::{AtomicPtr, AtomicU64, Ordering};
use std::sync::{Arc, Condvar, Mutex, MutexGuard, Weak};
use std::thread::ThreadId;

fn lk<T>(m: &Mutex<T>) -> MutexGuard<'_, T> {
    m.lock().unwrap_or_else(std::sync::PoisonError::into_inner)
}
// event_del_noblock (libevent event.h) is generated by tr-libevent-sys: like event_del but never waits for a running callback of the event. Plain event_del on a
// lock-enabled base waits for the loop thread to finish the event's callback, and that callback needs the bridge state lock the caller holds.
// event_add (Some: with an optional timeout) or event_del_noblock (None) on an event the bridge owns; returns the event_add result.
// A no-op once the events are gone (Bridge::release_base). The caller holds `state`, and free_events swaps the pointers under `state`, so the pointer loaded here stays live for the call.
fn ev_ctl(ev: &AtomicPtr<event>, add: Option<Option<libc::timeval>>) -> i32 {
    let p = ev.load(Ordering::Acquire);
    if p.is_null() {
        return -1;
    }
    // SAFETY: p is a live event owned by the bridge (freed only by free_events, with the base alive) and the timeout (when given) outlives the call; libevent contract. Deleting a non-pending event is a no-op; the noblock delete is what makes it safe to call under the state lock (the Condvar in disarm/remove_source does the waiting for a running callback, with the lock released).
    unsafe {
        match add {
            Some(tv) => event_add(p, tv.as_ref().map_or(std::ptr::null(), |t| t as *const libc::timeval as *const _)),
            None => {
                event_del_noblock(p);
                0
            }
        }
    }
}

type SourceCb = Arc<Mutex<Box<dyn FnMut(i32) + Send>>>;
// [deviation: timer_ev.007]
// RW-31c W3: the two kinds of socket source. `Fd` (FdWatch): persistent READ, registered at add and re-registered READABLE
// after each callback. `Io` (IoWatch): one-shot READ and WRITE per direction, registered only while a direction is armed
// (libevent's two non-persistent events on one fd; epoll refuses a second registration of the fd).
enum SourceKind {
    Fd,
    Io(IoSource),
}
// direction index of an io source: 0 READ, 1 WRITE
pub(crate) const IO_READ: usize = 0;
pub(crate) const IO_WRITE: usize = 1;
struct IoSource {
    // on_read is BridgeSource::cb
    on_write: SourceCb,
    // event_add'ed and not yet fired (libevent: pending)
    armed: [bool; 2],
    // arming order (st.seq) of each direction: of two directions ready in one round, the later-armed runs first
    arm_seq: [u64; 2],
    // fired in the current dispatch round and not run yet; cleared by a disarm (libevent's event_del also removes an active event)
    active: [bool; 2],
    // what epoll holds for the fd now (None: not registered)
    registered: Option<mio::Interest>,
}
struct BridgeSource {
    fd: i32,
    cb: SourceCb,
    kind: SourceKind,
}
// the epoll interest of the armed directions of an io source (None: nothing armed)
fn io_interest(armed: [bool; 2]) -> Option<mio::Interest> {
    match armed {
        [true, true] => Some(mio::Interest::READABLE | mio::Interest::WRITABLE),
        [true, false] => Some(mio::Interest::READABLE),
        [false, true] => Some(mio::Interest::WRITABLE),
        [false, false] => None,
    }
}
struct Armed {
    gen: u64,
    timer: usize, // *mut EvTimer
    repeat: Option<std::time::Duration>,
}
#[derive(Clone, Copy, PartialEq, Eq)]
enum Running {
    Timer(u64),
    Source(usize),
}
#[derive(Default)]
struct BridgeState {
    // (deadline, arming sequence, timer id, generation); an entry is live only while armed[id].gen == gen
    heap: BinaryHeap<Reverse<(std::time::Instant, u64, u64, u64)>>,
    armed: HashMap<u64, Armed>,
    sources: HashMap<usize, BridgeSource>,
    seq: u64,
    poll_ev_added: bool,
    // the callback the loop thread is running now, and that thread
    running: Option<(Running, ThreadId)>,
}
impl BridgeState {
    fn arm_at(&mut self, id: u64, timer: usize, deadline: std::time::Instant, repeat: Option<std::time::Duration>) {
        self.seq += 1;
        let seq = self.seq;
        self.armed.insert(id, Armed { gen: seq, timer, repeat });
        self.heap.push(Reverse((deadline, seq, id, seq)));
        self.compact();
    }
    // the heap holds exactly one live entry per armed timer: drop the rest once they outnumber the live ones twice over
    fn compact(&mut self) {
        let live = self.armed.len();
        if self.heap.len() - live.min(self.heap.len()) > 2 * live {
            let armed = &self.armed;
            self.heap.retain(|Reverse((_, _, id, gen))| armed.get(id).is_some_and(|a| a.gen == *gen));
        }
    }
}
pub(crate) struct Bridge {
    key: usize, // the event_base pointer: the user data of both libevent events
    registry: mio::Registry,
    // RW-31f S1 p2: None for a native bridge (its loop's Poll is the LoopCore's)
    poll: Mutex<Option<(mio::Poll, mio::Events)>>,
    poll_ev: AtomicPtr<event>,
    timer_ev: AtomicPtr<event>,
    state: Mutex<BridgeState>,
    idle: Condvar,
    next_id: AtomicU64,
    // RW-31c test hook: before an io closure runs, signal the test and sleep this long (see set_io_pause_for_test)
    #[cfg(test)]
    io_pause: Mutex<Option<(std::time::Duration, std::sync::mpsc::Sender<()>)>>,
    // RW-31c test hook: like io_pause, but dispatch holds the closure until the test opens the gate (set_io_hold_for_test)
    #[cfg(test)]
    io_hold: Mutex<Option<(std::sync::mpsc::Sender<()>, IoGate)>>,
    // RW-31f S1 p2 (design addendum S1/S2 sec. 1.5, D-10607): the loop of a native base (ev_loop.rs). Some: every bridge
    // method forwards to it (the native branch at its top) and the libevent fields above stay unused (`registry` is a
    // clone of the loop's, one more descriptor of the same epoll instance; `poll` None; `poll_ev`/`timer_ev` null).
    native: Option<Arc<crate::ev_loop::LoopCore>>,
}
// test gate of io_hold: false = held, true = open
#[cfg(test)]
pub(crate) type IoGate = Arc<(Mutex<bool>, std::sync::Condvar)>;
static BRIDGES: Mutex<Vec<(usize, Weak<Bridge>)>> = Mutex::new(Vec::new());
// The poll's event array starts at INITIAL_NEVENT and doubles, up to MAX_NEVENT, after a poll that filled it (dispatch_ready), as libevent's epoll backend does.
// C lines as plain comments, not `//|`: line-check would need a whole-file `//@ upstream:` section for third-party/libevent/epoll.c.
// epoll.c:129: #define INITIAL_NEVENT 32
const INITIAL_NEVENT: usize = 32;
// epoll.c:130: #define MAX_NEVENT 4096
const MAX_NEVENT: usize = 4096;
fn timeval_of(d: std::time::Duration) -> libc::timeval {
    libc::timeval { tv_sec: d.as_secs() as libc::time_t, tv_usec: d.subsec_micros() as libc::suseconds_t }
}
// clears `running` (and wakes the threads waiting on it) when the callback returns or panics
struct RunGuard<'a>(&'a Bridge);
impl Drop for RunGuard<'_> {
    fn drop(&mut self) {
        lk(&self.0.state).running = None;
        self.0.idle.notify_all();
    }
}
impl Bridge {
    // the bridge of base, created on first use; it lives as long as a timer or socket watch holds it
    pub(crate) fn for_base(base: *mut event_base) -> Arc<Bridge> {
        let key = base as usize;
        // RW-31f S1 p2 (K3, review M6, M9): a native key routes to its live loop; a native key with no live loop panics,
        // also when a bridge of it is still registered (one rule), so the libevent branch below never sees a native key.
        // `loop_of` takes LOOPS before BRIDGES is taken (lock order).
        let native = if key & crate::ev_loop::KEY_BASE != 0 {
            match crate::ev_loop::loop_of(key) {
                Some(core) => Some(core),
                None => panic!("Bridge::for_base: native base key {key:#x} has no live loop"),
            }
        } else {
            None
        };
        let mut all = lk(&BRIDGES);
        if let Some(b) = all.iter().find(|(k, _)| *k == key).and_then(|(_, w)| w.upgrade()) {
            return b;
        }
        if let Some(core) = native {
            let bridge = Bridge::new_native(key, core);
            all.retain(|(_, w)| w.strong_count() > 0);
            all.push((key, Arc::downgrade(&bridge)));
            return bridge;
        }
        let poll = mio::Poll::new().expect("mio::Poll::new");
        let poll_fd = std::os::fd::AsRawFd::as_raw_fd(&poll);
        let bridge = Arc::new(Bridge {
            key,
            registry: poll.registry().try_clone().expect("mio registry clone"),
            poll: Mutex::new(Some((poll, mio::Events::with_capacity(INITIAL_NEVENT)))),
            poll_ev: AtomicPtr::new(std::ptr::null_mut()),
            timer_ev: AtomicPtr::new(std::ptr::null_mut()),
            state: Mutex::new(BridgeState::default()),
            idle: Condvar::new(),
            next_id: AtomicU64::new(1),
            #[cfg(test)]
            io_pause: Mutex::new(None),
            #[cfg(test)]
            io_hold: Mutex::new(None),
            native: None,
        });
        // SAFETY: base is a live event_base supplied by the caller; the events are owned by the bridge, which frees them in Drop, and the callbacks only look the bridge up by key, so they never touch a freed one.
        unsafe {
            bridge.poll_ev.store(event_new(base, poll_fd, (EV_READ | EV_PERSIST) as i16, Some(Bridge::on_poll), key as *mut c_void), Ordering::Release);
            bridge.timer_ev.store(event_new(base, -1, EV_TIMEOUT as i16, Some(Bridge::on_timeout), key as *mut c_void), Ordering::Release);
        }
        if bridge.poll_ev.load(Ordering::Acquire).is_null() || bridge.timer_ev.load(Ordering::Acquire).is_null() {
            std::alloc::handle_alloc_error(std::alloc::Layout::new::<[u8; 64]>());
        }
        all.retain(|(_, w)| w.strong_count() > 0);
        all.push((key, Arc::downgrade(&bridge)));
        bridge
    }
    // RW-31f S1 p2: the forwarding bridge of a native base (no libevent event, no Poll of its own)
    fn new_native(key: usize, core: Arc<crate::ev_loop::LoopCore>) -> Arc<Bridge> {
        Arc::new(Bridge {
            key,
            registry: core.registry_clone().expect("mio registry clone"),
            poll: Mutex::new(None),
            poll_ev: AtomicPtr::new(std::ptr::null_mut()),
            timer_ev: AtomicPtr::new(std::ptr::null_mut()),
            state: Mutex::new(BridgeState::default()),
            idle: Condvar::new(),
            next_id: AtomicU64::new(1),
            #[cfg(test)]
            io_pause: Mutex::new(None),
            #[cfg(test)]
            io_hold: Mutex::new(None),
            native: Some(core),
        })
    }
    // the live bridge a libevent callback was registered for
    fn lookup(key: usize) -> Option<Arc<Bridge>> {
        lk(&BRIDGES).iter().find(|(k, _)| *k == key).and_then(|(_, w)| w.upgrade())
    }
    pub(crate) fn next_id(&self) -> u64 {
        if let Some(core) = &self.native {
            return core.reserve_id();
        }
        self.next_id.fetch_add(1, Ordering::Relaxed)
    }
    // wait (as libevent's event_del did) while another thread is running the callback `what`
    fn wait_not_running<'a>(&'a self, mut st: MutexGuard<'a, BridgeState>, what: Running) -> MutexGuard<'a, BridgeState> {
        let me = std::thread::current().id();
        while st.running.is_some_and(|(r, t)| r == what && t != me) {
            st = self.idle.wait(st).unwrap_or_else(std::sync::PoisonError::into_inner);
        }
        st
    }
    // ---- timers ----
    // [deviation: timer_ev.005] armed from Instant::now(), not the cached loop-wake time; arm timer `id` to fire `delay` from now, then every `repeat` (None: once); replaces an earlier arming of the same id
    // [D-685, pre-existing (review M7)] `timer` must be the root pointer of the EvTimer whose id is `id` (EvTimer::start
    // passes its own `self_`); its Drop disarms `id`. Both callers are EvTimer's own start; the closure below and `fire`
    // rely on it.
    pub(crate) fn arm(&self, id: u64, timer: usize, delay: std::time::Duration, repeat: Option<std::time::Duration>) {
        if let Some(core) = &self.native {
            // the timer is an entry of the loop (fd -1, PERSIST, review M1) whose turn calls handleTimer
            return core.arm_timer(id, delay, repeat, move || {
                Box::new(move |_fd: i32, _res: i16| {
                    // SAFETY: `timer` is the root pointer EvTimer::start passed for its own id (Bridge::arm, D-685 item above), so it points at the live EvTimer of entry `id` when the entry is made. LoopCore runs this closure only as a turn of entry `id`; EvTimer Drop calls disarm_timer(id), which removes the entry and waits while another thread runs the turn (ev_loop free_event), and a drop from inside the callback is BUG-83's case (handleTimer touches `this` no more), so `timer` is live for the whole call. No lock is held while it runs.
                    unsafe { EvTimer::handleTimer(timer as *mut EvTimer) }
                }) as Box<dyn FnMut(i32, i16) + Send>
            });
        }
        let mut st = lk(&self.state);
        st.arm_at(id, timer, std::time::Instant::now() + delay, repeat);
        self.rearm_timer_event(&mut st);
    }
    // stop timer `id`; when another thread runs its callback right now, wait for it to return
    pub(crate) fn disarm(&self, id: u64) {
        if let Some(core) = &self.native {
            return core.disarm_timer(id);
        }
        let mut st = lk(&self.state);
        let removed = st.armed.remove(&id).is_some();
        if removed {
            st.compact();
            self.rearm_timer_event(&mut st);
        }
        drop(self.wait_not_running(st, Running::Timer(id)));
    }
    // point the single libevent timer at the earliest live deadline (or remove it when nothing is armed)
    fn rearm_timer_event(&self, st: &mut BridgeState) {
        let next = loop {
            match st.heap.peek() {
                Some(&Reverse((deadline, _, id, gen))) => {
                    if st.armed.get(&id).is_some_and(|a| a.gen == gen) {
                        break Some(deadline);
                    }
                    st.heap.pop();
                }
                None => break None,
            }
        };
        ev_ctl(&self.timer_ev, next.map(|deadline| Some(timeval_of(deadline.saturating_duration_since(std::time::Instant::now())))));
    }
    // run every timer whose deadline has passed, in (deadline, arming order) order
    // [deviation: timer_ev.004] equal deadlines fire in start order process-wide (libevent: heap order of one event per timer)
    fn fire(&self) {
        let now = std::time::Instant::now();
        // libevent adds the delay to its cached loop time, the bridge measures from Instant::now(): a deadline within 1 ms counts as due, or the event could wake the loop and run nothing
        let due_by = now + std::time::Duration::from_millis(1);
        let batch_end = lk(&self.state).seq;
        loop {
            let timer = {
                let mut st = lk(&self.state);
                let Some(&Reverse((deadline, seq, id, gen))) = st.heap.peek() else { break };
                if !st.armed.get(&id).is_some_and(|a| a.gen == gen) {
                    st.heap.pop(); // stopped or re-armed since
                    continue;
                }
                if deadline > due_by || seq > batch_end {
                    break; // not yet due, or armed by a callback of this round: next round
                }
                st.heap.pop();
                let (timer, repeat) = {
                    let a = &st.armed[&id];
                    (a.timer, a.repeat)
                };
                match repeat {
                    // libevent runs a persistent timer at an interval after the time it was scheduled for (not after now), and after now if it fell behind
                    Some(every) => {
                        let mut next = deadline + every;
                        if next < now {
                            next = now + every;
                        }
                        st.arm_at(id, timer, next, repeat);
                    }
                    None => {
                        st.armed.remove(&id);
                    }
                }
                // marked in the same critical section that took the timer, so a disarm either removes it first or waits for the callback
                st.running = Some((Running::Timer(id), std::thread::current().id()));
                timer
            };
            let _running = RunGuard(self);
            // [deviation: timer_ev.002] BUG-16a (DHT-UDP-B1): handleTimer works on the raw root pointer, so no `&mut EvTimer` is held across the callback
            // SAFETY: timer is the root pointer of an EvTimer that was armed when taken above; its Drop disarms and waits while this callback runs (from another thread), so it is live for the whole call; no lock is held while the callback runs, because it may arm, stop or drop timers and sockets.
            unsafe { EvTimer::handleTimer(timer as *mut EvTimer) };
        }
        let mut st = lk(&self.state);
        self.rearm_timer_event(&mut st);
    }
    extern "C" fn on_timeout(_: evutil_socket_t, _: c_short, key: *mut c_void) {
        if let Some(bridge) = Bridge::lookup(key as usize) {
            bridge.fire();
        }
    }
    // ---- sockets ----
    // watch fd for readability: cb(fd) runs on the event loop whenever it is readable. Err when mio refuses the fd.
    pub(crate) fn add_source(&self, fd: i32, cb: Box<dyn FnMut(i32) + Send>) -> std::io::Result<usize> {
        if let Some(core) = &self.native {
            return core.watch_fd(fd, cb).map(|id| id as usize);
        }
        let token = {
            let mut st = lk(&self.state);
            st.seq += 1;
            let token = st.seq as usize;
            // inserted before registering: the first readiness may be polled at once and must find its source
            st.sources.insert(token, BridgeSource { fd, cb: Arc::new(Mutex::new(cb)), kind: SourceKind::Fd });
            token
        };
        if let Err(e) = self.registry.register(&mut mio::unix::SourceFd(&fd), mio::Token(token), mio::Interest::READABLE) {
            lk(&self.state).sources.remove(&token);
            return Err(e);
        }
        let mut st = lk(&self.state);
        if !st.poll_ev_added {
            if ev_ctl(&self.poll_ev, Some(None)) != 0 {
                st.sources.remove(&token);
                drop(st);
                let _ = self.registry.deregister(&mut mio::unix::SourceFd(&fd));
                return Err(std::io::Error::other("event_add of the bridge poll event failed"));
            }
            st.poll_ev_added = true;
        }
        Ok(token)
    }
    // stop watching; when another thread runs its callback right now, wait for it to return
    pub(crate) fn remove_source(&self, token: usize) {
        if let Some(core) = &self.native {
            return core.remove_watch(&[token as u64], false);
        }
        let mut st = lk(&self.state);
        if let Some(src) = st.sources.remove(&token) {
            // an io source is in epoll only while a direction is armed
            let registered = match &src.kind {
                SourceKind::Fd => true,
                SourceKind::Io(io) => io.registered.is_some(),
            };
            if registered {
                // the descriptor may already be closed (then epoll dropped it itself): the error is of no interest
                let _ = self.registry.deregister(&mut mio::unix::SourceFd(&src.fd));
            }
            // the closures drop here, under `state`, unless dispatch still holds a clone (a running callback); neither
            // their drop nor this function locks a closure's own mutex (RW-31c design r4, sec. 3.3.3)
            drop(src);
        }
        if st.sources.is_empty() && st.poll_ev_added {
            ev_ctl(&self.poll_ev, None);
            st.poll_ev_added = false;
        }
        drop(self.wait_not_running(st, Running::Source(token)));
    }
    // ---- io sources (RW-31c W3) ----
    // an io source on fd with nothing armed: on_read(fd) / on_write(fd) run on the event loop once per arming of their
    // direction (set_armed), as libevent's non-persistent EV_READ and EV_WRITE events. Nothing is registered with epoll
    // until a direction is armed, but the bridge poll event is added now, so the source keeps it on (design r2, sec. 3.1).
    pub(crate) fn add_io(&self, fd: i32, on_read: Box<dyn FnMut(i32) + Send>, on_write: Box<dyn FnMut(i32) + Send>) -> std::io::Result<usize> {
        if self.native.is_some() {
            // a native IoWatch is two loop entries: IoWatch::new adds them (LoopCore::add_io_watch)
            return Err(std::io::Error::other("Bridge::add_io: a native base adds IoWatch entries through IoWatch::new"));
        }
        let mut st = lk(&self.state);
        if !st.poll_ev_added {
            if ev_ctl(&self.poll_ev, Some(None)) != 0 {
                return Err(std::io::Error::other("event_add of the bridge poll event failed"));
            }
            st.poll_ev_added = true;
        }
        st.seq += 1;
        let token = st.seq as usize;
        let io = IoSource { on_write: Arc::new(Mutex::new(on_write)), armed: [false; 2], arm_seq: [0; 2], active: [false; 2], registered: None };
        st.sources.insert(token, BridgeSource { fd, cb: Arc::new(Mutex::new(on_read)), kind: SourceKind::Io(io) });
        Ok(token)
    }
    // event_add (on) / event_del (off) of direction `dir` of an io source. Never waits: libevent's event_del waits only for
    // another thread's running callback of that event, and a one-shot direction's callback is already disarmed when it runs.
    pub(crate) fn set_armed(&self, token: usize, dir: usize, on: bool) {
        if let Some(core) = &self.native {
            // `token` is the entry of direction `dir` (IoWatch::set_armed picks it)
            return core.set_io_armed(token as u64, on);
        }
        let mut st = lk(&self.state);
        st.seq += 1;
        let seq = st.seq;
        let Some(src) = st.sources.get_mut(&token) else { return };
        let fd = src.fd;
        let SourceKind::Io(io) = &mut src.kind else { return };
        if on {
            // event_add of a pending event changes nothing (its place in the fd's list stays)
            if !io.armed[dir] {
                io.armed[dir] = true;
                io.arm_seq[dir] = seq;
            }
        } else {
            io.armed[dir] = false;
            io.active[dir] = false;
        }
        self.sync_io(fd, token, io);
    }
    // point the epoll registration of an io source at the union of its armed directions: ADD when it was not
    // registered, MOD when the set changes (or is re-armed: a MOD re-evaluates readiness, which gives the level
    // behaviour of a re-added libevent event), DEL when nothing is armed. Called under `state`; epoll_ctl never blocks.
    fn sync_io(&self, fd: i32, token: usize, io: &mut IoSource) {
        let want = io_interest(io.armed);
        let r = match (io.registered, want) {
            (None, None) => Ok(()),
            (None, Some(i)) => self.registry.register(&mut mio::unix::SourceFd(&fd), mio::Token(token), i),
            (Some(_), Some(i)) => self.registry.reregister(&mut mio::unix::SourceFd(&fd), mio::Token(token), i),
            (Some(_), None) => self.registry.deregister(&mut mio::unix::SourceFd(&fd)),
        };
        // a failed ADD leaves nothing registered; a failed MOD or DEL means the fd is gone from epoll (closed) either way
        io.registered = if r.is_ok() { want } else { None };
    }
    // the io source of `token` stops; when another thread runs one of its callbacks right now, wait for it to return
    pub(crate) fn remove_io(&self, token: usize) {
        self.remove_source(token);
    }
    // test hook (RW-31c r3/r4): with Some((d, tx)), dispatch sends on tx and then sleeps d after it marked an io callback
    // running and released `state`, before it calls the closure, so a test can act inside the running window
    #[cfg(test)]
    pub(crate) fn set_io_pause_for_test(&self, pause: Option<(std::time::Duration, std::sync::mpsc::Sender<()>)>) {
        if let Some(core) = &self.native {
            return core.set_io_pause(pause);
        }
        *lk(&self.io_pause) = pause;
    }
    // test hook (RW-31c r4): with Some((tx, gate)), dispatch sends on tx at the same point as the pause and then holds the
    // closure, before it runs, until the gate is open (30 s safety bound), so a test acts while the closure has not yet
    // upgraded its weak handle
    #[cfg(test)]
    pub(crate) fn set_io_hold_for_test(&self, hold: Option<(std::sync::mpsc::Sender<()>, IoGate)>) {
        if let Some(core) = &self.native {
            return core.set_io_hold(hold);
        }
        *lk(&self.io_hold) = hold;
    }
    extern "C" fn on_poll(_: evutil_socket_t, _: c_short, key: *mut c_void) {
        if let Some(bridge) = Bridge::lookup(key as usize) {
            bridge.dispatch_ready();
        }
    }
    fn dispatch_ready(&self) {
        // (token, r, w): libevent's epoll mapping (epoll.c:489-492): EPOLLERR, and EPOLLHUP without EPOLLRDHUP, give
        // EV_READ|EV_WRITE, so an io with only WRITE armed sees a reset or a refused connect through its write callback
        let ready: Vec<(usize, bool, bool)> = {
            let mut guard = lk(&self.poll);
            let Some((poll, events)) = &mut *guard else { return };
            if poll.poll(events, Some(std::time::Duration::ZERO)).is_err() {
                return;
            }
            let ready: Vec<(usize, bool, bool)> = events
                .iter()
                .map(|e| (e.token().0, e.is_readable() || e.is_read_closed() || e.is_error(), e.is_writable() || e.is_write_closed() || e.is_error()))
                .collect();
            // mio passes events.capacity() to epoll_wait as maxevents; `>=`: Vec may round the capacity up
            // epoll.c:508: 	if (res == epollop->nevents && epollop->nevents < MAX_NEVENT) {
            // epoll.c:509: 		/* We used all of the event space this time.  We should
            // epoll.c:510: 		   be ready for more events next time. */
            // epoll.c:511: 		int new_nevents = epollop->nevents * 2;
            if ready.len() >= events.capacity() && events.capacity() < MAX_NEVENT {
                // epoll.c:514: 		new_events = mm_realloc(epollop->events,
                // epoll.c:515: 		    new_nevents * sizeof(struct epoll_event));
                // epoll.c:516: 		if (new_events) {
                // epoll.c:517: 			epollop->events = new_events;
                // epoll.c:518: 			epollop->nevents = new_nevents;
                *events = mio::Events::with_capacity((events.capacity() * 2).min(MAX_NEVENT));
            }
            ready
        };
        // [deviation: timer_ev.008] the ready sockets of one poll are served in epoll's report order (all kinds: FdWatch
        // and IoWatch sources), not in libevent's active-queue order
        for (token, r, w) in ready {
            let (fd, cb) = {
                let mut st = lk(&self.state);
                let Some(src) = st.sources.get_mut(&token) else { continue };
                if let SourceKind::Io(io) = &mut src.kind {
                    let fd = src.fd;
                    // libevent deletes a non-persistent event before its callback (event.c:1648-1650): the fired
                    // directions are disarmed now, and epoll is set to what stays armed BEFORE any callback, so a re-arm
                    // inside a callback is an ADD or MOD that re-evaluates readiness
                    let fired = [r && io.armed[IO_READ], w && io.armed[IO_WRITE]];
                    for d in [IO_READ, IO_WRITE] {
                        if fired[d] {
                            io.armed[d] = false;
                            io.active[d] = true;
                        }
                    }
                    self.sync_io(fd, token, io);
                    // the later-armed direction first: libevent puts a newly added event at the head of the fd's list
                    // (evmap.c:346) and activates in list order (evmap.c:434)
                    let order = if io.arm_seq[IO_WRITE] > io.arm_seq[IO_READ] { [IO_WRITE, IO_READ] } else { [IO_READ, IO_WRITE] };
                    drop(st);
                    for d in order {
                        if fired[d] {
                            self.run_io(token, d);
                        }
                    }
                    continue;
                }
                let (fd, cb) = (src.fd, src.cb.clone());
                st.running = Some((Running::Source(token), std::thread::current().id()));
                (fd, cb)
            };
            let _running = RunGuard(self);
            // no lock of the bridge is held, as the callback may add or remove sources and timers
            (lk(&cb))(fd);
            // edge-triggered epoll: re-register so a socket that is still readable is reported again (level-triggered, as libevent); still marked running, so a remove_source from another thread waits and the fd cannot be closed under us
            // only for an Fd source: the token cannot have become an io source (tokens are never reused)
            if lk(&self.state).sources.contains_key(&token) {
                let _ = self.registry.reregister(&mut mio::unix::SourceFd(&fd), mio::Token(token), mio::Interest::READABLE);
            }
        }
    }
    // run the fired direction `dir` of io source `token`, unless the source is gone or the direction was disarmed since
    // (libevent's event_del, or event_free, also takes an active event off the active queue). One-shot: nothing is
    // re-registered afterwards.
    fn run_io(&self, token: usize, dir: usize) {
        let (fd, cb) = {
            let mut st = lk(&self.state);
            let Some(src) = st.sources.get_mut(&token) else { return };
            let fd = src.fd;
            let SourceKind::Io(io) = &mut src.kind else { return };
            if !io.active[dir] {
                return;
            }
            io.active[dir] = false;
            let cb = if dir == IO_READ { src.cb.clone() } else { io.on_write.clone() };
            st.running = Some((Running::Source(token), std::thread::current().id()));
            (fd, cb)
        };
        let _running = RunGuard(self);
        #[cfg(test)]
        {
            let pause = lk(&self.io_pause).clone();
            if let Some((d, tx)) = pause {
                let _ = tx.send(());
                std::thread::sleep(d);
            }
            let hold = lk(&self.io_hold).clone();
            if let Some((tx, gate)) = hold {
                let _ = tx.send(());
                let (m, cv) = &*gate;
                let (_open, _) = cv
                    .wait_timeout_while(lk(m), std::time::Duration::from_secs(30), |open| !*open)
                    .unwrap_or_else(|e| e.into_inner());
            }
        }
        // no lock of the bridge is held; the closure runs on dispatch's own clone, so a drop of the source inside it
        // (or on another thread, which then waits for `running`) does not free it under us
        (lk(&cb))(fd);
    }
    // test hook: entries in the deadline queue (live and stale)
    #[cfg(test)]
    pub(crate) fn queued_for_test(&self) -> usize {
        if let Some(core) = &self.native {
            return core.heap_len();
        }
        lk(&self.state).heap.len()
    }
}
impl Bridge {
    // event_del + event_free of both events, once (the pointers are swapped out); the base must still be alive
    fn free_events(&self) {
        // the pointers are swapped out under `state` (ev_ctl runs under it too, so no add/del can use a pointer that is about to be freed), the events are freed after the lock is dropped (the deleter's event_del may wait for a running callback, which needs `state`)
        let evs = {
            let _st = lk(&self.state);
            [&self.poll_ev, &self.timer_ev].map(|ev| ev.swap(std::ptr::null_mut(), Ordering::AcqRel))
        };
        for p in evs {
            // SAFETY: the event is owned by this bridge alone (made in for_base, never shared) and freed at most once, because the swap hands the pointer to one caller only; the handle's deleter does event_del + event_free, and the caller guarantees the base is still alive.
            drop(unsafe { evhelpers::event_unique_ptr::new(p) });
        }
    }
    // to be called just BEFORE event_base_free(base): forgets the bridge of that base (a later base at the same address gets a fresh one)
    // and frees its events while the base is alive, so a timer or watch that still holds the Arc does not touch the freed base in Drop
    pub(crate) fn release_base(base: *mut event_base) {
        let key = base as usize;
        let found = {
            let mut all = lk(&BRIDGES);
            let found = all.iter().find(|(k, _)| *k == key).and_then(|(_, w)| w.upgrade());
            all.retain(|(k, _)| *k != key);
            found
        };
        if let Some(bridge) = found {
            bridge.free_events();
        }
    }
}
impl Drop for Bridge {
    fn drop(&mut self) {
        lk(&BRIDGES).retain(|(k, w)| *k != self.key || w.strong_count() > 0);
        self.free_events();
    }
}
// the owner side of a watched socket: dropping it stops the callbacks (the socket itself stays the caller's to close)
pub(crate) struct FdWatch {
    bridge: Arc<Bridge>,
    token: usize,
}
impl FdWatch {
    // None when base is null or fd cannot be registered
    pub(crate) fn new(base: *mut event_base, fd: i32, cb: Box<dyn FnMut(i32) + Send>) -> Option<FdWatch> {
        if base.is_null() {
            return None;
        }
        let bridge = Bridge::for_base(base);
        let token = bridge.add_source(fd, cb).ok()?;
        Some(FdWatch { bridge, token })
    }
}
impl Drop for FdWatch {
    fn drop(&mut self) {
        self.bridge.remove_source(self.token);
    }
}
// RW-31c W3: the owner side of an io source (one-shot READ and WRITE on one socket, libevent's two non-persistent events
// of tr_peerIo). Dropping it stops the callbacks, waiting only for one of them that another thread runs right now (the
// socket itself stays the caller's to close, after the drop).
pub(crate) struct IoWatch {
    bridge: Arc<Bridge>,
    token: usize,
    // RW-31f S1 p2: on a native base `token` is the READ entry and `token_w` the WRITE entry of the loop; 0 on libevent
    token_w: usize,
}
impl IoWatch {
    // None when base is null or the bridge poll event cannot be added
    pub(crate) fn new(base: *mut event_base, fd: i32, on_read: Box<dyn FnMut(i32) + Send>, on_write: Box<dyn FnMut(i32) + Send>) -> Option<IoWatch> {
        if base.is_null() {
            return None;
        }
        let bridge = Bridge::for_base(base);
        if let Some(core) = &bridge.native {
            let (r, w) = core.add_io_watch(fd, on_read, on_write)?;
            return Some(IoWatch { bridge, token: r as usize, token_w: w as usize });
        }
        let token = bridge.add_io(fd, on_read, on_write).ok()?;
        Some(IoWatch { bridge, token, token_w: 0 })
    }
    // event_add (on) or event_del (off) of direction IO_READ or IO_WRITE; never waits
    pub(crate) fn set_armed(&self, dir: usize, on: bool) {
        let token = if dir == IO_WRITE && self.bridge.native.is_some() { self.token_w } else { self.token };
        self.bridge.set_armed(token, dir, on);
    }
    // test hook: the bridge of this watch (pause hook, registration state)
    #[cfg(test)]
    pub(crate) fn bridge_for_test(&self) -> &Arc<Bridge> {
        &self.bridge
    }
    // test hook: what epoll holds for this source now: (READ, WRITE) interest, None when not registered
    #[cfg(test)]
    pub(crate) fn registered_for_test(&self) -> Option<(bool, bool)> {
        if let Some(core) = &self.bridge.native {
            return core.io_registered(self.token as u64, self.token_w as u64);
        }
        let st = lk(&self.bridge.state);
        match st.sources.get(&self.token).map(|s| &s.kind) {
            Some(SourceKind::Io(io)) => io.registered.map(|i| (i.is_readable(), i.is_writable())),
            _ => None,
        }
    }
}
impl Drop for IoWatch {
    fn drop(&mut self) {
        // RW-31f S1 p2 (review M8 (c)): a native IoWatch removes its two entries together
        if let Some(core) = &self.bridge.native {
            return core.remove_watch(&[self.token as u64, self.token_w as u64], true);
        }
        self.bridge.remove_io(self.token);
    }
}
