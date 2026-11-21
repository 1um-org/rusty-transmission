// RW-15e golden tests (not translated from upstream; no line format, no ledger row).
// A child module of rw15b_regress (declared at its end) so it reuses that file's remote-peer harness.
// They pin the order of the side effects of the three manager pulses that RW-15e converts to `&mut self, ctx`,
// as upstream peer-mgr.cc orders them:
// - bandwidth_pulse: pumpAllPeers, allocate, then per torrent in list order `do_idle_work` (completeness check and
//   its `done_` signal, emitted at once), then reconnect_pulse. A torrent that completes in the pulse has emitted
//   `done_` while its peers are all still connected, and its seed peers (no PEX) are closed in the same pulse.
//   With two torrents, the second torrent's idle work has not run when the first one's `done_` observers run.
// - reconnect_pulse: bad peers are closed before new outgoing connections are picked, so the slot freed by the
//   close is used in the same pulse; `tr_peerMgrAddPex` adds the candidate (facade return value and pool count).
// - rechoke_pulse: per torrent, the seed-limit stop (and its session callback) runs before the choke decisions, and
//   a torrent the callback stops is not rechoked.
// Deterministic: the state a pulse acts on is set in one session-thread closure, and what happens after the pulse
// is read in a closure queued from inside the pulse (it runs after the timer callback returns, before the next pulse).
// They pass unchanged on the base (A82, RW-15e phase 1).
use super::*;
use crate::observable::ObserverTag;
use std::sync::{Arc, Mutex};

thread_local! {
    // Observer tags live on the session thread (they hold an `Rc`); cleared by `drop_tags` before the torrent goes.
    static TAGS: std::cell::RefCell<Vec<ObserverTag>> = const { std::cell::RefCell::new(Vec::new()) };
}

fn drop_tags(session: usize) {
    on_session(session, || TAGS.with(|t| t.borrow_mut().clear()));
}

fn is_done(session: usize, tor: *mut tr_torrent) -> bool {
    let addr = tor as usize;
    // SAFETY: addr is the live torrent of the fixture session; read on the session thread.
    on_session(session, move || unsafe {
        (*(addr as *mut tr_torrent)).is_done()
    })
}

/// Peers of the torrent's swarm, read where the caller is (the session thread).
fn peer_count(tor: *mut tr_torrent) -> usize {
    tr_peerMgrPeerStats(torr(tor)).len()
}

/// A started torrent fully downloaded from remote seed A (connected from 127.0.0.1:`port`), A still connected.
fn seed_from_remote(this: &mut SessionTest, name: &[u8], port: u16) -> (*mut tr_torrent, Remote) {
    let tor = small_torrent(this, name);
    start(this, tor);
    let session = this.session_ as usize;
    let mut a = Remote::connect(session, &hash_of(tor), port, RESERVED_NONE);
    a.handshake();
    assert!(poll(|| connected(tor) == 1), "seed A not connected");
    a.send(BITFIELD, &[0b1111_0000]);
    a.wait_for(|m| count(m, INTERESTED) > 0);
    a.send(UNCHOKE, &[]);
    let msgs = a.wait_for(|m| requests(m).len() >= 4);
    assert_eq!(4, requests(&msgs).len(), "four requests expected");
    for piece in 0..4 {
        a.send_piece(piece);
    }
    assert!(poll(|| is_done(session, tor)), "torrent did not complete");
    // PEX is allowed, so the seed peer is kept (30 s) although both ends are seeds
    assert_eq!(1, connected(tor));
    (tor, a)
}

/// Undoes the completeness of a finished torrent so the next bandwidth pulse's `do_idle_work` finds it complete again
/// (the state `on_piece_completed` leaves: pieces present, completeness check pending). Session thread only.
///
/// # Safety
/// `tor` is a live torrent and the caller runs on the session thread.
// SAFETY: the caller upholds the `# Safety` contract above
unsafe fn make_completion_pending(tor: *mut tr_torrent) {
    // SAFETY: the caller's contract; a call-scoped borrow
    let t = unsafe { &mut *tor };
    t.completeness_ = TR_LEECH;
    t.needs_completeness_check_ = true;
}

