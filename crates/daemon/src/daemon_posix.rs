//@ rewritten-from: daemon/daemon-posix.cc
// RW-25: signal handling and daemonizing for the POSIX daemon; `spawn` returns a Result. Crate choice: std first (File,
// OpenOptions); fork, setsid and dup2 have no std equivalent and rustix is not adopted in this project (D-3000, D-6440),
// so each is one small safe wrapper over the vendored libc.
// RW-31e (C87): signals arrive through signal-hook handlers and their self-pipe, registered in a daemon-owned mio Poll
// whose epoll fd is one evcompat EV_READ|EV_PERSIST event (the RW-31b bridge pattern); signalfd is gone. Main blocks
// HUP/INT/TERM once and never unblocks (as the reference); one parked thread, `tr-signals`, unblocks them for itself
// only, so the handlers run only there.
use crate::daemon::*;
use libtransmission::error::*;
use libtransmission::shim;
use libtransmission::shim::*;
use libtransmission::utils::*;
use std::ffi::{c_int, c_short, c_void};
use std::os::fd::AsRawFd;
use std::ptr::NonNull;
use std::sync::atomic::Ordering;
use libtransmission::ev_loop::evcompat::*;

// [deviation: daemon_posix.004] format string closes its parenthesis (BUG-52, A14-B15)
fn set_system_error(error: &mut tr_error, code: i32, message: &[u8]) {
    // [deviation: daemon_posix.001] fmt::format replaced by bformat! with shim::B for the byte-string arguments; `{:s}` and `{:d}` become `{}` (libraries.md §5.1)
    error.set(code, bformat!("{}: {} ({})", shim::B(message), shim::B(&tr_strerror(code)), code));
}

const SIG: mio::Token = mio::Token(0);
const WAKE: mio::Token = mio::Token(1);

/// The errno of an io::Error (EINVAL when it carries none, e.g. a signal signal-hook refuses).
fn os_code(e: std::io::Error) -> i32 {
    e.raw_os_error().unwrap_or(libc::EINVAL)
}

/// A sigset_t holding `sigs`.
fn sigset_of(sigs: &[c_int]) -> libc::sigset_t {
    // SAFETY: set is a live sigset_t owned by this frame (the all-zero bit pattern is a valid value, and sigemptyset initialises it); sigaddset only writes to it.
    unsafe {
        let mut set: libc::sigset_t = std::mem::zeroed();
        libc::sigemptyset(&mut set);
        for &sig in sigs {
            libc::sigaddset(&mut set, sig);
        }
        set
    }
}

/// Changes the calling thread's mask for `set` (SIG_BLOCK or SIG_UNBLOCK). Err: the error number pthread_sigmask returns.
fn thread_sigmask(how: c_int, set: &libc::sigset_t) -> Result<(), i32> {
    // SAFETY: set is a live sigset_t; a null old-mask pointer is allowed by pthread_sigmask().
    match unsafe { libc::pthread_sigmask(how, set, std::ptr::null_mut()) } {
        0 => Ok(()),
        code => Err(code),
    }
}

/// Spawns `tr-signals`: it unblocks `set` for itself only and stays parked until the process exits. It is the only
/// thread whose mask lets those signals in, so the kernel delivers every process-directed one to it and the registry
/// handler (which only writes the signal-hook self-pipe) runs only there. It owns nothing but its stack and the copied
/// sigset, touches no daemon object, and is never joined (detached; exit_group ends it).
fn spawn_signal_thread(set: libc::sigset_t) -> Result<(), i32> {
    std::thread::Builder::new()
        .name("tr-signals".to_owned())
        .stack_size(128 * 1024)
        .spawn(move || {
            // Cannot fail for SIG_UNBLOCK and a valid set; rw31e_signal_mask_per_thread pins the effect.
            let rc = thread_sigmask(libc::SIG_UNBLOCK, &set);
            debug_assert!(rc.is_ok(), "pthread_sigmask(SIG_UNBLOCK) failed: {rc:?}");
            loop {
                // Spurious or signal-interrupted wakes just park again.
                std::thread::park();
            }
        })
        .map(drop)
        .map_err(os_code)
}

