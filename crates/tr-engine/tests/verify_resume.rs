#![forbid(unsafe_code)]

use std::error::Error;
use std::fs;
use std::io;
use std::path::{Path, PathBuf};
use std::time::{SystemTime, UNIX_EPOCH};

use tr_codec::crypto::sha1_digest;
use tr_codec::metainfo::{MakemetaInput, TorrentMetainfo, makemeta, parse_torrent};
use tr_engine::disk::{ConfinedDir, open_files::OpenFiles};
use tr_engine::session::on_io::{DiskAction, DiskCompletion, VerifyResult, on_disk_complete};
use tr_engine::torrent::TorrentState;
use tr_engine::torrent::completion::{CompletionIo, on_piece_completed};
use tr_engine::torrent::lifecycle::{AddTorrentParams, TorrentLifecycle};
use tr_engine::torrent::verify::{VERIFY_CHUNK_SIZE, VerifyCursor, VerifyStep, VerifyTarget};
use tr_engine::{EngineConfig, EnvMode, PrivacyProfile, StorageRoots};

#[path = "verify_resume/legacy.rs"]
mod legacy;

type TestResult<T = ()> = Result<T, Box<dyn Error>>;
const COMPAT: PrivacyProfile = PrivacyProfile::UpstreamCompat;

struct Fixture(PathBuf);

impl Fixture {
    fn new(label: &str) -> TestResult<Self> {
        let stamp = SystemTime::now().duration_since(UNIX_EPOCH)?.as_nanos();
        let root = std::env::temp_dir()
            .canonicalize()?
            .join(format!("tr-verify-{label}-{}-{stamp}", std::process::id()));
        fs::create_dir(&root)?;
        Ok(Self(root))
    }

    fn config(&self) -> TestResult<EngineConfig> {
        let config_dir = self.0.join("config");
        let download = self.0.join("download");
        fs::create_dir(&config_dir)?;
        fs::create_dir(&download)?;
        let env = EnvMode::Fixed(Default::default());
        let roots = StorageRoots::new(&download, None, None, &env)?;
        let settings = [("download_dir", download.to_string_lossy().as_ref().into())];
        Ok(EngineConfig {
            raw_settings: tr_codec::json::Value::Object(
                settings
                    .into_iter()
                    .map(|(key, val)| (key.to_owned(), val))
                    .collect(),
            ),
            config_dir,
            profile: COMPAT,
            roots,
            allow_scripts: false,
            hook_root: None,
            allow_private_fetch: false,
            allow_any_fetch_target: false,
            allowed_redirect_origins: Vec::new(),
        })
    }
}

