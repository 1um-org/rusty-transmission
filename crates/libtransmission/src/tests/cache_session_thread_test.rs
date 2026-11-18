// Regression test for BUG-65 (flaky SessionTest_cacheTrimErrorGoesToOwningTorrent).
// Not a direct translation of an upstream test file.
//
// The block cache is session-thread-only, as upstream (peer_msgs / webseed write on the session thread).
// A failed tr_ioWrite queues tr_torrentStop to the session thread, whose stop_now flushes/discards the
// torrent's cached blocks. cacheTrimErrorGoesToOwningTorrent drives the cache from the test thread, so
// that stop_now raced with the test thread's own trim (two threads on one Vec: index out of bounds at
// cache.rs write_contiguous). Here the same scenario runs ON the session thread, where run() executes
// stop_now inline (re-entrantly, inside tr_ioWrite): deterministic, as in production.

use crate::*;
use crate::cache::*;
use crate::inout::*;
use crate::session::tr_session;
use crate::torrent::tr_torrent;
use crate::torrents::tr_torrents;
use crate::block_info::*;
use crate::transmission::*;
use super::test_fixtures::*;
use crate::shim::gtest::*;

TEST_F!(SessionTest, cacheTrimErrorOnSessionThreadIsDeterministic, |this| {
    let tor = this.zeroTorrentInit(SessionTest__ZeroTorrentState::Complete);
    assert!(!tor.is_null());
    let session = this.session_;
    // SAFETY: session and tor are live for the whole test and only used on the session thread while the test thread waits
    let ptrs = unsafe { crate::shim::AssertSend::new((session, tor)) };
    let (tx, rx) = std::sync::mpsc::channel::<(i32, i32, i32, usize)>();
    // SAFETY: session is live for the whole test; the closure runs once on the session thread and the
    // test thread blocks on rx until it is done, so nothing else touches the session or cache meanwhile.
    unsafe {
        tr_session::run_in_session_thread(session, move || {
            let (session, tor) = ptrs.into_inner();
            // SAFETY: both pointers are live (owned by the fixture); only this thread uses them now.
            let tor: &mut tr_torrent = unsafe { &mut *tor };
            // SAFETY: as above; the cache is owned by the live session.
            let cache: &mut Cache = unsafe { (*session).cache.as_deref_mut().unwrap() };
            // SAFETY: as above; the registry is a different field of the live session.
            let torrents: &tr_torrents = unsafe { &(*session).torrents_ };
            let bs = tr_block_info::BlockSize as usize;
            let tor_id = tor.id();
            let _ = cache.set_limit(torrents, crate::values::Memory::new__2(32, crate::values::MemoryUnits::KBytes));
            let dir = String::from_utf8(tor.current_dir().sv().to_vec()).unwrap();
            for f in 0..tor.file_count() {
                // SAFETY: session is live; see above.
                unsafe { (*session).close_torrent_file(tor, f as tr_file_index_t) };
            }
            let sub = std::path::Path::new(&dir).join("files-filled-with-zeroes");
            std::fs::remove_dir_all(&sub).unwrap();
            std::fs::write(&sub, b"x").unwrap();
            let e0 = cache.write_block_in(torrents, tor_id, 0, Some(Box::new(vec![7u8; bs])));
            let e1 = cache.write_block_in(torrents, tor_id, 1, Some(Box::new(vec![8u8; bs])));
            // a write for another torrent trims the span; the error must not reach that writer
            let e2 = cache.write_block_in(torrents, 9999, 0, Some(Box::new(vec![1u8; bs])));
            let _ = tx.send((e0, e1, e2, 0));
        }, ());
    }
    let (e0, e1, e2, _) = rx.recv_timeout(std::time::Duration::from_secs(30)).unwrap();
    assert_eq!(0, e0);
    assert_eq!(0, e1);
    assert_eq!(0, e2);
    // SAFETY: tor is live; the session thread is idle again.
    assert_eq!(TR_STAT_LOCAL_ERROR, unsafe { &mut *tor }.error().error_type());
});
