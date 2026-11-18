use crate::*;
//@ upstream: libtransmission/watchdir.h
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
use crate::shim::time::*;
//| #include <functional>
// [no-equivalent: #include of C++ standard library]
//| #include <memory>
// [no-equivalent: #include of C++ standard library]
//| #include <string_view>
// [no-equivalent: #include of C++ standard library]
//|
//| struct event_base;
// [no-equivalent: forward declaration]
//|
//| namespace libtransmission
// [no-equivalent: namespace flattened]
//| {
// [no-equivalent: namespace flattened]
//|
//| class TimerMaker;
// [no-equivalent: forward declaration]
//|
//| class Watchdir
//| {
//| public:
// [no-equivalent: access specifier]
//|     enum class Action : uint8_t
//|     {
//|         Done,
impl Watchdir__Action {
    pub const Done: Watchdir__Action = Watchdir__Action(0);
}
//|         Retry
impl Watchdir__Action {
    pub const Retry: Watchdir__Action = Watchdir__Action(Watchdir__Action::Done.0 + 1);
}
//|     };
#[repr(transparent)]
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Debug, Default)]
pub struct Watchdir__Action(pub u8);
//|
//|     using Callback = std::function<Action(std::string_view dirname, std::string_view basename)>;
pub type Watchdir__Callback = Box<dyn FnMut(&[u8], &[u8]) -> Watchdir__Action>;
//|
//|     Watchdir() = default;
// [no-equivalent: abstract interface; no data members to construct]
//|     virtual ~Watchdir() = default;
// [no-equivalent: destructor is implicit]
//|     Watchdir(Watchdir&&) = delete;
// [no-equivalent: deleted special member]
//|     Watchdir(Watchdir const&) = delete;
// [no-equivalent: deleted special member]
//|     Watchdir& operator=(Watchdir&&) = delete;
// [no-equivalent: deleted special member]
//|     Watchdir& operator=(Watchdir const&) = delete;
// [no-equivalent: deleted special member]
//|
//|     [[nodiscard]] virtual std::string_view dirname() const noexcept = 0;
// [no-equivalent: pure virtual declaration; see trait Watchdir below]
//|
//|     [[nodiscard]] static auto generic_rescan_interval() noexcept
//|     {
impl dyn Watchdir {
    pub fn generic_rescan_interval() -> milliseconds {
//|         return generic_rescan_interval_;
        return milliseconds(Watchdir__generic_rescan_interval_.load(std::sync::atomic::Ordering::Relaxed));
//|     }
} }
//|
//|     static void set_generic_rescan_interval(std::chrono::milliseconds interval) noexcept
//|     {
impl dyn Watchdir {
    pub fn set_generic_rescan_interval(interval: milliseconds) {
//|         generic_rescan_interval_ = interval;
        Watchdir__generic_rescan_interval_.store(interval.count(), std::sync::atomic::Ordering::Relaxed);
//|     }
    } }
//|
//|     [[nodiscard]] static std::unique_ptr<Watchdir> create(
//|         std::string_view dirname,
//|         Callback callback,
//|         libtransmission::TimerMaker& timer_maker,
//|         struct event_base* evbase);
// [no-equivalent: static member; definition in watchdir-inotify.cc]
//|
//|     [[nodiscard]] static std::unique_ptr<Watchdir> create_generic(
//|         std::string_view dirname,
//|         Callback callback,
//|         libtransmission::TimerMaker& timer_maker,
//|         std::chrono::milliseconds rescan_interval = generic_rescan_interval_);
// [no-equivalent: static member; definition in watchdir-generic.cc]
//|
//| private:
// [no-equivalent: access specifier]
//|     // NOLINTNEXTLINE(readability-identifier-naming)
//|     static inline auto generic_rescan_interval_ = std::chrono::milliseconds{ 1000 };
static Watchdir__generic_rescan_interval_: std::sync::atomic::AtomicI64 = std::sync::atomic::AtomicI64::new(1000);
//| };
pub trait Watchdir {
    fn dirname(&self) -> &[u8];
    // [deviation: watchdir.006] [p6-fix: BUG-38] stands in for dynamic_cast<impl::BaseWatchdir*>: every implementation has a BaseWatchdir
    fn base_mut(&mut self) -> &mut BaseWatchdir;
}
//|
//| } // namespace libtransmission
// [no-equivalent: namespace flattened]

