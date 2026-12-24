//! Controlled webseed payload and offline in-process transfer.

use std::fs;
use std::time::Duration;

use bytes::Bytes;
use serde_json::json;
use tokio::net::TcpListener;
use tr_codec::geometry::{BlockInfo, FilePieceMap};
use tr_codec::metainfo::{MakemetaInput, TorrentMetainfo, makemeta, parse_torrent};
use tr_engine::net::http_client::HttpClient;
use tr_engine::net::ssrf::SsrfPolicy;
use tr_engine::peer::BlockRequest;
use tr_engine::peer::webseed::{HttpWebseedFetch, Webseed};
use tr_engine::spawner::{DnsProcPool, ReactorTasks};
use tr_engine::{
    Engine, EngineConfig, EngineSeams, EnvMode, PrivacyProfile, RngMode, StorageRoots,
    TorrentGetFormat, TorrentGetIds, TorrentGetReq, acquire_config_lock,
};

use crate::HarnessError;
use crate::bench::{RunDirectory, ensure, error};

const PIECE: usize = 16_384;

fn payload(size: usize) -> Bytes {
    Bytes::from((0..size).map(|byte| (byte % 251) as u8).collect::<Vec<_>>())
}

fn metadata(name: &str, data: &[u8], url: &str) -> Result<Vec<u8>, HarnessError> {
    let hashes: Vec<_> = data
        .chunks(PIECE)
        .map(tr_codec::crypto::sha1_digest)
        .collect();
    makemeta(&MakemetaInput {
        name,
        files: &[(name, data.len() as u64)],
        piece_size: PIECE as u32,
        piece_hashes: &hashes,
        webseeds: &[url.into()],
        ..MakemetaInput::default()
    })
    .map_err(error)
}

async fn serve(listener: TcpListener, data: Bytes) {
    let mut tasks = ReactorTasks::default();
    let mut active = 0_usize;
    loop {
        tokio::select! {
            _ = tasks.join_next(), if active != 0 => active -= 1,
            accepted = listener.accept(), if active < 64 => {
                let Ok((stream, _)) = accepted else { return };
                let data = data.clone();
                if tasks.spawn(async move {
                    let service = hyper::service::service_fn(|request: http::Request<hyper::body::Incoming>| {
                        let response = range_response(data.clone(), request.headers().get("range"));
                        std::future::ready(Ok::<_, std::convert::Infallible>(response))
                    });
                    let connection = hyper::server::conn::http1::Builder::new()
                        .serve_connection(hyper_util::rt::TokioIo::new(stream), service);
                    let _ = tokio::time::timeout(Duration::from_secs(30), connection).await;
                }).is_err() { return }
                active += 1;
            }
        }
    }
}

fn range_response(
    data: Bytes,
    range: Option<&http::HeaderValue>,
) -> http::Response<http_body_util::Full<Bytes>> {
    let full = data.len();
    let span = range
        .and_then(|field| field.to_str().ok())
        .and_then(|text| text.strip_prefix("bytes="))
        .and_then(|text| text.split_once('-'))
        .and_then(|(start, end)| {
            let first: usize = start.parse().ok()?;
            let last = if end.is_empty() {
                full.checked_sub(1)?
            } else {
                end.parse().ok()?
            };
            (first <= last && last < full).then_some(first..last + 1)
        });
    let mut response = http::Response::new(http_body_util::Full::new(Bytes::new()));
    match (range, span) {
        (None, _) => *response.body_mut() = http_body_util::Full::new(data),
        (_, Some(span)) => {
            *response.status_mut() = http::StatusCode::PARTIAL_CONTENT;
            let value = format!("bytes {}-{}/{full}", span.start, span.end - 1);
            if let Ok(value) = http::HeaderValue::from_str(&value) {
                response
                    .headers_mut()
                    .insert(http::header::CONTENT_RANGE, value);
            }
            *response.body_mut() = http_body_util::Full::new(data.slice(span));
        }
        _ => *response.status_mut() = http::StatusCode::RANGE_NOT_SATISFIABLE,
    }
    response
}

pub(super) async fn selftest() -> Result<(), HarnessError> {
    let directory = RunDirectory::new("local-transfer")?;
    let listener = TcpListener::bind("127.0.0.1:0").await?;
    let url = format!("http://{}/fixture.dat", listener.local_addr()?);
    let bytes = payload(48 * 1024);
    let torrent = directory.path().join("fixture.torrent");
    let metainfo = metadata("fixture.dat", &bytes, &url)?;
    let meta = parse_torrent(&metainfo).map_err(error)?;
    fs::write(&torrent, metainfo)?;
    let mut tasks = ReactorTasks::default();
    tasks.spawn(serve(listener, bytes.clone())).map_err(error)?;
    let result = async {
        let received = fetch_local(&url, &meta).await?;
        ensure(
            received.as_slice() == bytes.as_ref(),
            "offline range transfer differs",
        )?;
        verify_local(directory.path(), &torrent, &received).await
    }
    .await;
    tasks.shutdown().await;
    result
}

