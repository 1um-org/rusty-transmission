use crate::*;
use std::collections::{BTreeMap, BTreeSet};
//@ upstream: libtransmission/watchdir-base.h
//| // This file Copyright © Mnemosyne LLC.
//| // It may be used under GPLv2 (SPDX: GPL-2.0-only), GPLv3 (SPDX: GPL-3.0-only),
//| // or any future license endorsed by Mnemosyne LLC.
//| // License text can be found in the licenses/ folder.
//|
//| #ifndef LIBTRANSMISSION_WATCHDIR_MODULE
// [no-equivalent: include restriction]
//| #error only the wathcdir module should #include this header.
// [no-equivalent: include restriction]
//| #endif
// [no-equivalent: include restriction]
//|
//| #pragma once
// [no-equivalent: include guard]
//|
//| #include <algorithm>
// [no-equivalent: #include of C++ standard library]
//| #include <chrono>
// [no-equivalent: #include of C++ standard library]
use crate::shim::time::*;
//| #include <cstddef> // for size_t
// [no-equivalent: #include of C++ standard library]
//| #include <map>
// [no-equivalent: #include of C++ standard library]
//| #include <memory>
// [no-equivalent: #include of C++ standard library]
//| #include <optional>
// [no-equivalent: #include of C++ standard library]
//| #include <set>
// [no-equivalent: #include of C++ standard library]
//| #include <string>
// [no-equivalent: #include of C++ standard library]
//| #include <string_view>
// [no-equivalent: #include of C++ standard library]
//| #include <utility>
// [no-equivalent: #include of C++ standard library]
//|
//| #include "libtransmission/timer.h"
use crate::timer::*;
//| #include "libtransmission/watchdir.h"
use crate::watchdir::*;
use crate::watchdir_generic::Leaked;
//|
//| namespace libtransmission::impl
// [no-equivalent: namespace flattened]
//| {
pub mod r#impl {
use super::*;
//| // base class for concrete tr_watchdirs
//| class BaseWatchdir : public Watchdir
//| {
//| public:
// [no-equivalent: access specifier]
//|     BaseWatchdir(std::string_view dirname, Callback callback, TimerMaker& timer_maker)
// [no-equivalent: declaration of constructor head; see fn new below]
//|         : dirname_{ dirname }
// [no-equivalent: constructor initialiser; see fn new below]
//|         , callback_{ std::move(callback) }
// [no-equivalent: constructor initialiser; see fn new below]
//|         , retry_timer_{ timer_maker.create() }
// [no-equivalent: constructor initialiser; see fn new below]
//|     {
impl BaseWatchdir {
    // this escapes during construction (the retry timer captures it), so the object is boxed (D-046)
    // [deviation: watchdir_base.004] [p6-fix: BUG-38] the allocation is leaked into a NonNull and owned by `Leaked`, never re-boxed before Drop (DISKIO-B14)
    pub fn new(dirname: &[u8], callback: Watchdir__Callback, timer_maker: &mut dyn TimerMaker) -> Leaked<Self> {
        let mut this = Leaked::new(Self {
            dirname_: dirname.to_vec(),
            callback_: callback,
            retry_timer_: timer_maker.create(),
            pending_: BTreeMap::new(),
            handled_: BTreeSet::new(),
            retry_duration_: milliseconds::from(seconds(5)),
            timeout_duration_: seconds(15),
        });
        let this_ptr: *mut Self = this.as_ptr();
//|         retry_timer_->set_callback([this]() { onRetryTimer(); });
        // [deviation: timer.002] BUG-95: the timer callback must be Send; the pointer travels as a SendPtr (a bare address)
        // INVARIANT: this_ptr is the never-moved Leaked allocation; the timer holding it is a field of the same object and is dropped before it is freed.
        let this_sp = crate::shim::SendPtr::new(this_ptr);
        this.retry_timer_.as_mut().unwrap().set_callback(Box::new(move || {
            // SAFETY: the timer is owned by the object this_ptr points to (never moved), so the object outlives every call; the callback runs on the loop thread of the base the watchdir was made with, the thread that made it (daemon main, the watchdir_test thread)
            unsafe { (*this_sp.get()).onRetryTimer() }
        }));
//|     }
        this
    }
}
//|
//|     ~BaseWatchdir() override = default;
// [no-equivalent: destructor is implicit]
//|
//|     BaseWatchdir(BaseWatchdir&&) = delete;
// [no-equivalent: deleted special member]
//|     BaseWatchdir(BaseWatchdir const&) = delete;
// [no-equivalent: deleted special member]
//|     BaseWatchdir& operator=(BaseWatchdir&&) = delete;
// [no-equivalent: deleted special member]
//|     BaseWatchdir& operator=(BaseWatchdir const&) = delete;
// [no-equivalent: deleted special member]
//|
//|     [[nodiscard]] std::string_view dirname() const noexcept override
//|     {
impl BaseWatchdir {
    pub fn dirname(&self) -> &[u8] {
//|         return dirname_;
        self.dirname_.as_slice()
//|     }
    }
}
//|
//|     [[nodiscard]] constexpr auto timeoutDuration() const noexcept
//|     {
impl BaseWatchdir {
    pub fn timeoutDuration(&self) -> seconds {
//|         return timeout_duration_;
        self.timeout_duration_
//|     }
    }
}
//|
//|     constexpr void setTimeoutDuration(std::chrono::seconds timeout_duration) noexcept
//|     {
impl BaseWatchdir {
    pub fn setTimeoutDuration(&mut self, timeout_duration: seconds) {
//|         timeout_duration_ = timeout_duration;
        self.timeout_duration_ = timeout_duration;
//|     }
    }
}
//|
//|     [[nodiscard]] constexpr auto retryDuration() const noexcept
//|     {
impl BaseWatchdir {
    pub fn retryDuration(&self) -> milliseconds {
//|         return retry_duration_;
        self.retry_duration_
//|     }
    }
}
//|
//|     void setRetryDuration(std::chrono::milliseconds retry_duration) noexcept
//|     {
impl BaseWatchdir {
    pub fn setRetryDuration(&mut self, retry_duration: milliseconds) {
//|         retry_duration_ = retry_duration;
        self.retry_duration_ = retry_duration;
//|
//|         for (auto& [basename, info] : pending_)
//|         {
        for (basename, info) in self.pending_.iter_mut() {
//|             setNextKickTime(info);
            // [deviation: watchdir_base.001]
            BaseWatchdir::setNextKickTime(info, self.retry_duration_);
//|         }
        }
//|     }
    }
}
//|
//| protected:
// [no-equivalent: access specifier]
//|     void scan();
// [no-equivalent: member; definition in watchdir.cc]
//|     void processFile(std::string_view basename);
// [no-equivalent: member; definition in watchdir.cc]
//|
//| private:
// [no-equivalent: access specifier]
//|     using Timestamp = std::chrono::time_point<std::chrono::steady_clock>;
pub(crate) type BaseWatchdir__Timestamp = time_point<steady_clock>;
//|
//|     struct Pending
//|     {
//|         size_t strikes = 0U;
// [no-equivalent: field; see struct BaseWatchdir__Pending below]
//|         Timestamp first_kick_at;
// [no-equivalent: field; see struct BaseWatchdir__Pending below]
//|         Timestamp last_kick_at;
// [no-equivalent: field; see struct BaseWatchdir__Pending below]
//|         Timestamp next_kick_at;
// [no-equivalent: field; see struct BaseWatchdir__Pending below]
//|     };
#[derive(Clone, Copy, Default)]
pub(crate) struct BaseWatchdir__Pending {
    pub strikes: usize,
    pub first_kick_at: BaseWatchdir__Timestamp,
    pub last_kick_at: BaseWatchdir__Timestamp,
    pub next_kick_at: BaseWatchdir__Timestamp,
}
impl BaseWatchdir__Pending {
    // C++ default-constructs Pending (watchdir.cc:78 try_emplace); all fields take their default values
    pub(crate) fn new() -> Self {
        Self::default()
    }
}
//|
//|     void setNextKickTime(Pending& item)
//|     {
//|         item.next_kick_at = item.last_kick_at + retry_duration_;
//|     }
impl BaseWatchdir {
    // [deviation: watchdir_base.001] retry duration passed in, so the loop in setRetryDuration does not borrow self twice
    pub(crate) fn setNextKickTime(item: &mut BaseWatchdir__Pending, retry_duration: milliseconds) {
        item.next_kick_at = item.last_kick_at + retry_duration;
    }
}
//|
//|     [[nodiscard]] auto nextKickTime() const
//|     {
impl BaseWatchdir {
    pub(crate) fn nextKickTime(&self) -> Option<BaseWatchdir__Timestamp> {
//|         auto next_time = std::optional<Timestamp>{};
        let mut next_time: Option<BaseWatchdir__Timestamp> = None;
//|
//|         for (auto const& [name, info] : pending_)
//|         {
        for (name, info) in self.pending_.iter() {
//|             if (!next_time || info.next_kick_at < *next_time)
//|             {
            if next_time.is_none() || info.next_kick_at < *next_time.as_ref().unwrap() {
//|                 next_time = info.next_kick_at;
                next_time = Some(info.next_kick_at);
//|             }
            }
//|         }
        }
//|
//|         return next_time;
        return next_time;
//|     }
    }
}
//|
//|     void restartTimerIfPending()
//|     {
impl BaseWatchdir {
    pub(crate) fn restartTimerIfPending(&mut self) {
//|         if (auto next_kick_time = nextKickTime(); next_kick_time)
//|         {
        {
            let next_kick_time = self.nextKickTime();
            if next_kick_time.is_some() {
//|             using namespace std::chrono;
// [no-equivalent: using-directive]
//|             auto const now = steady_clock::now();
                let now = steady_clock::now();
//|             auto duration = duration_cast<milliseconds>(*next_kick_time - now);
                let duration = duration_cast::<milliseconds>(*next_kick_time.as_ref().unwrap() - now);
//|             retry_timer_->start_single_shot(duration);
                self.retry_timer_.as_mut().unwrap().start_single_shot(duration);
//|         }
            }
        }
//|     }
    }
}
//|
//|     void onRetryTimer()
//|     {
impl BaseWatchdir {
    pub(crate) fn onRetryTimer(&mut self) {
//|         using namespace std::chrono;
// [no-equivalent: using-directive]
//|         auto const now = steady_clock::now();
        let now = steady_clock::now();
//|
//|         auto tmp = decltype(pending_){};
        let mut tmp: BTreeMap<Vec<u8>, BaseWatchdir__Pending> = BTreeMap::new();
//|         std::swap(tmp, pending_);
        std::mem::swap(&mut tmp, &mut self.pending_);
//|         for (auto const& [basename, info] : tmp)
//|         {
        for (basename, info) in tmp.iter() {
//|             if (info.next_kick_at <= now)
//|             {
            if info.next_kick_at <= now {
//|                 processFile(basename);
                self.processFile(basename);
//|             }
            } else {
//|             else
//|             {
//|                 pending_.try_emplace(basename, info);
                match self.pending_.entry(basename.clone()) {
                    std::collections::btree_map::Entry::Vacant(e) => {
                        e.insert(*info);
                    }
                    std::collections::btree_map::Entry::Occupied(_) => {}
                }
//|             }
            }
//|         }
        }
//|
//|         restartTimerIfPending();
        self.restartTimerIfPending();
//|     }
    }
}
//|
//|     std::string const dirname_;
// [no-equivalent: field; see struct BaseWatchdir below]
//|     Callback const callback_;
// [no-equivalent: field; see struct BaseWatchdir below]
//|     std::unique_ptr<Timer> const retry_timer_;
// [no-equivalent: field; see struct BaseWatchdir below]
//|
//|     std::map<std::string, Pending, std::less<>> pending_;
// [no-equivalent: field; see struct BaseWatchdir below]
//|     std::set<std::string, std::less<>> handled_;
// [no-equivalent: field; see struct BaseWatchdir below]
//|     std::chrono::milliseconds retry_duration_ = std::chrono::seconds{ 5 };
// [no-equivalent: field; see struct BaseWatchdir below]
//|     std::chrono::seconds timeout_duration_ = std::chrono::seconds{ 15 };
// [no-equivalent: field; see struct BaseWatchdir below]
//| };
// [deviation: watchdir_base.003]
#[repr(C)]
pub struct BaseWatchdir {
    pub(crate) dirname_: Vec<u8>,
    pub(crate) callback_: Watchdir__Callback,
    pub(crate) retry_timer_: Option<Box<dyn Timer>>,
    pub(crate) pending_: BTreeMap<Vec<u8>, BaseWatchdir__Pending>,
    pub(crate) handled_: BTreeSet<Vec<u8>>,
    pub(crate) retry_duration_: milliseconds,
    pub(crate) timeout_duration_: seconds,
}
impl Watchdir for BaseWatchdir {
    fn dirname(&self) -> &[u8] {
        BaseWatchdir::dirname(self)
    }
    fn base_mut(&mut self) -> &mut BaseWatchdir {
        self
    }
}
//|
//| } // namespace libtransmission::impl
// [no-equivalent: namespace flattened]
}
