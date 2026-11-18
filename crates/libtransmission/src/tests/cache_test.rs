// Regression tests for the block cache (audit BUG-35: DISKIO-B1, DISKIO-B2).
// Not a direct translation of an upstream test file.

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

fn block_data(block: usize, len: usize) -> Vec<u8> {
    (0..len).map(|i| ((block * 131 + i * 7) % 251 + 1) as u8).collect()
}

// Raw-pointer access for the tests, in one place each; the fixture's session and torrent outlive each test body.
fn refs<'a>(session: *mut tr_session, tor: *mut tr_torrent) -> (&'a mut tr_torrent, &'a mut Cache, &'a tr_torrents) {
    // SAFETY: both pointers are live for the whole test (owned by the SessionTest fixture); distinct objects.
    let tor = unsafe { &mut *tor };
    // SAFETY: as above; the cache is owned by the live session.
    let cache = unsafe { (*session).cache.as_deref_mut().unwrap() };
    // SAFETY: as above; the registry is a different field of the live session.
    let torrents = unsafe { &(*session).torrents_ };
    (tor, cache, torrents)
}

fn read(cache: &mut Cache, torrents: &tr_torrents, tor: &tr_torrent, loc: &tr_block_info__Location, got: &mut [u8]) -> i32 {
    cache.read_block_slice(torrents, tor, loc, got)
}

fn close_file(session: *mut tr_session, tor: &tr_torrent, f: tr_file_index_t) {
    // SAFETY: the session pointer is live for the whole test.
    unsafe { (*session).close_torrent_file(tor, f) };
}

TEST_F!(SessionTest, cacheReadUnalignedWithinBlock, |this| {
    let tor = this.zeroTorrentInit(SessionTest__ZeroTorrentState::Complete);
    assert!(!tor.is_null());
    let bs = tr_block_info::BlockSize as usize;
    let (tor, cache, torrents) = refs(this.session_, tor);
    let tor_id = tor.id();
    let data = block_data(0, bs);
    assert_eq!(0, cache.write_block_in(torrents, tor_id, 0, Some(Box::new(data.clone()))));

    // unaligned request inside the cached block: must return bytes 100..1100, not 0..1000
    let loc = tor.piece_loc(0, 100, 0);
    let mut got = vec![0u8; 1000];
    assert_eq!(0, read(cache, torrents, tor, &loc, &mut got));
    assert_eq!(&data[100..1100], &got[..]);
});

TEST_F!(SessionTest, cacheReadSpanningBlocks, |this| {
    let tor = this.zeroTorrentInit(SessionTest__ZeroTorrentState::Complete);
    assert!(!tor.is_null());
    let bs = tr_block_info::BlockSize as usize;
    let (tor, cache, torrents) = refs(this.session_, tor);
    let tor_id = tor.id();
    let d0 = block_data(0, bs);
    let d1 = block_data(1, bs);
    assert_eq!(0, cache.write_block_in(torrents, tor_id, 0, Some(Box::new(d0.clone()))));
    assert_eq!(0, cache.write_block_in(torrents, tor_id, 1, Some(Box::new(d1.clone()))));

    // request crosses the block 0 / block 1 boundary: must return the concatenated bytes
    let loc = tor.piece_loc(0, (bs - 500) as u32, 0);
    let mut expected = d0[bs - 500..].to_vec();
    expected.extend_from_slice(&d1[..500]);
    let mut got = vec![0u8; 1000];
    assert_eq!(0, read(cache, torrents, tor, &loc, &mut got));
    assert_eq!(expected, got);
});

