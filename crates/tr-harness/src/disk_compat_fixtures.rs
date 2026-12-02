//! Prepared and cold filesystem fixtures for the interoperability matrix.

use std::fs;
use std::os::unix::fs::OpenOptionsExt as _;
use std::path::Path;

use serde_json::{Value, json};
use tr_codec::blocklist::{encode_v3, parse_text};
use tr_codec::crypto::sha1_digest;
use tr_codec::json::state_files::parse_settings;
use tr_codec::metainfo::{MakemetaInput, makemeta};

use crate::HarnessError;

use super::compare::dht_seed;
use super::failure;

pub(super) fn prepare(stage: &Path) -> Result<(), HarnessError> {
    let config = stage.join("config");
    let downloads = stage.join("downloads");
    for dir in [
        "config/torrents",
        "config/resume",
        "config/blocklists",
        "downloads/incomplete",
        "downloads/multi",
    ] {
        fs::create_dir_all(stage.join(dir))?;
    }
    write_json(
        &config.join("settings.json"),
        &json!({
            "download-dir":"/downloads","incomplete-dir":"/downloads/incomplete",
            "watch-dir-enabled":false,"rpc-enabled":true,"rpc-bind-address":"0.0.0.0",
            "rpc-port":9091,"rpc-authentication-required":true,"rpc-username":"diskcompat",
            "rpc-password":"fixture","rpc-whitelist-enabled":false,"rpc-host-whitelist-enabled":false,
            "dht-enabled":false,"lpd-enabled":false,"pex-enabled":false,"port-forwarding-enabled":false,
            "start-added-torrents":false,"umask":"002","blocklist-enabled":true,"blocklist-url":""
        }),
    )?;
    fs::write(config.join("dht.dat"), dht_seed())?;
    fs::write(
        config.join("blocklists/local.bin"),
        encode_v3(&parse_text("fixture:192.0.2.10-192.0.2.11\n")),
    )?;
    torrent_fixture(
        &downloads,
        "single",
        &[("single", b"single fixture\n")],
        false,
    )?;
    torrent_fixture(
        &downloads,
        "multi",
        &[("multi/one.txt", b"first\n"), ("multi/二.txt", b"second\n")],
        false,
    )?;
    torrent_fixture(
        &downloads,
        "private",
        &[("private", b"private fixture\n")],
        true,
    )?;
    fs::write(downloads.join("multi/二.txt.part"), b"sec")?;
    Ok(())
}

fn torrent_fixture(
    downloads: &Path,
    name: &str,
    files: &[(&str, &[u8])],
    private: bool,
) -> Result<(), HarnessError> {
    let mut joined = Vec::new();
    let layout: Vec<_> = files
        .iter()
        .map(|(path, bytes)| (*path, bytes.len() as u64))
        .collect();
    for (path, bytes) in files {
        fs::write(downloads.join(path), bytes)?;
        joined.extend_from_slice(bytes);
    }
    let metadata = makemeta(&MakemetaInput {
        name,
        files: &layout,
        piece_size: 16_384,
        piece_hashes: &[sha1_digest(&joined)],
        is_private: private,
        now_unix: 1_700_000_000,
        ..MakemetaInput::default()
    })
    .map_err(failure)?;
    fs::write(downloads.join(format!("{name}.torrent")), metadata)?;
    Ok(())
}

fn write_json(path: &Path, value: &Value) -> Result<(), HarnessError> {
    use std::io::Write as _;
    fs::OpenOptions::new()
        .create(true)
        .truncate(true)
        .write(true)
        .mode(0o600)
        .open(path)?
        .write_all(value.to_string().as_bytes())?;
    Ok(())
}

