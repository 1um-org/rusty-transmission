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

    let (_, checked, any_found) = open_layout_checked(layout_spec(&entry)?, profile)?;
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

#[tokio::test(flavor = "current_thread")]
async fn verify_completion_move_replaces_stale_download_dir_file()
-> Result<(), Box<dyn std::error::Error>> {
    use std::time::Duration;
    use tr_codec::crypto::sha1_digest;
    use tr_codec::metainfo::{MakemetaInput, makemeta, parse_torrent};
    use tr_codec::resume::{ResumeData, encode, resume_filename};
    use tr_codec::{Style, json::Value};

    use crate::disk::lock::acquire_config_lock;
    use crate::seams::{EngineSeams, EnvMode, StorageRoots};
    use crate::session::{Engine, EngineConfig, TorrentAction};
    use crate::view::{TorrentGetFormat, TorrentGetIds, TorrentGetReq};

    let nanos = SystemTime::now().duration_since(UNIX_EPOCH)?.as_nanos();
    let root = std::env::temp_dir()
        .canonicalize()?
        .join(format!("tr-vermove-{}-{nanos}", std::process::id()));
    let (cfg_dir, dl, inc) = (root.join("cfg"), root.join("dl"), root.join("inc"));
    for d in [&cfg_dir, &dl, &inc] {
        std::fs::create_dir_all(d)?;
    }
    std::fs::create_dir_all(cfg_dir.join("torrents"))?;
    std::fs::create_dir_all(cfg_dir.join("resume"))?;
    let _tmp = TempDir(root.clone());

    let (valid, stale) = (vec![0x42u8; 16_384], vec![0x99u8; 16_384]);
    let hashes = [sha1_digest(&valid)];
    let meta_bytes = makemeta(&MakemetaInput {
        name: "f0",
        files: &[("f0", 16_384)],
        piece_size: 16_384,
        piece_hashes: &hashes,
        ..Default::default()
    })?;
    let hash = parse_torrent(&meta_bytes)?.info_hash.ok_or("hash")?;
    std::fs::write(
        cfg_dir.join(format!("torrents/{}.torrent", hash.to_hex())),
        &meta_bytes,
    )?;
    let resume_path = cfg_dir.join("resume").join(resume_filename(&hash));
    let resume = ResumeData {
        paused: Some(true),
        download_dir: Some(dl.to_string_lossy().into_owned()),
        incomplete_dir: Some(inc.to_string_lossy().into_owned()),
        ..Default::default()
    };
    std::fs::write(&resume_path, encode(&resume, Style::Tr5))?;
    std::fs::write(dl.join("f0"), &stale)?;
    std::fs::write(inc.join("f0"), &valid)?;

    let env = EnvMode::Fixed(Default::default());
    let raw_json = format!(
        r#"{{"download_dir":{:?},"incomplete_dir":{:?},"incomplete_dir_enabled":true,"peer_port":0,"dht_enabled":false,"lpd_enabled":false,"port_forwarding_enabled":false}}"#,
        dl.to_string_lossy(),
        inc.to_string_lossy(),
    );
    let cfg = EngineConfig {
        raw_settings: tr_codec::json::parse(raw_json.as_bytes())?,
        config_dir: cfg_dir.clone(),
        profile: PrivacyProfile::UpstreamCompat,
        roots: StorageRoots::new(&root, None, None, &env)?.with_config_dir(&cfg_dir)?,
        allow_scripts: false,
        hook_root: None,
        allow_private_fetch: false,
        allow_any_fetch_target: false,
        allowed_redirect_origins: Vec::new(),
    };
    let seams = EngineSeams {
        env,
        ..EngineSeams::default()
    };
    let engine = Engine::start(cfg, seams, acquire_config_lock(&cfg_dir)?).await?;
    let handle = engine.handle();
    assert_eq!(handle.load_torrents(false).await?, 1);
    handle
        .torrent_action(TorrentGetIds::All, TorrentAction::Verify)
        .await?;
    let mut moved = false;
    for _ in 0..200 {
        let rows = handle
            .torrent_get(TorrentGetReq {
                ids: TorrentGetIds::All,
                fields: vec![
                    "status".into(),
                    "percent_done".into(),
                    "error_string".into(),
                ],
                format: TorrentGetFormat::Object,
            })
            .await?
            .torrents;
        let v = rows.as_array().and_then(|r| r.first()).ok_or("row")?;
        let st = v.get("status").and_then(Value::as_u64);
        let pct = v.get("percent_done").and_then(Value::as_f64).unwrap_or(0.0);
        let err = v.get("error_string").and_then(Value::as_str).unwrap_or("");
        if st == Some(0) && (pct - 1.0).abs() < f64::EPSILON && !inc.join("f0").exists() {
            assert_eq!(err, "");
            moved = true;
            break;
        }
        tokio::time::sleep(Duration::from_millis(25)).await;
    }
    assert!(
        moved,
        "verified file in incomplete_dir was not moved to download_dir"
    );
    assert!(!engine.close(Duration::from_secs(8)).await.0.timed_out);
    assert_eq!(std::fs::read(dl.join("f0"))?, valid);
    assert!(!inc.join("f0").exists());
    let saved = tr_codec::resume::decode(&std::fs::read(&resume_path)?, None)?;
    assert!(saved.incomplete_dir.is_none());
    Ok(())
}
