//! Regressions for AGY-09 (`stage` `.tmp` unlink), AGY-NOTE-3 (tracker node budget),
//! and AGY-04 (bandwidth group caps, atomic `torrent_set`, shutdown prune, legacy load).

use std::fs::{self, File};
use std::path::{Path, PathBuf};
use std::time::{Duration, SystemTime, UNIX_EPOCH};
use std::{io, process::Command};

use tr_codec::CodecError;
use tr_codec::bencode::MAX_NODES_NETWORK;
use tr_codec::crypto::sha1_digest;
use tr_codec::json::state_files::parse_bandwidth_groups;
use tr_codec::json::{Map, Value};
use tr_codec::metainfo::{MakemetaInput, makemeta};
use tr_engine::bandwidth::{BandwidthTree, MAX_BANDWIDTH_GROUPS, MAX_GROUP_NAME_BYTES};
use tr_engine::discovery::tracker_http::{parse_announce, parse_scrape};
use tr_engine::session::init::StartupState;
use tr_engine::{
    ClockMode, Engine, EngineConfig, EngineError, EngineHandle, EngineSeams, EnvMode, ManualClock,
    PrivacyProfile, RngMode, StorageRoots, TorrentError, TorrentGetFormat, TorrentGetIds,
    TorrentGetReq, acquire_config_lock, write_settings_atomic,
};

type Res<T = ()> = Result<T, Box<dyn std::error::Error>>;
const STAGE_CHILD_ENV: &str = "TR_MEMLEAK_STAGE_CHILD_DIR";

struct TempFixture(PathBuf);

impl TempFixture {
    fn new(label: &str) -> Res<Self> {
        let base = std::env::temp_dir().canonicalize()?;
        let ns = SystemTime::now().duration_since(UNIX_EPOCH)?.as_nanos();
        let pid = std::process::id();
        let mut n = 0u64;
        let root = loop {
            let p = base.join(format!("tr-ml-{label}-{pid}-{ns}-{n}"));
            match fs::create_dir(&p) {
                Ok(()) => break p,
                Err(e) if e.kind() == io::ErrorKind::AlreadyExists => n += 1,
                Err(e) => return Err(e.into()),
            }
        };
        fs::create_dir(root.join("cfg"))?;
        fs::create_dir(root.join("dl"))?;
        Ok(Self(root))
    }

    fn cfg_dir(&self) -> PathBuf {
        self.0.join("cfg")
    }

    fn seams() -> EngineSeams {
        EngineSeams {
            env: EnvMode::Fixed(Default::default()),
            clock: ClockMode::Manual(ManualClock::new(200_000)),
            rng: RngMode::Seeded(7),
            ..EngineSeams::default()
        }
    }

    fn config(&self, seams: &EngineSeams) -> Res<EngineConfig> {
        let (cfg, dl) = (self.cfg_dir(), self.0.join("dl"));
        let roots = StorageRoots::new(&dl, None, None, &seams.env)?.with_config_dir(&cfg)?;
        let raw_settings = obj([
            ("download_dir", dl.to_string_lossy().into_owned().into()),
            ("dht_enabled", false.into()),
            ("lpd_enabled", false.into()),
            ("port_forwarding_enabled", false.into()),
            ("scrape_paused_torrents_enabled", false.into()),
            ("blocklist_url", "".into()),
        ]);
        Ok(EngineConfig {
            raw_settings,
            config_dir: cfg,
            profile: PrivacyProfile::UpstreamCompat,
            roots,
            allow_scripts: false,
            hook_root: None,
            allow_private_fetch: true,
            allow_any_fetch_target: false,
            allowed_redirect_origins: Vec::new(),
        })
    }

    async fn start_with_torrent(&self) -> Res<(Engine, u64)> {
        let seams = Self::seams();
        let cfg = self.config(&seams)?;
        let engine = Engine::start(cfg, seams, acquire_config_lock(&self.cfg_dir())?).await?;
        let path = self.0.join("dl").join("sample.torrent");
        let meta = MakemetaInput {
            name: "sample",
            files: &[("sample.bin", 8)],
            piece_size: 16_384,
            piece_hashes: &[sha1_digest(b"sample")],
            ..MakemetaInput::default()
        };
        fs::write(&path, makemeta(&meta)?)?;
        let file = path.to_string_lossy().into_owned();
        let add = obj([("filename", file.into()), ("paused", true.into())]);
        let added = engine.handle().torrent_add(add).await?;
        let id = added
            .pointer("/torrent_added/id")
            .and_then(Value::as_u64)
            .ok_or("missing torrent id")?;
        Ok((engine, id))
    }
}