// The pulse's own call (one place to change if the pulse's signature changes).
//
// SAFETY: session is the live fixture session; the caller runs on the session thread and holds no reference to
// the manager.
unsafe fn run_reconnect_pulse(session: *mut tr_session) {
    // SAFETY: the function's contract
    unsafe { tr_peerMgr::reconnect_pulse((*session).peer_mgr_.ptr_) };
}

// bandwidth_pulse: the completeness found by `do_idle_work` emits `done_` with the seed peer still connected; the
// pulse's reconnect step (after the torrent upkeep) then closes that peer (we are a seed, it is a seed, PEX is off).
// A closure queued from the `done_` observer runs right after the pulse and sees the peer gone.
TEST_F!(
    SessionTest,
    rw15e_bandwidth_done_signal_before_reconnect_close,
    |this| {
        let (tor, mut a) = seed_from_remote(this, b"rw15e-a", 40091);
        let session = this.session_ as usize;
        let log: Arc<Mutex<Vec<String>>> = Arc::new(Mutex::new(Vec::new()));
        let addr = tor as usize;
        let log2 = log.clone();
        let precond = on_session(session, move || {
            let s = session as *mut tr_session;
            let tor = addr as *mut tr_torrent;
            // SAFETY: session thread; s and tor are the live fixture session and torrent; borrows are call-scoped.
            unsafe {
                tr_sessionSetPexEnabled(s, false);
                make_completion_pending(tor);
                let tag = (*tor).done_.observe(Box::new(move |_| {
                    log2.lock().unwrap().push(format!(
                        "done peers={}",
                        peer_count(addr as *mut tr_torrent)
                    ));
                    let log3 = log2.clone();
                    tr_session::queue_session_thread(session as *mut tr_session, move || {
                        log3.lock().unwrap().push(format!(
                            "after peers={}",
                            peer_count(addr as *mut tr_torrent)
                        ));
                    });
                }));
                TAGS.with(|t| t.borrow_mut().push(tag));
                (peer_count(tor), (*tor).is_done())
            }
        });
        EXPECT_EQ!((1usize, false), precond);
        ASSERT_TRUE!(poll(|| log.lock().unwrap().len() >= 2));
        EXPECT_EQ!(
            vec!["done peers=1".to_string(), "after peers=0".to_string()],
            log.lock().unwrap().clone()
        );
        EXPECT_TRUE!(a.wait_eof());
        drop_tags(session);
        remove(this, tor);
    }
);

// bandwidth_pulse: the torrent upkeep runs per torrent in the session's list order, idle work and signal emit of one
// torrent before the next torrent's idle work. Two torrents complete in the same pulse: their `done_` observers run in
// list order, and when the first one's runs the second is not complete yet.
TEST_F!(
    SessionTest,
    rw15e_bandwidth_upkeep_per_torrent_in_list_order,
    |this| {
        let (t1, _a1) = seed_from_remote(this, b"rw15e-b1", 40092);
        let (t2, _a2) = seed_from_remote(this, b"rw15e-b2", 40093);
        let session = this.session_ as usize;
        let log: Arc<Mutex<Vec<(tr_torrent_id_t, bool)>>> = Arc::new(Mutex::new(Vec::new()));
        let (p1, p2) = (t1 as usize, t2 as usize);
        let log2 = log.clone();
        let list_order = on_session(session, move || {
            let s = session as *mut tr_session;
            let ids = [p1, p2];
            // SAFETY: session thread; the fixture session and both torrents are live; borrows are call-scoped.
            unsafe {
                for (i, &p) in ids.iter().enumerate() {
                    let other = ids[1 - i];
                    make_completion_pending(p as *mut tr_torrent);
                    let log3 = log2.clone();
                    let tag = (*(p as *mut tr_torrent))
                        .done_
                        .observe(Box::new(move |(id, _)| {
                            let other_done = (*(other as *mut tr_torrent)).is_done();
                            log3.lock().unwrap().push((id, other_done));
                        }));
                    TAGS.with(|t| t.borrow_mut().push(tag));
                }
                let mine = [
                    (*(p1 as *mut tr_torrent)).id(),
                    (*(p2 as *mut tr_torrent)).id(),
                ];
                (*s).torrents()
                    .iter()
                    .map(|&t| (*t).id())
                    .filter(|id| mine.contains(id))
                    .collect::<Vec<_>>()
            }
        });
        ASSERT_EQ!(2usize, list_order.len());
        ASSERT_TRUE!(poll(|| log.lock().unwrap().len() >= 2));
        let got = log.lock().unwrap().clone();
        EXPECT_EQ!(vec![(list_order[0], false), (list_order[1], true)], got);
        drop_tags(session);
        remove(this, t1);
        remove(this, t2);
    }
);

