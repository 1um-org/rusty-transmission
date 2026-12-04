//! Shared engine fixtures for the timing-hardening transfer tests.

use std::error::Error;
use std::fs;
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

use tr_codec::crypto::sha1_digest;
use tr_codec::json::{Value, parse};
use tr_codec::metainfo::{AnnounceList, MakemetaInput, makemeta};
use tr_engine::{
    Engine, EngineConfig, EngineHandle, EngineSeams, EnvMode, PrivacyProfile, StorageRoots,
    TorrentGetFormat, TorrentGetIds, TorrentGetReq, acquire_config_lock,
};

pub type TestResult<T = ()> = Result<T, Box<dyn Error>>;

pub struct Env {
    pub root: PathBuf,
    pub config: PathBuf,
    pub download: PathBuf,
}

impl Env {
    pub fn new(label: &str) -> TestResult<Self> {
        let stamp = SystemTime::now().duration_since(UNIX_EPOCH)?.as_nanos();
        let name = format!("tr-timing-{label}-{}-{stamp}", std::process::id());
        let root = std::env::temp_dir().canonicalize()?.join(name);
        let (config, download) = (root.join("config"), root.join("download"));
        fs::create_dir_all(&config)?;
        fs::create_dir(&download)?;
        Ok(Self {
            root,
            config,
            download,
        })
    }

    pub async fn start(&self, extra: &str) -> TestResult<Engine> {
        let env = EnvMode::Fixed(Default::default());
        let roots =
            StorageRoots::new(&self.download, None, None, &env)?.with_config_dir(&self.config)?;
        let port = std::net::TcpListener::bind("127.0.0.1:0")?
            .local_addr()?
            .port();
        let text = format!(
            r#"{{"download_dir":{:?},"peer_port":{port},"bind_address_ipv4":"127.0.0.1","bind_address_ipv6":"","utp_enabled":false,"dht_enabled":false,"lpd_enabled":false,"port_forwarding_enabled":false{extra}}}"#,
            self.download.to_string_lossy()
        );
        let cfg = EngineConfig {
            raw_settings: parse(text.as_bytes())?,
            config_dir: self.config.clone(),
            profile: PrivacyProfile::UpstreamCompat,
            roots,
            allow_scripts: false,
            hook_root: None,
            allow_private_fetch: true,
            allow_any_fetch_target: true,
            allowed_redirect_origins: Vec::new(),
        };
        let seams = EngineSeams {
            env,
            ..EngineSeams::default()
        };
        let lock = acquire_config_lock(&self.config)?;
        Ok(Engine::start(cfg, seams, lock).await?)
    }

    /// Writes `<root>/<name>.torrent` for the given payload files and returns its path.
    pub fn torrent(
        &self,
        name: &str,
        files: &[(&str, Vec<u8>)],
        piece: u32,
        announce: &[String],
        webseeds: &[String],
    ) -> TestResult<PathBuf> {
        let all: Vec<u8> = files.iter().flat_map(|(_, d)| d.clone()).collect();
        let hashes: Vec<[u8; 20]> = all.chunks(piece as usize).map(sha1_digest).collect();
        let sizes: Vec<(&str, u64)> = files.iter().map(|(p, d)| (*p, d.len() as u64)).collect();
        let tiers = AnnounceList::from_tiers(&[announce.to_vec()]);
        let bytes = makemeta(&MakemetaInput {
            name,
            files: &sizes,
            piece_size: piece,
            piece_hashes: &hashes,
            announce_list: (!announce.is_empty()).then_some(&tiers),
            webseeds,
            ..MakemetaInput::default()
        })?;
        let path = self.root.join(format!("{name}.torrent"));
        fs::write(&path, bytes)?;
        Ok(path)
    }

    pub fn write(&self, dir: &Path, rel: &str, data: &[u8]) -> TestResult {
        let target = dir.join(rel);
        if let Some(parent) = target.parent() {
            fs::create_dir_all(parent)?;
        }
        Ok(fs::write(target, data)?)
    }
}

impl Drop for Env {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.root);
    }
}

pub fn obj<const N: usize>(fields: [(&str, Value); N]) -> Value {
    Value::Object(fields.into_iter().map(|(k, v)| (k.to_owned(), v)).collect())
}

pub fn path_value(path: &Path) -> Value {
    path.to_string_lossy().as_ref().into()
}

pub fn pattern(len: usize, seed: u8) -> Vec<u8> {
    (0..len)
        .map(|i| (i as u8).wrapping_mul(31).wrapping_add(seed))
        .collect()
}

/// Adds the torrent file and returns its id.
pub async fn add(handle: &EngineHandle, extra: Vec<(&str, Value)>) -> TestResult<i64> {
    let args = Value::Object(extra.into_iter().map(|(k, v)| (k.to_owned(), v)).collect());
    let reply = handle.torrent_add(args).await?;
    reply
        .pointer("/torrent-added/id")
        .or_else(|| reply.pointer("/torrent_added/id"))
        .or_else(|| reply.pointer("/torrent-duplicate/id"))
        .and_then(Value::as_i64)
        .ok_or_else(|| format!("no torrent id in {reply}").into())
}

/// Reads one field of the first torrent.
pub async fn field(handle: &EngineHandle, name: &str) -> TestResult<Value> {
    let req = TorrentGetReq {
        ids: TorrentGetIds::All,
        fields: vec![name.to_owned()],
        format: TorrentGetFormat::Object,
    };
    let rows = handle.torrent_get(req).await?.torrents;
    rows.as_array()
        .and_then(|rows| rows.first())
        .and_then(|row| row.get(name))
        .cloned()
        .ok_or_else(|| format!("missing field {name}").into())
}

/// Polls `name` until `done` accepts it, or fails after `secs`.
pub async fn wait_field(
    handle: &EngineHandle,
    name: &str,
    secs: u64,
    done: impl Fn(&Value) -> bool,
) -> TestResult<Value> {
    let end = Instant::now() + Duration::from_secs(secs);
    loop {
        let value = field(handle, name).await?;
        if done(&value) {
            return Ok(value);
        }
        if Instant::now() >= end {
            return Err(format!("timed out on {name}: {value}").into());
        }
        tokio::time::sleep(Duration::from_millis(25)).await;
    }
}

pub async fn shutdown(engine: Engine) {
    let _ = engine.close(Duration::from_secs(10)).await;
}
