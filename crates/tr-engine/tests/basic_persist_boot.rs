#![forbid(unsafe_code)]
//! Persistence/boot regressions: unflushed blocks never seed, bandwidth survives restart,
//! stale files are caught, and unreadable, oversize or mismatched state is survived.

use std::error::Error;
use std::fs;
use std::os::unix::fs::PermissionsExt;
use std::path::{Path, PathBuf};
use std::time::{Duration, SystemTime, UNIX_EPOCH};

use tr_codec::bitfield::Bitfield;
use tr_codec::crypto::sha1_digest;
use tr_codec::json::{Value, parse};
use tr_codec::metainfo::{MakemetaInput, TorrentMetainfo, makemeta, parse_torrent};
use tr_codec::resume::{self, ResumeData, SpeedLimitResume};
use tr_codec::{InfoHash, Style};
use tr_engine::bandwidth::TorrentKey;
use tr_engine::session::init::StartupState;
use tr_engine::torrent::TorrentState;
use tr_engine::{
    Engine, EngineConfig, EngineSeams, EnvMode, PrivacyProfile, StorageRoots,
    TorrentGetFormat, TorrentGetIds, TorrentGetReq, acquire_config_lock,
};

type TestResult<T = ()> = Result<T, Box<dyn Error>>;
const PIECE: u32 = 32 * 1024;

struct Fixture {
    root: PathBuf,
    config: PathBuf,
    download: PathBuf,
}

impl Fixture {
    fn new(label: &str) -> TestResult<Self> {
        let stamp = SystemTime::now().duration_since(UNIX_EPOCH)?.as_nanos();
        let root = std::env::temp_dir()
            .canonicalize()?
            .join(format!("tr-persist-{label}-{}-{stamp}", std::process::id()));
        let (config, download) = (root.join("config"), root.join("download"));
        fs::create_dir_all(&config)?;
        fs::create_dir_all(&download)?;
        Ok(Self { root, config, download })
    }

