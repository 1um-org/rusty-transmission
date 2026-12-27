//! Piece attribution across disconnects, resumed downloads and webseed batches.

use super::{
    AnnounceEvent, AnnounceList, ManualClock, PeerConnectionId, PrivacyProfile, SessionActor,
    TestResult, TorrentState, add_tor, layout_spec, make_actor, resolve_layout, sample_meta,
};
use crate::peer::webseed::Webseed as Seed;
use crate::session::actor::{Work, actor_verify::post::memleak_tests::Tmp};
use crate::session::mediators::WebseedTask;
use crate::session::scripts::CheckedPiece;
use crate::session::timers::{
    PieceSource::{Peer, Webseed},
    record_block,
};
use crate::torrent::{Torrent, TorrentId};
use std::{
    collections::BTreeSet,
    error::Error,
    time::{Duration, Instant},
};
use tr_codec::crypto::sha1_digest;

#[test]
fn disconnected_supplier_stays_unknown() -> TestResult {
    let mut work = Work::new();
    let id = TorrentId(1);
    let mut torrent = Torrent::from_metainfo(id, sample_meta(2, 32_768, 32_768))?;
    let (p1, p2) = (PeerConnectionId(1), PeerConnectionId(2));
    for first in [
        Peer(p1),
        Webseed {
            generation: 0,
            index: 0,
        },
    ] {
        torrent.completed_blocks.set(1, false);
        torrent.completed_blocks.set(0, true);
        record_block(&mut work.piece_blame, &torrent, 0, Some(first));
        work.clear_peer_uploads(p1);
        assert_eq!(
            work.piece_blame.get(&(id, 0)),
            Some(&(first != Peer(p1)).then_some(first))
        );
        torrent.completed_blocks.set(1, true);
        record_block(&mut work.piece_blame, &torrent, 1, Some(Peer(p2)));
        assert_eq!(work.take_piece_blame(id, 0), None);
    }
    Ok(())
}

#[test]
fn only_full_supplier_is_blamed() -> TestResult {
    let mut work = Work::new();
    let id = TorrentId(1);
    let peer = Peer(PeerConnectionId(1));
    for resumed in [false, true] {
        let mut torrent = Torrent::from_metainfo(id, sample_meta(2, 32_768, 32_768))?;
        torrent.completed_blocks.set(0, true);
        if !resumed {
            record_block(&mut work.piece_blame, &torrent, 0, Some(peer));
        }
        torrent.completed_blocks.set(1, true);
        record_block(&mut work.piece_blame, &torrent, 1, Some(peer));
        assert_eq!(work.take_piece_blame(id, 0), (!resumed).then_some(peer));
    }
    Ok(())
}

/// A running two-piece torrent, one block per piece, with one webseed.
fn webseed_actor() -> Result<(SessionActor, Tmp, TorrentId), Box<dyn Error>> {
    let (mut actor, tmp) = make_actor(&ManualClock::new(200_000_000), "seed")?;
    let mut meta = sample_meta(3, 32768, 16384);
    meta.webseeds.push("https://seed.example/file".into());
    let hash = meta.info_hash.ok_or("hash")?;
    meta.announce_list =
        AnnounceList::from_tiers(&[vec!["https://tracker.example/announce".into()]]);
    let ann = &mut actor.network.discovery.announcer;
    ann.register(hash, &meta.announce_list, 200_001);
    ann.queue_event(hash, AnnounceEvent::Started, 200_001);
    ann.download(hash, 8192);
    meta.pieces.fill(sha1_digest(&vec![1; 16384]));
    let id = add_tor(&mut actor, meta, &tmp.0, None, 10, false)?;
    let torrents = &mut actor.inbox.state.torrents.torrents;
    let entry = torrents.get_mut(&id).ok_or("entry")?;
    entry.torrent.state = TorrentState::Running;
    actor.network.layouts.insert(
        id,
        resolve_layout(layout_spec(entry)?, PrivacyProfile::UpstreamCompat)?,
    );
    Ok((actor, tmp, id))
}

