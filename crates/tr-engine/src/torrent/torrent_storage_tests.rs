use std::fs;
use std::path::{Path, PathBuf};

use tr_codec::crypto::sha1_digest;
use tr_codec::metainfo::{MagnetMetainfo, MakemetaInput, makemeta, parse_torrent};
use tr_codec::wire::{MAX_METADATA_SIZE, METADATA_PIECE_SIZE};

use crate::disk::open_files::OpenFiles;
use crate::error::{EngineError, TorrentError};
use crate::seams::PrivacyProfile;
use crate::torrent::completion::{CompletionIo, on_piece_completed, update_file_path};
use crate::torrent::magnet_dl::{MagnetDownload, get_metadata_piece, metadata_piece};
use crate::torrent::state::TorrentEntry;
use crate::torrent::storage_loc::{find_file, rename_path};
use crate::torrent::torrent_core_tests::{TempDir, TestResult, meta};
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