    fn config(&self, dht: bool, extra: &str) -> TestResult<EngineConfig> {
        let env = EnvMode::Fixed(Default::default());
        let roots = StorageRoots::new(&self.download, None, None, &env)?
            .with_config_dir(&self.config)?;
        let sep = if extra.is_empty() { "" } else { "," };
        let text = format!(
            r#"{{"download_dir":{:?},"peer_port":0,"dht_enabled":{dht},"lpd_enabled":false,"port_forwarding_enabled":false{sep}{extra}}}"#,
            self.download.to_string_lossy()
        );
        Ok(EngineConfig {
            raw_settings: parse(text.as_bytes())?,
            config_dir: self.config.clone(),
            profile: PrivacyProfile::UpstreamCompat,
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
        let _ = fs::remove_dir_all(&self.root);
    }
}

fn seams() -> EngineSeams {
    let env = EnvMode::Fixed(Default::default());
    EngineSeams { env, ..EngineSeams::default() }
}

struct Built {
    bytes: Vec<u8>,
    hash: InfoHash,
    meta: TorrentMetainfo,
    data: Vec<Vec<u8>>,
}

fn build(name: &str, files: &[(&str, Vec<u8>)]) -> TestResult<Built> {
    let all: Vec<u8> = files.iter().flat_map(|(_, d)| d.clone()).collect();
    let hashes: Vec<[u8; 20]> = all.chunks(PIECE as usize).map(sha1_digest).collect();
    let sizes: Vec<(&str, u64)> = files.iter().map(|(p, d)| (*p, d.len() as u64)).collect();
    let bytes = makemeta(&MakemetaInput {
        name,
        files: &sizes,
        piece_size: PIECE,
        piece_hashes: &hashes,
        ..MakemetaInput::default()
    })?;
    let meta = parse_torrent(&bytes)?;
    let hash = meta.info_hash.ok_or("missing info hash")?;
    let data = files.iter().map(|(_, d)| d.clone()).collect();
    Ok(Built { bytes, hash, meta, data })
}

impl Built {
    fn store(&self, fx: &Fixture) -> TestResult {
        let dir = fx.config.join("torrents");
        fs::create_dir_all(&dir)?;
        fs::write(dir.join(format!("{}.torrent", self.hash.to_hex())), &self.bytes)?;
        Ok(())
    }

    fn resume_path(&self, fx: &Fixture) -> PathBuf {
        fx.config.join("resume").join(format!("{}.resume", self.hash.to_hex()))
    }

    fn write_payload(&self, fx: &Fixture) -> TestResult {
        for (file, data) in self.meta.files.iter().zip(&self.data) {
            let target = fx.download.join(&file.path);
            if let Some(parent) = target.parent() {
                fs::create_dir_all(parent)?;
            }
            fs::write(target, data)?;
        }
        Ok(())
    }

    fn write_resume(&self, fx: &Fixture, data: &ResumeData) -> TestResult<Vec<u8>> {
        fs::create_dir_all(fx.config.join("resume"))?;
        let bytes = resume::encode(data, Style::Tr5);
        fs::write(self.resume_path(fx), &bytes)?;
        Ok(bytes)
    }
}

fn pattern(len: usize, seed: u8) -> Vec<u8> {
    (0..len).map(|i| (i as u8).wrapping_mul(31).wrapping_add(seed)).collect()
}

fn bits(count: usize, set: &[usize]) -> Bitfield {
    let mut bitfield = Bitfield::new(count);
    set.iter().for_each(|&i| bitfield.set(i, true));
    bitfield
}

fn mtime(path: &Path) -> TestResult<i64> {
    let secs = fs::metadata(path)?.modified()?.duration_since(UNIX_EPOCH)?.as_secs();
    Ok(i64::try_from(secs)?)
}

fn boot(cfg: &EngineConfig) -> TestResult<StartupState> {
    let seams = seams();
    let mut state = StartupState::load(cfg, &seams)?;
    let _ = state.load_torrents(cfg, &seams, false)?;
    Ok(state)
}

#[test]
fn resume_claiming_unflushed_blocks_boots_them_as_missing() -> TestResult {
    let fx = Fixture::new("unflushed")?;
    let files = [("a.bin", pattern(PIECE as usize, 2)), ("b.bin", pattern(PIECE as usize, 6))];
    let built = build("pack", &files)?;
    built.store(&fx)?;
    let resume = ResumeData {
        pieces: Some(bits(2, &[0, 1])),
        blocks: Some(bits(4, &[0, 1, 2, 3])),
        ..ResumeData::default()
    };
    built.write_resume(&fx, &resume)?;
    let state = boot(&fx.config(false, "")?)?;
    let id = state.torrents.id_by_hash(&built.hash).ok_or("dropped")?;
    let entry = state.torrents.torrents.get(&id).ok_or("missing entry")?;
    assert!(!entry.torrent.checked_pieces.test(0) && !entry.torrent.checked_pieces.test(1));
    assert_eq!(entry.torrent.completed_blocks.count(), 0, "unflushed blocks seeded");
    assert_eq!(entry.torrent.state, TorrentState::Verifying);
    Ok(())
}

#[tokio::test(flavor = "current_thread")]
async fn restored_torrent_reattaches_limits_group_and_priority() -> TestResult {
    let fx = Fixture::new("bandwidth")?;
    let built = build("solo", &[("solo.bin", pattern(PIECE as usize, 4))])?;
    built.store(&fx)?;
    let groups = br#"{"slow":{"download_limit":50,"download_limited":true}}"#;
    fs::write(fx.config.join("bandwidth-groups.json"), groups)?;
    let resume = ResumeData {
        speed_limit_down: Some(SpeedLimitResume {
            speed_bps: Some(64_000),
            use_speed_limit: Some(true),
            use_global_speed_limit: Some(false),
        }),
        group: Some("slow".into()),
        bandwidth_priority: Some(1),
        ..ResumeData::default()
    };
    built.write_resume(&fx, &resume)?;
    let cfg = fx.config(false, "")?;
    let state = boot(&cfg)?;
    let id = state.torrents.id_by_hash(&built.hash).ok_or("dropped")?;
    let attached = state
        .bandwidth
        .torrent(TorrentKey::from(id))
        .ok_or("torrent not attached to bandwidth tree")?;
    assert_eq!(attached.group.as_deref(), Some("slow"));
    assert_eq!(attached.limits.download, Some(64_000));
    let engine = Engine::start(cfg, seams(), acquire_config_lock(&fx.config)?).await?;
    let handle = engine.handle();
    assert_eq!(handle.load_torrents(false).await?, 1);
    let fields = ["group", "download_limit", "download_limited", "bandwidth_priority"];
    let req = TorrentGetReq {
        ids: TorrentGetIds::All,
        fields: fields.iter().map(|f| (*f).into()).collect(),
        format: TorrentGetFormat::Object,
    };
    let rows = handle.torrent_get(req).await?.torrents;
    let view = rows.as_array().and_then(|r| r.first()).cloned().unwrap_or_default();
    assert_eq!(view.get("group").and_then(Value::as_str), Some("slow"));
    assert_eq!(view.get("download_limit").and_then(Value::as_u64), Some(64));
    assert_eq!(view.get("download_limited").and_then(Value::as_bool), Some(true));
    assert_eq!(view.get("bandwidth_priority").and_then(Value::as_i64), Some(1));
    assert!(!engine.close(Duration::from_secs(8)).await.0.timed_out);
    Ok(())
}

#[test]
fn file_truncated_or_touched_while_stopped_is_reverified_at_boot() -> TestResult {
    let fx = Fixture::new("stale")?;
    let a = pattern(PIECE as usize, 2);
    let built = build("pack", &[("a.bin", a.clone()), ("b.bin", pattern(PIECE as usize, 6))])?;
    built.store(&fx)?;
    built.write_payload(&fx)?;
    let (pa, pb) = (fx.download.join("pack/a.bin"), fx.download.join("pack/b.bin"));
    let (ma, mb) = (mtime(&pa)?, mtime(&pb)?);
    let resume = ResumeData {
        pieces: Some(bits(2, &[0, 1])),
        blocks: Some(bits(4, &[0, 1, 2, 3])),
        mtimes: vec![ma, mb],
        ..ResumeData::default()
    };
    built.write_resume(&fx, &resume)?;
    fs::write(&pa, a.get(..a.len() / 2).unwrap_or_default())?;
    let later = UNIX_EPOCH + Duration::from_secs(u64::try_from(mb + 100)?);
    fs::OpenOptions::new().write(true).open(&pb)?.set_modified(later)?;
    let state = boot(&fx.config(false, "")?)?;
    let id = state.torrents.id_by_hash(&built.hash).ok_or("dropped")?;
    let entry = state.torrents.torrents.get(&id).ok_or("missing entry")?;
    assert!(!entry.torrent.checked_pieces.test(0), "truncated file kept piece 0");
    assert!(!entry.torrent.checked_pieces.test(1), "touched file kept piece 1");
    assert_eq!(entry.torrent.state, TorrentState::Verifying);
    Ok(())
}

#[tokio::test(flavor = "current_thread")]
async fn unreadable_resume_is_never_overwritten_with_blank() -> TestResult {
    let fx = Fixture::new("unreadable")?;
    let built = build("solo", &[("solo.bin", pattern(PIECE as usize * 2, 8))])?;
    built.store(&fx)?;
    let resume = ResumeData { blocks: Some(bits(4, &[0, 1])), ..ResumeData::default() };
    let original = built.write_resume(&fx, &resume)?;
    let path = built.resume_path(&fx);
    let mode = |bits| fs::set_permissions(&path, fs::Permissions::from_mode(bits));
    mode(0o000)?;
    let engine = Engine::start(fx.config(false, "")?, seams(), acquire_config_lock(&fx.config)?).await?;
    assert_eq!(engine.handle().load_torrents(false).await?, 1);
    let (report, _lock) = engine.close(Duration::from_secs(8)).await;
    mode(0o644)?;
    assert!(!report.timed_out);
    assert_eq!(fs::read(&path)?, original, "blank snapshot replaced unreadable resume");
    Ok(())
}

#[tokio::test(flavor = "current_thread")]
async fn oversize_dht_state_does_not_abort_boot() -> TestResult {
    let fx = Fixture::new("dht")?;
    build("solo", &[("solo.bin", pattern(PIECE as usize, 1))])?.store(&fx)?;
    fs::write(fx.config.join("dht.dat"), vec![b'd'; 40_000])?;
    let engine = Engine::start(fx.config(true, "")?, seams(), acquire_config_lock(&fx.config)?).await?;
    assert_eq!(engine.handle().load_torrents(false).await?, 1);
    assert!(!engine.close(Duration::from_secs(8)).await.0.timed_out);
    Ok(())
}

#[test]
fn mismatched_resume_bitfield_falls_back_to_cold_verify() -> TestResult {
    let fx = Fixture::new("mismatch")?;
    let built = build("solo", &[("solo.bin", pattern(PIECE as usize * 2, 9))])?;
    built.store(&fx)?;
    let resume = ResumeData {
        blocks: Some(bits(999, &[0, 1, 2])),
        pieces: Some(bits(999, &[0])),
        ..ResumeData::default()
    };
    built.write_resume(&fx, &resume)?;
    let state = boot(&fx.config(false, "")?)?;
    let id = state.torrents.id_by_hash(&built.hash).ok_or("dropped")?;
    let entry = state.torrents.torrents.get(&id).ok_or("missing entry")?;
    assert_eq!(entry.torrent.state, TorrentState::Verifying);
    assert_eq!(entry.torrent.completed_blocks.count(), 0);
    assert!(entry.flags.local_error.is_none());
    Ok(())
}
