use super::*;
use crate::bandwidth::{Limits, ParentLimits, PeerBandwidth, TorrentBandwidth};

#[test]
fn backward_hour_step_keeps_rate_bounded() {
    let mut h = History::default();
    let t0 = 10_000_000i64;
    for i in 0..4 {
        h.add(t0 + i * 100, 1_000);
    }
    let back = t0 - 3_600_000;
    for i in 0..50 {
        h.add(back + i * 10, 1_000);
    }
    assert!(h.0.len() <= HISTORY_BUCKETS);
    assert!(h.speed(back + 500) <= 50_000 / 2);
}

#[test]
fn grant_pulse_sum_within_session_cap() {
    let mut tree = BandwidthTree::default();
    tree.session.download = Some(1_000);
    tree.put_torrent(TorrentKey(1), TorrentBandwidth::default());
    for p in 1..=4 {
        assert!(tree.set_peer_torrent(PeerKey(p), TorrentKey(1)));
    }
    let grants = tree.grant_pulse(Direction::Download, 500, &mut RngMode::Seeded(1));
    assert_eq!(grants.len(), 4);
    assert!(grants.iter().all(|g| g.bytes == 125));
    assert_eq!(grants.iter().map(|g| g.bytes).sum::<u64>(), 500);
}

#[test]
fn webseed_reservation_shares_and_refunds_session_budget() {
    let mut tree = BandwidthTree::default();
    tree.session.download = Some(1_000);
    let key = TorrentKey(9);
    tree.put_torrent(key, TorrentBandwidth::default());
    tree.refill(Direction::Download, 500);
    let reservation = tree.reserve_webseed(key, 300);
    assert_eq!(reservation.bytes(), 300);
    tree.refund_webseed(reservation, 100);
    let next = tree.reserve_webseed(key, 200);
    assert_eq!(next.bytes, 200);
}

#[test]
fn webseed_reservation_respects_peer_reserved_budget() {
    let mut tree = BandwidthTree::default();
    tree.session.download = Some(1_000);
    let key = TorrentKey(10);
    tree.put_torrent(key, TorrentBandwidth::default());
    assert!(tree.set_peer_torrent(PeerKey(10), key));
    tree.refill(Direction::Download, 500);
    let grants = tree.grant_pulse(Direction::Download, 500, &mut RngMode::Seeded(3));
    assert_eq!(grants.first().map(|grant| grant.bytes), Some(500));
    assert_eq!(tree.reserve_webseed(key, 1).bytes(), 0);
}

#[test]
fn refill_torrent_bands_for_webseed_even_without_peers() {
    let mut tree = BandwidthTree::default();
    let limited = TorrentBandwidth {
        limits: Limits {
            download: Some(1_000),
            upload: None,
        },
        ..Default::default()
    };
    let (busy, idle) = (TorrentKey(1), TorrentKey(2));
    tree.put_torrent(busy, limited.clone());
    tree.put_torrent(idle, limited);
    assert!(tree.set_peer_torrent(PeerKey(1), busy));
    tree.refill(Direction::Download, 500);
    let left = |key| {
        tree.torrents
            .get(&key)
            .map(|n| n.bands.get(Direction::Download).left)
    };
    assert_eq!(left(busy), Some(Some(500)));
    assert_eq!(left(idle), Some(Some(500)));
}

#[test]
fn peerless_pulse_refills_webseed_capacity() {
    let mut tree = BandwidthTree::default();
    tree.session.download = Some(1_000);
    let key = TorrentKey(3);
    tree.put_torrent(key, TorrentBandwidth::default());
    let _ = tree.grant_pulse(Direction::Download, 500, &mut RngMode::Seeded(4));
    assert_eq!(tree.reserve_webseed(key, 500).bytes(), 500);
}

#[test]
fn two_and_ten_peers_split_session_cap_fairly() {
    for n in [2u64, 10u64] {
        let mut tree = BandwidthTree::default();
        tree.session.download = Some(1_000_000);
        tree.put_torrent(TorrentKey(1), TorrentBandwidth::default());
        for p in 1..=n {
            assert!(tree.set_peer_torrent(PeerKey(p), TorrentKey(1)));
        }
        let grants = tree.grant_pulse(Direction::Download, 500, &mut RngMode::Seeded(9));
        assert_eq!(grants.len(), n as usize);
        let sum: u64 = grants.iter().map(|g| g.bytes).sum();
        assert_eq!(sum, 500_000);
        assert!(grants.iter().all(|g| g.bytes == 500_000 / n));
    }
}

