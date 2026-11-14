use crate::*;
use std::ffi::{c_char, c_short, c_void};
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
use tr_libevent_sys::*;
//| #include <event2/event.h>
// [no-equivalent: already imported]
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
    pub fn new(dirname: &[u8], callback: Watchdir__Callback, timer_maker: &mut dyn TimerMaker, evbase: *mut event_base) -> Box<Self> {
        let this_ptr: *mut Self = Box::into_raw(Box::new(Self {
            base: BaseWatchdir::new(dirname, callback, timer_maker),
            infd_: -1,
            inwd_: -1,
            event_: std::ptr::null_mut(),
        }));
//|         init(evbase);
        // SAFETY: this_ptr was leaked above and stays live until it is reclaimed at the end of this constructor; init runs before the object is handed out.
        unsafe { (*this_ptr).init(evbase) };
//|         scan();
        // SAFETY: this_ptr was leaked above and stays live until it is reclaimed at the end of this constructor; scan runs before the object is handed out.
        unsafe { (*this_ptr).base.scan() };
//|     }
        // SAFETY: this_ptr was leaked above and is reclaimed exactly once, here, as the returned box.
        unsafe { Box::from_raw(this_ptr) }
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
        if !self.event_.is_null() {
//|             bufferevent_disable(event_, EV_READ);
            // SAFETY: event_ is the live bufferevent created in init and not yet freed; libevent contract.
            unsafe { bufferevent_disable(self.event_, EV_READ as c_short) };
//|             bufferevent_free(event_);
            // SAFETY: event_ is the live bufferevent created in init and freed only here; libevent contract.
            unsafe { bufferevent_free(self.event_) };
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
            // SAFETY: tr_strerror returns a NUL-terminated static message.
            tr_logAddError!(shim::fmt_runtime(
                __!(b"Couldn't watch '{path}': {error} ({error_code})"),
                &[
                    ("path", &B(self.base.dirname()) as &dyn std::fmt::Display),
                    // SAFETY: tr_strerror returns a valid NUL-terminated string; cstr_to_sv only reads it
                    ("error", &B(unsafe { cstr_to_sv(tr_strerror(error_code)) }) as &dyn std::fmt::Display),
                    ("error_code", &error_code as &dyn std::fmt::Display),
                ]
            ));
//|             return;
            return;
//|         }
        }
//|
//|         inwd_ = inotify_add_watch(infd_, tr_pathbuf{ dirname() }, InotifyWatchMask | IN_ONLYDIR);
        // SAFETY: infd_ is the open inotify descriptor; the path is a NUL-terminated copy made by tr_pathbuf, alive for the call.
        self.inwd_ = unsafe { libc::inotify_add_watch(self.infd_, tr_pathbuf::new__2((&self.base.dirname(),)).operator_auto() as *const c_char, Self::InotifyWatchMask | libc::IN_ONLYDIR) };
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
            // SAFETY: tr_strerror returns a NUL-terminated static message.
            tr_logAddError!(shim::fmt_runtime(
                __!(b"Couldn't watch '{path}': {error} ({error_code})"),
                &[
                    ("path", &B(self.base.dirname()) as &dyn std::fmt::Display),
                    // SAFETY: tr_strerror returns a valid NUL-terminated string; cstr_to_sv only reads it
                    ("error", &B(unsafe { cstr_to_sv(tr_strerror(error_code)) }) as &dyn std::fmt::Display),
                    ("error_code", &error_code as &dyn std::fmt::Display),
                ]
            ));
//|             return;
            return;
//|         }
        }
//|
//|         event_ = bufferevent_socket_new(evbase, infd_, 0);
        // SAFETY: evbase is the live event_base given to the constructor and infd_ is an open descriptor; libevent contract.
        self.event_ = unsafe { bufferevent_socket_new(evbase, self.infd_, 0) };
//|         if (event_ == nullptr)
//|         {
        if self.event_.is_null() {
//|             auto const error_code = errno;
            let error_code = errno();
//|             tr_logAddError(
//|                 fmt::format(
//|                     fmt::runtime(_("Couldn't watch '{path}': {error} ({error_code})")),
//|                     fmt::arg("path", dirname()),
//|                     fmt::arg("error", tr_strerror(error_code)),
//|                     fmt::arg("error_code", error_code)));
            // [deviation: watchdir_inotify.003]
            // SAFETY: tr_strerror returns a NUL-terminated static message.
            tr_logAddError!(shim::fmt_runtime(
                __!(b"Couldn't watch '{path}': {error} ({error_code})"),
                &[
                    ("path", &B(self.base.dirname()) as &dyn std::fmt::Display),
                    // SAFETY: tr_strerror returns a valid NUL-terminated string; cstr_to_sv only reads it
                    ("error", &B(unsafe { cstr_to_sv(tr_strerror(error_code)) }) as &dyn std::fmt::Display),
                    ("error_code", &error_code as &dyn std::fmt::Display),
                ]
            ));
//|             return;
            return;
//|         }
        }
