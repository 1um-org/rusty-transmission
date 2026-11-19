use crate::*;
use crate::shim::sys::*;
use crate::shim::time::*;
use std::cell::{Cell, RefCell};
use std::cmp::Reverse;
use std::collections::{BinaryHeap, HashMap};
use std::ffi::{c_char, c_short, c_void};
use std::rc::{Rc, Weak};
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
    fn create(&mut self) -> Option<Box<dyn Timer>> {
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
        bridge.arm(self.id_, self.self_, std::time::Duration::from_micros(duration_cast::<microseconds>(self.interval_).count().max(0) as u64), repeat);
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
    // SAFETY: `this` is the live timer whose event fired; it stays valid for the call except that the callback itself may drop it only if it never touches it afterwards (it is not touched here after the call).
    unsafe fn handleTimer(this: *mut Self) {
//|         is_running_ = is_repeating_;
        (*this).is_running_ = (*this).is_repeating_;
//|
//|         TR_ASSERT(callback_);
        TR_ASSERT!((*this).callback_.is_some());
//|         callback_();
        let callback: *mut dyn FnMut() = match (*this).callback_.as_mut() {
            Some(cb) => &mut **cb as *mut dyn FnMut(),
            None => return,
        };
        (*callback)();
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
    base_: *mut event_base,
    // RW-31b: replaces evtimer_; the bridge of base_ (None for a null base) and this timer's id in it
    bridge_: Option<Rc<Bridge>>,
    id_: u64,
}
impl Drop for EvTimer {
    fn drop(&mut self) {
        if let Some(bridge) = &self.bridge_ {
            bridge.disarm(self.id_);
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
    pub fn create(&mut self) -> Option<Box<dyn Timer>> {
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
// One Bridge per event_base (per thread) owns a mio::Poll and a std BinaryHeap deadline queue. libevent stays the outer driver:
// - ONE persistent libevent EV_READ event on the Poll's epoll fd (added only while sockets are registered). When it fires the
//   Bridge polls with a zero timeout and calls each ready socket's callback with the libevent callback shape (fd, EV_READ, arg).
//   mio is edge-triggered, so after each callback the socket is re-registered, which makes epoll report it again while it is still
//   readable: the same level-triggered behaviour libevent's EV_READ|EV_PERSIST gave.
// - ONE libevent timer event, re-armed to the earliest deadline of the queue. When it fires, every timer whose deadline has passed
//   runs in (deadline, arming order) order. A timer armed inside a callback waits for the next round, as libevent does.
// event_add / event_del on an event the bridge owns (the only two libevent calls besides event_new)
fn ev_add(ev: &evhelpers::event_unique_ptr, timeout: Option<&libc::timeval>) -> i32 {
    // SAFETY: ev is a live event owned by the bridge and timeout (when given) outlives the call; libevent contract.
    unsafe { event_add(ev.get(), timeout.map_or(std::ptr::null(), |tv| tv as *const libc::timeval as *const _)) }
}
fn ev_del(ev: &evhelpers::event_unique_ptr) {
    // SAFETY: ev is a live event owned by the bridge; deleting a non-pending event is a no-op.
    unsafe { event_del(ev.get()) };
}
// the Rc<Bridge> a libevent callback was registered with; the extra strong count keeps it alive if a callback drops the last owner
//
// # Safety
// arg is the pointer of a live `Rc<Bridge>` (the one passed to event_new in Bridge::for_base).
// SAFETY: the contract is the `# Safety` note above; this is a declaration, the body only rebuilds the Rc.
unsafe fn bridge_of(arg: *mut c_void) -> Rc<Bridge> {
    // SAFETY: the contract of this fn.
    unsafe {
        Rc::increment_strong_count(arg as *const Bridge);
        Rc::from_raw(arg as *const Bridge)
    }
}
// SAFETY: a callback is `unsafe` because arg is whatever the registering owner passed; the owner keeps it valid until its FdWatch is dropped.
pub(crate) type FdCallback = unsafe extern "C" fn(evutil_socket_t, c_short, *mut c_void);

struct BridgeSource {
    fd: i32,
    cb: FdCallback,
    arg: *mut c_void,
}
struct Armed {
    gen: u64,
    timer: *mut EvTimer,
    repeat: Option<std::time::Duration>,
}
#[derive(Default)]
struct BridgeState {
    // (deadline, arming sequence, timer id, generation); an entry is live only while armed[id].gen == gen
    heap: BinaryHeap<Reverse<(std::time::Instant, u64, u64, u64)>>,
    armed: HashMap<u64, Armed>,
    sources: HashMap<usize, BridgeSource>,
    seq: u64,
}
pub(crate) struct Bridge {
    poll: RefCell<mio::Poll>,
    events: RefCell<mio::Events>,
    poll_ev_: RefCell<evhelpers::event_unique_ptr>,
    timer_ev_: RefCell<evhelpers::event_unique_ptr>,
    poll_ev_added: Cell<bool>,
    state: RefCell<BridgeState>,
    next_id_: Cell<u64>,
}
thread_local! {
    static BRIDGES: RefCell<HashMap<usize, Weak<Bridge>>> = RefCell::new(HashMap::new());
}
fn timeval_of(d: std::time::Duration) -> libc::timeval {
    libc::timeval { tv_sec: d.as_secs() as libc::time_t, tv_usec: d.subsec_micros() as libc::suseconds_t }
}
impl Bridge {
    // the bridge of base on this thread, created on first use; it lives as long as a timer or socket watch holds it
    pub(crate) fn for_base(base: *mut event_base) -> Rc<Bridge> {
        let key = base as usize;
        if let Some(b) = BRIDGES.with(|m| m.borrow().get(&key).and_then(Weak::upgrade)) {
            return b;
        }
        let poll = mio::Poll::new().expect("mio::Poll::new");
        let poll_fd = std::os::fd::AsRawFd::as_raw_fd(&poll);
        let bridge = Rc::new(Bridge {
            poll: RefCell::new(poll),
            events: RefCell::new(mio::Events::with_capacity(64)),
            poll_ev_: RefCell::new(evhelpers::event_unique_ptr::default()),
            timer_ev_: RefCell::new(evhelpers::event_unique_ptr::default()),
            poll_ev_added: Cell::new(false),
            state: RefCell::new(BridgeState::default()),
            next_id_: Cell::new(1),
        });
        let arg = Rc::as_ptr(&bridge) as *mut c_void;
        // SAFETY: base is a live event_base supplied by the caller; the events are owned by the bridge, which frees them (event_del + event_free) before it is dropped, and arg stays valid for that long; the fresh events are owned by nothing else, so the handles may take them over (EvOwned contract).
        unsafe {
            let poll_ev = event_new(base, poll_fd, (EV_READ | EV_PERSIST) as i16, Some(Bridge::on_poll), arg);
            let timer_ev = event_new(base, -1, EV_TIMEOUT as i16, Some(Bridge::on_timeout), arg);
            if poll_ev.is_null() || timer_ev.is_null() {
                std::alloc::handle_alloc_error(std::alloc::Layout::new::<[u8; 64]>());
            }
            *bridge.poll_ev_.borrow_mut() = evhelpers::event_unique_ptr::new(poll_ev);
            *bridge.timer_ev_.borrow_mut() = evhelpers::event_unique_ptr::new(timer_ev);
        }
        BRIDGES.with(|m| {
            let mut m = m.borrow_mut();
            m.retain(|_, w| w.strong_count() > 0);
            m.insert(key, Rc::downgrade(&bridge));
        });
        bridge
    }
    pub(crate) fn next_id(&self) -> u64 {
        let id = self.next_id_.get();
        self.next_id_.set(id + 1);
        id
    }
    // ---- timers ----
    // arm timer `id` to fire `delay` from now, then every `repeat` (None: once); replaces an earlier arming of the same id
    pub(crate) fn arm(&self, id: u64, timer: *mut EvTimer, delay: std::time::Duration, repeat: Option<std::time::Duration>) {
        self.arm_at(id, timer, std::time::Instant::now() + delay, repeat);
        self.rearm_timer_event();
    }
    fn arm_at(&self, id: u64, timer: *mut EvTimer, deadline: std::time::Instant, repeat: Option<std::time::Duration>) {
        let mut st = self.state.borrow_mut();
        st.seq += 1;
        let seq = st.seq;
        st.armed.insert(id, Armed { gen: seq, timer, repeat });
        st.heap.push(Reverse((deadline, seq, id, seq)));
    }
    pub(crate) fn disarm(&self, id: u64) {
        let removed = self.state.borrow_mut().armed.remove(&id).is_some();
        if removed {
            self.rearm_timer_event();
        }
    }
    // point the single libevent timer at the earliest live deadline (or remove it when nothing is armed)
    fn rearm_timer_event(&self) {
        let next = {
            let mut st = self.state.borrow_mut();
            loop {
                match st.heap.peek() {
                    Some(&Reverse((deadline, _, id, gen))) => {
                        if st.armed.get(&id).is_some_and(|a| a.gen == gen) {
                            break Some(deadline);
                        }
                        st.heap.pop();
                    }
                    None => break None,
                }
            }
        };
        let ev = self.timer_ev_.borrow();
        match next {
            Some(deadline) => {
                ev_add(&ev, Some(&timeval_of(deadline.saturating_duration_since(std::time::Instant::now()))));
            }
            None => ev_del(&ev),
        };
    }
    // run every timer whose deadline has passed, in (deadline, arming order) order
    fn fire(&self) {
        let now = std::time::Instant::now();
        let batch_end = self.state.borrow().seq;
        loop {
            let due = {
                let mut st = self.state.borrow_mut();
                match st.heap.peek() {
                    Some(&Reverse((deadline, seq, id, gen))) => {
                        if !st.armed.get(&id).is_some_and(|a| a.gen == gen) {
                            st.heap.pop(); // stopped or re-armed since
                            continue;
                        }
                        if deadline > now || seq > batch_end {
                            break; // not yet due, or armed by a callback of this round: next round
                        }
                        st.heap.pop();
                        let (timer, repeat) = {
                            let a = &st.armed[&id];
                            (a.timer, a.repeat)
                        };
                        Some((id, deadline, timer, repeat))
                    }
                    None => break,
                }
            };
            let Some((id, deadline, timer, repeat)) = due else { break };
            match repeat {
                // libevent runs a persistent timer at an interval after the time it was scheduled for (not after now), and after now if it fell behind
                Some(every) => {
                    let mut next = deadline + every;
                    if next < now {
                        next = now + every;
                    }
                    self.arm_at(id, timer, next, repeat);
                }
                None => {
                    self.state.borrow_mut().armed.remove(&id);
                }
            }
            // [deviation: timer_ev.002] BUG-16a (DHT-UDP-B1): handleTimer works on the raw root pointer, so no `&mut EvTimer` is held across the callback
            // SAFETY: timer is the live root pointer of an armed EvTimer (its Drop disarms it, so a dropped timer is never found here); no borrow of the bridge state is held while the callback runs, because the callback may arm, stop or drop timers and sockets.
            unsafe { EvTimer::handleTimer(timer) };
        }
        self.rearm_timer_event();
    }
    // SAFETY: libevent calls this with the Bridge pointer passed to event_new(); the bridge frees its events before it is dropped.
    unsafe extern "C" fn on_timeout(_: evutil_socket_t, _: c_short, arg: *mut c_void) {
        // SAFETY: arg is the Bridge pointer registered with this event.
        unsafe { bridge_of(arg) }.fire();
    }
    // ---- sockets ----
    // watch fd for readability: cb(fd, EV_READ, arg) runs on the event loop whenever it is readable. Err when mio refuses the fd.
    pub(crate) fn add_source(&self, fd: i32, cb: FdCallback, arg: *mut c_void) -> std::io::Result<usize> {
        let token = {
            let mut st = self.state.borrow_mut();
            st.seq += 1;
            st.seq as usize
        };
        self.poll.borrow().registry().register(&mut mio::unix::SourceFd(&fd), mio::Token(token), mio::Interest::READABLE)?;
        self.state.borrow_mut().sources.insert(token, BridgeSource { fd, cb, arg });
        if !self.poll_ev_added.get() {
            if ev_add(&self.poll_ev_.borrow(), None) != 0 {
                self.remove_source(token);
                return Err(std::io::Error::other("event_add of the bridge poll event failed"));
            }
            self.poll_ev_added.set(true);
        }
        Ok(token)
    }
    pub(crate) fn remove_source(&self, token: usize) {
        let (removed, empty) = {
            let mut st = self.state.borrow_mut();
            (st.sources.remove(&token), st.sources.is_empty())
        };
        if let Some(src) = removed {
            // the descriptor may already be closed (then epoll dropped it itself): the error is of no interest
            let _ = self.poll.borrow().registry().deregister(&mut mio::unix::SourceFd(&src.fd));
        }
        if empty && self.poll_ev_added.get() {
            ev_del(&self.poll_ev_.borrow());
            self.poll_ev_added.set(false);
        }
    }
    // SAFETY: libevent calls this with the Bridge pointer passed to event_new(); the bridge frees its events before it is dropped.
    unsafe extern "C" fn on_poll(_: evutil_socket_t, _: c_short, arg: *mut c_void) {
        // SAFETY: arg is the Bridge pointer registered with this event.
        unsafe { bridge_of(arg) }.dispatch_ready();
    }
    fn dispatch_ready(&self) {
        let ready: Vec<usize> = {
            let mut events = self.events.borrow_mut();
            if self.poll.borrow_mut().poll(&mut events, Some(std::time::Duration::ZERO)).is_err() {
                return;
            }
            events.iter().map(|e| e.token().0).collect()
        };
        for token in ready {
            let Some((fd, cb, arg)) = self.state.borrow().sources.get(&token).map(|s| (s.fd, s.cb, s.arg)) else { continue };
            // SAFETY: cb and arg were registered together by the owner of the watch, which removes the source (FdWatch::drop) before arg is freed; no borrow of the bridge state is held, as the callback may add or remove sources.
            unsafe { cb(fd, EV_READ as c_short, arg) };
            // edge-triggered epoll: re-register so a socket that is still readable is reported again (level-triggered, as libevent)
            if self.state.borrow().sources.contains_key(&token) {
                let _ = self.poll.borrow().registry().reregister(&mut mio::unix::SourceFd(&fd), mio::Token(token), mio::Interest::READABLE);
            }
        }
    }
}
// the owner side of a watched socket: dropping it stops the callbacks (the socket itself stays the caller's to close)
pub(crate) struct FdWatch {
    bridge: Rc<Bridge>,
    token: usize,
}
impl FdWatch {
    // None when base is null or fd cannot be registered
    pub(crate) fn new(base: *mut event_base, fd: i32, cb: FdCallback, arg: *mut c_void) -> Option<FdWatch> {
        if base.is_null() {
            return None;
        }
        let bridge = Bridge::for_base(base);
        let token = bridge.add_source(fd, cb, arg).ok()?;
        Some(FdWatch { bridge, token })
    }
}
impl Drop for FdWatch {
    fn drop(&mut self) {
        self.bridge.remove_source(self.token);
    }
}
