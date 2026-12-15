use std::fs;
use std::io;
use std::net::Ipv4Addr;
use std::path::{Path, PathBuf};
use std::time::Duration;

use serde_json::json;
use tokio::net::TcpListener;
use tr_codec::crypto::{sha1_digest, sha256_digest};
use tr_codec::metainfo::{AnnounceList, MakemetaInput, makemeta};
use tr_engine::{
    Engine, EngineConfig, EngineHandle, EngineSeams, EnvMode, PrivacyProfile, StorageRoots,
    TorrentAction, TorrentGetIds, TorrentGetReq, acquire_config_lock,
};

use crate::oracle;
use crate::privacy_netns::docker::{Fixture, Result, docker, fail, result, rpc, wait_for};
use crate::privacy_stubs::{TEST_PAYLOAD, http_response};

use super::{ensure, remove, start};

const FILES: &[(&str, &[u8])] = &[
    ("first.bin", TEST_PAYLOAD),
    ("second.bin", b"more local data\n"),
];
const ROOT: &str = "payload";

fn payload(root: &Path, tracker: &str, is_private: bool) -> Result<PathBuf> {
    let path = root.join(ROOT);
    fs::create_dir_all(&path)?;
    let mut bytes = Vec::new();
    let mut sizes = Vec::new();
    for &(name, data) in FILES {
        fs::write(path.join(name), data)?;
        sizes.push((name, data.len() as u64));
        bytes.extend_from_slice(data);
    }
    let mut announce = AnnounceList::new();
    announce.add(tracker, 0);
    let torrent = makemeta(&MakemetaInput {
        name: ROOT,
        is_private,
        files: &sizes,
        piece_size: 16_384,
        piece_hashes: &[sha1_digest(&bytes)],
        announce_list: Some(&announce),
        ..MakemetaInput::default()
    })
    .map_err(io::Error::other)?;
    let metainfo = root.join("fixture.torrent");
    fs::write(&metainfo, torrent)?;
    Ok(metainfo)
}

pub(super) fn run(fixture: &mut Fixture, image: &str, platform: &str) -> Result<()> {
    let network = fixture.network("transfer", "10.201.2.0/24", "fd00:201:2::/64")?;
    let stub = fixture.worker(
        &["--network", &network, "--ip", "10.201.2.10"],
        &["privacy-netns", "--stub-worker", "10.201.2.20:51413"],
    )?;
    docker(&["start", &stub])?;
    let root = fixture.temporary("transfer-input");
    let metainfo = payload(&root, "http://10.201.2.10:8080/announce", false)?;
    let seed = start(fixture, image, platform, &network, "10.201.2.20", &[], &[])?;
    fixture.copy(&root.join(ROOT), &format!("{seed}:/downloads/complete/"))?;
    fixture.copy(&metainfo, &format!("{seed}:/tmp/fixture.torrent"))?;
    attach(&stub, "10.201.2.20:9091", true)?;
    wait_for(Duration::from_secs(60), || {
        completed(&stub, "10.201.2.20:9091")
    })
    .map_err(|e| fail(format!("smoke seeder completed: {e}")))?;

    for (address, product) in [("10.201.2.21", false), ("10.201.2.22", true)] {
        let leech = if product {
            start(fixture, image, platform, &network, address, &[], &[])?
        } else {
            let id = fixture.create(
                &[
                    "--platform",
                    fixture.reference_platform(),
                    "--network",
                    &network,
                    "--ip",
                    address,
                    "--entrypoint",
                    oracle::DAEMON,
                ],
                oracle::REFERENCE_IMAGE,
                &["-f", "-g", "/tmp", "-w", "/downloads/complete", "-a", "*"],
            )?;
            docker(&["start", &id])?;
            id
        };
        let endpoint = format!("{address}:9091");
        wait_for(Duration::from_secs(20), || {
            Ok(rpc(&stub, &endpoint, "session_get", json!({})).is_ok())
        })
        .map_err(|e| fail(format!("smoke leecher {address} session_get: {e}")))?;
        fixture.copy(&metainfo, &format!("{leech}:/tmp/fixture.torrent"))?;
        attach(&stub, &endpoint, !product)?;
        wait_for(Duration::from_secs(90), || completed(&stub, &endpoint))
            .map_err(|e| fail(format!("smoke leecher {address} completed: {e}")))?;
        for &(name, expected) in FILES {
            let remote = format!("/downloads/complete/{ROOT}/{name}");
            let local = fixture.temporary(&format!("{address}-{name}"));
            let local = local
                .to_str()
                .ok_or_else(|| fail("non-UTF-8 download path"))?;
            docker(&["cp", &format!("{leech}:{remote}"), local])?;
            ensure(
                sha256_digest(&fs::read(local)?) == sha256_digest(expected),
                "download SHA-256 mismatch",
            )?;
            if product {
                ensure(
                    docker(&["exec", &leech, "stat", "-c", "%u", &remote])? == "1000",
                    "download UID mismatch",
                )?;
            }
        }
        remove(&leech)?;
    }
    ensure(
        torrent_stat(&stub, "10.201.2.20:9091", "uploaded_ever")?
            .is_some_and(|bytes| bytes >= payload_len()),
        "seeder did not upload the payload",
    )?;
    remove(&seed)
}

