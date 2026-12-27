use std::collections::{BTreeMap, BTreeSet};
use std::time::Instant as StdInstant;

use tr_codec::InfoHash;
use tr_codec::metainfo::{TorrentFile, TorrentMetainfo};

use crate::bandwidth::{
    BandwidthScope, BandwidthTree, Direction, GroupUpdate, TorrentBandwidth, TorrentKey,
};
use crate::session::timers::WebseedState;
use crate::torrent::state::TorrentEntry;
use crate::torrent::{Torrent, TorrentId, TorrentState};

fn make_entry(id: TorrentId, piece_size: u32, webseeds: Vec<String>) -> Option<TorrentEntry> {
    let total_size = u64::from(piece_size) * 2;
    let meta = TorrentMetainfo {
        info_hash: Some(InfoHash::from_bytes([id.0 as u8; 20])),
        name: "ws".into(),
        piece_size,
        piece_count: 2,
        pieces: vec![[id.0 as u8; 20]; 2],
        total_size,
        files: vec![TorrentFile {
            path: "ws.bin".into(),
            length: total_size,
            begin_piece: 0,
            end_piece: 2,
            is_pad: false,
        }],
        webseeds,
        ..Default::default()
    };
    let mut torrent = Torrent::from_metainfo(id, meta).ok()?;
    torrent.state = TorrentState::Running;
    Some(TorrentEntry::new(torrent, String::new(), None, 0))
}

#[test]
fn monotonic_task_id_prevents_ticket_collision_across_seeds_and_restart() {
    let id = TorrentId(42);
    let entry = make_entry(
        id,
        512 * 1024,
        vec!["http://127.0.0.1:1/a".into(), "http://127.0.0.1:2/b".into()],
    );
    assert!(entry.is_some());
    let Some(entry) = entry else { return };
    let mut torrents = BTreeMap::from([(id, entry)]);
    let mut candidates = BTreeSet::new();
    let mut ws = WebseedState::default();
    let mut bw = BandwidthTree::default();
    let key = TorrentKey(id.0);
    bw.put_torrent(key, TorrentBandwidth::default());
    ws.refresh(&torrents, &mut candidates);
    let now = StdInstant::now();

    let task1 = ws.next_task(&torrents, &candidates, |_| true, now);
    let task2 = ws.next_task(&torrents, &candidates, |_| true, now);
    assert!(task1.is_some() && task2.is_some());
    let (Some(task1), Some(mut task2)) = (task1, task2) else {
        return;
    };
    // Both seeds start at ticket 0, but task_id is monotonic and unique.
    assert_eq!(task1.ticket, task2.ticket);
    assert_ne!(task1.task_id, task2.task_id);
    let r1 = bw.reserve_webseed_limited(key, task1.requested_bytes(), 16_384);
    ws.reserve_task(&task1, r1);
    let kept = ws.trim_task(&mut task2, 16_384);
    assert_eq!(kept, 16_384);
    let r2 = bw.reserve_webseed_limited(key, kept, 16_384);
    ws.reserve_task(&task2, r2);

    // Stop, refresh twice (entries must stay alive while active), restart, finish both.
    if let Some(e) = torrents.get_mut(&id) {
        e.torrent.state = TorrentState::Stopped;
    }
    ws.refresh(&torrents, &mut candidates);
    ws.refresh(&torrents, &mut candidates);
    if let Some(e) = torrents.get_mut(&id) {
        e.torrent.state = TorrentState::Running;
    }
    ws.refresh(&torrents, &mut candidates);
    ws.cancel_task(&task2, &mut bw, 1_000, now);
    assert!(!ws.in_flight.is_empty());
    assert!(ws.backoff_pending(&task1));
    ws.finish_reserved_task(&task1, false, Some(0), &mut bw, 1_000, now);
    assert!(!ws.backoff_pending(&task1));
    assert!(ws.in_flight.is_empty());
    assert!(ws.pending.is_empty());
    assert_eq!(ws.sending_to(id), 0);
}

#[test]
fn record_webseed_piece_updates_torrent_group_and_session_rates() {
    let mut tree = BandwidthTree::default();
    assert!(tree.update_group("ws", GroupUpdate::default()).is_ok());
    let key = TorrentKey(9);
    tree.put_torrent(
        key,
        TorrentBandwidth {
            group: Some("ws".into()),
            ..TorrentBandwidth::default()
        },
    );
    tree.record_webseed_piece(key, 32_768, 1_000);
    for scope in [
        BandwidthScope::Torrent(key),
        BandwidthScope::Group("ws"),
        BandwidthScope::Session,
    ] {
        let rates = tree.rates(scope, Direction::Download, 1_000);
        assert_eq!(rates.map(|r| r.piece_bytes_per_second), Some(16_384));
    }
}

