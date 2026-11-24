use crate::*;
use crate::shim::sys::*;
use crate::shim::time::*;
use std::cmp::Reverse;
use std::collections::{BinaryHeap, HashMap};
use std::ffi::{c_char, c_short, c_void};
use std::sync::atomic::{AtomicBool, AtomicI64, AtomicPtr, Ordering::SeqCst};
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
use crate::ev_loop::evcompat::*;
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
        let bridge = Bridge::find(base);
        let id = bridge.as_ref().map_or(0, |b| b.next_id());
        let this_ptr: *mut Self = Box::into_raw(Box::new(Self {
            self_: std::ptr::null_mut(),
            interval_: AtomicI64::new(milliseconds(100).count()),
            is_repeating_: AtomicBool::new(false),
            is_running_: AtomicBool::new(false),
            callback_: Mutex::new(None),
            running_alive_: AtomicPtr::new(std::ptr::null_mut()),
            dying_: AtomicBool::new(false),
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
    pub fn stop(&self) {
//|         if (!is_running_)
//|         {
        if !self.is_running_.load(SeqCst) {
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
        self.is_running_.store(false, SeqCst);
//|     }
    } }
//|
//|     void start() override
//|     {
impl EvTimer {
    pub fn start(&self) {
//|         if (is_running_)
//|         {
        if self.is_running_.load(SeqCst) {
//|             return;
            return;
//|         }
        }
//|
//|         using namespace std::chrono;
// [no-equivalent: using-directive]
//|         auto const secs = duration_cast<seconds>(interval_);
        let secs = duration_cast::<seconds>(self.interval());
//|         auto tv = timeval{};
// [deviation: timer_ev.003] BUG-43a: zero-initialised through a struct literal (no unsafe zeroed)
        let mut tv = libc::timeval { tv_sec: 0, tv_usec: 0 };
//|         tv.tv_sec = secs.count();
        tv.tv_sec = secs.count() as libc::time_t;
//|         tv.tv_usec = static_cast<decltype(tv.tv_usec)>(duration_cast<microseconds>(interval_ - secs).count());
        tv.tv_usec = duration_cast::<microseconds>(self.interval() - milliseconds::from(secs)).count() as libc::suseconds_t;
//|         evtimer_add(evtimer_.get(), &tv);
        // [deviation: timer_ev.001] BUG-16a (DHT-UDP-B10): a timer without a base is never started, and is_running_ is set only when it is armed
        let Some(bridge) = &self.bridge_ else {
            tr_logAddError!(bformat!("EvTimer: the timer has no event base; not started"));
            return;
        };
        // [deviation: timer_ev.013] BUG-98 S3: a timer whose handle is being dropped is not started
        if self.dying_.load(SeqCst) {
            return;
        }
        // [deviation: timer_ev.011] BUG-98: is_running_ is stored before the arm (upstream: after evtimer_add, below), so a fire on the loop thread between the arm and the store cannot leave a fired single shot marked running, with every later start a no-op. A start that overlaps a single-shot turn the loop has already taken is still a no-op, as upstream.
        self.is_running_.store(true, SeqCst);
        let repeat = if self.is_repeating_.load(SeqCst) { Some(std::time::Duration::from_micros(duration_cast::<microseconds>(self.interval()).count().max(0) as u64)) } else { None };
        // [deviation: timer.002] BUG-95: arm reads the id and the root pointer from the timer itself
        bridge.arm(self, std::time::Duration::from_micros(duration_cast::<microseconds>(self.interval()).count().max(0) as u64), repeat);
        // [deviation: timer_ev.013] a drop that began after the check above: its disarm may already have run, so the entry just armed is removed here (from the callback's own thread this does not wait, BUG-83)
        if self.dying_.load(SeqCst) {
            bridge.disarm(self.id_);
        }
        // BUG-98 R98c test hook: holds this start after the arm (and after the is_running_ store, which is now before the arm) when a test asked for it (this timer's id only)
        #[cfg(test)]
        bridge.start_test_hook(self.id_);
//|
//|         is_running_ = true;
        // [deviation: timer_ev.011] stored above, before the arm
        // X3 (cross-thread-drop-S2): on a base freed after `new_raw` the arm above is refused (no entry, no closure) and the store above has still set is_running_, so isRunning() then reports a timer that never fires; no production path starts a timer after its base is freed (the session base is freed last), and the dead-core case is stated in the timer_ev deviation row (S2-record sec. 7)
//|     }
    } }
//|
//|     void set_callback(std::function<void()> callback) override
//|     {
impl EvTimer {
    // [deviation: timer.002] BUG-95: `Send` bound on the callback
    pub fn set_callback(&self, callback: Box<dyn FnMut() + Send>) {
//|         callback_ = std::move(callback);
        // [deviation: timer_ev.010] BUG-98: callback_ is behind a leaf Mutex; the old closure is dropped after the guard is released (its drop may drop timers or take the session lock)
        let old = cb_lock(&self.callback_).replace(callback);
        drop(old);
//|     }
    } }
//|
//|     [[nodiscard]] std::chrono::milliseconds interval() const noexcept override
//|     {
impl EvTimer {
    pub fn interval(&self) -> milliseconds {
//|         return interval_;
        return milliseconds(self.interval_.load(SeqCst));
//|     }
    } }
//|
//|     void set_interval(std::chrono::milliseconds interval) override
//|     {
impl EvTimer {
    pub fn set_interval(&self, interval: milliseconds) {
//|         TR_ASSERT_MSG(interval.count() > 0 || !is_repeating(), "repeating timers must have a positive interval");
        TR_ASSERT_MSG!(interval.count() > 0 || !self.is_repeating(), b"repeating timers must have a positive interval");
//|
//|         if (interval_ == interval)
//|         {
        if self.interval() == interval {
//|             return;
            return;
//|         }
        }
//|
//|         interval_ = interval;
        self.interval_.store(interval.count(), SeqCst);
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
        return self.is_repeating_.load(SeqCst);
//|     }
    } }
//|
//|     void set_repeating(bool repeating) override
//|     {
impl EvTimer {
    pub fn set_repeating(&self, repeating: bool) {
//|         if (is_repeating_ == repeating)
//|         {
        if self.is_repeating_.load(SeqCst) == repeating {
//|             return;
            return;
//|         }
        }
//|
//|         is_repeating_ = repeating;
        self.is_repeating_.store(repeating, SeqCst);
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
    fn applyChanges(&self) {
        // BUG-98 S4 test hook: holds the setter between its store of the flag and the read of is_running_
        #[cfg(test)]
        if let Some(bridge) = &self.bridge_ {
            bridge.hold_at_test_hook("apply", self.id_);
        }
//|         auto const old_events = event_get_events(evtimer_.get());
//|         auto const new_events = events(is_repeating());
//|         auto const was_running = isRunning();
        // [deviation: timer_ev.014] BUG-98 S4: a timer whose entry is still armed counts as running: a fire that stored is_running_ = false from the new is_repeating_ cannot leave a repeating entry that stop() skips
        let was_running = self.isRunning() || self.bridge_.as_ref().is_some_and(|b| b.is_armed(self.id_));
//|
//|         if (was_running)
//|         {
        if was_running {
            // [deviation: timer_ev.014] BUG-98 S4: stop() returns at once while is_running_ is false, so an armed entry with the flag false would not be disarmed; the flag is set so the stop below disarms it
            self.is_running_.store(true, SeqCst);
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
    // SAFETY: `this` is the live timer whose event fired; it stays valid for the call except that the callback itself may drop it (BUG-83: Drop clears `alive`, and then `this` is not touched after the call). The loop thread forms no reference to the whole timer, only to single fields, and holds none across the callback; the fields it shares with the owner thread are atomics or behind callback_'s mutex (BUG-98).
    // [upstream-bug: UB-timer_ev-001]
    unsafe fn handleTimer(this: *mut Self) {
//|         is_running_ = is_repeating_;
        // SAFETY: `this` is the live timer of handleTimer's contract and the callback has not run yet, so it is valid for this access; the fields are atomics, so a concurrent owner-thread access is not a data race.
        unsafe { (*this).is_running_.store((*this).is_repeating_.load(SeqCst), SeqCst) };
        // re-entrant fire while this timer's callback runs: skipped (BUG-83)
        // SAFETY: `this` is the live timer of handleTimer's contract and the callback has not run yet, so it is valid for this access.
        if !unsafe { (*this).running_alive_.load(SeqCst) }.is_null() {
            return;
        }
//|
//|         TR_ASSERT(callback_);
        // [deviation: timer_ev.010] BUG-98: the callback is taken in one locked step and the assert runs after the guard is released, so an assert panic never poisons the mutex
        // SAFETY: `this` is the live timer of handleTimer's contract and the callback has not run yet, so it is valid for this access; the guard is a temporary of this statement and no other lock is taken while it is held.
        let taken = unsafe { cb_lock(&(*this).callback_).take() };
        TR_ASSERT!(taken.is_some());
//|         callback_();
        // [deviation: timer_ev.006] BUG-83 (Rust-only): the callback is taken out of the timer for the call and put back (or freed) after it returns, so a callback that drops its own timer (the handshake timeout) is not freed while it runs. BUG-98: the take and the put-back are each one locked step; no lock is held across the callback
        let Some(mut callback) = taken else {
            return;
        };
        let alive = std::cell::Cell::new(true);
        // SAFETY: `this` is still live (the callback has not run yet); `alive` outlives the call and is cleared through this pointer only by Drop while the callback runs.
        unsafe { (*this).running_alive_.store((&alive as *const std::cell::Cell<bool>).cast_mut(), SeqCst) };
        // [deviation: timer_ev.015] BUG-98 (V98): the reset of running_alive_ is a drop guard, so it also runs when the callback panics (the unwind leaves handleTimer, and `alive` with it); EvTimer::drop would otherwise read a pointer to a dead stack flag
        // The guard type is local to this function so that it cannot be built anywhere else (V98 S2). Invariant: `this` is the live timer
        // of a running handleTimer (the one of this call) and `alive` is the flag that `running_alive_` points to; built once, right after
        // `running_alive_` is stored, and dropped before `alive` (a later local) and before the callback's frame ends.
        struct RunningAliveReset<'a> {
            this: *mut EvTimer,
            alive: &'a std::cell::Cell<bool>,
        }
        impl Drop for RunningAliveReset<'_> {
            fn drop(&mut self) {
                if self.alive.get() {
                    // SAFETY: `alive` is still true, so the callback did not drop the timer (Drop clears it) and `this` is still live. A drop of the timer on another thread (EvTimerHandle::drop, `dying_`) cannot have freed it either: its disarm waits while the entry is marked running, and the RunGuard of `EvLoop::call` that clears that mark is an outer frame of handleTimer, so it is released only after this drop, also on unwind (V98 S1).
                    unsafe { (*self.this).running_alive_.store(std::ptr::null_mut(), SeqCst) };
                }
            }
        }
        let guard = RunningAliveReset { this, alive: &alive };
        callback();
        drop(guard);
        if alive.get() {
            // a callback that set a new callback keeps the new one; the old one is freed here, after the guard is released
            // SAFETY: `alive` is still true, so the callback did not drop the timer and `this` is still live; the guard is a block-local and no other lock is taken while it is held.
            let leftover = unsafe {
                let mut slot = cb_lock(&(*this).callback_);
                if slot.is_none() {
                    *slot = Some(callback);
                    None
                } else {
                    Some(callback)
                }
            };
            drop(leftover);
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
        return self.is_running_.load(SeqCst);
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
    // [deviation: timer_ev.010] BUG-98: shared with the loop thread, so atomics (SeqCst) and a leaf Mutex for the callback; all inherent methods take `&self`. The orders that matter come from the loop's `state` lock (arm and disarm), not from these atomics: handleTimer's `is_repeating_` load gets its value from the arm's lock, not from the atomic. The atomics remove the field data race; they do not make owner operations from two threads at once linearizable (a stop between start's store and its arm returns with the timer armed and is_running_ false; base has the mirror case).
    interval_: AtomicI64,
    is_repeating_: AtomicBool,
    is_running_: AtomicBool,
    callback_: Mutex<Option<Box<dyn FnMut() + Send>>>,
    // BUG-83: while handleTimer runs the callback (taken out of callback_), points at its stack flag that Drop clears, so the callback is freed by handleTimer after it returns, never by the timer's own drop from inside it
    running_alive_: AtomicPtr<std::cell::Cell<bool>>,
    // [deviation: timer_ev.013] BUG-98 S3: set by the handle's drop before its disarm; a start after that is refused, so a callback that restarts its own timer while the drop waits cannot leave the entry armed
    dying_: AtomicBool,
    // INVARIANT: the event base of the timer maker (session_thread_), which outlives every timer; only used to find the Bridge.
    base_: *mut event_base,
    // RW-31b: replaces evtimer_; the bridge of base_ (None for a null base) and this timer's id in it
    bridge_: Option<Arc<Bridge>>,
    id_: u64,
}
// poison-tolerant lock of callback_ (the form of ev_loop.rs `lk`): a leaf lock, never held across a callback, a closure drop, arm or disarm
fn cb_lock<T>(m: &Mutex<T>) -> std::sync::MutexGuard<'_, T> {
    m.lock().unwrap_or_else(|e| e.into_inner())
}
impl Drop for EvTimer {
    fn drop(&mut self) {
        // disarm first: it waits while another thread runs this timer's callback (BUG-83)
        if let Some(bridge) = &self.bridge_ {
            bridge.disarm(self.id_);
        }
        // SAFETY: after disarm (which waits while another thread runs this callback, and whose mutex orders that thread's reset of running_alive_ to null before this read), running_alive_ is null or points at the live `alive` flag of a handleTimer frame of this thread, up the stack; handleTimer resets it to null before its frame ends whenever the timer is still alive.
        unsafe {
            if let Some(alive) = self.running_alive_.load(SeqCst).as_ref() {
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
        // [deviation: timer_ev.012] BUG-98: disarm first, through a shared access: it waits for a run of the callback on another thread (and does not wait from inside the callback, BUG-83). Only then is the Box rebuilt, so no `&mut EvTimer` exists while the loop thread still touches the timer.
        // SAFETY: root came from Box::into_raw in EvTimer::new_raw and is reclaimed exactly once, here. Disarm first: after it the entry is gone and a run of the callback on another thread has returned, so no other thread touches the timer, and the shared reference of the disarm is dead before the Box is rebuilt. `dying_`, stored before the disarm, keeps a start from the running callback from re-arming the entry (timer_ev.013).
        unsafe {
            let t = &*self.root;
            t.dying_.store(true, SeqCst);
            if let Some(bridge) = &t.bridge_ {
                // BUG-98 S3 test hook: signals that dying_ is stored, before the disarm (send only; the test opens its gate beforehand)
                #[cfg(test)]
                bridge.hold_at_test_hook("dying", t.id_);
                bridge.disarm(t.id_);
                #[cfg(test)]
                bridge.hold_at_test_hook("drop", t.id_);
            }
            drop(Box::from_raw(self.root))
        }
    }
}
impl EvTimerHandle {
    fn with<R>(&self, f: impl FnOnce(&EvTimer) -> R) -> R {
        // SAFETY: root is live until this handle is dropped; the shared reference lives only for the call of f, which never runs the timer callback. The timer's state is atomic or behind callback_'s mutex, so the loop thread may run handleTimer meanwhile (BUG-98).
        unsafe { f(&*self.root) }
    }
}
impl EvTimerHandle {
    // test hooks (BUG-98): this timer's id in its bridge (R98c keys its start hold by it) and its is_running_ flag
    #[cfg(test)]
    pub(crate) fn id_for_test(&self) -> u64 {
        self.with(|t| t.id_)
    }
    // the root pointer as an address, for tests that call the inherent API from the loop thread or another thread
    #[cfg(test)]
    pub(crate) fn ptr_for_test(&self) -> usize {
        self.root as usize
    }
    #[cfg(test)]
    pub(crate) fn is_running_for_test(&self) -> bool {
        self.with(|t| t.isRunning())
    }
}
impl Timer for EvTimerHandle {
    fn stop(&mut self) {
        self.with(|t| t.stop())
    }
    fn start(&mut self) {
        self.with(|t| t.start())
    }
    // [deviation: timer.002] BUG-95: `Send` bound on the callback
    fn set_callback(&mut self, callback: Box<dyn FnMut() + Send>) {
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
// RW-31b (PD-7), RW-31f S2: the bridge of a native base. [no-equivalent: Rust-only; the C++ code keeps one libevent event per timer and per socket]
//
// RW-31f S2 (design addendum S1/S2 sec. 1.6, D-10607; design r4 sec. 4 S2): every event_base is a native base of the
// Rust loop (crate::ev_loop, `LoopCore`), and the bridge is a forwarding shell over it: EvTimer, FdWatch and the two
// directions of an IoWatch are entries of the loop's one `events` map, their callbacks run as turns of that loop (one
// lock, one deadline heap, one running slot, one Poll and Waker per base: all in ev_loop.rs). The libevent-driven
// machinery of RW-31b/RW-31c (one libevent EV_READ event on the mio Poll's fd, one libevent timer event, the bridge's own
// heap, sources and running slot) is deleted, not moved (D-10600 Q6).
// - A `Bridge` holds an `Arc<LoopCore>`: a callback that captures a watch or timer of its own base holds a handle of
//   that loop through the bridge (review S1-r2 P3); `event_base_free` / `EvLoop` drop breaks the cycle by taking the
//   events out (ev_loop.rs `LoopCore::free`).
// - Like libevent's event_del, disarm (stop, drop) and the drop of a watch from a thread other than the one running that
//   very callback wait until the callback has returned; from inside the callback itself they do not wait (ev_loop.rs).
// [deviation: timer_ev.004] equal deadlines fire in arming order (one heap and one arming sequence per base, ev_loop.rs
// `LoopCore`; libevent: heap order of one event per timer); S5 moves the row's file/line to ev_loop.rs.
// [deviation: timer_ev.007] an IoWatch is one-shot READ and WRITE on one socket, its fired direction disarmed before its
// callback (Io rules of ev_loop.rs `LoopCore`); S5 moves the row's file/line to ev_loop.rs.
// [deviation: timer_ev.008] the ready sockets of one poll are served in epoll's report order, per fd newest-armed first
// (ev_loop.rs `dispatch_ready_events`); S5 moves the row's file/line to ev_loop.rs.
use crate::ev_loop::LoopCore;
use std::sync::{Arc, Mutex};

// direction index of an io source: 0 READ, 1 WRITE
pub(crate) const IO_READ: usize = 0;
pub(crate) const IO_WRITE: usize = 1;
// test gate of io_hold: false = held, true = open
#[cfg(test)]
pub(crate) type IoGate = Arc<(Mutex<bool>, std::sync::Condvar)>;

pub(crate) struct Bridge {
    core: Arc<LoopCore>,
}
impl Bridge {
    // RW-31f S2 (design r4 sec. 1.1, F12): the bridge of a live native base, or None for a null, unknown or freed key (a
    // registry lookup; the key is never dereferenced). No detached bridge is created.
    // [deviation: timer_ev.009]
    pub(crate) fn find(base: *mut event_base) -> Option<Arc<Bridge>> {
        let core = crate::ev_loop::loop_of(base as usize)?;
        Some(Arc::new(Bridge { core }))
    }
    // the bridge of a live base; a key with no live loop panics (K3: G9 guard; only caller timer_test.rs)
    pub(crate) fn for_base(base: *mut event_base) -> Arc<Bridge> {
        match Bridge::find(base) {
            Some(b) => b,
            None => panic!("Bridge::for_base: native base key {:#x} has no live loop", base as usize),
        }
    }
    pub(crate) fn next_id(&self) -> u64 {
        self.core.reserve_id()
    }
    // ---- timers ----
    // [deviation: timer_ev.005] armed from Instant::now(), not the cached loop-wake time; arm timer `id` to fire `delay` from now, then every `repeat` (None: once); replaces an earlier arming of the same id
    // [deviation: timer.002] BUG-95 (review Q3): `arm` reads `timer.id_` and `timer.self_` itself, so no caller can pass a foreign address; the entry's closure derefs `timer.self_` in handleTimer; its Drop disarms `id_`.
    pub(crate) fn arm(&self, timer: &EvTimer, delay: std::time::Duration, repeat: Option<std::time::Duration>) {
        let id = timer.id_;
        let timer = timer.self_ as usize;
        // the timer is an entry of the loop (fd -1, PERSIST, review M1) whose turn calls handleTimer
        self.core.arm_timer(id, delay, repeat, move || {
            Box::new(move |_fd: i32, _res: i16| {
                // [deviation: timer_ev.002] BUG-16a (DHT-UDP-B1): handleTimer works on the raw root pointer, so no `&mut EvTimer` is held across the callback
                // SAFETY: `timer` is the root pointer `self_` of the EvTimer whose id is `id` (Bridge::arm reads both from the same timer), so it points at the live EvTimer of entry `id` when the entry is made. LoopCore runs this closure only as a turn of entry `id`; EvTimer Drop calls disarm_timer(id), which removes the entry and waits while another thread runs the turn (ev_loop free_event), and a drop from inside the callback is BUG-83's case (handleTimer touches `this` no more), so `timer` is live for the whole call. The timer entry's closure mutex IS held across handleTimer and the user callback (ev_loop.rs `call`, `(lk(&cb))(fd, res)`), so a nested loop run on this thread that fires the same entry would self-deadlock on it. Lock order (BUG-98): entry closure mutex, then the leaf `callback_` mutex, taken only for an Option move in handleTimer and set_callback; nothing takes them in the reverse order (set_callback takes no entry lock; arm and disarm take `state` only and drop the entry Arc after unlock), and the session lock is never taken while `callback_` is held, so there is no cycle.
                unsafe { EvTimer::handleTimer(timer as *mut EvTimer) }
            }) as Box<dyn FnMut(i32, i16) + Send>
        })
    }
    // whether timer `id` has a deadline pending (BUG-98 S4)
    pub(crate) fn is_armed(&self, id: u64) -> bool {
        self.core.pending(id, crate::ev_loop::TIMEOUT) != 0
    }
    // stop timer `id`; when another thread runs its callback right now, wait for it to return
    pub(crate) fn disarm(&self, id: u64) {
        self.core.disarm_timer(id)
    }
    // ---- sockets ----
    // watch fd for readability: cb(fd) runs on the event loop whenever it is readable. Err when mio refuses the fd.
    pub(crate) fn add_source(&self, fd: i32, cb: Box<dyn FnMut(i32) + Send>) -> std::io::Result<usize> {
        self.core.watch_fd(fd, cb).map(|id| id as usize)
    }
    // stop watching; when another thread runs its callback right now, wait for it to return
    pub(crate) fn remove_source(&self, token: usize) {
        self.core.remove_watch(&[token as u64], false)
    }
    // event_add (on) / event_del (off) of the loop entry `token` of one IoWatch direction. Never waits.
    pub(crate) fn set_armed(&self, token: usize, on: bool) {
        self.core.set_io_armed(token as u64, on)
    }
    // test hook (RW-31c r3/r4): with Some((d, tx)), the loop sends on tx and then sleeps d after it marked an io callback
    // running and released its lock, before it calls the closure, so a test can act inside the running window
    #[cfg(test)]
    pub(crate) fn set_io_pause_for_test(&self, pause: Option<(std::time::Duration, std::sync::mpsc::Sender<()>)>) {
        self.core.set_io_pause(pause)
    }
    // test hook (RW-31c r4): with Some((tx, gate)), the loop sends on tx at the same point as the pause and then holds the
    // closure, before it runs, until the gate is open (30 s safety bound)
    #[cfg(test)]
    pub(crate) fn set_io_hold_for_test(&self, hold: Option<(std::sync::mpsc::Sender<()>, IoGate)>) {
        self.core.set_io_hold(hold)
    }
    // test hook (BUG-98 R98c): see `LoopCore::set_start_hold`
    #[cfg(test)]
    pub(crate) fn set_start_hold_for_test(&self, hold: Option<(u64, std::sync::mpsc::Sender<()>, IoGate)>) {
        self.core.set_start_hold(hold)
    }
    #[cfg(test)]
    pub(crate) fn start_test_hook(&self, id: u64) {
        self.core.start_test_hook(id)
    }
    // test hooks (BUG-98 S3/S4): see `LoopCore::set_hold_at`
    #[cfg(test)]
    pub(crate) fn set_hold_at_for_test(&self, point: &'static str, hold: Option<(u64, std::sync::mpsc::Sender<()>, IoGate)>) {
        self.core.set_hold_at(point, hold)
    }
    #[cfg(test)]
    pub(crate) fn hold_at_test_hook(&self, point: &'static str, id: u64) {
        self.core.hold_at_hook(point, id)
    }
    // test hook: entries in the deadline queue (live and stale)
    #[cfg(test)]
    pub(crate) fn queued_for_test(&self) -> usize {
        self.core.heap_len()
    }
}
/// The owner side of a watched descriptor: a persistent read watch on `fd` whose callback runs on the base's loop
/// thread (the socket itself stays the caller's to close).
///
/// Dropping the watch removes the source; when another thread runs its callback at that moment, the drop waits for it
/// to return (never when called from the callback itself). The closure is dropped after the bridge lock is released,
/// on the dropping thread.
pub struct FdWatch {
    bridge: Arc<Bridge>,
    token: usize,
}
impl FdWatch {
    /// Watches `fd` for reads on `base`; `cb(fd)` runs on the loop thread at each turn the descriptor is readable.
    /// None when base is null, unknown or freed (Bridge::find), or fd cannot be registered.
    pub fn new(base: *mut event_base, fd: i32, cb: Box<dyn FnMut(i32) + Send>) -> Option<FdWatch> {
        let bridge = Bridge::find(base)?;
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
    // RW-31f: the READ entry (`token`) and the WRITE entry (`token_w`) of the loop
    token: usize,
    token_w: usize,
}
impl IoWatch {
    // None when base is null, unknown or freed (Bridge::find), or the loop refuses the entries
    pub(crate) fn new(base: *mut event_base, fd: i32, on_read: Box<dyn FnMut(i32) + Send>, on_write: Box<dyn FnMut(i32) + Send>) -> Option<IoWatch> {
        let bridge = Bridge::find(base)?;
        let (r, w) = bridge.core.add_io_watch(fd, on_read, on_write)?;
        Some(IoWatch { bridge, token: r as usize, token_w: w as usize })
    }
    // event_add (on) or event_del (off) of direction IO_READ or IO_WRITE; never waits
    pub(crate) fn set_armed(&self, dir: usize, on: bool) {
        let token = if dir == IO_WRITE { self.token_w } else { self.token };
        self.bridge.set_armed(token, on);
    }
    // test hook: the bridge of this watch (pause hook, registration state)
    #[cfg(test)]
    pub(crate) fn bridge_for_test(&self) -> &Arc<Bridge> {
        &self.bridge
    }
    // test hook: what epoll holds for this source now: (READ, WRITE) interest, None when not registered
    #[cfg(test)]
    pub(crate) fn registered_for_test(&self) -> Option<(bool, bool)> {
        self.bridge.core.io_registered(self.token as u64, self.token_w as u64)
    }
}
impl Drop for IoWatch {
    fn drop(&mut self) {
        // review M8 (c): the two entries are removed together
        self.bridge.core.remove_watch(&[self.token as u64, self.token_w as u64], true);
    }
}
