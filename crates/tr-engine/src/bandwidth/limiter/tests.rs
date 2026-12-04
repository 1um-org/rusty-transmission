use super::*;
use crate::bandwidth::{Limits, TorrentBandwidth};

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
    for p in 1..=4 {
        tree.set_peer_torrent(PeerKey(p), TorrentKey(1));
    }
    let grants = tree.grant_pulse(Direction::Download, 500, &mut RngMode::Seeded(1));
    assert!(grants.iter().map(|g| g.bytes).sum::<u64>() <= 500);
}

#[test]
fn allocate_refills_only_torrents_with_peers() {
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
    let grants = tree.allocate(Direction::Download, 500, &mut RngMode::Seeded(1));
    assert!(!grants.is_empty());
    let left = |key| {
        tree.torrents
            .get(&key)
            .map(|n| n.bands.get(Direction::Download).left)
    };
    assert_eq!(left(busy), Some(Some(500)));
    assert_eq!(left(idle), Some(None));
}
