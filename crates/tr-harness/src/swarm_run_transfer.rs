//! Transfer real payloads between the selected daemon roles and check wire evidence.
use std::{io, path::Path, thread, time::Duration};

use super::matrix::{Case, Kind, Node, Payload, Round, Trace};
use super::rpc::{FIELDS, assert_fields};
use super::runtime::{DOWNLOADS, Swarm, wait};
use super::runtime_util::transfer_timeout_diag;
use super::transfer_exec::{add, baseline, checked, start};
use super::{Data, Result, ensure, fail, fixture, rates, storage};
use serde_json::{Map, Value, json};

fn wait_at(stage: &str, timeout: Duration, poll: impl FnMut() -> Result<bool>) -> Result<()> {
    wait(timeout, poll).map_err(|err| fail(format!("{stage}: {err}")))
}

#[expect(
    clippy::too_many_lines,
    reason = "one transfer round coordinates setup, observations, and teardown"
)]
pub(super) fn run_round<'scope, 'env: 'scope>(
    name: &str,
    work: &Path,
    (case, round, index, subnet): (Case, Round, usize, u8),
    env: &super::pool_job::PoolEnv<'_>,
    teardown_scope: &'scope std::thread::Scope<'scope, 'env>,
    teardown: super::teardown::SenderTicket,
) -> Result<()> {
    let (seed, cache) = (index as u64 + 1, Some(env.cache));
    let data = Data::create(work, "fixture", case.kind, round.trace, seed, subnet, cache)?;
    let seeders = if round.trace == Trace::Webseed(false) {
        &[]
    } else {
        round.seeders
    };
    let nodes: Vec<_> = seeders.iter().chain(round.leechers).copied().collect();
    storage::stage_fixture(work, case, round, subnet)?;
    let cfg = (subnet, case.kind == Kind::Webseed, env.product_platform);
    let swarm = Swarm::setup(
        name,
        work,
        nodes.iter().copied(),
        cfg,
        teardown_scope,
        teardown,
    )?;
    let stages: Vec<_> = nodes
        .iter()
        .copied()
        .map(|node| {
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
            (node, settings, seed, bootstrap)
        })
        .collect();
    super::ops::stage_all(&swarm, stages, &data)?;
    super::ops::start_all(&swarm, &nodes)?;
    for &node in &nodes {
        storage::apply_started(&swarm, node, round.trace, seeders.contains(&node))?;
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
        super::ops::verify_all(&swarm, seeders, work, DOWNLOADS, &data)?;
    } else {
        rates::measure(&swarm, &data, case.kind, round)?;
        let mut peaks = vec![serde_json::Map::new(); nodes.len()];
        wait_at("leech transfer", Duration::from_secs(250), || {
            let mut all = true;
            let replies = swarm.rpc_nodes(&nodes, "torrent_get", &json!({"ids":[data.hash],"fields":["have_valid","total_size","corrupt_ever","peers_from"]}))?;
            for ((&node, peak), reply) in nodes.iter().zip(peaks.iter_mut()).zip(replies) {
                let row = reply.pointer("/torrents/0").cloned().unwrap_or(Value::Null);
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
        })
        .map_err(|e| transfer_timeout_diag(&swarm, &nodes, &data.hash, e))?;
        for (position, &leech) in round.leechers.iter().enumerate() {
            assert_fields(&entry(&swarm, leech, &data, &FIELDS)?, &data.hash)?;
            let route = if case.kind == Kind::Pex && position == 0 {
                Kind::Trackers
            } else {
                case.kind
            };
            let source_map = route_proof(&peaks, seeders.len() + position, route, case.name);
            super::rpc::assert_route(&swarm, &data, route, round.trace, &source_map)?;
        }
        super::ops::verify_all(&swarm, &nodes, work, DOWNLOADS, &data)?;
        for &leech in round.leechers {
            storage::after_transfer(&swarm, leech, work, &data, case.kind)?;
        }
        if round.trace == Trace::Webseed(true) {
            for &seed in seeders {
                super::rpc::assert_uploaded(&swarm, seed, &data)?;
            }
        }
    }
    super::ops::stop_all(&swarm, &nodes)?;
    swarm.finish()
}

pub(super) fn verify_files(
    swarm: &Swarm<'_, '_>,
    node: Node,
    _work: &Path,
    remote: &str,
    data: &Data,
) -> Result<()> {
    let paths: Vec<_> = data
        .files
        .iter()
        .map(|(p, _)| format!("{remote}/{p}"))
        .collect();
    let mut args = vec!["sha256sum", "-z", "--"];
    args.extend(paths.iter().map(String::as_str));
    let output = swarm.exec(node, &args)?;
    for (record, (path, digest)) in output
        .split(|byte| *byte == 0)
        .filter(|record| !record.is_empty())
        .zip(&data.files)
    {
        let text = std::str::from_utf8(record).map_err(io::Error::other)?;
        let actual = text.split_whitespace().next().unwrap_or_default();
        let expected: String = digest.iter().map(|b| format!("{b:02x}")).collect();
        ensure(
            actual == expected,
            format!("{} SHA-256 mismatch for {path}", node.service()),
        )?;
    }
    ensure(
        output.iter().filter(|byte| **byte == 0).count() == data.files.len(),
        "sha256sum returned an incomplete file set",
    )?;
    Ok(())
}

fn peak_u64(row: Option<&Map<String, Value>>, field: &str) -> u64 {
    row.and_then(|map| map.get(field))
        .and_then(Value::as_u64)
        .unwrap_or(0)
}

fn route_proof(peaks: &[Map<String, Value>], idx: usize, route: Kind, case: &str) -> Value {
    let leech = peaks.get(idx);
    let Some(field) = (match route {
        Kind::Lpd => Some("from_lpd"),
        Kind::Pex if case == "u7-pex-rs-sends" => Some("from_pex"),
        Kind::Trackers | Kind::Udp | Kind::Utp => Some("from_tracker"),
        _ => None,
    }) else {
        return Value::Object(leech.cloned().unwrap_or_default());
    };
    let (direct, incoming) = (peak_u64(leech, field), peak_u64(leech, "from_incoming"));
    let other = peaks
        .iter()
        .enumerate()
        .any(|(i, m)| i != idx && peak_u64(Some(m), field) > 0);
    let effective = if direct > 0 {
        direct
    } else {
        u64::from(incoming > 0 && other)
    };
    json!({ field: effective })
}

pub(super) use super::transfer_exec::entry;

#[cfg(test)]
mod tests {
    use super::*;

    fn row(pairs: &[(&str, u64)]) -> Map<String, Value> {
        pairs.iter().map(|&(k, v)| (k.into(), json!(v))).collect()
    }

    #[test]
    fn route_proof_handles_dial_race_without_blindspot() {
        let seed = row(&[("from_tracker", 1)]);
        let proof = |l, kind, name| route_proof(&[seed.clone(), l], 1, kind, name);
        let raced = row(&[("from_tracker", 0), ("from_incoming", 1)]);
        let disc = row(&[("from_tracker", 0), ("from_incoming", 0)]);
        assert_eq!(
            proof(raced, Kind::Trackers, "u7-trk-rs-to-ref"),
            json!({"from_tracker": 1})
        );
        assert_eq!(
            proof(disc, Kind::Trackers, "u7-trk-rs-to-ref"),
            json!({"from_tracker": 0})
        );
        let dht = [row(&[("from_dht", 1)]), row(&[("from_incoming", 1)])];
        assert_eq!(
            peak_u64(
                route_proof(&dht, 1, Kind::Dht, "dht").as_object(),
                "from_dht"
            ),
            0
        );
    }
}
