use std::fs;
use std::path::{Path, PathBuf};

use tr_codec::crypto::sha1_digest;
use tr_codec::metainfo::{MagnetMetainfo, MakemetaInput, makemeta, parse_torrent};
use tr_codec::wire::{MAX_METADATA_SIZE, METADATA_PIECE_SIZE};

use crate::disk::cache::{BlockCache, BlockPool, TorrentDiskIo};
use crate::disk::open_files::OpenFiles;
use crate::disk::relocate::{RelocateOutcome as Out, RelocateRequest, relocate_torrent};
use crate::disk::{ConfinedDir, MoveJournal, MovePhase};
use crate::error::{EngineError, TorrentError};
use crate::seams::{EnvMode, PrivacyProfile, StorageRoots};
use crate::session::on_io::{DiskAction, DiskCompletion, MoveCompletion, on_disk_complete};
use crate::torrent::completion::{CompletionIo, on_piece_completed, update_file_path};
use crate::torrent::lifecycle::TorrentLifecycle;
use crate::torrent::magnet_dl::{MagnetDownload, get_metadata_piece, metadata_piece};
use crate::torrent::state::TorrentEntry;
use crate::torrent::storage_loc::{find_file, refresh_current_dir, rename_path};
use crate::torrent::torrent_core_tests::{TempDir, TestResult, meta};
use crate::torrent::{Torrent, TorrentId, TorrentState};

const COMPAT: PrivacyProfile = PrivacyProfile::UpstreamCompat;

#[test]
fn renaming_preserves_part_suffix_until_verified_piece_completion() -> TestResult {
    let root = TempDir::new("b5-part")?;
    let dir = root.dir()?;
    fs::write(root.0.join("file.part"), b"data")?;
    let mut entry = file_entry(1, &root.0, None)?;
    assert_eq!(
        find_file(&dir, Path::new("file"), COMPAT)?,
        Some(PathBuf::from("file.part"))
    );
    assert!(rename_path(&mut entry, &dir, "file", "renamed", COMPAT, 2)?);
    assert_eq!(entry.torrent.date_edited(), 2);
    assert_eq!(entry.torrent.date_changed(), 2);
    assert!(matches!(
        rename_path(&mut entry, &dir, "renamed", "../bad", COMPAT, 3),
        Err(TorrentError::InvalidArgument(_))
    ));
    assert_eq!(entry.torrent.date_edited(), 2);
    assert_eq!(entry.torrent.date_changed(), 3);
    let renamed = Path::new("renamed");
    assert_eq!(
        find_file(&dir, renamed, COMPAT)?,
        Some(PathBuf::from("renamed.part"))
    );
    let mut files = OpenFiles::new();
    let io = CompletionIo {
        root: &dir,
        profile: COMPAT,
        rename_partial_files: true,
        now: 4,
    };
    let completed = on_piece_completed(&mut entry, 0, &mut files, io, || Ok(()))?;
    assert_eq!(completed.completed_files, [0]);
    assert_eq!(fs::read(root.0.join(renamed))?, b"data");
    assert!(update_file_path(&dir, renamed, false, true, COMPAT));
    assert!(root.0.join("renamed.part").is_file());
    Ok(())
}

#[test]
fn magnet_assembles_out_of_order_and_preserves_persisted_webseeds() -> TestResult {
    let root = TempDir::new("b5-magnet")?;
    let dir = root.dir()?;
    let hashes = vec![[0; 20]; 1000];
    let data = makemeta(&MakemetaInput {
        name: "test",
        files: &[("test", 16_384_000)],
        piece_size: 16_384,
        piece_hashes: &hashes,
        ..Default::default()
    })?;
    let metainfo = parse_torrent(&data)?;
    let hash = metainfo.info_hash.ok_or("fixture needs v1 hash")?;
    let info = data
        .get(metainfo.info_dict_offset..metainfo.info_dict_offset + metainfo.info_dict_size)
        .ok_or("invalid fixture info span")?;
    let (first, last) = info
        .split_at_checked(METADATA_PIECE_SIZE)
        .ok_or("fixture needs two metadata pieces")?;
    let webseeds = vec!["https://example.test/download".to_owned()];
    let magnet = MagnetMetainfo {
        info_hash: Some(hash),
        webseeds: webseeds.clone(),
        ..Default::default()
    };
    let torrent = Torrent::from_magnet(TorrentId(1), hash);
    let mut entry = TorrentEntry::new(torrent, "/downloads".into(), None, 1);

    assert!(MagnetDownload::new(magnet.clone(), MAX_METADATA_SIZE + 1).is_err());
    let mut download = MagnetDownload::new(magnet, info.len())?;
    assert!(download.accept_piece(1, b"short").is_err());
    download.accept_piece(1, last)?;
    assert_eq!(download.percent(), 0.5);
    download.abort();
    download.reset()?;
    download.accept_piece(1, last)?;
    download.accept_piece(0, first)?;

    let magnet_file = root.0.join(format!("{}.magnet", hash.to_hex()));
    fs::write(&magnet_file, b"magnet")?;
    download.finish(&mut entry, &dir)?;
    assert_eq!(
        entry.torrent.metainfo.as_ref().map(|meta| &meta.webseeds),
        Some(&webseeds)
    );
    let persisted = fs::read(root.0.join(format!("{}.torrent", hash.to_hex())))?;
    let persisted_meta = parse_torrent(&persisted)?;
    assert_eq!(persisted_meta.webseeds, webseeds);
    let p0 = metadata_piece(&persisted, &persisted_meta, 0).ok_or("piece 0")?;
    let p1 = get_metadata_piece(&persisted, &persisted_meta, 1).ok_or("piece 1")?;
    assert!(metadata_piece(&persisted, &persisted_meta, 2).is_none());
    let reassembled = [p0, p1].concat();
    assert_eq!(reassembled, info);
    assert_eq!(sha1_digest(&reassembled), *hash.as_bytes());
    assert!(!magnet_file.exists());
    Ok(())
}

