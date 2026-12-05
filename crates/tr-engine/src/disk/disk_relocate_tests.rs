use std::fs;
use std::os::unix::fs::{PermissionsExt, symlink};
use std::path::PathBuf;

use tr_codec::InfoHash;
use tr_codec::geometry::{BlockInfo, FilePieceMap};

use super::{COMPAT, STRICT, TempDir, TestResult, blk};
use crate::disk::cache::{
    BLOCK_SIZE, BlockCache, BlockPool, DEFAULT_CACHE_BYTES, TorrentDiskIo, TorrentFileLayout,
};
use crate::disk::open_files::OpenFiles;
use crate::disk::prealloc::Preallocation;
use crate::disk::relocate::{
    JournalRecovery, RelocateOutcome, RelocateRequest, encode_journal, parse_journal,
    read_journal_file, recover_journal, relocate_cross_fs, relocate_files, relocate_torrent,
};
use crate::disk::{ConfinedDir, MoveFileEntry, MoveJournal, MovePhase};
use crate::error::{EngineError, TorrentError};

#[test]
fn relocate_same_fs_cache_flush_skips_and_strict_escape() -> TestResult {
    let temp = TempDir::new("reloc")?;
    let (src_p, dst_p, cfg_p) = (temp.0.join("src"), temp.0.join("dst"), temp.0.join("cfg"));
    fs::create_dir_all(&src_p)?;
    fs::create_dir_all(&dst_p)?;
    fs::create_dir_all(&cfg_p)?;
    let (src_d, dst_d, cfg_d) = (
        ConfinedDir::open_root(&src_p, STRICT)?,
        ConfinedDir::open_root(&dst_p, STRICT)?,
        ConfinedDir::open_root(&cfg_p, STRICT)?,
    );

    let sub = PathBuf::from("a/b/data.bin");
    let miss = PathBuf::from("c/missing.bin");
    let block_info = BlockInfo::new(BLOCK_SIZE as u64, BLOCK_SIZE as u32)?;
    let map = FilePieceMap::from_file_sizes(&block_info, &[BLOCK_SIZE as u64])?;
    let mut pool = BlockPool::new();
    let mut cache = BlockCache::new(DEFAULT_CACHE_BYTES);
    let mut open_files = OpenFiles::new();
    let paths = [sub.clone()];
    let mut disk_io = TorrentDiskIo {
        open_files: &mut open_files,
        resolve: |id| {
            (id == 7).then_some(TorrentFileLayout {
                root: &src_d,
                file_pieces: &map,
                paths: &paths,
                preallocation: Preallocation::None,
                profile: STRICT,
            })
        },
    };
    cache.write_block(&mut pool, 7, 0, blk(33), &mut disk_io)?;
    assert!(disk_io.open_files.get_cached(7, 0, true).is_none());

    let files = [sub.clone(), miss];
    let req = RelocateRequest {
        info_hash: InfoHash([0x11; 20]),
        source_root_path: &src_p,
        destination_root_path: &dst_p,
        source_dir: &src_d,
        destination_dir: &dst_d,
        config_dir: &cfg_d,
        files: &files,
        profile: STRICT,
    };
    assert_eq!(
        relocate_torrent(7, &mut cache, &mut pool, &mut disk_io, &req)?,
        RelocateOutcome::Moved {
            files_moved: 1,
            cross_fs: false
        }
    );
    assert!(open_files.get_cached(7, 0, false).is_none());
    assert!(!src_p.join("a").exists());
    assert_eq!(fs::read(dst_p.join(&sub))?, vec![33u8; BLOCK_SIZE]);

    let same_req = RelocateRequest {
        destination_root_path: &src_p,
        destination_dir: &src_d,
        ..req
    };
    assert_eq!(relocate_files(&same_req)?, RelocateOutcome::SameParent);

    // Same-inode hardlink skip under UpstreamCompat.
    fs::write(src_p.join("linked.bin"), b"same")?;
    fs::hard_link(src_p.join("linked.bin"), dst_p.join("linked.bin"))?;
    let linked = [PathBuf::from("linked.bin")];
    let link_req = RelocateRequest {
        files: &linked,
        profile: COMPAT,
        ..req
    };
    assert_eq!(
        relocate_files(&link_req)?,
        RelocateOutcome::Moved {
            files_moved: 0,
            cross_fs: false
        }
    );
    assert!(src_p.join("linked.bin").exists() && dst_p.join("linked.bin").exists());

    // Symlink in VpnStrict triggers PathEscape with (src, dst, errno) context.
    symlink(dst_p.join(&sub), dst_p.join("sym.bin"))?;
    let sym = [PathBuf::from("sym.bin")];
    let esc_req = RelocateRequest {
        source_root_path: &dst_p,
        source_dir: &dst_d,
        destination_root_path: &src_p,
        destination_dir: &src_d,
        files: &sym,
        ..req
    };
    let err = relocate_files(&esc_req)
        .err()
        .ok_or("expected PathEscape")?;
    assert!(matches!(err.source, EngineError::PathEscape(_)));
    assert_eq!(err.src, dst_p.join("sym.bin"));
    assert_eq!(err.dst, src_p.join("sym.bin"));
    assert!(matches!(
        TorrentError::from(err),
        TorrentError::RelocateFailed(_)
    ));
    Ok(())
}

