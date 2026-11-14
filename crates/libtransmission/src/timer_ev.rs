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
    pub fn new(base: *mut event_base) -> Box<Self> {
        // [gap: this escapes in constructor]
        let mut this = Box::new(Self {
            interval_: milliseconds(100),
            is_repeating_: false,
            is_running_: false,
            callback_: None,
            base_: base,
            evtimer_: evhelpers::event_unique_ptr::new(std::ptr::null_mut()),
        });
        // this is boxed, so its address is stable; this_ptr stands for upstream's this.
        let this_ptr: *mut Self = &mut *this;
        // SAFETY: base_ is a live event_base supplied by the caller; this_ptr outlives the event (the event is freed by evtimer_'s deleter before the object is released); libevent contract.
        this.evtimer_ = evhelpers::event_unique_ptr::new(unsafe {
            event_new(this.base_, -1, EvTimer::events(this.is_repeating_), Some(EvTimer::onTimer), this_ptr as *mut c_void)
        });
//|     }
        this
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
        unsafe { event_del(self.evtimer_.get()) };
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
// SAFETY: timeval is a plain C struct for which all-zero is a valid value.
        let mut tv: libc::timeval = unsafe { std::mem::zeroed() };
//|         tv.tv_sec = secs.count();
        tv.tv_sec = secs.count() as libc::time_t;
//|         tv.tv_usec = static_cast<decltype(tv.tv_usec)>(duration_cast<microseconds>(interval_ - secs).count());
        tv.tv_usec = duration_cast::<microseconds>(self.interval_ - milliseconds::from(secs)).count() as libc::suseconds_t;
//|         evtimer_add(evtimer_.get(), &tv);
        // [gap: libevent macro evtimer_add(ev, tv) is event_add(ev, tv); the sys crate exposes only the function]
        // SAFETY: evtimer_ holds the live event created in the constructor and tv outlives the call; libevent contract.
        unsafe { event_add(self.evtimer_.get(), &tv as *const libc::timeval as *const _) };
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
            let val = unsafe { event_assign(self.evtimer_.get(), self.base_, -1, new_events, Some(EvTimer::onTimer), self as *mut Self as *mut c_void) };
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
    pub unsafe extern "C" fn onTimer(_: evutil_socket_t, _: c_short, vself: *mut c_void) {
//|         static_cast<EvTimer*>(vself)->handleTimer();
        (*(vself as *mut EvTimer)).handleTimer();
//|     }
    } }
//|
//|     void handleTimer()
//|     {
impl EvTimer {
    pub fn handleTimer(&mut self) {
//|         is_running_ = is_repeating_;
        self.is_running_ = self.is_repeating_;
//|
//|         TR_ASSERT(callback_);
        TR_ASSERT!(self.callback_.is_some());
//|         callback_();
        (self.callback_.as_mut().unwrap())();
//|     }
    } }
//|
//|     [[nodiscard]] constexpr bool isRunning() const noexcept
//|     {
impl EvTimer {
    pub fn isRunning(&self) -> bool {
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
    interval_: milliseconds,
    is_repeating_: bool,
    is_running_: bool,
    callback_: Option<Box<dyn FnMut()>>,
    base_: *mut event_base,
    evtimer_: evhelpers::event_unique_ptr,
}
impl Timer for EvTimer {
    fn stop(&mut self) {
        EvTimer::stop(self)
    }
    fn start(&mut self) {
        EvTimer::start(self)
    }
    fn set_callback(&mut self, callback: Box<dyn FnMut()>) {
        EvTimer::set_callback(self, callback)
    }
    fn interval(&self) -> milliseconds {
        EvTimer::interval(self)
    }
    fn set_interval(&mut self, interval: milliseconds) {
        EvTimer::set_interval(self, interval)
    }
    fn is_repeating(&self) -> bool {
        EvTimer::is_repeating(self)
    }
    fn set_repeating(&mut self, repeating: bool) {
        EvTimer::set_repeating(self, repeating)
    }
}
//|
//| std::unique_ptr<Timer> EvTimerMaker::create()
//| {
impl EvTimerMaker {
    pub fn create(&mut self) -> Option<Box<dyn Timer>> {
//|     return std::make_unique<EvTimer>(event_base_);
        return Some(EvTimer::new(self.event_base_) as Box<dyn Timer>);
//| }
    } }
//|
//| } // namespace libtransmission
// [no-equivalent: namespace flattened]
