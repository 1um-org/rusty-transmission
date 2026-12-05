#![forbid(unsafe_code)]

//! Regression tests for live-start tamper detection and mid-verify unlink safety (w08-t02).

#[path = "tamper_rehash/cases.rs"]
mod cases;

use std::fs;
use std::net::TcpListener;
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::TcpStream;
use tokio::time::{sleep, timeout};
use tr_codec::json::Value;
use tr_codec::metainfo::{MakemetaInput, makemeta, parse_torrent};
use tr_codec::wire::bt_msg::{BtMsg, decode_frame, encode};
use tr_codec::wire::handshake_frame::{BtHandshakeFlags, decode_bt_handshake, encode_bt_handshake};
use tr_codec::{InfoHash, PeerId};
use tr_engine::view::{TorrentGetFormat, TorrentGetIds, TorrentGetReq};
use tr_engine::{
    Engine, EngineConfig, EngineHandle, EngineSeams, EnvMode, PrivacyProfile, StorageRoots,
    acquire_config_lock,
};

type TestResult<T = ()> = Result<T, Box<dyn std::error::Error>>;

const BUDGET: Duration = Duration::from_secs(20);
const MAX_FRAME: usize = 1 << 20;
const BLOCK: usize = 16_384;

struct Dir(PathBuf);
impl Drop for Dir {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

fn obj<const N: usize>(items: [(&str, Value); N]) -> Value {
    Value::Object(items.into_iter().map(|(k, v)| (k.to_owned(), v)).collect())
}

fn start_cfg(root: &Path, port: u16) -> TestResult<EngineConfig> {
    let (dl, cfg) = (root.join("download"), root.join("config"));
    fs::create_dir_all(&cfg)?;
    fs::create_dir_all(&dl)?;
    let pv = |p: &Path| Value::from(p.to_string_lossy().as_ref());
    Ok(EngineConfig {
        raw_settings: obj([
            ("download_dir", pv(&dl)),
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
        config_dir: cfg.clone(),
        profile: PrivacyProfile::UpstreamCompat,
        roots: StorageRoots::new(&dl, None, None, &EnvMode::Fixed(Default::default()))?
            .with_config_dir(&cfg)?,
        allow_scripts: false,
        hook_root: None,
        allow_private_fetch: false,
        allow_any_fetch_target: false,
        allowed_redirect_origins: Vec::new(),
    })
}

async fn boot(label: &str) -> TestResult<(Dir, Engine, u16, PathBuf)> {
    let stamp = SystemTime::now().duration_since(UNIX_EPOCH)?.as_nanos();
    let root = std::env::temp_dir()
        .canonicalize()?
        .join(format!("tr-tamper-{label}-{}-{stamp}", std::process::id()));
    let guard = Dir(root.clone());
    let port = TcpListener::bind("127.0.0.1:0")?.local_addr()?.port();
    let cfg = start_cfg(&root, port)?;
    let lock = acquire_config_lock(&cfg.config_dir)?;
    let engine = Engine::start(
        cfg,
        EngineSeams {
            env: EnvMode::Fixed(Default::default()),
            ..Default::default()
        },
        lock,
    )
    .await?;
    Ok((guard, engine, port, root.join("download")))
}

async fn add_torrent(
    h: &EngineHandle,
    root: &Path,
    pieces: &[[u8; 20]],
    piece_size: u32,
) -> TestResult<(InfoHash, TorrentGetIds)> {
    let total = u64::try_from(pieces.len())? * u64::from(piece_size);
    let bytes = makemeta(&MakemetaInput {
        name: "f0",
        files: &[("f0", total)],
        piece_size,
        piece_hashes: pieces,
        ..Default::default()
    })?;
    let m = parse_torrent(&bytes)?;
    let hash = m.info_hash.ok_or("hash")?;
    let path = root.join("t.torrent");
    fs::write(&path, bytes)?;
    let added = h
        .torrent_add(obj([
            ("filename", path.to_string_lossy().as_ref().into()),
            ("paused", false.into()),
        ]))
        .await?;
    let id = added
        .get("torrent_added")
        .and_then(|v| v.get("id"))
        .and_then(Value::as_u64)
        .ok_or("id")?;
    Ok((
        hash,
        TorrentGetIds::Selected(vec![tr_engine::TorrentGetId::Id(u32::try_from(id)?)]),
    ))
}

async fn row(h: &EngineHandle) -> TestResult<Value> {
    let fields = [
        "status",
        "have_valid",
        "have_unchecked",
        "peers_connected",
        "recheck_progress",
    ]
    .into_iter()
    .map(str::to_owned)
    .collect();
    let req = TorrentGetReq {
        ids: TorrentGetIds::All,
        fields,
        format: TorrentGetFormat::Object,
    };
    h.torrent_get(req)
        .await?
        .torrents
        .as_array()
        .and_then(|a| a.first())
        .cloned()
        .ok_or_else(|| "missing row".into())
}

async fn wait_row(h: &EngineHandle, pred: impl Fn(&Value) -> bool) -> TestResult<Value> {
    let deadline = Instant::now() + BUDGET;
    while Instant::now() < deadline {
        let r = row(h).await?;
        if pred(&r) {
            return Ok(r);
        }
        sleep(Duration::from_millis(15)).await;
    }
    Err("timed out waiting for torrent state".into())
}

fn bitfield_bytes(pieces: usize, only: Option<u32>) -> Vec<u8> {
    let mut bf = vec![if only.is_some() { 0 } else { 0xFF }; pieces.div_ceil(8)];
    if let Some(p) = only {
        if let Some(b) = bf.get_mut((p / 8) as usize) {
            *b |= 1 << (7 - (p % 8));
        }
    } else {
        let len = bf.len();
        if let Some(last) = bf.last_mut() {
            *last <<= len * 8 - pieces;
        }
    }
    bf
}

async fn send_msg(s: &mut TcpStream, msg: BtMsg<'_>) -> TestResult {
    let mut out = Vec::new();
    encode(&msg, &mut out)?;
    Ok(s.write_all(&out).await?)
}

async fn connect_peer(port: u16, hash: &InfoHash, pid: u8, bf: &[u8]) -> TestResult<TcpStream> {
    let shake = encode_bt_handshake(
        BtHandshakeFlags::default(),
        hash,
        &PeerId::from_bytes([pid; 20]),
    );
    let deadline = Instant::now() + BUDGET;
    let mut s = loop {
        if Instant::now() >= deadline {
            return Err("handshake timed out".into());
        }
        if let Ok(mut c) = TcpStream::connect(("127.0.0.1", port)).await
            && c.write_all(&shake).await.is_ok()
        {
            let mut reply = [0u8; 68];
            if c.read_exact(&mut reply).await.is_ok()
                && decode_bt_handshake(&reply)?.info_hash == *hash
            {
                break c;
            }
        }
        sleep(Duration::from_millis(20)).await;
    };
    send_msg(&mut s, BtMsg::Bitfield(bf)).await?;
    send_msg(&mut s, BtMsg::Unchoke).await?;
    Ok(s)
}

async fn serve_until(
    h: &EngineHandle,
    s: &mut TcpStream,
    piece_size: u32,
    payload: &[u8],
    allow: impl Fn(u32, u32) -> bool,
    done: impl Fn(&Value) -> bool,
) -> TestResult<Value> {
    let deadline = Instant::now() + BUDGET;
    while Instant::now() < deadline {
        let r = row(h).await?;
        if done(&r) {
            return Ok(r);
        }
        let mut len_b = [0u8; 4];
        let Ok(Ok(_)) = timeout(Duration::from_millis(30), s.read_exact(&mut len_b)).await else {
            continue;
        };
        let len = u32::from_be_bytes(len_b) as usize;
        if len > MAX_FRAME {
            return Err("oversized frame".into());
        }
        let mut buf = Vec::with_capacity(4 + len);
        buf.extend_from_slice(&len_b);
        buf.resize(4 + len, 0);
        s.read_exact(buf.get_mut(4..).ok_or("body")?).await?;
        if let Some((
            BtMsg::Request {
                index,
                offset,
                length,
            },
            _,
        )) = decode_frame(&buf, None)?
            && allow(index, offset)
        {
            let start =
                usize::try_from(u64::from(index) * u64::from(piece_size) + u64::from(offset))?;
            let block = payload
                .get(start..start + length as usize)
                .ok_or("payload bounds")?;
            send_msg(
                s,
                BtMsg::Piece {
                    index,
                    offset,
                    block,
                },
            )
            .await?;
        }
    }
    Err("timed out serving peer".into())
}
