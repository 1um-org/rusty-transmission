use std::os::fd::{AsRawFd, FromRawFd, OwnedFd};
use crate::*;
use std::ffi::{c_char, c_int, c_short, c_void};
//@ upstream: daemon/daemon-posix.cc
//| // This file Copyright © Mnemosyne LLC.
//| // It may be used under GPLv2 (SPDX: GPL-2.0-only), GPLv3 (SPDX: GPL-3.0-only),
//| // or any future license endorsed by Mnemosyne LLC.
//| // License text can be found in the licenses/ folder.
//|
//| #include <cassert>
// [no-equivalent: #include of C/C++ standard library]
//| #include <cerrno>
// [no-equivalent: #include of C/C++ standard library]
//| #include <csignal>
// [no-equivalent: #include of C/C++ standard library]
use libc;
//| #include <string_view>
// [no-equivalent: #include of C++ standard library]
//|
//| #include <fcntl.h>
// [no-equivalent: already imported]
//| #include <unistd.h> /* fork(), setsid(), chdir(), dup2(), close(), pipe() */
// [no-equivalent: already imported]
//|
//| #ifdef HAVE_SYS_SIGNALFD_H
// [no-equivalent: preprocessor directive]
//| #include <sys/signalfd.h>
// [no-equivalent: already imported]
//| #endif /* signalfd API */
// [no-equivalent: preprocessor directive]
//|
//| #include <event2/event.h>
use tr_libevent_sys::*;
//|
//| #include <fmt/format.h>
// [no-equivalent: replaced library fmt]
use libtransmission::shim::*;
use libtransmission::shim;
//|
//| #include <libtransmission/error.h>
use libtransmission::error::*;
//| #include <libtransmission/utils.h>
use libtransmission::utils::*;
//|
//| #include "daemon.h"
use crate::daemon::*;
//|
//| static void set_system_error(tr_error& error, int code, std::string_view message)
//| {
// [deviation: daemon_posix.004] format string closes its parenthesis (BUG-52, A14-B15)
fn set_system_error(error: &mut tr_error, code: i32, message: &[u8]) {
//|     error.set(code, fmt::format("{:s}: {:s} ({:d}", message, tr_strerror(code), code));
// [deviation: daemon_posix.001] fmt::format replaced by bformat! with shim::B for the byte-string arguments; `{:s}` and `{:d}` become `{}` (libraries.md §5.1)
// SAFETY: tr_strerror returns a NUL-terminated message that stays valid for this call.
    error.set(code, bformat!("{}: {} ({})", shim::B(message), shim::B(unsafe { shim::cstr_to_sv(tr_strerror(code)) }), code));
//| }
}
//|
//| #ifdef HAVE_SYS_SIGNALFD_H
// [no-equivalent: preprocessor directive]
//|
//| static void handle_signals(evutil_socket_t fd, short /*what*/, void* arg)
//| {
// SAFETY: libevent passes fd and arg as given to event_new() in setup_signals, and arg is the live tr_daemon that outlives the event.
unsafe extern "C" fn handle_signals(fd: shim::sys::evutil_socket_t, _what: c_short, arg: *mut c_void) {
//|     struct signalfd_siginfo fdsi;
    // SAFETY: signalfd_siginfo is a plain C struct for which the all-zero bit pattern is a valid value.
    let mut fdsi: libc::signalfd_siginfo = unsafe { std::mem::zeroed() };
//|     auto* const daemon = static_cast<tr_daemon*>(arg);
    let daemon = arg as *mut tr_daemon;
//|
//|     if (read(fd, &fdsi, sizeof(fdsi)) != sizeof(fdsi))
//|         assert("Error reading signal descriptor" && 0);
    // SAFETY: fd is the signalfd descriptor and fdsi is a live buffer of exactly the size passed to read().
    if (unsafe { libc::read(fd, &mut fdsi as *mut libc::signalfd_siginfo as *mut c_void, std::mem::size_of_val(&fdsi)) }) as usize != std::mem::size_of_val(&fdsi) {
// [deviation: daemon_posix.002] `assert(msg && 0)` becomes `debug_assert!(false, msg)`: the string-literal conjunct is always false, so the assert always fires in debug builds
        debug_assert!(false, "Error reading signal descriptor");
//|     else
//|     {
    } else {
//|         switch (fdsi.ssi_signo)
//|         {
        match fdsi.ssi_signo as c_int {
//|         case SIGHUP:
            libc::SIGHUP => {
//|             daemon->reconfigure();
                // SAFETY: daemon is the live tr_daemon passed to event_new() (the raw pointer setup_signals received); reconfigure takes the raw receiver, so no reference into the struct is live across the call.
                unsafe { tr_daemon::reconfigure(daemon); }
//|             break;
// [no-equivalent: trailing break; the match arm ends the case]
            }
//|         case SIGINT:
//|         case SIGTERM:
            libc::SIGINT | libc::SIGTERM => {
//|             daemon->stop();
                // SAFETY: daemon is the live tr_daemon passed to event_new() (the raw pointer setup_signals received); stop takes the raw receiver, so no reference into the struct is live across the call.
                unsafe { tr_daemon::stop(daemon); }
//|             break;
// [no-equivalent: trailing break; the match arm ends the case]
            }
//|         default:
            _ => {
//|             assert("Unexpected signal" && 0);
// [deviation: daemon_posix.003] `assert(msg && 0)` becomes `debug_assert!(false, msg)`, as daemon_posix.002
                debug_assert!(false, "Unexpected signal");
            }
//|         }
        }
//|     }
    }
//| }
}
//|
//| bool tr_daemon::setup_signals(struct event*& sig_ev)
//| {
impl tr_daemon {
    // SAFETY: the caller passes the live tr_daemon (raw receiver, D-070..D-072, D-081); the same raw pointer is stored as the signal event's callback argument, so it is never cast from a temporary `&mut`.
    pub(crate) unsafe fn setup_signals(this: *mut tr_daemon, sig_ev: &mut *mut event) -> bool {
//|     sigset_t mask = {};
    // SAFETY: sigset_t is a plain C bit set for which the all-zero bit pattern is the empty set.
    let mut mask: libc::sigset_t = unsafe { std::mem::zeroed() };
//|     struct event_base* base = ev_base_;
    // SAFETY: this is the live tr_daemon the caller passed; the read is a short place expression.
    let base: *mut event_base = unsafe { (*this).ev_base_ };
//|
//|     sigemptyset(&mask);
    // SAFETY: mask is a live sigset_t owned by this frame.
    unsafe { libc::sigemptyset(&mut mask); }
//|     sigaddset(&mask, SIGINT);
    // SAFETY: mask is a live sigset_t owned by this frame.
    unsafe { libc::sigaddset(&mut mask, libc::SIGINT); }
//|     sigaddset(&mask, SIGTERM);
    // SAFETY: mask is a live sigset_t owned by this frame.
    unsafe { libc::sigaddset(&mut mask, libc::SIGTERM); }
//|     sigaddset(&mask, SIGHUP);
    // SAFETY: mask is a live sigset_t owned by this frame.
    unsafe { libc::sigaddset(&mut mask, libc::SIGHUP); }
//|
//|     if (sigprocmask(SIG_BLOCK, &mask, nullptr) < 0)
//|         return false;
    // SAFETY: mask is a live sigset_t and a null old-mask pointer is allowed by sigprocmask().
    if unsafe { libc::sigprocmask(libc::SIG_BLOCK, &mask, std::ptr::null_mut()) } < 0 {
        return false;
    }
//|
//|     sigfd_ = signalfd(-1, &mask, 0);
    // SAFETY: mask is a live sigset_t; -1 asks signalfd() for a new descriptor.
    let sigfd = unsafe { libc::signalfd(-1, &mask, 0) };
//|     if (sigfd_ < 0)
//|         return false;
    if sigfd < 0 {
        return false;
    }
    // SAFETY: sigfd is a fresh descriptor returned by signalfd above and is owned by nothing else; sigfd_ is its only owner from now on.
    unsafe { (*this).sigfd_ = Some(OwnedFd::from_raw_fd(sigfd)) };
//|
//|     sig_ev = event_new(base, sigfd_, EV_READ | EV_PERSIST, handle_signals, this);
    // SAFETY: base is the live event base created in start(), this is the live tr_daemon the caller passed (stored as the callback argument, which outlives the event), and sigfd_ is read as a short place expression.
    *sig_ev = unsafe { event_new(base, (*this).sigfd_.as_ref().map_or(-1, |fd| fd.as_raw_fd()), (EV_READ | EV_PERSIST) as c_short, Some(handle_signals), this as *mut c_void) };
//|
//|     return sig_ev != nullptr && event_add(sig_ev, nullptr) >= 0;
    // SAFETY: *sig_ev is the event created above, or null, and the timeout argument may be null.
    return !(*sig_ev).is_null() && unsafe { event_add(*sig_ev, std::ptr::null()) } >= 0;
//| }
}
}
//|
//| #else /* no signalfd API, use evsignal */
// [no-equivalent-block: inactive configuration (HAVE_SYS_SIGNALFD_H)]
//|
//| namespace
//| {
//|
//| static void reconfigureMarshall(evutil_socket_t /*fd*/, short /*events*/, void* arg)
//| {
//|     static_cast<tr_daemon*>(arg)->reconfigure();
//| }
//|
//| static void stopMarshall(evutil_socket_t /*fd*/, short /*events*/, void* arg)
//| {
//|     static_cast<tr_daemon*>(arg)->stop();
//| }
//|
//| static bool setup_signal(
//|     struct event_base* base,
//|     struct event*& sig_ev,
//|     int sig,
//|     void (*callback)(evutil_socket_t, short, void*),
//|     void* arg)
//| {
//|     sig_ev = evsignal_new(base, sig, callback, arg);
//|
//|     return sig_ev != nullptr && evsignal_add(sig_ev, nullptr) >= 0;
//| }
//|
//| } // anonymous namespace
//|
//| bool tr_daemon::setup_signals(struct event*& sig_ev)
//| {
//|     return setup_signal(ev_base_, sig_ev, SIGHUP, reconfigureMarshall, this) &&
//|         setup_signal(ev_base_, sig_ev, SIGINT, stopMarshall, this) &&
//|         setup_signal(ev_base_, sig_ev, SIGTERM, stopMarshall, this);
//| }
//|
//| #endif /* HAVE_SYS_SIGNALFD_H */
// [no-equivalent: preprocessor directive]
//|
//| void tr_daemon::cleanup_signals(struct event* sig_ev) const
//| {
impl tr_daemon {
    // SAFETY: the caller passes the live tr_daemon (raw receiver, D-070..D-072, D-081); cleanup_signals is called from start() while the event loop's callbacks hold raw pointers to the same object.
    pub(crate) unsafe fn cleanup_signals(this: *mut tr_daemon, sig_ev: *mut event) {
//|     if (sig_ev != nullptr)
//|     {
        if !sig_ev.is_null() {
//|         event_del(sig_ev);
            // SAFETY: sig_ev is a live event from event_new() in setup_signals, freed only here.
            unsafe { event_del(sig_ev); }
//|         event_free(sig_ev);
            // SAFETY: sig_ev is a live event from event_new() in setup_signals, freed only here.
            unsafe { event_free(sig_ev); }
//|     }
        }
//|
//| #ifdef HAVE_SYS_SIGNALFD_H
// [no-equivalent: preprocessor directive]
//|     if (sigfd_ >= 0)
//|     {
        // SAFETY: this is the live tr_daemon the caller passed; the read is a short place expression.
        // SAFETY: this is the live tr_daemon the caller passed; taking sigfd_ drops the OwnedFd, which closes the descriptor exactly once.
        drop(unsafe { (*this).sigfd_.take() });
//|         close(sigfd_);
//|     }
//| #endif /* HAVE_SYS_SIGNALFD_H */
// [no-equivalent: preprocessor directive]
//| }
    }
}
//|
//| bool tr_daemon::spawn(bool foreground, int* exit_code, tr_error& error)
//| {
impl tr_daemon {
    // SAFETY: the caller passes the live tr_daemon (raw receiver, D-070..D-072, D-081); spawn runs start(), whose event loop re-enters the daemon through raw pointers.
    pub unsafe fn spawn(this: *mut tr_daemon, foreground: bool, exit_code: &mut i32, error: &mut tr_error) -> bool {
//|     *exit_code = 1;
        *exit_code = 1;
//|
//|     if (!foreground)
//|     {
        if !foreground {
//| #if defined(HAVE_DAEMON) && !defined(__APPLE__) && !defined(__UCLIBC__)
// [no-equivalent-block: inactive configuration (HAVE_DAEMON)]
//|
//|         if (daemon(true, false) == -1)
//|         {
//|             set_system_error(error, errno, "daemon() failed");
//|             return false;
//|         }
//|
//| #else
// [no-equivalent: preprocessor directive]
//|
//|         /* this is loosely based off of glibc's daemon() implementation
//|          * https://sourceware.org/git/?p=glibc.git;a=blob_plain;f=misc/daemon.c */
//|
//|         switch (fork())
//|         {
        // SAFETY: fork() takes no pointer arguments.
        match unsafe { libc::fork() } {
//|         case -1:
            -1 => {
//|             set_system_error(error, errno, "fork() failed");
                set_system_error(error, shim::errno(), b"fork() failed");
//|             return false;
                return false;
            }
//|
//|         case 0:
            0 => {
//|             break;
// [no-equivalent: trailing break; the match arm ends the case]
            }
//|
//|         default:
            _ => {
//|             *exit_code = 0;
                *exit_code = 0;
//|             return true;
                return true;
            }
//|         }
        }
//|
//|         if (setsid() == -1)
//|         {
        // SAFETY: setsid() takes no pointer arguments.
        if unsafe { libc::setsid() } == -1 {
//|             set_system_error(error, errno, "setsid() failed");
            set_system_error(error, shim::errno(), b"setsid() failed");
//|             return false;
            return false;
//|         }
        }
//|
//|         /*
//|         if (chdir("/") == -1)
//|         {
//|             set_system_error(error, errno, "chdir() failed");
//|             return false;
//|         }
//|         */
//|
//|         {
        {
//|             int const fd = open("/dev/null", O_RDWR, 0);
            // SAFETY: the byte string is a NUL-terminated path, and the flags and mode are plain integers.
            if !redirect_stdio(c"/dev/null", error) {
                return false;
            }
//|             dup2(fd, STDIN_FILENO);
//|             dup2(fd, STDOUT_FILENO);
//|             dup2(fd, STDERR_FILENO);
//|             close(fd);
//|         }
        }
//|
//| #endif
// [no-equivalent: preprocessor directive]
//|     }
        }
//|
//|     *exit_code = start(foreground);
        // SAFETY: this is the live tr_daemon the caller passed; start takes the raw receiver.
        *exit_code = unsafe { tr_daemon::start(this, foreground) };
//|
//|     return true;
        return true;
//| }
    }
}

