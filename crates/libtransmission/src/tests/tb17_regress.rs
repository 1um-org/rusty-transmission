// TB17 regression tests (not translated from upstream; no line format, no ledger row): BUG-10 (verify-thread bookkeeping
// belongs to the session thread) and BUG-64 (torrent left stopped after a verify issued right after completion).
use super::test_fixtures::*;
use crate::session::*;
use crate::shim::gtest::*;
use crate::torrent::*;
use crate::transmission::*;
use crate::*;

// Runs `f` on the session thread and returns its result; the caller must not be the session thread.
fn on_session<T: Send + 'static>(
    session: *mut tr_session,
    f: impl FnOnce() -> T + Send + 'static,
) -> T {
    let (tx, rx) = std::sync::mpsc::channel::<T>();
    // SAFETY: session is the live session of the fixture; the call blocks on rx below until the closure has run.
    unsafe {
        tr_session::run_in_session_thread(
            session,
            move || {
                let _ = tx.send(f());
            },
            (),
        )
    };
    rx.recv_timeout(std::time::Duration::from_secs(20))
        .expect("session thread did not run the closure")
}

// [BUG-10] on_piece_checked runs on the verify worker thread. It must not touch the torrent there: the bookkeeping is
// applied by the session thread. The session thread is held on a gate, so "not applied yet" is deterministic.
TEST_F!(
    SessionTest,
    tb17Bug10PieceCheckedIsAppliedOnSessionThread,
    |this| {
        let tor: *mut tr_torrent = this.zeroTorrentInit(SessionTest__ZeroTorrentState::Complete);
        let session = this.session_;
        // SAFETY: tor is live (owned by the session) and is only read on the session thread
        let tor_s = unsafe { shim::AssertSend::new(tor) };
        // SAFETY: tor is live (owned by the session).
        EXPECT_TRUE!(unsafe { (*tor).has_piece(0) });

        let (gate_tx, gate_rx) = std::sync::mpsc::channel::<()>();
        let (held_tx, held_rx) = std::sync::mpsc::channel::<()>();
        // SAFETY: session is live; the closure blocks the session thread until the gate opens.
        unsafe {
            tr_session::run_in_session_thread(
                session,
                move || {
                    let _ = held_tx.send(());
                    let _ = gate_rx.recv_timeout(std::time::Duration::from_secs(20));
                },
                (),
            )
        };
        held_rx
            .recv_timeout(std::time::Duration::from_secs(20))
            .expect("session thread did not reach the gate");

        // the verify worker's call, from another thread, with a failed piece
        let worker = std::thread::spawn(move || {
            let tor = tor_s;
            let mut m = tr_torrent__VerifyMediator::new(tor.into_inner());
            m.on_piece_checked(0, false);
        });
        worker.join().unwrap();

        // session thread still gated: nothing may have been applied by the worker thread
        // SAFETY: tor is live; the only thread that could write to it is gated.
        let applied_early = unsafe { !(*tor).has_piece(0) };
        gate_tx.send(()).unwrap();
        EXPECT_FALSE!(applied_early);

        // after the gate opens the session thread applies it (a closure queued later runs after it: the queue is FIFO)
        // SAFETY: tor is live (owned by the session) and is only read on the session thread
        let tor_s2 = unsafe { shim::AssertSend::new(tor) };
        let applied_late = on_session(session, move || {
            let tor = tor_s2;
            // SAFETY: tor is live; this closure runs on the session thread, the only writer.
            unsafe { !(*tor.into_inner()).has_piece(0) }
        });
        EXPECT_TRUE!(applied_late);
    }
);

// [BUG-10] stress: recheck while another thread polls tr_torrentStat
TEST_F!(SessionTest, tb17Bug10RecheckWhileStatIsPolled, |this| {
    let tor: *mut tr_torrent = this.zeroTorrentInit(SessionTest__ZeroTorrentState::Complete);
    let stop = std::sync::Arc::new(std::sync::atomic::AtomicBool::new(false));
    let stop2 = std::sync::Arc::clone(&stop);
    // SAFETY: tor stays live until the poller is joined; tr_torrentStat is the cross-thread read under test
    let tor_s = unsafe { shim::AssertSend::new(tor) };
    let poller = std::thread::spawn(move || {
        let tor = tor_s;
        let mut n = 0u64;
        while !stop2.load(std::sync::atomic::Ordering::SeqCst) {
            let st = tr_torrentStat(torr_mut(*tor));
            assert!(!st.is_null());
            n += 1;
        }
        n
    });
    for _ in 0..5 {
        this.blockingTorrentVerify(tor);
    }
    stop.store(true, std::sync::atomic::Ordering::SeqCst);
    let polled = poller.join().unwrap();
    EXPECT_GT!(polled, 0u64);
    // SAFETY: tor is live.
    EXPECT_TRUE!(unsafe { (*tor).has_piece(0) });
});

