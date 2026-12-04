#![forbid(unsafe_code)]
//! X-18/X-19: 1,000x duplicate magnet re-add and 1,000x `tracker_add` in all five stages.

use std::time::Duration;

use super::common::{Built, Fixture, TestResult, build, pattern};
use super::{first_i64, rows, start};
use tr_codec::json::{Value, parse};
use tr_engine::EngineHandle;

const PIECE: u32 = 16 * 1024;
const BIG: usize = 64 * 1024 * 1024;
const URL: &str = "http://127.0.0.1:9/announce";

fn magnet_args(hex: &str, paused: bool) -> TestResult<Value> {
    let magnet = format!("magnet:?xt=urn:btih:{hex}&tr={URL}");
    Ok(parse(
        format!(r#"{{"filename":"{magnet}","paused":{paused}}}"#).as_bytes(),
    )?)
}

async fn snapshot(handle: &EngineHandle) -> TestResult<(String, Value, i64)> {
    let all = rows(handle, &["trackers", "percent_done", "have_valid"]).await?;
    assert_eq!(all.len(), 1);
    let row = all.first().ok_or("row")?;
    let trackers = row.get("trackers").cloned().ok_or("trackers")?;
    let progress = format!("{:?}{:?}", row.get("percent_done"), row.get("have_valid"));
    let have = row
        .get("have_valid")
        .and_then(Value::as_i64)
        .ok_or("have")?;
    Ok((progress, trackers, have))
}

/// Duplicates must be answered in O(1) with no dropped replies; progress and trackers stay put.
async fn hammer(handle: &EngineHandle, hex: &str, paused: bool, strict: bool) -> TestResult {
    let set = parse(format!(r#"{{"ids":[1],"tracker_add":["{URL}"]}}"#).as_bytes())?;
    let _ = handle.torrent_set(set.clone()).await;
    let before = snapshot(handle).await?;
    let args = magnet_args(hex, paused)?;
    for _ in 0..1000 {
        let reply = handle.torrent_add(args.clone()).await?;
        assert!(reply.get("torrent_duplicate").is_some());
    }
    let mut closed = 0;
    for _ in 0..1000 {
        if let Err(error) = handle.torrent_set(set.clone()).await {
            closed += usize::from(error.to_string().to_lowercase().contains("closed"));
        }
    }
    assert_eq!(closed, 0, "dropped Reply errors");
    let after = snapshot(handle).await?;
    if strict {
        assert_eq!(before.0, after.0, "progress reset");
    } else {
        assert!(after.2 >= before.2, "progress reset");
    }
    assert_eq!(format!("{:?}", before.1), format!("{:?}", after.1));
    Ok(())
}

async fn stored(fx: &Fixture, size: usize, payload: bool) -> TestResult<Built> {
    let built = build("dup", &[("f.bin", pattern(size, 7))], PIECE)?;
    built.store(fx)?;
    if payload {
        built.write_payload(fx, "")?;
    }
    Ok(built)
}

async fn finish(engine: tr_engine::Engine) -> TestResult {
    assert!(engine.died().borrow().is_none());
    assert!(!engine.close(Duration::from_secs(8)).await.0.timed_out);
    Ok(())
}

async fn wait_status(handle: &EngineHandle, want: i64) -> TestResult {
    for _ in 0..500 {
        if first_i64(handle, "status").await? == want {
            return Ok(());
        }
        tokio::time::sleep(Duration::from_millis(20)).await;
    }
    Err(format!("status never reached {want}").into())
}

#[tokio::test(flavor = "current_thread")]
async fn dup_paused_stage() -> TestResult {
    let fx = Fixture::new("dup-paused")?;
    let engine = start(&fx, "").await?;
    let handle = engine.handle();
    let hex = "cd".repeat(20);
    handle.torrent_add(magnet_args(&hex, true)?).await?;
    assert_eq!(first_i64(&handle, "status").await?, 0);
    hammer(&handle, &hex, true, true).await?;
    finish(engine).await
}

#[tokio::test(flavor = "current_thread")]
async fn dup_metadata_in_flight_stage() -> TestResult {
    let fx = Fixture::new("dup-meta")?;
    let engine = start(&fx, "").await?;
    let handle = engine.handle();
    let hex = "ab".repeat(20);
    handle.torrent_add(magnet_args(&hex, false)?).await?;
    let meta = rows(&handle, &["metadata_percent_complete"]).await?;
    let pct = meta
        .first()
        .and_then(|r| r.get("metadata_percent_complete"));
    assert_eq!(pct.and_then(Value::as_f64), Some(0.0));
    hammer(&handle, &hex, false, true).await?;
    finish(engine).await
}

#[tokio::test(flavor = "current_thread")]
async fn dup_verifying_stage() -> TestResult {
    let fx = Fixture::new("dup-verify")?;
    let built = stored(&fx, BIG, true).await?;
    let engine = start(&fx, "").await?;
    let handle = engine.handle();
    assert_eq!(handle.load_torrents(false).await?, 1);
    wait_status(&handle, 2).await?;
    hammer(&handle, &built.hash.to_hex(), false, false).await?;
    wait_status(&handle, 6).await?;
    assert_eq!(first_i64(&handle, "left_until_done").await?, 0);
    finish(engine).await
}

#[tokio::test(flavor = "current_thread")]
async fn dup_downloading_stage() -> TestResult {
    let fx = Fixture::new("dup-down")?;
    let built = stored(&fx, 4 * PIECE as usize, false).await?;
    let engine = start(&fx, "").await?;
    let handle = engine.handle();
    assert_eq!(handle.load_torrents(false).await?, 1);
    wait_status(&handle, 4).await?;
    hammer(&handle, &built.hash.to_hex(), false, true).await?;
    assert_eq!(first_i64(&handle, "status").await?, 4);
    assert!(first_i64(&handle, "left_until_done").await? > 0);
    finish(engine).await
}

#[tokio::test(flavor = "current_thread")]
async fn dup_seeding_stage() -> TestResult {
    let fx = Fixture::new("dup-seed")?;
    let built = stored(&fx, 4 * PIECE as usize, true).await?;
    let engine = start(&fx, "").await?;
    let handle = engine.handle();
    assert_eq!(handle.load_torrents(false).await?, 1);
    wait_status(&handle, 6).await?;
    hammer(&handle, &built.hash.to_hex(), false, true).await?;
    assert_eq!(first_i64(&handle, "status").await?, 6);
    assert_eq!(first_i64(&handle, "left_until_done").await?, 0);
    finish(engine).await
}