#[test]
fn hierarchical_water_fill_redistributes_tight_torrent_slack() {
    let mut tree = BandwidthTree::default();
    tree.session.download = Some(2_000);
    tree.put_torrent(
        TorrentKey(1),
        TorrentBandwidth {
            limits: Limits {
                download: Some(200),
                upload: None,
            },
            ..Default::default()
        },
    );
    tree.put_torrent(TorrentKey(2), TorrentBandwidth::default());
    assert!(tree.set_peer_torrent(PeerKey(1), TorrentKey(1)));
    assert!(tree.set_peer_torrent(PeerKey(2), TorrentKey(2)));
    assert!(tree.set_peer_torrent(PeerKey(3), TorrentKey(2)));

    let grants = tree.grant_pulse(Direction::Download, 500, &mut RngMode::Seeded(3));
    assert_eq!(grants.len(), 3);
    let by_peer = |id: u64| {
        grants
            .iter()
            .find(|g| g.peer == PeerKey(id))
            .map_or(0, |g| g.bytes)
    };
    assert_eq!(by_peer(1), 100);
    assert_eq!(by_peer(2), 450);
    assert_eq!(by_peer(3), 450);
    assert_eq!(grants.iter().map(|g| g.bytes).sum::<u64>(), 1_000);
}

#[test]
fn priority_weights_high_above_normal_above_low_without_starvation() {
    let mut tree = BandwidthTree::default();
    tree.session.upload = Some(2_400);
    tree.put_torrent(TorrentKey(1), TorrentBandwidth::default());
    assert!(tree.set_torrent_priority(TorrentKey(1), Priority::High));
    for (id, priority) in [
        (1, Priority::High),
        (2, Priority::Normal),
        (3, Priority::Low),
    ] {
        let peer = PeerKey(id);
        assert!(tree.set_peer_torrent(peer, TorrentKey(1)));
        assert!(tree.configure_peer(
            peer,
            PeerBandwidth {
                priority,
                ..Default::default()
            }
        ));
    }
    let grants = tree.grant_pulse(Direction::Upload, 500, &mut RngMode::Seeded(5));
    assert_eq!(grants.len(), 3);
    let by_peer = |id: u64| {
        grants
            .iter()
            .find(|g| g.peer == PeerKey(id))
            .map_or(0, |g| g.bytes)
    };
    assert_eq!(by_peer(1), 600);
    assert_eq!(by_peer(2), 400);
    assert_eq!(by_peer(3), 200);
    assert_eq!(grants.iter().map(|g| g.bytes).sum::<u64>(), 1_200);
}

#[test]
fn zero_limit_pauses_and_unset_limit_stays_unlimited() {
    let mut paused = BandwidthTree {
        session: Limits {
            download: Some(0),
            upload: None,
        },
        ..Default::default()
    };
    paused.put_torrent(TorrentKey(1), TorrentBandwidth::default());
    assert!(paused.set_peer_torrent(PeerKey(1), TorrentKey(1)));
    let grants = paused.grant_pulse(Direction::Download, 500, &mut RngMode::Seeded(1));
    assert_eq!(grants.len(), 1);
    assert!(grants.iter().all(|g| g.bytes == 0));
    assert_eq!(paused.bands.get(Direction::Download).left, Some(0));

    let mut uncapped = BandwidthTree::default();
    uncapped.put_torrent(TorrentKey(1), TorrentBandwidth::default());
    assert!(uncapped.set_peer_torrent(PeerKey(1), TorrentKey(1)));
    assert!(uncapped.set_peer_torrent(PeerKey(2), TorrentKey(1)));
    let grants = uncapped.grant_pulse(Direction::Download, 500, &mut RngMode::Seeded(1));
    assert_eq!(grants.len(), 2);
    assert!(grants.iter().all(|g| g.bytes == u64::MAX));
    assert_eq!(uncapped.bands.get(Direction::Download).left, None);
}

#[test]
fn bypassing_peer_stays_uncapped_without_draining_capped_sibling() {
    let mut tree = BandwidthTree {
        session: Limits {
            download: Some(1_000),
            upload: None,
        },
        ..Default::default()
    };
    tree.put_torrent(TorrentKey(1), TorrentBandwidth::default());
    assert!(tree.set_peer_torrent(PeerKey(1), TorrentKey(1)));
    assert!(tree.set_peer_torrent(PeerKey(2), TorrentKey(1)));
    assert!(tree.configure_peer(
        PeerKey(1),
        PeerBandwidth {
            honors_parent_limits: ParentLimits {
                download: false,
                upload: true,
            },
            ..Default::default()
        }
    ));
    let grants = tree.grant_pulse(Direction::Download, 500, &mut RngMode::Seeded(2));
    let by_peer = |id: u64| {
        grants
            .iter()
            .find(|g| g.peer == PeerKey(id))
            .map_or(0, |g| g.bytes)
    };
    assert_eq!(by_peer(1), u64::MAX);
    assert_eq!(by_peer(2), 500);
}
