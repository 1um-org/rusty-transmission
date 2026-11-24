// C40 BUG-13 regression tests (not translated from upstream; no line format, no ledger row): the torrent C-API takes
// `&tr_torrent` / `&mut tr_torrent` and slices, the lookups return `Option<&mut tr_torrent>`, the out-params are returns.
use super::test_fixtures::*;
use crate::shim::gtest::*;
use crate::torrent::*;
use crate::torrent_metainfo::tr_torrent_metainfo;
use crate::transmission::*;
use crate::*;

// A lookup by an unknown id, an unknown metainfo or an unknown or absent magnet link is `None` (it was a null pointer).
TEST_F!(
    SessionTest,
    c40_lookups_of_unknown_torrents_are_none,
    |this| {
        let tor: *mut tr_torrent = this.zeroTorrentInit(SessionTest__ZeroTorrentState::Complete);
        let id = tr_torrentId(torr(tor));
        EXPECT_TRUE!(tr_torrentFindFromId(this.session(), id + 1000).is_none());
        EXPECT_TRUE!(tr_torrentFindFromId(this.session(), -1).is_none());
        EXPECT_TRUE!(tr_torrentFindFromMagnetLink(this.session(), None).is_none());
        EXPECT_TRUE!(tr_torrentFindFromMagnetLink(
            this.session(),
            Some(b"magnet:?xt=urn:btih:0000000000000000000000000000000000000001")
        )
        .is_none());
        EXPECT_TRUE!(
            tr_torrentFindFromMagnetLink(this.session(), Some(b"not a magnet link")).is_none()
        );
        let other = tr_torrent_metainfo::new();
        EXPECT_TRUE!(tr_torrentFindFromMetainfo(this.session(), &other).is_none());
    }
);

// The same lookups of a real torrent are `Some` and reach that very torrent.
TEST_F!(SessionTest, c40_lookups_of_a_real_torrent_find_it, |this| {
    let tor: *mut tr_torrent = this.zeroTorrentInit(SessionTest__ZeroTorrentState::Complete);
    let id = tr_torrentId(torr(tor));
    let by_id = tr_torrentFindFromId(this.session(), id).map(|t| t as *const tr_torrent as *mut tr_torrent);
    EXPECT_EQ!(Some(tor), by_id);
    let tm = torr(tor).metainfo().clone();
    let by_meta = tr_torrentFindFromMetainfo(this.session(), &tm).map(|t| t as *const tr_torrent as *mut tr_torrent);
    EXPECT_EQ!(Some(tor), by_meta);
    let magnet = torr(tor).magnet();
    let by_magnet = tr_torrentFindFromMagnetLink(this.session(), Some(&magnet[..]))
        .map(|t| t as *const tr_torrent as *mut tr_torrent);
    EXPECT_EQ!(Some(tor), by_magnet);
});

// BUG-105: the lookups return `Option<&tr_torrent>` (shared), not `Option<&mut tr_torrent>`: a compile-level check, it
// does not compile on the base (where the result was `&mut` from `&tr_session`, clippy::mut_from_ref).
#[test]
fn bug105_lookups_return_shared_references() {
    use crate::session::tr_session;
    fn shared_id<'a>(_: fn(&'a tr_session, tr_torrent_id_t) -> Option<&'a tr_torrent>) {}
    fn shared_meta<'a>(_: fn(&'a tr_session, &tr_torrent_metainfo) -> Option<&'a tr_torrent>) {}
    fn shared_magnet<'a>(_: fn(&'a tr_session, Option<&[u8]>) -> Option<&'a tr_torrent>) {}
    shared_id(tr_torrentFindFromId);
    shared_meta(tr_torrentFindFromMetainfo);
    shared_magnet(tr_torrentFindFromMagnetLink);
}

// The reference API gives the answers the pointer API gave on a real torrent: getters, setters, out-params as returns.
TEST_F!(
    SessionTest,
    c40_reference_api_behaves_like_the_pointer_api,
    |this| {
        let tor: *mut tr_torrent = this.zeroTorrentInit(SessionTest__ZeroTorrentState::Complete);
        EXPECT_TRUE!(tr_isTorrent(torr(tor)));
        EXPECT_NE!(0, tr_torrentFileCount(torr(tor)));
        // out-param `ratio` is a return: unset, then set
        tr_torrentSetRatioMode(torr_mut(tor), TR_RATIOLIMIT_SINGLE);
        tr_torrentSetRatioLimit(torr_mut(tor), 2.5);
        EXPECT_EQ!(Some(2.5), tr_torrentGetSeedRatio(torr(tor)));
        tr_torrentSetRatioMode(torr_mut(tor), TR_RATIOLIMIT_UNLIMITED);
        EXPECT_EQ!(None, tr_torrentGetSeedRatio(torr(tor)));
        // peer limit and speed limit
        tr_torrentSetPeerLimit(torr_mut(tor), 17);
        EXPECT_EQ!(17, tr_torrentGetPeerLimit(torr(tor)));
        tr_torrentSetSpeedLimit_KBps(torr_mut(tor), TR_UP, 33);
        EXPECT_EQ!(33, tr_torrentGetSpeedLimit_KBps(torr(tor), TR_UP));
        // the filename buffer: the length is the slice length, the result is the full length either way
        let full = tr_torrentFilename(torr(tor));
        let mut small = [0u8; 3];
        EXPECT_EQ!(full.len(), tr_torrentFilenameToBuf(torr(tor), &mut small));
        let mut big = vec![0xAAu8; full.len() + 1];
        EXPECT_EQ!(full.len(), tr_torrentFilenameToBuf(torr(tor), &mut big));
        EXPECT_EQ!(&full[..], &big[..full.len()]);
        EXPECT_EQ!(0u8, big[full.len()]);
        // the peers are an owned slice (no peers on a fresh torrent)
        let peers = tr_torrentPeers(torr(tor));
        EXPECT_EQ!(0, peers.len());
        tr_torrentPeersFree(peers);
        // the progress bins are a slice; an empty slice writes nothing
        let mut bins = [7.0f32; 4];
        tr_torrentAmountFinished(torr(tor), &mut bins[..0]);
        EXPECT_EQ!([7.0f32; 4], bins);
        tr_torrentAmountFinished(torr(tor), &mut bins);
        EXPECT_EQ!([1.0f32; 4], bins);
        // a torrent that belongs to no session fails the validity test the way the null pointer did
        let orphan = tr_torrent::new(tr_torrent_metainfo::new());
        EXPECT_FALSE!(tr_isTorrent(&orphan));
        // SAFETY: null is allowed by the contract, and `tor` is the live torrent of this test
        EXPECT_FALSE!(unsafe { tr_isTorrent_ptr(std::ptr::null()) });
        // SAFETY: as above
        EXPECT_TRUE!(unsafe { tr_isTorrent_ptr(tor) });
    }
);

