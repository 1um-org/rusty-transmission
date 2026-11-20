// RW-15d golden tests (not translated from upstream; no line format, no ledger row). A child module of rw15b_regress
// (declared at its end) so it reuses that file's remote-peer harness. They pin, from outside:
// - on_got_port_duplicate_connection: two incoming peers announce the same listen port; the swarm keeps one connection
//   to that address and disconnects the other, and the known pool counts the address once;
// - the pulse's request timeouts give their blocks back to the wishlist before the same pulse picks new requests, so the
//   re-requests leave in the same pulse as the Cancels (a drain moved after the pulse's requests delays them a pulse);
// - the facade (`tr_peerMgr*` by `&tr_torrent`) and the peer-info pulse as seen through the stats.
// They pass unchanged before and after the RW-15d change.
use super::*;

/// Every message the remote reads during `d` (or until `done` holds), each with the time it was read.
fn collect_timed(
    r: &mut Remote,
    d: Duration,
    mut done: impl FnMut(&[(u8, Vec<u8>, Instant)]) -> bool,
) -> Vec<(u8, Vec<u8>, Instant)> {
    let deadline = Instant::now() + d;
    let mut all = Vec::new();
    loop {
        let now = Instant::now();
        all.extend(r.take_msgs().into_iter().map(|(id, p)| (id, p, now)));
        if done(&all) || r.eof || Instant::now() >= deadline {
            return all;
        }
        r.pump();
    }
}

fn ports_of(tor: *mut tr_torrent) -> Vec<u16> {
    let mut v: Vec<u16> = tr_peerMgrGetPeers(torr(tor), TR_AF_INET.0, TR_PEERS_CONNECTED, 50)
        .iter()
        .map(|p| p.socket_address.port().host())
        .collect();
    v.sort_unstable();
    v
}

fn ltep_port(r: &mut Remote, port: u16) {
    let mut ltep = vec![0u8];
    ltep.extend_from_slice(format!("d1:md6:ut_pexi1ee1:pi{port}ee").as_bytes());
    r.send(LTEP, &ltep);
}

// Two incoming LTEP peers announce the same listen port 6881. The first moves its info to 127.0.0.1:6881 (GotPort);
// the second finds that address connected (on_got_port_duplicate_connection): the connected peers keep one 6881
// entry, exactly one of the two connections is closed, and the known pool gained the address once.
TEST_F!(
    SessionTest,
    rw15d_got_port_duplicate_connection_disconnects_one,
    |this| {
        let tor = small_torrent(this, b"rw15d-a");
        start(this, tor);
        let session = this.session_ as usize;
        let mut a = Remote::connect(session, &hash_of(tor), 40081, RESERVED_LTEP);
        a.handshake();
        let mut b = Remote::connect(session, &hash_of(tor), 40082, RESERVED_LTEP);
        b.handshake();
        ASSERT_TRUE!(poll(|| connected(tor) == 2));
        let known_before = tor_stat(tor).knownPeersFrom[TR_PEER_FROM_INCOMING.0 as usize];

        ltep_port(&mut a, 6881);
        ASSERT_TRUE!(poll(|| ports_of(tor).contains(&6881)));
        let known_a = tor_stat(tor).knownPeersFrom[TR_PEER_FROM_INCOMING.0 as usize];
        EXPECT_EQ!(known_before + 1, known_a);

        ltep_port(&mut b, 6881);
        // the duplicate is marked disconnect_soon; the reconnect pulse closes it
        let deadline = Instant::now() + WAIT;
        while !(a.eof || b.eof) && Instant::now() < deadline {
            a.pump();
            b.pump();
        }
        ASSERT_TRUE!(a.eof || b.eof);
        ASSERT_TRUE!(poll(|| connected(tor) == 1));
        // pinned on the unchanged code: equal usefulness, so the announcing (second) peer is the one dropped and its
        // info merged into the first one's
        EXPECT_TRUE!(b.eof);
        EXPECT_FALSE!(a.eof);
        EXPECT_EQ!(vec![6881u16], ports_of(tor));
        EXPECT_EQ!(
            known_a,
            tor_stat(tor).knownPeersFrom[TR_PEER_FROM_INCOMING.0 as usize]
        );

        remove(this, tor);
    }
);