/// Points stdin, stdout and stderr at `path` (BUG-52, A14-B16). Returns false and sets `error` when the file cannot be opened.
// [deviation: daemon_posix.005] stdio redirection reports a failed open (BUG-52, A14-B16)
fn redirect_stdio(path: &std::ffi::CStr, error: &mut tr_error) -> bool {
    // SAFETY: path is NUL-terminated; the flags and mode are plain integers.
    let fd: c_int = unsafe { libc::open(path.as_ptr(), libc::O_RDWR, 0) };
    if fd < 0 {
        set_system_error(error, libtransmission::shim::errno(), b"open(/dev/null) failed");
        return false;
    }
    for target in [libc::STDIN_FILENO, libc::STDOUT_FILENO, libc::STDERR_FILENO] {
        // SAFETY: fd is the descriptor opened above and is still open.
        unsafe { libc::dup2(fd, target) };
    }
    // SAFETY: fd is the descriptor opened above and is closed only here.
    unsafe { libc::close(fd) };
    true
}

#[cfg(test)]
mod error_tests {
    use super::*;

    // BUG-52 (A14-B15): the "fork() failed" message lost its closing parenthesis.
    #[test]
    fn set_system_error_closes_parenthesis() {
        let mut error = tr_error::new();
        set_system_error(&mut error, 12, b"fork() failed");
        assert!(error.message().ends_with(b"(12)"), "{:?}", String::from_utf8_lossy(error.message()));
    }

    // BUG-52 (A14-B16): a missing /dev/null must be reported, not ignored.
    #[test]
    fn redirect_stdio_reports_missing_path() {
        let mut error = tr_error::new();
        assert!(!redirect_stdio(c"/nonexistent-bug52/none", &mut error));
        assert!(!error.message().is_empty());
    }
}
