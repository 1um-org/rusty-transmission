// RW-15f golden tests (not translated from upstream; no line format, no ledger row).
// A child module of rw15b_regress (declared at its end, as rw15c/d/e) so it reuses that file's remote-peer harness.
// They pin, as upstream peer-mgr.cc orders them, the side effects of the code RW-15f converts to `&mut`:
// - reconnect_pulse (item 7): bad peers are closed (first loop) before the per-torrent peer limit is enforced (second
//   loop), so the limit counts the swarm after the close (peer-mgr.cc 2410-2427).
// - tr_peerMgrAddIncoming (item 2): a second connection from an address that already has an incoming handshake is
//   closed, and the first handshake is kept (`try_emplace`, peer-mgr.cc 1386-1400).
// - make_new_peer_connections / initiate_connection (item 2): an outgoing handshake's `on_done` reaches
//   on_handshake_done, which adds the peer to the swarm (peer-mgr.cc 2464-2480, 1210ff).
// - tr_swarmGetStats (item 8): the active-peer counts by direction (peer-mgr.cc 1712-1729), read through tr_torrentStat
//   so the test does not name the function whose signature RW-15f changes.
// Deterministic: the state a pulse acts on is set and the pulse is run in one session-thread closure; the remote ends
// are the test's own sockets.
// They pass unchanged on the base (A86, RW-15f step 1).
use super::*;
use std::net::{TcpListener, TcpStream};

// The pulse's own call (one place to change if the pulse's signature changes).
//
// SAFETY: session is the live fixture session; the caller runs on the session thread and holds no reference to
// the manager.
unsafe fn run_reconnect_pulse(session: *mut tr_session) {
    // SAFETY: the function's contract
    unsafe { tr_peerMgr::reconnect_pulse((*session).peer_mgr_.ptr_) };
}

// The AddPex call (one place to change: RW-15f item 4 changes tr_peerMgrAddPex's torrent argument to `&tr_torrent`).
//
// SAFETY: tor is a live torrent of the fixture session with a swarm; the caller runs on the session thread and holds
// no reference to the torrent or its swarm.
unsafe fn add_pex(tor: *mut tr_torrent, from: tr_peer_from, pex: &[tr_pex]) -> usize {
    // SAFETY: the function's contract
    unsafe { tr_peerMgrAddPex(&*tor, from, pex) }
}

/// Peers of the torrent's swarm, read where the caller is (the session thread).
fn peer_count(tor: *mut tr_torrent) -> usize {
    tr_peerMgrPeerStats(torr(tor)).len()
}

fn is_done(session: usize, tor: *mut tr_torrent) -> bool {
    let addr = tor as usize;
    // SAFETY: addr is the live torrent of the fixture session; read on the session thread.
    on_session(session, move || unsafe {
        (*(addr as *mut tr_torrent)).is_done()
    })
}

/// A started torrent fully downloaded from remote seed A (connected from 127.0.0.1:`port`), A still connected
/// (PEX is allowed, so the seed is kept although both ends are seeds).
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
    assert_eq!(1, connected(tor));
    (tor, a)
}

/// The test's end of a socket pair whose other end the caller hands to the peer manager; nothing written yet.
fn raw_pair(port: u16) -> (Remote, std::os::fd::OwnedFd) {
    let (ours, theirs) = crate::tests::test_fixtures::peer_socket_pair();
    ours.set_read_timeout(Some(Duration::from_millis(50)))
        .unwrap();
    let r = Remote {
        s: ours,
        buf: Vec::new(),
        eof: false,
        port,
    };
    (r, theirs)
}

/// The plaintext BitTorrent handshake the remote sends for `hash`.
fn remote_handshake(hash: &[u8; 20], port: u16) -> Vec<u8> {
    let mut hs = vec![19u8];
    hs.extend_from_slice(b"BitTorrent protocol");
    hs.extend_from_slice(&RESERVED_NONE);
    hs.extend_from_slice(hash);
    hs.extend_from_slice(format!("-RW15F-{port:013}").as_bytes());
    hs
}

fn incoming_count(session: usize) -> usize {
    // SAFETY: session thread; the fixture session and its manager are live; the borrow is call-scoped.
    on_session(session, move || unsafe {
        (*(*(session as *mut tr_session)).peer_mgr_.ptr_)
            .incoming_handshakes
            .len()
    })
}

