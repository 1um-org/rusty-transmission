use crate::*;
/// The "Couldn't watch '{path}': {error} ({error_code})" error log of the constructor's three failure steps (a macro so each call keeps its own logged line).
macro_rules! log_watch_error {
    ($dirname:expr, $error_code:expr) => {{
        let error_str = errno_message($error_code);
        tr_logAddError!(shim::fmt_runtime(__!(b"Couldn't watch '{path}': {error} ({error_code})"), &[("path", &B($dirname)), ("error", &B(&error_str)), ("error_code", &$error_code)]));
    }};
}
use std::ffi::{c_char, c_void};
//@ upstream: libtransmission/watchdir-inotify.cc
//| // This file Copyright © Mnemosyne LLC.
//| // It may be used under GPLv2 (SPDX: GPL-2.0-only), GPLv3 (SPDX: GPL-3.0-only),
//| // or any future license endorsed by Mnemosyne LLC.
//| // License text can be found in the licenses/ folder.
//|
//| #include <cerrno>
// [no-equivalent: #include of C/C++ standard library]
use libc;
use crate::timer::*;
//| #include <cstddef>
// [no-equivalent: #include of C/C++ standard library]
//| #include <cstdint> // uint32_t
// [no-equivalent: #include of C/C++ standard library]
//| #include <memory>
// [no-equivalent: #include of C++ standard library]
//| #include <string>
// [no-equivalent: #include of C++ standard library]
//| #include <string_view>
// [no-equivalent: #include of C++ standard library]
//| #include <utility>
// [no-equivalent: #include of C++ standard library]
//|
//| #include <unistd.h> /* close() */
// [no-equivalent: already imported]
//|
//| #include <sys/inotify.h>
// [no-equivalent: already imported]
//|
//| #include <event2/bufferevent.h>
// [deviation: watchdir_inotify.011] the bufferevent becomes an FdWatch on the base's mio bridge
use crate::timer_ev::FdWatch;
//| #include <event2/event.h>
use crate::ev_loop::evcompat::event_base;
//|
//| #include <fmt/format.h>
// [no-equivalent: replaced library fmt]
use crate::shim::*;
//|
//| #define LIBTRANSMISSION_WATCHDIR_MODULE
// [no-equivalent: preprocessor directive]
//|
//| #include "libtransmission/log.h"
use crate::log::*;
//| #include "libtransmission/tr-assert.h"
use crate::tr_assert::*;
//| #include "libtransmission/tr-strbuf.h"
use crate::tr_strbuf::*;
//| #include "libtransmission/utils.h"
use crate::utils::*;
//| #include "libtransmission/watchdir.h"
use crate::watchdir::*;
//| #include "libtransmission/watchdir-base.h"
use crate::watchdir_base::r#impl::*;
use crate::watchdir_generic::Leaked;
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
//| namespace
// [no-equivalent: anonymous namespace; items are private]
//| {
// [no-equivalent: anonymous namespace; items are private]
//| class INotifyWatchdir final : public impl::BaseWatchdir
//| {
//| private:
// [no-equivalent: access specifier]
//|     static auto constexpr InotifyWatchMask = uint32_t{ IN_CLOSE_WRITE | IN_MOVED_TO | IN_CREATE };
impl INotifyWatchdir {
    const InotifyWatchMask: u32 = libc::IN_CLOSE_WRITE | libc::IN_MOVED_TO | libc::IN_CREATE;
}
//|
//| public:
// [no-equivalent: access specifier]
//|     INotifyWatchdir(std::string_view dirname, Callback callback, TimerMaker& timer_maker, event_base* evbase)
//|         : BaseWatchdir{ dirname, std::move(callback), timer_maker }
//|     {
impl INotifyWatchdir {
    pub fn new(dirname: &[u8], callback: Watchdir__Callback, timer_maker: &mut dyn TimerMaker, evbase: *mut event_base) -> Leaked<Self> {
        // [p6-fix: BUG-38] the object lives in a never-moved allocation owned by Leaked (the FdWatch callback holds its address); it is not re-boxed before Drop
        let this = Leaked::new(Self {
            base: BaseWatchdir::new(dirname, callback, timer_maker),
            infd_: -1,
            inwd_: -1,
            watch_: None,
            input_: Vec::new(),
        });
        let this_ptr: *mut Self = this.as_ptr();
//|         init(evbase);
        // SAFETY: this_ptr addresses the Leaked allocation, live for the whole constructor; init and scan run before the object is handed out.
        unsafe {
            (*this_ptr).init(evbase);
//|         scan();
            (*this_ptr).base.scan();
        }
//|     }
        this
    } }
