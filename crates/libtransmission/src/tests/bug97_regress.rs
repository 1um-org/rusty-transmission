// BUG-97 (A106-B97) regression: did_write_wrapper re-reads outbuf_info_.front() after the did_write_ callback; a callback that
// empties outbuf_info_ (here: tr_peerIo::clear(), as a close on a write callback does) made the loop panic on unwrap(). Not translated from upstream; no ledger row.
use super::test_fixtures::*;
use crate::net::*;
use crate::peer_io::*;
use crate::peer_socket::*;
use crate::session::*;
use crate::shim::gtest::*;
use crate::transmission::*;
use crate::*;
use std::ffi::c_void;
use std::os::fd::IntoRawFd;
use std::os::unix::net::UnixStream;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::mpsc;

static CALLS: AtomicUsize = AtomicUsize::new(0);

fn did_write_clears(io: *mut tr_peerIo, _n: usize, _piece: bool, _ud: *mut c_void) {
    CALLS.fetch_add(1, Ordering::SeqCst);
    // SAFETY: io is the live io that calls back (did_write_wrapper holds keep_alive); the call empties outbuf_info_ like a close.
    unsafe { (*io).clear() };
}

struct Send<T>(T);
// SAFETY: moved to the session thread and used only there while the caller waits.
unsafe impl<T> std::marker::Send for Send<T> {}

TEST_F!(
    SessionTest,
    bug97_did_write_callback_empties_queue_does_not_panic,
    |this| {
        let session = Send(this.session_);
        let (ours, _peer) = UnixStream::pair().unwrap();
        ours.set_nonblocking(true).unwrap();
        let fd = ours.into_raw_fd();
        let (tx, rx) = mpsc::channel::<Send<std::thread::Result<()>>>();
        // SAFETY: session is the live session of the fixture; rx.recv below waits for the closure.
        // A panic is caught on the loop thread (it must not unwind into the extern "C" callback) and resumed on the test thread.
        unsafe {
            tr_session::run_in_session_thread(
                session.0,
                move || {
                    let session = session;
                    let r = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
                        let addr = tr_socket_address::from_string(b"127.0.0.1:51413").unwrap();
                        // SAFETY: session is the live session (this is its thread); the fd is handed over to the io.
                        let socket = unsafe { tr_peer_socket::new__2(&*session.0, &addr, fd) };
                        let io = tr_peerIo::new_incoming(session.0, None, socket);
                        EXPECT_FALSE!(io.is_null());
                        // SAFETY: io is a live handle held by this scope.
                        let io_ref = unsafe { &mut *io.get() };
                        io_ref.set_callbacks(
                            None,
                            Some(did_write_clears),
                            None,
                            std::ptr::null_mut(),
                        );
                        io_ref.write_bytes(&[b'x'; 10], false);
                        io_ref.flush(TR_UP, usize::MAX);
                    }));
                    let _ = tx.send(Send(r));
                },
                (),
            )
        };
        let r = rx
            .recv_timeout(std::time::Duration::from_secs(20))
            .expect("loop did not run the closure")
            .0;
        if let Err(p) = r {
            std::panic::resume_unwind(p);
        }
        EXPECT_EQ!(1, CALLS.load(Ordering::SeqCst));
    }
);
