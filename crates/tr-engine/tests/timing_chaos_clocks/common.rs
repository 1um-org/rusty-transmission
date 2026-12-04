//! Fixtures: temp dirs, torrents with webseeds, a local range server, polling helpers.

use std::error::Error;
use std::fs;
use std::path::PathBuf;
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::{TcpListener, TcpStream};
use tr_codec::crypto::sha1_digest;
use tr_codec::json::{Value, parse};
use tr_codec::metainfo::{MakemetaInput, makemeta, parse_torrent};
use tr_engine::{
    EngineConfig, EngineHandle, EnvMode, PrivacyProfile, StorageRoots, TorrentGetFormat,
    TorrentGetIds, TorrentGetReq,
};

pub type TestResult<T = ()> = Result<T, Box<dyn Error>>;
pub const PIECE: u32 = 16 * 1024;

pub struct Fixture {
    pub root: PathBuf,
    pub config: PathBuf,
    pub download: PathBuf,
}

impl Fixture {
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

    pub fn config(&self, extra: &str) -> TestResult<EngineConfig> {
        let env = EnvMode::Fixed(Default::default());
        let roots =
            StorageRoots::new(&self.download, None, None, &env)?.with_config_dir(&self.config)?;
        let sep = if extra.is_empty() { "" } else { "," };
        let text = format!(
            r#"{{"download_dir":{:?},"peer_port":0,"dht_enabled":false,"lpd_enabled":false,"port_forwarding_enabled":false,"utp_enabled":false{sep}{extra}}}"#,
            self.download.to_string_lossy()
        );
        Ok(EngineConfig {
            raw_settings: parse(text.as_bytes())?,
            config_dir: self.config.clone(),
            profile: PrivacyProfile::UpstreamCompat,
            roots,
            allow_scripts: false,
            hook_root: None,
            allow_private_fetch: true,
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

/// Deterministic payload bytes.
pub fn pattern(len: usize, seed: u8) -> Vec<u8> {
    (0..len)
        .map(|i| (i as u8).wrapping_mul(31).wrapping_add(seed))
        .collect()
}

/// A single-file `.torrent` for `data`, optionally with one webseed URL.
pub fn torrent(name: &str, data: &[u8], webseed: Option<String>) -> TestResult<Vec<u8>> {
    let hashes: Vec<[u8; 20]> = data.chunks(PIECE as usize).map(sha1_digest).collect();
    let seeds: Vec<String> = webseed.into_iter().collect();
    let bytes = makemeta(&MakemetaInput {
        name,
        files: &[(name, data.len() as u64)],
        piece_size: PIECE,
        piece_hashes: &hashes,
        webseeds: &seeds,
        ..MakemetaInput::default()
    })?;
    parse_torrent(&bytes)?;
    Ok(bytes)
}

/// Serves HTTP ranges of `payload` to the first `serve` requests; later ones hang open.
pub async fn range_server(listener: TcpListener, payload: Vec<u8>, serve: usize) {
    let mut held: Vec<TcpStream> = Vec::new();
    let mut count = 0usize;
    while let Ok((mut sock, _)) = listener.accept().await {
        let (mut buf, mut tmp) = (Vec::new(), [0u8; 1024]);
        while !buf.windows(4).any(|w| w == b"\r\n\r\n") {
            match sock.read(&mut tmp).await {
                Ok(n) if n > 0 => buf.extend(tmp.iter().take(n).copied()),
                _ => break,
            }
        }
        count += 1;
        if count > serve {
            held.push(sock);
            continue;
        }
        let text = String::from_utf8_lossy(&buf).to_ascii_lowercase();
        let (start, end) = text
            .split("range: bytes=")
            .nth(1)
            .and_then(|r| r.split("\r\n").next())
            .and_then(|r| r.split_once('-'))
            .and_then(|(a, b)| Some((a.parse::<usize>().ok()?, b.parse::<usize>().ok()?)))
            .unwrap_or((0, payload.len().saturating_sub(1)));
        let end = end.min(payload.len().saturating_sub(1));
        let body = payload.get(start..=end).unwrap_or_default();
        let head = format!(
            "HTTP/1.1 206 Partial Content\r\nContent-Range: bytes {start}-{end}/{}\r\nContent-Length: {}\r\nConnection: close\r\n\r\n",
            payload.len(),
            body.len()
        );
        let _ = sock.write_all(head.as_bytes()).await;
        let _ = sock.write_all(body).await;
    }
}

/// Accepts connections and never answers.
pub async fn hung_server(listener: TcpListener) {
    let mut held = Vec::new();
    while let Ok((sock, _)) = listener.accept().await {
        held.push(sock);
    }
}

pub async fn field(handle: &EngineHandle, name: &str) -> TestResult<Option<u64>> {
    let req = TorrentGetReq {
        ids: TorrentGetIds::All,
        fields: vec![name.into()],
        format: TorrentGetFormat::Object,
    };
    let rows = handle.torrent_get(req).await?.torrents;
    Ok(rows
        .as_array()
        .and_then(|r| r.first())
        .and_then(|r| r.get(name))
        .and_then(Value::as_u64))
}

pub async fn wait_field(
    handle: &EngineHandle,
    name: &str,
    secs: u64,
    ok: impl Fn(u64) -> bool,
) -> TestResult<bool> {
    let deadline = Instant::now() + Duration::from_secs(secs);
    while Instant::now() < deadline {
        if field(handle, name).await?.is_some_and(&ok) {
            return Ok(true);
        }
        tokio::time::sleep(Duration::from_millis(50)).await;
    }
    Ok(false)
}

/// HTTP tracker that always answers with one peer: `127.0.0.1:port`.
pub async fn tracker(listener: TcpListener, port: u16) {
    let mut body = b"d8:intervali60e5:peers6:\x7f\x00\x00\x01".to_vec();
    body.extend(port.to_be_bytes());
    body.push(b'e');
    let head = format!("HTTP/1.1 200 OK\r\nContent-Length: {}\r\n\r\n", body.len());
    while let Ok((mut sock, _)) = listener.accept().await {
        let (mut buf, mut tmp) = (Vec::new(), [0u8; 512]);
        while !buf.windows(4).any(|w| w == b"\r\n\r\n") {
            match sock.read(&mut tmp).await {
                Ok(n) if n > 0 => buf.extend(tmp.iter().take(n).copied()),
                _ => break,
            }
        }
        let _ = sock.write_all(head.as_bytes()).await;
        let _ = sock.write_all(&body).await;
    }
}
