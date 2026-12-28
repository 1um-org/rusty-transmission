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
fn refusing_metadata_spends_neither_buckets_tokens() {
    let mut s = MetadataServe::default();
    let peer = PeerConnectionId(1);
    for id in 2..=5 {
        for _ in 0..PEER_RATE.1 {
            assert!(s.admit(PeerConnectionId(id), 0));
        }
    }
    for _ in 0..PEER_RATE.1 {
        assert!(!s.admit(peer, 0));
    }
    // Eight milliseconds refill one global token and less than one peer token.
    assert!(s.admit(peer, 8), "global refusal spent peer tokens");

    let mut s = MetadataServe::default();
    for _ in 0..PEER_RATE.1 {
        assert!(s.admit(peer, 0));
    }
    for _ in 0..GLOBAL_RATE.1 {
        assert!(!s.admit(peer, 0));
    }
    assert!(
        s.admit(PeerConnectionId(2), 0),
        "peer refusal spent global tokens"
    );
}

#[test]
fn full_metadata_limiter_refuses_the_1025th_peer_without_resetting_peer_one() {
    let mut s = MetadataServe::default();
    for id in 1..=MAX_BUCKETS as u64 {
        assert!(s.admit(PeerConnectionId(id), id * 32));
    }
    let now = MAX_BUCKETS as u64 * 32;
    let first = PeerConnectionId(1);
    for _ in 0..PEER_RATE.1 {
        assert!(s.admit(first, now));
    }
    assert_eq!(
        (s.admit(PeerConnectionId(1025), now), s.admit(first, now)),
        (false, false),
        "the new peer must be refused and peer 1 must stay spent",
    );
}

#[tokio::test(flavor = "current_thread")]
async fn peer_teardown_releases_metadata_limiter_buckets() -> Result<(), Box<dyn std::error::Error>>
{
    use crate::peer::utp::UtpConnectionId;
    use crate::seams::ManualClock;
    use crate::session::actor::actor_verify::post::memleak_tests::make_actor;
    use crate::stats::telemetry::DisconnectReason;

    let (mut actor, _tmp) = make_actor(&ManualClock::new(1000), "metadata-limiter-teardown")?;
    let (disconnected, orphan, live) = (
        PeerConnectionId(1),
        PeerConnectionId(2),
        PeerConnectionId(3),
    );
    for peer in [disconnected, orphan, live] {
        assert!(actor.peer_work.serve.admit(peer, 0));
    }
    actor.disconnect_with(disconnected, DisconnectReason::StopOrShutdown);
    actor.network.utp_ids.insert(orphan, UtpConnectionId(1));
    actor.prune_utp_orphans();
    assert_eq!(
        actor
            .peer_work
            .serve
            .peers
            .keys()
            .copied()
            .collect::<Vec<_>>(),
        [live],
    );
    Ok(())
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
