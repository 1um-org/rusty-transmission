use super::*;
use crate::bandwidth::{Limits, PeerKey, TorrentBandwidth};
use crate::session::timers::WebseedState;
use crate::torrent::state::TorrentEntry;
use crate::torrent::{Torrent, TorrentId, TorrentState};
use std::collections::{BTreeMap, BTreeSet};
use std::time::{Duration, Instant};
use tr_codec::InfoHash;
use tr_codec::metainfo::{TorrentFile, TorrentMetainfo};

#[test]
fn scheduler_waits_for_low_rate_budget_and_reconciles_partial_failure() {
    let id = TorrentId(81);
    let meta = TorrentMetainfo {
        info_hash: Some(InfoHash::from_bytes([81; 20])),
        name: "limited".into(),
        piece_size: 16_384,
        piece_count: 1,
        pieces: vec![[81; 20]],
        total_size: 16_384,
        files: vec![TorrentFile {
            path: "f".into(),
            length: 16_384,
            begin_piece: 0,
            end_piece: 0,
            is_pad: false,
        }],
        webseeds: vec!["https://example.com/f".into()],
        ..Default::default()
    };
    let torrent = Torrent::from_metainfo(id, meta);
    assert!(torrent.is_ok());
    let Some(mut torrent) = torrent.ok() else {
        return;
    };
    torrent.state = TorrentState::Running;
    let entry = TorrentEntry::new(torrent, String::new(), None, 0);
    let torrents = BTreeMap::from([(id, entry)]);
    let mut candidates = BTreeSet::new();
    let mut scheduler = WebseedState::default();
    scheduler.refresh(&torrents, &mut candidates);

    let key = TorrentKey(id.0);
    let mut tree = BandwidthTree::default();
    tree.put_torrent(
        key,
        TorrentBandwidth {
            limits: Limits {
                download: Some(1_000),
                upload: None,
            },
            ..Default::default()
        },
    );
    tree.refill(Direction::Download, 500);
    let now = Instant::now();
    let task = scheduler.next_task(
        &torrents,
        &candidates,
        |id| {
            let block = torrents
                .get(&id)
                .map_or(0, |e| u64::from(e.torrent.blocks.block_size_at(0)));
            block > 0 && tree.webseed_capacity(TorrentKey(id.0), block, block) >= block
        },
        now,
    );
    assert!(task.is_some());
    let Some(task) = task else { return };
    let requested = task.blocks.iter().map(|(_, b)| u64::from(b.length)).sum();
    let burst = task
        .blocks
        .iter()
        .map(|(_, b)| u64::from(b.length))
        .max()
        .unwrap_or(0);
    let reservation = tree.reserve_webseed_limited(key, requested, burst);
    let reserved = reservation.bytes();
    scheduler.reserve_task(&task, reservation);
    assert_eq!(reserved, requested);
    scheduler.finish_reserved_task(&task, false, Some(8_192), &mut tree, 1_000, now);
    assert_eq!(
        tree.rates(
            crate::bandwidth::BandwidthScope::Torrent(key),
            Direction::Download,
            1_000
        )
        .map(|rates| rates.raw_bytes_per_second),
        Some(4_096)
    );

    let entry = torrents.get(&id);
    assert!(entry.is_some());
    let Some(entry) = entry else { return };
    let block = u64::from(entry.torrent.blocks.block_size_at(0));
    assert!(tree.webseed_capacity(key, block, block) < block);
    assert!(
        scheduler
            .next_task(
                &torrents,
                &candidates,
                |id| {
                    let block = torrents
                        .get(&id)
                        .map_or(0, |e| u64::from(e.torrent.blocks.block_size_at(0)));
                    block > 0 && tree.webseed_capacity(TorrentKey(id.0), block, block) >= block
                },
                now
            )
            .is_none()
    );
    for _ in 0..16 {
        tree.refill(Direction::Download, 500);
    }
    assert!(tree.webseed_capacity(key, block, block) >= block);
    let task = scheduler.next_task(
        &torrents,
        &candidates,
        |id| {
            let block = torrents
                .get(&id)
                .map_or(0, |e| u64::from(e.torrent.blocks.block_size_at(0)));
            block > 0 && tree.webseed_capacity(TorrentKey(id.0), block, block) >= block
        },
        now + Duration::from_secs(10),
    );
    assert!(task.is_some());
    let Some(task) = task else { return };
    assert_eq!(task.blocks.len(), 1);
}

#[test]
fn capped_webseed_shares_with_peer_and_respects_pause_and_unlimited_fast_path() {
    let mut tree = BandwidthTree::default();
    let key = TorrentKey(99);
    tree.put_torrent(key, TorrentBandwidth::default());
    tree.set_torrent_webseed(key, true);
    assert!(tree.set_peer_torrent(PeerKey(1), key));
    assert!(!tree.has_any_active_limit());

    let mut rng = crate::seams::RngMode::Seeded(11);
    let unlimited = tree.grant_pulse(Direction::Download, 500, &mut rng);
    assert_eq!(unlimited.len(), 1);
    assert_eq!(unlimited.first().map(|g| g.bytes), Some(u64::MAX));

    // 1 MiB/s download cap + 1 hungry peer + active webseed over 4 pulses (2s).
    let cap_bps = 1_048_576u64;
    let pulse_cap = cap_bps * 500 / 1000;
    tree.session.download = Some(cap_bps);
    assert!(tree.has_any_active_limit());
    let (mut peer_total, mut ws_total) = (0u64, 0u64);
    for pulse in 0..4 {
        let grants = tree.grant_pulse(Direction::Download, 500, &mut rng);
        let peer_bytes: u64 = grants.iter().map(|g| g.bytes).sum();
        let ws_cap = tree.webseed_capacity(key, 524_288, 16_384);
        assert!(peer_bytes + ws_cap <= pulse_cap);
        let res = tree.reserve_webseed_limited(key, ws_cap, 16_384);
        let ws_bytes = res.bytes();
        assert!(peer_bytes + ws_bytes <= pulse_cap);
        peer_total += peer_bytes;
        ws_total += ws_bytes;
        tree.finish_webseed(res, ws_bytes, (pulse + 1) * 500);
    }
    assert!(ws_total / 2 >= 400 * 1024, "ws_total={ws_total}");
    assert!(peer_total + ws_total <= cap_bps * 2);

    // Peerless webseed gets 100% of cap; 0 B/s pauses; toggling back to unlimited clears once.
    tree.remove_peer(PeerKey(1));
    let grants = tree.grant_pulse(Direction::Download, 500, &mut rng);
    assert!(grants.is_empty());
    assert_eq!(tree.webseed_capacity(key, pulse_cap, 16_384), pulse_cap);

    tree.session.download = Some(0);
    let _ = tree.grant_pulse(Direction::Download, 500, &mut rng);
    assert_eq!(tree.webseed_capacity(key, 16_384, 16_384), 0);

    tree.session.download = None;
    assert!(tree.has_any_active_limit());
    let _ = tree.grant_pulse(Direction::Download, 500, &mut rng);
    assert!(!tree.has_any_active_limit());
}