// reconnect_pulse: the first loop closes the bad peer (seed A; we are a seed and PEX is off) before the second loop
// enforces the torrent's peer limit (2), so leechers B and C both stay. A pulse that enforced the limit first would cull
// one leecher (the least active) and then close A, leaving one peer.
TEST_F!(
    SessionTest,
    rw15f_reconnect_bad_peers_closed_before_swarm_limit,
    |this| {
        let (tor, mut a) = seed_from_remote(this, b"rw15f-a", 40111);
        let session = this.session_ as usize;
        let mut b = Remote::connect(session, &hash_of(tor), 40112, RESERVED_NONE);
        b.handshake();
        let mut c = Remote::connect(session, &hash_of(tor), 40113, RESERVED_NONE);
        c.handshake();
        ASSERT_TRUE!(poll(|| connected(tor) == 3));
        let addr = tor as usize;
        let (before, after) = on_session(session, move || {
            let s = session as *mut tr_session;
            let tor = addr as *mut tr_torrent;
            // SAFETY: session thread; the fixture session and torrent are live; borrows are call-scoped and no
            // reference to the manager or swarm is held across the pulse.
            unsafe {
                tr_sessionSetPexEnabled(s, false);
                tr_torrentSetPeerLimit(&mut *tor, 2);
                let before = peer_count(tor);
                run_reconnect_pulse(s);
                (before, peer_count(tor))
            }
        });
        EXPECT_EQ!(3usize, before);
        EXPECT_EQ!(2usize, after);
        EXPECT_TRUE!(stat_of(tor, 40112, |_| ()).is_some());
        EXPECT_TRUE!(stat_of(tor, 40113, |_| ()).is_some());
        EXPECT_TRUE!(a.wait_eof());
        b.pump();
        c.pump();
        EXPECT_FALSE!(b.eof);
        EXPECT_FALSE!(c.eof);
        remove(this, tor);
    }
);

// tr_peerMgrAddIncoming: two connections from the same address while the first one's handshake is pending. The second
// is closed at once and adds no handshake; the first keeps its handshake and completes it (upstream `try_emplace` and
// the `incoming_handshakes.count()` check). A form that replaced the pending handshake would close the first instead.
TEST_F!(
    SessionTest,
    rw15f_incoming_duplicate_address_keeps_first_handshake,
    |this| {
        let tor = small_torrent(this, b"rw15f-b");
        start(this, tor);
        let session = this.session_ as usize;
        let port = 40114u16;
        let (mut r1, fd1) = raw_pair(port);
        let (mut r2, fd2) = raw_pair(port);
        let base = incoming_count(session);
        let (after1, after2) = on_session(session, move || {
            let s = session as *mut tr_session;
            let addr =
                tr_socket_address::from_string(format!("127.0.0.1:{port}").as_bytes()).unwrap();
            // SAFETY: session thread; the fixture session and its manager are live; fd1/fd2 are fresh sockets the peer
            // sockets own; borrows are call-scoped.
            unsafe {
                tr_session::addIncoming(s, tr_peer_socket::new__2(&*s, &addr, fd1.into_raw_fd()));
                let after1 = (*(*s).peer_mgr_.ptr_).incoming_handshakes.len();
                tr_session::addIncoming(s, tr_peer_socket::new__2(&*s, &addr, fd2.into_raw_fd()));
                let after2 = (*(*s).peer_mgr_.ptr_).incoming_handshakes.len();
                (after1, after2)
            }
        });
        EXPECT_EQ!(base + 1, after1);
        EXPECT_EQ!(after1, after2);
        // the duplicate is closed
        EXPECT_TRUE!(r2.wait_eof());
        // the first one's handshake is still the pending one: it completes
        r1.s.write_all(&remote_handshake(&hash_of(tor), port))
            .unwrap();
        let reply = r1.handshake();
        EXPECT_EQ!(&hash_of(tor)[..], &reply[28..48]);
        ASSERT_TRUE!(poll(|| connected(tor) == 1));
        EXPECT_TRUE!(stat_of(tor, port, |_| ()).is_some());
        r1.pump();
        EXPECT_FALSE!(r1.eof);
        remove(this, tor);
    }
);

/// Accepts one connection on `l` within the wait (non-blocking accept, polled).
fn accept_within(l: &TcpListener) -> Option<TcpStream> {
    l.set_nonblocking(true).unwrap();
    let deadline = Instant::now() + WAIT;
    while Instant::now() < deadline {
        match l.accept() {
            Ok((s, _)) => {
                s.set_nonblocking(false).unwrap();
                return Some(s);
            }
            Err(e) if e.kind() == std::io::ErrorKind::WouldBlock => {
                std::thread::sleep(Duration::from_millis(20));
            }
            Err(e) => panic!("accept failed: {e}"),
        }
    }
    None
}

