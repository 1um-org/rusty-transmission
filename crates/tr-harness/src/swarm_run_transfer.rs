//! Transfer real payloads between the selected daemon roles and check wire evidence.
use std::fs;
use std::io::{self, Write};
use std::path::{Path, PathBuf};
use std::thread;
use std::time::{Duration, SystemTime, UNIX_EPOCH};

use serde_json::{Value, json};

use super::matrix::{Case, Kind, Node, Payload, Round, Trace};
use super::rpc::{FIELDS, assert_fields};
use super::runtime::{DOWNLOADS, Swarm, wait};
use super::{Data, Result, ensure, fail, fixture, rates, storage};

pub(super) fn run_cases(cases: &[Case]) -> Result<()> {
    let root = std::env::var_os("RUSTY_SHARED_DIR")
        .map(PathBuf::from)
        .unwrap_or_else(std::env::temp_dir)
        .canonicalize()?;
    for &case in cases {
        writeln!(io::stdout(), "swarm {}", case.name)?;
        for (index, round) in case.rounds().into_iter().enumerate() {
            let stamp = SystemTime::now()
                .duration_since(UNIX_EPOCH)
                .map_err(io::Error::other)?;
            let name = format!("trswarm-{}-{:x}", std::process::id(), stamp.as_nanos());
            let work = root.join(&name);
            fs::create_dir(&work)?;
            let result = run_round(&name, &work, case, round, index, 0);
            let cleanup = fs::remove_dir_all(&work);
            result.map_err(|error| fail(format!("{} round {}: {error}", case.name, index + 1)))?;
            cleanup?;
        }
    }
    Ok(())
}

fn wait_at(stage: &str, timeout: Duration, poll: impl FnMut() -> Result<bool>) -> Result<()> {
    wait(timeout, poll).map_err(|err| fail(format!("{stage}: {err}")))
}

