#![forbid(unsafe_code)]

use std::path::PathBuf;
use std::time::{SystemTime, UNIX_EPOCH};

use bytes::Bytes;
use tr_codec::geometry::BlockInfo;

use super::{CompleteMove, DiskWorker};
use crate::disk::ConfinedDir;
use crate::seams::PrivacyProfile;
use crate::session::scripts::absorb_piece_hashes;

struct TempDir(PathBuf);
impl Drop for TempDir {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

#[test]
fn test_complete_move_part_files() -> Result<(), Box<dyn std::error::Error>> {
    let nanos = SystemTime::now().duration_since(UNIX_EPOCH)?.as_nanos();
    let tmp = std::env::temp_dir().canonicalize()?;
    let root = tmp.join(format!("tr-wire-{}-{nanos}", std::process::id()));
    std::fs::create_dir(&root)?;
    let _tmp = TempDir(root.clone());
    let (src, dst) = (root.join("source"), root.join("target"));
    std::fs::create_dir_all(&src)?;
    let profile = PrivacyProfile::UpstreamCompat;
    let source_dir = ConfinedDir::open_root(&src, profile)?;
    std::fs::write(src.join("f1.part"), b"data")?;
    let mv = CompleteMove {
        info_hash: tr_codec::InfoHash([0; 20]),
        source_root: src,
        target_root: dst.clone(),
        config_dir: ConfinedDir::open_root(&root, profile)?,
        roots: crate::seams::StorageRoots::default(),
        paths: vec![PathBuf::from("f1")],
    };
    assert!(mv.run(&source_dir, profile).is_ok());
    assert!(dst.join("f1").exists() || dst.join("f1.part").exists());
    Ok(())
}

#[test]
fn sync_fd_epoch_and_close_torrent_clear_cached_hashes() -> Result<(), Box<dyn std::error::Error>> {
    let mut worker = DiskWorker::new();
    let blocks = BlockInfo::new(32 * 1024, 32 * 1024)?;
    let b0 = Bytes::from(vec![1u8; BlockInfo::BLOCK_SIZE as usize]);
    absorb_piece_hashes(&mut worker.hashes, 1, blocks, &[(0, b0.clone())], &[]);
    absorb_piece_hashes(&mut worker.hashes, 2, blocks, &[(0, b0)], &[]);
    worker.close_torrent(1);
    assert!(worker.hashes.get_mut(&(1, 0)).is_none());
    assert!(worker.hashes.get_mut(&(2, 0)).is_some());
    worker.sync_fd_epoch(1);
    assert_eq!(worker.fd_epoch(), 1);
    assert!(worker.hashes.get_mut(&(2, 0)).is_none());
    Ok(())
}

#[test]
fn bep47_pad_files_write_and_verify_without_touching_disk() -> Result<(), Box<dyn std::error::Error>>
{
    use crate::disk::cache::{BlockStorage, TorrentDiskIo, TorrentFileLayout, is_pad_path};
    use crate::disk::open_files::OpenFiles;
    use crate::session::on_io::{
        layout_spec, layout_spec_with, open_layout_checked, resolve_layout,
    };
    use crate::torrent::verify::{VerifyCursor, VerifyStep, VerifyTarget};
    use crate::torrent::{Torrent, TorrentId, state::TorrentEntry};
    use tr_codec::crypto::sha1_digest;
    use tr_codec::metainfo::{TorrentFile, TorrentMetainfo};

    let nanos = SystemTime::now().duration_since(UNIX_EPOCH)?.as_nanos();
    let root = std::env::temp_dir()
        .canonicalize()?
        .join(format!("tr-bep47-{}-{nanos}", std::process::id()));
    std::fs::create_dir_all(&root)?;
    let _tmp = TempDir(root.clone());

    let (p0, p1_zero, p2) = (
        vec![0x11u8; 16_384],
        vec![0u8; 16_384],
        vec![0x22u8; 16_384],
    );
    let file = |path: &str, begin: u32, is_pad: bool| TorrentFile {
        path: path.into(),
        length: 16_384,
        begin_piece: begin,
        end_piece: begin + 1,
        is_pad,
    };
    let meta = TorrentMetainfo {
        info_hash: Some(tr_codec::InfoHash([0x47; 20])),
        name: "pkg".into(),
        piece_size: 16_384,
        piece_count: 3,
        pieces: vec![sha1_digest(&p0), sha1_digest(&p1_zero), sha1_digest(&p2)],
        total_size: 3 * 16_384,
        files: vec![
            file("a.bin", 0, false),
            file(".pad/16384", 1, true),
            file("b.bin", 2, false),
        ],
        ..TorrentMetainfo::default()
    };
    let tor = Torrent::from_metainfo(TorrentId(1), meta.clone())?;
    let entry = TorrentEntry::new(tor, root.to_string_lossy().into_owned(), None, 100);
    let profile = PrivacyProfile::UpstreamCompat;

    let spec_part = layout_spec_with(&entry, &tr_codec::json::Value::Null)?;
    assert_eq!(spec_part.missing_part, vec![true, false, true]);
    assert!(spec_part.paths.get(1).is_some_and(|p| is_pad_path(p)));

    let spec = layout_spec(&entry)?;
    assert!(spec.paths.get(1).is_some_and(|p| is_pad_path(p)));
    let ready = resolve_layout(spec, profile)?;
    assert!(ready.paths.get(1).is_some_and(|p| is_pad_path(p)));

    let dir = ConfinedDir::open_root(&ready.root_path, profile)?;
    let mut open_files = OpenFiles::new();
    let mut store = TorrentDiskIo {
        open_files: &mut open_files,
        resolve: |id| {
            (id == 1).then_some(TorrentFileLayout {
                root: &dir,
                file_pieces: &ready.file_pieces,
                paths: &ready.paths,
                preallocation: ready.preallocation,
                profile,
            })
        },
    };
    let mut payload = Vec::with_capacity(3 * 16_384);
    payload.extend_from_slice(&p0);
    payload.extend_from_slice(&[0xAAu8; 16_384]);
    payload.extend_from_slice(&p2);
    store.write_torrent_bytes(1, 0, &payload)?;
    assert!(root.join("a.bin").is_file() && root.join("b.bin").is_file());
    assert!(!root.join(".pad").exists());

    let (checked, any_found) = open_layout_checked(layout_spec(&entry)?, profile)?;
    assert!(any_found);
    let target = VerifyTarget {
        torrent_id: TorrentId(1),
        verify_gen: 1,
        root: checked.root,
        profile,
        file_paths: checked.paths,
        blocks: entry.torrent.blocks,
        file_pieces: checked.file_pieces,
        piece_hashes: meta.pieces,
    };
    let (mut cursor, mut vfiles, mut buf, mut passed) = (
        VerifyCursor::new(),
        OpenFiles::new(),
        vec![0u8; 16_384],
        Vec::new(),
    );
    loop {
        match cursor.step_chunk(&target, &mut vfiles, &mut buf) {
            VerifyStep::Chunk(_) => {}
            VerifyStep::Piece(piece, ok, done) => {
                passed.push((piece, ok));
                if done {
                    break;
                }
            }
            VerifyStep::Finished => break,
        }
    }
    assert_eq!(passed, vec![(0, true), (1, true), (2, true)]);
    assert!(!root.join(".pad").exists());
    Ok(())
}
