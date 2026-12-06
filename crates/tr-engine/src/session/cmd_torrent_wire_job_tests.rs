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