//@ upstream: libtransmission/watchdir.cc
//| // This file Copyright © Mnemosyne LLC.
//| // It may be used under GPLv2 (SPDX: GPL-2.0-only), GPLv3 (SPDX: GPL-3.0-only),
//| // or any future license endorsed by Mnemosyne LLC.
//| // License text can be found in the licenses/ folder.
//|
//| #include <chrono>
// [no-equivalent: #include of C++ standard library]
//| #include <string>
// [no-equivalent: #include of C++ standard library]
//| #include <string_view>
// [no-equivalent: #include of C++ standard library]
//|
//| #include <fmt/format.h>
// [no-equivalent: replaced library fmt]
use crate::shim::*;
//|
//| #define LIBTRANSMISSION_WATCHDIR_MODULE
// [no-equivalent: preprocessor directive]
//|
//| #include "libtransmission/error-types.h"
use crate::error_types::*;
//| #include "libtransmission/error.h"
use crate::error::*;
//| #include "libtransmission/file.h"
use crate::file::*;
//| #include "libtransmission/log.h"
use crate::log::*;
//| #include "libtransmission/tr-strbuf.h"
use crate::tr_strbuf::*;
//| #include "libtransmission/utils.h" // for _()
use crate::utils::*;
//| #include "libtransmission/watchdir-base.h"
use crate::watchdir_base::r#impl::*;
//|
//| using namespace std::literals;
// [no-equivalent: using-directive]
//|
//| namespace libtransmission
// [no-equivalent: namespace flattened]
//| {
// [no-equivalent: namespace flattened]
//| namespace
// [no-equivalent: anonymous namespace; items are private]
//| {
// [no-equivalent: anonymous namespace; items are private]
//|
//| [[nodiscard]] constexpr std::string_view actionToString(Watchdir::Action action)
//| {
fn actionToString(action: Watchdir__Action) -> &'static [u8] {
//|     switch (action)
//|     {
match action {
//|     case Watchdir::Action::Retry:
Watchdir__Action::Retry => {
//|         return "retry";
        return b"retry";
    }
//|
//|     case Watchdir::Action::Done:
Watchdir__Action::Done => {
//|         return "done";
        return b"done";
    }
//|     }
    _ => {}
}
//|
//|     return "???";
    return b"???";
//| }
}
//|
//| [[nodiscard]] bool isRegularFile(std::string_view dir, std::string_view name)
//| {
fn isRegularFile(dir: &[u8], name: &[u8]) -> bool {
//|     auto const path = tr_pathbuf{ dir, '/', name };
    let path = tr_pathbuf::new__2((&dir, &b'/', &name));
//|
//|     auto error = tr_error{};
    let mut error = tr_error::new();
//|     auto const info = tr_sys_path_get_info(path, 0, &error);
    let info = tr_sys_path_get_info(path.as_ref(), 0, Some(&mut error));
//|     if (error && !tr_error_is_enoent(error.code()))
//|     {
    if error.operator_bool() && !tr_error_is_enoent(error.code()) {
//|         tr_logAddWarn(
//|             fmt::format(
//|                 fmt::runtime(_("Skipping '{path}': {error} ({error_code})")),
//|                 fmt::arg("path", path),
//|                 fmt::arg("error", error.message()),
//|                 fmt::arg("error_code", error.code())));
        // [deviation: watchdir.001]
        tr_logAddWarn!(shim::fmt_runtime(
            __!(b"Skipping '{path}': {error} ({error_code})"),
            &[
                ("path", &B(path.as_ref()) as &dyn std::fmt::Display),
                ("error", &B(error.message()) as &dyn std::fmt::Display),
                ("error_code", &error.code() as &dyn std::fmt::Display),
            ]
        ));
//|     }
    }
//|
//|     return info && info->isFile();
    return info.is_some() && info.as_ref().unwrap().isFile();
//| }
}
//|
//| } // namespace
// [no-equivalent: anonymous namespace; items are private]
//|
//| namespace impl
//| {
pub mod r#impl {
    use super::*;
