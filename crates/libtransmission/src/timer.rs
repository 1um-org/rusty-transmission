use crate::*;
use crate::shim::time::*;
use std::ffi::{c_char, c_void};
//@ upstream: libtransmission/timer.h
//| // This file Copyright © Mnemosyne LLC.
//| // It may be used under GPLv2 (SPDX: GPL-2.0-only), GPLv3 (SPDX: GPL-3.0-only),
//| // or any future license endorsed by Mnemosyne LLC.
//| // License text can be found in the licenses/ folder.
//|
//| #pragma once
// [no-equivalent: include guard]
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
//| namespace libtransmission
// [no-equivalent: namespace flattened]
//| {
// [no-equivalent: namespace flattened]
//|
//| class Timer
//| {
//| public:
// [no-equivalent: access specifier]
//|     Timer() = default;
// [no-equivalent: abstract interface; no data members to construct]
//|     virtual ~Timer() = default;
// [no-equivalent: destructor is implicit]
//|
//|     Timer(Timer&&) = delete;
// [no-equivalent: deleted special member]
//|     Timer(Timer const&) = delete;
// [no-equivalent: deleted special member]
//|     Timer& operator=(Timer&&) = delete;
// [no-equivalent: deleted special member]
//|     Timer& operator=(Timer const&) = delete;
// [no-equivalent: deleted special member]
//|
//|     virtual void stop() = 0;
// [no-equivalent: pure virtual declaration; see trait Timer below]
//|     virtual void set_callback(std::function<void()> callback) = 0;
// [no-equivalent: pure virtual declaration; see trait Timer below]
//|     virtual void set_repeating(bool repeating = true) = 0;
// [no-equivalent: pure virtual declaration; see trait Timer below]
//|     virtual void set_interval(std::chrono::milliseconds) = 0;
// [no-equivalent: pure virtual declaration; see trait Timer below]
//|     virtual void start() = 0;
// [no-equivalent: pure virtual declaration; see trait Timer below]
//|
//|     [[nodiscard]] virtual std::chrono::milliseconds interval() const noexcept = 0;
// [no-equivalent: pure virtual declaration; see trait Timer below]
//|     [[nodiscard]] virtual bool is_repeating() const noexcept = 0;
// [no-equivalent: pure virtual declaration; see trait Timer below]
//|
//|     void start(std::chrono::milliseconds msec)
//|     {
//|         set_interval(msec);
// [no-equivalent: body emitted in trait Timer at class end]
//|         start();
// [no-equivalent: body emitted in trait Timer at class end]
//|     }
//|
//|     void start_repeating(std::chrono::milliseconds msec)
//|     {
//|         set_repeating();
// [no-equivalent: body emitted in trait Timer at class end]
//|         start(msec);
// [no-equivalent: body emitted in trait Timer at class end]
//|     }
//|
//|     void start_single_shot(std::chrono::milliseconds msec)
//|     {
//|         set_repeating(false);
// [no-equivalent: body emitted in trait Timer at class end]
//|         start(msec);
// [no-equivalent: body emitted in trait Timer at class end]
//|     }
//|
//|     using CStyleCallback = void (*)(void* user_data);
pub type Timer__CStyleCallback = Option<fn(*mut c_void)>;
//|     void set_callback(CStyleCallback callback, void* user_data)
//|     {
//|         set_callback([user_data, callback]() { callback(user_data); });
// [no-equivalent: body emitted in trait Timer at class end]
//|     }
//| };
pub trait Timer {
    fn stop(&mut self);
    /// The callback runs on the loop thread of the timer's base, so it must be `Send` (BUG-95). `Send` is necessary, not
    /// sufficient (BUG-98).
    ///
    /// A non-`Send` capture does not compile:
    ///
    /// ```compile_fail,E0277
    /// fn f(t: &mut dyn libtransmission::timer::Timer) {
    ///     let rc = std::rc::Rc::new(0);
    ///     t.set_callback(Box::new(move || { let _ = &rc; }));
    /// }
    /// ```
    ///
    /// The same body with a `Send` capture compiles:
    ///
    /// ```
    /// fn f(t: &mut dyn libtransmission::timer::Timer) {
    ///     let arc = std::sync::Arc::new(0);
    ///     t.set_callback(Box::new(move || { let _ = &arc; }));
    /// }
    /// ```
    // [deviation: timer.002] BUG-95: `Send` bound (upstream's std::function has none)
    fn set_callback(&mut self, callback: Box<dyn FnMut() + Send>);
    fn set_repeating(&mut self, repeating: bool);
    fn set_interval(&mut self, _: milliseconds);
    fn start(&mut self);
    fn interval(&self) -> milliseconds;
    fn is_repeating(&self) -> bool;
    fn start__2(&mut self, msec: milliseconds) {
        self.set_interval(msec);
        self.start();
    }
    fn start_repeating(&mut self, msec: milliseconds) {
        self.set_repeating(true);
        self.start__2(msec);
    }
    fn start_single_shot(&mut self, msec: milliseconds) {
        self.set_repeating(false);
        self.start__2(msec);
    }
    // [deviation: timer.002] BUG-95: `user_data` crosses to the loop thread as a `SendPtr`; the pointee is the business of the `fn` the caller passes (no caller in the tree)
    fn set_callback__2(&mut self, callback: Timer__CStyleCallback, user_data: *mut c_void) {
        let user_data = crate::shim::SendPtr::new(user_data);
        self.set_callback(Box::new(move || {
            (callback.unwrap())(user_data.get());
        }));
    }
}
//|
//| class TimerMaker
//| {
//| public:
// [no-equivalent: access specifier]
//|     virtual ~TimerMaker() = default;
// [no-equivalent: destructor is implicit]
//|     [[nodiscard]] virtual std::unique_ptr<Timer> create() = 0;
// [no-equivalent: pure virtual declaration; see trait TimerMaker below]
//|
//|     [[nodiscard]] std::unique_ptr<Timer> create(std::function<void()> callback)
//|     {
//|         auto timer = create();
// [no-equivalent: body emitted in trait TimerMaker at class end]
//|         timer->set_callback(std::move(callback));
// [no-equivalent: body emitted in trait TimerMaker at class end]
//|         return timer;
// [no-equivalent: body emitted in trait TimerMaker at class end]
//|     }
//|
//|     [[nodiscard]] std::unique_ptr<Timer> create(Timer::CStyleCallback callback, void* user_data)
//|     {
//|         auto timer = create();
// [no-equivalent: body emitted in trait TimerMaker at class end]
//|         timer->set_callback(callback, user_data);
// [no-equivalent: body emitted in trait TimerMaker at class end]
//|         return timer;
// [no-equivalent: body emitted in trait TimerMaker at class end]
//|     }
//| };
pub trait TimerMaker {
    // [deviation: timer.001] RW-19 S5 (RW-17b): create takes `&self` (upstream non-const): no maker mutates state on create, so mediators hand out `&dyn TimerMaker`
    fn create(&self) -> Option<Box<dyn Timer>>;
    // [deviation: timer.002] BUG-95: `Send` bound on the callback
    fn create__2(&self, callback: Box<dyn FnMut() + Send>) -> Option<Box<dyn Timer>> {
        let mut timer = self.create();
        timer.as_mut().unwrap().set_callback(callback);
        return timer;
    }
    fn create__3(&self, callback: Timer__CStyleCallback, user_data: *mut c_void) -> Option<Box<dyn Timer>> {
        let mut timer = self.create();
        timer.as_mut().unwrap().set_callback__2(callback, user_data);
        return timer;
    }
}
//|
//| } // namespace libtransmission
// [no-equivalent: namespace flattened]
// [no-equivalent: namespace flattened]
