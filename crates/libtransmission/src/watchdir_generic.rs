use crate::*;
//@ upstream: libtransmission/watchdir-generic.cc
//| // This file Copyright © Mnemosyne LLC.
//| // It may be used under GPLv2 (SPDX: GPL-2.0-only), GPLv3 (SPDX: GPL-3.0-only),
//| // or any future license endorsed by Mnemosyne LLC.
//| // License text can be found in the licenses/ folder.
//|
//| #include <chrono>
// [no-equivalent: #include of C++ standard library]
use crate::shim::time::*;
//| #include <memory>
// [no-equivalent: #include of C++ standard library]
//| #include <string_view>
// [no-equivalent: #include of C++ standard library]
//| #include <utility>
// [no-equivalent: #include of C++ standard library]
//|
//| #define LIBTRANSMISSION_WATCHDIR_MODULE
// [no-equivalent: preprocessor directive]
//|
//| #include "libtransmission/timer.h"
use crate::timer::*;
//| #include "libtransmission/watchdir.h"
use crate::watchdir::*;
//| #include "libtransmission/watchdir-base.h"
use crate::watchdir_base::*;
use crate::watchdir_base::r#impl::*;
//|
//| namespace libtransmission
// [no-equivalent: namespace flattened]
//| {
// [no-equivalent: namespace flattened]
//| namespace
// [no-equivalent: anonymous namespace; items are private]
//| {
// [no-equivalent: anonymous namespace; items are private]
//| class GenericWatchdir final : public impl::BaseWatchdir
//| {
// [no-equivalent: access specifier]
//| public:
//|     GenericWatchdir(
//|         std::string_view dirname,
//|         Callback callback,
//|         libtransmission::TimerMaker& timer_maker,
//|         std::chrono::milliseconds rescan_interval)
//|         : BaseWatchdir{ dirname, std::move(callback), timer_maker }
//|         , rescan_timer_{ timer_maker.create() }
//|     {
impl GenericWatchdir {
    // this escapes during construction (the rescan timer captures it), so the object is boxed (D-046)
    pub fn new(
        dirname: &[u8],
        callback: Watchdir__Callback,
        timer_maker: &mut dyn TimerMaker,
        rescan_interval: milliseconds,
    ) -> Box<Self> {
        // [deviation: watchdir_generic.001]
        // [p6-fix: BUG-38] the base lives in a never-moved allocation (Leaked); the timer closure holds only a pointer to it, not to the outer box that is returned and moved
        let base = BaseWatchdir::new(dirname, callback, timer_maker);
        let base_ptr: *mut BaseWatchdir = base.as_ptr();
        let mut this = Box::new(Self {
            base,
            rescan_timer_: timer_maker.create(),
        });
//|         rescan_timer_->set_callback([this]() { scan(); });
        // [deviation: timer.002] BUG-95: the timer callback must be Send; the pointer travels as a SendPtr (a bare address)
        // INVARIANT: base_ptr is the never-moved Leaked allocation of the base; the timer holding it is a field of the object that owns that base and is dropped before it is freed.
        let base_sp = crate::shim::SendPtr::new(base_ptr);
        this.rescan_timer_.as_mut().unwrap().set_callback(Box::new(move || {
            // SAFETY: the timer is owned by the object that owns the base allocation, so base_ptr outlives every call; the callback runs on the loop thread of the base the watchdir was made with, the thread that made it (daemon main, the watchdir_test thread)
            unsafe { (*base_sp.get()).scan() }
        }));
//|         rescan_timer_->start_repeating(rescan_interval);
        this.rescan_timer_.as_mut().unwrap().start_repeating(rescan_interval);
//|         scan();
        this.base.scan();
//|     }
        this
    }
}
//|
//| private:
// [no-equivalent: access specifier]
//|     std::unique_ptr<Timer> rescan_timer_;
// [no-equivalent: field; see struct GenericWatchdir below]
//| };
#[repr(C)]
struct GenericWatchdir {
    base: Leaked<BaseWatchdir>,
    rescan_timer_: Option<Box<dyn Timer>>,
}
impl Watchdir for GenericWatchdir {
    fn dirname(&self) -> &[u8] {
        self.base.dirname()
    }
    fn base_mut(&mut self) -> &mut BaseWatchdir {
        &mut self.base
    }
}
//|
//| } // namespace
// [no-equivalent: anonymous namespace; items are private]
//|
//| std::unique_ptr<Watchdir> Watchdir::create_generic(
//|     std::string_view dirname,
//|     Callback callback,
//|     libtransmission::TimerMaker& timer_maker,
//|     std::chrono::milliseconds rescan_interval)
//| {
impl dyn Watchdir {
    pub fn create_generic(
        dirname: &[u8],
        callback: Watchdir__Callback,
        timer_maker: &mut dyn TimerMaker,
        rescan_interval: milliseconds,
    ) -> Option<Box<dyn Watchdir>> {
//|     return std::make_unique<GenericWatchdir>(dirname, std::move(callback), timer_maker, rescan_interval);
        return Some(GenericWatchdir::new(dirname, callback, timer_maker, rescan_interval));
//| }
    }
}
//|
//| #if !defined(WITH_INOTIFY) && !defined(WITH_KQUEUE) && !defined(_WIN32)
// [no-equivalent-block: inactive configuration (WITH_INOTIFY)]
//| // no native impl, so use generic
//| std::unique_ptr<Watchdir> Watchdir::create(
//|     std::string_view dirname,
//|     Callback callback,
//|     libtransmission::TimerMaker& timer_maker,
//|     struct event_base* /*evbase*/)
//| {
//|     return std::make_unique<GenericWatchdir>(dirname, std::move(callback), timer_maker, generic_rescan_interval());
//| }
//| #endif
// [no-equivalent: preprocessor directive]
//|
//| } // namespace libtransmission
// [no-equivalent: namespace flattened]
/// Owner of a heap value whose address was handed out as a raw pointer (timer closures, libevent):
/// the value stays in place for its whole life, is only reached through the pointer, and is freed in Drop.
pub(crate) struct Leaked<T>(std::ptr::NonNull<T>);
impl<T> Leaked<T> {
    pub fn new(value: T) -> Self {
        Leaked(std::ptr::NonNull::from(Box::leak(Box::new(value))))
    }
    pub fn as_ptr(&self) -> *mut T {
        self.0.as_ptr()
    }
}
impl<T> std::ops::Deref for Leaked<T> {
    type Target = T;
    fn deref(&self) -> &T {
        // SAFETY: the pointer is live until Drop
        unsafe { self.0.as_ref() }
    }
}
impl<T> std::ops::DerefMut for Leaked<T> {
    fn deref_mut(&mut self) -> &mut T {
        // SAFETY: the pointer is live until Drop and this is the owner
        unsafe { self.0.as_mut() }
    }
}
impl<T> Drop for Leaked<T> {
    fn drop(&mut self) {
        // SAFETY: the pointer came from Box::leak and is freed exactly once, here
        drop(unsafe { Box::from_raw(self.0.as_ptr()) });
    }
}
