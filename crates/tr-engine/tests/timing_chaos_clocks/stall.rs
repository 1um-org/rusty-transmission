//! P1-17 / T1.06: hung adds never stall unrelated downloads or metadata exchange.

use std::fs;
use std::time::Duration;

use tokio::net::TcpListener;
use tr_engine::spawner::ReactorTasks;
use tr_engine::{Engine, EngineSeams, EnvMode, acquire_config_lock};

use super::common::{
    Fixture, PIECE, TestResult, field, hung_server, pattern, range_server, torrent, tracker,
    wait_field,
};

fn seams() -> EngineSeams {
    EngineSeams {
        env: EnvMode::Fixed(Default::default()),
        ..EngineSeams::default()
    }
}

async fn hung_adds(
    tasks: &mut ReactorTasks<()>,
    handle: &tr_engine::EngineHandle,
    count: usize,
) -> TestResult {
    let hung = TcpListener::bind("127.0.0.1:0").await?;
    let url = format!("http://{}/hang.torrent", hung.local_addr()?);
    tasks.spawn(hung_server(hung))?;
    for _ in 0..count {
        let handle = handle.clone();
        let add = format!(r#"{{"filename":{url:?},"paused":true}}"#);
        tasks.spawn(async move {
            if let Ok(args) = tr_codec::json::parse(add.as_bytes()) {
                let _ = handle.torrent_add(args).await;
            }
        })?;
    }
    Ok(())
}

#[tokio::test(flavor = "current_thread")]
async fn hung_pending_adds_do_not_stall_unrelated_webseed_download() -> TestResult {
    let payload = pattern(PIECE as usize * 6, 21);
    let listener = TcpListener::bind("127.0.0.1:0").await?;
    let url = format!("http://{}/payload.bin", listener.local_addr()?);
    let mut tasks = ReactorTasks::default();
    tasks.spawn(range_server(listener, payload.clone(), usize::MAX))?;
    let fixture = Fixture::new("stall")?;
    let path = fixture.root.join("payload.bin.torrent");
    fs::write(&path, torrent("payload.bin", &payload, Some(url))?)?;
    let engine = Engine::start(
        fixture.config("")?,
        seams(),
        acquire_config_lock(&fixture.config)?,
    )
    .await?;
    let handle = engine.handle();
    hung_adds(&mut tasks, &handle, 4).await?;
    tokio::time::sleep(Duration::from_millis(200)).await;
    let add = format!(r#"{{"filename":{path:?}}}"#);
    handle
        .torrent_add(tr_codec::json::parse(add.as_bytes())?)
        .await?;
    let total = payload.len() as u64;
    assert!(wait_field(&handle, "have_valid", 10, |have| have == total).await?);
    assert!(!engine.close(Duration::from_secs(8)).await.0.timed_out);
    Ok(())
}

#[tokio::test(flavor = "current_thread")]
async fn metadata_download_survives_saturated_work_capacity() -> TestResult {
    let payload = pattern(PIECE as usize * 4, 33);
    let bytes = torrent("meta.bin", &payload, None)?;
    let hash = tr_codec::metainfo::parse_torrent(&bytes)?
        .info_hash
        .ok_or("missing info hash")?;
    let mut tasks = ReactorTasks::default();
    let seed = Fixture::new("meta-seed")?;
    let dir = seed.config.join("torrents");
    fs::create_dir_all(&dir)?;
    fs::write(dir.join(format!("{}.torrent", hash.to_hex())), &bytes)?;
    fs::write(seed.download.join("meta.bin"), &payload)?;
    let port = std::net::TcpListener::bind("127.0.0.1:0")?
        .local_addr()?
        .port();
    let seeder = Engine::start(
        seed.config(&format!(r#""peer_port":{port}"#))?,
        seams(),
        acquire_config_lock(&seed.config)?,
    )
    .await?;
    assert_eq!(seeder.handle().load_torrents(false).await?, 1);

    let leech = Fixture::new("meta-leech")?;
    let engine = Engine::start(
        leech.config("")?,
        seams(),
        acquire_config_lock(&leech.config)?,
    )
    .await?;
    let handle = engine.handle();
    hung_adds(&mut tasks, &handle, 64).await?;
    let tracker_socket = TcpListener::bind("127.0.0.1:0").await?;
    let announce = format!("http%3A%2F%2F{}%2Fannounce", tracker_socket.local_addr()?);
    tasks.spawn(tracker(tracker_socket, port))?;
    let magnet = format!("magnet:?xt=urn:btih:{}&tr={announce}", hash.to_hex());
    let add = format!(r#"{{"filename":{magnet:?}}}"#);
    handle
        .torrent_add(tr_codec::json::parse(add.as_bytes())?)
        .await?;
    let total = payload.len() as u64;
    // Metadata arrives from the seeder even though every work slot is held by a hung add.
    assert!(wait_field(&handle, "size_when_done", 20, |size| size == total).await?);
    assert_eq!(field(&handle, "left_until_done").await?, Some(total));
    for engine in [engine, seeder] {
        assert!(!engine.close(Duration::from_secs(8)).await.0.timed_out);
    }
    Ok(())
}
