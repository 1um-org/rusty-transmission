//! Real reference seed daemons and a private HTTP tracker for benchmark workloads.

use std::ffi::OsStr;
use std::fs;
use std::io::Write as _;
use std::net::{IpAddr, Ipv4Addr, SocketAddr, SocketAddrV4};
use std::path::Path;
use std::process::Command;
use std::time::Duration;

use serde_json::{Value, json};
use tokio::time::{Instant, sleep};
use tr_codec::crypto::sha1_digest;
use tr_codec::metainfo::{AnnounceList, MakemetaInput, makemeta, parse_torrent};
use tr_engine::EnvMode;

use super::live::docker;
use super::tracker::Tracker;
use super::{Daemon, Launch, RunDirectory, ensure, error};
use crate::HarnessError;
use crate::oracle::Target;

const PIECE_SIZE: usize = 256 * 1024;
const PIECES: usize = 4096;
const PAYLOAD_SIZE: u64 = (PIECE_SIZE * PIECES) as u64;
pub(super) const STEADY_TORRENTS: usize = 50;
pub(super) const PEAK_TORRENTS: usize = 100;

pub(super) struct Swarms {
    fixtures: Vec<Metainfo>,
    _seeders: Vec<(Daemon, RunDirectory)>,
    _tracker: Tracker,
}

struct Metainfo {
    name: String,
    bytes: Vec<u8>,
    hash: String,
}

impl Swarms {
    pub(super) async fn start(
        directory: &RunDirectory,
        image: &OsStr,
        platform: &str,
        network: &str,
        env: &EnvMode,
    ) -> Result<Self, HarnessError> {
        let announce = Tracker::announce_url();
        let payload = directory.path().join("fixture-payload");
        let fixtures = prepare(&payload, &announce)?;
        let seed = |label| {
            let (payload, fixtures) = (&payload, &fixtures);
            async move {
                let seed_dir = RunDirectory::new(label)?;
                link_payload(payload, &seed_dir, fixtures)?;
                let daemon = Daemon::start(
                    &seed_dir,
                    Launch {
                        target: Target::Reference,
                        image,
                        platform,
                        network,
                        public_swarm: false,
                        seeder: true,
                    },
                    env,
                )
                .await?;
                Ok::<_, HarnessError>((daemon, seed_dir))
            }
        };
        let (first, second) = tokio::try_join!(seed("bench-seed-0"), seed("bench-seed-1"))?;
        let mut seeds = vec![first, second];
        let [first, second] = seeds.as_mut_slice() else {
            return Err(error("expected two seed daemons"));
        };
        let expected = [endpoint(&first.0)?, endpoint(&second.0)?];
        let tracker = Tracker::start(network, image, platform, expected)?;
        let first = add_and_start(&mut first.0, &first.1, &fixtures, true);
        let second = add_and_start(&mut second.0, &second.1, &fixtures, true);
        tokio::try_join!(first, second)?;
        Ok(Self {
            fixtures,
            _seeders: seeds,
            _tracker: tracker,
        })
    }

    pub(super) async fn load(
        &self,
        daemon: &mut Daemon,
        directory: &RunDirectory,
        from: usize,
        to: usize,
    ) -> Result<(), HarnessError> {
        let ts = self
            .fixtures
            .get(from..to)
            .ok_or_else(|| error("invalid benchmark phase"))?;
        add_and_start(daemon, directory, ts, false).await
    }
}

fn prepare(payload: &Path, announce: &str) -> Result<Vec<Metainfo>, HarnessError> {
    let piece = vec![0x5a; PIECE_SIZE];
    let mut file = fs::File::create(payload)?;
    for _ in 0..PIECES {
        file.write_all(&piece)?;
    }
    let hashes = vec![sha1_digest(&piece); PIECES];
    let mut trackers = AnnounceList::new();
    trackers.add(announce, 0);
    (0..PEAK_TORRENTS)
        .map(|index| {
            let name = format!("payload-{index:03}");
            let bytes = makemeta(&MakemetaInput {
                name: &name,
                files: &[(&name, PAYLOAD_SIZE)],
                piece_size: PIECE_SIZE as u32,
                piece_hashes: &hashes,
                announce_list: Some(&trackers),
                ..MakemetaInput::default()
            })
            .map_err(error)?;
            let hash = parse_torrent(&bytes)
                .map_err(error)?
                .info_hash
                .ok_or_else(|| error("benchmark fixture omitted info hash"))?;
            Ok(Metainfo {
                name,
                bytes,
                hash: hash.to_string(),
            })
        })
        .collect()
}

fn link_payload(
    payload: &Path,
    dir: &RunDirectory,
    fixtures: &[Metainfo],
) -> Result<(), HarnessError> {
    let complete = dir.path().join("downloads/complete");
    fs::create_dir_all(&complete)?;
    for metainfo in fixtures {
        fs::hard_link(payload, complete.join(&metainfo.name))?;
    }
    Ok(())
}

