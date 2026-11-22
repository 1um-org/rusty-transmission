// HK-46 (cell A106; not translated from upstream; no line format, no ledger row). Design and run plan:
// docs/audit/batches/A106/HK-46-note.md, HK-46-run-plan.md.
//
// SessionTest::createTorrentAndWaitForVerifyDone held `verified_mutex_` across tr_torrentNew. Since form B
// (tr_torrentNew off the session thread posts the add to the session thread and waits for it), a verify-done
// callback queued on the session thread AHEAD of the add runs first, needs `verified_mutex_`, and the add behind it
// never runs: the fixture hangs. The test queues exactly such a callback between two adds through the fixture.
//
// Determinism: the queued closure parks the session thread until the mutex is observed held by someone else (the
// fixture, which takes it before it posts the add; on the unfixed fixture it keeps it until the add returns, so the
// closure always sees it held and then blocks on it for good) or until a 5 s bound passes (the fixed fixture holds it
// only for the snapshot, so the bound is what releases the closure). No timing luck: on the unfixed fixture the
// queue order (callback, then add) and the held lock are fixed by construction.
use super::test_fixtures::*;
use crate::error::*;
use crate::session::*;
use crate::torrent::*;
use crate::torrent_ctor::*;
use crate::transmission::*;
use crate::TEST_F;
use std::os::unix::ffi::OsStrExt;
use std::sync::mpsc;
use std::time::{Duration, Instant};

const PIECE_LEN: usize = 16384;
// SHA-1 of 16384 zero bytes (one piece)
const ZERO_PIECE_SHA1: [u8; 20] = [
    0x89, 0x72, 0x56, 0xb6, 0x70, 0x9e, 0x1a, 0x4d, 0xa9, 0xda, 0xba, 0x92, 0xb6, 0xbd, 0xe3, 0x9c,
    0xcf, 0xcc, 0xd8, 0xc1,
];

// A one-file, one-piece torrent of 16 KiB of zeroes named `name`; the file is written into the session's download
// dir with an mtime one hour ahead (as zeroTorrentInit, test_fixtures.014), so the add always verifies.
fn add_zero_torrent(this: &mut SessionTest, name: &str) -> *mut tr_torrent {
    let mut benc: Vec<u8> = Vec::new();
    benc.extend_from_slice(b"d8:announce31:http://www.example.com/announce4:infod6:lengthi");
    benc.extend_from_slice(PIECE_LEN.to_string().as_bytes());
    benc.extend_from_slice(
        format!(
            "e4:name{}:{}12:piece lengthi{}e6:pieces20:",
            name.len(),
            name,
            PIECE_LEN
        )
        .as_bytes(),
    );
    benc.extend_from_slice(&ZERO_PIECE_SHA1);
    benc.extend_from_slice(b"ee");

    let mut dir = c_sv(tr_sessionGetDownloadDir(this.session())).to_vec();
    std::fs::create_dir_all(std::path::Path::new(std::ffi::OsStr::from_bytes(&dir))).unwrap();
    dir.push(b'/');
    dir.extend_from_slice(name.as_bytes());
    let path = std::path::PathBuf::from(std::ffi::OsStr::from_bytes(&dir));
    std::fs::write(&path, vec![0u8; PIECE_LEN]).unwrap();
    let f = std::fs::OpenOptions::new().write(true).open(&path).unwrap();
    f.set_modified(std::time::SystemTime::now() + Duration::from_secs(3600))
        .unwrap();
    drop(f);

    let mut ctor = tr_ctorNew(this.session());
    let mut error = tr_error::new();
    assert!(tr_ctorSetMetainfo(
        &mut ctor,
        benc.as_ptr().cast(),
        benc.len(),
        Some(&mut error)
    ));
    tr_ctorSetPaused(&mut ctor, TR_FORCE, true);
    let tor = this.createTorrentAndWaitForVerifyDone(&mut ctor);
    tr_ctorFree(ctor);
    tor
}

// Two adds through the fixture with a verify-done callback queued on the session thread between them. Unfixed
// fixture: hangs (killed by the outer timeout in the run plan). Fixed fixture: both adds finish, the callback ran,
// and its entry is in the notifier.
TEST_F!(
    SessionTest,
    hk46_verify_done_queued_between_two_adds,
    |this| {
        let notifier = this.verified_notifier();

        let tor1 = add_zero_torrent(this, "hk46-a");
        assert!(!tor1.is_null());

        // Everything the second add needs (file, ctor) is prepared inside add_zero_torrent, i.e. after this closure is
        // queued; so the queue order is: callback, then the add. The closure itself waits for the fixture's lock.
        let cb_notifier = notifier.clone();
        let late = tor1 as usize;
        let (tx, rx) = mpsc::channel::<bool>();
        // SAFETY: session_ is the live session of the fixture; the closure owns clones and a plain address only
        unsafe {
            tr_session::run_in_session_thread(
                this.session_,
                move || {
                    // park the session thread until the mutex is seen held by another thread (the unfixed fixture), or 5 s
                    let start = Instant::now();
                    let mut saw_held = false;
                    while start.elapsed() < Duration::from_secs(5) {
                        if matches!(
                            cb_notifier.0.try_lock(),
                            Err(std::sync::TryLockError::WouldBlock)
                        ) {
                            saw_held = true;
                            break;
                        }
                        std::thread::sleep(Duration::from_millis(1));
                    }
                    // the verify-done callback body of the fixture: lock_guard, emplace_back, notify_one
                    {
                        let mut v = cb_notifier
                            .0
                            .lock()
                            .unwrap_or_else(std::sync::PoisonError::into_inner);
                        v.push(late);
                        cb_notifier.1.notify_one();
                    }
                    let _ = tx.send(saw_held);
                },
                (),
            )
        };

        // the second add: on the unfixed fixture the lock is held across tr_torrentNew and the add waits behind the callback
        let tor2 = add_zero_torrent(this, "hk46-b");
        assert!(!tor2.is_null());
        assert_ne!(tor1, tor2);

        rx.recv_timeout(Duration::from_secs(10))
            .expect("the queued verify-done callback did not run");
        let seen = notifier
            .0
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
            .clone();
        assert!(
            seen.contains(&(tor1 as usize)),
            "the queued callback's entry is missing"
        );
        assert_eq!(seen.last(), Some(&(tor2 as usize)));
    }
);