#[test]
fn large_piece_is_capped_at_blocks_per_task_and_resumes_cursor() {
    let id = TorrentId(7);
    let entry = make_entry(
        id,
        4 * 1024 * 1024,
        vec![
            "http://127.0.0.1:1/a".into(),
            "http://127.0.0.1:2/b".into(),
            "http://127.0.0.1:3/c".into(),
        ],
    );
    assert!(entry.is_some());
    let Some(entry) = entry else { return };
    let mut torrents = BTreeMap::from([(id, entry)]);
    let mut candidates = BTreeSet::new();
    let mut ws = WebseedState::default();
    let mut bw = BandwidthTree::default();
    ws.refresh(&torrents, &mut candidates);
    let now = StdInstant::now();
    for chunk in 0u32..8 {
        let task = ws.next_task(&torrents, &candidates, |_| true, now);
        assert!(task.is_some());
        if let Some(task) = task {
            assert_eq!(task.blocks.len(), super::BLOCKS_PER_TASK);
            assert_eq!(task.blocks.first().map(|(b, _)| *b), Some(chunk * 32));
            assert_eq!(task.blocks.last().map(|(b, _)| *b), Some(chunk * 32 + 31));
            assert!(task.blocks.iter().all(|(_, req)| req.piece == 0));
            if let Some(e) = torrents.get_mut(&id) {
                for &(b, _) in &task.blocks {
                    e.torrent.completed_blocks.set(b as usize, true);
                }
            }
            ws.finish_reserved_task(&task, true, Some(0), &mut bw, 1_000, now);
        }
        let expected = if chunk < 7 { 0 } else { 1 };
        assert_eq!(ws.piece_cursor.get(&id).copied(), Some(expected));
    }
    let next = ws.next_task(&torrents, &candidates, |_| true, now);
    assert!(next.is_some());
    if let Some(next) = next {
        assert_eq!(next.blocks.len(), super::BLOCKS_PER_TASK);
        assert_eq!(
            next.blocks.first().map(|(b, r)| (*b, r.piece)),
            Some((256, 1))
        );
    }
}

#[test]
fn active_tasks_are_bounded_per_torrent_and_globally_and_drain_errors() {
    let urls = (0..10)
        .map(|i| format!("http://127.0.0.1:1/s{i}"))
        .collect::<Vec<_>>();
    let (id1, id2, id3) = (TorrentId(1), TorrentId(2), TorrentId(3));
    let entries = [id1, id2, id3]
        .into_iter()
        .filter_map(|id| make_entry(id, 4 * 1024 * 1024, urls.clone()).map(|e| (id, e)))
        .collect::<BTreeMap<_, _>>();
    assert_eq!(entries.len(), 3);
    let mut candidates = BTreeSet::new();
    let mut ws = WebseedState::default();
    let mut bw = BandwidthTree::default();
    ws.refresh(&entries, &mut candidates);
    let now = StdInstant::now();

    // Each torrent is capped at MAX_TORRENT_ACTIVE_TASKS (4) even with 10 webseeds.
    let mut t1_tasks = Vec::new();
    for _ in 0..4 {
        let task = ws.next_task(&entries, &BTreeSet::from([id1]), |_| true, now);
        assert!(task.is_some());
        if let Some(t) = task {
            t1_tasks.push(t);
        }
    }
    assert!(
        ws.next_task(&entries, &BTreeSet::from([id1]), |_| true, now)
            .is_none()
    );

    // Global bound MAX_ACTIVE_TASKS (8) stops across all torrents.
    let mut t2_tasks = Vec::new();
    for _ in 0..4 {
        let task = ws.next_task(&entries, &BTreeSet::from([id2]), |_| true, now);
        assert!(task.is_some());
        if let Some(t) = task {
            t2_tasks.push(t);
        }
    }
    assert!(
        ws.next_task(&entries, &BTreeSet::from([id3]), |_| true, now)
            .is_none()
    );

    // Finishing one task frees room and records its classified error delta.
    let timeout_err: crate::error::EngineError =
        std::io::Error::new(std::io::ErrorKind::TimedOut, "timed out").into();
    if let Some(first) = t1_tasks.first() {
        ws.finish_reserved_task_with_error(first, Some(&timeout_err), Some(0), &mut bw, 0, now);
    }
    assert_eq!(ws.take_error_deltas(), [0, 1, 0, 0, 0]);
    assert_eq!(ws.take_error_deltas(), [0; 5]);
    assert!(
        ws.next_task(&entries, &BTreeSet::from([id3]), |_| true, now)
            .is_some()
    );
}