pub(super) fn run_round(name: &str, work: &Path, case: Case, round: Round, index: usize, subnet: u8) -> Result<()> {
    let data = Data::create(work, "fixture", case.kind, round.trace, index as u64 + 1, subnet)?;
    let seeders = if round.trace == Trace::Webseed(false) {
        &[]
    } else {
        round.seeders
    };
    let nodes: Vec<_> = seeders.iter().chain(round.leechers).copied().collect();
    storage::stage_fixture(work, case, round, subnet)?;
    let swarm = Swarm::setup(name, work, nodes.iter().copied(), subnet)?;
    for &node in &nodes {
        let seed = seeders.contains(&node);
        let mut settings = baseline(case.kind, round.trace, seed);
        storage::configure(case.kind, round.trace, &mut settings, subnet);
        let bootstrap = match case.kind {
            Kind::Dht => Some(
                (7001..=7012)
                    .map(|port| format!("{} {port}\n", fixture(subnet)))
                    .collect::<String>(),
            ),
            Kind::DhtDaemons => Some(
                nodes
                    .iter()
                    .filter(|&&other| other != node)
                    .map(|other| format!("{} 51413\n", other.ip(subnet)))
                    .collect(),
            ),
            _ => None,
        };
        swarm.stage(node, settings, seed.then_some(&data), bootstrap.as_deref())?;
        swarm.start(node)?;
        storage::apply_started(&swarm, node, round.trace, seed)?;
    }
    for &seed in seeders {
        add(&swarm, seed, &data, false, true)?;
        wait_at("seed checked", Duration::from_secs(60), || {
            checked(&swarm, seed, &data, Some(data.size))
        })?;
        if case.kind == Kind::SpeedUp
            && let Trace::Limit(limit) = round.trace
        {
            rates::configure_limit(&swarm, seed, &data, limit, "up", "upload")?;
        }
        start(&swarm, seed, &data)?;
    }
    if case.kind == Kind::Dht {
        wait_at("dht stored", Duration::from_secs(150), || {
            Ok(swarm
                .http(7000, "/stats")?
                .pointer(&format!("/stored/{}", data.hash))
                .is_some_and(|peers| peers.as_array().is_some_and(|peers| !peers.is_empty())))
        })?;
    }
    for (position, &leech) in round.leechers.iter().enumerate() {
        if case.kind == Kind::Pex
            && position == 1
            && let Some(&bridge) = round.leechers.first()
        {
            wait_at("pex bridge", Duration::from_secs(45), || {
                let row = entry(&swarm, bridge, &data, &["peers_connected"])?;
                Ok(row
                    .get("peers_connected")
                    .and_then(Value::as_u64)
                    .is_some_and(|n| n > 0))
            })?;
        }
        let magnet = round.trace == Trace::Magnet;
        if case.kind == Kind::Watch {
            storage::watch_add(&swarm, leech, &data)?;
        } else {
            let auto = case.kind == Kind::Core && round.trace == Trace::Payload(Payload::Tiny);
            // Core/tiny adds unpaused and must auto-start without torrent_start.
            add(&swarm, leech, &data, magnet, !magnet && !auto)?;
            if !magnet && !auto {
                wait_at("leech checked", Duration::from_secs(45), || {
                    checked(&swarm, leech, &data, None)
                })?;
                storage::before_start(&swarm, leech, &data, case.kind, round.trace)?;
                start(&swarm, leech, &data)?;
            }
        }
    }
    if let Some(observation) = super::rpc::negative(case.kind, round.trace) {
        let deadline = std::time::Instant::now() + observation;
        while std::time::Instant::now() < deadline {
            for &node in round.leechers {
                let row = entry(
                    &swarm,
                    node,
                    &data,
                    &["peers_connected", "have_valid", "corrupt_ever"],
                )?;
                ensure(
                    row.get("peers_connected") == Some(&json!(0))
                        && row.get("have_valid") == Some(&json!(0))
                        && row.get("corrupt_ever") == Some(&json!(0)),
                    format!("expected no peer connection: {row}"),
                )?;
            }
            thread::sleep(Duration::from_secs(1));
        }
    } else {
        rates::measure(&swarm, &data, case.kind, round)?;
        let mut peaks = vec![serde_json::Map::new(); nodes.len()];
        wait_at("leech transfer", Duration::from_secs(250), || {
            let mut all = true;
            for (&node, peak) in nodes.iter().zip(peaks.iter_mut()) {
                let row = entry(
                    &swarm,
                    node,
                    &data,
                    &["have_valid", "total_size", "corrupt_ever", "peers_from"],
                )?;
                if let Some(pf) = row.get("peers_from").and_then(Value::as_object) {
                    for (k, v) in pf {
                        if let Some(n) = v.as_u64() {
                            let cur = peak.get(k).and_then(Value::as_u64).unwrap_or(0);
                            if n > cur {
                                peak.insert(k.clone(), json!(n));
                            }
                        }
                    }
                }
                if round.leechers.contains(&node) {
                    ensure(
                        row.get("corrupt_ever") == Some(&json!(0)),
                        format!("corrupt bytes on {}: {row}", node.service()),
                    )?;
                    all &= row.get("have_valid") == Some(&json!(data.size))
                        && row.get("total_size") == Some(&json!(data.size));
                }
            }
            Ok(all)
        })?;
        for (position, &leech) in round.leechers.iter().enumerate() {
            assert_fields(&entry(&swarm, leech, &data, &FIELDS)?, &data.hash)?;
            let route = if case.kind == Kind::Pex && position == 0 {
                Kind::Trackers
            } else {
                case.kind
            };
            let source_map = if let Some(field) = match route {
                Kind::Lpd => Some("from_lpd"),
                Kind::Pex if case.name == "u7-pex-rs-sends" => Some("from_pex"),
                Kind::Trackers | Kind::Udp | Kind::Utp => Some("from_tracker"),
                _ => None,
            } {
                let total: u64 = peaks
                    .iter()
                    .filter_map(|m| m.get(field).and_then(Value::as_u64))
                    .sum();
                json!({ field: total })
            } else {
                let row = peaks.get(seeders.len() + position).cloned();
                Value::Object(row.unwrap_or_default())
            };
            super::rpc::assert_route(&swarm, &data, route, round.trace, &source_map)?;
            verify_files(&swarm, leech, work, DOWNLOADS, &data)?;
            storage::after_transfer(&swarm, leech, work, &data, case.kind)?;
        }
    }
    for &seed in seeders {
        verify_files(&swarm, seed, work, DOWNLOADS, &data)?;
        if round.trace == Trace::Webseed(true) {
            super::rpc::assert_uploaded(&swarm, seed, &data)?;
        }
    }
    swarm.stop_all()?;
    swarm.finish()
}

