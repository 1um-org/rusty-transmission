use std::time::Duration;

use tr_codec::bitfield::Bitfield;
use tr_codec::resume::{ResumeShape, Style, decode, encode};
use tr_engine::torrent::lifecycle::{AddTorrentParams, TorrentLifecycle};
use tr_engine::torrent::queue::QueueConfig;

use super::common::{BLOCK, FILE0, FILE1, TEN_TIB, TestResult, hash, ten_tib_entry, ten_tib_meta};

const SCATTER: [usize; 3] = [123_456_789, 400_000_000, 671_088_639];

#[test]
fn ten_tib_resume_roundtrips_through_lifecycle() -> TestResult {
    let mut entry = ten_tib_entry()?;
    entry.torrent.completed_blocks.set_span(0, 5_000, true);
    for &bit in &SCATTER {
        entry.torrent.completed_blocks.set(bit, true);
    }
    entry.torrent.checked_pieces.set_span(0, 4, true);
    entry.resume.dnd = vec![true, false, false];
    entry.resume.downloaded = Some(5_003 * BLOCK);
    let expected_blocks = entry.torrent.completed_blocks.count();
    assert_eq!(expected_blocks, 5_003);

    let start = std::time::Instant::now();
    let bytes = encode(&entry.snapshot_resume(), Style::Tr5);
    // Block bitfield is raw (671M bits = 84 MB), never a per-block list.
    assert!(
        bytes.len() < 100_000_000 && bytes.len() > 80_000_000,
        "{}",
        bytes.len()
    );

    let mut lifecycle = TorrentLifecycle::new(QueueConfig::default());
    let id = lifecycle.add(AddTorrentParams {
        info_hash: hash(1),
        metainfo: Some(ten_tib_meta(1)),
        resume_bytes: Some(&bytes),
        is_new_torrent: false,
        ctor_paused: Some(true),
        download_dir: "/dl".to_owned(),
        incomplete_dir: None,
        now_unix: 10,
        has_local_data_override: Some(true),
    })?;
    let loaded = lifecycle.torrents.get(&id).ok_or("missing entry")?;
    assert_eq!(loaded.torrent.blocks.total_size(), TEN_TIB);
    assert_eq!(loaded.torrent.completed_blocks.count(), expected_blocks);
    assert!(loaded.torrent.completed_blocks.test(4_999));
    assert!(!loaded.torrent.completed_blocks.test(5_000));
    assert!(
        SCATTER
            .iter()
            .all(|&b| loaded.torrent.completed_blocks.test(b))
    );
    assert_eq!(loaded.torrent.checked_pieces.count(), 4);
    assert_eq!(loaded.resume.dnd, vec![true, false, false]);
    assert_eq!(loaded.resume.downloaded, Some(5_003 * BLOCK));
    assert!(start.elapsed() < Duration::from_secs(120));
    Ok(())
}

#[test]
fn ten_tib_resume_rejects_wrong_shape_and_complete_is_compact() -> TestResult {
    let mut entry = ten_tib_entry()?;
    entry.torrent.completed_blocks.set_has_all();
    entry.torrent.checked_pieces.set_has_all();
    entry.resume.dnd = vec![true, false, true];
    let bytes = encode(&entry.snapshot_resume(), Style::Tr5);
    assert!(
        bytes.len() < 4_096,
        "complete 10 TiB resume must be compact, got {} bytes",
        bytes.len()
    );
    let mut again = ten_tib_entry()?;
    again.apply_resume_bytes(&bytes, false)?;
    assert!(again.torrent.completed_blocks.has_all());
    assert_eq!(again.torrent.completed_blocks.size(), 671_088_640);
    assert_eq!(again.resume.dnd, vec![true, false, true]);

    // A non-empty block bitfield whose byte length does not match the 10 TiB shape must fail.
    let mut wrong_bf = Bitfield::new(8);
    wrong_bf.set(0, true);
    let mut bad_blocks = entry.snapshot_resume();
    bad_blocks.blocks = Some(wrong_bf);
    let bad_blocks_bytes = encode(&bad_blocks, Style::Tr5);
    let mut victim = ten_tib_entry()?;
    assert!(
        victim.apply_resume_bytes(&bad_blocks_bytes, false).is_err(),
        "non-empty wrong-sized block bitfield must be rejected"
    );
    assert!(victim.torrent.completed_blocks.has_none());

    // A mismatched dnd list is dropped and an empty ("none") bitfield resizes cleanly.
    let mut other = entry.snapshot_resume();
    other.dnd = vec![true; 2];
    other.blocks = Some(Bitfield::new(8));
    let bad = encode(&other, Style::Tr5);
    victim.apply_resume_bytes(&bad, false)?;
    assert!(victim.resume.dnd.is_empty());
    assert_eq!(victim.torrent.completed_blocks.size(), 671_088_640);
    assert!(victim.torrent.completed_blocks.has_none());

    // Decoding the 3-file complete resume against a 2-file shape drops mismatched dnd.
    let sizes = [FILE0, FILE1];
    let wrong_shape = ResumeShape {
        file_sizes: &sizes,
        piece_count: 1,
        block_count: 8,
    };
    let decoded = decode(&bytes, Some(wrong_shape))?;
    assert!(
        decoded.dnd.is_empty(),
        "3-file dnd must be dropped for 2-file shape"
    );
    assert!(decoded.blocks.as_ref().is_some_and(Bitfield::has_all));
    Ok(())
}
