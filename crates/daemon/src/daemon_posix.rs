//@ rewritten-from: daemon/daemon-posix.cc
// RW-25: signal handling and daemonizing for the POSIX daemon. The signal fd is an `OwnedFd` inside `SigGuard`, which also
// owns the libevent signal event; `spawn` returns a Result. Crate choice: std first (File, OpenOptions, OwnedFd); fork,
// setsid and dup2 have no std equivalent and rustix is not adopted in this project (D-3000, D-6440), so each is one small
// safe wrapper over the vendored libc.
use crate::daemon::*;
use libtransmission::error::*;
use libtransmission::shim;
use libtransmission::shim::*;
use libtransmission::utils::*;
use std::ffi::{c_int, c_short, c_void};
use std::os::fd::{AsRawFd, FromRawFd, OwnedFd};
use tr_libevent_sys::*;

// [deviation: daemon_posix.004] format string closes its parenthesis (BUG-52, A14-B15)
fn set_system_error(error: &mut tr_error, code: i32, message: &[u8]) {
    // [deviation: daemon_posix.001] fmt::format replaced by bformat! with shim::B for the byte-string arguments; `{:s}` and `{:d}` become `{}` (libraries.md §5.1)
    error.set(code, bformat!("{}: {} ({})", shim::B(message), shim::B(&tr_strerror(code)), code));
}

/// Reads one signal from the signalfd; libevent calls this when the descriptor is readable. `arg` is the DaemonRt.
// SAFETY: libevent passes fd and arg as given to event_new() in setup_signals; arg is the DaemonRt in its stable Box, which outlives the event.
unsafe extern "C" fn handle_signals_cb(fd: shim::sys::evutil_socket_t, _what: c_short, arg: *mut c_void) {
    let rt = &*(arg as *const DaemonRt);
    // struct signalfd_siginfo is 128 bytes and starts with the u32 ssi_signo.
    let mut buf = [0u8; 128];
    // SAFETY: fd is the signalfd descriptor and buf is a live buffer of exactly the length passed to read().
    let n = unsafe { libc::read(fd, buf.as_mut_ptr() as *mut c_void, buf.len()) };
    if n as usize != buf.len() {
        // [deviation: daemon_posix.002] `assert(msg && 0)` becomes `debug_assert!(false, msg)`: the string-literal conjunct is always false, so the assert always fires in debug builds
        debug_assert!(false, "Error reading signal descriptor");
    } else {
        match u32::from_ne_bytes([buf[0], buf[1], buf[2], buf[3]]) as c_int {
            libc::SIGHUP => rt.reconfigure(),
            libc::SIGINT | libc::SIGTERM => rt.stop(),
            _ => {
                // [deviation: daemon_posix.003] `assert(msg && 0)` becomes `debug_assert!(false, msg)`, as daemon_posix.002
                debug_assert!(false, "Unexpected signal");
            }
        }
    }
}

const _: () = assert!(std::mem::size_of::<libc::signalfd_siginfo>() == 128);

/// The signal descriptor and its libevent event. Dropping deletes and frees the event, then closes the descriptor once.
pub(crate) struct SigGuard {
    pub(crate) ev: *mut event,
    pub(crate) fd: OwnedFd,
}

impl Drop for SigGuard {
    fn drop(&mut self) {
        if !self.ev.is_null() {
            // SAFETY: ev is a live event from event_new() in setup_signals, deleted and freed only here.
            unsafe {
                event_del(self.ev);
                event_free(self.ev);
            }
        }
    }
}

/// Blocks SIGINT, SIGTERM and SIGHUP and returns a descriptor that reads them.
fn open_signal_fd() -> Result<OwnedFd, i32> {
    // SAFETY: mask is a live sigset_t owned by this frame (the all-zero bit pattern is a valid value, and sigemptyset initialises it); a null old-mask pointer is allowed by sigprocmask().
    let mask = unsafe {
        let mut mask: libc::sigset_t = std::mem::zeroed();
        libc::sigemptyset(&mut mask);
        for sig in [libc::SIGINT, libc::SIGTERM, libc::SIGHUP] {
            libc::sigaddset(&mut mask, sig);
        }
        if libc::sigprocmask(libc::SIG_BLOCK, &mask, std::ptr::null_mut()) < 0 {
            return Err(shim::errno());
        }
        mask
    };
    // SAFETY: mask is a live sigset_t; -1 asks signalfd() for a new descriptor.
    let sigfd = unsafe { libc::signalfd(-1, &mask, 0) };
    if sigfd < 0 {
        return Err(shim::errno());
    }
    // SAFETY: sigfd is a fresh descriptor returned by signalfd above and is owned by nothing else.
    Ok(unsafe { OwnedFd::from_raw_fd(sigfd) })
}

