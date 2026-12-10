#![forbid(unsafe_code)]
//! Persona: the per-torrent peer limit is enforced on the live swarm (not just reported).
//! Observable: with the limit at 1, a second inbound peer is dropped and `peers_connected`
//! stays 1. One IP per peer (the swarm refuses duplicates): IPv4 first, IPv6 second.

#[path = "timing_transfer_a/common.rs"]
mod common;
#[path = "../src/seams/temp_root.rs"]
mod temp_root;

use std::time::{Duration, Instant};

use common::{Env, TestResult, add, field, obj, path_value, pattern, shutdown, wait_field};
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::TcpStream;
use tokio::time::{sleep, timeout};
use tr_codec::json::Value;
use tr_codec::metainfo::parse_torrent;
use tr_codec::wire::handshake_frame::{BtHandshakeFlags, encode_bt_handshake};
use tr_codec::{InfoHash, PeerId};
use tr_engine::{Engine, EngineHandle};

const WAIT: u64 = 10;
const V6: &str = r#","bind_address_ipv6":"::1""#;

fn free_port() -> TestResult<u16> {
    Ok(std::net::TcpListener::bind("127.0.0.1:0")?
        .local_addr()?
        .port())
}

fn count(want: i64) -> impl Fn(&Value) -> bool {
    move |v| v.as_i64() == Some(want)
}

/// Engine plus one fully downloaded torrent (a seed) that accepts inbound peers.
async fn setup(label: &str, extra: &str) -> TestResult<(Env, Engine, InfoHash, i64)> {
    let env = Env::new(label)?;
    let engine = env.start(&format!("{V6}{extra}")).await?;
    let payload = pattern(64 * 1024, 3);
    env.write(&env.download, "f.bin", &payload)?;
    let path = env.torrent(label, &[("f.bin", payload)], 16 * 1024, &[], &[])?;
    let hash = parse_torrent(&std::fs::read(&path)?)?
        .info_hash
        .ok_or("no hash")?;
    let id = add(&engine.handle(), vec![("filename", path_value(&path))]).await?;
    Ok((env, engine, hash, id))
}

async fn port_of(handle: &EngineHandle) -> TestResult<u16> {
    let reply = handle.session_get(Some(vec!["peer_port".into()])).await?;
    let port = reply
        .get("peer_port")
        .and_then(Value::as_i64)
        .ok_or("no peer_port")?;
    Ok(u16::try_from(port)?)
}

/// Dials `host` (retrying until the engine answers the handshake) and keeps the socket open.
async fn dial(host: &str, port: u16, hash: &InfoHash) -> TestResult<TcpStream> {
    let shake = encode_bt_handshake(BtHandshakeFlags::default(), hash, &PeerId([9; 20]));
    let end = Instant::now() + Duration::from_secs(WAIT);
    loop {
        let mut stream = TcpStream::connect((host, port)).await?;
        stream.write_all(&shake).await?;
        match stream.read_exact(&mut [0u8; 68]).await {
            Ok(_) => return Ok(stream),
            Err(_) if Instant::now() < end => sleep(Duration::from_millis(50)).await,
            Err(error) => return Err(error.into()),
        }
    }
}

/// With a limit of 1: the first peer is kept, the second (other IP) is closed on us.
async fn assert_one_slot(handle: &EngineHandle, port: u16, hash: &InfoHash) -> TestResult {
    let _first = dial("127.0.0.1", port, hash).await?;
    wait_field(handle, "peers_connected", WAIT, count(1)).await?;
    let shake = encode_bt_handshake(BtHandshakeFlags::default(), hash, &PeerId([8; 20]));
    let mut second = TcpStream::connect(("::1", port)).await?;
    second.write_all(&shake).await?;
    let mut sink = Vec::new();
    let eof = timeout(Duration::from_secs(3), second.read_to_end(&mut sink)).await;
    assert!(eof.is_ok(), "second peer must be dropped at the limit");
    assert_eq!(field(handle, "peers_connected").await?.as_i64(), Some(1));
    Ok(())
}