//|
//|     INotifyWatchdir(INotifyWatchdir&&) = delete;
// [no-equivalent: deleted special member]
//|     INotifyWatchdir(INotifyWatchdir const&) = delete;
// [no-equivalent: deleted special member]
//|     INotifyWatchdir& operator=(INotifyWatchdir&&) = delete;
// [no-equivalent: deleted special member]
//|     INotifyWatchdir& operator=(INotifyWatchdir const&) = delete;
// [no-equivalent: deleted special member]
//|
//|     ~INotifyWatchdir() override
//|     {
impl Drop for INotifyWatchdir {
    fn drop(&mut self) {
//|         if (event_ != nullptr)
//|         {
        if self.watch_.is_some() {
//|             bufferevent_disable(event_, EV_READ);
//|             bufferevent_free(event_);
            // [deviation: watchdir_inotify.013] dropping the FdWatch deregisters the fd (before it is closed below) and stops the callback
            self.watch_ = None;
//|         }
        }
//|
//|         if (infd_ != -1)
//|         {
        if self.infd_ != -1 {
//|             if (inwd_ != -1)
//|             {
            if self.inwd_ != -1 {
//|                 inotify_rm_watch(infd_, inwd_);
                // SAFETY: infd_ is the open inotify descriptor and inwd_ its watch, both owned by this object.
                unsafe { libc::inotify_rm_watch(self.infd_, self.inwd_) };
//|             }
            }
//|
//|             close(infd_);
            // SAFETY: infd_ is an open descriptor owned by this object and closed only here.
            unsafe { libc::close(self.infd_) };
//|         }
        }
//|     }
    } }
