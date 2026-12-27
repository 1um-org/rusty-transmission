//! Limits and cache of the metadata server.

use super::*;

fn waiter(peer: u64, piece: u32) -> Waiter {
    Waiter {
        peer: PeerConnectionId(peer),
        torrent: TorrentId(1),
        piece,
    }
}

fn hash(n: u8) -> InfoHash {
    InfoHash([n; 20])
}

#[test]
fn a_flooding_peer_is_cut_off_and_refills_at_its_rate() {
    let mut s = MetadataServe::default();
    let peer = PeerConnectionId(1);
    let served = (0..1000).filter(|_| s.admit(peer, 0)).count();
    assert_eq!(served, 64);
    let served = (0..1000).filter(|_| s.admit(peer, 1000)).count();
    assert_eq!(served, 32);
}

#[test]
fn many_peers_share_the_global_limit() {
    let mut s = MetadataServe::default();
    let served = (0..1000)
        .filter(|i| s.admit(PeerConnectionId(*i), 0))
        .count();
    assert_eq!(served, 256);
}

#[test]
fn one_read_per_torrent_with_bounded_loads_and_waiters() {
    let mut s = MetadataServe::default();
    assert_eq!(s.wait(hash(1), waiter(1, 0)), Wait::Load);
    for piece in 1..8 {
        assert_eq!(s.wait(hash(1), waiter(1, piece)), Wait::Queued);
    }
    assert_eq!(s.wait(hash(1), waiter(1, 8)), Wait::Full);
    assert_eq!(s.wait(hash(2), waiter(2, 0)), Wait::Load);
    assert_eq!(s.wait(hash(3), waiter(3, 0)), Wait::Full);
    for peer in 10..65 {
        assert_eq!(s.wait(hash(2), waiter(peer, 0)), Wait::Queued);
    }
    assert_eq!(s.wait(hash(2), waiter(99, 0)), Wait::Full);
    assert_eq!(s.finish(hash(1)).len(), 8);
    assert_eq!(s.wait(hash(3), waiter(3, 0)), Wait::Load);
}

#[test]
fn cache_is_a_bounded_lru_serving_slices() {
    let mut s = MetadataServe::default();
    for n in 0..8 {
        s.insert(hash(n), Bytes::from(vec![n; 4]));
    }
    assert!(s.get(hash(0)).is_some());
    s.insert(hash(8), Bytes::from_static(b"x"));
    assert!(s.get(hash(1)).is_none() && s.get(hash(0)).is_some());
    s.insert(hash(9), Bytes::from(vec![0; CACHE_BYTES + 1]));
    assert_eq!(s.cache.len(), 1);
    let info = Bytes::from(vec![7; METADATA_PIECE_SIZE + 3]);
    assert_eq!(piece_of(&info, 1).map(|b| b.len()), Some(3));
    assert_eq!(piece_of(&info, 2), None);
}
