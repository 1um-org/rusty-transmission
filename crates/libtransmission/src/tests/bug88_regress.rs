// BUG-88 (A95) regression test. Not translated from upstream; no line format, no ledger row.
// upstream inout.cc get_fd: for a file that exists (`find_file` found it) the result of `open_files.get(...)` is returned as is;
// when the open fails it returns {} with `error` unset, read_or_write_bytes returns on `!fd`, tr_ioWrite returns 0 and the torrent
// gets no local error (the data is lost, only open-files.cc logs "Couldn't open"). The port sets the error (DEV inout.014).
// A directory in place of the data file cannot be opened for writing even as root (EISDIR), so the test also fails as root.
use super::test_fixtures::*;
use crate::inout::*;
use crate::session::*;
use crate::shim::gtest::*;
use crate::torrent::*;
use crate::transmission::*;
use crate::*;

pub type Bug88Test = SessionTest;

TEST_F!(
    Bug88Test,
    write_to_existing_unopenable_path_reports_error,
    |this| {
        let tor = this.zeroTorrentInit(SessionTest__ZeroTorrentState::Complete);
        this.blockingTorrentVerify(tor);
        // SAFETY: tor is the live torrent returned by zeroTorrentInit above; no other reference is used while this one is.
        let tor_ref = unsafe { &mut *tor };
        let loc = tor_ref.block_loc(0);
        let path = String::from_utf8(tr_torrentFindFile(tor_ref, 0)).unwrap();
        // drop the fd the verify left in the pool, then put a directory where the data file was: it still "exists" for find_file
        // SAFETY: tor.session is the live session of the fixture; the pool is only touched here
        unsafe { (*tor_ref.session).open_files_.close_all() };
        std::fs::remove_file(&path).unwrap();
        std::fs::create_dir(&path).unwrap();
        let data = vec![0x5Au8; 16384];
        // SAFETY: tor_ref is the live torrent; on this (test) thread the failed write's stop is queued, so nothing else reaches it during the call
        let rc = unsafe { tr_ioWrite(tor_ref, &loc, &data) };
        EXPECT_NE!(0, rc);
        EXPECT_EQ!(TR_STAT_LOCAL_ERROR, tor_ref.error().error_type());
    }
);