//|
//| private:
// [no-equivalent: access specifier]
//|     void init(struct event_base* evbase)
//|     {
// The text of an errno value: tr_strerror (owned strerror_r text since BUG-44)
fn errno_message(code: i32) -> Vec<u8> {
    tr_strerror(code)
}
impl INotifyWatchdir {
    fn init(&mut self, evbase: *mut event_base) {
//|         infd_ = inotify_init();
        // SAFETY: inotify_init takes no pointer arguments; libc contract.
        self.infd_ = unsafe { libc::inotify_init() };
//|         if (infd_ == -1)
//|         {
        if self.infd_ == -1 {
//|             auto const error_code = errno;
            let error_code = errno();
//|             tr_logAddError(
//|                 fmt::format(
//|                     fmt::runtime(_("Couldn't watch '{path}': {error} ({error_code})")),
//|                     fmt::arg("path", dirname()),
//|                     fmt::arg("error", tr_strerror(error_code)),
//|                     fmt::arg("error_code", error_code)));
            // [deviation: watchdir_inotify.001]
            log_watch_error!(self.base.dirname(), error_code);
//|             return;
            return;
//|         }
        }
//|
//|         inwd_ = inotify_add_watch(infd_, tr_pathbuf{ dirname() }, InotifyWatchMask | IN_ONLYDIR);
        // SAFETY: infd_ is the open inotify descriptor; the path is a NUL-terminated copy made by tr_pathbuf, alive for the call.
        self.inwd_ = unsafe { libc::inotify_add_watch(self.infd_, tr_pathbuf::from_parts(&[&self.base.dirname()]).c_str().as_ptr(), Self::InotifyWatchMask | libc::IN_ONLYDIR) };
//|         if (inwd_ == -1)
//|         {
        if self.inwd_ == -1 {
//|             auto const error_code = errno;
            let error_code = errno();
//|             tr_logAddError(
//|                 fmt::format(
//|                     fmt::runtime(_("Couldn't watch '{path}': {error} ({error_code})")),
//|                     fmt::arg("path", dirname()),
//|                     fmt::arg("error", tr_strerror(error_code)),
//|                     fmt::arg("error_code", error_code)));
            // [deviation: watchdir_inotify.002]
            log_watch_error!(self.base.dirname(), error_code);
//|             return;
            return;
//|         }
        }
//|
//|         event_ = bufferevent_socket_new(evbase, infd_, 0);
        // [deviation: watchdir_inotify.011] one FdWatch (persistent READ) replaces bufferevent_socket_new, setwatermark, setcb and enable; the read, the low watermark and the user callback are in onInotifyEvent
        // INVARIANT: this_addr is this object in its never-moved Leaked allocation; the watch holding it is a field of the same object and is dropped before it is freed.
        let this_addr = self as *mut Self as usize;
        self.watch_ = FdWatch::new(
            evbase,
            self.infd_,
            Box::new(move |_fd| {
                // SAFETY: this_addr is this object in its never-moved Leaked allocation (BUG-38); Drop drops the watch before the object is freed, and the callback runs only on the loop thread while the watch exists, with no other reference to the object in use (as upstream's bufferevent_setcb(.., this)).
                unsafe { (*(this_addr as *mut INotifyWatchdir)).onInotifyEvent() }
            }),
        );
//|         if (event_ == nullptr)
//|         {
        // [deviation: watchdir_inotify.014] the null bufferevent check is the failed registration (null base, or epoll refused the fd)
        if self.watch_.is_none() {
//|             auto const error_code = errno;
            let error_code = errno();
//|             tr_logAddError(
//|                 fmt::format(
//|                     fmt::runtime(_("Couldn't watch '{path}': {error} ({error_code})")),
//|                     fmt::arg("path", dirname()),
//|                     fmt::arg("error", tr_strerror(error_code)),
//|                     fmt::arg("error_code", error_code)));
            // [deviation: watchdir_inotify.003]
            log_watch_error!(self.base.dirname(), error_code);
//|             return;
            return;
//|         }
        }
//|
//|         // guarantees at least the sizeof an inotify event will be available in the event buffer
//|         bufferevent_setwatermark(event_, EV_READ, sizeof(struct inotify_event), 0);
        // [deviation: watchdir_inotify.011] the low watermark is the check in on_input
//|         bufferevent_setcb(event_, onInotifyEvent, nullptr, nullptr, this);
        // [deviation: watchdir_inotify.011] the callback is the FdWatch closure above
//|         bufferevent_enable(event_, EV_READ);
        // [deviation: watchdir_inotify.011] the FdWatch is registered (enabled) where it is made, above
//|     }
    } }
