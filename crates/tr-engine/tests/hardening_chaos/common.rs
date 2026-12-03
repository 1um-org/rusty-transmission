//! Shared fixtures for the hardening chaos suite.

use std::error::Error;
use std::fs;
use std::path::PathBuf;
use std::time::{SystemTime, UNIX_EPOCH};

use tr_codec::InfoHash;
use tr_codec::crypto::sha1_digest;
use tr_codec::json::{Value, parse};
use tr_codec::metainfo::{MakemetaInput, TorrentMetainfo, makemeta, parse_torrent};
use tr_engine::{EngineConfig, EnvMode, PrivacyProfile, StorageRoots};

pub type TestResult<T = ()> = Result<T, Box<dyn Error>>;
pub const COMPAT: PrivacyProfile = PrivacyProfile::UpstreamCompat;

pub struct Fixture {
    pub root: PathBuf,
    pub config: PathBuf,
    pub download: PathBuf,
}

impl Fixture {
    pub fn new(label: &str) -> TestResult<Self> {
        let stamp = SystemTime::now().duration_since(UNIX_EPOCH)?.as_nanos();
        let name = format!("tr-chaos-{label}-{}-{stamp}", std::process::id());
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

    /// Engine config whose raw settings are the defaults plus `extra` JSON members.
    pub fn config(&self, extra: &str) -> TestResult<EngineConfig> {
        let env = EnvMode::Fixed(Default::default());
        let roots =
            StorageRoots::new(&self.download, None, None, &env)?.with_config_dir(&self.config)?;
        let sep = if extra.is_empty() { "" } else { "," };
        let text = format!(
            r#"{{"download_dir":{:?},"peer_port":0,"dht_enabled":false,"lpd_enabled":false,"port_forwarding_enabled":false{sep}{extra}}}"#,
            self.download.to_string_lossy()
        );
        let raw_settings: Value = parse(text.as_bytes())?;
        Ok(EngineConfig {
            raw_settings,
            config_dir: self.config.clone(),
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
        let _ = fs::remove_dir_all(&self.root);
    }
}

/// A torrent whose payload is known, with its `.torrent` bytes and parsed metainfo.
pub struct Built {
    pub bytes: Vec<u8>,
    pub hash: InfoHash,
    pub meta: TorrentMetainfo,
    pub files: Vec<(String, Vec<u8>)>,
}

/// Deterministic, non-repeating-looking payload bytes.
pub fn pattern(len: usize, seed: u8) -> Vec<u8> {
    (0..len)
        .map(|i| (i as u8).wrapping_mul(31).wrapping_add(seed))
        .collect()
}

pub fn build(name: &str, files: &[(&str, Vec<u8>)], piece_size: u32) -> TestResult<Built> {
    let all: Vec<u8> = files.iter().flat_map(|(_, data)| data.clone()).collect();
    let hashes: Vec<[u8; 20]> = all.chunks(piece_size as usize).map(sha1_digest).collect();
    let sizes: Vec<(&str, u64)> = files
        .iter()
        .map(|(path, data)| (*path, data.len() as u64))
        .collect();
    let bytes = makemeta(&MakemetaInput {
        name,
        files: &sizes,
        piece_size,
        piece_hashes: &hashes,
        ..MakemetaInput::default()
    })?;
    let meta = parse_torrent(&bytes)?;
    let hash = meta.info_hash.ok_or("missing info hash")?;
    Ok(Built {
        bytes,
        hash,
        meta,
        files: files
            .iter()
            .map(|(path, data)| ((*path).to_owned(), data.clone()))
            .collect(),
    })
}

impl Built {
    /// Saves `<hash>.torrent` in the fixture's config directory.
    pub fn store(&self, fixture: &Fixture) -> TestResult {
        let dir = fixture.config.join("torrents");
        fs::create_dir_all(&dir)?;
        fs::write(
            dir.join(format!("{}.torrent", self.hash.to_hex())),
            &self.bytes,
        )?;
        Ok(())
    }

    pub fn resume_path(&self, fixture: &Fixture) -> PathBuf {
        let dir = fixture.config.join("resume");
        dir.join(format!("{}.resume", self.hash.to_hex()))
    }

    /// Writes every payload file where the torrent layout expects it (`<download>/<file.path>`).
    pub fn write_payload(&self, fixture: &Fixture, suffix: &str) -> TestResult {
        for (file, (_, data)) in self.meta.files.iter().zip(&self.files) {
            let target = fixture.download.join(format!("{}{suffix}", file.path));
            if let Some(parent) = target.parent() {
                fs::create_dir_all(parent)?;
            }
            fs::write(target, data)?;
        }
        Ok(())
    }
}
