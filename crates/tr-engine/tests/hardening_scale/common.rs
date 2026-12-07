use std::path::PathBuf;
use std::time::{SystemTime, UNIX_EPOCH};
use std::{fs, io};

use tr_codec::InfoHash;
use tr_codec::crypto::sha1_digest;
use tr_codec::json::{Map, Value};
use tr_codec::metainfo::{MakemetaInput, TorrentFile, TorrentMetainfo, makemeta};
use tr_engine::torrent::state::TorrentEntry;
use tr_engine::torrent::{Torrent, TorrentId};
use tr_engine::{
    ClockMode, Engine, EngineConfig, EngineSeams, EnvMode, ManualClock, PrivacyProfile, RngMode,
    StorageRoots, acquire_config_lock,
};

pub type TestResult<T = ()> = Result<T, Box<dyn std::error::Error>>;

pub const TIB: u64 = 1 << 40;
pub const BLOCK: u64 = 16_384;
pub const PIECE: u32 = 1 << 24;
/// 10 TiB minus 100 bytes: forces a short final block and a short final piece.
pub const TEN_TIB: u64 = 10 * TIB - 100;
pub const FILE0: u64 = 4 * TIB;
pub const FILE1: u64 = 5 * TIB;

pub fn hash(n: u32) -> InfoHash {
    let mut bytes = [0u8; 20];
    let (head, _) = bytes.split_at_mut(4);
    head.copy_from_slice(&n.to_be_bytes());
    InfoHash::from_bytes(bytes)
}

pub fn ten_tib_meta(n: u32) -> TorrentMetainfo {
    let file = |name: &str, length: u64| TorrentFile {
        path: name.to_owned(),
        length,
        begin_piece: 0,
        end_piece: 0,
        is_pad: false,
    };
    TorrentMetainfo {
        info_hash: Some(hash(n)),
        name: "ten-tib".to_owned(),
        piece_size: PIECE,
        total_size: TEN_TIB,
        files: vec![
            file("a", FILE0),
            file("b", FILE1),
            file("c", TEN_TIB - FILE0 - FILE1),
        ],
        ..TorrentMetainfo::default()
    }
}

pub fn ten_tib_torrent() -> Result<Torrent, Box<dyn std::error::Error>> {
    Ok(Torrent::from_metainfo(TorrentId(1), ten_tib_meta(1))?)
}

pub fn ten_tib_entry() -> Result<TorrentEntry, Box<dyn std::error::Error>> {
    Ok(TorrentEntry::new(
        ten_tib_torrent()?,
        "/dl".to_owned(),
        None,
        1,
    ))
}

pub fn obj<const N: usize>(entries: [(&str, Value); N]) -> Value {
    let mut map = Map::new();
    for (k, v) in entries {
        map.insert(k.to_owned(), v);
    }
    Value::Object(map)
}

pub struct TempFixture(pub PathBuf);

impl TempFixture {
    pub fn new(label: &str) -> TestResult<Self> {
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

    pub fn cfg_dir(&self) -> PathBuf {
        self.0.join("cfg")
    }

    pub fn seams() -> EngineSeams {
        EngineSeams {
            env: EnvMode::Fixed(Default::default()),
            clock: ClockMode::Manual(ManualClock::new(200_000)),
            rng: RngMode::Seeded(7),
            ..EngineSeams::default()
        }
    }

    pub fn config(&self, seams: &EngineSeams) -> TestResult<EngineConfig> {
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

    pub async fn start_engine(&self) -> TestResult<Engine> {
        let seams = Self::seams();
        let cfg = self.config(&seams)?;
        Ok(Engine::start(cfg, seams, acquire_config_lock(&self.cfg_dir())?).await?)
    }

    pub async fn start_with_torrent(&self) -> TestResult<(Engine, u64)> {
        let engine = self.start_engine().await?;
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
