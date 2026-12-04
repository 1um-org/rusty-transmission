//! X-01: magnet add over pre-existing complete data must verify, not download.

use std::fs;

use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::TcpListener;
use tr_engine::{EngineHandle, PrivacyProfile, TorrentAction, TorrentGetIds};

use super::{SEEDING, add_file, start};
use crate::common::{Env, TestResult, add, field, path_value, pattern, shutdown, wait_field};

async fn tracker(listener: TcpListener, port: u16) {
    let mut body = b"d8:intervali60e5:peers6:".to_vec();
    body.extend_from_slice(&[127, 0, 0, 1, (port >> 8) as u8, port as u8]);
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

async fn peer_port(handle: &EngineHandle) -> TestResult<u16> {
    let reply = handle
        .session_get(Some(vec!["peer_port".to_owned()]))
        .await?;
    let port = reply.get("peer_port").and_then(|v| v.as_i64());
    Ok(u16::try_from(port.ok_or("no peer_port")?)?)
}

async fn leecher(
    lh: &EngineHandle,
    env_b: &Env,
    hash: &str,
    url: &str,
    data: &[u8],
    paused: bool,
) -> TestResult {
    let tr = url.replace(':', "%3A").replace('/', "%2F");
    let magnet = format!("magnet:?xt=urn:btih:{hash}&tr={tr}");
    let args = vec![
        ("filename", magnet.as_str().into()),
        ("download_dir", path_value(&env_b.download)),
        ("paused", paused.into()),
    ];
    add(lh, args).await?;
    if paused {
        tokio::time::sleep(std::time::Duration::from_millis(500)).await;
        assert_ne!(field(lh, "status").await?.as_i64(), Some(SEEDING));
        lh.torrent_action(TorrentGetIds::All, TorrentAction::Start)
            .await?;
    }
    wait_field(lh, "status", 30, |v| v.as_i64() == Some(SEEDING)).await?;
    wait_field(lh, "percent_done", 5, |v| v.as_f64() == Some(1.0)).await?;
    let down = field(lh, "downloaded_ever").await?;
    assert_eq!(down.as_i64(), Some(0), "downloaded despite local data");
    assert_eq!(fs::read(env_b.download.join("a.bin"))?, data);
    Ok(())
}

async fn run(label: &str, paused: bool) -> TestResult {
    let env_a = Env::new(&format!("{label}-seed"))?;
    let env_b = Env::new(&format!("{label}-leech"))?;
    let data = pattern(40_000, 1);
    env_a.write(&env_a.download, "a.bin", &data)?;
    env_b.write(&env_b.download, "a.bin", &data)?;
    let listener = TcpListener::bind("127.0.0.1:0").await?;
    let url = format!("http://{}/announce", listener.local_addr()?);
    let files = [("a.bin", data.clone())];
    let torrent = env_a.torrent("a.bin", &files, 16 * 1024, std::slice::from_ref(&url), &[])?;
    let seed = start(&env_a, "", PrivacyProfile::UpstreamCompat, false).await?;
    let sh = seed.handle();
    add_file(&sh, &env_a, &torrent, false).await?;
    wait_field(&sh, "status", 20, |v| v.as_i64() == Some(SEEDING)).await?;
    let hash = field(&sh, "hash_string").await?;
    let hash = hash.as_str().ok_or("hash")?.to_owned();
    let port_a = peer_port(&sh).await?;
    let leech = start(&env_b, "", PrivacyProfile::UpstreamCompat, false).await?;
    let lh = leech.handle();
    let phase = leecher(&lh, &env_b, &hash, &url, &data, paused);
    let out = tokio::select! {
        r = phase => r,
        () = tracker(listener, port_a) => Err("tracker exited".into()),
    };
    shutdown(leech).await;
    shutdown(seed).await;
    out
}

#[tokio::test(flavor = "current_thread")]
async fn x01_magnet_over_preexisting_files_seeds_without_download() -> TestResult {
    run("x01", false).await
}

#[tokio::test(flavor = "current_thread")]
async fn x01_paused_magnet_over_preexisting_files_seeds_after_start() -> TestResult {
    run("x01p", true).await
}
