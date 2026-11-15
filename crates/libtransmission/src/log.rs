use crate::*;
//@ upstream: libtransmission/log.h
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
use crate::shim::*;
//| #include <cstddef> // size_t
// [no-equivalent: #include of C++ standard library]
//| #include <ctime>
use libc;
//| #include <optional>
// [no-equivalent: #include of C++ standard library]
//| #include <string>
// [no-equivalent: #include of C++ standard library]
//| #include <string_view>
// [no-equivalent: #include of C++ standard library]
//|
//| // ---
//|
//| enum tr_log_level : uint8_t
//| {
//|     // No logging at all
//|     TR_LOG_OFF,
//|
//|     // Errors that prevent Transmission from running
//|     TR_LOG_CRITICAL,
//|
//|     // Errors that could prevent a single torrent from running, e.g. missing
//|     // files or a private torrent's tracker responding "unregistered torrent"
//|     TR_LOG_ERROR,
//|
//|     // Smaller errors that don't stop the overall system,
//|     // e.g. unable to preallocate a file, or unable to connect to a tracker
//|     // when other trackers are available
//|     TR_LOG_WARN,
//|
//|     // User-visible info, e.g. "torrent completed" or "running script"
//|     TR_LOG_INFO,
//|
//|     // Debug messages
//|     TR_LOG_DEBUG,
//|
//|     // High-volume debug messages, e.g. tracing peer protocol messages
//|     TR_LOG_TRACE
//| };
#[repr(transparent)]
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Debug, Default)]
pub struct tr_log_level(pub u8);
pub const TR_LOG_OFF: tr_log_level = tr_log_level(0);
pub const TR_LOG_CRITICAL: tr_log_level = tr_log_level(TR_LOG_OFF.0 + 1);
pub const TR_LOG_ERROR: tr_log_level = tr_log_level(TR_LOG_CRITICAL.0 + 1);
pub const TR_LOG_WARN: tr_log_level = tr_log_level(TR_LOG_ERROR.0 + 1);
pub const TR_LOG_INFO: tr_log_level = tr_log_level(TR_LOG_WARN.0 + 1);
pub const TR_LOG_DEBUG: tr_log_level = tr_log_level(TR_LOG_INFO.0 + 1);
pub const TR_LOG_TRACE: tr_log_level = tr_log_level(TR_LOG_DEBUG.0 + 1);
//|
//| std::optional<tr_log_level> tr_logGetLevelFromKey(std::string_view key);
// [no-equivalent: declaration; definition in source section]
//|
//| // ---
//|
//| struct tr_log_message
//| {
//|     tr_log_level level;
// [no-equivalent: field; see struct tr_log_message below]
//|
//|     // location in the source code
//|     std::string_view file;
// [no-equivalent: field; see struct tr_log_message below]
//|     long line;
// [no-equivalent: field; see struct tr_log_message below]
//|
//|     // when the message was generated
//|     std::chrono::system_clock::time_point when;
// [no-equivalent: field; see struct tr_log_message below]
//|
//|     // torrent name or code module name associated with the message
//|     std::string name;
// [no-equivalent: field; see struct tr_log_message below]
//|
//|     // the message
//|     std::string message;
// [no-equivalent: field; see struct tr_log_message below]
//|
//|     // linked list of messages
//|     struct tr_log_message* next;
// [no-equivalent: field; see struct tr_log_message below]
//| };
#[repr(C)]
#[derive(Clone, Debug)]
pub struct tr_log_message {
    pub level: tr_log_level,
    pub file: &'static [u8],
    pub line: i64,
    pub when: time_point<system_clock>,
    pub name: Vec<u8>,
    pub message: Vec<u8>,
    pub next: *mut tr_log_message,
}
//|
//| // ---
//|
//| inline constexpr auto TrLogMaxQueueLength = 10000U;
pub const TrLogMaxQueueLength: u32 = 10000;
//|
//| void tr_logSetQueueEnabled(bool is_enabled);
// [no-equivalent: declaration; definition in source section]
//|
//| [[nodiscard]] tr_log_message* tr_logGetQueue();
// [no-equivalent: declaration; definition in source section]
//|
//| void tr_logFreeQueue(tr_log_message* freeme);
// [no-equivalent: declaration; definition in source section]
//|
//| // ---
//|
//| void tr_logSetLevel(tr_log_level level);
// [no-equivalent: declaration; definition in source section]
//|
//| [[nodiscard]] tr_log_level tr_logGetLevel();
// [no-equivalent: declaration; definition in source section]
//|
//| [[nodiscard]] bool tr_logLevelIsActive(tr_log_level level);
// [no-equivalent: declaration; definition in source section]
//|
//| // ---
//|
//| void tr_logAddMessage(
//|     char const* source_file,
//|     long source_line,
//|     tr_log_level level,
//|     std::string&& msg,
//|     std::string_view module_name = {});
// [no-equivalent: declaration; definition in source section]
//|
//| #define tr_logAddLevel(level, ...) \
//|     do \
//|     { \
//|         if (tr_logLevelIsActive(level)) \
//|         { \
//|             tr_logAddMessage(__FILE__, __LINE__, level, __VA_ARGS__); \
//|         } \
//|     } while (0)
#[macro_export]
macro_rules! tr_logAddLevel {
    ($level:expr, $msg:expr) => {
        if $crate::log::tr_logLevelIsActive($level) {
            $crate::log::tr_logAddMessage(concat!(file!(), "\0").as_ptr() as *const std::os::raw::c_char, line!() as i64, $level, $msg, b"");
        }
    };
    ($level:expr, $msg:expr, $module_name:expr) => {
        if $crate::log::tr_logLevelIsActive($level) {
            $crate::log::tr_logAddMessage(concat!(file!(), "\0").as_ptr() as *const std::os::raw::c_char, line!() as i64, $level, $msg, $module_name);
        }
    };
}
//|
//| #define tr_logAddCritical(...) tr_logAddLevel(TR_LOG_CRITICAL, __VA_ARGS__)
#[macro_export]
macro_rules! tr_logAddCritical {
    ($($args:tt)*) => {
        $crate::tr_logAddLevel!($crate::log::TR_LOG_CRITICAL, $($args)*)
    };
}
//| #define tr_logAddError(...) tr_logAddLevel(TR_LOG_ERROR, __VA_ARGS__)
#[macro_export]
macro_rules! tr_logAddError {
    ($($args:tt)*) => {
        $crate::tr_logAddLevel!($crate::log::TR_LOG_ERROR, $($args)*)
    };
}
//| #define tr_logAddWarn(...) tr_logAddLevel(TR_LOG_WARN, __VA_ARGS__)
#[macro_export]
macro_rules! tr_logAddWarn {
    ($($args:tt)*) => {
        $crate::tr_logAddLevel!($crate::log::TR_LOG_WARN, $($args)*)
    };
}
//| #define tr_logAddInfo(...) tr_logAddLevel(TR_LOG_INFO, __VA_ARGS__)
#[macro_export]
macro_rules! tr_logAddInfo {
    ($($args:tt)*) => {
        $crate::tr_logAddLevel!($crate::log::TR_LOG_INFO, $($args)*)
    };
}
//| #define tr_logAddDebug(...) tr_logAddLevel(TR_LOG_DEBUG, __VA_ARGS__)
#[macro_export]
macro_rules! tr_logAddDebug {
    ($($args:tt)*) => {
        $crate::tr_logAddLevel!($crate::log::TR_LOG_DEBUG, $($args)*)
    };
}
//| #define tr_logAddTrace(...) tr_logAddLevel(TR_LOG_TRACE, __VA_ARGS__)
#[macro_export]
macro_rules! tr_logAddTrace {
    ($($args:tt)*) => {
        $crate::tr_logAddLevel!($crate::log::TR_LOG_TRACE, $($args)*)
    };
}
//|
//| // ---
//|
//| std::string_view tr_logGetTimeStr(std::chrono::system_clock::time_point now, char* buf, size_t buflen);
// [no-equivalent: declaration; definition in source section]
//| std::string_view tr_logGetTimeStr(char* buf, size_t buflen);
// [no-equivalent: declaration; definition in source section]