pub(super) fn entry(swarm: &Swarm, node: Node, data: &Data, fields: &[&str]) -> Result<Value> {
    let reply = swarm.rpc(
        node,
        "torrent_get",
        &json!({"ids":[data.hash], "fields":fields}),
    )?;
    Ok(reply.pointer("/torrents/0").cloned().unwrap_or(Value::Null))
}

pub(super) fn verify_files(
    swarm: &Swarm,
    node: Node,
    _work: &Path,
    remote: &str,
    data: &Data,
) -> Result<()> {
    let paths: Vec<_> = data.files.iter().map(|(path, _)| format!("{remote}/{path}")).collect();
    let mut args = vec!["sha256sum", "-z", "--"];
    args.extend(paths.iter().map(String::as_str));
    let output = swarm.exec(node, &args)?;
    for (record, (path, digest)) in output.split(|byte| *byte == 0).filter(|record| !record.is_empty()).zip(&data.files) {
        let text = std::str::from_utf8(record).map_err(io::Error::other)?;
        let actual = text.split_whitespace().next().unwrap_or_default();
        let expected = digest.iter().map(|byte| format!("{byte:02x}")).collect::<String>();
        ensure(actual == expected, format!("{} SHA-256 mismatch for {path}", node.service()))?;
    }
    ensure(output.iter().filter(|byte| **byte == 0).count() == data.files.len(), "sha256sum returned an incomplete file set")?;
    Ok(())
}

fn checked(swarm: &Swarm, node: Node, data: &Data, size: Option<u64>) -> Result<bool> {
    let row = entry(swarm, node, data, &["status", "have_valid"])?;
    Ok(row.get("status").and_then(Value::as_u64) == Some(0)
        && size.is_none_or(|size| row.get("have_valid").and_then(Value::as_u64) == Some(size)))
}

fn add(swarm: &Swarm, node: Node, data: &Data, magnet: bool, paused: bool) -> Result<()> {
    let source = if magnet {
        format!(
            "magnet:?xt=urn:btih:{}&tr=http%3A%2F%2F{}%3A6969%2Fannounce",
            data.hash
            , fixture(swarm.subnet)
        )
    } else {
        swarm.push(node, &data.torrent, "/tmp/fixture.torrent")?;
        "/tmp/fixture.torrent".into()
    };
    let reply = swarm.rpc(
        node,
        "torrent_add",
        &json!({"filename":source, "paused":paused,
        "download_dir":DOWNLOADS, "labels":["swarm"]}),
    )?;
    ensure(
        reply
            .pointer("/torrent_added/hash_string")
            .or_else(|| reply.pointer("/torrent_duplicate/hash_string"))
            .and_then(Value::as_str)
            == Some(data.hash.as_str()),
        format!("unexpected torrent_add response: {reply}"),
    )
}

fn start(swarm: &Swarm, node: Node, data: &Data) -> Result<()> {
    swarm.rpc(node, "torrent_start", &json!({"ids":[data.hash]}))?;
    Ok(())
}

fn baseline(kind: Kind, trace: Trace, seed: bool) -> Value {
    let (transports, encryption) = match trace {
        Trace::Transport { .. } => (&["tcp"][..], "preferred"),
        Trace::Encryption {
            seeder, leecher, ..
        } => (&["tcp"][..], if seed { seeder } else { leecher }),
        _ if kind == Kind::Utp => (&["utp"][..], "allowed"),
        _ => (&["tcp"][..], "allowed"),
    };
    json!({
        "download_dir": DOWNLOADS, "incomplete_dir_enabled":false, "rename_partial_files":true,
        "watch_dir":"/watch", "watch_dir_enabled":kind == Kind::Watch, "peer_port":51413,
        "rpc_bind_address":"0.0.0.0", "rpc_whitelist_enabled":false,
        "rpc_host_whitelist_enabled":false, "rpc_authentication_required":false,
        "rpc_enabled":true, "preferred_transports":transports, "utp_enabled":transports.contains(&"utp"),
        "dht_enabled":matches!(kind,Kind::Dht | Kind::DhtDaemons), "lpd_enabled":kind == Kind::Lpd,
        "pex_enabled":kind == Kind::Pex, "port_forwarding_enabled":false, "encryption":encryption,
        "speed_limit_up_enabled":seed && matches!(kind,Kind::Limit | Kind::Light | Kind::Pex), "speed_limit_up":if kind == Kind::Pex { 400 } else { 4000 },
    })
}