TEST_F!(SessionTest, cacheTrimSurvivesMissingTorrent, |this| {
    let tor = this.zeroTorrentInit(SessionTest__ZeroTorrentState::Complete);
    assert!(!tor.is_null());
    let bs = tr_block_info::BlockSize as usize;
    let (tor, cache, torrents) = refs(this.session_, tor);
    let tor_id = tor.id();
    // limit of two blocks
    let _ = cache.set_limit(torrents, crate::values::Memory::new__2(32, crate::values::MemoryUnits::KBytes));

    // two blocks of a torrent id that is not in the registry (the torrent was removed)
    let orphan: tr_torrent_id_t = 9999;
    assert_eq!(0, cache.write_block_in(torrents, orphan, 0, Some(Box::new(vec![1u8; bs]))));
    assert_eq!(0, cache.write_block_in(torrents, orphan, 1, Some(Box::new(vec![1u8; bs]))));

    // this write exceeds the limit, so the trim picks the orphan span; it must not fail this write
    let d0 = block_data(0, bs);
    assert_eq!(0, cache.write_block_in(torrents, tor_id, 0, Some(Box::new(d0.clone()))));
    let d1 = block_data(1, bs);
    assert_eq!(0, cache.write_block_in(torrents, tor_id, 1, Some(Box::new(d1.clone()))));

    // the live torrent's data must reach disk
    assert_eq!(0, cache.flush_torrent(torrents, tor_id));
    let mut got = vec![0u8; bs];
    assert_eq!(0, tr_ioRead(tor, &tor.block_loc(0), &mut got[..bs]));
    assert_eq!(d0, got);
});

// BUG-65: the cache is session-thread-only (as upstream), so the scenario runs on the session thread,
// where a failed tr_ioWrite's tr_torrentStop executes inline as in production (see cache_session_thread_test.rs).
TEST_F!(SessionTest, cacheTrimErrorGoesToOwningTorrent, |this| {
    let tor = this.zeroTorrentInit(SessionTest__ZeroTorrentState::Complete);
    assert!(!tor.is_null());
    let session = this.session_;
    // the pointers are inert; they are dereferenced only inside the closure below (see its SAFETY)
    let ptrs = (crate::session::SessionPtr::new(session), crate::shim::SendPtr::new(tor));
    let (tx, rx) = std::sync::mpsc::channel();
    // SAFETY: session is live for the whole test; the closure runs once on the session thread and the
    // test thread blocks on rx until it is done, so nothing else touches the session or cache meanwhile.
    unsafe {
        tr_session::run_in_session_thread(session, move || {
            let (session, tor) = (ptrs.0.get(), ptrs.1.get());
            let bs = tr_block_info::BlockSize as usize;
            let (tor, cache, torrents) = refs(session, tor);
            let tor_id = tor.id();
            let _ = cache.set_limit(torrents, crate::values::Memory::new__2(32, crate::values::MemoryUnits::KBytes));

            let dir = String::from_utf8(tor.current_dir().sv().to_vec()).unwrap();
            // drop open file handles first, so the write must reopen the (now broken) path
            for f in 0..tor.file_count() { close_file(session, tor, f as tr_file_index_t); }
            // a regular file in place of the torrent's directory makes every write fail, even as root
            let sub = std::path::Path::new(&dir).join("files-filled-with-zeroes");
            std::fs::remove_dir_all(&sub).unwrap();
            std::fs::write(&sub, b"x").unwrap();
            // two cached blocks of the torrent
            let e0 = cache.write_block_in(torrents, tor_id, 0, Some(Box::new(block_data(0, bs))));
            let e1 = cache.write_block_in(torrents, tor_id, 1, Some(Box::new(block_data(1, bs))));
            // a write for another torrent trims the span: the error must not reach that writer
            let other: tr_torrent_id_t = 9999;
            let err = cache.write_block_in(torrents, other, 0, Some(Box::new(vec![1u8; bs])));
            // tr_ioWrite already recorded the failure on the owning torrent
            let et = tor.error().error_type();
            let _ = tx.send((e0, e1, err, et));
        }, ());
    }
    let (e0, e1, err, et) = rx.recv_timeout(std::time::Duration::from_secs(30)).unwrap();
    assert_eq!(0, e0);
    assert_eq!(0, e1);
    assert_eq!(0, err);
    assert_eq!(TR_STAT_LOCAL_ERROR, et);
});