//@ upstream: libtransmission/log.cc
//| // This file Copyright © Mnemosyne LLC.
//| // It may be used under GPLv2 (SPDX: GPL-2.0-only), GPLv3 (SPDX: GPL-3.0-only),
//| // or any future license endorsed by Mnemosyne LLC.
//| // License text can be found in the licenses/ folder.
//|
//| #include <array>
// [no-equivalent: #include of C++ standard library]
//| #include <cerrno>
// [no-equivalent: already imported]
//| #include <chrono>
// [no-equivalent: #include of C++ standard library]
//| #include <cstddef> // size_t
// [no-equivalent: #include of C++ standard library]
//| #include <iterator> // back_insert_iterator, empty
// [no-equivalent: #include of C++ standard library]
//| #include <mutex>
// [no-equivalent: #include of C++ standard library]
//| #include <optional>
// [no-equivalent: #include of C++ standard library]
//| #include <string>
// [no-equivalent: #include of C++ standard library]
//| #include <string_view>
// [no-equivalent: #include of C++ standard library]
//| #include <type_traits>
// [no-equivalent: #include of C++ standard library]
//| #include <utility>
// [no-equivalent: #include of C++ standard library]
//|
//| #ifdef _WIN32
// [no-equivalent-block: out-of-scope platform]
//| #include <windows.h> // GetTimeZoneInformation
//| #endif
// [no-equivalent: preprocessor directive]
//|
//| #ifdef __ANDROID__
// [no-equivalent-block: out-of-scope platform]
//| #include <android/log.h>
//| #endif
// [no-equivalent: preprocessor directive]
//|
//| #include <fmt/chrono.h>
// [no-equivalent: replaced library fmt]
//| #include <fmt/format.h>
// [no-equivalent: replaced library fmt]
//|
//| #include <small/map.hpp>
// [no-equivalent: replaced library small]
use std::collections::BTreeMap;
//|
//| #include "libtransmission/file.h"
use crate::file::*;
//| #include "libtransmission/log.h"
// [no-equivalent: header of this module is in the same file]
//| #include "libtransmission/tr-assert.h"
use crate::tr_assert::*;
//| #include "libtransmission/tr-macros.h"
use crate::tr_macros::*;
use std::os::raw::c_char;
//| #include "libtransmission/utils.h"
use crate::utils::*;
//|
//| using namespace std::literals;
// [no-equivalent: using-directive]
//|
//| namespace
//| {
// [no-equivalent: anonymous namespace; items are private]
//| template<typename, typename = void>
//| inline constexpr bool HasTmGmtoffV = false;
// [no-equivalent: SFINAE variable template; its value for libc::tm is taken at the use in tr_logGetTimeStr]
// [gap: variable template with SFINAE detection (tm_gmtoff)]
//|
//| template<typename T>
//| inline constexpr bool HasTmGmtoffV<T, std::void_t<decltype(std::declval<T>().tm_gmtoff)>> = true;
// [no-equivalent: SFINAE variable template specialisation; see the primary template above]
//|
//| class tr_log_state
//| {
//| public:
// [no-equivalent: access specifier]
//|     [[nodiscard]] auto unique_lock()
//|     {
impl tr_log_state {
    // [deviation: log.009]
    // SAFETY: `this` is a raw pointer to the live log state (a static); the guard must not outlive it, as upstream (D-080)
    unsafe fn unique_lock(this: *const tr_log_state) -> RecursiveRawGuard {
//|         return std::unique_lock(message_mutex_);
        // SAFETY: `this` is live (function note); `addr_of!` keeps the caller's pointer provenance and the guard holds no borrow of the state (D-080)
        return unsafe { RecursiveRawGuard::new(std::ptr::addr_of!((*this).message_mutex_)) };
//|     }
    }
}
//|
//|     tr_log_level level = TR_LOG_ERROR;
// [no-equivalent: field; see struct tr_log_state below]
//|
//|     bool queue_enabled_ = false;
// [no-equivalent: field; see struct tr_log_state below]
//|
//|     tr_log_message* queue_ = nullptr;
// [no-equivalent: field; see struct tr_log_state below]
//|
//|     tr_log_message** queue_tail_ = &queue_;
// [no-equivalent: field; see struct tr_log_state below]
//|
//|     size_t queue_length_ = 0;
// [no-equivalent: field; see struct tr_log_state below]
//|
//|     std::recursive_mutex message_mutex_;
// [no-equivalent: field; see struct tr_log_state below]
//| };
#[repr(C)]
struct tr_log_state {
    level: tr_log_level,
    queue_enabled_: bool,
    queue_: *mut tr_log_message,
    queue_tail_: *mut *mut tr_log_message,
    queue_length_: usize,
    message_mutex_: RecursiveMutex,
}
//|
//| auto log_state = tr_log_state{};
// [deviation: log.002]
static log_state: Global<tr_log_state> = Global::new(|| tr_log_state {
    level: TR_LOG_ERROR,
    queue_enabled_: false,
    queue_: std::ptr::null_mut(),
    queue_tail_: std::ptr::null_mut(),
    queue_length_: 0,
    message_mutex_: RecursiveMutex::new(),
});
//|
//| // ---
//|
//| void logAddImpl(
//|     [[maybe_unused]] std::string_view file,
//|     [[maybe_unused]] long line,
//|     [[maybe_unused]] tr_log_level level,
//|     std::string&& msg,
//|     [[maybe_unused]] std::string_view name)
//| {
fn logAddImpl(file: &'static [u8], line: i64, level: tr_log_level, msg: Vec<u8>, name: &[u8]) {
//|     if (std::empty(msg))
//|     {
    if msg.is_empty() {
//|         return;
        return;
//|     }
    }
//|
//|     auto const lock = log_state.unique_lock();
    // [deviation: log.009]
    // SAFETY: log_state is a live static and is only touched under message_mutex_ (this guard), as in upstream.
    let lock = unsafe { tr_log_state::unique_lock(log_state.get_ptr()) };
//|
//| #if defined(__ANDROID__)
// [no-equivalent-block: out-of-scope platform]
//|
//|     int prio;
//|
//|     switch (level)
//|     {
//|     case TR_LOG_CRITICAL:
//|         prio = ANDROID_LOG_FATAL;
//|         break;
//|     case TR_LOG_ERROR:
//|         prio = ANDROID_LOG_ERROR;
//|         break;
//|     case TR_LOG_WARN:
//|         prio = ANDROID_LOG_WARN;
//|         break;
//|     case TR_LOG_INFO:
//|         prio = ANDROID_LOG_INFO;
//|         break;
//|     case TR_LOG_DEBUG:
//|         prio = ANDROID_LOG_DEBUG;
//|         break;
//|     case TR_LOG_TRACE:
//|         prio = ANDROID_LOG_VERBOSE;
//|     }
//|
//| #ifdef NDEBUG
//|     auto const szmsg = fmt::format("{:s}", msg);
//| #else
//|     auto const szmsg = fmt::format("[{:s}:{:d}] {:s}", file, line, msg);
//| #endif
//|     __android_log_write(prio, "transmission", szmsg.c_str());
//|
//| #else
// [no-equivalent: preprocessor directive]
//|
//|     if (log_state.queue_enabled_)
//|     {
    // SAFETY: log_state is guarded by the lock held above, as in upstream.
    if unsafe { log_state.get() }.queue_enabled_ {
//|         auto* const newmsg = new tr_log_message{};
        // [gap: new/delete expression]
        let newmsg: *mut tr_log_message = Box::into_raw(Box::new(tr_log_message {
            level: tr_log_level(0),
            file: b"",
            line: 0,
            when: Default::default(),
            name: Vec::new(),
            message: Vec::new(),
            next: std::ptr::null_mut(),
        }));
//|         newmsg->level = level;
        // SAFETY: newmsg was just allocated above and is not shared yet.
        unsafe { (*newmsg).level = level; }
//|         newmsg->when = std::chrono::system_clock::now();
        // SAFETY: newmsg was just allocated above and is not shared yet.
        unsafe { (*newmsg).when = system_clock::now(); }
//|         newmsg->message = std::move(msg);
        // SAFETY: newmsg was just allocated above and is not shared yet.
        unsafe { (*newmsg).message = msg; }
//|         newmsg->file = file;
        // SAFETY: newmsg was just allocated above and is not shared yet.
        unsafe { (*newmsg).file = file; }
//|         newmsg->line = line;
        // SAFETY: newmsg was just allocated above and is not shared yet.
        unsafe { (*newmsg).line = line; }
//|         newmsg->name = name;
        // SAFETY: newmsg was just allocated above and is not shared yet.
        unsafe { (*newmsg).name = name.to_vec(); }
//|
//|         *log_state.queue_tail_ = newmsg;
        // [deviation: log.002]
        // [deviation: log.009]
        // SAFETY: log_state is guarded by the lock held above; queue_tail_ is null only until the first message; the self-pointer is taken from the raw pointer to the static, so a later `log_state.get()` does not invalidate it.
        unsafe {
            let p = log_state.get_ptr();
            if (*p).queue_tail_.is_null() {
                (*p).queue_tail_ = std::ptr::addr_of_mut!((*p).queue_);
            }
        }
        // SAFETY: queue_tail_ points at queue_ or at the next field of the last queued message, which is live.
        unsafe { *log_state.get().queue_tail_ = newmsg; }
//|         log_state.queue_tail_ = &newmsg->next;
        // SAFETY: newmsg is live (just queued) and log_state is guarded by the lock held above.
        unsafe { log_state.get().queue_tail_ = std::ptr::addr_of_mut!((*newmsg).next); }
//|         ++log_state.queue_length_;
        // SAFETY: log_state is guarded by the lock held above.
        unsafe { let s = log_state.get(); s.queue_length_ = s.queue_length_.wrapping_add(1); }
//|
//|         if (log_state.queue_length_ > TrLogMaxQueueLength)
//|         {
        // SAFETY: log_state is guarded by the lock held above.
        let over_max: bool = unsafe { log_state.get() }.queue_length_ > TrLogMaxQueueLength as usize;
        if over_max {
//|             tr_log_message* old = log_state.queue_;
            // SAFETY: log_state is guarded by the lock held above.
            let mut old: *mut tr_log_message = unsafe { log_state.get() }.queue_;
//|             log_state.queue_ = old->next;
            // SAFETY: old is the non-empty queue head (length exceeds the maximum), a live message.
            unsafe { log_state.get().queue_ = (*old).next; }
//|             old->next = nullptr;
            // SAFETY: old is a live queued message.
            unsafe { (*old).next = std::ptr::null_mut(); }
//|             tr_logFreeQueue(old);
            tr_logFreeQueue(old);
//|             --log_state.queue_length_;
            // SAFETY: log_state is guarded by the lock held above.
            unsafe { let s = log_state.get(); s.queue_length_ = s.queue_length_.wrapping_sub(1); }
//|             TR_ASSERT(log_state.queue_length_ == TrLogMaxQueueLength);
            // SAFETY: log_state is guarded by the lock held above.
            TR_ASSERT!(unsafe { log_state.get() }.queue_length_ == TrLogMaxQueueLength as usize);
//|         }
        }
//|     }
//|     else
//|     {
    } else {
//|         auto buf = std::array<char, 64U>{};
        let mut buf: [u8; 64] = [0; 64];
//|         auto const timestr = tr_logGetTimeStr(std::data(buf), std::size(buf));
        // SAFETY: the returned view points into buf, which outlives timestr.
        let timestr: &[u8] = unsafe { &*tr_logGetTimeStr__2(buf.as_mut_ptr() as *mut c_char, buf.len()) };
//|
//|         if (std::empty(name))
//|         {
        if name.is_empty() {
//|             fmt::print(stderr, "[{:s}] {:s}\n", timestr, msg);
            beprint!("[{}] {}\n", B(timestr), B(&msg));
//|         }
//|         else
//|         {
        } else {
//|             fmt::print("[{:s}] {:s}: {:s}\n", timestr, name, msg);
            bprint!("[{}] {}: {}\n", B(timestr), B(name), B(&msg));
//|         }
        }
//|     }
    }
//| #endif
// [no-equivalent: preprocessor directive]
//| }
}
//|
//| } // unnamed namespace
// [no-equivalent: anonymous namespace; items are private]
//|
//| tr_log_level tr_logGetLevel()
//| {
pub fn tr_logGetLevel() -> tr_log_level {
//|     return log_state.level;
    // [upstream-bug: UB-log-001]
    // SAFETY: a single-byte read of log_state, unguarded exactly as upstream.
    return unsafe { log_state.get() }.level;
//| }
}
//|
//| bool tr_logLevelIsActive(tr_log_level level)
//| {
pub fn tr_logLevelIsActive(level: tr_log_level) -> bool {
//|     return tr_logGetLevel() >= level;
    return tr_logGetLevel() >= level;
//| }
}
//|
//| void tr_logSetLevel(tr_log_level level)
//| {
pub fn tr_logSetLevel(level: tr_log_level) {
//|     log_state.level = level;
    // [upstream-bug: UB-log-001]
    // SAFETY: a single-byte write of log_state, unguarded exactly as upstream.
    unsafe { log_state.get().level = level; }
//| }
}
//|
//| void tr_logSetQueueEnabled(bool is_enabled)
//| {
pub fn tr_logSetQueueEnabled(is_enabled: bool) {
//|     log_state.queue_enabled_ = is_enabled;
    // [upstream-bug: UB-log-001]
    // SAFETY: a single-byte write of log_state, unguarded exactly as upstream.
    unsafe { log_state.get().queue_enabled_ = is_enabled; }
//| }
}
//|
//| tr_log_message* tr_logGetQueue()
//| {
pub fn tr_logGetQueue() -> *mut tr_log_message {
//|     auto const lock = log_state.unique_lock();
    // [deviation: log.009]
    // SAFETY: log_state is a live static and is only touched under message_mutex_ (this guard), as in upstream.
    let lock = unsafe { tr_log_state::unique_lock(log_state.get_ptr()) };
//|
//|     auto* const ret = log_state.queue_;
    // SAFETY: log_state is guarded by the lock held above.
    let ret: *mut tr_log_message = unsafe { log_state.get() }.queue_;
//|     log_state.queue_ = nullptr;
    // SAFETY: log_state is guarded by the lock held above.
    unsafe { log_state.get().queue_ = std::ptr::null_mut(); }
//|     log_state.queue_tail_ = &log_state.queue_;
    // [deviation: log.009]
    // SAFETY: log_state is guarded by the lock held above; the self-pointer is taken from the raw pointer to the static, so a later `log_state.get()` does not invalidate it.
    unsafe { let p = log_state.get_ptr(); (*p).queue_tail_ = std::ptr::addr_of_mut!((*p).queue_); }
//|     log_state.queue_length_ = 0;
    // SAFETY: log_state is guarded by the lock held above.
    unsafe { log_state.get().queue_length_ = 0; }
//|
//|     return ret;
    return ret;
//| }
}
//|
//| void tr_logFreeQueue(tr_log_message* freeme)
//| {
pub fn tr_logFreeQueue(mut freeme: *mut tr_log_message) {
//|     while (freeme != nullptr)
//|     {
    while !freeme.is_null() {
//|         auto* const next = freeme->next;
        // SAFETY: freeme is a live message of the list handed to this function.
        let next: *mut tr_log_message = unsafe { (*freeme).next };
//|         delete freeme;
        // [gap: new/delete expression]
        // SAFETY: freeme was allocated by Box::into_raw in logAddImpl and is freed once.
        unsafe { drop(Box::from_raw(freeme)); }
//|         freeme = next;
        freeme = next;
//|     }
    }
//| }
}
//|
//| // ---
//|
//| std::string_view tr_logGetTimeStr(std::chrono::system_clock::time_point const now, char* const buf, size_t const buflen)
//| {
pub fn tr_logGetTimeStr(now: time_point<system_clock>, buf: *mut c_char, buflen: usize) -> *const [u8] {
//|     auto* walk = buf;
    let mut walk: *mut c_char = buf;
//|     auto const now_time_t = std::chrono::system_clock::to_time_t(now);
    let now_time_t = system_clock::to_time_t(now);
//|     auto const now_tm = *std::localtime(&now_time_t);
    // [upstream-bug: UB-log-002]
    // SAFETY: localtime returns a pointer to static storage (null only for unrepresentable times, as upstream assumes).
    let now_tm = unsafe { *libc::localtime(&now_time_t as *const i64 as *const libc::time_t) };
//|     static bool constexpr HasTmGmtoff = HasTmGmtoffV<std::tm>;
    // [deviation: log.001]
    const HasTmGmtoff: bool = true;
//|     static auto constexpr Fmt = HasTmGmtoff ? "{0:%FT%R:}{1:%S}{0:%z}"sv : "{0:%FT%R:}{1:%S}"sv;
    const Fmt: &[u8] = if HasTmGmtoff { sv!("{0:%FT%R:}{1:%S}{0:%z}") } else { sv!("{0:%FT%R:}{1:%S}") };
//|     walk = fmt::format_to_n(walk, buflen, Fmt, now_tm, std::chrono::time_point_cast<std::chrono::milliseconds>(now)).out;
    // [deviation: log.005]
    let now_ms: i64 = duration_cast::<milliseconds>(now.time_since_epoch()).count();
    // SAFETY: the caller guarantees buf is valid for buflen bytes, as upstream.
    walk = unsafe {
        format_to_n(
            walk,
            buflen,
            format_args!(
                "{}{}.{:03}{}",
                B(&fmt_strftime("%FT%R:", now_time_t)),
                B(&fmt_strftime_gmt("%S", now_ms.div_euclid(1000))),
                now_ms.rem_euclid(1000),
                B(&if HasTmGmtoff { fmt_strftime("%z", now_time_t) } else { Vec::new() })
            ),
        )
    }
    .out;
//| #ifdef _WIN32
// [no-equivalent-block: out-of-scope platform]
//|     if (auto tz_info = TIME_ZONE_INFORMATION{}; GetTimeZoneInformation(&tz_info) != TIME_ZONE_ID_INVALID)
//|     {
//|         // https://learn.microsoft.com/en-us/windows/win32/api/timezoneapi/nf-timezoneapi-gettimezoneinformation
//|         // All translations between UTC time and local time are based on the following formula:
//|         //     UTC = local time + bias
//|         // The bias is the difference, in minutes, between UTC time and local time.
//|         auto const offset = tz_info.Bias < 0 ? -tz_info.Bias : tz_info.Bias;
//|         walk = fmt::format_to_n(
//|                    walk,
//|                    buflen - (walk - buf),
//|                    "{:c}{:02d}{:02d}",
//|                    tz_info.Bias < 0 ? '+' : '-',
//|                    offset / 60,
//|                    offset % 60)
//|                    .out;
//|     }
//| #endif
// [no-equivalent: preprocessor directive]
//|     return { buf, static_cast<size_t>(walk - buf) };
    // SAFETY: walk and buf lie in the same buffer with walk >= buf, and the bytes were written above.
    return unsafe { slice_from_raw_parts(buf as *const u8, walk.offset_from(buf) as usize) } as *const [u8];
//| }
}
//|
//| std::string_view tr_logGetTimeStr(char* buf, size_t buflen)
//| {
pub fn tr_logGetTimeStr__2(buf: *mut c_char, buflen: usize) -> *const [u8] {
//|     auto const a = std::chrono::system_clock::now();
    let a = system_clock::now();
//|     return tr_logGetTimeStr(a, buf, buflen);
    return tr_logGetTimeStr(a, buf, buflen);
//| }
}
//|
//| void tr_logAddMessage(char const* file, long line, tr_log_level level, std::string&& msg, std::string_view name)
//| {
pub fn tr_logAddMessage(file: *const c_char, line: i64, level: tr_log_level, msg: Vec<u8>, name: &[u8]) {
    // [deviation: log.008]
    let mut name: &[u8] = name;
//|     TR_ASSERT(!std::empty(msg));
    TR_ASSERT!(!msg.is_empty());
//|
//|     // strip source path to only include the filename
//|     auto filename = tr_sys_path_basename(file);
    // SAFETY: file is a NUL-terminated source path (__FILE__), as upstream assumes.
    let mut filename = tr_sys_path_basename(unsafe { cstr_to_sv(file) }, None);
//|     if (std::empty(filename))
//|     {
    if filename.is_empty() {
//|         filename = "?"sv;
        filename = sv!("?");
//|     }
    }
//|
//|     auto name_fallback = std::string{};
    let mut name_fallback: Vec<u8> = Vec::new();
//|     if (std::empty(name))
//|     {
    if name.is_empty() {
//|         name_fallback = fmt::format("{:s}:{:d}", filename, line);
        name_fallback = bformat!("{}:{}", B(filename), line);
//|         name = name_fallback;
        name = &name_fallback[..];
//|     }
    }
//|
//|     // message logging shouldn't affect errno
//|     int const err = errno;
    let err: i32 = errno();
//|
//|     // skip unwanted messages
//|     if (!tr_logLevelIsActive(level))
//|     {
    if !tr_logLevelIsActive(level) {
//|         errno = err;
        set_errno(err);
//|         return;
        return;
//|     }
    }
//|
//|     auto const lock = log_state.unique_lock();
    // [deviation: log.009]
    // SAFETY: log_state is a live static and is only touched under message_mutex_ (this guard), as in upstream.
    let lock = unsafe { tr_log_state::unique_lock(log_state.get_ptr()) };
//|
//|     // don't log the same warning ad infinitum.
//|     // at some point, it stops being useful.
//|     bool last_one = false;
    let mut last_one: bool = false;
//|     if (level == TR_LOG_CRITICAL || level == TR_LOG_ERROR || level == TR_LOG_WARN)
//|     {
    if level == TR_LOG_CRITICAL || level == TR_LOG_ERROR || level == TR_LOG_WARN {
//|         static auto constexpr MaxRepeat = size_t{ 30 };
        const MaxRepeat: usize = 30;
//|         static auto* const counts = new small::map<std::pair<std::string_view, long>, size_t>{};
        // [gap: new/delete expression]
        // [deviation: log.007]
        static counts: Global<*mut BTreeMap<(&'static [u8], i64), usize>> = Global::new(|| Box::into_raw(Box::new(BTreeMap::new())));
//|
//|         auto& count = (*counts)[std::make_pair(filename, line)];
        // SAFETY: counts is a leaked, never-freed map, only used under the lock held above.
        let count: &mut usize = unsafe { (**counts.get()).entry((filename, line)).or_default() };
//|         ++count;
        *count = (*count).wrapping_add(1);
//|         last_one = count == MaxRepeat;
        last_one = *count == MaxRepeat;
//|         if (count > MaxRepeat)
//|         {
        if *count > MaxRepeat {
//|             errno = err;
            set_errno(err);
//|             return;
            return;
//|         }
        }
//|     }
    }
//|
//|     // log the messages
//|     logAddImpl(filename, line, level, std::move(msg), name);
    logAddImpl(filename, line, level, msg, name);
//|     if (last_one)
//|     {
    if last_one {
//|         char const* final_msg = _("Too many messages like this! I won't log this message anymore this session.");
        // [gap: `_!` (R4.22) is not a valid Rust macro name, so the NLS identity is written inline]
        let final_msg: *const c_char = c"Too many messages like this! I won't log this message anymore this session.".as_ptr();
//|         logAddImpl(filename, line, level, final_msg, name);
        // SAFETY: final_msg is a NUL-terminated literal.
        logAddImpl(filename, line, level, unsafe { cstr_to_sv(final_msg) }.to_vec(), name);
//|     }
    }
//|
//|     errno = err;
    set_errno(err);
//| }
}
//|
//| // ---
//|
//| namespace
//| {
// [no-equivalent: anonymous namespace; items are private]
//|
//| auto constexpr LogKeys = std::array<std::pair<std::string_view, tr_log_level>, 7>{ { { "off", TR_LOG_OFF },
//|                                                                                      { "critical", TR_LOG_CRITICAL },
//|                                                                                      { "error", TR_LOG_ERROR },
//|                                                                                      { "warn", TR_LOG_WARN },
//|                                                                                      { "info", TR_LOG_INFO },
//|                                                                                      { "debug", TR_LOG_DEBUG },
//|                                                                                      { "trace", TR_LOG_TRACE } } };
const LogKeys: [(&'static [u8], tr_log_level); 7] = [
    (sv!("off"), TR_LOG_OFF),
    (sv!("critical"), TR_LOG_CRITICAL),
    (sv!("error"), TR_LOG_ERROR),
    (sv!("warn"), TR_LOG_WARN),
    (sv!("info"), TR_LOG_INFO),
    (sv!("debug"), TR_LOG_DEBUG),
    (sv!("trace"), TR_LOG_TRACE),
];
//|
//| bool constexpr keysAreOrdered()
//| {
const fn keysAreOrdered() -> bool {
//|     for (size_t i = 0, n = std::size(LogKeys); i < n; ++i)
//|     {
    {
        let mut i: usize = 0;
        let mut n: usize = LogKeys.len();
        while i < n {
//|         if (LogKeys[i].second != static_cast<tr_log_level>(i))
//|         {
            if LogKeys[i].1 .0 != (i as u8) {
//|             return false;
                return false;
//|         }
            }
//|     }
            i = i.wrapping_add(1);
        }
    }
//|
//|     return true;
    return true;
//| }
}
//|
//| static_assert(keysAreOrdered());
const _: () = assert!(keysAreOrdered());
//|
//| } // unnamed namespace
// [no-equivalent: anonymous namespace; items are private]
//|
//| std::optional<tr_log_level> tr_logGetLevelFromKey(std::string_view key_in)
//| {
pub fn tr_logGetLevelFromKey(key_in: &[u8]) -> Option<tr_log_level> {
//|     auto const key = tr_strlower(tr_strv_strip(key_in));
    let key = tr_strlower(tr_strv_strip(key_in));
//|
//|     for (auto const& [name, level] : LogKeys)
//|     {
    for (name, level) in LogKeys.iter() {
//|         if (key == name)
//|         {
        if key[..] == name[..] {
//|             return level;
            return Some(*level);
//|         }
        }
//|     }
    }
//|
//|     return std::nullopt;
    return None;
//| }
}

#[cfg(test)]
mod time_str_tests {
    use super::*;

    extern "C" {
        fn tzset();
    }

    // Pins the exact text upstream's Fmt "{0:%FT%R:}{1:%S}{0:%z}" produces (fmt formats `%S` of a
    // millisecond time_point as "SS.mmm"): "<date>T<HH:MM>:<SS>.<mmm><+hhmm>". A POSIX TZ string
    // fixes the zone without needing tzdata (UTC+5:30).
    fn render(ms: i64) -> String {
        let now = time_point::<system_clock>::new(milliseconds(ms));
        let mut buf = [0u8; 64];
        // SAFETY: the view points into buf, which outlives it.
        let sv = unsafe { &*tr_logGetTimeStr(now, buf.as_mut_ptr() as *mut c_char, buf.len()) };
        String::from_utf8(sv.to_vec()).unwrap()
    }

    #[test]
    fn time_string_matches_upstream_fmt_format() {
        // SAFETY: the TZ variable is only read by localtime in this test's thread of interest.
        unsafe {
            std::env::set_var("TZ", "XXX-5:30");
            tzset();
        }
        // 1700000000 s = 2023-11-14T22:13:20Z
        assert_eq!(render(1_700_000_000_123), "2023-11-15T03:43:20.123+0530");
        assert_eq!(render(1_700_000_000_007), "2023-11-15T03:43:20.007+0530");
        assert_eq!(render(1_700_000_059_999), "2023-11-15T03:44:19.999+0530");
        // SAFETY: as above.
        unsafe {
            std::env::set_var("TZ", "UTC");
            tzset();
        }
        assert_eq!(render(1_700_000_000_000), "2023-11-14T22:13:20.000+0000");
        // the 2-argument form takes the current time and has the same shape
        let mut buf = [0u8; 64];
        // SAFETY: the view points into buf, which outlives it.
        let sv = unsafe { &*tr_logGetTimeStr__2(buf.as_mut_ptr() as *mut c_char, buf.len()) };
        assert_eq!(sv.len(), "2023-11-14T22:13:20.000+0000".len());
        assert_eq!(sv[10], b'T');
        assert_eq!(sv[19], b'.');
    }
}