#[test]
fn rename_path_same_name_noop_and_multifile_directory_rename() -> TestResult {
    let root = TempDir::new("b5-rename-dir")?;
    let dir = root.dir()?;
    fs::create_dir_all(root.0.join("album/sub"))?;
    let files = [
        ("album/sub/a.bin", b"aa".as_slice()),
        ("album/sub/b.bin", b"bb".as_slice()),
        ("album/c.bin", b"cc".as_slice()),
    ];
    for (rel, data) in files {
        fs::write(root.0.join(rel), data)?;
    }
    let torrent = Torrent::from_metainfo(TorrentId(1), meta(3, "album", 16_384, &files))?;
    let mut entry = TorrentEntry::new(torrent, root.0.to_string_lossy().into_owned(), None, 1);

    assert!(rename_path(
        &mut entry,
        &dir,
        "album/sub",
        "disc1",
        COMPAT,
        2
    )?);
    assert_eq!(
        entry.resume.filenames,
        vec!["album/disc1/a.bin", "album/disc1/b.bin", "album/c.bin"]
    );
    assert_eq!(entry.resume.name.as_deref(), Some("album"));

    assert!(rename_path(&mut entry, &dir, "album", "boxset", COMPAT, 3)?);
    assert_eq!(
        entry.resume.filenames,
        vec!["boxset/disc1/a.bin", "boxset/disc1/b.bin", "boxset/c.bin"]
    );
    assert_eq!(entry.resume.name.as_deref(), Some("boxset"));
    assert!(root.0.join("boxset/disc1/b.bin").is_file());

    assert!(!rename_path(
        &mut entry, &dir, "boxset", "boxset", COMPAT, 4
    )?);
    assert_eq!(entry.resume.name.as_deref(), Some("boxset"));

    fs::write(root.0.join("boxset/d.bin"), b"dd")?;
    let before = entry.resume.filenames.clone();
    let collision = rename_path(&mut entry, &dir, "boxset/c.bin", "d.bin", COMPAT, 5);
    assert!(matches!(
        collision,
        Err(TorrentError::Storage(EngineError::Io(ref e)))
            if e.kind() == std::io::ErrorKind::AlreadyExists
    ));
    assert_eq!(entry.resume.filenames, before);
    assert_eq!(entry.resume.name.as_deref(), Some("boxset"));
    assert!(root.0.join("boxset/c.bin").is_file());
    Ok(())
}

fn file_entry(id: u64, dir: &Path, inc: Option<&Path>) -> Result<TorrentEntry, TorrentError> {
    let m = meta(id as u8, "file", 16_384, &[("file", b"data")]);
    let t = Torrent::from_metainfo(TorrentId(id), m)?;
    let dl = dir.to_string_lossy().into_owned();
    let inc = inc.map(|p| p.to_string_lossy().into_owned());
    Ok(TorrentEntry::new(t, dl, inc, 1))
}