//|
//|         // guarantees at least the sizeof an inotify event will be available in the event buffer
//|         bufferevent_setwatermark(event_, EV_READ, sizeof(struct inotify_event), 0);
        // SAFETY: event_ is the live bufferevent created above; libevent contract.
        unsafe { bufferevent_setwatermark(self.event_, EV_READ as c_short, std::mem::size_of::<libc::inotify_event>(), 0) };
//|         bufferevent_setcb(event_, onInotifyEvent, nullptr, nullptr, this);
        // SAFETY: event_ is live and this object outlives it, since the destructor frees the event before the object is released; libevent contract.
        unsafe { bufferevent_setcb(self.event_, Some(Self::onInotifyEvent), None, None, self as *mut Self as *mut c_void) };
//|         bufferevent_enable(event_, EV_READ);
        // SAFETY: event_ is the live bufferevent created above; libevent contract.
        unsafe { bufferevent_enable(self.event_, EV_READ as c_short) };
//|     }
    } }
//|
//|     static void onInotifyEvent(struct bufferevent* event, void* vself)
//|     {
impl INotifyWatchdir {
    // SAFETY: vself is the INotifyWatchdir given to bufferevent_setcb in init, which stays live while its event does.
    pub unsafe extern "C" fn onInotifyEvent(event: *mut bufferevent, vself: *mut c_void) {
//|         static_cast<INotifyWatchdir*>(vself)->handleInotifyEvent(event);
        (*(vself as *mut INotifyWatchdir)).handleInotifyEvent(event);
//|     }
    } }
//|
//|     void handleInotifyEvent(struct bufferevent* event)
//|     {
impl INotifyWatchdir {
    fn handleInotifyEvent(&mut self, event: *mut bufferevent) {
//|         auto ev = inotify_event{};
        // SAFETY: inotify_event is a plain C struct for which all-zero is a valid value.
        let mut ev: libc::inotify_event = unsafe { std::mem::zeroed() };
//|         auto name = std::string{};
        let mut name: Vec<u8> = Vec::new();
//|
//|         // Read the size of the struct excluding name into buf.
//|         // Guaranteed to have at least sizeof(ev) available.
//|         auto nread = size_t{};
        let mut nread: usize = 0usize;
//|         while ((nread = bufferevent_read(event, &ev, sizeof(ev))) != 0)
//|         {
        // SAFETY: event is the live bufferevent given to this callback, and ev is a writable local of exactly the read size.
        while { nread = unsafe { bufferevent_read(event, &mut ev as *mut libc::inotify_event as *mut c_void, std::mem::size_of::<libc::inotify_event>()) }; nread != 0 } {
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
                // SAFETY: tr_strerror returns a NUL-terminated static message.
                tr_logAddError!(shim::fmt_runtime(
                    __!(b"Couldn't read event: {error} ({error_code})"),
                    &[
                        // SAFETY: tr_strerror returns a valid NUL-terminated string; cstr_to_sv only reads it
                        ("error", &B(unsafe { cstr_to_sv(tr_strerror(error_code)) }) as &dyn std::fmt::Display),
                        ("error_code", &error_code as &dyn std::fmt::Display),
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
                        ("expected_size", &std::mem::size_of::<libc::inotify_event>() as &dyn std::fmt::Display),
                        ("actual_size", &nread as &dyn std::fmt::Display),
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
            // SAFETY: name has room for ev.len bytes, which is the size requested from the read.
            nread = unsafe { bufferevent_read(event, name.as_mut_ptr() as *mut c_void, ev.len as usize) };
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
                // SAFETY: tr_strerror returns a NUL-terminated static message.
                tr_logAddError!(shim::fmt_runtime(
                    __!(b"Couldn't read filename: {error} ({error_code})"),
                    &[
                        // SAFETY: tr_strerror returns a valid NUL-terminated string; cstr_to_sv only reads it
                        ("error", &B(unsafe { cstr_to_sv(tr_strerror(error_code)) }) as &dyn std::fmt::Display),
                        ("error_code", &error_code as &dyn std::fmt::Display),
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
                tr_logAddError!(shim::fmt_runtime(
                    __!(b"Couldn't read filename: expected {expected_size}, got {actual_size}"),
                    &[
                        ("expected_size", &std::mem::size_of::<libc::inotify_event>() as &dyn std::fmt::Display),
                        ("actual_size", &nread as &dyn std::fmt::Display),
                    ]
                ));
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
struct INotifyWatchdir {
    // [deviation: watchdir_inotify.009]
    base: Box<BaseWatchdir>,
    infd_: i32,
    inwd_: i32,
    event_: *mut bufferevent,
}
impl Watchdir for INotifyWatchdir {
    fn dirname(&self) -> &[u8] {
        self.base.dirname()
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
        return Some(INotifyWatchdir::new(dirname, callback, timer_maker, evbase));
//| }
    } }
//|
//| } // namespace libtransmission
// [no-equivalent: namespace flattened]
