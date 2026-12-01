use std::collections::BTreeMap;
use std::fs;
use std::path::PathBuf;
use std::time::Duration;

use tr_codec::bencode::{BencValue, encode as encode_benc};
use tr_codec::geometry::{BlockInfo, FilePieceMap};
use tr_codec::metainfo::TorrentMetainfo;
use tr_codec::resume::{Style, resume_filename};

use super::{TempDir, TestResult, ih, meta};
use crate::disk::open_files::OpenFiles;
use crate::error::TorrentError;
use crate::seams::{ClockMode, ManualClock, PrivacyProfile};
use crate::torrent::lifecycle::{AddTorrentParams, TorrentLifecycle, read_resume_file};
use crate::torrent::queue::{QUEUE_FILENAME, QueueConfig};
use crate::torrent::state::Activity;
use crate::torrent::verify::{
    DEFAULT_VERIFY_SLEEP_MS, VerifyQueue, VerifyRequest, VerifyTarget, VerifyThrottle,
    apply_piece_result, verify_all_sync,
};
use crate::torrent::{Torrent, TorrentId, TorrentState};

fn legacy_resume(paused: bool) -> Vec<u8> {
    let p = BTreeMap::from([(
        b"mtimes".to_vec(),
        BencValue::List(vec![BencValue::Int(100)]),
    )]);
    let root = BTreeMap::from([
        (b"paused".to_vec(), BencValue::Int(i64::from(paused))),
        (b"progress".to_vec(), BencValue::Dict(p)),
    ]);
    encode_benc(&BencValue::Dict(root))
}

fn add_p<'a>(tag: u8, m: TorrentMetainfo, res: &'a [u8]) -> AddTorrentParams<'a> {
    AddTorrentParams {
        info_hash: ih(tag),
        metainfo: Some(m),
        resume_bytes: Some(res),
        is_new_torrent: false,
        ctor_paused: None,
        download_dir: "/dl".into(),
        incomplete_dir: None,
        now_unix: 1000,
        has_local_data_override: None,
    }
}

#[test]
fn legacy_resume_paused_and_shutdown_order() -> TestResult {
    let cfg = QueueConfig::default();
    let mut lc = TorrentLifecycle::new(cfg);
    let m1 = meta(1, "alpha", 16_384, &[("a.bin", &[7u8; 20_000])]);
    let m2 = meta(2, "beta", 16_384, &[("b.bin", &[8u8; 20_000])]);
    let (r_paused, r_run) = (legacy_resume(true), legacy_resume(false));

    let id1 = lc.add(add_p(1, m1.clone(), &r_paused))?;
    let e1 = lc.torrents.get(&id1).ok_or("missing e1")?;
    assert_eq!(
        (e1.torrent.state.clone(), e1.activity(&cfg)),
        (TorrentState::Stopped, Activity::Stopped)
    );
    assert!(e1.torrent.checked_pieces.has_none());
    assert!(matches!(
        lc.add(add_p(1, m1, &r_paused)),
        Err(TorrentError::Duplicate)
    ));

    let id2 = lc.add(add_p(2, m2, &r_run))?;
    let e2 = lc.torrents.get(&id2).ok_or("missing e2")?;
    assert_eq!(e2.torrent.state, TorrentState::Running);
    assert!(e2.flags.start_when_stable && e2.torrent.checked_pieces.has_none());
    let vgen = lc.request_verify(id2, 1005)?;
    assert_eq!(
        lc.torrents.get(&id2).ok_or("e2")?.torrent.state,
        TorrentState::Verifying
    );
    assert!(lc.complete_verify(id2, vgen, 1006)?);
    assert_eq!(
        lc.torrents.get(&id2).ok_or("e2")?.torrent.state,
        TorrentState::Running
    );

    for (id, dl) in [(id1, 500), (id2, 9_000)] {
        if let Some(e) = lc.torrents.get_mut(&id) {
            e.resume.downloaded = Some(dl);
            e.flags.mark_dirty(&mut e.torrent);
        }
    }
    let tmp = TempDir::new("shutdown")?;
    let dir = tmp.dir()?;
    assert_eq!(
        lc.shutdown_stop_all(&dir, &dir, Style::Tr5, 1010)?,
        vec![id2, id1]
    );
    assert!(tmp.0.join(QUEUE_FILENAME).exists() && tmp.0.join(resume_filename(&ih(2))).exists());
    assert!(
        read_resume_file(&dir, &ih(1), Some("alpha"), PrivacyProfile::UpstreamCompat)?.is_some()
    );
    Ok(())
}