impl Drop for TempFixture {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

fn obj<const N: usize>(entries: [(&str, Value); N]) -> Value {
    let mut map = Map::new();
    for (k, v) in entries {
        map.insert(k.to_owned(), v);
    }
    Value::Object(map)
}

fn assert_invalid(res: Result<Value, EngineError>, ctx: &str) -> Res {
    let err = res.err().ok_or(ctx)?;
    let ok = match &err {
        EngineError::Codec(CodecError::Invalid(_)) => true,
        EngineError::Io(e) => e
            .get_ref()
            .and_then(|inner| inner.downcast_ref::<TorrentError>())
            .is_some_and(|te| matches!(te, TorrentError::InvalidArgument(_))),
        _ => false,
    };
    assert!(ok, "{ctx}: expected invalid-arg error, got {err:?}");
    Ok(())
}

async fn gset(h: &EngineHandle, name: &str) -> Result<Value, EngineError> {
    h.group_set(obj([("name", name.into())])).await
}

async fn gset_down(h: &EngineHandle, name: &str, down: i64) -> Result<Value, EngineError> {
    let args = obj([
        ("name", name.into()),
        ("speed_limit_down", down.into()),
        ("speed_limit_down_enabled", true.into()),
    ]);
    h.group_set(args).await
}

async fn tset(h: &EngineHandle, id: u64, g: &str, up: Option<u64>) -> Result<Value, EngineError> {
    let mut map = Map::new();
    map.insert("ids".into(), id.into());
    map.insert("group".into(), g.into());
    if let Some(limit) = up {
        map.insert("upload_limit".into(), limit.into());
    }
    h.torrent_set(Value::Object(map)).await
}

async fn row_state(h: &EngineHandle) -> Res<(String, u64)> {
    let req = TorrentGetReq {
        ids: TorrentGetIds::All,
        fields: vec!["group".into(), "upload_limit".into()],
        format: TorrentGetFormat::Object,
    };
    let rows = h.torrent_get(req).await?.torrents;
    let r = rows.as_array().and_then(|a| a.first()).ok_or("no row")?;
    let g = r.get("group").and_then(Value::as_str).unwrap_or("");
    let up = r.get("upload_limit").and_then(Value::as_u64).unwrap_or(0);
    Ok((g.to_owned(), up))
}

#[test]
fn stage_unlinks_tmp_on_write_failure() -> Res {
    if let Some(dir) = std::env::var_os(STAGE_CHILD_ENV) {
        let path = Path::new(&dir);
        let lock = acquire_config_lock(path)?;
        let body = format!(r#"{{"pad":"{}"}}"#, "a".repeat(16_384));
        let p = PrivacyProfile::VpnStrict;
        let res = write_settings_atomic(path, &lock, p, body.as_bytes(), true);
        assert!(res.is_err(), "RLIMIT_FSIZE must fail write_all in stage()");
        return Ok(());
    }
    let fx = TempFixture::new("stage-tmp")?;
    let cmd = "ulimit -f 1 && trap '' XFSZ && exec \"$1\" --exact \"$2\" --test-threads=1";
    let out = Command::new("/bin/sh")
        .args(["-c", cmd, "_"])
        .arg(std::env::current_exe()?)
        .arg("memleak_disk_groups::stage_unlinks_tmp_on_write_failure")
        .env(STAGE_CHILD_ENV, fx.cfg_dir())
        .output()?;
    let stderr = String::from_utf8_lossy(&out.stderr);
    assert!(out.status.success(), "child failed: {stderr}");
    assert!(
        !fx.cfg_dir().join("settings.json.tmp").exists(),
        "leaked .tmp"
    );
    assert!(!fx.cfg_dir().join("settings.json").exists());
    Ok(())
}

#[test]
fn tracker_http_rejects_over_network_node_budget() -> Res {
    let mut payload = Vec::with_capacity(7 + (MAX_NODES_NETWORK + 1) * 3);
    payload.extend_from_slice(b"d1:kl");
    for _ in 0..=MAX_NODES_NETWORK {
        payload.extend_from_slice(b"i0e");
    }
    payload.extend_from_slice(b"ee");
    let max = MAX_NODES_NETWORK;
    let ann = parse_announce(&payload, false);
    assert_eq!(ann, Err(CodecError::TooLarge { max }));
    assert_eq!(parse_scrape(&payload), Err(CodecError::TooLarge { max }));
    Ok(())
}

#[tokio::test(flavor = "current_thread")]
async fn rpc_group_set_and_torrent_set_enforce_caps_atomically() -> Res {
    let fx = TempFixture::new("group-caps")?;
    let (engine, id) = fx.start_with_torrent().await?;
    let h = engine.handle();
    let over = "x".repeat(MAX_GROUP_NAME_BYTES + 1);
    let max_n = "m".repeat(MAX_GROUP_NAME_BYTES);

    assert_invalid(gset(&h, &over).await, "group_set >256")?;
    gset(&h, &max_n).await?;
    assert_invalid(tset(&h, id, &over, Some(555)).await, "torrent_set >256")?;
    let (g, up) = row_state(&h).await?;
    assert!(g.is_empty() && up != 555);

    for i in 1..MAX_BANDWIDTH_GROUPS {
        gset(&h, &format!("g{i:04}")).await?;
    }
    gset_down(&h, &max_n, 42).await?;
    assert_invalid(gset(&h, "overflow").await, "group_set >1024")?;

    tset(&h, id, &max_n, None).await?;
    assert_invalid(tset(&h, id, "overflow", Some(777)).await, "tset >1024")?;
    let (g, up) = row_state(&h).await?;
    assert!(g == max_n && up != 777);

    tset(&h, id, "", None).await?;
    assert!(row_state(&h).await?.0.is_empty());
    assert!(!engine.close(Duration::from_secs(2)).await.0.timed_out);
    Ok(())
}

#[tokio::test(flavor = "current_thread")]
async fn shutdown_prunes_unused_default_groups() -> Res {
    let fx = TempFixture::new("shutdown-prune")?;
    let (engine, id) = fx.start_with_torrent().await?;
    let h = engine.handle();
    gset(&h, "unused_default").await?;
    gset_down(&h, "kept_limited", 50).await?;
    tset(&h, id, "kept_used", None).await?;
    assert!(!engine.close(Duration::from_secs(2)).await.0.timed_out);
    let saved = parse_bandwidth_groups(&fs::read(fx.cfg_dir().join("bandwidth-groups.json"))?)?;
    assert!(!saved.contains_key("unused_default"));
    assert!(saved.contains_key("kept_limited") && saved.contains_key("kept_used"));
    Ok(())
}

#[test]
fn legacy_decode_groups_warns_and_skips_over_cap_entries() -> Res {
    let long_name = "l".repeat(MAX_GROUP_NAME_BYTES + 44);
    let mut map = Map::new();
    map.insert(long_name.clone(), obj([("download_limit", 10.into())]));
    for i in 0..(MAX_BANDWIDTH_GROUPS + 6) {
        map.insert(format!("g{i:04}"), obj([("download_limit", 5.into())]));
    }
    let bytes = tr_codec::json::encode_rpc(&Value::Object(map))?;
    let mut tree = BandwidthTree::default();
    tree.decode_groups(bytes.as_bytes())?;
    assert_eq!(tree.groups().len(), MAX_BANDWIDTH_GROUPS);
    assert!(tree.group(&long_name).is_none());
    let gs = tree.groups();
    assert!(gs.iter().all(|g| g.name().len() <= MAX_GROUP_NAME_BYTES));

    let fx = TempFixture::new("legacy-load")?;
    fs::write(fx.cfg_dir().join("bandwidth-groups.json"), bytes.as_bytes())?;
    let seams = TempFixture::seams();
    let state = StartupState::load(&fx.config(&seams)?, &seams)?;
    assert_eq!(state.bandwidth.groups().len(), MAX_BANDWIDTH_GROUPS);
    assert!(state.bandwidth.group(&long_name).is_none());
    Ok(())
}

#[test]
fn init_ignores_oversized_bandwidth_groups_file() -> Res {
    let fx = TempFixture::new("oversized-groups")?;
    File::create(fx.cfg_dir().join("bandwidth-groups.json"))?.set_len(32 * 1024 * 1024 + 1024)?;
    let seams = TempFixture::seams();
    let state = StartupState::load(&fx.config(&seams)?, &seams)?;
    assert!(state.bandwidth.groups().is_empty());
    Ok(())
}
