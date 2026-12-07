//! `cache_size_mib = 16` must keep transferring: the wire pool ceiling leaves headroom.

use std::fs;
use std::time::Duration;

use bytes::Bytes;
use tokio::io::{AsyncBufReadExt, AsyncWriteExt, BufReader};
use tokio::net::{TcpListener, TcpStream};
use tr_codec::crypto::sha1_digest;
use tr_codec::json::Value;
use tr_codec::metainfo::{MakemetaInput, makemeta, parse_torrent};
use tr_engine::disk::cache::{BLOCK_SIZE, BlockCache, BlockPool, BlockStorage, POOL_CEILING_BYTES};
use tr_engine::spawner::ReactorTasks;
use tr_engine::{
    Engine, EngineError, EngineSeams, EnvMode, TorrentGetFormat, TorrentGetIds, TorrentGetReq,
    acquire_config_lock,
};

use super::common::{Fixture, TestResult, pattern};

/// Mirrors the engine's in-flight headroom above the configured cache.
const HEADROOM: usize = 4 * 1024 * 1024;
const CACHE_MIB: usize = 16;
const PAYLOAD_BYTES: usize = 24 * 1024 * 1024;
const SEED: u8 = 11;

#[derive(Default)]
struct Sink {
    written: usize,
    writes: usize,
}

impl BlockStorage for Sink {
    fn read_torrent_bytes(&mut self, _: u64, _: u64, dst: &mut [u8]) -> Result<(), EngineError> {
        dst.fill(0);
        Ok(())
    }

    fn write_torrent_bytes(&mut self, _: u64, _: u64, src: &[u8]) -> Result<(), EngineError> {
        self.written += src.len();
        self.writes += 1;
        Ok(())
    }
}

fn ceiling(cache: &BlockCache) -> usize {
    cache
        .max_blocks()
        .saturating_mul(BLOCK_SIZE)
        .saturating_add(HEADROOM)
        .min(POOL_CEILING_BYTES - HEADROOM)
}

#[test]
fn sixteen_mib_cache_never_pins_the_pool_at_the_wire_ceiling() -> TestResult {
    let mut cache = BlockCache::new(CACHE_MIB * 1024 * 1024);
    let mut pool = BlockPool::new();
    let mut sink = Sink::default();
    let limit = ceiling(&cache);
    assert_eq!(limit, (CACHE_MIB + 4) * 1024 * 1024);
    let max_cache = BlockCache::new(64 * 1024 * 1024);
    assert_eq!(ceiling(&max_cache), POOL_CEILING_BYTES - HEADROOM);
    assert!(ceiling(&max_cache) < POOL_CEILING_BYTES);
    let total_blocks = PAYLOAD_BYTES / BLOCK_SIZE;
    let mut throttled = false;
    let mut peak = 0usize;
    for block in 0..total_blocks {
        // The wire throttles at the ceiling and must be able to resume afterwards.
        if pool.used_bytes() >= limit {
            throttled = true;
        }
        let data = Bytes::from(vec![block as u8; BLOCK_SIZE]);
        cache.write_block(&mut pool, 1, block as u32, data, &mut sink)?;
        peak = peak.max(pool.used_bytes());
    }
    assert!(
        !throttled,
        "a full 16 MiB cache must stay below the ceiling"
    );
    assert!(peak < limit, "peak {peak} reached ceiling {limit}");
    cache.flush_all(&mut pool, &mut sink)?;
    assert_eq!(pool.used_bytes(), 0);
    assert_eq!(sink.written, total_blocks * BLOCK_SIZE);
    assert!(sink.writes >= total_blocks);
    Ok(())
}

async fn serve_conn(sock: TcpStream, total: usize, seed: u8) {
    let mut reader = BufReader::new(sock);
    let mut line = String::new();
    loop {
        let mut range: Option<(usize, usize)> = None;
        loop {
            line.clear();
            let Ok(n) = reader.read_line(&mut line).await else {
                return;
            };
            if n == 0 {
                return;
            }
            if line == "\r\n" || line == "\n" {
                break;
            }
            let low = line.to_ascii_lowercase();
            if let Some(rest) = low.strip_prefix("range: bytes=")
                && let Some((a, b)) = rest.trim().split_once('-')
                && let (Ok(s), Ok(e)) = (a.parse::<usize>(), b.parse::<usize>())
            {
                range = Some((s, e));
            }
        }
        let (start, raw_end) = range.unwrap_or((0, total.saturating_sub(1)));
        let end = raw_end.min(total.saturating_sub(1));
        if start > end || start >= total {
            return;
        }
        let body: Vec<u8> = (start..=end)
            .map(|i| (i as u8).wrapping_mul(31).wrapping_add(seed))
            .collect();
        let head = format!(
            "HTTP/1.1 206 Partial Content\r\nContent-Range: bytes {start}-{end}/{total}\r\nContent-Length: {}\r\nConnection: keep-alive\r\n\r\n",
            body.len()
        );
        let stream = reader.get_mut();
        if stream.write_all(head.as_bytes()).await.is_err()
            || stream.write_all(&body).await.is_err()
            || stream.flush().await.is_err()
        {
            return;
        }
    }
}

