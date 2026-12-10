#![forbid(unsafe_code)]
//! Adversarial hardening scenarios: troll peers, slow uploaders, handshake floods,
//! lazy metadata, resets, and address-policy rejection.

use std::error::Error;
use std::fs;
use std::path::Path;
use std::time::Duration;

use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::{TcpListener, TcpStream};
use tokio::time::{Instant, sleep};
use tr_codec::crypto::sha1_digest;
use tr_codec::json::{self, Value};
use tr_codec::metainfo::{AnnounceList, MakemetaInput, makemeta, parse_torrent};
use tr_codec::wire::BT_HANDSHAKE_LEN;
use tr_codec::wire::bt_msg::{BtMsg, decode_frame, encode};
use tr_codec::wire::handshake_frame::{BtHandshakeFlags, decode_bt_handshake, encode_bt_handshake};
use tr_codec::{InfoHash, PeerId};
use tr_engine::{
    ClockMode, Engine, EngineConfig, EngineHandle, EngineSeams, EnvMode, PrivacyProfile,
    StorageRoots, TorrentGetFormat, TorrentGetIds, TorrentGetReq, acquire_config_lock,
};

type TestResult<T = ()> = Result<T, Box<dyn Error>>;

#[path = "hardening_adversarial/addr_policy.rs"]
mod addr_policy;
#[path = "hardening_adversarial/engine_rst.rs"]
mod engine_rst;
#[path = "hardening_adversarial/handshakes.rs"]
mod handshakes;
#[path = "hardening_adversarial/live_actor_p1_57.rs"]
mod live_actor_p1_57;
#[path = "hardening_adversarial/magnet.rs"]
mod magnet;
#[path = "hardening_adversarial/memleak_magnet.rs"]
mod memleak_magnet;
#[path = "hardening_adversarial/peer_uploads.rs"]
mod peer_uploads;
#[path = "hardening_adversarial/strikes.rs"]
mod strikes;
#[path = "../src/seams/temp_root.rs"]
mod temp_root;
#[path = "hardening_adversarial/upload_credit.rs"]
mod upload_credit;
#[path = "hardening_adversarial/utp_isolation.rs"]
mod utp_isolation;
#[path = "hardening_adversarial/utp_pair.rs"]
mod utp_pair;
#[path = "hardening_adversarial/utp_throughput.rs"]
mod utp_throughput;

const LIVE_WAIT: Duration = Duration::from_secs(20);
const LIVE_BLOCK: usize = 16_384;

enum LiveMsg {
    Unchoke,
    Reject,
    Req(u32, u32, u32),
    Piece(u32, u32, Vec<u8>),
    Other,
}

async fn live_boot(
    port: u16,
    extra: &str,
    clock: ClockMode,
) -> TestResult<(magnet::TempDir, Engine)> {
    live_boot_v6(port, "", extra, clock).await
}

async fn live_boot_dual(
    port: u16,
    extra: &str,
    clock: ClockMode,
) -> TestResult<(magnet::TempDir, Engine)> {
    live_boot_v6(port, "::1", extra, clock).await
}

async fn live_boot_v6(
    port: u16,
    v6: &str,
    extra: &str,
    clock: ClockMode,
) -> TestResult<(magnet::TempDir, Engine)> {
    let tmp = magnet::TempDir::new()?;
    let (cd, dd) = (tmp.0.join("c"), tmp.0.join("d"));
    fs::create_dir_all(&cd)?;
    fs::create_dir_all(&dd)?;
    let env = EnvMode::Fixed(Default::default());
    let roots = StorageRoots::new(&dd, None, None, &env)?.with_config_dir(&cd)?;
    let raw = format!(
        r#"{{"download_dir":{:?},"peer_port":{port},"bind_address_ipv4":"127.0.0.1","bind_address_ipv6":{v6:?},"dht_enabled":false,"lpd_enabled":false,"port_forwarding_enabled":false,"utp_enabled":false{extra}}}"#,
        dd.to_string_lossy()
    );
    let cfg = EngineConfig {
        raw_settings: json::parse(raw.as_bytes())?,
        config_dir: cd.clone(),
        profile: PrivacyProfile::UpstreamCompat,
        roots,
        allow_scripts: false,
        hook_root: None,
        allow_private_fetch: true,
        allow_any_fetch_target: false,
        allowed_redirect_origins: vec![],
    };
    let seams = EngineSeams {
        clock,
        env,
        ..Default::default()
    };
    Ok((
        tmp,
        Engine::start(cfg, seams, acquire_config_lock(&cd)?).await?,
    ))
}

