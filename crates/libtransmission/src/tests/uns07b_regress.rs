// UNS-07b golden (A92), not translated from upstream (no line format, no ledger row). It pins what the rename callback
// of `tr_torrentRenamePath` must keep when its `void*` user data becomes a typed closure: it is called exactly once per
// rename, with the old and the new name and the error code (0 on success, 22 on a miss), on the session thread, and
// the torrent pointer it receives is the renamed torrent. Passes on the base and after the change.
use super::test_fixtures::*;
use crate::session::*;
use crate::shim::gtest::*;
use crate::torrent::*;
use crate::transmission::*;
use crate::*;
use std::sync::mpsc;
use std::sync::{Arc, Mutex};
use std::thread::ThreadId;
use std::time::Duration;

type Call = (usize, String, String, i32, ThreadId);

fn session_thread_id(session: *mut tr_session) -> ThreadId {
    let (tx, rx) = mpsc::channel::<ThreadId>();
    // SAFETY: session is the live session of the fixture; the call blocks on rx below until the closure has run.
    unsafe {
        tr_session::run_in_session_thread(
            session,
            move || {
                let _ = tx.send(std::thread::current().id());
            },
            (),
        )
    };
    rx.recv_timeout(Duration::from_secs(20))
        .expect("session thread did not run the closure")
}

TEST_F!(
    SessionTest,
    uns07b_rename_callback_once_with_values_on_session_thread,
    |this| {
        let session = this.session_;
        let tor: *mut tr_torrent = this.zeroTorrentInit(SessionTest__ZeroTorrentState::Complete);
        let sess_thread = session_thread_id(session);
        let calls: Arc<Mutex<Vec<Call>>> = Arc::new(Mutex::new(Vec::new()));
        let rename = |old: &'static [u8], new: &'static [u8]| {
            let (tx, rx) = mpsc::channel::<()>();
            let calls2 = Arc::clone(&calls);
            let cb: tr_torrent_rename_done_func = Some(Box::new(
                move |t: *mut tr_torrent,
                      o: *const std::ffi::c_char,
                      n: *const std::ffi::c_char,
                      err: i32| {
                    // SAFETY: the callback receives NUL-terminated strings that live for the call
                    let (o, n) = unsafe {
                        (
                            std::ffi::CStr::from_ptr(o).to_string_lossy().into_owned(),
                            std::ffi::CStr::from_ptr(n).to_string_lossy().into_owned(),
                        )
                    };
                    calls2.lock().unwrap().push((
                        t as usize,
                        o,
                        n,
                        err,
                        std::thread::current().id(),
                    ));
                    let _ = tx.send(());
                },
            ));
            tr_torrentRenamePath(torr_mut(tor), old, new, cb);
            rx.recv_timeout(Duration::from_secs(10))
                .expect("rename callback");
        };
        rename(b"files-filled-with-zeroes/512", b"512-renamed");
        rename(b"no-such-file", b"x");
        // let anything stray run, then count
        let _ = session_thread_id(session);
        let got = calls.lock().unwrap().clone();
        ASSERT_EQ!(2usize, got.len());
        EXPECT_EQ!(
            (
                tor as usize,
                "files-filled-with-zeroes/512".to_string(),
                "512-renamed".to_string(),
                0
            ),
            (got[0].0, got[0].1.clone(), got[0].2.clone(), got[0].3)
        );
        EXPECT_EQ!(
            (
                tor as usize,
                "no-such-file".to_string(),
                "x".to_string(),
                22
            ),
            (got[1].0, got[1].1.clone(), got[1].2.clone(), got[1].3)
        );
        EXPECT_TRUE!(got.iter().all(|c| c.4 == sess_thread));
    }
);