//|
//|     static void onInotifyEvent(struct bufferevent* event, void* vself)
//|     {
impl INotifyWatchdir {
    // [deviation: watchdir_inotify.011] called by the FdWatch closure on readiness: first the bufferevent_readcb step (read_ready), then the user callback at the low watermark
    fn onInotifyEvent(&mut self) {
        if !self.read_ready() {
            return;
        }
//|         static_cast<INotifyWatchdir*>(vself)->handleInotifyEvent(event);
        self.handleInotifyEvent();
//|     }
    }
    // Rust-only (RW-31c W1, DEV watchdir_inotify.011): libevent's bufferevent_readcb (bufferevent_sock.c:149-225) for this
    // bufferevent (no high watermark, no rate limit, no eventcb): one read of at most 4096 bytes (max_single_read is
    // MAX_SINGLE_READ_DEFAULT, bufferevent_ratelim.c:182, but evbuffer_read caps it at EVBUFFER_MAX_READ = 4096,
    // buffer.c:2209, 2304-2308); a retriable error (EINTR, EAGAIN) or a refused connection
    // leaves the watch as it is; EOF or another error disables reading (bufferevent_disable(EV_READ)); otherwise the bytes are
    // buffered and true is returned when the low watermark is reached (bufferevent_trigger_nolock_).
    fn read_ready(&mut self) -> bool {
        let mut buf = [0u8; MAX_SINGLE_READ];
        // SAFETY: infd_ is the open inotify descriptor owned by this object; buf is a writable local of exactly the length passed.
        let res = unsafe { libc::read(self.infd_, buf.as_mut_ptr() as *mut c_void, buf.len()) };
        if res < 0 {
            let err = errno();
            if err == libc::EINTR || err == libc::EAGAIN || err == libc::EWOULDBLOCK || err == libc::ECONNREFUSED {
                return false;
            }
            self.watch_ = None;
            return false;
        }
        if res == 0 {
            self.watch_ = None;
            return false;
        }
        self.on_input(&buf[..res as usize])
    }
    // Rust-only (DEV watchdir_inotify.011): the input evbuffer takes the bytes; true at the low watermark (sizeof(inotify_event), bufferevent-internal.h:409-411)
    fn on_input(&mut self, bytes: &[u8]) -> bool {
        self.input_.extend_from_slice(bytes);
        self.input_.len() >= std::mem::size_of::<libc::inotify_event>()
    }
    // Rust-only (DEV watchdir_inotify.012): bufferevent_read: drains up to out.len() bytes from the front of the input buffer and returns the count (0 when empty)
    fn read_input(&mut self, out: &mut [u8]) -> usize {
        let n = out.len().min(self.input_.len());
        out[..n].copy_from_slice(&self.input_[..n]);
        self.input_.drain(..n);
        n
    }
}
// one bufferevent_readcb read: max_single_read (MAX_SINGLE_READ_DEFAULT, bufferevent_ratelim.c:182) capped by evbuffer_read
// at EVBUFFER_MAX_READ (buffer.c:2209, 2304-2308)
const MAX_SINGLE_READ: usize = 4096;
//|
//|     void handleInotifyEvent(struct bufferevent* event)
//|     {
impl INotifyWatchdir {
    fn handleInotifyEvent(&mut self) {
//|         auto ev = inotify_event{};
        let mut ev: libc::inotify_event = libc::inotify_event { wd: 0, mask: 0, cookie: 0, len: 0 };
//|         auto name = std::string{};
        let mut name: Vec<u8> = Vec::new();
//|
//|         // Read the size of the struct excluding name into buf.
//|         // Guaranteed to have at least sizeof(ev) available.
//|         auto nread = size_t{};
        let mut nread: usize = 0usize;
//|         while ((nread = bufferevent_read(event, &ev, sizeof(ev))) != 0)
//|         {
        // [deviation: watchdir_inotify.012] the header is drained from the owned input buffer and decoded field by field
        let mut header = [0u8; std::mem::size_of::<libc::inotify_event>()];
        while {
            nread = self.read_input(&mut header);
            if nread == header.len() {
                ev = decode_inotify_event(&header);
            }
            nread != 0
        } {
//|             if (nread == (size_t)-1)
//|             {
            if nread == usize::MAX {
//|                 auto const error_code = errno;
                let error_code = errno();
//|                 tr_logAddError(
//|                     fmt::format(
//|                         fmt::runtime(_("Couldn't read event: {error} ({error_code})")),
//|                         fmt::arg("error", tr_strerror(error_code)),
//|                         fmt::arg("error_code", error_code)));
                // [deviation: watchdir_inotify.004]
                let error_str = errno_message(error_code);
                tr_logAddError!(shim::fmt_runtime(
                    __!(b"Couldn't read event: {error} ({error_code})"),
                    &[
                        ("error", &B(&error_str)),
                        ("error_code", &error_code),
                    ]
                ));
//|                 break;
                break;
//|             }
            }
//|
//|             if (nread != sizeof(ev))
//|             {
            if nread != std::mem::size_of::<libc::inotify_event>() {
//|                 tr_logAddError(
//|                     fmt::format(
//|                         fmt::runtime(_("Couldn't read event: expected {expected_size}, got {actual_size}")),
//|                         fmt::arg("expected_size", sizeof(ev)),
//|                         fmt::arg("actual_size", nread)));
                // [deviation: watchdir_inotify.005]
                tr_logAddError!(shim::fmt_runtime(
                    __!(b"Couldn't read event: expected {expected_size}, got {actual_size}"),
                    &[
                        ("expected_size", &std::mem::size_of::<libc::inotify_event>()),
                        ("actual_size", &nread),
                    ]
                ));
//|                 break;
                break;
//|             }
            }
//|
//|             TR_ASSERT(ev.wd == inwd_);
            TR_ASSERT!(ev.wd == self.inwd_);
//|             TR_ASSERT((ev.mask & InotifyWatchMask) != 0);
            TR_ASSERT!((ev.mask & Self::InotifyWatchMask) != 0);
//|             TR_ASSERT(ev.len > 0);
            TR_ASSERT!(ev.len > 0);
//|
//|             // consume entire name into buffer
//|             name.resize(ev.len);
            name.resize(ev.len as usize, 0);
//|             nread = bufferevent_read(event, name.data(), ev.len);
            // [deviation: watchdir_inotify.012]
            nread = self.read_input(&mut name);
//|             if (nread == static_cast<size_t>(-1))
//|             {
            if nread == usize::MAX {
//|                 auto const error_code = errno;
                let error_code = errno();
//|                 tr_logAddError(
//|                     fmt::format(
//|                         fmt::runtime(_("Couldn't read filename: {error} ({error_code})")),
//|                         fmt::arg("error", tr_strerror(error_code)),
//|                         fmt::arg("error_code", error_code)));
                // [deviation: watchdir_inotify.006]
                let error_str = errno_message(error_code);
                tr_logAddError!(shim::fmt_runtime(
                    __!(b"Couldn't read filename: {error} ({error_code})"),
                    &[
                        ("error", &B(&error_str)),
                        ("error_code", &error_code),
                    ]
                ));
//|                 break;
                break;
//|             }
            }
//|
//|             if (nread != ev.len)
//|             {
            if nread != ev.len as usize {
//|                 tr_logAddError(
//|                     fmt::format(
//|                         fmt::runtime(_("Couldn't read filename: expected {expected_size}, got {actual_size}")),
//|                         fmt::arg("expected_size", sizeof(ev)),
//|                         fmt::arg("actual_size", nread)));
                // [deviation: watchdir_inotify.007]
                // [deviation: watchdir_inotify.010] [p6-fix: BUG-38] the expected size of the name is ev.len (upstream passes sizeof(ev)); the message is built by filename_short_read_message
                tr_logAddError!(filename_short_read_message(ev.len as usize, nread));
//|                 break;
                break;
//|             }
            }
//|
//|             // NB: `name` may have extra trailing zeroes from inotify;
//|             // pass the c_str() so that processFile gets the right strlen
//|             processFile(std::data(name));
            // [deviation: watchdir_inotify.008]
            let name_len = name.iter().position(|&b| b == 0).unwrap_or(name.len());
            self.base.processFile(&name[..name_len]);
//|         }
        }
//|     }
    } }