// C40 BUG-55b: `tr_peerMgrTorrentAvailability(&tr_torrent, &mut [i8])` gives the per-bin values of the old pointer API
// (each bin is `tr_peerMgrPieceAvailability` of its sampled piece, a seed is -1 everywhere, a torrent with no peers
// and no pieces is 0), and an empty slice is safe and writes nothing (it used to be `from_raw_parts_mut(null, 0)`).
TEST_F!(
    SessionTest,
    c40_bug55b_availability_slice_matches_per_piece,
    |this| {
        use crate::peer_mgr::*;
        let seed: *mut tr_torrent = this.zeroTorrentInit(SessionTest__ZeroTorrentState::Complete);
        let mut tab = [5i8; 8];
        tr_peerMgrTorrentAvailability(torr(seed), &mut tab);
        EXPECT_EQ!([-1i8; 8], tab);
    }
);

// C40 BUG-55b: a torrent with no pieces and no peers is 0 in every bin; an empty slice writes nothing and is safe.
TEST_F!(
    SessionTest,
    c40_bug55b_availability_slice_empty_and_zero,
    |this| {
        use crate::peer_mgr::*;
        let leech: *mut tr_torrent = this.zeroTorrentInit(SessionTest__ZeroTorrentState::NoFiles);
        let t = torr(leech);
        let n = t.piece_count() as usize;
        ASSERT_TRUE!(n > 0);
        let mut tab = vec![9i8; 5];
        tr_peerMgrTorrentAvailability(t, &mut tab);
        let interval = n as f32 / tab.len() as f32;
        for (i, v) in tab.iter().enumerate() {
            let piece = (i as f32 * interval) as tr_piece_index_t;
            EXPECT_EQ!(tr_peerMgrPieceAvailability(t, piece), *v);
            EXPECT_EQ!(0i8, *v);
        }
        // an empty slice: no panic, nothing written
        let mut none: [i8; 0] = [];
        tr_peerMgrTorrentAvailability(t, &mut none);
        tr_torrentAvailability(t, &mut none);
    }
);

// C40 BUG-55b: `tr_peerMgrAddPex(tor, from, &[tr_pex])` adds the same peers as the pointer+count form: every valid entry
// of the slice once, none for an empty slice.
TEST_F!(
    SessionTest,
    c40_bug55b_add_pex_slice_adds_the_peers,
    |this| {
        use crate::peer_mgr::*;
        let tor = this.zeroTorrentInit(SessionTest__ZeroTorrentState::NoFiles);
        ASSERT_TRUE!(!tor.is_null());
        let mk = |s: &[u8]| {
            let mut p = tr_pex::new();
            p.socket_address = crate::net::tr_socket_address::from_string(s).unwrap();
            p
        };
        let pexes = [
            mk(b"8.8.1.1:51413"),
            mk(b"8.8.1.2:51413"),
            mk(b"8.8.1.3:51413"),
        ];
        // SAFETY: tor is a live torrent of the fixture session; its swarm and manager are live while it is.
        unsafe {
            EXPECT_EQ!(0usize, tr_peerMgrAddPex(&*tor, TR_PEER_FROM_PEX, &[]));
            EXPECT_EQ!(3usize, tr_peerMgrAddPex(&*tor, TR_PEER_FROM_PEX, &pexes));
            let stats = tr_swarmGetStats(&*(*tor).swarm_ptr());
            EXPECT_EQ!(
                3usize,
                stats
                    .known_peer_from_count
                    .iter()
                    .map(|&c| c as usize)
                    .sum::<usize>()
            );
            // entries from TR_PEER_FROM_INCOMING are not used
            EXPECT_EQ!(
                0usize,
                tr_peerMgrAddPex(&*tor, TR_PEER_FROM_INCOMING, &pexes[..1])
            );
        }
        // SAFETY: tor is a live torrent of the test with no reference to it live across the call (the fn's contract)
        unsafe { tr_torrentRemove(tor, false, None, std::ptr::null_mut()) };
    }
);
