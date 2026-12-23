use std::fs;
use std::io;
use std::path::{Path, PathBuf};
use std::time::Duration;

use serde_json::json;
use tr_codec::crypto::{sha1_digest, sha256_digest};
use tr_codec::metainfo::{AnnounceList, MakemetaInput, makemeta};

use crate::oracle;
use crate::privacy_netns::docker::{Fixture, Result, docker, fail, result, rpc, wait_for};
use crate::privacy_stubs::TEST_PAYLOAD;

use super::{ensure, remove, start};

#[path = "docker_smoke_loopback.rs"]
mod loopback;
pub(super) use loopback::selftest;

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