#[test]
fn verify_sha1_chunked_throttle_and_gen_abort() -> TestResult {
    let tmp = TempDir::new("verify")?;
    let (p0, p1) = (vec![0x11u8; 300_000], vec![0x22u8; 100_000]);
    let m = meta(
        5,
        "v",
        262_144,
        &[("a.bin", &p0), ("empty.bin", &[]), ("b.bin", &p1)],
    );
    for (n, b) in [
        ("a.bin", p0.as_slice()),
        ("empty.bin", &[]),
        ("b.bin", p1.as_slice()),
    ] {
        fs::write(tmp.0.join(n), b)?;
    }
    let lengths: Vec<u64> = m.files.iter().map(|f| f.length).collect();
    let blocks = BlockInfo::new(m.total_size, m.piece_size)?;
    let mut tgt = VerifyTarget {
        torrent_id: TorrentId(10),
        verify_gen: 1,
        root: tmp.dir()?,
        profile: PrivacyProfile::UpstreamCompat,
        file_paths: m.files.iter().map(|f| PathBuf::from(&f.path)).collect(),
        blocks,
        file_pieces: FilePieceMap::from_file_sizes(&blocks, &lengths)?,
        piece_hashes: m.pieces.clone(),
    };
    let (mut open, mut tor) = (OpenFiles::new(), Torrent::from_metainfo(TorrentId(10), m)?);
    let manual = ManualClock::new(10_000);
    let clock = ClockMode::Manual(manual.clone());
    let mut sleeps = Vec::new();
    let out = verify_all_sync(
        &tgt,
        &mut open,
        &clock,
        DEFAULT_VERIFY_SLEEP_MS,
        || false,
        |p, ok| {
            apply_piece_result(&mut tor, p, ok);
            if p == 0 {
                manual.advance(Duration::from_millis(1000));
            }
        },
        |d| sleeps.push(d),
    );
    assert_eq!(
        (out.pieces_checked, out.pieces_passed, out.aborted),
        (2, 2, false)
    );
    assert!(tor.completed_blocks.has_all() && sleeps == vec![Duration::from_millis(100)]);

    let mut th = VerifyThrottle::new(100, &clock);
    assert_eq!(th.on_piece_end(&clock), None);
    manual.advance(Duration::from_millis(900));
    assert_eq!(th.on_piece_end(&clock), None);
    manual.advance(Duration::from_millis(100));
    assert_eq!(
        (th.on_piece_end(&clock), th.on_piece_end(&clock)),
        (Some(Duration::from_millis(100)), None)
    );

    let mut oversized = p0.clone();
    oversized.extend_from_slice(&[0xEEu8; 64]);
    fs::write(tmp.0.join("a.bin"), &oversized)?;
    open.close_all();
    let over = verify_all_sync(&tgt, &mut open, &clock, 0, || false, |_, _| {}, |_| {});
    assert_eq!(over.pieces_passed, 2);
    assert_eq!(
        fs::metadata(tmp.0.join("a.bin"))?.len(),
        oversized.len() as u64
    );

    fs::write(tmp.0.join("b.bin"), vec![0x22u8; 10])?;
    fs::remove_file(tmp.0.join("a.bin"))?;
    open.close_all();
    assert_eq!(
        verify_all_sync(
            &tgt,
            &mut open,
            &clock,
            0,
            || false,
            |p, ok| apply_piece_result(&mut tor, p, ok),
            |_| {}
        )
        .pieces_passed,
        0
    );
    assert!(tor.completed_blocks.has_none());

    let mut vq = VerifyQueue::new();
    let g1 = vq.enqueue(VerifyRequest {
        torrent_id: TorrentId(1),
        info_hash: ih(9),
        priority: 0,
        total_size: 200,
        verify_gen: 0,
    });
    let g2 = vq.enqueue(VerifyRequest {
        torrent_id: TorrentId(2),
        info_hash: ih(8),
        priority: 1,
        total_size: 900,
        verify_gen: 0,
    });
    let first = vq.pop_next().ok_or("expected popped verify")?;
    assert_eq!((first.torrent_id, first.verify_gen), (TorrentId(2), g2));
    assert!(
        !vq.is_current(TorrentId(1), g1)
            && vq.abort_torrent(TorrentId(2))
            && !vq.finish_if_current(TorrentId(2), g2)
    );
    tgt.verify_gen = 99;
    assert!(
        verify_all_sync(
            &tgt,
            &mut open,
            &clock,
            0,
            || vq.current_gen() != tgt.verify_gen,
            |_, _| {},
            |_| {}
        )
        .aborted
    );
    Ok(())
}