// Field order is drop order: `signals` (registry unregister, self-pipe close)
// before `poll` (closes the epoll fd). Do not reorder.
/// The poll-fd callback's state, behind `Box::leak` (a `NonNull` in `SigGuard`) so moving the `SigGuard` never moves it. Created in
/// `SigGuard::new`, used only by `poll_fd_cb` on the main thread, freed only in `SigGuard::drop` (main) after the event.
struct SigState {
    signals: Option<signal_hook_mio::v1_0::Signals>,
    events: mio::Events,
    poll: mio::Poll,
    base: *mut event_base,
    rt: *const DaemonRt,
}

/// Runs on the main thread when the Poll's epoll fd is readable (a signal was written to the self-pipe, or the Waker
/// was woken by a stop request). Drains the Poll, handles the pending signals, then loop-exits the base if a stop was requested.
// SAFETY: the loop passes arg as given to event_new() in SigGuard::new: the SigState leaked by Box::leak, live until SigGuard::drop deletes this event and then frees it.
unsafe extern "C" fn poll_fd_cb(_fd: shim::sys::evutil_socket_t, _what: c_short, arg: *mut c_void) {
    // SAFETY: arg is the live SigState (see above). Exactly one `&mut` to it exists: the callback runs only on main (the only thread that dispatches the daemon base, the loop thread of evcompat), the loop never nests it (reconfigure and stop never dispatch), and nothing else reaches the state between SigGuard::new and SigGuard::drop (no accessor; the drop runs after dispatch returned; the signal thread holds no pointer to it).
    let state = unsafe { &mut *(arg as *mut SigState) };
    // SAFETY: rt is the DaemonRt in its stable Box (tr_main), which outlives the SigGuard; only shared access (Cell/RefCell fields, main only).
    let rt = unsafe { &*state.rt };
    // 1. Drain: an error (EINTR or other) counts as no events. Capacity 4 covers both tokens (SIG, WAKE); a leftover
    //    keeps the epoll fd readable and this level-triggered event fires again.
    let _ = state.poll.poll(&mut state.events, Some(std::time::Duration::ZERO));
    // 2. Signals: drain the self-pipe. signal-hook documents pending() as arbitrary order, so the batch is sorted to keep
    //    the reference order (signalfd dequeues the lowest number first: HUP, INT, TERM).
    if let Some(signals) = state.signals.as_mut() {
        let mut batch: Vec<c_int> = signals.pending().collect();
        batch.sort_unstable();
        for sig in batch {
            match sig {
                libc::SIGHUP => rt.reconfigure(),
                libc::SIGINT | libc::SIGTERM => rt.stop(),
                _ => {
                    // [deviation: daemon_posix.003] `assert(msg && 0)` becomes `debug_assert!(false, msg)`: the string-literal conjunct is always false, so the assert always fires in debug builds
                    debug_assert!(false, "Unexpected signal");
                }
            }
        }
    }
    // 3. Stop: on every call, whatever the drain returned.
    if rt.stop.requested.load(Ordering::Acquire) {
        // SAFETY: base is the live daemon base (the SigGuard, and so this event, is dropped before the EventBase); this is main, the thread that dispatches it; a null timeout is allowed.
        unsafe { event_base_loopexit(state.base, std::ptr::null()) };
    }
}

/// The signal state and its evcompat event. Holds no Box: the state stays where `Box::leak` put it.
/// Dropping deletes and frees the event, then frees the state (Signals unregister and close, then the Poll closes).
pub(crate) struct SigGuard {
    ev: *mut event,
    state: NonNull<SigState>,
}

impl Drop for SigGuard {
    fn drop(&mut self) {
        if !self.ev.is_null() {
            // SAFETY: ev is a live event from event_new() in SigGuard::new, deleted and freed only here.
            unsafe {
                event_del(self.ev);
                event_free(self.ev);
            }
        }
        // Freeing the state drops `signals` first: signal-hook closes the self-pipe's read end, then unregisters the
        // handlers; the unregister may wait in the registry half-lock for a handler running on `tr-signals` (bounded:
        // it only writes the pipe; main cannot interrupt itself there, it is blocked). A handler that runs between the
        // read-end close and the unregister gets EPIPE from its non-blocking send and raises SIGPIPE on `tr-signals`,
        // which is ignored process-wide (Rust runtime; session.rs), so it is harmless. After the drop HUP/INT/TERM stay
        // caught (the registry keeps the action) and are ignored until exit.
        // SAFETY: state came from Box::leak in SigGuard::new and is freed only here, after the event that uses it is gone.
        drop(unsafe { Box::from_raw(self.state.as_ptr()) });
    }
}