fn batch(blocks: &[u32], fill: u8) -> Vec<u8> {
    let mut out = Vec::new();
    for block in blocks {
        out.extend(block.to_le_bytes());
        out.extend(16384u32.to_le_bytes());
        out.extend([fill; 16384]);
    }
    out
}

/// Refreshes the candidates, then asks for a task of at most one block at `at`.
fn next_task(actor: &mut SessionActor, at: Instant) -> Option<WebseedTask> {
    let torrents = &actor.inbox.state.torrents.torrents;
    let (ws, ids) = (&mut actor.work.webseeds, &mut actor.network.active_webseeds);
    ws.refresh(torrents, ids);
    let mut task = ws.next_task(torrents, ids, |_| true, at)?;
    ws.trim_task(&mut task, 16384);
    Some(task)
}

fn commit(actor: &mut SessionActor, id: TorrentId, piece: u32, passed: bool) {
    actor.commit_piece(CheckedPiece {
        id,
        piece,
        passed,
        files: vec![],
    });
}

#[test]
fn shared_block_counts_for_both_pieces() -> TestResult {
    let (id, a, b) = (
        TorrentId(1),
        Peer(PeerConnectionId(1)),
        Peer(PeerConnectionId(2)),
    );
    // Block 1 holds the end of piece 0 and the start of piece 1.
    for (suppliers, blamed) in [
        ([a, a, a], [Some(a), Some(a)]),
        ([a, a, b], [Some(a), None]),
        ([a, b, b], [None, Some(b)]),
    ] {
        let mut work = Work::new();
        let mut torrent = Torrent::from_metainfo(id, sample_meta(2, 49_152, 24_576))?;
        for (block, source) in (0u32..).zip(suppliers) {
            torrent.completed_blocks.set(block as usize, true);
            record_block(&mut work.piece_blame, &torrent, block, Some(source));
        }
        assert_eq!([0, 1].map(|p| work.take_piece_blame(id, p)), blamed);
    }
    Ok(())
}

#[tokio::test(flavor = "current_thread")]
async fn http_success_keeps_bad_hash_pause() -> TestResult {
    let (mut actor, _tmp, id) = webseed_actor()?;
    let start = Instant::now();
    let first = next_task(&mut actor, start).ok_or("first")?;
    let second = next_task(&mut actor, start).ok_or("second")?;
    actor.finish_webseed(first, Ok(batch(&[0], 0)));
    commit(&mut actor, id, 0, false);
    actor.finish_webseed(second, Ok(batch(&[1], 1)));
    assert!(next_task(&mut actor, Instant::now()).is_none());

    let retry = next_task(&mut actor, Instant::now() + Duration::from_secs(120)).ok_or("retry")?;
    actor.finish_webseed(retry, Ok(batch(&[0], 0)));
    let failed = Instant::now();
    commit(&mut actor, id, 0, false);
    assert!(next_task(&mut actor, failed + Duration::from_secs(299)).is_none());
    let later = Instant::now() + Duration::from_secs(300);
    assert!(next_task(&mut actor, later).is_some());
    assert_eq!(actor.work.webseeds.take_error_deltas(), [0, 0, 0, 2, 0]);
    Ok(())
}

#[tokio::test(flavor = "current_thread")]
async fn last_piece_keeps_webseed_until_hash_result() -> TestResult {
    let (mut actor, _tmp, id) = webseed_actor()?;
    for piece in [0, 1] {
        let task = next_task(&mut actor, Instant::now()).ok_or("task")?;
        actor.finish_webseed(task, Ok(batch(&[piece], piece as u8)));
    }
    commit(&mut actor, id, 1, true);
    for _ in 0..2 {
        assert!(next_task(&mut actor, Instant::now()).is_none());
    }
    commit(&mut actor, id, 0, false);
    assert!(next_task(&mut actor, Instant::now() + Duration::from_secs(119)).is_none());
    let later = Instant::now() + Duration::from_secs(120);
    assert!(next_task(&mut actor, later).is_some());
    Ok(())
}

