#![forbid(unsafe_code)]
//! X-15: `webseeds_sending_to_us` while fetching; `PartialSeed` stops webseed requests.

use std::time::Duration;

use super::common::{Fixture, TestResult, pattern};
use super::{first_i64, start};
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::TcpListener;
use tokio::sync::{mpsc, oneshot};
use tr_codec::crypto::sha1_digest;
use tr_codec::json::parse;
use tr_codec::metainfo::{MakemetaInput, makemeta, parse_torrent};

const PIECE: usize = 16 * 1024;

/// Range server: reports each request path; the first reply stalls halfway until `gate` fires.
async fn serve(
    listener: TcpListener,
    data: Vec<(String, Vec<u8>)>,
    seen: mpsc::Sender<String>,
    gate: oneshot::Receiver<()>,
) {
    let mut gate = Some(gate);
    while let Ok((mut socket, _)) = listener.accept().await {
        let (mut req, mut chunk) = (Vec::new(), [0u8; 1024]);
        while !req.windows(4).any(|w| w == b"\r\n\r\n") {
            match socket.read(&mut chunk).await {
                Ok(n) if n > 0 => req.extend(chunk.iter().take(n)),
                _ => break,
            }
        }
        let text = String::from_utf8_lossy(&req).into_owned();
        let path = text
            .split_whitespace()
            .nth(1)
            .unwrap_or_default()
            .to_owned();
        let _ = seen.try_send(path.clone());
        let Some((_, body)) = data.iter().find(|(name, _)| path.ends_with(name.as_str())) else {
            let _ = socket
                .write_all(
                    b"HTTP/1.1 404 Not Found\r\nContent-Length: 0\r\nConnection: close\r\n\r\n",
                )
                .await;
            continue;
        };
        let range = text.to_ascii_lowercase();
        let range = range
            .split("range: bytes=")
            .nth(1)
            .and_then(|r| r.split("\r\n").next());
        let (a, b) = range
            .and_then(|r| r.split_once('-'))
            .map_or((0, body.len() - 1), |(a, b)| {
                (a.parse().unwrap_or(0), b.parse().unwrap_or(body.len() - 1))
            });
        let slice = body.get(a..=b.min(body.len() - 1)).unwrap_or_default();
        let head = format!(
            "HTTP/1.1 206 Partial Content\r\nContent-Range: bytes {a}-{}/{}\r\nContent-Length: {}\r\nConnection: close\r\n\r\n",
            a + slice.len().saturating_sub(1),
            body.len(),
            slice.len()
        );
        let _ = socket.write_all(head.as_bytes()).await;
        let (first, rest) = slice.split_at(slice.len() / 2);
        let _ = socket.write_all(first).await;
        if let Some(gate) = gate.take() {
            let _ = gate.await;
        }
        let _ = socket.write_all(rest).await;
    }
}

struct Swarm {
    fx: Fixture,
    files: Vec<(String, Vec<u8>)>,
}

fn two_file_torrent(label: &str, base: &str) -> TestResult<Swarm> {
    let fx = Fixture::new(label)?;
    let files = vec![
        ("f0.bin".to_owned(), pattern(PIECE, 1)),
        ("f1.bin".to_owned(), pattern(PIECE, 2)),
    ];
    let all: Vec<u8> = files.iter().flat_map(|(_, d)| d.clone()).collect();
    let hashes: Vec<[u8; 20]> = all.chunks(PIECE).map(sha1_digest).collect();
    let sizes: Vec<(&str, u64)> = files
        .iter()
        .map(|(n, d)| (n.as_str(), d.len() as u64))
        .collect();
    let webseeds = [base.to_owned()];
    let torrent = makemeta(&MakemetaInput {
        name: "ws",
        files: &sizes,
        piece_size: PIECE as u32,
        piece_hashes: &hashes,
        webseeds: &webseeds,
        ..MakemetaInput::default()
    })?;
    let hash = parse_torrent(&torrent)?.info_hash.ok_or("hash")?.to_hex();
    let dir = fx.config.join("torrents");
    std::fs::create_dir_all(&dir)?;
    std::fs::write(dir.join(format!("{hash}.torrent")), &torrent)?;
    Ok(Swarm { fx, files })
}

async fn bind() -> TestResult<(TcpListener, String)> {
    let listener = TcpListener::bind("127.0.0.1:0").await?;
    let base = format!("http://{}/", listener.local_addr()?);
    Ok((listener, base))
}

#[tokio::test(flavor = "current_thread")]
async fn active_webseed_fetch_populates_webseeds_sending_to_us() -> TestResult {
    let (listener, base) = bind().await?;
    let sw = two_file_torrent("ws-active", &base)?;
    let (seen_tx, _seen) = mpsc::channel(256);
    let (gate_tx, gate_rx) = oneshot::channel();
    let server = serve(listener, sw.files.clone(), seen_tx, gate_rx);
    let drive = async {
        let engine = start(&sw.fx, "").await?;
        let handle = engine.handle();
        assert_eq!(handle.load_torrents(false).await?, 1);
        let mut sending = 0;
        for _ in 0..100 {
            sending = first_i64(&handle, "webseeds_sending_to_us").await?;
            if sending >= 1 {
                break;
            }
            tokio::time::sleep(Duration::from_millis(100)).await;
        }
        let _ = gate_tx.send(());
        assert!(
            sending >= 1,
            "webseeds_sending_to_us stayed 0 during an active fetch"
        );
        assert!(!engine.close(Duration::from_secs(8)).await.0.timed_out);
        TestResult::Ok(())
    };
    tokio::select! { () = server => Err("server ended".into()), r = drive => r }
}

#[tokio::test(flavor = "current_thread")]
async fn partial_seed_makes_no_webseed_requests_for_unwanted_file() -> TestResult {
    let (listener, base) = bind().await?;
    let sw = two_file_torrent("ws-partial", &base)?;
    let (seen_tx, mut seen) = mpsc::channel(256);
    let (gate_tx, gate_rx) = oneshot::channel();
    let _ = gate_tx.send(());
    let server = serve(listener, sw.files.clone(), seen_tx, gate_rx);
    let drive = async {
        let payload = sw.fx.download.join("ws");
        std::fs::create_dir_all(&payload)?;
        let (name0, data0) = sw.files.first().ok_or("file 0")?;
        std::fs::write(payload.join(name0), data0)?;
        let engine = start(&sw.fx, "").await?;
        let handle = engine.handle();
        assert_eq!(handle.load_torrents(true).await?, 1);
        handle
            .torrent_set(parse(br#"{"ids":[1],"files_unwanted":[1]}"#)?)
            .await?;
        let all = tr_engine::TorrentGetIds::All;
        handle
            .torrent_action(all, tr_engine::TorrentAction::Start)
            .await?;
        let mut done = false;
        for _ in 0..100 {
            done = first_i64(&handle, "status").await? == 6
                && first_i64(&handle, "left_until_done").await? == 0;
            if done {
                break;
            }
            tokio::time::sleep(Duration::from_millis(100)).await;
        }
        assert!(done, "torrent never reached PartialSeed");
        tokio::time::sleep(Duration::from_secs(2)).await;
        let mut paths = Vec::new();
        while let Ok(path) = seen.try_recv() {
            paths.push(path);
        }
        assert!(
            !paths.iter().any(|p| p.contains("f1.bin")),
            "unwanted file fetched: {paths:?}"
        );
        assert!(!engine.close(Duration::from_secs(8)).await.0.timed_out);
        TestResult::Ok(())
    };
    tokio::select! { () = server => Err("server ended".into()), r = drive => r }
}
