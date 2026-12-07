//! P0-5: a failed shutdown flush must never leave `.resume` claiming unflushed blocks.

use std::fs;
use std::os::unix::fs::PermissionsExt;
use std::time::Duration;

use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::{TcpListener, TcpStream};
use tr_codec::bitfield::Bitfield;
use tr_codec::crypto::sha1_digest;
use tr_codec::metainfo::{MakemetaInput, makemeta, parse_torrent};
use tr_codec::resume::decode;
use tr_engine::spawner::ReactorTasks;
use tr_engine::{Engine, EngineSeams, EnvMode, acquire_config_lock};

use super::common::{Fixture, PIECE, TestResult, field, pattern, wait_field};

/// One webseed batch (`32` blocks) fits inside half of a single `64`-block piece,
/// keeping all downloaded blocks dirty in `BlockCache` until shutdown flush.
const CACHE_BLOCKS: usize = 32;
const TOTAL_BLOCKS: usize = 64;

fn seams() -> EngineSeams {
    EngineSeams {
        env: EnvMode::Fixed(Default::default()),
        ..EngineSeams::default()
    }
}

/// Serves byte ranges strictly below `cutoff` and holds requests at or above `cutoff` open.
async fn partial_range_server(listener: TcpListener, payload: Vec<u8>, cutoff: usize) {
    let mut held: Vec<TcpStream> = Vec::new();
    while let Ok((mut sock, _)) = listener.accept().await {
        let (mut buf, mut tmp) = (Vec::new(), [0u8; 1024]);
        while !buf.windows(4).any(|w| w == b"\r\n\r\n") {
            match sock.read(&mut tmp).await {
                Ok(n) if n > 0 => buf.extend(tmp.iter().take(n).copied()),
                _ => break,
            }
        }
        let text = String::from_utf8_lossy(&buf).to_ascii_lowercase();
        let (start, end) = text
            .split("range: bytes=")
            .nth(1)
            .and_then(|r| r.split("\r\n").next())
            .and_then(|r| r.split_once('-'))
            .and_then(|(a, b)| Some((a.parse::<usize>().ok()?, b.parse::<usize>().ok()?)))
            .unwrap_or((cutoff, cutoff));
        if start >= cutoff {
            held.push(sock);
            continue;
        }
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

#[tokio::test(flavor = "current_thread")]
async fn failed_shutdown_flush_restarts_verifying_not_seeding_zeroes() -> TestResult {
    let total = PIECE as usize * TOTAL_BLOCKS;
    let split = PIECE as usize * CACHE_BLOCKS;
    let payload = pattern(total, 11);
    let listener = TcpListener::bind("127.0.0.1:0").await?;
    let url = format!("http://{}/payload.bin", listener.local_addr()?);
    let mut tasks = ReactorTasks::default();
    tasks.spawn(partial_range_server(listener, payload.clone(), split))?;

    let hashes = [sha1_digest(&payload)];
    let webseeds = [url];
    let raw = makemeta(&MakemetaInput {
        name: "payload.bin",
        files: &[("payload.bin", total as u64)],
        piece_size: total as u32,
        piece_hashes: &hashes,
        webseeds: &webseeds,
        ..MakemetaInput::default()
    })?;
    let hash = parse_torrent(&raw)?.info_hash.ok_or("missing hash")?;

    let fixture = Fixture::new("flush")?;
    let path = fixture.root.join("payload.bin.torrent");
    fs::write(&path, &raw)?;
    let engine = Engine::start(
        fixture.config("")?,
        seams(),
        acquire_config_lock(&fixture.config)?,
    )
    .await?;
    let handle = engine.handle();
    let add = format!(r#"{{"filename":{path:?}}}"#);
    handle
        .torrent_add(tr_codec::json::parse(add.as_bytes())?)
        .await?;
    let progressed = wait_field(&handle, "have_unchecked", 15, |have| have > 0).await?;
    assert!(progressed, "webseed never populated cache with blocks");
    assert_eq!(field(&handle, "have_unchecked").await?, Some(split as u64));
    assert_eq!(field(&handle, "have_valid").await?, Some(0));

    // Make the flush at shutdown fail: the download tree is no longer writable.
    let mode = |bits| fs::set_permissions(&fixture.download, fs::Permissions::from_mode(bits));
    mode(0o555)?;
    let (report, lock) = engine.close(Duration::from_secs(8)).await;
    mode(0o755)?;
    drop(lock);
    tasks.shutdown().await;
    assert!(!report.timed_out);
    assert!(!fixture.download.join("payload.bin").exists());
    assert!(!fixture.download.join("payload.bin.part").exists());

    // `.resume` itself must have had all unflushed block bits cleared before write.
    let resume_path = fixture
        .config
        .join("resume")
        .join(format!("{}.resume", hash.to_hex()));
    let saved = decode(&fs::read(&resume_path)?, None)?;
    assert!(
        saved.blocks.as_ref().is_none_or(Bitfield::has_none),
        "failed shutdown flush left unflushed blocks in .resume"
    );

    let restarted = Engine::start(
        fixture.config("")?,
        seams(),
        acquire_config_lock(&fixture.config)?,
    )
    .await?;
    let handle = restarted.handle();
    assert_eq!(handle.load_torrents(false).await?, 1);
    assert!(wait_field(&handle, "status", 15, |s| s != 1 && s != 2).await?);
    assert_eq!(field(&handle, "have_valid").await?, Some(0));
    assert_eq!(field(&handle, "have_unchecked").await?, Some(0));
    assert_eq!(field(&handle, "left_until_done").await?, Some(total as u64));
    assert!(!restarted.close(Duration::from_secs(8)).await.0.timed_out);
    Ok(())
}