// reconnect_pulse: the bad peer (seed A; we are a seed and PEX is off) is closed before the new outgoing connections
// are picked, so the slot it frees (peer limit 2, leecher B stays) goes to the candidate in the same pulse. Also
// pins tr_peerMgrAddPex's return value and the pool count (the candidate is loopback, so it is added as LPD: PEX refuses it).
TEST_F!(
    SessionTest,
    rw15e_reconnect_close_before_new_connections,
    |this| {
        let (tor, mut a) = seed_from_remote(this, b"rw15e-c", 40094);
        let session = this.session_ as usize;
        let mut b = Remote::connect(session, &hash_of(tor), 40095, RESERVED_NONE);
        b.handshake();
        ASSERT_TRUE!(poll(|| connected(tor) == 2));
        let pex_before = tor_stat(tor).knownPeersFrom[TR_PEER_FROM_LPD.0 as usize];
        let addr = tor as usize;
        let (added, readded, before, after, attempted) = on_session(session, move || {
            let s = session as *mut tr_session;
            let tor = addr as *mut tr_torrent;
            let c = tr_socket_address::from_string(b"127.0.0.1:40096").unwrap();
            let pex = [tr_pex {
                socket_address: c.clone(),
                flags: 0,
            }];
            // SAFETY: session thread; the fixture session and torrent are live; borrows are call-scoped and no
            // reference to the manager or swarm is held across the pulse.
            unsafe {
                tr_sessionSetPexEnabled(s, false);
                tr_torrentSetPeerLimit(&mut *tor, 2);
                let added = tr_peerMgrAddPex(&*tor, TR_PEER_FROM_LPD, &pex);
                let readded = tr_peerMgrAddPex(&*tor, TR_PEER_FROM_LPD, &pex);
                let before = peer_count(tor);
                run_reconnect_pulse(s);
                let after = peer_count(tor);
                let attempted = (*(*tor).swarm_ptr())
                    .get_existing_peer_info(&c)
                    .is_some_and(|i| i.borrow().connection_attempt_time() != 0);
                (added, readded, before, after, attempted)
            }
        });
        EXPECT_EQ!(1usize, added);
        EXPECT_EQ!(1usize, readded);
        EXPECT_EQ!(2usize, before);
        EXPECT_EQ!(1usize, after);
        EXPECT_TRUE!(attempted);
        EXPECT_EQ!(
            pex_before + 1,
            tor_stat(tor).knownPeersFrom[TR_PEER_FROM_LPD.0 as usize]
        );
        EXPECT_TRUE!(a.wait_eof());
        b.pump();
        EXPECT_FALSE!(b.eof);
        remove(this, tor);
    }
);

static RATIO_HITS: Mutex<Vec<(bool, bool)>> = Mutex::new(Vec::new());
static RATIO_B_PORT: std::sync::atomic::AtomicU16 = std::sync::atomic::AtomicU16::new(0);