pub(super) fn cold(stage: &Path, index: u8) -> Result<(), HarnessError> {
    let config = stage.join("config");
    match index {
        1 | 2 => {
            let path = config.join("settings.json");
            let mut value = Value::Object(parse_settings(&fs::read(&path)?).map_err(failure)?);
            let settings = value
                .as_object_mut()
                .ok_or_else(|| failure("bad settings"))?;
            settings.insert("speed-limit-down".into(), 91.into());
            if index == 2 {
                settings.extend([
                    ("alt-speed-time-enabled".into(), true.into()),
                    ("alt-speed-time-begin".into(), 600.into()),
                    ("alt-speed-time-end".into(), 1020.into()),
                    ("peer-port-random-on-start".into(), true.into()),
                    ("dht-enabled".into(), true.into()),
                ]);
            }
            write_json(&path, &value)?;
        }
        3 | 4 => {
            let catalog = config.join("torrents");
            fs::copy(
                stage.join("downloads/multi.torrent"),
                catalog.join("fixture.torrent"),
            )?;
            fs::write(
                catalog.join("0123456789012345678901234567890123456789.magnet"),
                b"magnet:?xt=urn:btih:0123456789012345678901234567890123456789&dn=disk-magnet",
            )?;
            fs::write(catalog.join("ignored.torrent"), b"fixture text")?;
            if index == 4 {
                let r = config.join("resume");
                let bad =
                    |n: u8| r.join(format!("000000000000000000000000000000000000000{n}.resume"));
                fs::write(bad(1), b"de")?;
                fs::write(bad(2), b"d")?;
                fs::write(r.join("ignored.resume"), b"fixture text")?;
                fs::write(config.join("stats.json"), b"{")?;
                fs::write(config.join("bandwidth-groups.json"), b"{")?;
            }
        }
        _ => return Err(failure("unknown cold disk case")),
    }
    Ok(())
}

pub(super) fn normalize_resume(r: &mut tr_codec::resume::ResumeData) {
    use tr_codec::resume::SpeedLimitResume;
    r.downloaded = r.downloaded.filter(|&v| v != 0);
    r.uploaded = r.uploaded.filter(|&v| v != 0);
    r.corrupt = r.corrupt.filter(|&v| v != 0);
    r.seconds_downloading = r.seconds_downloading.filter(|&v| v != 0);
    r.seconds_seeding = r.seconds_seeding.filter(|&v| v != 0);
    r.bandwidth_priority = r.bandwidth_priority.filter(|&v| v != 0);
    r.max_peers = r.max_peers.filter(|&v| v != 50);
    r.sequential_download = r.sequential_download.filter(|&v| v);
    r.sequential_download_from_piece = r.sequential_download_from_piece.filter(|&v| v != 0);
    r.group = r.group.take().filter(|g| !g.is_empty());
    r.dnd.retain(|d| *d);
    r.file_priorities.retain(|p| *p != 0);
    r.filenames.clear();
    let sl = |s: Option<SpeedLimitResume>| {
        s.filter(|v| (v.use_speed_limit, v.use_global_speed_limit) != (Some(false), Some(true)))
    };
    (r.speed_limit_down, r.speed_limit_up) = (sl(r.speed_limit_down), sl(r.speed_limit_up));
    r.ratio_limit = r
        .ratio_limit
        .filter(|v| (v.ratio_limit, v.ratio_mode) != (Some(2.0), Some(0)));
    r.idle_limit = r
        .idle_limit
        .filter(|v| (v.idle_limit, v.idle_mode) != (Some(30), Some(0)));
}

#[cfg(test)]
mod tests {
    use std::{collections::BTreeSet, net::SocketAddr, path::PathBuf, time::Duration};
    use tr_codec::bencode::{BencValue, MAX_DEPTH_TRACKER, decode};
    use tr_codec::wire::krpc::{KrpcBody, KrpcMessage, KrpcReply};
    use tr_codec::{CompactAddr, Port};
    use tr_engine::discovery::dht::{DhtConfig, DhtHandle};
    use tr_engine::discovery::{DiscoveryPolicy, DiscoveryToggles};
    use tr_engine::disk::confined_fs::ConfinedDir;
    use tr_engine::net::{bind::BindAddresses, udp_mux::UdpTx};
    use tr_engine::spawner::{DnsProcPool, ReactorTasks};
    use tr_engine::{ClockMode, EngineSeams, ManualClock, PrivacyProfile, RngMode};

    use crate::disk_compat::tests::TempDir;

    use super::*;