async fn add_and_start(
    daemon: &mut Daemon,
    dir: &RunDirectory,
    fixtures: &[Metainfo],
    seeder: bool,
) -> Result<(), HarnessError> {
    for meta in fixtures {
        let file = format!("{}.torrent", meta.name);
        fs::write(dir.path().join("downloads").join(&file), &meta.bytes)?;
        let result = daemon
            .call(
                "torrent_add",
                json!({
                    "filename":format!("/downloads/{file}"), "paused":true,
                    "download_dir":if seeder {"/downloads/complete"} else {"/tmp"}
                }),
            )
            .await?;
        ensure(
            result
                .pointer("/torrent_added/hash_string")
                .and_then(Value::as_str)
                == Some(meta.hash.as_str()),
            format!("benchmark torrent {} not added", meta.name),
        )?;
    }
    let ids: Vec<_> = fixtures
        .iter()
        .map(|fixture| fixture.hash.as_str())
        .collect();
    let timeout = if seeder {
        Duration::from_secs(900)
    } else {
        Duration::from_secs(90)
    };
    let deadline = Instant::now() + timeout;
    loop {
        let stats = daemon
            .call(
                "torrent_get",
                json!({"ids":ids,"fields":["status","have_valid"]}),
            )
            .await?;
        if rows(&stats)?.len() == ids.len()
            && rows(&stats)?.iter().all(|row| {
                number(row, "status") == Some(0)
                    && (!seeder || number(row, "have_valid") == Some(PAYLOAD_SIZE))
            })
        {
            break;
        }
        ensure(
            Instant::now() < deadline,
            "benchmark torrents did not finish initial verification",
        )?;
        sleep(Duration::from_millis(200)).await;
    }
    for chunk in ids.chunks(10) {
        daemon
            .call("torrent_start_now", json!({"ids": chunk}))
            .await?;
        if !seeder {
            sleep(Duration::from_millis(300)).await;
        }
    }
    Ok(())
}

pub(super) async fn await_ready(daemon: &mut Daemon, torrents: usize) -> Result<(), HarnessError> {
    let deadline = Instant::now() + Duration::from_secs(120);
    let args = json!({"fields":["peers_connected","status","downloaded_ever"]});
    loop {
        let stats = daemon.call("torrent_get", args.clone()).await?;
        let entries = rows(&stats)?;
        let dl: u64 = entries
            .iter()
            .filter_map(|r| number(r, "downloaded_ever"))
            .sum();
        let warmed = torrents != STEADY_TORRENTS || dl >= 128 * 1024 * 1024;
        if entries.len() == torrents
            && warmed
            && entries.iter().all(|row| {
                number(row, "peers_connected") == Some(2)
                    && (torrents != STEADY_TORRENTS || number(row, "status") == Some(4))
            })
        {
            return Ok(());
        }
        ensure(
            Instant::now() < deadline,
            format!("bench timeout at {torrents}"),
        )?;
        sleep(Duration::from_millis(200)).await;
    }
}

pub(super) fn number(row: &Value, field: &str) -> Option<u64> {
    row.get(field).and_then(Value::as_u64)
}

pub(super) fn rows(value: &Value) -> Result<&[Value], HarnessError> {
    value
        .get("torrents")
        .and_then(Value::as_array)
        .map(Vec::as_slice)
        .ok_or_else(|| error("missing benchmark torrent rows"))
}

fn endpoint(daemon: &Daemon) -> Result<SocketAddrV4, HarnessError> {
    let address: Ipv4Addr = docker(Command::new("docker").args([
        "inspect",
        "--format",
        "{{range .NetworkSettings.Networks}}{{.IPAddress}}{{end}}",
        daemon.name(),
    ]))?
    .parse()
    .map_err(error)?;
    ensure(
        address.octets().starts_with(&[10, 203, 0]),
        "seeder is outside the private fixture bridge",
    )?;
    Ok(SocketAddrV4::new(address, 51413))
}

pub(super) fn rpc_endpoint(name: &str) -> Result<SocketAddr, HarnessError> {
    if let Ok(raw) = docker(Command::new("docker").args(["port", name, "9091/tcp"]))
        && let Some(first) = raw.lines().next()
        && let Ok(addr) = first.trim().parse::<SocketAddr>()
    {
        ensure(
            addr.ip().is_loopback(),
            "daemon published RPC outside loopback",
        )?;
        return Ok(addr);
    }
    let ip: IpAddr = docker(Command::new("docker").args([
        "inspect",
        "--format",
        "{{range .NetworkSettings.Networks}}{{.IPAddress}}{{end}}",
        name,
    ]))?
    .parse()
    .map_err(error)?;
    ensure(
        !ip.is_unspecified() && !ip.is_multicast(),
        "daemon container IP is unusable",
    )?;
    Ok(SocketAddr::new(ip, 9091))
}
