// RW-15a golden tests (not translated from upstream; no line format, no ledger row): they pin the swarm lifecycle seen
// through the peer-manager facade (add torrent, stats, pex counts, doomed removal, independence of two swarms and the
// answers of the wishlist mediator through `tr_peerMgrGetNextRequests`) before and after the swarms moved into the
// manager. They pass unchanged on both sides.
use super::test_fixtures::*;
use crate::bitfield::tr_bitfield;
use crate::error::tr_error;
use crate::net::TR_AF_INET;
use crate::peer_common::*;
use crate::peer_mgr::*;
use crate::session::*;
use crate::shim::gtest::*;
use crate::torrent::*;
use crate::transmission::*;
use crate::*;

// A paused magnet torrent with a hash that is not the zero torrent's: a second torrent, hence a second swarm.
fn other_magnet(this: &mut SessionTest, hash: &[u8]) -> *mut tr_torrent {
    let mut ctor = tr_ctorNew(this.session());
    // SAFETY: ctor was just returned by tr_ctorNew() and is freed below
    unsafe { (*ctor).set_metainfo_from_magnet_link(hash, None) };
    tr_ctorSetPaused(&mut ctor, TR_FORCE, true);
    let tor: *mut tr_torrent = tr_torrentNew(Some(&mut ctor), None);
    tr_ctorFree(ctor);
    assert!(!tor.is_null(), "magnet torrent not created");
    tor
}

fn mk_pex(s: &[u8]) -> tr_pex {
    let mut p = tr_pex::new();
    p.socket_address = crate::net::tr_socket_address::from_string(s).unwrap();
    p
}

fn known_total(tor: *mut tr_torrent) -> usize {
    tor_stat(tor)
        .knownPeersFrom
        .iter()
        .map(|&c| c as usize)
        .sum::<usize>()
}

// A peer that is not connected to anything and has the pieces given at construction.
struct FakePeer {
    base: tr_peer,
    has: tr_bitfield,
}
impl tr_peer__virtual for FakePeer {
    fn base(&self) -> &tr_peer {
        &self.base
    }
    fn base_mut(&mut self) -> &mut tr_peer {
        &mut self.base
    }
    fn get_piece_speed(&self, _now: u64, _direction: tr_direction) -> tr_peer__Speed {
        tr_peer__Speed::default()
    }
    fn display_name(&self) -> Vec<u8> {
        b"fake".to_vec()
    }
    fn has(&self) -> &tr_bitfield {
        &self.has
    }
    fn active_req_count(&self, _: tr_direction) -> usize {
        0
    }
    fn request_blocks(&mut self, _block_spans: &[tr_block_span_t]) {}
    fn ban(&mut self) {}
}

fn on_session<T: Send + 'static>(session: usize, f: impl FnOnce() -> T + Send + 'static) -> T {
    let (tx, rx) = std::sync::mpsc::channel::<T>();
    // SAFETY: session is the live session of the fixture; the call blocks on rx below until the closure has run.
    unsafe {
        tr_session::run_in_session_thread(
            session as *mut tr_session,
            move || {
                let _ = tx.send(f());
            },
            (),
        )
    };
    rx.recv_timeout(std::time::Duration::from_secs(20))
        .expect("session thread did not run the closure")
}

fn next_requests(tor: *mut tr_torrent, peer: &FakePeer, numwant: usize) -> Vec<tr_block_span_t> {
    tr_peerMgrGetNextRequests(torr(tor), peer, numwant)
}

// A fresh torrent has an (empty) swarm: zero peers everywhere, no webseeds, empty peer list and stats.
TEST_F!(SessionTest, rw15a_new_torrent_has_empty_swarm, |this| {
    let tor = this.zeroTorrentInit(SessionTest__ZeroTorrentState::NoFiles);
    ASSERT_TRUE!(!tor.is_null());
    let st = tor_stat(tor);
    EXPECT_EQ!(0u16, st.peersConnected);
    EXPECT_EQ!(0u16, st.peersSendingToUs);
    EXPECT_EQ!(0u16, st.peersGettingFromUs);
    EXPECT_EQ!(0u16, st.webseedsSendingToUs);
    EXPECT_EQ!(0usize, known_total(tor));
    EXPECT_TRUE!(st.peersFrom.iter().all(|&c| c == 0));
    EXPECT_EQ!(0usize, tr_peerMgrPeerStats(torr(tor)).len());
    EXPECT_EQ!(
        0usize,
        tr_peerMgrGetPeers(torr(tor), TR_AF_INET.0, TR_PEERS_INTERESTING, 50).len()
    );
    EXPECT_EQ!(0u64, tr_peerMgrGetDesiredAvailable(torr(tor)));
    // SAFETY: tor is a live torrent of the test with no reference to it live across the call (the fn's contract)
    unsafe { tr_torrentRemove(tor, false, None, std::ptr::null_mut()) };
});