#[test]
fn only_a_good_piece_clears_bad_hash_failures() -> TestResult {
    let mut seed = Seed::from_url("https://seed.example/file".into())?;
    let start = Instant::now();
    let at = |secs| start + Duration::from_secs(secs);
    seed.piece_checked(false, start);
    assert_eq!([119, 120].map(|s| seed.available(at(s))), [0, 1]);
    let ticket = seed.try_start(at(120)).ok_or("ticket")?;
    assert!(seed.finish(ticket, true, at(121)));
    assert_eq!(seed.available(at(121)), 1);
    seed.piece_checked(false, at(121));
    assert_eq!([420, 421].map(|s| seed.available(at(s))), [0, 1]);
    seed.piece_checked(true, at(122));
    assert_eq!([420, 421].map(|s| seed.available(at(s))), [0, 2]);
    let ticket = seed.try_start(at(421)).ok_or("ticket")?;
    assert!(seed.finish(ticket, false, at(421)));
    let ticket = seed.try_start(at(426)).ok_or("ticket")?;
    assert!(seed.finish(ticket, true, at(426)));
    assert_eq!(seed.available(at(426)), 2);
    // A reset count must not let the next failure shorten a longer pause.
    for passed in [false, false, true, false] {
        seed.piece_checked(passed, at(430));
    }
    assert_eq!([729, 730].map(|s| seed.available(at(s))), [0, 1]);
    Ok(())
}

#[tokio::test(flavor = "current_thread")]
async fn webseed_hash_backoff() -> TestResult {
    for (good, replaced) in [(true, false), (false, true), (false, false)] {
        let (mut actor, _tmp, id) = webseed_actor()?;
        let expected = sha1_digest(&vec![1; 16384]);
        let torrents = &actor.inbox.state.torrents.torrents;
        let ids = BTreeSet::from([id]);
        let ws = &mut actor.work.webseeds;
        let mut task = ws
            .next_task(torrents, &ids, |_| true, Instant::now())
            .ok_or("task")?;
        assert_eq!(ws.trim_task(&mut task, 16384), 16384);
        let data = vec![u8::from(good); 16384];
        actor.finish_webseed(task, Ok(batch(&[0], u8::from(good))));
        assert_eq!(actor.work.pending_pieces.remove(&id), Some(vec![0]));
        if replaced {
            let state = &mut actor.inbox.state;
            let entry = state.torrents.torrents.get_mut(&id).ok_or("entry")?;
            entry.torrent.metainfo.as_mut().ok_or("meta")?.webseeds =
                vec!["https://other.example/file".into()];
            let ws = &mut actor.work.webseeds;
            let other = ws
                .next_task(&state.torrents.torrents, &ids, |_| true, Instant::now())
                .ok_or("replacement")?;
            ws.cancel_task(&other, &mut state.bandwidth, 0, Instant::now());
        }
        actor.commit_piece(CheckedPiece {
            id,
            piece: 0,
            passed: sha1_digest(&data) == expected,
            files: vec![],
        });
        assert!(actor.work.piece_blame.is_empty());
        let due = actor.network.discovery.announcer.tick(200_001);
        assert_eq!(
            due.announces.first().ok_or("announce")?.bytes.downloaded,
            8192
        );
        let now = Instant::now();
        let mut retry = |at| {
            actor
                .work
                .webseeds
                .next_task(&actor.inbox.state.torrents.torrents, &ids, |_| true, at)
        };
        assert_eq!(retry(now).is_some(), good || replaced);
        if !good && !replaced {
            assert!(retry(now + Duration::from_secs(119)).is_none());
            assert!(retry(now + Duration::from_secs(120)).is_some());
        }
    }
    Ok(())
}