fn attach(worker: &str, addr: &str, paused: bool) -> Result<()> {
    result(rpc(
        worker,
        addr,
        "torrent_add",
        json!({"filename":"/tmp/fixture.torrent","paused":paused}),
    )?)?;
    if !paused {
        // Product leecher: "paused": false must auto-start with no torrent_start.
        return Ok(());
    }
    wait_for(Duration::from_secs(60), || {
        Ok(torrent_stat(worker, addr, "status")? == Some(0))
    })
    .map_err(|e| fail(format!("smoke attach {addr} paused: {e}")))?;
    result(rpc(worker, addr, "torrent_start_now", json!({}))?)?;
    Ok(())
}

fn torrent_stat(worker: &str, addr: &str, field: &str) -> Result<Option<u64>> {
    let stats = result(rpc(worker, addr, "torrent_get", json!({"fields":[field]}))?)?;
    Ok(stats
        .pointer(&format!("/torrents/0/{field}"))
        .and_then(serde_json::Value::as_u64))
}

fn completed(worker: &str, addr: &str) -> Result<bool> {
    Ok(torrent_stat(worker, addr, "have_valid")? == Some(payload_len()))
}

fn payload_len() -> u64 {
    FILES.iter().map(|(_, data)| data.len() as u64).sum()
}

pub(super) fn selftest() -> Result<()> {
    run_transfer(false)?;
    run_transfer(true)
}

fn run_transfer(private: bool) -> Result<()> {
    let root = crate::temp_root::unique_temp_root("tr-smoke");
    fs::create_dir(&root)?;
    let output = tokio::runtime::Builder::new_current_thread()
        .enable_all()
        .max_blocking_threads(5)
        .build()?
        .block_on(local_transfer(&root, private));
    let _ = fs::remove_dir_all(root);
    output
}