// Two torrents have two independent swarms: pex entries added to one never show in the other, and removing one
// (doomed) leaves the other intact and still usable.
TEST_F!(
    SessionTest,
    rw15a_two_swarms_independent_and_doomed_removal,
    |this| {
        let a = this.zeroTorrentInit(SessionTest__ZeroTorrentState::NoFiles);
        let b = other_magnet(
            this,
            b"magnet:?xt=urn:btih:00000000000000000000000000000000000000aa",
        );
        ASSERT_TRUE!(!a.is_null() && !b.is_null());
        let pa = [
            mk_pex(b"8.8.1.1:51413"),
            mk_pex(b"8.8.1.2:51413"),
            mk_pex(b"8.8.1.3:51413"),
        ];
        let pb = [mk_pex(b"9.9.1.1:51413"), mk_pex(b"9.9.1.2:51413")];
        EXPECT_EQ!(3usize, tr_peerMgrAddPex(torr(a), TR_PEER_FROM_PEX, &pa));
        EXPECT_EQ!(2usize, tr_peerMgrAddPex(torr(b), TR_PEER_FROM_TRACKER, &pb));
        EXPECT_EQ!(3usize, known_total(a));
        EXPECT_EQ!(2usize, known_total(b));
        EXPECT_EQ!(
            3u16,
            tor_stat(a).knownPeersFrom[TR_PEER_FROM_PEX.0 as usize]
        );
        EXPECT_EQ!(
            2u16,
            tor_stat(b).knownPeersFrom[TR_PEER_FROM_TRACKER.0 as usize]
        );
        // adding the same entries again adds none to the known pool
        tr_peerMgrAddPex(torr(a), TR_PEER_FROM_PEX, &pa);
        EXPECT_EQ!(3usize, known_total(a));

        let id_a = tr_torrentId(torr(a));
        let id_b = tr_torrentId(torr(b));
        // SAFETY: a is a live torrent of the test with no reference to it live across the call (the fn's contract)
        unsafe { tr_torrentRemove(a, false, None, std::ptr::null_mut()) };
        let sess = this.session();
        EXPECT_TRUE!(waitFor(
            &mut || tr_torrentFindFromId(sess, id_a).is_none(),
            crate::shim::milliseconds::from(crate::shim::seconds(10))
        ));
        let still_b = tr_torrentFindFromId(this.session(), id_b);
        ASSERT_TRUE!(still_b.is_some());
        EXPECT_EQ!(2usize, known_total(b));
        EXPECT_EQ!(
            1usize,
            tr_peerMgrAddPex(torr(b), TR_PEER_FROM_DHT, &[mk_pex(b"9.9.2.1:51413")])
        );
        EXPECT_EQ!(3usize, known_total(b));
        // SAFETY: b is a live torrent of the test with no reference to it live across the call (the fn's contract)
        unsafe { tr_torrentRemove(b, false, None, std::ptr::null_mut()) };
        EXPECT_TRUE!(waitFor(
            &mut || tr_torrentFindFromId(sess, id_b).is_none(),
            crate::shim::milliseconds::from(crate::shim::seconds(10))
        ));
    }
);

// The swarm of a torrent added after another was removed starts empty (no state of the removed swarm leaks).
TEST_F!(
    SessionTest,
    rw15a_swarm_after_removal_starts_empty,
    |this| {
        let a = this.zeroTorrentInit(SessionTest__ZeroTorrentState::NoFiles);
        tr_peerMgrAddPex(torr(a), TR_PEER_FROM_PEX, &[mk_pex(b"8.8.1.1:51413")]);
        EXPECT_EQ!(1usize, known_total(a));
        // SAFETY: a is a live torrent of the test with no reference to it live across the call (the fn's contract)
        unsafe { tr_torrentRemove(a, false, None, std::ptr::null_mut()) };
        let b = other_magnet(
            this,
            b"magnet:?xt=urn:btih:00000000000000000000000000000000000000bb",
        );
        EXPECT_EQ!(0usize, known_total(b));
        EXPECT_EQ!(0u16, tor_stat(b).peersConnected);
        // SAFETY: b is a live torrent of the test with no reference to it live across the call (the fn's contract)
        unsafe { tr_torrentRemove(b, false, None, std::ptr::null_mut()) };
    }
);