// Guards 3289aa621: torrent-set peer-limit on a running torrent reaches the live swarm.
#[tokio::test(flavor = "current_thread")]
async fn torrent_set_peer_limit_is_enforced_live() -> TestResult {
    let (_env, engine, hash, id) = setup("pv-live", "").await?;
    let handle = engine.handle();
    let args = obj([
        ("ids", Value::Array(vec![id.into()])),
        ("peer_limit", 1i64.into()),
    ]);
    handle.torrent_set(args).await?;
    assert_eq!(field(&handle, "peer_limit").await?.as_i64(), Some(1));
    assert_one_slot(&handle, port_of(&handle).await?, &hash).await?;
    shutdown(engine).await;
    Ok(())
}

// Guards 3289aa621: a rebind (peer-port, per-torrent default) keeps the torrent's override.
#[tokio::test(flavor = "current_thread")]
async fn peer_limit_override_survives_network_rebind() -> TestResult {
    let (_env, engine, hash, id) = setup("pv-rebind", "").await?;
    let handle = engine.handle();
    let args = obj([
        ("ids", Value::Array(vec![id.into()])),
        ("peer_limit", 1i64.into()),
    ]);
    handle.torrent_set(args).await?;
    let port = free_port()?;
    let change = obj([
        ("peer_port", i64::from(port).into()),
        ("peer_limit_per_torrent", 30i64.into()),
    ]);
    handle.session_set(change).await?;
    assert_eq!(port_of(&handle).await?, port);
    assert_eq!(field(&handle, "peer_limit").await?.as_i64(), Some(1));
    assert_one_slot(&handle, port, &hash).await?;
    shutdown(engine).await;
    Ok(())
}

// Guards 3289aa621 + 31d975196: a runtime-added torrent takes the session default, not 50.
#[tokio::test(flavor = "current_thread")]
async fn runtime_added_torrent_gets_session_peer_limit() -> TestResult {
    let (_env, engine, hash, _) = setup("pv-default", r#","peer_limit_per_torrent":1"#).await?;
    let handle = engine.handle();
    assert_eq!(field(&handle, "peer_limit").await?.as_i64(), Some(1));
    assert_one_slot(&handle, port_of(&handle).await?, &hash).await?;
    shutdown(engine).await;
    Ok(())
}

// Guards settings-roundtrip: toggling discovery flags on a live non-zero port preserves listeners.
#[tokio::test(flavor = "current_thread")]
async fn discovery_toggles_preserve_live_peer_port() -> TestResult {
    let (_env, engine, hash, _id) = setup("pv-toggle", "").await?;
    let handle = engine.handle();
    let port = port_of(&handle).await?;
    assert_ne!(port, 0);
    for enabled in [true, false, true] {
        let patch = obj([
            ("dht_enabled", enabled.into()),
            ("lpd_enabled", enabled.into()),
            ("port_forwarding_enabled", enabled.into()),
        ]);
        handle.session_set(patch).await?;
        assert_eq!(port_of(&handle).await?, port);
        let got = handle
            .session_get(Some(vec![
                "dht_enabled".into(),
                "lpd_enabled".into(),
                "port_forwarding_enabled".into(),
            ]))
            .await?;
        assert_eq!(
            got.get("dht_enabled").and_then(Value::as_bool),
            Some(enabled)
        );
        assert_eq!(
            got.get("lpd_enabled").and_then(Value::as_bool),
            Some(enabled)
        );
        assert_eq!(
            got.get("port_forwarding_enabled").and_then(Value::as_bool),
            Some(enabled)
        );
    }
    let _peer = dial("127.0.0.1", port, &hash).await?;
    wait_field(&handle, "peers_connected", WAIT, count(1)).await?;
    shutdown(engine).await;
    Ok(())
}
