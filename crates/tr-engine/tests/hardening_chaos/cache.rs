//! `cache_size_mib = 16` must keep transferring: the wire pool ceiling leaves headroom.

use std::time::Duration;

use bytes::Bytes;
use tr_codec::json::Value;
use tr_engine::disk::cache::{BLOCK_SIZE, BlockCache, BlockPool, BlockStorage, POOL_CEILING_BYTES};
use tr_engine::{
    Engine, EngineError, EngineSeams, EnvMode, TorrentGetFormat, TorrentGetIds, TorrentGetReq,
    acquire_config_lock,
};

use super::common::{Fixture, TestResult, build, pattern};

/// Mirrors the engine's in-flight headroom above the configured cache.
const HEADROOM: usize = 4 * 1024 * 1024;
const CACHE_MIB: usize = 16;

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
        .min(POOL_CEILING_BYTES)
}

#[test]
fn sixteen_mib_cache_never_pins_the_pool_at_the_wire_ceiling() -> TestResult {
    let mut cache = BlockCache::new(CACHE_MIB * 1024 * 1024);
    let mut pool = BlockPool::new();
    let mut sink = Sink::default();
    let limit = ceiling(&cache);
    assert!(limit > CACHE_MIB * 1024 * 1024 && limit <= POOL_CEILING_BYTES);
    let total_blocks = 24 * 1024 * 1024 / BLOCK_SIZE;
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

fn percent_done(rows: &Value) -> Option<f64> {
    rows.as_array()?.first()?.get("percent_done")?.as_f64()
}

#[tokio::test(flavor = "current_thread")]
async fn engine_with_sixteen_mib_cache_processes_a_larger_payload_without_stalling() -> TestResult {
    let fixture = Fixture::new("cache16")?;
    let data = pattern(24 * 1024 * 1024, 11);
    let built = build("blob", &[("blob.bin", data)], 256 * 1024)?;
    built.store(&fixture)?;
    built.write_payload(&fixture, "")?;
    let lock = acquire_config_lock(&fixture.config)?;
    let cfg = fixture.config(r#""cache_size_mib":16"#)?;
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
            "error_string".to_owned(),
            "status".to_owned(),
        ],
        format: TorrentGetFormat::Object,
    };
    let mut done = false;
    for _ in 0..600 {
        let rows = handle.torrent_get(req.clone()).await?.torrents;
        if percent_done(&rows).is_some_and(|pct| pct >= 1.0) {
            done = true;
            break;
        }
        tokio::time::sleep(Duration::from_millis(50)).await;
    }
    let last = handle.torrent_get(req.clone()).await?.torrents;
    assert!(done, "verification of the payload stalled: {last}");
    let rows = handle.torrent_get(req).await?.torrents;
    let error = rows
        .as_array()
        .and_then(|rows| rows.first())
        .and_then(|row| row.get("error_string"))
        .and_then(Value::as_str);
    assert_eq!(error, Some(""));
    let (report, _lock) = engine.close(Duration::from_secs(30)).await;
    assert!(!report.timed_out && report.disk_pool_drained);
    Ok(())
}
