#![forbid(unsafe_code)]
//! X-07 magnet announce shape, X-08 live queue shrink, X-16 empty `download_dir`.

use std::time::Duration;

use super::common::{Fixture, TestResult, build, pattern};
use super::{first_i64, next_announce, query_has, rows, start};
use tokio::net::TcpListener;
use tr_codec::json::{Value, parse};
use tr_engine::{TorrentAction, TorrentGetIds};

const EMPTY: &[u8] = b"d8:intervali1800e5:peers0:e";

#[tokio::test(flavor = "current_thread")]
async fn empty_download_dir_is_rejected() -> TestResult {
    let fx = Fixture::new("emptydir")?;
    let engine = start(&fx, "").await?;
    let handle = engine.handle();
    assert!(
        handle
            .session_set(parse(br#"{"download_dir":""}"#)?)
            .await
            .is_err()
    );
    assert!(
        handle
            .session_set(parse(br#"{"download_dir":"   "}"#)?)
            .await
            .is_err()
    );
    assert!(!engine.close(Duration::from_secs(8)).await.0.timed_out);
    Ok(())
}

#[tokio::test(flavor = "current_thread")]
async fn shrinking_download_queue_live_demotes_excess_to_queued() -> TestResult {
    let fx = Fixture::new("qshrink")?;
    let mut built_resume = std::path::PathBuf::new();
    for seed in 1..=3u8 {
        let name = format!("t{seed}");
        let built = build(&name, &[("f.bin", pattern(32 * 1024, seed))], 32 * 1024)?;
        built.store(&fx)?;
        built.write_payload(&fx, ".unrelated")?;
        built_resume = built.resume_path(&fx);
    }
    let engine = start(
        &fx,
        r#""download_queue_enabled":true,"download_queue_size":3"#,
    )
    .await?;
    let handle = engine.handle();
    assert_eq!(handle.load_torrents(false).await?, 3);
    let status = |rows: Vec<Value>, want: i64| {
        rows.iter()
            .filter(|r| r.get("status").and_then(Value::as_i64) == Some(want))
            .count()
    };
    let mut running = false;
    for _ in 0..100 {
        running = status(rows(&handle, &["status"]).await?, 4) == 3;
        if running {
            break;
        }
        tokio::time::sleep(Duration::from_millis(100)).await;
    }
    assert!(running, "all 3 should be downloading before the shrink");
    handle
        .session_set(parse(br#"{"download_queue_size":1}"#)?)
        .await?;
    let mut settled = false;
    for _ in 0..100 {
        let now = rows(&handle, &["status"]).await?;
        if status(now.clone(), 3) == 2 && status(now, 4) == 1 {
            settled = true;
            break;
        }
        tokio::time::sleep(Duration::from_millis(100)).await;
    }
    let last = rows(&handle, &["status"]).await?;
    assert!(settled, "expected 1 downloading and 2 queued: {last:?}");
    assert!(!built_resume.exists());
    assert!(!engine.close(Duration::from_secs(8)).await.0.timed_out);
    Ok(())
}

#[tokio::test(flavor = "current_thread")]
async fn magnet_announces_left_positive_and_stopped_uses_num_want_zero() -> TestResult {
    let fx = Fixture::new("announce")?;
    let engine = start(&fx, "").await?;
    let handle = engine.handle();
    let tracker = TcpListener::bind("127.0.0.1:0").await?;
    let addr = tracker.local_addr()?;
    let magnet = format!(
        "magnet:?xt=urn:btih:{}&tr=http://{addr}/announce",
        "ef".repeat(20)
    );
    let args = parse(format!(r#"{{"filename":"{magnet}"}}"#).as_bytes())?;
    handle.torrent_add(args).await?;
    let first = next_announce(&tracker, EMPTY).await?;
    let left = first
        .lines()
        .next()
        .and_then(|l| {
            l.split(['?', '&', ' '])
                .find_map(|p| p.strip_prefix("left="))
        })
        .and_then(|n| n.parse::<u64>().ok());
    assert!(left.is_some_and(|n| n > 0), "left={left:?}");
    assert!(query_has(&first, "event=started"));
    let ids = TorrentGetIds::All;
    handle.torrent_action(ids, TorrentAction::Stop).await?;
    let stopped = loop {
        let request = next_announce(&tracker, EMPTY).await?;
        if query_has(&request, "event=stopped") {
            break request;
        }
    };
    assert!(query_has(&stopped, "numwant=0"));
    assert!(!engine.close(Duration::from_secs(8)).await.0.timed_out);
    Ok(())
}

#[tokio::test(flavor = "current_thread")]
async fn seed_announce_requests_peers_matching_upstream() -> TestResult {
    let fx = Fixture::new("seedannounce")?;
    let built = build("seeda", &[("f.bin", pattern(64 * 1024, 5))], 16 * 1024)?;
    built.store(&fx)?;
    built.write_payload(&fx, "")?;
    let engine = start(&fx, "").await?;
    let handle = engine.handle();
    assert_eq!(handle.load_torrents(false).await?, 1);
    for _ in 0..200 {
        if first_i64(&handle, "status").await? == 6 {
            break;
        }
        tokio::time::sleep(Duration::from_millis(50)).await;
    }
    assert_eq!(first_i64(&handle, "status").await?, 6);
    let tracker = TcpListener::bind("127.0.0.1:0").await?;
    let addr = tracker.local_addr()?;
    let set = format!(r#"{{"ids":[1],"tracker_add":["http://{addr}/announce"]}}"#);
    handle.torrent_set(parse(set.as_bytes())?).await?;
    let seed_req = next_announce(&tracker, EMPTY).await?;
    assert!(query_has(&seed_req, "left=0"));
    assert!(query_has(&seed_req, "numwant=80"));
    assert!(!engine.close(Duration::from_secs(8)).await.0.timed_out);
    Ok(())
}
