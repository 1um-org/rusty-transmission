// BUG-91 (A98, D-19050 Q4) regression tests. Not translated from upstream; no line format, no ledger row.
// `tr_torrent::registration()` and `registered_torrent_gone()` (BUG-86 deviation; upstream has neither) read the session's
// torrent table. They are reached off the session thread through the public tr_torrentSetDownloadDir and the metainfo
// completion, so the read must hold the session lock (the table's writers, add and remove, hold it too). The tests hold the
// session lock on the test thread and run each read on another thread: a read that takes the lock does not finish while the
// lock is held (deterministic: on the base it finishes at once and the first assertion fails).
use super::test_fixtures::*;
use crate::session::*;
use crate::shim::gtest::*;
use crate::torrent::*;
use crate::transmission::*;
use crate::*;
use std::sync::mpsc;
use std::time::Duration;

pub type Bug91Test = SessionTest;

TEST_F!(
    Bug91Test,
    bug91_registration_reads_table_under_session_lock,
    |this| {
        let tor = this.zeroTorrentInit(SessionTest__ZeroTorrentState::Complete);
        ASSERT_NE!(std::ptr::null_mut(), tor);
        let addr = tor as usize;
        let guard = session_ref(this.session_).session_lock();
        let (tx, rx) = mpsc::channel::<bool>();
        let h = std::thread::spawn(move || {
            let reg = torr(addr as *const tr_torrent).registration();
            let _ = tx.send(reg.2);
        });
        // the read waits for the session lock held here
        EXPECT_TRUE!(rx.recv_timeout(Duration::from_millis(400)).is_err());
        drop(guard);
        let r = rx.recv_timeout(Duration::from_secs(20));
        EXPECT_EQ!(Ok(true), r);
        if r.is_ok() {
            let _ = h.join();
        }
    }
);

TEST_F!(
    Bug91Test,
    bug91_registered_torrent_gone_reads_table_under_session_lock,
    |this| {
        let tor = this.zeroTorrentInit(SessionTest__ZeroTorrentState::Complete);
        ASSERT_NE!(std::ptr::null_mut(), tor);
        let reg = torr(tor).registration();
        EXPECT_TRUE!(reg.2);
        let (s, id) = (reg.0 as usize, reg.1);
        let guard = session_ref(this.session_).session_lock();
        let (tx, rx) = mpsc::channel::<bool>();
        let h = std::thread::spawn(move || {
            let gone = tr_torrent::registered_torrent_gone((s as *mut tr_session, id, true));
            let _ = tx.send(gone);
        });
        EXPECT_TRUE!(rx.recv_timeout(Duration::from_millis(400)).is_err());
        drop(guard);
        let r = rx.recv_timeout(Duration::from_secs(20));
        EXPECT_EQ!(Ok(false), r);
        if r.is_ok() {
            let _ = h.join();
        }
    }
);

// BUG-91 review F1: `emit_pending_signals` reads the table (registered check) before its first pop, off the session thread
// on the same paths; the read must hold the session lock. Empty queue: the function returns right after that read.
TEST_F!(
    Bug91Test,
    bug91_emit_pending_signals_reads_table_under_session_lock,
    |this| {
        let tor = this.zeroTorrentInit(SessionTest__ZeroTorrentState::Complete);
        ASSERT_NE!(std::ptr::null_mut(), tor);
        let addr = tor as usize;
        let guard = session_ref(this.session_).session_lock();
        let (tx, rx) = mpsc::channel::<bool>();
        let h = std::thread::spawn(move || {
            tr_torrent::emit_pending_signals(addr as *mut tr_torrent);
            let _ = tx.send(true);
        });
        EXPECT_TRUE!(rx.recv_timeout(Duration::from_millis(400)).is_err());
        drop(guard);
        let r = rx.recv_timeout(Duration::from_secs(20));
        EXPECT_EQ!(Ok(true), r);
        if r.is_ok() {
            let _ = h.join();
        }
    }
);