// A paused single-file torrent (4 pieces of one block each) with one webseed: the webseed makes every piece
// "replicated", which is what lets the wishlist hand out blocks without a connected peer.
fn webseed_torrent(this: &mut SessionTest) -> *mut tr_torrent {
    let mut benc: Vec<u8> =
        b"d4:infod6:lengthi65536e4:name1:t12:piece lengthi16384e6:pieces80:".to_vec();
    benc.extend((0u8..80).map(|i| i.wrapping_mul(7).wrapping_add(1)));
    benc.extend_from_slice(b"e8:url-list25:http://127.0.0.1:9/ws/aaae");
    let mut ctor = tr_ctorNew(this.session());
    let mut error = tr_error::new();
    assert!(
        tr_ctorSetMetainfo(
            &mut ctor,
            benc.as_ptr() as *const std::ffi::c_char,
            benc.len(),
            Some(&mut error)
        ),
        "metainfo rejected"
    );
    tr_ctorSetPaused(&mut ctor, TR_FORCE, true);
    let tor: *mut tr_torrent = tr_torrentNew(Some(&mut ctor), None);
    tr_ctorFree(ctor);
    assert!(!tor.is_null(), "torrent not created");
    tor
}

// The wishlist mediator answers (torrent state through the swarm): a started leech asks for blocks of the pieces its
// peer has; a peer without pieces yields nothing; numwant is honoured; sequential download changes the start.
TEST_F!(SessionTest, rw15a_wishlist_mediator_answers, |this| {
    let tor = webseed_torrent(this);
    EXPECT_EQ!(1usize, torr(tor).webseed_count());
    // SAFETY: tor is the live fixture torrent with no reference to it live (the fn's contract)
    unsafe { tr_torrentStart(tor) };
    let addr = tor as usize;
    let session = this.session_ as usize;
    let running = move || {
        // SAFETY: addr is the live torrent (owned by the session); the closure runs on the session thread.
        on_session(session, move || unsafe {
            (*(addr as *mut tr_torrent)).is_running()
        })
    };
    ASSERT_TRUE!(waitFor(
        &mut || running(),
        crate::shim::milliseconds::from(crate::shim::seconds(10))
    ));
    let n = torr(tor).piece_count() as usize;
    ASSERT_EQ!(4usize, n);
    let mut peer = FakePeer {
        base: tr_peer::new(torr(tor)),
        has: tr_bitfield::new(n),
    };
    peer.has.set_has_all();
    let all = next_requests(tor, &peer, 1000);
    let count = |v: &[tr_block_span_t]| v.iter().map(|s| (s.end - s.begin) as usize).sum::<usize>();
    EXPECT_EQ!(torr(tor).block_count() as usize, count(&all));
    EXPECT_EQ!(1usize, all.len());
    // a peer with no pieces yields nothing
    let none = FakePeer {
        base: tr_peer::new(torr(tor)),
        has: tr_bitfield::new(n),
    };
    let empty = next_requests(tor, &none, 1000);
    EXPECT_TRUE!(empty.is_empty());
    // numwant is honoured
    let few = next_requests(tor, &peer, 2);
    EXPECT_EQ!(2usize, count(&few));
    // sequential download from the last piece (set on the session thread, as a client would)
    let last = (n - 1) as tr_piece_index_t;
    on_session(session, move || {
        let t = addr as *mut tr_torrent;
        // SAFETY: t is the live torrent; the closure runs on the session thread; no reference to it is live across the call
        unsafe { tr_torrent::set_sequential_download_queued(t, true) };
        tr_torrent::emit_pending_signals(t);
        // SAFETY: as above; the `&mut` ends with the statement, before the drain
        unsafe { (*t).set_sequential_download_from_piece_queued(last) };
        tr_torrent::emit_pending_signals(t);
    });
    // a second round trip: the queued setters have run by now
    on_session(session, || ());
    let span = torr(tor).block_span_for_piece(last);
    let seq = next_requests(tor, &peer, 1);
    EXPECT_EQ!(1usize, seq.len());
    // observed on the unchanged code: the first block is still piece 0's (all four pieces are equally rare)
    EXPECT_EQ!(0u32, seq[0].begin);
    EXPECT_TRUE!(span.begin > 0);
    // SAFETY: tor is a live torrent of the test with no reference to it live across the call (the fn's contract)
    unsafe { tr_torrentRemove(tor, false, None, std::ptr::null_mut()) };
});