/// Blocks the signals, opens the signal fd and registers its event on `base`. `rt` is the daemon in its stable Box.
pub(crate) fn setup_signals(base: *mut event_base, rt: &DaemonRt) -> Result<SigGuard, i32> {
    let fd = open_signal_fd()?;
    let mut guard = SigGuard { ev: std::ptr::null_mut(), fd };
    // SAFETY: base is the live event base created in start(); rt is the DaemonRt in its stable Box (the callback argument), which outlives the event; the guard frees the event before the base.
    guard.ev = unsafe { event_new(base, guard.fd.as_raw_fd(), (EV_READ | EV_PERSIST) as c_short, Some(handle_signals_cb), rt as *const DaemonRt as *mut c_void) };
    if guard.ev.is_null() {
        return Err(shim::errno());
    }
    // SAFETY: guard.ev is the event created above and the timeout argument may be null.
    if unsafe { event_add(guard.ev, std::ptr::null()) } < 0 {
        return Err(shim::errno()); // read before the guard drops (event_del, event_free, close)
    }
    Ok(guard)
}

enum Fork {
    Child,
    Parent,
}

fn fork() -> Result<Fork, i32> {
    // SAFETY: fork() takes no pointer arguments.
    match unsafe { libc::fork() } {
        -1 => Err(shim::errno()),
        0 => Ok(Fork::Child),
        _ => Ok(Fork::Parent),
    }
}

fn setsid() -> Result<(), i32> {
    // SAFETY: setsid() takes no pointer arguments.
    if unsafe { libc::setsid() } == -1 { Err(shim::errno()) } else { Ok(()) }
}

/// Makes stdin, stdout and stderr refer to `file`.
fn dup2_stdio(file: &std::fs::File) {
    for target in [libc::STDIN_FILENO, libc::STDOUT_FILENO, libc::STDERR_FILENO] {
        // SAFETY: file owns an open descriptor for the duration of the call; the targets are the three standard descriptors.
        unsafe { libc::dup2(file.as_raw_fd(), target) };
    }
}

impl DaemonRt {
    /// Daemonizes unless `foreground`, then runs `start`. Ok(exit code): the parent of the fork returns Ok(0) at once.
    pub fn spawn(&self, foreground: bool) -> Result<i32, tr_error> {
        if !foreground {
            let mut error = tr_error::new();
            match fork() {
                Err(code) => {
                    set_system_error(&mut error, code, b"fork() failed");
                    return Err(error);
                }
                Ok(Fork::Parent) => return Ok(0),
                Ok(Fork::Child) => {}
            }
            if let Err(code) = setsid() {
                set_system_error(&mut error, code, b"setsid() failed");
                return Err(error);
            }
            redirect_stdio(std::path::Path::new("/dev/null"))?;
        }
        Ok(if self.start().is_ok() { 0 } else { 1 })
    }
}

/// Points stdin, stdout and stderr at `path` (BUG-52, A14-B16). Fails when the file cannot be opened.
// [deviation: daemon_posix.005] stdio redirection reports a failed open (BUG-52, A14-B16)
fn redirect_stdio(path: &std::path::Path) -> Result<(), tr_error> {
    match std::fs::OpenOptions::new().read(true).write(true).open(path) {
        Ok(file) => {
            dup2_stdio(&file);
            Ok(())
        }
        Err(e) => {
            let mut error = tr_error::new();
            set_system_error(&mut error, e.raw_os_error().unwrap_or(0), b"open(/dev/null) failed");
            Err(error)
        }
    }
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
        let error = redirect_stdio(std::path::Path::new("/nonexistent-bug52/none")).expect_err("a missing path must fail");
        assert!(!error.message().is_empty());
    }
}

#[cfg(test)]
mod sigfd_tests {
    use super::*;
    use std::io::{Read, Write};

    // BUG-52 (A14-B13): the cleanup path and the owner's Drop path both run; the descriptor must be closed exactly
    // once, so the Drop path must not close the number a later open has reused. Order as in the 1:1 test (D-697):
    // cleanup, later open, Drop, check. Production: start() runs `live.sig = None` (cleanup), then `Live` and the
    // `DaemonRt` are dropped.
    #[test]
    fn sigfd_is_closed_once() {
        let (sig_r, sig_w) = std::io::pipe().expect("pipe");
        let daemon = DaemonRt::default();
        let mut sig: Option<SigGuard> = Some(SigGuard { ev: std::ptr::null_mut(), fd: sig_r.into() });
        // The cleanup path (start(): `live.sig = None`); the null event is the test's no-event case.
        drop(sig.take());
        // A later open reuses the descriptor number that the cleanup closed.
        let (mut later_r, mut later_w) = std::io::pipe().expect("pipe");
        // The owner's Drop path, after the cleanup.
        drop(sig);
        drop(daemon);
        later_w.write_all(b"x").expect("write");
        let mut byte = [0u8; 1];
        later_r.read_exact(&mut byte).expect("fd of a later pipe was closed by Drop");
        drop(sig_w);
    }
}