// The remote never answers four requests. At the request timeout the pulse writes four Cancels; their SentCancel
// events give the blocks back to the wishlist before the same pulse picks requests, so the four re-requests leave in
// that pulse. A drain moved after the pulse's `maybe_send_block_requests` sends them only at the next bandwidth pulse
// (500 ms later): the gap between the last Cancel and the first re-request is what this test measures. (~26 s.)
TEST_F!(
    SessionTest,
    rw15d_pulse_timeout_rerequests_in_same_pulse,
    |this| {
        let tor = small_torrent(this, b"rw15d-b");
        start(this, tor);
        let session = this.session_ as usize;
        let mut r = Remote::connect(session, &hash_of(tor), 40083, RESERVED_NONE);
        r.handshake();
        ASSERT_TRUE!(poll(|| connected(tor) == 1));
        r.send(BITFIELD, &[0b1111_0000]);
        r.wait_for(|m| count(m, INTERESTED) > 0);
        r.send(UNCHOKE, &[]);
        let msgs = r.wait_for(|m| requests(m).len() >= 4);
        EXPECT_EQ!(4usize, requests(&msgs).len());

        let msgs = collect_timed(&mut r, Duration::from_secs(60), |m| {
            m.iter().filter(|x| x.0 == CANCEL).count() >= 4
                && m.iter().filter(|x| x.0 == REQUEST).count() >= 4
        });
        let last_cancel = msgs.iter().filter(|x| x.0 == CANCEL).map(|x| x.2).max();
        let first_request = msgs.iter().filter(|x| x.0 == REQUEST).map(|x| x.2).min();
        ASSERT_TRUE!(last_cancel.is_some() && first_request.is_some());
        let (last_cancel, first_request) = (last_cancel.unwrap(), first_request.unwrap());
        EXPECT_TRUE!(first_request >= last_cancel);
        let gap = first_request.saturating_duration_since(last_cancel);
        EXPECT_TRUE!(gap < Duration::from_millis(250));
        EXPECT_FALSE!(r.eof);

        remove(this, tor);
    }
);

// The read-only facade by `&tr_torrent`: availability, desired-available and the swarm stats agree with what the
// remote announced, and the webseed count is zero.
TEST_F!(SessionTest, rw15d_facade_reads_after_bitfield, |this| {
    let tor = small_torrent(this, b"rw15d-c");
    start(this, tor);
    let session = this.session_ as usize;
    let mut r = Remote::connect(session, &hash_of(tor), 40084, RESERVED_NONE);
    r.handshake();
    ASSERT_TRUE!(poll(|| connected(tor) == 1));
    r.send(BITFIELD, &[0b1010_0000]);
    r.wait_for(|m| count(m, INTERESTED) > 0);
    let t = torr(tor);
    let n = t.piece_count() as usize;
    EXPECT_EQ!(4usize, n);
    let mut tab = vec![0i8; n];
    tr_peerMgrTorrentAvailability(t, &mut tab);
    EXPECT_EQ!(vec![1i8, 0, 1, 0], tab);
    EXPECT_EQ!(1i8, tr_peerMgrPieceAvailability(t, 0));
    EXPECT_EQ!(0i8, tr_peerMgrPieceAvailability(t, 1));
    EXPECT_EQ!(2 * u64::from(BLOCK), tr_peerMgrGetDesiredAvailable(t));
    EXPECT_EQ!(1usize, tr_peerMgrPeerStats(t).len());
    EXPECT_EQ!(0u16, tor_stat(tor).webseedsSendingToUs);

    remove(this, tor);
});