// The session's ratio-limit callback: records whether leecher B is unchoked (uploading-to) and interested, then
// stops the torrent at once (on the session thread, tr_torrentStop runs synchronously).
fn on_ratio_hit(
    _session: *mut tr_session,
    tor: *mut tr_torrent,
    _user_data: *mut std::ffi::c_void,
) {
    let port = RATIO_B_PORT.load(std::sync::atomic::Ordering::SeqCst);
    let b = stat_of(tor, port, |s| (!s.peerIsChoked, s.peerIsInterested)).unwrap_or((false, false));
    RATIO_HITS.lock().unwrap().push(b);
    // SAFETY: tor is the live torrent the callback was given, on the session thread; no reference to it is live
    unsafe { tr_torrentStop(tor) };
}

// rechoke_pulse: per torrent, stop_if_seed_limit_reached (and the session's ratio-limit callback) runs before the
// choke decisions; the callback stops the torrent, so the pulse's second `is_running` check skips rechokeUploads:
// interested leecher B is never unchoked, it only sees the connection close.
TEST_F!(
    SessionTest,
    rw15e_rechoke_seed_limit_stop_before_choke,
    |this| {
        let (tor, mut a) = seed_from_remote(this, b"rw15e-d", 40097);
        let session = this.session_ as usize;
        let b_port = 40098u16;
        RATIO_B_PORT.store(b_port, std::sync::atomic::Ordering::SeqCst);
        let mut b = Remote::connect(session, &hash_of(tor), b_port, RESERVED_NONE);
        b.handshake();
        ASSERT_TRUE!(poll(|| connected(tor) == 2));
        b.send(INTERESTED, &[]);
        ASSERT_TRUE!(poll(
            || stat_of(tor, b_port, |s| s.peerIsInterested) == Some(true)
        ));
        let addr = tor as usize;
        let precond = on_session(session, move || {
            let s = session as *mut tr_session;
            let tor = addr as *mut tr_torrent;
            // SAFETY: session thread; the fixture session, its manager and the torrent are live; borrows are call-scoped.
            unsafe {
                let choked = stat_of(tor, b_port, |st| st.peerIsChoked);
                tr_sessionSetRatioLimitHitCallback(
                    &mut *s,
                    Some(on_ratio_hit),
                    std::ptr::null_mut(),
                );
                tr_torrentSetRatioMode(&mut *tor, TR_RATIOLIMIT_SINGLE);
                tr_torrentSetRatioLimit(&mut *tor, 0.0);
                (*(*s).peer_mgr_.ptr_).rechokeSoon();
                choked
            }
        });
        // B is interested and still choked when the rechoke is triggered (the last rechoke ran before B was interested)
        EXPECT_EQ!(Some(true), precond);
        let msgs = b.wait_for(|_| false);
        EXPECT_TRUE!(b.eof);
        EXPECT_EQ!(0usize, count(&msgs, UNCHOKE));
        EXPECT_EQ!(vec![(false, true)], RATIO_HITS.lock().unwrap().clone());
        EXPECT_TRUE!(a.wait_eof());
        on_session(session, move || {
            // SAFETY: session thread; the fixture session is live.
            unsafe {
                tr_sessionSetRatioLimitHitCallback(
                    &mut *(session as *mut tr_session),
                    None,
                    std::ptr::null_mut(),
                )
            };
        });
        remove(this, tor);
    }
);

static INTERLEAVE_HITS: Mutex<Vec<Option<bool>>> = Mutex::new(Vec::new());
static INTERLEAVE_FIRST: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);
static INTERLEAVE_B_PORT: std::sync::atomic::AtomicU16 = std::sync::atomic::AtomicU16::new(0);

// The ratio-limit callback of the interleave test (fires for the second torrent in list order only): records whether
// leecher B of the first torrent is unchoked at that moment, then stops the second torrent.
fn on_ratio_hit_interleave(
    _session: *mut tr_session,
    tor: *mut tr_torrent,
    _user_data: *mut std::ffi::c_void,
) {
    let first = INTERLEAVE_FIRST.load(std::sync::atomic::Ordering::SeqCst) as *mut tr_torrent;
    let port = INTERLEAVE_B_PORT.load(std::sync::atomic::Ordering::SeqCst);
    let b_unchoked = stat_of(first, port, |s| !s.peerIsChoked);
    INTERLEAVE_HITS.lock().unwrap().push(b_unchoked);
    // SAFETY: tor is the live torrent the callback was given, on the session thread; no reference to it is live
    unsafe { tr_torrentStop(tor) };
}