impl Drop for Fixture {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

fn add(
    lifecycle: &mut TorrentLifecycle,
    meta: TorrentMetainfo,
    base: &Path,
) -> TestResult<tr_engine::torrent::TorrentId> {
    let hash = meta
        .info_hash
        .ok_or_else(|| io::Error::other("missing hash"))?;
    Ok(lifecycle.add(AddTorrentParams {
        info_hash: hash,
        metainfo: Some(meta),
        resume_bytes: None,
        is_new_torrent: false,
        ctor_paused: Some(true),
        download_dir: base.to_string_lossy().into_owned(),
        incomplete_dir: None,
        now_unix: 1,
        has_local_data_override: None,
    })?)
}

#[test]
fn verify_streams_large_pieces_across_files_and_rejects_superseded_results() -> TestResult {
    let fixture = Fixture::new("chunked")?;
    let split = 300 * 1024;
    let piece_size = 512 * 1024;
    let first = vec![b'A'; split];
    let tail = vec![b'Z'; 73];
    let mut second = vec![b'B'; piece_size - split];
    let mut piece_zero = first.clone();
    piece_zero.extend_from_slice(&second);
    second.extend_from_slice(&tail);
    let bytes = makemeta(&MakemetaInput {
        name: "bundle",
        files: &[("a", first.len() as u64), ("b", second.len() as u64)],
        piece_size: piece_size as u32,
        piece_hashes: &[sha1_digest(&piece_zero), sha1_digest(&tail)],
        ..MakemetaInput::default()
    })?;
    let meta = parse_torrent(&bytes)?;
    fs::create_dir(fixture.0.join("bundle"))?;
    let paths: Vec<_> = meta
        .files
        .iter()
        .map(|file| PathBuf::from(format!("{}.part", file.path)))
        .collect();
    let [part_a, part_b] = paths.as_slice() else {
        return Err(io::Error::other("expected two file paths").into());
    };
    fs::write(fixture.0.join(part_a), &first)?;
    fs::write(fixture.0.join(part_b), &second)?;
    let mut lifecycle = TorrentLifecycle::default();
    let id = add(&mut lifecycle, meta.clone(), &fixture.0)?;
    let stale = lifecycle.request_verify(id, 2)?;
    lifecycle.stop(id, 3, true)?;
    let generation = lifecycle.request_verify(id, 4)?;
    assert!(generation > stale);
    let torrent = &lifecycle
        .torrents
        .get(&id)
        .ok_or_else(|| io::Error::other("missing torrent"))?
        .torrent;
    let root = ConfinedDir::open_root(&fixture.0, COMPAT)?;
    let target = VerifyTarget {
        torrent_id: id,
        verify_gen: generation,
        root: root.try_clone()?,
        profile: COMPAT,
        file_paths: paths.clone(),
        blocks: torrent.blocks,
        file_pieces: torrent
            .file_pieces
            .clone()
            .ok_or_else(|| io::Error::other("missing file map"))?,
        piece_hashes: meta.pieces,
    };
    assert_eq!(VERIFY_CHUNK_SIZE, 256 * 1024);
    let mut chunk = vec![0; VERIFY_CHUNK_SIZE];
    let mut disk = OpenFiles::new();
    let mut cursor = VerifyCursor::new();
    assert_eq!(
        cursor.step_chunk(&target, &mut disk, &mut chunk),
        VerifyStep::Chunk(0)
    );
    assert_eq!(
        cursor.step_chunk(&target, &mut disk, &mut chunk),
        VerifyStep::Chunk(0)
    );
    assert_eq!(
        cursor.step_chunk(&target, &mut disk, &mut chunk),
        VerifyStep::Piece(0, true, false)
    );
    assert_eq!(
        cursor.step_chunk(&target, &mut disk, &mut chunk),
        VerifyStep::Piece(1, true, true)
    );
    let stale_piece = VerifyResult::Piece {
        piece: 0,
        passed: true,
    };
    for result in [stale_piece, VerifyResult::Finished] {
        assert!(matches!(
            on_disk_complete(
                &mut lifecycle,
                &mut disk,
                id,
                DiskCompletion::Verify(stale, result),
                5
            )?,
            DiskAction::Stale
        ));
    }
    let entry = lifecycle
        .torrents
        .get_mut(&id)
        .ok_or_else(|| io::Error::other("missing entry"))?;
    assert!(!entry.torrent.checked_pieces.test(0));
    assert_eq!(entry.torrent.state, TorrentState::Verifying);
    let completed = on_piece_completed(
        entry,
        0,
        &mut disk,
        CompletionIo {
            root: &root,
            profile: COMPAT,
            rename_partial_files: true,
            now: 6,
        },
        || {
            assert!(fixture.0.join(part_a).is_file());
            assert!(!fixture.0.join("bundle/a").exists());
            Ok(())
        },
    )?;
    assert_eq!(completed.completed_files, [0]);
    assert!(!fixture.0.join(part_a).exists());
    assert!(fixture.0.join(part_b).is_file());
    assert_eq!(fs::read(fixture.0.join("bundle/a"))?, first);
    let result = VerifyResult::Piece {
        piece: 1,
        passed: true,
    };
    assert!(matches!(
        on_disk_complete(
            &mut lifecycle,
            &mut disk,
            id,
            DiskCompletion::Verify(generation, result),
            7
        )?,
        DiskAction::VerifyApplied(_)
    ));
    assert!(matches!(
        on_disk_complete(
            &mut lifecycle,
            &mut disk,
            id,
            DiskCompletion::Verify(generation, VerifyResult::Finished),
            8
        )?,
        DiskAction::VerifyApplied(_)
    ));
    let entry = lifecycle
        .torrents
        .get(&id)
        .ok_or_else(|| io::Error::other("missing entry"))?;
    assert!(entry.torrent.checked_pieces.has_all());
    assert_eq!(entry.torrent.state, TorrentState::Stopped);
    Ok(())
}
