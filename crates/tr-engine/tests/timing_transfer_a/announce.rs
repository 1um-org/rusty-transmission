//! P0-1: a new unpaused `.torrent` verifies, then announces `started` and re-announces.

use std::time::Duration;

use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::TcpListener;
use tokio::sync::mpsc;
use tr_codec::json::Value;

use super::common::{Env, TestResult, add, path_value, pattern, shutdown, wait_field};

const REPLY: &[u8] = b"d8:completei1e10:incompletei0e8:intervali1e12:min intervali1e5:peers0:e";

#[tokio::test(flavor = "current_thread")]
async fn verified_unpaused_add_announces_started_then_periodically() -> TestResult {
    let listener = TcpListener::bind("127.0.0.1:0").await?;
    let url = format!("http://{}/announce", listener.local_addr()?);
    let (tx, mut rx) = mpsc::channel::<String>(64);
    let tracker = async move {
        loop {
            let Ok((mut stream, _)) = listener.accept().await else {
                break;
            };
            let mut buf = vec![0u8; 8192];
            let n = stream.read(&mut buf).await.unwrap_or(0);
            let head = String::from_utf8_lossy(buf.get(..n).unwrap_or_default()).into_owned();
            let line = head.lines().next().unwrap_or_default();
            if line.contains("/announce") {
                let _ = tx.try_send(line.to_owned());
            }
            let head = format!("HTTP/1.0 200 OK\r\nContent-Length: {}\r\n\r\n", REPLY.len());
            let _ = stream.write_all(head.as_bytes()).await;
            let _ = stream.write_all(REPLY).await;
        }
    };
    let env = Env::new("announce")?;
    let data = pattern(96 * 1024, 5);
    env.write(&env.download, "p0.bin", &data)?;
    let torrent = env.torrent("p0.bin", &[("p0.bin", data)], 32 * 1024, &[url], &[])?;
    let engine = env.start("").await?;
    let handle = engine.handle();
    let driver = async {
        add(
            &handle,
            vec![
                ("filename", path_value(&torrent)),
                ("download_dir", path_value(&env.download)),
                ("paused", false.into()),
            ],
        )
        .await?;
        let seeding = |v: &Value| v.as_i64().is_some_and(|s| s == 5 || s == 6);
        wait_field(&handle, "status", 20, seeding).await?;
        let first = tokio::time::timeout(Duration::from_secs(20), rx.recv())
            .await?
            .ok_or("tracker closed")?;
        assert!(first.contains("event=started"), "first announce: {first}");
        let again = tokio::time::timeout(Duration::from_secs(20), rx.recv())
            .await?
            .ok_or("tracker closed")?;
        assert!(
            !again.contains("event=started"),
            "periodic announce: {again}"
        );
        TestResult::Ok(())
    };
    let outcome = tokio::select! {
        done = driver => done,
        () = tracker => Err("tracker stopped".into()),
    };
    shutdown(engine).await;
    outcome
}