// rechoke_pulse: the loop is one pass per torrent in list order (peer-mgr.cc 2207-2223): the first torrent's
// rechokeUploads has run (its interested leecher B is unchoked) before the second torrent's seed-limit check and its
// session callback. A sequencer that runs every torrent's stop step first and every rechoke after fails this
// (review A82 RW-15e finding 8).
TEST_F!(SessionTest, rw15e_rechoke_per_torrent_interleave, |this| {
    let (t1, mut a1) = seed_from_remote(this, b"rw15e-e1", 40099);
    let (t2, mut a2) = seed_from_remote(this, b"rw15e-e2", 40100);
    let session = this.session_ as usize;
    let (p1, p2) = (t1 as usize, t2 as usize);
    // list order of the two torrents (the pulse walks the session's list)
    let order = on_session(session, move || {
        let s = session as *mut tr_session;
        // SAFETY: session thread; the fixture session and both torrents are live; borrows are call-scoped.
        unsafe {
            let mine = [
                (*(p1 as *mut tr_torrent)).id(),
                (*(p2 as *mut tr_torrent)).id(),
            ];
            (*s).torrents()
                .iter()
                .filter(|&&t| mine.contains(&(*t).id()))
                .map(|&t| t as usize)
                .collect::<Vec<_>>()
        }
    });
    ASSERT_EQ!(2usize, order.len());
    let (first, second) = (order[0], order[1]);
    let b_port = 40101u16;
    INTERLEAVE_FIRST.store(first, std::sync::atomic::Ordering::SeqCst);
    INTERLEAVE_B_PORT.store(b_port, std::sync::atomic::Ordering::SeqCst);
    let first_tor = first as *mut tr_torrent;
    let mut b = Remote::connect(session, &hash_of(first_tor), b_port, RESERVED_NONE);
    b.handshake();
    ASSERT_TRUE!(poll(|| connected(first_tor) == 2));
    b.send(INTERESTED, &[]);
    ASSERT_TRUE!(poll(
        || stat_of(first_tor, b_port, |s| s.peerIsInterested) == Some(true)
    ));
    let precond = on_session(session, move || {
        let s = session as *mut tr_session;
        let second = second as *mut tr_torrent;
        // SAFETY: session thread; the fixture session, its manager and both torrents are live; borrows are
        // call-scoped.
        unsafe {
            let choked = stat_of(first as *mut tr_torrent, b_port, |st| st.peerIsChoked);
            tr_sessionSetRatioLimitHitCallback(
                &mut *s,
                Some(on_ratio_hit_interleave),
                std::ptr::null_mut(),
            );
            tr_torrentSetRatioMode(&mut *second, TR_RATIOLIMIT_SINGLE);
            tr_torrentSetRatioLimit(&mut *second, 0.0);
            (*(*s).peer_mgr_.ptr_).rechokeSoon();
            choked
        }
    });
    // B is interested and still choked when the rechoke is triggered
    EXPECT_EQ!(Some(true), precond);
    let msgs = b.wait_for(|m| count(m, UNCHOKE) > 0);
    EXPECT_EQ!(1usize, count(&msgs, UNCHOKE));
    ASSERT_TRUE!(poll(|| !INTERLEAVE_HITS.lock().unwrap().is_empty()));
    // the second torrent's callback saw the first torrent's B already unchoked
    EXPECT_EQ!(vec![Some(true)], INTERLEAVE_HITS.lock().unwrap().clone());
    // the stopped second torrent closed its seed
    if second == p1 {
        EXPECT_TRUE!(a1.wait_eof());
    } else {
        EXPECT_TRUE!(a2.wait_eof());
    }
    on_session(session, move || {
        // SAFETY: session thread; the fixture session is live.
        unsafe {
            tr_sessionSetRatioLimitHitCallback(
                &mut *(session as *mut tr_session),
                None,
                std::ptr::null_mut(),
            )
        };
    });
    remove(this, t1);
    remove(this, t2);
});