//|
//| void BaseWatchdir::processFile(std::string_view basename)
//| {
impl BaseWatchdir {
    pub(crate) fn processFile(&mut self, basename: &[u8]) {
//|     if (!isRegularFile(dirname_, basename) || handled_.count(basename) != 0)
//|     {
        if !isRegularFile(&self.dirname_, basename) || self.handled_.contains(basename) {
//|         return;
            return;
//|     }
        }
//|
//|     auto const action = callback_(dirname_, basename);
        let action = (self.callback_)(&self.dirname_, basename);
//|     tr_logAddDebug(fmt::format("Callback decided to {:s} file '{:s}'", actionToString(action), basename));
        // [deviation: watchdir.002]
        tr_logAddDebug!(bformat!("Callback decided to {} file '{}'", B(actionToString(action)), B(basename)));
//|     if (action == Action::Retry)
//|     {
        if action == Watchdir__Action::Retry {
//|         auto const [iter, added] = pending_.try_emplace(std::string{ basename });
            // [deviation: watchdir.003]
            let (iter, added) = match self.pending_.entry(basename.to_vec()) {
                std::collections::btree_map::Entry::Vacant(e) => (e.insert(BaseWatchdir__Pending::new()) as *mut BaseWatchdir__Pending, true),
                std::collections::btree_map::Entry::Occupied(e) => (e.into_mut() as *mut BaseWatchdir__Pending, false),
            };
//|
//|         auto const now = std::chrono::steady_clock::now();
            let now = steady_clock::now();
//|         auto& info = iter->second;
            // SAFETY: iter points into self.pending_, which is neither resized nor erased while info is in use (erase happens after its last use); the raw pointer only avoids overlapping borrows of self.
            let info = unsafe { &mut *iter };
//|         ++info.strikes;
            info.strikes = info.strikes.wrapping_add(1);
//|         info.last_kick_at = now;
            info.last_kick_at = now;
//|
//|         if (info.first_kick_at == Timestamp{})
//|         {
            if info.first_kick_at == BaseWatchdir__Timestamp::default() {
//|             info.first_kick_at = now;
                info.first_kick_at = now;
//|         }
            }
//|
//|         if (now - info.first_kick_at > timeoutDuration())
//|         {
            if now - info.first_kick_at > self.timeoutDuration() {
//|             tr_logAddWarn(fmt::format(fmt::runtime(_("Couldn't add torrent file '{path}'")), fmt::arg("path", basename)));
                // [deviation: watchdir.004]
                tr_logAddWarn!(shim::fmt_runtime(__!(b"Couldn't add torrent file '{path}'"), &[("path", &B(basename) as &dyn std::fmt::Display)]));
//|             pending_.erase(iter);
                self.pending_.remove(basename);
//|         }
            }
//|         else
//|         {
            else {
//|             setNextKickTime(info);
                Self::setNextKickTime(info, self.retry_duration_);
//|             restartTimerIfPending();
                self.restartTimerIfPending();
//|         }
            }
//|     }
        }
//|     else if (action == Action::Done)
//|     {
        else if action == Watchdir__Action::Done {
//|         handled_.emplace(basename);
            self.handled_.insert(basename.to_vec());
//|     }
        }
//| }
    } }
//|
//| void BaseWatchdir::scan()
//| {
impl BaseWatchdir {
    pub(crate) fn scan(&mut self) {
//|     auto error = tr_error{};
        // [p6-fix: BUG-38] Result form of tr_sys_dir_get_files: the files found before an error are not processed on Err (upstream processes them)
        let (files, error) = match tr_sys_dir_get_files_checked(&self.dirname_, &mut tr_basename_is_not_dotfile) {
            Ok(files) => (files, None),
            Err(e) => (Vec::new(), Some(e)),
        };
//|
//|     for (auto const& file : tr_sys_dir_get_files(dirname_, tr_basename_is_not_dotfile, &error))
//|     {
        for file in files.iter() {
//|         processFile(file);
            self.processFile(file);
//|     }
        }
//|
//|     if (error)
//|     {
        if let Some(error) = error {
//|         tr_logAddWarn(
//|             fmt::format(
//|                 fmt::runtime(_("Couldn't read '{path}': {error} ({error_code})")),
//|                 fmt::arg("path", dirname()),
//|                 fmt::arg("error", error.message()),
//|                 fmt::arg("error_code", error.code())));
            // [deviation: watchdir.005]
            tr_logAddWarn!(shim::fmt_runtime(
                __!(b"Couldn't read '{path}': {error} ({error_code})"),
                &[
                    ("path", &B(self.dirname()) as &dyn std::fmt::Display),
                    ("error", &B(error.message()) as &dyn std::fmt::Display),
                    ("error_code", &error.code() as &dyn std::fmt::Display),
                ]
            ));
//|     }
        }
//| }
    } }
//|
//| } // namespace impl
}
//| } // namespace libtransmission
// [no-equivalent: namespace flattened]