fn try_move(
    mut entry: TorrentEntry,
    (src, dst, cfg): (&Path, &Path, &Path),
    file: &str,
    profile: PrivacyProfile,
    now: i64,
) -> Result<(TorrentEntry, Result<DiskAction, TorrentError>), Box<dyn std::error::Error>> {
    let open = |p| ConfinedDir::open_root(p, profile);
    let (src_d, dst_d, cfg_d) = (open(src)?, open(dst)?, open(cfg)?);
    let found = find_file(&src_d, Path::new(file), profile)?.ok_or("missing file")?;
    let (mut cache, mut pool, mut files) = (BlockCache::new(0), BlockPool::new(), OpenFiles::new());
    let mut io = TorrentDiskIo {
        open_files: &mut files,
        resolve: |_| None,
    };
    let files_list = [found];
    let req = RelocateRequest {
        info_hash: entry.torrent.info_hash,
        source_root_path: src,
        destination_root_path: dst,
        source_dir: &src_d,
        destination_dir: &dst_d,
        config_dir: &cfg_d,
        files: &files_list,
        profile,
    };
    let result = relocate_torrent(entry.torrent.id.0, &mut cache, &mut pool, &mut io, &req);
    let journal = MoveJournal {
        info_hash: entry.torrent.info_hash,
        source_root: src.to_path_buf(),
        destination_root: dst.to_path_buf(),
        files: Vec::new(),
        phase: MovePhase::Copying,
    };
    let (id, previous) = (entry.torrent.id, entry.torrent.state.clone());
    entry.torrent.state = TorrentState::Relocating(journal.clone());
    let mut lc = TorrentLifecycle::default();
    lc.torrents.insert(id, entry);
    let job = DiskCompletion::Relocate(Box::new(MoveCompletion {
        journal,
        previous,
        result,
    }));
    let out = on_disk_complete(&mut lc, &mut files, id, job, now);
    Ok((lc.torrents.remove(&id).ok_or("missing torrent entry")?, out))
}

#[test]
fn set_location_moves_partial_data_and_updates_resume_root() -> TestResult {
    let td = TempDir::new;
    let (old, new, cfg) = (td("b5-src")?, td("b5-dst")?, td("b5-cfg")?);
    fs::write(old.0.join("file.part"), b"data")?;
    let roots = StorageRoots::new(&old.0, None, None, &EnvMode::default())?;
    assert!(PrivacyProfile::VpnStrict.is_strict());
    let esc = roots.validate(&new.0).map_err(TorrentError::from);
    assert!(matches!(
        esc,
        Err(TorrentError::Storage(EngineError::PathEscape(_)))
    ));
    let entry = file_entry(1, &old.0, None)?;
    let (entry, res) = try_move(entry, (&old.0, &new.0, &cfg.0), "file", COMPAT, 2)?;
    let DiskAction::Relocated(out) = res? else {
        return Err("expected relocated".into());
    };
    let want = Out::Moved {
        files_moved: 1,
        cross_fs: false,
    };
    assert_eq!(out, want);
    assert_eq!(entry.torrent.date_edited(), 2);
    assert_eq!(entry.torrent.date_changed(), 2);
    assert_eq!(entry.resume.download_dir.as_deref(), new.0.to_str());
    assert_eq!(fs::read(new.0.join("file.part"))?, b"data");
    assert!(!old.0.join("file.part").exists());
    Ok(())
}

#[test]
fn set_location_same_dir_no_move_and_failure_preserve_dirs() -> TestResult {
    let td = TempDir::new;
    let (old, inc, new, cfg) = (td("b5-o")?, td("b5-i")?, td("b5-n")?, td("b5-c")?);
    fs::write(inc.0.join("file.part"), b"data")?;
    let mut entry = file_entry(1, &old.0, Some(&inc.0))?;
    // move_data = false: update download_dir without moving or clearing incomplete_dir.
    entry.resume.download_dir = new.0.to_str().map(str::to_owned);
    entry.mark_edited(2);
    assert_eq!(entry.resume.download_dir.as_deref(), new.0.to_str());
    assert_eq!(entry.resume.incomplete_dir.as_deref(), inc.0.to_str());
    assert_eq!(refresh_current_dir(&entry, COMPAT)?, Some(inc.0.clone()));

    let blocker = cfg.0.join("fail-dst");
    fs::create_dir_all(blocker.join("file.part"))?;
    let (entry, res) = try_move(entry, (&inc.0, &blocker, &cfg.0), "file", COMPAT, 3)?;
    assert!(matches!(res, Err(TorrentError::RelocateFailed(_))));
    assert!(entry.flags.local_error.is_some());
    assert_eq!(entry.resume.download_dir.as_deref(), new.0.to_str());
    assert_eq!(entry.resume.incomplete_dir.as_deref(), inc.0.to_str());
    assert!(inc.0.join("file.part").is_file());

    fs::write(old.0.join("file"), b"data")?;
    let same = file_entry(2, &old.0, None)?;
    let (same, res) = try_move(same, (&old.0, &old.0, &cfg.0), "file", COMPAT, 4)?;
    assert!(matches!(res?, DiskAction::Relocated(Out::SameParent)));
    assert_eq!(same.resume.download_dir.as_deref(), old.0.to_str());
    assert_eq!(same.resume.incomplete_dir, None);
    Ok(())
}