// [BUG-64] a running torrent is verified; while the verify is pending the torrent completes and is moved out of the
// incomplete dir (recheck_completeness -> set_location), which aborts the verify. The torrent must end up running again.
TEST_F!(
    SessionTest,
    tb17Bug64VerifyAbortedByMoveRestartsTorrent,
    |this| {
        let tor: *mut tr_torrent = this.zeroTorrentInit(SessionTest__ZeroTorrentState::Complete);
        let session = this.session_;
        let addr = tor as usize;
        let newdir = {
            let mut d = this.base.sandboxDir();
            d.extend_from_slice(b"/moved-by-completion");
            d
        };
        std::fs::create_dir_all(
            <std::ffi::OsStr as std::os::unix::ffi::OsStrExt>::from_bytes(&newdir),
        )
        .unwrap();
        // SAFETY: tor is the live fixture torrent with no reference to it live (the fn's contract)
        unsafe { tr_torrentStart(tor) };
        let running = move || {
            // SAFETY: addr is the live torrent (owned by the session); the closure runs on the session thread.
            on_session(session, move || unsafe {
                (*(addr as *mut tr_torrent)).is_running()
            })
        };
        EXPECT_TRUE!(waitFor(
            &mut || running(),
            shim::milliseconds::from(shim::seconds(5))
        ));

        // one session-thread step: verify (stops the running torrent, queues the verify; the first piece sleeps 100 ms) and,
        // before it can finish, the move of the completed torrent
        // SAFETY: addr is the live torrent (owned by the session); the closure runs on the session thread.
        on_session(session, move || unsafe {
            let tor = addr as *mut tr_torrent;
            tr_torrentVerify(tor);
            tr_torrent::set_location_in_session_thread(
                (*tor).session,
                (*tor).id(),
                &newdir,
                true,
                None,
            );
        });

        EXPECT_TRUE!(waitFor(
            &mut || running(),
            shim::milliseconds::from(shim::seconds(10))
        ));
    }
);

// [BUG-11a] the queue keeps no mediator pointer: each to_file/from_file call names its mediator. Two mediators with
// different config dirs, used on one queue, write and read two different files. (On the parent the mediator was a
// lifetime-erased pointer fixed at construction, so this per-call form does not exist: the test does not compile there.)
struct Tb17DirMediator(Vec<u8>);
impl crate::torrent_queue::tr_torrent_queue__Mediator for Tb17DirMediator {
    fn config_dir(&self) -> Vec<u8> {
        self.0.clone()
    }
    fn store_filename(&self, id: tr_torrent_id_t) -> Vec<u8> {
        format!("tor-{id}.torrent").into_bytes()
    }
}
#[test]
fn tb17Bug11aQueueMediatorIsPassedPerCall() {
    let base = std::env::temp_dir().join(format!("tb17-bug11a-{}", std::process::id()));
    let (da, db) = (base.join("a"), base.join("b"));
    std::fs::create_dir_all(&da).unwrap();
    std::fs::create_dir_all(&db).unwrap();
    let med_a = Tb17DirMediator(da.as_os_str().as_encoded_bytes().to_vec());
    let med_b = Tb17DirMediator(db.as_os_str().as_encoded_bytes().to_vec());

    let mut queue = crate::torrent_queue::tr_torrent_queue::new();
    queue.add(1);
    assert!(queue.to_file(&med_a));
    queue.add(2); // dirty again
    assert!(queue.to_file(&med_b));
    assert!(da.join("queue.json").exists() && db.join("queue.json").exists());
    assert_eq!(queue.from_file(&med_a), vec![b"tor-1.torrent".to_vec()]);
    assert_eq!(
        queue.from_file(&med_b),
        vec![b"tor-1.torrent".to_vec(), b"tor-2.torrent".to_vec()]
    );
    let _ = std::fs::remove_dir_all(&base);
}