impl SigGuard {
    /// Builds the state: blocks `sigs` on the calling thread (main, before any other thread exists), creates the Poll,
    /// and when `sigs` is non-empty installs the handlers, registers their self-pipe and spawns `tr-signals`; then the
    /// Waker goes into `rt.stop`. In-crate tests pass no signals: no action for HUP/INT/TERM and no thread.
    // [deviation: daemon_posix.006] RW-31e: signal-hook handlers and a self-pipe in a mio Poll replace signalfd; `tr-signals` is the only thread with HUP/INT/TERM unblocked
    fn state(base: *mut event_base, rt: &DaemonRt, sigs: &[c_int]) -> Result<SigGuard, i32> {
        let set = sigset_of(sigs);
        thread_sigmask(libc::SIG_BLOCK, &set)?;
        let poll = mio::Poll::new().map_err(os_code)?;
        let events = mio::Events::with_capacity(4);
        let mut signals = None;
        if !sigs.is_empty() {
            let mut s = signal_hook_mio::v1_0::Signals::new(sigs).map_err(os_code)?;
            poll.registry().register(&mut s, SIG, mio::Interest::READABLE).map_err(os_code)?;
            // After the actions are installed: a signal that arrives before the thread unblocks stays pending process-wide.
            spawn_signal_thread(set)?;
            signals = Some(s);
        }
        let waker = mio::Waker::new(poll.registry(), WAKE).map_err(os_code)?;
        if rt.stop.waker.set(waker).is_err() {
            // Unreachable: start() runs once per DaemonRt and tr_main builds one.
            debug_assert!(false, "StopHandle waker already set");
            return Err(libc::EALREADY);
        }
        let state = Box::new(SigState { signals, events, poll, base, rt: rt as *const DaemonRt });
        Ok(SigGuard { ev: std::ptr::null_mut(), state: NonNull::from(Box::leak(state)) })
    }

    /// The state plus its persistent read event on `base`. `rt` is the daemon in its stable Box. Err: the errno.
    pub(crate) fn new(base: *mut event_base, rt: &DaemonRt, sigs: &[c_int]) -> Result<SigGuard, i32> {
        let mut guard = Self::state(base, rt, sigs)?;
        // SAFETY: the state is live and not borrowed (it was just created); the epoll fd is read, not taken.
        let poll_fd = unsafe { guard.state.as_ref() }.poll.as_raw_fd();
        // SAFETY: base is the live event base created in start(); the arg is the SigState, which outlives the event (the guard frees the event first); the guard is dropped before the base; poll_fd_cb may run on the base's loop thread, which is main (evcompat event_new contract).
        guard.ev = unsafe { event_new(base, poll_fd, (EV_READ | EV_PERSIST) as c_short, Some(poll_fd_cb), guard.state.as_ptr() as *mut c_void) };
        if guard.ev.is_null() {
            return Err(shim::errno()); // a setup failure after the state exists goes through the same drop
        }
        // SAFETY: guard.ev is the event created above and the timeout argument may be null.
        if unsafe { event_add(guard.ev, std::ptr::null()) } < 0 {
            return Err(shim::errno()); // read before the guard drops (event_del, event_free, state)
        }
        Ok(guard)
    }

    /// A guard with the state only (Poll + Waker, no signals, no event), for the descriptor test.
    #[cfg(test)]
    pub(crate) fn for_test(rt: &DaemonRt) -> SigGuard {
        Self::state(std::ptr::null_mut(), rt, &[]).expect("SigGuard state")
    }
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
        let daemon = DaemonRt::default();
        let mut sig: Option<SigGuard> = Some(SigGuard::for_test(&daemon));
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
    }
}