#[test]
fn cross_fs_relocate_journal_roundtrip_and_recovery() -> TestResult {
    let temp = TempDir::new("xfs")?;
    let (src_p, dst_p, cfg_p) = (temp.0.join("src"), temp.0.join("dst"), temp.0.join("cfg"));
    fs::create_dir_all(src_p.join("sub"))?;
    fs::create_dir_all(&dst_p)?;
    fs::create_dir_all(&cfg_p)?;
    let payload = vec![0x5Au8; 1024 * 1024 + 513];
    let rel = PathBuf::from("sub/big.bin");
    fs::write(src_p.join(&rel), &payload)?;
    let (src_d, dst_d, cfg_d) = (
        ConfinedDir::open_root(&src_p, COMPAT)?,
        ConfinedDir::open_root(&dst_p, COMPAT)?,
        ConfinedDir::open_root(&cfg_p, COMPAT)?,
    );

    let hash = InfoHash([0xAB; 20]);
    let journal = MoveJournal {
        info_hash: hash,
        source_root: src_p.clone(),
        destination_root: dst_p.clone(),
        files: vec![MoveFileEntry {
            source: rel.clone(),
            destination: rel.clone(),
            expected_len: payload.len() as u64,
        }],
        phase: MovePhase::UnlinkingSource,
    };
    assert_eq!(
        parse_journal(encode_journal(&journal)?.as_bytes())?,
        journal
    );
    assert!(parse_journal(br#"{"phase":"bogus"}"#).is_err());

    let files = [rel.clone(), PathBuf::from("sub/none.bin")];
    let req = RelocateRequest {
        info_hash: hash,
        source_root_path: &src_p,
        destination_root_path: &dst_p,
        source_dir: &src_d,
        destination_dir: &dst_d,
        config_dir: &cfg_d,
        files: &files,
        profile: COMPAT,
    };
    assert_eq!(
        relocate_cross_fs(&req)?,
        RelocateOutcome::Moved {
            files_moved: 1,
            cross_fs: true
        }
    );
    assert!(!src_p.join("sub").exists() && !cfg_p.join(journal.file_name()).exists());
    assert_eq!(fs::read(dst_p.join(&rel))?, payload);

    fs::create_dir_all(src_p.join("sub"))?;
    fs::write(src_p.join(&rel), &payload)?;
    fs::write(cfg_p.join(journal.file_name()), encode_journal(&journal)?)?;
    assert_eq!(
        read_journal_file(&cfg_d, &journal.file_name(), COMPAT)?,
        journal
    );
    assert_eq!(
        recover_journal(&journal, &src_d, &dst_d, &cfg_d, COMPAT)?,
        JournalRecovery::RolledForward { files: 1 }
    );
    assert!(!src_p.join(&rel).exists() && dst_p.join(&rel).exists());
    assert!(!cfg_p.join(journal.file_name()).exists());

    fs::create_dir_all(src_p.join("sub"))?;
    fs::write(src_p.join(&rel), &payload)?;
    let mut bad_len = journal.clone();
    bad_len.files = vec![MoveFileEntry {
        source: rel.clone(),
        destination: rel.clone(),
        expected_len: 999,
    }];
    for j in [
        MoveJournal {
            phase: MovePhase::Copying,
            ..journal
        },
        bad_len,
    ] {
        fs::create_dir_all(dst_p.join("sub"))?;
        fs::write(dst_p.join(&rel), b"preexisting")?;
        let stage = dst_p.join("sub/big.bin.tr-reloc.tmp");
        fs::write(&stage, b"partial")?;
        fs::write(cfg_p.join(j.file_name()), encode_journal(&j)?)?;
        assert_eq!(
            recover_journal(&j, &src_d, &dst_d, &cfg_d, COMPAT)?,
            JournalRecovery::RolledBack { files: 1 }
        );
        assert_eq!(fs::read(src_p.join(&rel))?, payload);
        assert_eq!(fs::read(dst_p.join(&rel))?, b"preexisting");
        assert!(!stage.exists());
        assert!(!cfg_p.join(j.file_name()).exists());
    }

    // EACCES context check on read-only destination dir.
    let ro_dst = temp.0.join("ro_dst");
    fs::create_dir_all(&ro_dst)?;
    let ro_d = ConfinedDir::open_root(&ro_dst, COMPAT)?;
    fs::set_permissions(&ro_dst, fs::Permissions::from_mode(0o555))?;
    let ro_req = RelocateRequest {
        destination_root_path: &ro_dst,
        destination_dir: &ro_d,
        ..req
    };
    let res = relocate_files(&ro_req);
    let _ = fs::set_permissions(&ro_dst, fs::Permissions::from_mode(0o755));
    if let Err(err) = res {
        assert_eq!(err.src, src_p.join(&rel));
        assert_eq!(err.dst, ro_dst.join(&rel));
        assert!(err.errno.is_some());
    }
    Ok(())
}
