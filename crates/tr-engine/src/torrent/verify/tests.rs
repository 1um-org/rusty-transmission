use std::error::Error;
use std::fs;
use std::path::PathBuf;

use tr_codec::geometry::{BlockInfo, FilePieceMap};

use super::{
    VERIFY_CHUNK_SIZE, VERIFY_SPAN_SIZE, VerifyCursor, VerifyStep, VerifyTarget,
    apply_piece_result, verify_all_sync,
};
use crate::disk::open_files::OpenFiles;
use crate::seams::{ClockMode, ManualClock, PrivacyProfile};
use crate::torrent::torrent_core_tests::{TempDir, meta};
use crate::torrent::{Torrent, TorrentId};

type TestResult = Result<(), Box<dyn Error>>;

#[test]
fn verify_reuses_open_fds_and_straddling_blocks_survive_failed_neighbour() -> TestResult {
    let tmp = TempDir::new("verify-span")?;
    let data = vec![0x5Au8; 40_000];
    fs::write(tmp.0.join("f.bin"), &data)?;
    let m = meta(7, "s", 20_000, &[("f.bin", &data)]);
    let blocks = BlockInfo::new(m.total_size, m.piece_size)?;
    let lengths: Vec<u64> = m.files.iter().map(|f| f.length).collect();
    let tgt = VerifyTarget {
        torrent_id: TorrentId(10),
        verify_gen: 1,
        root: tmp.dir()?,
        profile: PrivacyProfile::UpstreamCompat,
        file_paths: m.files.iter().map(|f| PathBuf::from(&f.path)).collect(),
        blocks,
        file_pieces: FilePieceMap::from_file_sizes(&blocks, &lengths)?,
        piece_hashes: m.pieces.clone(),
    };
    let mut tor = Torrent::from_metainfo(TorrentId(10), m)?;
    let (mut open, clock) = (
        OpenFiles::new(),
        ClockMode::Manual(ManualClock::new(10_000)),
    );
    let out = verify_all_sync(
        &tgt,
        &mut open,
        &clock,
        0,
        || false,
        |p, ok| apply_piece_result(&mut tor, p, ok),
        |_| {},
    );
    assert_eq!((out.pieces_checked, out.pieces_passed), (2, 2));
    assert!(open.get_cached(10, 0, false).is_some());
    assert!(tor.completed_blocks.has_all());

    apply_piece_result(&mut tor, 1, false);
    assert!(tor.completed_blocks.test(1));
    assert!(!tor.completed_blocks.test(2));
    Ok(())
}

#[test]
fn unlinked_cached_fd_fails_piece_after_step_zero() -> TestResult {
    for use_span in [false, true] {
        let tmp = TempDir::new("verify-unlink")?;
        let data = vec![0x5Au8; 40_000];
        let file = tmp.0.join("f.bin");
        fs::write(&file, &data)?;
        let m = meta(7, "s", 20_000, &[("f.bin", &data)]);
        let blocks = BlockInfo::new(m.total_size, m.piece_size)?;
        let lengths: Vec<u64> = m.files.iter().map(|f| f.length).collect();
        let tgt = VerifyTarget {
            torrent_id: TorrentId(10),
            verify_gen: 1,
            root: tmp.dir()?,
            profile: PrivacyProfile::UpstreamCompat,
            file_paths: m.files.iter().map(|f| PathBuf::from(&f.path)).collect(),
            blocks,
            file_pieces: FilePieceMap::from_file_sizes(&blocks, &lengths)?,
            piece_hashes: m.pieces,
        };
        let (mut open, mut cursor) = (OpenFiles::new(), VerifyCursor::new());
        let cap = if use_span {
            VERIFY_SPAN_SIZE
        } else {
            VERIFY_CHUNK_SIZE
        };
        let mut buf = vec![0u8; cap];
        let step0 = if use_span {
            cursor.step_span(&tgt, &mut open, &mut buf)
        } else {
            cursor.step_chunk(&tgt, &mut open, &mut buf)
        };
        assert_eq!(step0, VerifyStep::Piece(0, true, false));
        assert!(open.get_cached(10, 0, false).is_some());
        fs::remove_file(&file)?;
        let step1 = if use_span {
            cursor.step_span(&tgt, &mut open, &mut buf)
        } else {
            cursor.step_chunk(&tgt, &mut open, &mut buf)
        };
        assert_eq!(step1, VerifyStep::Piece(1, false, true));
    }
    Ok(())
}