async fn local_transfer(root: &Path, private: bool) -> Result<()> {
    let tracker = TcpListener::bind((Ipv4Addr::LOCALHOST, 0)).await?;
    let seed_reservation = TcpListener::bind((Ipv4Addr::LOCALHOST, 0)).await?;
    let seed_addr = seed_reservation.local_addr()?;
    let metainfo = payload(
        &root.join("seed"),
        &format!("http://{}/announce", tracker.local_addr()?),
        private,
    )?;
    drop(seed_reservation);
    let seed = engine(root, "seed", seed_addr.port()).await?;
    let leecher = engine(root, "leech", 0).await?;
    let tracker_task = async {
        loop {
            let (mut stream, _) = tracker.accept().await?;
            http_response(&mut stream, Some(seed_addr)).await?;
        }
    };
    let (seed_handle, leech_handle) = (seed.handle(), leecher.handle());
    let action = async |handle: &EngineHandle, action| {
        handle.torrent_action(TorrentGetIds::All, action).await
    };
    let transfer = async {
        seed_handle
            .torrent_add(json!({"filename":metainfo,"paused":true}))
            .await?;
        let await_state = async |handle: &EngineHandle, role: &str, field, expected| {
            let req = TorrentGetReq {
                fields: [
                    "status",
                    "have_valid",
                    "uploaded_ever",
                    "peers_connected",
                    "tracker_stats",
                ]
                .map(str::to_owned)
                .into(),
                ..TorrentGetReq::default()
            };
            let deadline = tokio::time::Instant::now() + Duration::from_secs(20);
            loop {
                let value = handle
                    .torrent_get(req.clone())
                    .await
                    .map_err(io::Error::other)?
                    .torrents;
                if value.pointer(field).and_then(serde_json::Value::as_u64) == Some(expected) {
                    return Ok(());
                }
                if tokio::time::Instant::now() >= deadline {
                    return Err(fail(format!("loopback {role} stalled: {value}")));
                }
                tokio::time::sleep(Duration::from_millis(200)).await;
            }
        };
        let expected = payload_len();
        await_state(&seed_handle, "seeder", "/0/have_valid", expected).await?;
        action(&seed_handle, TorrentAction::StartNow).await?;
        leech_handle
            .torrent_add(json!({"filename":metainfo,"paused":true}))
            .await?;
        await_state(&leech_handle, "leecher verify", "/0/status", 0).await?;
        action(&leech_handle, TorrentAction::StartNow).await?;
        await_state(&leech_handle, "leecher", "/0/have_valid", expected).await?;
        await_state(
            &seed_handle,
            "upload accounting",
            "/0/uploaded_ever",
            expected,
        )
        .await?;
        for &(name, expected) in FILES {
            ensure(
                sha256_digest(&fs::read(root.join("leech").join(ROOT).join(name))?)
                    == sha256_digest(expected),
                "local transfer SHA-256 mismatch",
            )?;
        }
        Ok::<(), crate::HarnessError>(())
    };
    let lifecycle = async {
        let outcome = tokio::time::timeout(Duration::from_secs(60), transfer)
            .await
            .unwrap_or_else(|error| Err(io::Error::other(error).into()));
        let ((seed_report, _), (leech_report, _)) = tokio::join!(
            seed.close(Duration::from_secs(8)),
            leecher.close(Duration::from_secs(8))
        );
        outcome?;
        ensure(
            !seed_report.timed_out && !leech_report.timed_out,
            "local transfer shutdown timed out",
        )
    };
    tokio::select! {
        result = tracker_task => result,
        result = lifecycle => result,
    }
}

async fn engine(root: &Path, name: &str, port: u16) -> Result<Engine> {
    let config_dir = root.join(format!("{name}-config"));
    let download = root.join(name);
    fs::create_dir_all(&config_dir)?;
    fs::create_dir_all(&download)?;
    let env = EnvMode::Fixed(Default::default());
    let cfg = EngineConfig {
        raw_settings: json!({"download_dir":download, "peer_port":port, "bind_address_ipv4":"127.0.0.1",
            "dht_enabled":false, "lpd_enabled":false,"port_forwarding_enabled":false,
            "encryption":"allowed","preferred_transports":["tcp"]}),
        roots: StorageRoots::new(&download, None, None, &env)?.with_config_dir(&config_dir)?,
        config_dir: config_dir.clone(),
        profile: PrivacyProfile::UpstreamCompat,
        allow_scripts: false,
        hook_root: None,
        allow_private_fetch: true,
        allow_any_fetch_target: false,
        allowed_redirect_origins: Vec::new(),
    };
    let lock = acquire_config_lock(&config_dir)?;
    Ok(Engine::start(
        cfg,
        EngineSeams {
            env,
            ..EngineSeams::default()
        },
        lock,
    )
    .await?)
}