// [BUG-11a] left_until_done, size_when_done and stats are read-only: they work through a shared reference with no
// pointer cast. (On the parent they take `&mut self`: this does not compile there.)
fn tb17_read_through_shared(tor: &tr_torrent) -> (u64, u64, tr_stat) {
    (tor.left_until_done(), tor.size_when_done(), tor.stats())
}
TEST_F!(
    SessionTest,
    tb17Bug11aTorrentStatsThroughSharedRef,
    |this| {
        let tor: *mut tr_torrent = this.zeroTorrentInit(SessionTest__ZeroTorrentState::Complete);
        // SAFETY: tor is live (owned by the session).
        let shared: &tr_torrent = unsafe { &*tor };
        let (left, size, stats) = tb17_read_through_shared(shared);
        EXPECT_EQ!(0, left);
        EXPECT_EQ!(shared.total_size(), size);
        EXPECT_EQ!(left, stats.leftUntilDone);
        EXPECT_EQ!(size, stats.sizeWhenDone);
    }
);

// [BUG-11b] tr_completion keeps a copy of the block info and takes the wanted predicate per call: nothing it holds
// points into the torrent (or into the caller's block info), so moving it or changing the original is harmless.
// (On the parent the completion held a pointer to the block info and a predicate closure over the torrent pointer:
// these calls do not compile there.)
#[test]
fn tb17Bug11bCompletionHoldsNoBackPointer() {
    use crate::block_info::*;
    let piece_size: u32 = 16 * 1024;
    let mut bi = tr_block_info::new__2(4 * piece_size as u64, piece_size);
    let completion = crate::completion::tr_completion::new(&bi);
    completion.add_piece(0);
    // the caller's block info changes shape: the completion keeps its own copy
    bi = tr_block_info::new__2(8 * piece_size as u64, piece_size);
    assert_eq!(bi.total_size(), 8 * piece_size as u64);
    // and the completion moves (into a Box, out again): nothing dangles
    let completion = *Box::new(completion);
    let all = |_: tr_piece_index_t| true;
    assert_eq!(completion.size_when_done(&all), 4 * piece_size as u64);
    assert_eq!(completion.left_until_done(&all), 3 * piece_size as u64);
    assert_eq!(completion.percent_done(&all), 0.25);
    // the predicate is the caller's, per call: only piece 3 wanted + piece 0 already had
    completion.invalidate_size_when_done();
    let only3 = |p: tr_piece_index_t| p == 3;
    assert_eq!(completion.size_when_done(&only3), 2 * piece_size as u64);
    assert_eq!(completion.left_until_done(&only3), piece_size as u64);
    assert_eq!(completion.status(&only3), TR_LEECH);
}

// [BUG-11b] tr_files_wanted and tr_file_priorities do not store the piece map: the map is passed per call, so the
// structs clone safely and outlive the map they were created from.
#[test]
fn tb17Bug11bFilesWantedAndPrioritiesTakeMapPerCall() {
    use crate::block_info::*;
    use crate::file_piece_map::*;
    let piece_size: u32 = 16 * 1024;
    let bi = tr_block_info::new__2(4 * piece_size as u64, piece_size);
    let sizes = [piece_size as u64, 2 * piece_size as u64, piece_size as u64];
    let (mut wanted, mut prios) = {
        let fpm = tr_file_piece_map::new__2(&bi, &sizes);
        (tr_files_wanted::new(&fpm), tr_file_priorities::new(&fpm))
    }; // the map they were made from is gone
    let fpm = tr_file_piece_map::new__2(&bi, &sizes);
    wanted.set(1, false);
    assert!(prios.set(&fpm, 2, TR_PRI_LOW));
    let (wanted2, prios2) = (wanted.clone(), prios.clone());
    assert!(wanted2.piece_wanted(&fpm, 0));
    assert!(!wanted2.piece_wanted(&fpm, 1));
    assert!(!wanted2.piece_wanted(&fpm, 2));
    assert!(wanted2.piece_wanted(&fpm, 3));
    assert_eq!(prios2.file_priority(2), TR_PRI_LOW);
    // the clone is independent of the original
    assert!(prios.set(&fpm, 2, TR_PRI_HIGH));
    assert_eq!(prios2.file_priority(2), TR_PRI_LOW);
    // an empty map rejects every file index
    let empty = tr_file_piece_map::new__2(&tr_block_info::new(), &[]);
    assert!(!prios.set(&empty, 0, TR_PRI_HIGH));
}
