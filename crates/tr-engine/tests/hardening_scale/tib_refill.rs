//! `SessionActor::refill_peer` at 10 TiB: a loopback seeder must receive
//! piece-level `Request` frames without a 671M-block scan.

use std::fs;
use std::net::TcpListener;
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::TcpStream;
use tokio::time::{sleep, timeout};
use tr_codec::json::Value;
use tr_codec::metainfo::{MakemetaInput, makemeta};
use tr_codec::wire::bt_msg::{BtMsg, encode};
use tr_codec::wire::handshake_frame::{BtHandshakeFlags, decode_bt_handshake, encode_bt_handshake};
use tr_codec::{InfoHash, PeerId};
use tr_engine::{
    Engine, EngineConfig, EngineSeams, EnvMode, PrivacyProfile, StorageRoots, acquire_config_lock,
};

use super::common::{FILE0, FILE1, PIECE, TEN_TIB};

type TestResult<T = ()> = Result<T, Box<dyn std::error::Error>>;

const BUDGET: Duration = Duration::from_secs(20);
const REQUEST_ID: u8 = 6;
const MAX_FRAME: usize = 1 << 20;

struct Fixture(PathBuf);

impl Fixture {
    fn new() -> TestResult<Self> {
        let stamp = SystemTime::now().duration_since(UNIX_EPOCH)?.as_nanos();
        let root = std::env::temp_dir()
            .canonicalize()?
            .join(format!("tr-tib-refill-{}-{stamp}", std::process::id()));
        fs::create_dir_all(root.join("config"))?;
        fs::create_dir(root.join("download"))?;
        Ok(Self(root))
    }
}

impl Drop for Fixture {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

fn object<const N: usize>(items: [(&str, Value); N]) -> Value {
    Value::Object(items.into_iter().map(|(k, v)| (k.to_owned(), v)).collect())
}

fn path_value(path: &Path) -> Value {
    path.to_string_lossy().as_ref().into()
}

fn free_port() -> TestResult<u16> {
    Ok(TcpListener::bind("127.0.0.1:0")?.local_addr()?.port())
}

fn config(root: &Path, port: u16) -> TestResult<EngineConfig> {
    let (download, config) = (root.join("download"), root.join("config"));
    Ok(EngineConfig {
        raw_settings: object([
            ("download_dir", path_value(&download)),
            ("bind_address_ipv4", "127.0.0.1".into()),
            ("bind_address_ipv6", "".into()),
            ("peer_port", u64::from(port).into()),
            ("preallocation", 0.into()),
            ("dht_enabled", false.into()),
            ("lpd_enabled", false.into()),
            ("port_forwarding_enabled", false.into()),
            ("scrape_paused_torrents_enabled", false.into()),
            ("blocklist_url", "".into()),
            ("utp_enabled", false.into()),
        ]),
        config_dir: config.clone(),
        profile: PrivacyProfile::UpstreamCompat,
        roots: StorageRoots::new(&download, None, None, &EnvMode::Fixed(Default::default()))?
            .with_config_dir(&config)?,
        allow_scripts: false,
        hook_root: None,
        allow_private_fetch: false,
        allow_any_fetch_target: false,
        allowed_redirect_origins: Vec::new(),
    })
}

/// Same 4 TiB / 5 TiB / remainder layout as `ten_tib_meta`, as `.torrent` bytes.
fn ten_tib_torrent_bytes() -> TestResult<(Vec<u8>, usize)> {
    let pieces = TEN_TIB.div_ceil(u64::from(PIECE)) as usize;
    let hashes = vec![[0u8; 20]; pieces];
    let rest = TEN_TIB - FILE0 - FILE1;
    let bytes = makemeta(&MakemetaInput {
        name: "ten-tib",
        files: &[("a", FILE0), ("b", FILE1), ("c", rest)],
        piece_size: PIECE,
        piece_hashes: &hashes,
        ..MakemetaInput::default()
    })?;
    Ok((bytes, pieces))
}

async fn send(stream: &mut TcpStream, msg: BtMsg<'_>) -> TestResult {
    let mut data = Vec::new();
    encode(&msg, &mut data)?;
    Ok(stream.write_all(&data).await?)
}

/// Reads one length-prefixed frame and returns its message id (`None` = keep-alive).
async fn read_id(stream: &mut TcpStream) -> TestResult<Option<u8>> {
    let mut len = [0u8; 4];
    stream.read_exact(&mut len).await?;
    let len = u32::from_be_bytes(len) as usize;
    if len > MAX_FRAME {
        return Err("oversized frame".into());
    }
    let mut body = vec![0u8; len];
    stream.read_exact(&mut body).await?;
    Ok(body.first().copied())
}

/// The torrent only accepts wire traffic once `Running`, so retry until it does.
async fn handshake(port: u16, hash: &InfoHash) -> TestResult<TcpStream> {
    let ours = encode_bt_handshake(
        BtHandshakeFlags::default(),
        hash,
        &PeerId::from_bytes([9; 20]),
    );
    let deadline = Instant::now() + BUDGET;
    while Instant::now() < deadline {
        let mut stream = TcpStream::connect(("127.0.0.1", port)).await?;
        stream.write_all(&ours).await?;
        let mut reply = [0u8; 68];
        if stream.read_exact(&mut reply).await.is_ok() {
            assert_eq!(decode_bt_handshake(&reply)?.info_hash, *hash);
            return Ok(stream);
        }
        sleep(Duration::from_millis(50)).await;
    }
    Err("peer handshake never accepted".into())
}

#[tokio::test(flavor = "current_thread")]
async fn refill_peer_plans_requests_at_ten_tib_without_block_scan() -> TestResult {
    let fixture = Fixture::new()?;
    let port = free_port()?;
    let cfg = config(&fixture.0, port)?;
    let seams = EngineSeams {
        env: EnvMode::Fixed(Default::default()),
        ..EngineSeams::default()
    };
    let lock = acquire_config_lock(&cfg.config_dir)?;
    let engine = Engine::start(cfg, seams, lock).await?;
    let handle = engine.handle();

    let (bytes, pieces) = ten_tib_torrent_bytes()?;
    let torrent_path = fixture.0.join("ten-tib.torrent");
    fs::write(&torrent_path, bytes)?;
    let reply = handle
        .torrent_add(object([
            ("filename", path_value(&torrent_path)),
            ("paused", false.into()),
        ]))
        .await?;
    let hex = reply
        .get("torrent_added")
        .and_then(|v| v.get("hash_string"))
        .and_then(Value::as_str)
        .ok_or("missing hash_string")?;
    let hash = InfoHash::from_hex(hex)?;

    let started = Instant::now();
    let mut stream = handshake(port, &hash).await?;

    let mut field = vec![0xFFu8; pieces.div_ceil(8)];
    let spare = field.len() * 8 - pieces;
    if let Some(last) = field.last_mut() {
        *last <<= spare;
    }
    send(&mut stream, BtMsg::Bitfield(&field)).await?;
    send(&mut stream, BtMsg::Unchoke).await?;

    let mut requests = 0usize;
    let outcome = timeout(BUDGET, async {
        while requests < 4 {
            if read_id(&mut stream).await? == Some(REQUEST_ID) {
                requests += 1;
            }
        }
        TestResult::Ok(())
    })
    .await;
    assert!(outcome.is_ok(), "no Request frames within {BUDGET:?}");
    outcome??;
    assert!(requests >= 4);
    assert!(started.elapsed() < BUDGET, "{:?}", started.elapsed());

    drop(stream);
    let (report, _lock) = engine.close(Duration::from_secs(8)).await;
    assert!(!report.timed_out);
    Ok(())
}
