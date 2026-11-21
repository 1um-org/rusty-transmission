// RW-15c golden tests (not translated from upstream; no line format, no ledger row). A child module of rw15b_regress
// (declared at its end) so it reuses that file's remote-peer harness. They pin, from outside, the order in which the
// swarm sees the events RW-15b drained and the destruction of the handshake that calls `on_handshake_done`:
// - the SentCancel events of the swarm's cancel walk reach the wishlist before the GotBlock that caused them, so a
//   cancelled block that has just arrived is never handed out again;
// - the SentCancel events of the pulse's request timeouts reach the wishlist, so the timed-out blocks are requested
//   again (after their Cancel on the wire);
// - every incoming handshake leaves the manager when it is done, on success, on failure and on a connection error.
// They pass unchanged before and after the RW-15c change.
use super::*;

// A paused torrent of four pieces of two blocks each, all zeros, so every piece a test delivers verifies.
fn two_block_torrent(this: &mut SessionTest, name: &[u8]) -> *mut tr_torrent {
    let zero_piece_sha1: [u8; 20] = [
        0x51, 0x88, 0x43, 0x18, 0x49, 0xb4, 0x61, 0x31, 0x52, 0xfd, 0x7b, 0xdb, 0xa6, 0xa3, 0xff,
        0x0a, 0x4f, 0xd6, 0x42, 0x4b,
    ];
    let mut benc: Vec<u8> = b"d4:infod6:lengthi131072e4:name".to_vec();
    benc.extend_from_slice(format!("{}:", name.len()).as_bytes());
    benc.extend_from_slice(name);
    benc.extend_from_slice(b"12:piece lengthi32768e6:pieces80:");
    for _ in 0..4 {
        benc.extend_from_slice(&zero_piece_sha1);
    }
    benc.extend_from_slice(b"ee");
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

/// Every message the remote reads during `d` (or until `done` holds), in order.
fn collect(
    r: &mut Remote,
    d: Duration,
    mut done: impl FnMut(&[(u8, Vec<u8>)]) -> bool,
) -> Vec<(u8, Vec<u8>)> {
    let deadline = Instant::now() + d;
    let mut all = Vec::new();
    loop {
        all.extend(r.take_msgs());
        if done(&all) || r.eof || Instant::now() >= deadline {
            return all;
        }
        r.pump();
    }
}

fn payload(req: (u32, u32, u32)) -> Vec<u8> {
    [
        req.0.to_be_bytes(),
        req.1.to_be_bytes(),
        req.2.to_be_bytes(),
    ]
    .concat()
}

/// The manager's count of incoming handshakes in progress, read on the session thread.
fn incoming_handshakes(session: usize) -> usize {
    on_session(session, move || {
        // SAFETY: session is the live fixture session and this runs on its thread, which owns the manager.
        unsafe {
            (*(*(session as *mut tr_session)).peer_mgr_.ptr_)
                .incoming_handshakes
                .len()
        }
    })
}

// Peer B holds requests for every block. Peer A delivers block 0 of piece 1 (two blocks per piece, so the piece stays
// incomplete and the wishlist keeps its candidate): B writes a Cancel for it, and the wishlist sees that SentCancel
// before the GotBlock, so the block is not handed out again: B never re-requests it, and B keeps one request fewer.
// (Upstream order in peer_callback_common: cancel_all_requests_for_block, then got_block.emit.)
TEST_F!(
    SessionTest,
    rw15c_cancel_walk_sent_cancel_before_got_block,
    |this| {
        let tor = two_block_torrent(this, b"rw15c-a");
        start(this, tor);
        let session = this.session_ as usize;
        let mut b = Remote::connect(session, &hash_of(tor), 40051, RESERVED_NONE);
        b.handshake();
        ASSERT_TRUE!(poll(|| connected(tor) == 1));
        b.send(BITFIELD, &[0b1111_0000]);
        b.wait_for(|m| count(m, INTERESTED) > 0);
        b.send(UNCHOKE, &[]);
        let all: Vec<(u32, u32, u32)> = (0..4u32)
            .flat_map(|p| [(p, 0, BLOCK), (p, BLOCK, BLOCK)])
            .collect();
        let msgs = b.wait_for(|m| requests(m).len() >= 8);
        EXPECT_EQ!(all, sorted(requests(&msgs)));
        let bport = b.port;
        ASSERT_TRUE!(poll(
            || stat_of(tor, bport, |s| s.activeReqsToPeer) == Some(8)
        ));

        let mut a = Remote::connect(session, &hash_of(tor), 40052, RESERVED_NONE);
        a.handshake();
        ASSERT_TRUE!(poll(|| connected(tor) == 2));
        a.send_piece(1); // piece 1, offset 0, one block

        let cancel = payload((1, 0, BLOCK));
        let mut msgs = collect(&mut b, WAIT, |m| position(m, CANCEL, &cancel).is_some());
        let at_cancel = position(&msgs, CANCEL, &cancel);
        ASSERT_TRUE!(at_cancel.is_some());
        let aport = a.port;
        ASSERT_TRUE!(poll(|| stat_of(tor, aport, |s| s.blocksToClient) == Some(1)));
        // several bandwidth pulses: B has a free request slot in each of them
        msgs.extend(collect(&mut b, Duration::from_secs(3), |_| false));
        let after: Vec<(u32, u32, u32)> = requests(&msgs[at_cancel.unwrap()..]);
        EXPECT_FALSE!(after.contains(&(1, 0, BLOCK)));
        EXPECT_EQ!(1usize, count(&msgs, CANCEL));
        ASSERT_TRUE!(poll(|| stat_of(tor, bport, |s| (
            s.cancelsToPeer,
            s.activeReqsToPeer
        )) == Some((1, 7))));
        EXPECT_EQ!(BLOCK as u64, tor_stat(tor).downloadedEver);
        EXPECT_FALSE!(a.eof || b.eof);

        remove(this, tor);
    }
);

// Request timeout (RequestTimeoutSecs = 25, no speed limit): the remote never answers its four requests. The pulse
// cancels each of them (a Cancel on the wire, counted), the SentCancel events give the blocks back to the wishlist, and
// the pulses request the same four blocks again, each after its Cancel. Takes about 26 s.
TEST_F!(
    SessionTest,
    rw15c_pulse_timeout_sent_cancel_rerequests,
    |this| {
        let tor = small_torrent(this, b"rw15c-b");
        start(this, tor);
        let session = this.session_ as usize;
        let mut r = Remote::connect(session, &hash_of(tor), 40061, RESERVED_NONE);
        r.handshake();
        ASSERT_TRUE!(poll(|| connected(tor) == 1));
        r.send(BITFIELD, &[0b1111_0000]);
        r.wait_for(|m| count(m, INTERESTED) > 0);
        r.send(UNCHOKE, &[]);
        let four = vec![block_req(0), block_req(1), block_req(2), block_req(3)];
        let msgs = r.wait_for(|m| requests(m).len() >= 4);
        EXPECT_EQ!(four, sorted(requests(&msgs)));
        let port = r.port;

        let msgs = collect(&mut r, Duration::from_secs(60), |m| {
            count(m, CANCEL) >= 4 && requests(m).len() >= 4
        });
        EXPECT_EQ!(4usize, count(&msgs, CANCEL));
        EXPECT_EQ!(four, sorted(requests(&msgs)));
        for req in &four {
            let at_cancel = position(&msgs, CANCEL, &payload(*req));
            let at_request = position(&msgs, REQUEST, &payload(*req));
            EXPECT_TRUE!(at_cancel.is_some());
            EXPECT_TRUE!(at_request.is_some());
            EXPECT_TRUE!(at_cancel < at_request);
        }
        ASSERT_TRUE!(poll(|| stat_of(tor, port, |s| (
            s.cancelsToPeer,
            s.activeReqsToPeer
        )) == Some((4, 4))));
        EXPECT_FALSE!(r.eof);

        remove(this, tor);
    }
);

// Every incoming handshake leaves the manager's set once it calls `on_handshake_done` (which destroys it): a connection
// error before any handshake byte, an unknown info hash, a paused torrent and a good handshake.
TEST_F!(
    SessionTest,
    rw15c_incoming_handshake_destroyed_when_done,
    |this| {
        let tor = small_torrent(this, b"rw15c-c");
        let paused = small_torrent(this, b"rw15c-d");
        start(this, tor);
        let session = this.session_ as usize;
        EXPECT_EQ!(0usize, incoming_handshakes(session));

        // a connection that sends nothing: its handshake waits, then the hang-up ends it through on_error
        let (ours, theirs) = UnixStream::pair().unwrap();
        theirs.set_nonblocking(true).unwrap();
        let fd = theirs.into_raw_fd();
        on_session(session, move || {
            let session = session as *mut tr_session;
            let addr = tr_socket_address::from_string(b"127.0.0.1:40071").unwrap();
            // SAFETY: session is the live fixture session and this runs on its thread; fd is a fresh socket the peer socket owns.
            unsafe {
                let socket = tr_peer_socket::new__2(&*session, &addr, fd);
                tr_session::addIncoming(session, socket);
            }
        });
        EXPECT_EQ!(1usize, incoming_handshakes(session));
        drop(ours);
        ASSERT_TRUE!(poll(|| incoming_handshakes(session) == 0));

        let mut unknown = Remote::connect(session, &[0x66; 20], 40072, RESERVED_NONE);
        EXPECT_TRUE!(unknown.wait_eof());
        ASSERT_TRUE!(poll(|| incoming_handshakes(session) == 0));

        let mut to_paused = Remote::connect(session, &hash_of(paused), 40073, RESERVED_NONE);
        EXPECT_TRUE!(to_paused.wait_eof());
        ASSERT_TRUE!(poll(|| incoming_handshakes(session) == 0));

        let mut r = Remote::connect(session, &hash_of(tor), 40074, RESERVED_NONE);
        r.handshake();
        ASSERT_TRUE!(poll(|| connected(tor) == 1));
        EXPECT_EQ!(0usize, incoming_handshakes(session));
        EXPECT_FALSE!(r.eof);

        remove(this, tor);
        remove(this, paused);
    }
);