//|
//|     int infd_ = -1;
// [no-equivalent: field; see struct INotifyWatchdir below]
//|     int inwd_ = -1;
// [no-equivalent: field; see struct INotifyWatchdir below]
//|     struct bufferevent* event_ = nullptr;
// [no-equivalent: field; see struct INotifyWatchdir below]
//| };
// Rust-only (DEV watchdir_inotify.012): struct inotify_event's fixed part (wd, mask, cookie, len; native byte order) from the bytes bufferevent_read copied into it
fn decode_inotify_event(b: &[u8; std::mem::size_of::<libc::inotify_event>()]) -> libc::inotify_event {
    let word = |i: usize| [b[i], b[i + 1], b[i + 2], b[i + 3]];
    libc::inotify_event {
        wd: i32::from_ne_bytes(word(0)),
        mask: u32::from_ne_bytes(word(4)),
        cookie: u32::from_ne_bytes(word(8)),
        len: u32::from_ne_bytes(word(12)),
    }
}
// Rust-only (BUG-38, DISKIO-B11): the message of a short read of an event's file name.
pub(crate) fn filename_short_read_message(expected_size: usize, actual_size: usize) -> Vec<u8> {
    shim::fmt_runtime(
        __!(b"Couldn't read filename: expected {expected_size}, got {actual_size}"),
        &[
            ("expected_size", &expected_size),
            ("actual_size", &actual_size),
        ],
    )
}
// SAFETY (drop thread): an INotifyWatchdir must be dropped on the loop thread or after the loop has stopped. A drop off the
// loop thread while the loop runs would race the `&mut self` of the watch callback and the EOF drop of the watch. All
// current owners do so: daemon.rs:860 drops it after dispatch returned, and the tests drop it on their own loop thread.
#[repr(C)]
struct INotifyWatchdir {
    // [deviation: watchdir_inotify.009]
    base: Leaked<BaseWatchdir>,
    infd_: i32,
    inwd_: i32,
    // [deviation: watchdir_inotify.011] event_ becomes the bridge watch plus the bufferevent's input buffer
    watch_: Option<FdWatch>,
    input_: Vec<u8>,
}
// RW-31c W1 test hook: a native watchdir whose input buffer the test feeds directly (the low-watermark rule)
#[cfg(test)]
pub(crate) struct InotifyWatchdirTestHandle(Leaked<INotifyWatchdir>);
#[cfg(test)]
impl InotifyWatchdirTestHandle {
    pub(crate) fn new(dirname: &[u8], callback: Watchdir__Callback, timer_maker: &mut dyn TimerMaker, evbase: *mut event_base) -> Self {
        InotifyWatchdirTestHandle(INotifyWatchdir::new(dirname, callback, timer_maker, evbase))
    }
    pub(crate) fn inwd(&self) -> i32 {
        self.0.inwd_
    }
    // the bytes as if one read returned them; true when the user callback step ran (low watermark reached)
    pub(crate) fn feed(&mut self, bytes: &[u8]) -> bool {
        if !self.0.on_input(bytes) {
            return false;
        }
        self.0.handleInotifyEvent();
        true
    }
    pub(crate) fn buffered(&self) -> usize {
        self.0.input_.len()
    }
}
impl Watchdir for Leaked<INotifyWatchdir> {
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
//| std::unique_ptr<Watchdir> Watchdir::create(
//|     std::string_view dirname,
//|     Callback callback,
//|     libtransmission::TimerMaker& timer_maker,
//|     event_base* evbase)
//| {
impl dyn Watchdir {
    pub fn create(dirname: &[u8], callback: Watchdir__Callback, timer_maker: &mut dyn TimerMaker, evbase: *mut event_base) -> Option<Box<dyn Watchdir>> {
//|     return std::make_unique<INotifyWatchdir>(dirname, std::move(callback), timer_maker, evbase);
        return Some(Box::new(INotifyWatchdir::new(dirname, callback, timer_maker, evbase)));
//| }
    } }
//|
//| } // namespace libtransmission
// [no-equivalent: namespace flattened]
