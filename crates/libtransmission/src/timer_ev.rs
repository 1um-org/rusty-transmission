use crate::*;
use crate::shim::sys::*;
use crate::shim::time::*;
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
    // [deviation: timer_ev.003] BUG-43a (DHT-UDP-B2): returns the leaked root pointer; the owner handle (EvTimerHandle) and the libevent userdata both hold this one pointer, and the Box is rebuilt only in the handle's Drop
    pub fn new_raw(base: *mut event_base) -> *mut Self {
        let this_ptr: *mut Self = Box::into_raw(Box::new(Self {
            self_: std::ptr::null_mut(),
            interval_: milliseconds(100),
            is_repeating_: false,
            is_running_: false,
            callback_: None,
            base_: base,
            evtimer_: evhelpers::event_unique_ptr::default(),
        }));
        // SAFETY: this_ptr is the box leaked above; base_ is a live event_base supplied by the caller; this_ptr outlives the event (the event is freed by evtimer_'s deleter before the object is released); libevent contract.
        unsafe {
            let ev = event_new((*this_ptr).base_, -1, EvTimer::events((*this_ptr).is_repeating_), Some(EvTimer::onTimer), this_ptr as *mut c_void);
            // [deviation: timer_ev.001] BUG-16a (DHT-UDP-B10): a null event_new result is an allocation failure (a later event_add(NULL) would crash inside libevent)
            if ev.is_null() {
                std::alloc::handle_alloc_error(std::alloc::Layout::new::<[u8; 64]>());
            }
            (*this_ptr).evtimer_ = evhelpers::event_unique_ptr::new(ev);
            (*this_ptr).self_ = this_ptr;
        }
//|     }
        this_ptr
    }
}
// BUG-69 (test-only, no behaviour change): hook for a timer built on a null base (event_del dereferences the base there, so the owner must not run its deleter): detaches the event from the owner and returns it
#[cfg(test)]
impl EvTimer {
    pub(crate) fn take_event_for_test(&mut self) -> *mut event {
        let ev = self.evtimer_.get();
        std::mem::forget(std::mem::take(&mut self.evtimer_));
        ev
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
// SAFETY: evtimer_ holds the live event created in the constructor; libevent contract.
        let del_rc = unsafe { event_del(self.evtimer_.get()) };
        // [deviation: timer_ev.001] BUG-16a (DHT-UDP-B10): the event_del result is checked and logged
        if del_rc != 0 {
            tr_logAddError!(bformat!("EvTimer: event_del failed ({})", del_rc));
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
        // [deviation: timer_ev.001] BUG-16a (DHT-UDP-B10): an event without a base is never passed to event_add (it crashes inside libevent), and is_running_ is set only when event_add succeeds
        if self.base_.is_null() {
            tr_logAddError!(bformat!("EvTimer: the timer has no event base; not started"));
            return;
        }
        // SAFETY: evtimer_ holds the live event created in the constructor and tv outlives the call; libevent contract.
        let add_rc = unsafe { event_add(self.evtimer_.get(), &tv as *const libc::timeval as *const _) };
        if add_rc != 0 {
            tr_logAddError!(bformat!("EvTimer: event_add failed ({})", add_rc));
            return;
        }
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
impl EvTimer {
    fn events(is_repeating: bool) -> i16 {
//|         return static_cast<short>(EV_TIMEOUT | (is_repeating ? EV_PERSIST : 0));
        return (EV_TIMEOUT | (if is_repeating { EV_PERSIST } else { 0 })) as i16;
//|     }
    } }
//|
//|     void applyChanges()
//|     {
impl EvTimer {
    fn applyChanges(&mut self) {
//|         auto const old_events = event_get_events(evtimer_.get());
// SAFETY: evtimer_ holds the live event created in the constructor; libevent contract.
        let old_events = unsafe { event_get_events(self.evtimer_.get()) };
//|         auto const new_events = events(is_repeating());
        let new_events = EvTimer::events(self.is_repeating());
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
        if new_events != old_events {
//|             [[maybe_unused]] auto const val = event_assign(evtimer_.get(), base_, -1, new_events, &EvTimer::onTimer, this);
// SAFETY: evtimer_ holds the live event, base_ is the live event_base given at construction, and self outlives the event; libevent contract.
            let val = unsafe { event_assign(self.evtimer_.get(), self.base_, -1, new_events, Some(EvTimer::onTimer), self.self_ as *mut c_void) };
//|             TR_ASSERT(val == 0);
            TR_ASSERT!(val == 0);
//|         }
        }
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
impl EvTimer {
    // SAFETY: vself is the `*mut EvTimer` that event_new()/event_assign() were given, and the timer is alive while its event can fire.
    unsafe extern "C" fn onTimer(_: evutil_socket_t, _: c_short, vself: *mut c_void) {
//|         static_cast<EvTimer*>(vself)->handleTimer();
        // [deviation: timer_ev.002] BUG-16a (DHT-UDP-B1): no `&mut EvTimer` is formed across the callback; the callback may restart or reconfigure this timer through its owner
        EvTimer::handleTimer(vself as *mut EvTimer);
//|     }
    } }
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
    evtimer_: evhelpers::event_unique_ptr,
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
