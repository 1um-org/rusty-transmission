use std::fs;
use std::path::{Path, PathBuf};

use tr_codec::crypto::sha1_digest;
use tr_codec::metainfo::{MagnetMetainfo, MakemetaInput, makemeta, parse_torrent};
use tr_codec::wire::{MAX_METADATA_SIZE, METADATA_PIECE_SIZE};

use crate::disk::cache::{BlockCache, BlockPool, TorrentDiskIo};
use crate::disk::open_files::OpenFiles;
use crate::disk::relocate::RelocateOutcome;
use crate::error::{EngineError, TorrentError};
use crate::seams::{PrivacyProfile, StorageRoots};
use crate::torrent::completion::{CompletionIo, on_piece_completed, update_file_path};
use crate::torrent::magnet_dl::{MagnetDownload, get_metadata_piece, metadata_piece};
use crate::torrent::state::TorrentEntry;
use crate::torrent::storage_loc::{
    LocationIo, LocationRequest, find_file, refresh_current_dir, rename_path, set_location,
};
use crate::torrent::torrent_core_tests::{TempDir, TestResult, meta};
use crate::torrent::verify::VerifyQueue;
use crate::torrent::{Torrent, TorrentId};

const COMPAT: PrivacyProfile = PrivacyProfile::UpstreamCompat;

#[test]
fn renaming_preserves_part_suffix_until_verified_piece_completion() -> TestResult {
    let root = TempDir::new("b5-part")?;
    let dir = root.dir()?;
    fs::write(root.0.join("file.part"), b"data")?;
    let torrent =
        Torrent::from_metainfo(TorrentId(1), meta(1, "file", 16_384, &[("file", b"data")]))?;
    let mut entry = TorrentEntry::new(torrent, root.0.to_string_lossy().into_owned(), None, 1);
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
fn set_location_moves_partial_data_and_updates_resume_root() -> TestResult {
    let old = TempDir::new("b5-source")?;
    let new = TempDir::new("b5-target")?;
    let config = TempDir::new("b5-config")?;
    let config_dir = config.dir()?;
    fs::write(old.0.join("file.part"), b"data")?;
    let torrent =
        Torrent::from_metainfo(TorrentId(1), meta(1, "file", 16_384, &[("file", b"data")]))?;
    let mut entry = TorrentEntry::new(torrent, old.0.to_string_lossy().into_owned(), None, 1);
    let mut cache = BlockCache::new(0);
    let mut pool = BlockPool::new();
    let mut files = OpenFiles::new();
    let mut verify = VerifyQueue::new();
    let mut storage = TorrentDiskIo {
        open_files: &mut files,
        resolve: |_| None,
    };
    let request = LocationRequest {
        target: &new.0,
        move_data: true,
        config_dir: &config_dir,
        profile: COMPAT,
        roots: None::<&StorageRoots>,
        now: 2,
    };
    let outside = LocationRequest {
        target: &new.0,
        move_data: false,
        config_dir: &config_dir,
        profile: PrivacyProfile::VpnStrict,
        roots: None,
        now: 2,
    };
    assert!(matches!(
        set_location(&mut entry, outside, None),
        Err(TorrentError::Storage(
            crate::error::EngineError::PathEscape(_)
        ))
    ));
    let io = LocationIo {
        cache: &mut cache,
        pool: &mut pool,
        storage: &mut storage,
        verify: &mut verify,
    };
    assert!(set_location(&mut entry, request, Some(io))?.is_some());
    assert_eq!(entry.torrent.date_edited(), 2);
    assert_eq!(entry.torrent.date_changed(), 2);
    assert_eq!(entry.resume.download_dir.as_deref(), new.0.to_str());
    assert_eq!(fs::read(new.0.join("file.part"))?, b"data");
    assert!(!old.0.join("file.part").exists());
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
fn set_location_same_dir_no_move_and_failure_preserve_dirs() -> TestResult {
    let (old, inc) = (TempDir::new("b5-loc-old")?, TempDir::new("b5-loc-inc")?);
    let (new, config) = (TempDir::new("b5-loc-new")?, TempDir::new("b5-loc-cfg")?);
    let config_dir = config.dir()?;
    fs::write(inc.0.join("file.part"), b"data")?;
    let t1 = Torrent::from_metainfo(TorrentId(1), meta(1, "file", 16_384, &[("file", b"data")]))?;
    let inc_s = inc.0.to_string_lossy().into_owned();
    let mut entry = TorrentEntry::new(t1, old.0.to_string_lossy().into_owned(), Some(inc_s), 1);
    let req = |target, move_data, now| LocationRequest {
        target,
        move_data,
        config_dir: &config_dir,
        profile: COMPAT,
        roots: None,
        now,
    };
    assert!(set_location(&mut entry, req(&new.0, false, 2), None)?.is_none());
    assert_eq!(entry.resume.download_dir.as_deref(), new.0.to_str());
    assert_eq!(entry.resume.incomplete_dir.as_deref(), inc.0.to_str());
    assert_eq!(refresh_current_dir(&entry, COMPAT)?, Some(inc.0.clone()));

    let (mut cache, mut pool) = (BlockCache::new(0), BlockPool::new());
    let (mut files, mut verify) = (OpenFiles::new(), VerifyQueue::new());
    let mut storage = TorrentDiskIo {
        open_files: &mut files,
        resolve: |_| None,
    };
    let blocker = config.0.join("not-a-dir");
    fs::write(&blocker, b"x")?;
    let fail_io = LocationIo {
        cache: &mut cache,
        pool: &mut pool,
        storage: &mut storage,
        verify: &mut verify,
    };
    assert!(set_location(&mut entry, req(&blocker, true, 3), Some(fail_io)).is_err());
    assert!(entry.flags.local_error.is_some());
    assert_eq!(entry.resume.download_dir.as_deref(), new.0.to_str());
    assert_eq!(entry.resume.incomplete_dir.as_deref(), inc.0.to_str());

    let t2 = Torrent::from_metainfo(TorrentId(2), meta(2, "file", 16_384, &[("file", b"data")]))?;
    let mut same_entry = TorrentEntry::new(t2, old.0.to_string_lossy().into_owned(), None, 1);
    fs::write(old.0.join("file"), b"data")?;
    let same_io = LocationIo {
        cache: &mut cache,
        pool: &mut pool,
        storage: &mut storage,
        verify: &mut verify,
    };
    assert_eq!(
        set_location(&mut same_entry, req(&old.0, true, 4), Some(same_io))?,
        Some(RelocateOutcome::SameParent)
    );
    assert_eq!(same_entry.resume.download_dir.as_deref(), old.0.to_str());
    assert_eq!(same_entry.resume.incomplete_dir, None);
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