/// Reads exactly `n` bytes (None on EOF, error or timeout).
fn read_n(s: &mut TcpStream, n: usize) -> Option<Vec<u8>> {
    s.set_read_timeout(Some(WAIT)).unwrap();
    let mut buf = vec![0u8; n];
    s.read_exact(&mut buf).ok().map(|_| buf)
}

// make_new_peer_connections -> initiate_connection: a candidate added by tr_peerMgrAddPex (LPD, a TCP listener of the
// test; uTP off, plaintext preferred) gets an outgoing connection and a plaintext handshake; when the test answers it,
// the handshake's `on_done` reaches on_handshake_done, which adds the outgoing peer to the torrent's swarm.
TEST_F!(
    SessionTest,
    rw15f_outgoing_handshake_done_adds_peer,
    |this| {
        let tor = small_torrent(this, b"rw15f-c");
        start(this, tor);
        let session = this.session_ as usize;
        let l = TcpListener::bind("127.0.0.1:0").unwrap();
        let port = l.local_addr().unwrap().port();
        let addr = tor as usize;
        let added = on_session(session, move || {
            let s = session as *mut tr_session;
            let tor = addr as *mut tr_torrent;
            let c = tr_socket_address::from_string(format!("127.0.0.1:{port}").as_bytes()).unwrap();
            let pex = [tr_pex {
                socket_address: c,
                flags: 0,
            }];
            // SAFETY: session thread; the fixture session and torrent are live; borrows are call-scoped.
            unsafe {
                tr_sessionSetUTPEnabled(s, false);
                tr_sessionSetEncryption(&mut *s, TR_CLEAR_PREFERRED);
                add_pex(tor, TR_PEER_FROM_LPD, &pex)
            }
        });
        EXPECT_EQ!(1usize, added);
        // the bandwidth pulse's reconnect step picks the candidate
        let conn = accept_within(&l);
        ASSERT_TRUE!(conn.is_some());
        let mut conn = conn.unwrap();
        let hs = read_n(&mut conn, 68);
        ASSERT_TRUE!(hs.is_some());
        let hs = hs.unwrap();
        EXPECT_EQ!(&b"\x13BitTorrent protocol"[..], &hs[..20]);
        EXPECT_EQ!(&hash_of(tor)[..], &hs[28..48]);
        conn.write_all(&remote_handshake(&hash_of(tor), port))
            .unwrap();
        ASSERT_TRUE!(poll(|| connected(tor) == 1));
        EXPECT_EQ!(1u16, tor_stat(tor).peersFrom[TR_PEER_FROM_LPD.0 as usize]);
        EXPECT_TRUE!(stat_of(tor, port, |s| !s.isIncoming) == Some(true));
        remove(this, tor);
    }
);

// tr_swarmGetStats (through tr_torrentStat): leeching from remote seed A, which has unchoked us while we are interested,
// counts one peer sending to us and none getting from us; one connected peer, from INCOMING.
TEST_F!(SessionTest, rw15f_swarm_stats_active_by_direction, |this| {
    let tor = small_torrent(this, b"rw15f-d");
    start(this, tor);
    let session = this.session_ as usize;
    let mut a = Remote::connect(session, &hash_of(tor), 40115, RESERVED_NONE);
    a.handshake();
    ASSERT_TRUE!(poll(|| connected(tor) == 1));
    a.send(BITFIELD, &[0b1111_0000]);
    a.wait_for(|m| count(m, INTERESTED) > 0);
    a.send(UNCHOKE, &[]);
    let msgs = a.wait_for(|m| !requests(m).is_empty());
    ASSERT_TRUE!(!requests(&msgs).is_empty());
    ASSERT_TRUE!(poll(|| tor_stat(tor).peersSendingToUs == 1));
    let st = tor_stat(tor);
    EXPECT_EQ!(1u16, st.peersConnected);
    EXPECT_EQ!(1u16, st.peersSendingToUs);
    EXPECT_EQ!(0u16, st.peersGettingFromUs);
    EXPECT_EQ!(1u16, st.peersFrom[TR_PEER_FROM_INCOMING.0 as usize]);
    remove(this, tor);
});