async fn fetch_local(url: &str, meta: &TorrentMetainfo) -> Result<Vec<u8>, HarnessError> {
    let profile = PrivacyProfile::UpstreamCompat;
    let env = EnvMode::Fixed(Default::default());
    let policy = SsrfPolicy::new(profile, Some(true), false, 9091, &env).map_err(error)?;
    let client = HttpClient {
        tls: None,
        proxy: None,
        policy: &policy,
        bind: None,
        ipv6_enabled: false,
        timeout: Duration::from_secs(4),
    };
    let seed = Webseed::from_url(url.to_owned()).map_err(error)?;
    let mut dns = DnsProcPool::new(2);
    let mut adapter = HttpWebseedFetch {
        seed: &seed,
        client: &client,
        dns: tr_engine::net::dns::DnsSource::Pool(&mut dns),
        profile,
        cookies: &[],
        now_unix: 1,
    };
    let geometry = BlockInfo::new(meta.total_size, meta.piece_size).map_err(error)?;
    let layout = FilePieceMap::from_file_sizes(&geometry, &[meta.total_size]).map_err(error)?;
    let mut data = Vec::new();
    for piece in 0..meta.piece_count {
        let block = BlockRequest {
            piece,
            offset: 0,
            length: geometry.piece_size_at(piece),
        };
        let bytes = adapter
            .fetch_block(geometry, &layout, &meta.files, block)
            .await
            .map_err(error)?;
        data.extend_from_slice(&bytes);
    }
    Ok(data)
}

async fn verify_local(
    root: &std::path::Path,
    torrent: &std::path::Path,
    bytes: &[u8],
) -> Result<(), HarnessError> {
    let config_dir = root.join("config");
    let download = root.join("downloads");
    fs::create_dir(&config_dir)?;
    fs::create_dir(&download)?;
    let port = std::net::TcpListener::bind("127.0.0.1:0")?
        .local_addr()?
        .port();
    let env = EnvMode::Fixed(Default::default());
    let config = EngineConfig {
        raw_settings: json!({"download_dir":download,"peer_port":port,"bind_address_ipv4":"127.0.0.1",
            "bind_address_ipv6":"","dht_enabled":false,"lpd_enabled":false,"pex_enabled":false,
            "port_forwarding_enabled":false,"download_queue_enabled":false}),
        config_dir: config_dir.clone(),
        roots: StorageRoots::new(&download, None, None, &env).map_err(error)?,
        profile: PrivacyProfile::UpstreamCompat,
        allow_scripts: false,
        hook_root: None,
        allow_private_fetch: true,
        allow_any_fetch_target: false,
        allowed_redirect_origins: Vec::new(),
    };
    let lock = acquire_config_lock(&config_dir).map_err(error)?;
    let seams = EngineSeams {
        env,
        rng: RngMode::Seeded(20_261_115),
        ..EngineSeams::default()
    };
    let engine = Engine::start(config, seams, lock).await.map_err(error)?;
    let handle = engine.handle();
    let result = tokio::time::timeout(Duration::from_secs(12), async {
        handle
            .torrent_add(json!({"filename":torrent,"paused":false}))
            .await
            .map_err(error)?;
        loop {
            let view = handle
                .torrent_get(TorrentGetReq {
                    ids: TorrentGetIds::All,
                    fields: ["corrupt_ever", "downloaded_ever", "have_valid"]
                        .into_iter()
                        .map(str::to_owned)
                        .collect(),
                    format: TorrentGetFormat::Object,
                })
                .await
                .map_err(error)?;
            let row = view
                .torrents
                .get(0)
                .ok_or_else(|| error("no local torrent"))?;
            ensure(
                row.get("corrupt_ever").and_then(serde_json::Value::as_u64) == Some(0),
                "local transfer corruption",
            )?;
            let want = Some(bytes.len() as u64);
            if row.get("have_valid").and_then(serde_json::Value::as_u64) == want
                && row
                    .get("downloaded_ever")
                    .and_then(serde_json::Value::as_u64)
                    == want
            {
                return Ok::<(), HarnessError>(());
            }
            tokio::time::sleep(Duration::from_millis(50)).await;
        }
    })
    .await;
    let (close, _lock) = engine.close(Duration::from_secs(8)).await;
    result.map_err(error)??;
    ensure(
        !close.timed_out && close.disk_pool_drained,
        "local transfer did not shut down cleanly",
    )?;
    let received = fs::read(download.join("fixture.dat"))?;
    ensure(
        tr_codec::crypto::sha256_digest(&received) == tr_codec::crypto::sha256_digest(bytes),
        "offline transfer SHA-256 mismatch",
    )
}
