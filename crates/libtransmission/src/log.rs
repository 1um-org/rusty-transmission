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
            $crate::log::tr_logAddMessage_str(file!(), line!() as i64, $level, $msg, b"");
        }
    };
    ($level:expr, $msg:expr, $module_name:expr) => {
        if $crate::log::tr_logLevelIsActive($level) {
            $crate::log::tr_logAddMessage_str(file!(), line!() as i64, $level, $msg, $module_name);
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
use std::sync::atomic::{AtomicBool, AtomicU8, Ordering as AtomicOrdering};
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
    // P6 U1: log_state is a plain static now, so the guard borrows it for 'static and no raw pointer is needed.
    fn unique_lock(&self) -> RecursiveGuard<'_> {
//|         return std::unique_lock(message_mutex_);
        return self.message_mutex_.lock();
//|     }
    }

    // P6 U1: the queue lives in its own std mutex (taken only for the duration of one queue operation, always under message_mutex_), so access needs no unsafe.
    fn queue(&self) -> std::sync::MutexGuard<'_, std::collections::VecDeque<queued_message>> {
        return self.queue_.lock().unwrap_or_else(|e| e.into_inner());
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
// P6 U1: the linked list (queue_, queue_tail_, queue_length_) is a VecDeque of owned entries; tr_logGetQueue builds the
// tr_log_message list from it. level and queue_enabled_ are atomics (relaxed), so the unguarded reads and writes need no unsafe.
struct queued_message {
    level: tr_log_level,
    file: &'static [u8],
    line: i64,
    when: time_point<system_clock>,
    name: Vec<u8>,
    message: Vec<u8>,
}
struct tr_log_state {
    level: AtomicU8,
    queue_enabled_: AtomicBool,
    queue_: std::sync::Mutex<std::collections::VecDeque<queued_message>>,
    message_mutex_: RecursiveMutex,
}
//|
//| auto log_state = tr_log_state{};
// [deviation: log.002]
static log_state: tr_log_state = tr_log_state {
    level: AtomicU8::new(TR_LOG_ERROR.0),
    queue_enabled_: AtomicBool::new(false),
    queue_: std::sync::Mutex::new(std::collections::VecDeque::new()),
    message_mutex_: RecursiveMutex::new(),
};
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
    let lock = log_state.unique_lock();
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
    // log_state is guarded by the lock held above, as in upstream.
    if log_state.queue_enabled_.load(AtomicOrdering::Relaxed) {
//|         auto* const newmsg = new tr_log_message{};
        // [gap: new/delete expression]
        let mut newmsg: queued_message = queued_message { level: tr_log_level(0), file: b"", line: 0, when: Default::default(), name: Vec::new(), message: Vec::new() };
//|         newmsg->level = level;
        newmsg.level = level;
//|         newmsg->when = std::chrono::system_clock::now();
        newmsg.when = system_clock::now();
//|         newmsg->message = std::move(msg);
        newmsg.message = msg;
//|         newmsg->file = file;
        newmsg.file = file;
//|         newmsg->line = line;
        newmsg.line = line;
//|         newmsg->name = name;
        newmsg.name = name.to_vec();
//|
//|         *log_state.queue_tail_ = newmsg;
        // [deviation: log.002]
        // [deviation: log.009]
        // P6 U1: the queue is a VecDeque, so appending replaces the tail-pointer write and the lazy queue_tail_ initialisation.
        let mut queue = log_state.queue();
        queue.push_back(newmsg);
//|         log_state.queue_tail_ = &newmsg->next;
        // [no-equivalent: queue_tail_ does not exist; the VecDeque appends at its back]
//|         ++log_state.queue_length_;
        // [no-equivalent: the queue length is the VecDeque length]
//|
//|         if (log_state.queue_length_ > TrLogMaxQueueLength)
//|         {
        let over_max: bool = queue.len() > TrLogMaxQueueLength as usize;
        if over_max {
//|             tr_log_message* old = log_state.queue_;
            let old: Option<queued_message> = queue.pop_front();
//|             log_state.queue_ = old->next;
            // [no-equivalent: pop_front above already unlinked the head]
//|             old->next = nullptr;
            // [no-equivalent: entries have no next pointer]
//|             tr_logFreeQueue(old);
            drop(old);
//|             --log_state.queue_length_;
            // [no-equivalent: the queue length is the VecDeque length]
//|             TR_ASSERT(log_state.queue_length_ == TrLogMaxQueueLength);
            TR_ASSERT!(queue.len() == TrLogMaxQueueLength as usize);
//|         }
        }
//|     }
//|     else
//|     {
    } else {
//|         auto buf = std::array<char, 64U>{};
        let mut buf: [u8; 64] = [0; 64];
//|         auto const timestr = tr_logGetTimeStr(std::data(buf), std::size(buf));
        let timestr: &[u8] = tr_logGetTimeStr__2(&mut buf);
//|
//|         if (std::empty(name))
//|         {
        if name.is_empty() {
//|             fmt::print(stderr, "[{:s}] {:s}\n", timestr, msg);
            // D-1612: library logging ignores write errors here; beprint!/bprint! record them for
            // output_exit_code, which the CLIs call on exit.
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
    // P6 U1: the unguarded read is a relaxed atomic load now, so the data race of upstream is gone.
    return tr_log_level(log_state.level.load(AtomicOrdering::Relaxed));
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
    // P6 U1: the unguarded write is a relaxed atomic store now, so the data race of upstream is gone.
    log_state.level.store(level.0, AtomicOrdering::Relaxed);
//| }
}
//|
//| void tr_logSetQueueEnabled(bool is_enabled)
//| {
pub fn tr_logSetQueueEnabled(is_enabled: bool) {
//|     log_state.queue_enabled_ = is_enabled;
    // [upstream-bug: UB-log-001]
    // P6 U1: the unguarded write is a relaxed atomic store now, so the data race of upstream is gone.
    log_state.queue_enabled_.store(is_enabled, AtomicOrdering::Relaxed);
//| }
}
//|
//| tr_log_message* tr_logGetQueue()
//| {
// [no-equivalent: BUG-49 raw list form, kept only for its remaining caller tests/torrent_files_test.rs (not editable in C55); every other caller uses tr_logGetQueue_vec]
pub fn tr_logGetQueue() -> *mut tr_log_message {
//|     auto const lock = log_state.unique_lock();
    // [deviation: log.009]
    let lock = log_state.unique_lock();
//|
//|     auto* const ret = log_state.queue_;
    // P6 U1: the queued entries are taken out of the deque and chained into the tr_log_message list handed to the caller (oldest first).
    // [deviation: log.010] built from tr_logGetQueue_vec (BUG-49), the owned-Vec form that needs no tr_logFreeQueue.
    let entries = tr_logGetQueue_vec();
    let mut ret: *mut tr_log_message = std::ptr::null_mut();
    for mut e in entries.into_iter().rev() {
        e.next = ret;
        ret = Box::into_raw(Box::new(e));
    }
//|     log_state.queue_ = nullptr;
    // [no-equivalent: the deque was emptied by take above]
//|     log_state.queue_tail_ = &log_state.queue_;
    // [deviation: log.009]
    // [no-equivalent: queue_tail_ does not exist]
//|     log_state.queue_length_ = 0;
    // [no-equivalent: the queue length is the VecDeque length]
//|
//|     return ret;
    return ret;
//| }
}
//|
// [no-equivalent: BUG-49 (A12-B1) owned form of tr_logGetQueue, a safe API without list pointers; log.010]
/// Takes the queued messages (oldest first) as an owned `Vec`; every `next` is null. Nothing to free.
pub fn tr_logGetQueue_vec() -> Vec<tr_log_message> {
    let _lock = log_state.unique_lock();
    let entries = std::mem::take(&mut *log_state.queue());
    entries
        .into_iter()
        .map(|e| tr_log_message { level: e.level, file: e.file, line: e.line, when: e.when, name: e.name, message: e.message, next: std::ptr::null_mut() })
        .collect()
}
//| void tr_logFreeQueue(tr_log_message* freeme)
//| {
// [no-equivalent: BUG-49 frees the list of tr_logGetQueue; kept only for tests/torrent_files_test.rs]
/// # Safety
/// `freeme` must be null or the head of a list returned by `tr_logGetQueue` (allocated by `Box::into_raw`), not freed before.
// SAFETY: the contract is the `# Safety` section above
pub unsafe fn tr_logFreeQueue(mut freeme: *mut tr_log_message) {
//|     while (freeme != nullptr)
//|     {
    while !freeme.is_null() {
//|         auto* const next = freeme->next;
        // SAFETY: freeme is a live message of the list handed to this function, allocated by Box::into_raw in tr_logGetQueue and owned (freed once) here.
        let node: Box<tr_log_message> = unsafe { Box::from_raw(freeme) };
        let next: *mut tr_log_message = node.next;
//|         delete freeme;
        // [gap: new/delete expression]
        drop(node);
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
pub fn tr_logGetTimeStr(now: time_point<system_clock>, buf: &mut [u8]) -> &[u8] {
//|     auto* walk = buf;
    let mut walk: usize = 0;
//|     auto const now_time_t = std::chrono::system_clock::to_time_t(now);
    let now_time_t = system_clock::to_time_t(now);
//|     auto const now_tm = *std::localtime(&now_time_t);
    // [upstream-bug: UB-log-002]
    // P6 U1: now_tm was never read (the shim formats from now_time_t), so the null dereference of localtime is dropped.
//|     static bool constexpr HasTmGmtoff = HasTmGmtoffV<std::tm>;
    // [deviation: log.001]
    const HasTmGmtoff: bool = true;
//|     static auto constexpr Fmt = HasTmGmtoff ? "{0:%FT%R:}{1:%S}{0:%z}"sv : "{0:%FT%R:}{1:%S}"sv;
    // [gap: the format string has no reader; the timestamp is built from strftime pieces below, see deviation log.005]
//|     walk = fmt::format_to_n(walk, buflen, Fmt, now_tm, std::chrono::time_point_cast<std::chrono::milliseconds>(now)).out;
    // [deviation: log.005]
    let now_ms: i64 = duration_cast::<milliseconds>(now.time_since_epoch()).count();
    // P6 U1: the text is formatted into a Vec and the first buf.len() bytes are copied (format_to_n truncates the same way); walk is the byte offset instead of a pointer.
    let text: Vec<u8> = bformat!(
        "{}{}.{:03}{}",
        B(&fmt_strftime("%FT%R:", now_time_t)),
        B(&fmt_strftime_gmt("%S", now_ms.div_euclid(1000))),
        now_ms.rem_euclid(1000),
        B(&fmt_strftime("%z", now_time_t))
    );
    walk = walk.wrapping_add(text.len().min(buf.len()));
    buf[..walk].copy_from_slice(&text[..walk]);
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
    return &buf[..walk];
//| }
}
//|
//| std::string_view tr_logGetTimeStr(char* buf, size_t buflen)
//| {
pub fn tr_logGetTimeStr__2(buf: &mut [u8]) -> &[u8] {
//|     auto const a = std::chrono::system_clock::now();
    let a = system_clock::now();
//|     return tr_logGetTimeStr(a, buf, buflen);
    return tr_logGetTimeStr(a, buf);
//| }
}
//|
//| void tr_logAddMessage(char const* file, long line, tr_log_level level, std::string&& msg, std::string_view name)
//| {
// [deviation: log.010] BUG-49 (A12-B1): `file` is a `&'static str` (the macro passes `file!()`), so the per-(file, line) repeat map can never hold a dangling key.
pub fn tr_logAddMessage_str(file: &'static str, line: i64, level: tr_log_level, msg: Vec<u8>, name: &[u8]) {
    // [deviation: log.008]
    let mut name: &[u8] = name;
//|     TR_ASSERT(!std::empty(msg));
    TR_ASSERT!(!msg.is_empty());
//|
//|     // strip source path to only include the filename
//|     auto filename = tr_sys_path_basename(file);
    let mut filename = tr_sys_path_basename(file.as_bytes(), None);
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
    let lock = log_state.unique_lock();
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
        // P6 U1: a static Mutex<BTreeMap> (never freed, as the leaked map), instead of a Global holding a leaked raw pointer.
        static counts: std::sync::Mutex<BTreeMap<(&'static [u8], i64), usize>> = std::sync::Mutex::new(BTreeMap::new());
//|
//|         auto& count = (*counts)[std::make_pair(filename, line)];
        let mut counts_map = counts.lock().unwrap_or_else(|e| e.into_inner());
        let count: &mut usize = counts_map.entry((filename, line)).or_default();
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
        let final_msg: &[u8] = b"Too many messages like this! I won't log this message anymore this session.";
//|         logAddImpl(filename, line, level, final_msg, name);
        logAddImpl(filename, line, level, final_msg.to_vec(), name);
//|     }
    }
//|
//|     errno = err;
    set_errno(err);
//| }
}
// [no-equivalent: BUG-49 raw-pointer form of tr_logAddMessage_str, test-only caller left (tests/log_queue.rs); removal belongs to DC (TEST-ONLY); log.010]
/// Interns the NUL-terminated `file` for the life of the process (so the repeat map key never dangles) and logs through `tr_logAddMessage_str`.
///
/// # Safety
/// `file` must point to a NUL-terminated string.
// SAFETY: the contract is the `# Safety` section above
pub unsafe fn tr_logAddMessage(file: *const c_char, line: i64, level: tr_log_level, msg: Vec<u8>, name: &[u8]) {
    static interned: std::sync::Mutex<BTreeMap<Vec<u8>, &'static str>> = std::sync::Mutex::new(BTreeMap::new());
    // SAFETY: file is a NUL-terminated source path (__FILE__), as upstream assumes; it is copied below.
    let bytes: &[u8] = unsafe { cstr_to_sv(file) };
    let key: &'static str = {
        let mut map = interned.lock().unwrap_or_else(|e| e.into_inner());
        match map.get(bytes) {
            Some(k) => k,
            None => {
                let leaked: &'static str = Box::leak(String::from_utf8_lossy(bytes).into_owned().into_boxed_str());
                map.insert(bytes.to_vec(), leaked);
                leaked
            }
        }
    };
    tr_logAddMessage_str(key, line, level, msg, name)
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

    // Pins the exact text upstream's Fmt "{0:%FT%R:}{1:%S}{0:%z}" produces (fmt formats `%S` of a
    // millisecond time_point as "SS.mmm"): "<date>T<HH:MM>:<SS>.<mmm><+hhmm>". A POSIX TZ string
    // fixes the zone without needing tzdata (UTC+5:30).
    fn render(ms: i64) -> String {
        let now = time_point::<system_clock>::new(milliseconds(ms));
        let mut buf = [0u8; 64];
        let sv = tr_logGetTimeStr(now, &mut buf);
        String::from_utf8(sv.to_vec()).unwrap()
    }

    const CHILD_MARKER: &str = "TR_LOG_TIME_STR_TZ_CHILD";
    const TEST_PATH: &str = "log::time_str_tests::time_string_matches_upstream_fmt_format";

    // Re-runs this test in a child process whose environment carries TZ from its first instruction, so libc reads
    // it at first use and no `tzset` call (FFI) is needed. The child does the assertions.
    fn run_child_with_tz(tz: &str) {
        let out = std::process::Command::new(std::env::current_exe().unwrap())
            .args(["--exact", TEST_PATH, "--nocapture", "--test-threads=1"])
            .env("TZ", tz)
            .env(CHILD_MARKER, tz)
            .output()
            .unwrap();
        // the child must really have run the test (a mistyped path would run zero tests and still exit 0)
        assert!(
            out.status.success() && String::from_utf8_lossy(&out.stdout).contains("1 passed"),
            "child with TZ={tz} failed: {:?}\nstdout:\n{}\nstderr:\n{}",
            out.status,
            String::from_utf8_lossy(&out.stdout),
            String::from_utf8_lossy(&out.stderr)
        );
    }

    #[test]
    fn time_string_matches_upstream_fmt_format() {
        match std::env::var(CHILD_MARKER).as_deref() {
            Ok("XXX-5:30") => {
                // 1700000000 s = 2023-11-14T22:13:20Z
                assert_eq!(render(1_700_000_000_123), "2023-11-15T03:43:20.123+0530");
                assert_eq!(render(1_700_000_000_007), "2023-11-15T03:43:20.007+0530");
                assert_eq!(render(1_700_000_059_999), "2023-11-15T03:44:19.999+0530");
            }
            Ok("UTC") => {
                assert_eq!(render(1_700_000_000_000), "2023-11-14T22:13:20.000+0000");
                time_str_two_arg_form();
            }
            Ok(other) => panic!("unexpected child marker {other}"),
            Err(_) => {
                run_child_with_tz("XXX-5:30");
                run_child_with_tz("UTC");
            }
        }
    }

    fn time_str_two_arg_form() {
        // the 2-argument form takes the current time and has the same shape
        let mut buf = [0u8; 64];
        let sv = tr_logGetTimeStr__2(&mut buf);
        assert_eq!(sv.len(), "2023-11-14T22:13:20.000+0000".len());
        assert_eq!(sv[10], b'T');
        assert_eq!(sv[19], b'.');
    }
}

// BUG-69 (A38-LOG): the log level and message queue are process-global, so every test that changes them must hold
// `shim::gtest::global_state_lock()` for its body. This guard scans the test sources outside the in-flight files
// (session.rs bug14 tests and the fixtures are DEFERRED, see the A38 fixer note) and fails on a test that does not.
#[cfg(test)]
mod log_state_lock_guard_tests {
    fn unlocked_log_state_tests(file: &str, src: &str) -> Vec<String> {
        let lines: Vec<&str> = src.lines().collect();
        let mut bad = Vec::new();
        for (i, l) in lines.iter().enumerate() {
            let t = l.trim_start();
            if t.starts_with("//") || !(t.contains("tr_logSetQueueEnabled(true") || t.contains("tr_logSetLevel(")) {
                continue;
            }
            let start = (0..=i)
                .rev()
                .find(|&j| {
                    let h = lines[j].trim_start();
                    h.starts_with("fn ") || h.starts_with("pub fn ") || h.starts_with("TEST_F!(") || h.starts_with("TEST!(")
                })
                .unwrap_or(0);
            if !lines[start..=i].iter().any(|x| x.contains("global_state_lock")) {
                bad.push(format!("{}:{}: {}", file, i + 1, lines[start].trim()));
            }
        }
        bad.dedup();
        bad
    }

    #[test]
    fn every_log_state_test_holds_the_global_state_lock() {
        let mut bad = Vec::new();
        for (name, src) in [
            ("tests/torrents_test.rs", include_str!("tests/torrents_test.rs")),
            ("rpc_server.rs", include_str!("rpc_server.rs")),
            ("tests/port_forwarding_natpmp_test.rs", include_str!("tests/port_forwarding_natpmp_test.rs")),
            ("tests/torrent_files_test.rs", include_str!("tests/torrent_files_test.rs")),
            ("tests/torrent_metainfo_test.rs", include_str!("tests/torrent_metainfo_test.rs")),
            ("tests/c30_tor_regress.rs", include_str!("tests/c30_tor_regress.rs")),
            ("tests/c30_ses_regress.rs", include_str!("tests/c30_ses_regress.rs")),
            ("tests/announcer_test.rs", include_str!("tests/announcer_test.rs")),
        ] {
            bad.extend(unlocked_log_state_tests(name, src));
        }
        assert!(bad.is_empty(), "tests changing the log level/queue without global_state_lock: {bad:#?}");
    }
}