async fn serve_range(listener: TcpListener, total: usize, seed: u8) {
    let mut conns = ReactorTasks::default();
    while let Ok((sock, _)) = listener.accept().await {
        let _ = conns.spawn(serve_conn(sock, total, seed));
    }
}

fn percent_done(rows: &Value) -> Option<f64> {
    rows.as_array()?.first()?.get("percent_done")?.as_f64()
}

#[tokio::test(flavor = "current_thread")]
async fn engine_with_sixteen_mib_cache_processes_a_larger_payload_without_stalling() -> TestResult {
    let fixture = Fixture::new("cache16")?;
    let data = pattern(PAYLOAD_BYTES, SEED);
    let listener = TcpListener::bind("127.0.0.1:0").await?;
    let url = format!("http://{}/blob.bin", listener.local_addr()?);
    let mut tasks = ReactorTasks::default();
    tasks.spawn(serve_range(listener, data.len(), SEED))?;

    let piece_size = 256 * 1024;
    let hashes: Vec<[u8; 20]> = data.chunks(piece_size).map(sha1_digest).collect();
    let webseeds = [url];
    let raw = makemeta(&MakemetaInput {
        name: "blob.bin",
        files: &[("blob.bin", data.len() as u64)],
        piece_size: piece_size as u32,
        piece_hashes: &hashes,
        webseeds: &webseeds,
        ..MakemetaInput::default()
    })?;
    let hash = parse_torrent(&raw)?.info_hash.ok_or("missing hash")?;
    let tor_dir = fixture.config.join("torrents");
    fs::create_dir_all(&tor_dir)?;
    fs::write(tor_dir.join(format!("{}.torrent", hash.to_hex())), &raw)?;

    let lock = acquire_config_lock(&fixture.config)?;
    let mut cfg = fixture.config(r#""cache_size_mib":16"#)?;
    cfg.allow_private_fetch = true;
    let seams = EngineSeams {
        env: EnvMode::Fixed(Default::default()),
        ..EngineSeams::default()
    };
    let engine = Engine::start(cfg, seams, lock).await?;
    let handle = engine.handle();
    let settings = handle.settings().await?;
    assert_eq!(
        settings.get("cache_size_mib").and_then(Value::as_u64),
        Some(16)
    );
    assert_eq!(handle.load_torrents(false).await?, 1);
    let req = TorrentGetReq {
        ids: TorrentGetIds::All,
        fields: vec![
            "percent_done".to_owned(),
            "downloaded_ever".to_owned(),
            "have_valid".to_owned(),
            "error_string".to_owned(),
            "status".to_owned(),
        ],
        format: TorrentGetFormat::Object,
    };
    let mut done = false;
    for _ in 0..600 {
        let rows = handle.torrent_get(req.clone()).await?.torrents;
        let valid = rows
            .as_array()
            .and_then(|arr| arr.first())
            .and_then(|row| row.get("have_valid"))
            .and_then(Value::as_u64);
        if percent_done(&rows).is_some_and(|pct| pct >= 1.0) && valid == Some(PAYLOAD_BYTES as u64)
        {
            done = true;
            break;
        }
        tokio::time::sleep(Duration::from_millis(50)).await;
    }
    let rows = handle.torrent_get(req).await?.torrents;
    assert!(done, "download of 24 MiB payload stalled: {rows}");
    let row = rows
        .as_array()
        .and_then(|arr| arr.first())
        .ok_or("missing row")?;
    assert_eq!(
        row.get("downloaded_ever").and_then(Value::as_u64),
        Some(PAYLOAD_BYTES as u64)
    );
    assert_eq!(
        row.get("have_valid").and_then(Value::as_u64),
        Some(PAYLOAD_BYTES as u64)
    );
    assert_eq!(row.get("error_string").and_then(Value::as_str), Some(""));
    let (report, _lock) = engine.close(Duration::from_secs(30)).await;
    tasks.shutdown().await;
    assert!(!report.timed_out && report.disk_pool_drained);
    assert_eq!(fs::read(fixture.download.join("blob.bin"))?, data);
    Ok(())
}
