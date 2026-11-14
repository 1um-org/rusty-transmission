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
        let base = BaseWatchdir::new(dirname, callback, timer_maker);
        let this_ptr: *mut Self = Box::into_raw(Box::new(Self {
            base,
            rescan_timer_: timer_maker.create(),
        }));
//|         rescan_timer_->set_callback([this]() { scan(); });
        // SAFETY: this_ptr is the box leaked above, and the rescan timer it is set on is owned by that object
        unsafe {
            (*this_ptr).rescan_timer_.as_mut().unwrap().set_callback(Box::new(move || {
                // SAFETY: the timer is owned by the object this_ptr points to, so the object outlives every call
                unsafe { (*this_ptr).base.scan() }
            }));
        }
//|         rescan_timer_->start_repeating(rescan_interval);
        // SAFETY: the rescan timer is present, set just above
        unsafe { (*this_ptr).rescan_timer_.as_mut().unwrap().start_repeating(rescan_interval) };
//|         scan();
        // SAFETY: this_ptr is the leaked box above, still valid
        unsafe { (*this_ptr).base.scan() };
//|     }
        // SAFETY: this_ptr was leaked above and is reclaimed exactly once, here, as the returned box
        unsafe { Box::from_raw(this_ptr) }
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
    base: Box<BaseWatchdir>,
    rescan_timer_: Option<Box<dyn Timer>>,
}
impl Watchdir for GenericWatchdir {
    fn dirname(&self) -> &[u8] {
        self.base.dirname()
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
// [no-equivalent-block: inactive configuration (WITH_INOTIFY)]
//| std::unique_ptr<Watchdir> Watchdir::create(
// [no-equivalent-block: inactive configuration (WITH_INOTIFY)]
//|     std::string_view dirname,
// [no-equivalent-block: inactive configuration (WITH_INOTIFY)]
//|     Callback callback,
// [no-equivalent-block: inactive configuration (WITH_INOTIFY)]
//|     libtransmission::TimerMaker& timer_maker,
// [no-equivalent-block: inactive configuration (WITH_INOTIFY)]
//|     struct event_base* /*evbase*/)
// [no-equivalent-block: inactive configuration (WITH_INOTIFY)]
//| {
// [no-equivalent-block: inactive configuration (WITH_INOTIFY)]
//|     return std::make_unique<GenericWatchdir>(dirname, std::move(callback), timer_maker, generic_rescan_interval());
// [no-equivalent-block: inactive configuration (WITH_INOTIFY)]
//| }
// [no-equivalent-block: inactive configuration (WITH_INOTIFY)]
//| #endif
// [no-equivalent: preprocessor directive]
//|
//| } // namespace libtransmission
// [no-equivalent: namespace flattened]