    #[tokio::test(flavor = "current_thread")]
    async fn dht_preserves_seed_at_zero_and_round_trips_forty_good_routes()
    -> Result<(), HarnessError> {
        let temp = TempDir::new("routing")?;
        let profile = PrivacyProfile::UpstreamCompat;
        let dir = ConfinedDir::open_root(temp.path(), profile).map_err(failure)?;
        let state = temp.path().join("dht.dat");
        fs::write(&state, dht_seed())?;
        let cfg = || -> Result<DhtConfig, HarnessError> {
            Ok(DhtConfig {
                port: Port::new(6881).map_err(failure)?,
                bootstrap_file: PathBuf::new(),
                bootstrap_host: String::new(),
                max_nodes: 300,
                state_dir: dir.try_clone().map_err(failure)?,
                v4_enabled: true,
                v6_enabled: false,
            })
        };
        let mut tasks = ReactorTasks::default();
        let mut dns = DnsProcPool::new(2);
        let (peers, _peer_events) = tokio::sync::mpsc::channel(8);
        let (udp, mut outgoing) = UdpTx::channel();
        let binds = BindAddresses::parse("127.0.0.1", "", profile).map_err(failure)?;
        let policy = DiscoveryPolicy::new(profile, binds, DiscoveryToggles::defaults_for(profile));
        let seams = EngineSeams {
            clock: ClockMode::Manual(ManualClock::new(1_700_000_000_000)),
            rng: RngMode::Seeded(1),
            ..EngineSeams::default()
        };
        let mut start = |tx| {
            let c = cfg()?;
            DhtHandle::start(c, &seams, policy, tx, peers.clone(), &mut tasks, &mut dns)
                .map_err(failure)
        };
        let empty = start(udp.clone())?;
        assert!(!empty.shutdown_save(&dir, true).await.map_err(failure)?);
        assert_eq!(fs::read(&state)?, dht_seed());

        let expected: BTreeSet<_> = (1..=40)
            .map(|index| SocketAddr::from(([127, 0, 0, 1], 6100 + index)))
            .collect();
        let handle = start(udp)?;
        expected.iter().for_each(|&addr| handle.add_node(addr));
        tokio::time::timeout(Duration::from_secs(5), async {
            let mut heard = BTreeSet::new();
            while heard != expected {
                let pkt = outgoing
                    .recv()
                    .await
                    .ok_or_else(|| failure("DHT stopped"))?;
                let query = KrpcMessage::decode(&pkt.payload).map_err(failure)?;
                let id =
                    u8::try_from(pkt.destination.port().saturating_sub(6100)).map_err(failure)?;
                let body = KrpcBody::Reply(KrpcReply {
                    id: [id; 20],
                    ..KrpcReply::default()
                });
                let reply = KrpcMessage {
                    tid: query.tid,
                    body,
                };
                handle.handle_packet(pkt.destination, &reply.encode().map_err(failure)?);
                heard.insert(pkt.destination);
            }
            Ok::<(), HarnessError>(())
        })
        .await
        .map_err(failure)??;
        assert!(handle.shutdown_save(&dir, true).await.map_err(failure)?);
        let data = decode(&fs::read(&state)?, MAX_DEPTH_TRACKER).map_err(failure)?;
        let nodes = data
            .get(b"nodes")
            .and_then(BencValue::as_bytes)
            .ok_or_else(|| failure("no saved nodes"))?;
        let saved = CompactAddr::decode_v4(nodes).map_err(failure)?;
        assert!(saved.len() <= 300);
        let got: BTreeSet<_> = saved
            .iter()
            .map(|n| SocketAddr::from((n.ip, n.port)))
            .collect();
        assert_eq!(got, expected);

        let (fresh_udp, mut fresh_outgoing) = UdpTx::channel();
        let reloaded = start(fresh_udp)?;
        let packet = tokio::time::timeout(Duration::from_secs(2), fresh_outgoing.recv())
            .await
            .map_err(failure)?
            .ok_or_else(|| failure("reloaded DHT did not probe"))?;
        assert!(expected.contains(&packet.destination));
        assert!(!reloaded.shutdown_save(&dir, true).await.map_err(failure)?);
        Ok(())
    }
}
