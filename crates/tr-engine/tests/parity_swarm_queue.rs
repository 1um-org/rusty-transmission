#![forbid(unsafe_code)]
//! Parity regressions on a live engine: poisoner peer (X-03), magnet announce shape (X-07),
//! live queue shrink (X-08), `DoneSeeding` hook (X-09), candidate reset (X-14), webseed
//! `PartialSeed` (X-15), `download_dir` (X-16), failed-save `*.tmp` cleanup (X-17b) and
//! 1,000x duplicate magnet/tracker re-adds in all five stages (X-18/X-19).

#[path = "parity_swarm_queue/candidate_reset.rs"]
mod candidate_reset;
#[path = "hardening_chaos/common.rs"]
mod common;
#[path = "parity_swarm_queue/persist_tmp.rs"]
mod persist_tmp;
#[path = "parity_swarm_queue/poison_peers.rs"]
mod poison_peers;
#[path = "parity_swarm_queue/queue_dup.rs"]
mod queue_dup;
#[path = "parity_swarm_queue/queue_misc.rs"]
mod queue_misc;
#[path = "parity_swarm_queue/seed_hook.rs"]
mod seed_hook;
#[path = "parity_swarm_queue/seed_restart.rs"]
mod seed_restart;
#[path = "../src/seams/temp_root.rs"]
mod temp_root;
#[path = "parity_swarm_queue/webseed_partial.rs"]
mod webseed_partial;

use std::time::Duration;

use common::{Fixture, TestResult};
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::TcpListener;
use tokio::time::timeout;
use tr_codec::json::Value;
use tr_engine::{
    Engine, EngineConfig, EngineHandle, EngineSeams, EnvMode, TorrentGetFormat, TorrentGetIds,
    TorrentGetReq, acquire_config_lock,
};

const WAIT: Duration = Duration::from_secs(10);

async fn start(fx: &Fixture, extra: &str) -> TestResult<Engine> {
    let seams = EngineSeams {
        env: EnvMode::Fixed(Default::default()),
        ..EngineSeams::default()
    };
    start_with(fx, extra, seams, |_| {}).await
}

async fn start_with(
    fx: &Fixture,
    extra: &str,
    seams: EngineSeams,
    tweak: impl FnOnce(&mut EngineConfig),
) -> TestResult<Engine> {
    let mut config = fx.config(extra)?;
    config.allow_private_fetch = true;
    tweak(&mut config);
    Ok(Engine::start(config, seams, acquire_config_lock(&fx.config)?).await?)
}

async fn rows(handle: &EngineHandle, fields: &[&str]) -> TestResult<Vec<Value>> {
    let req = TorrentGetReq {
        ids: TorrentGetIds::All,
        fields: fields.iter().map(|f| (*f).into()).collect(),
        format: TorrentGetFormat::Object,
    };
    let result = handle.torrent_get(req).await?;
    Ok(result.torrents.as_array().cloned().unwrap_or_default())
}

/// Integer field of the first torrent row.
async fn first_i64(handle: &EngineHandle, field: &str) -> TestResult<i64> {
    let all = rows(handle, &[field]).await?;
    all.first()
        .and_then(|r| r.get(field))
        .and_then(Value::as_i64)
        .ok_or_else(|| format!("no integer `{field}`").into())
}

/// Reads one request head, returns it, and replies with `body` as a bencoded tracker answer.
async fn serve_with(listener: &TcpListener, body: &[u8]) -> TestResult<String> {
    let (mut socket, _) = listener.accept().await?;
    let mut request = Vec::new();
    let mut chunk = [0u8; 512];
    while !request.windows(4).any(|w| w == b"\r\n\r\n") {
        let read = socket.read(&mut chunk).await?;
        if read == 0 {
            break;
        }
        request.extend_from_slice(chunk.get(..read).ok_or("short read")?);
    }
    let head = format!(
        "HTTP/1.1 200 OK\r\nContent-Length: {}\r\nConnection: close\r\n\r\n",
        body.len()
    );
    socket.write_all(head.as_bytes()).await?;
    socket.write_all(body).await?;
    socket.shutdown().await?;
    Ok(String::from_utf8_lossy(&request).into_owned())
}

/// Next `/announce` request head (scrapes are answered and skipped).
async fn next_announce(listener: &TcpListener, body: &[u8]) -> TestResult<String> {
    timeout(WAIT, async {
        loop {
            let request = serve_with(listener, body).await?;
            if request.starts_with("GET /announce") {
                return TestResult::Ok(request);
            }
        }
    })
    .await?
}

fn query_has(request: &str, pair: &str) -> bool {
    let line = request.lines().next().unwrap_or_default();
    line.split(['?', '&', ' ']).any(|part| part == pair)
}