async fn live_add(
    h: &EngineHandle,
    dir: &Path,
    name: &str,
    data: &[u8],
    tr: &str,
) -> TestResult<(i64, InfoHash)> {
    let hashes: Vec<[u8; 20]> = data.chunks(LIVE_BLOCK).map(sha1_digest).collect();
    let tiers = (!tr.is_empty()).then(|| AnnounceList::from_tiers(&[vec![tr.to_owned()]]));
    let bytes = makemeta(&MakemetaInput {
        name,
        files: &[(name, data.len() as u64)],
        piece_size: LIVE_BLOCK as u32,
        piece_hashes: &hashes,
        announce_list: tiers.as_ref(),
        ..Default::default()
    })?;
    let hash = parse_torrent(&bytes)?.info_hash.ok_or("hash")?;
    let tp = dir.join(format!("{name}.torrent"));
    fs::write(&tp, bytes)?;
    let dd = dir.join("d");
    let args = format!(
        r#"{{"filename":{:?},"download_dir":{:?},"paused":false}}"#,
        tp.to_string_lossy(),
        dd.to_string_lossy()
    );
    let r = h.torrent_add(json::parse(args.as_bytes())?).await?;
    let id = r
        .pointer("/torrent_added/id")
        .or_else(|| r.pointer("/torrent-added/id"))
        .and_then(Value::as_i64)
        .ok_or("id")?;
    Ok((id, hash))
}

async fn live_poll(
    h: &EngineHandle,
    f: &[&str],
    ok: impl Fn(&[Value]) -> bool,
) -> TestResult<Vec<Value>> {
    let req = TorrentGetReq {
        ids: TorrentGetIds::All,
        format: TorrentGetFormat::Object,
        fields: f.iter().map(|&s| s.to_owned()).collect(),
    };
    let end = Instant::now() + LIVE_WAIT;
    loop {
        let rows = h
            .torrent_get(req.clone())
            .await?
            .torrents
            .as_array()
            .cloned()
            .unwrap_or_default();
        if ok(&rows) {
            return Ok(rows);
        }
        if Instant::now() >= end {
            return Err("poll timeout".into());
        }
        sleep(Duration::from_millis(30)).await;
    }
}

async fn live_wait_u64(h: &EngineHandle, id: i64, f: &str, want: u64) -> TestResult {
    live_poll(h, &["id", f], |rows| {
        rows.iter()
            .find(|v| v.get("id").and_then(Value::as_i64) == Some(id))
            .and_then(|v| v.get(f))
            .and_then(Value::as_u64)
            == Some(want)
    })
    .await
    .map(|_| ())
}

async fn live_dial(
    port: u16,
    hash: InfoHash,
    tag: u8,
    fext: bool,
    init: &[BtMsg<'_>],
) -> TestResult<TcpStream> {
    live_dial_host("127.0.0.1", port, hash, tag, fext, init).await
}

async fn live_dial_host(
    host: &str,
    port: u16,
    hash: InfoHash,
    tag: u8,
    fext: bool,
    init: &[BtMsg<'_>],
) -> TestResult<TcpStream> {
    let mut s = TcpStream::connect((host, port)).await?;
    let fl = BtHandshakeFlags {
        ltep: false,
        fext,
        dht: false,
    };
    let hs = encode_bt_handshake(fl, &hash, &PeerId::from_bytes([tag; 20]));
    s.write_all(&hs).await?;
    let mut r = [0u8; BT_HANDSHAKE_LEN];
    s.read_exact(&mut r).await?;
    if decode_bt_handshake(&r)?.info_hash != hash {
        return Err("hash".into());
    }
    if !init.is_empty() {
        live_send(&mut s, init).await?;
    }
    Ok(s)
}

async fn live_send(s: &mut TcpStream, msgs: &[BtMsg<'_>]) -> TestResult {
    let mut out = Vec::new();
    for m in msgs {
        encode(m, &mut out)?;
    }
    Ok(s.write_all(&out).await?)
}

async fn live_next(s: &mut TcpStream, buf: &mut Vec<u8>, pieces: usize) -> TestResult<LiveMsg> {
    loop {
        if let Some((m, used)) = decode_frame(buf, Some(pieces))? {
            let out = match m {
                BtMsg::Unchoke => LiveMsg::Unchoke,
                BtMsg::FextReject { .. } => LiveMsg::Reject,
                BtMsg::Request {
                    index: i,
                    offset: o,
                    length: l,
                } => LiveMsg::Req(i, o, l),
                BtMsg::Piece {
                    index: i,
                    offset: o,
                    block: b,
                } => LiveMsg::Piece(i, o, b.into()),
                _ => LiveMsg::Other,
            };
            buf.drain(..used);
            return Ok(out);
        }
        let mut tmp = [0u8; 4096];
        let n = s.read(&mut tmp).await?;
        if n == 0 {
            return Err("eof".into());
        }
        buf.extend_from_slice(tmp.get(..n).ok_or("short")?);
    }
}

async fn live_free_port() -> TestResult<u16> {
    Ok(TcpListener::bind("127.0.0.1:0").await?.local_addr()?.port())
}

async fn live_free_dual_port() -> TestResult<u16> {
    for _ in 0..16 {
        let v4 = TcpListener::bind("127.0.0.1:0").await?;
        let port = v4.local_addr()?.port();
        if TcpListener::bind(("::1", port)).await.is_ok() {
            return Ok(port);
        }
    }
    Err("no dual-stack loopback port".into())
}
