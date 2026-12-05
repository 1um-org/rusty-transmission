//! Bandwidth limit rounds and whole-tick sampling for each daemon.

use std::time::Duration;

use serde_json::{Value, json};

use super::matrix::{Kind, Node, Round, Trace};
use super::rpc::Rpc;
use super::runtime::Swarm;
use super::transfer::entry;
use super::{Data, Result, ensure, fail};
use Node::{Product1 as P1, Reference1 as R1, Reference2 as R2};
#[path = "swarm_rate_sample.rs"]
mod rate_sample;

type Pair = (&'static [Node], &'static [Node]);

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) struct Limit {
    pub session: Option<u32>,
    pub torrent: Option<u32>,
    pub alternate: Option<u32>,
    pub group: Option<u32>,
    pub honor_session: bool,
    pub expected: u32,
}

const fn limit(
    session: u32,
    torrent: u32,
    alternate: u32,
    group: u32,
    honor_session: bool,
    expected: u32,
) -> Trace {
    const fn enabled(value: u32) -> Option<u32> {
        if value == 0 { None } else { Some(value) }
    }
    Trace::Limit(Limit {
        session: enabled(session),
        torrent: enabled(torrent),
        alternate: enabled(alternate),
        group: enabled(group),
        honor_session,
        expected,
    })
}

const RATES: [Trace; 7] = [
    limit(1000, 0, 0, 0, true, 1000),
    limit(0, 800, 0, 0, true, 800),
    limit(0, 0, 600, 0, true, 600),
    limit(0, 0, 0, 700, true, 700),
    limit(900, 500, 0, 0, true, 500),
    limit(400, 0, 0, 700, true, 400),
    limit(400, 0, 0, 700, false, 700),
];

pub(super) fn rounds(kind: Kind) -> Vec<Round> {
    let sides: [Pair; 3] = if kind == Kind::SpeedUp {
        [(&[P1], &[R2]), (&[R1], &[R2]), (&[P1], &[R1, R2])]
    } else {
        [(&[R2], &[P1]), (&[R2], &[R1]), (&[R1, R2], &[P1])]
    };
    let mut rounds = Vec::new();
    for (seeders, leechers) in sides {
        // Run each rate on both single-peer controls and the two-peer topology.
        rounds.extend(RATES.into_iter().map(|trace| Round {
            seeders,
            leechers,
            trace,
        }));
    }
    rounds
}

pub(super) fn configure_limit(
    swarm: &Swarm<'_, '_>,
    node: Node,
    data: &Data,
    limit: Limit,
    short: &str,
    long: &str,
) -> Result<()> {
    swarm.rpc(
        node,
        "session_set",
        &json!({
            (format!("speed_limit_{short}_enabled")):limit.session.is_some(),
            (format!("speed_limit_{short}")):limit.session.unwrap_or(1000),
            (format!("alt_speed_{short}")):limit.alternate.unwrap_or(600),
            "alt_speed_enabled":limit.alternate.is_some(),
        }),
    )?;
    if let Some(group) = limit.group {
        swarm.rpc(
            node,
            "group_set",
            &json!({"name":"swarm-rate", "honors_session_limits":limit.honor_session,
            (format!("speed_limit_{short}")):group, (format!("speed_limit_{short}_enabled")):true}),
        )?;
    }
    swarm.rpc(
        node,
        "torrent_set",
        &json!({"ids":[data.hash],
            (format!("{long}_limited")):limit.torrent.is_some(),
            (format!("{long}_limit")):limit.torrent.unwrap_or(800),
            "group":if limit.group.is_some() {"swarm-rate"} else {""}
        }),
    )?;
    Ok(())
}

pub(super) fn measure(swarm: &Swarm<'_, '_>, data: &Data, kind: Kind, round: Round) -> Result<()> {
    let Trace::Limit(limit) = round.trace else {
        return Ok(());
    };
    for &leech in round.leechers {
        super::runtime::wait(Duration::from_secs(60), || {
            let row = entry(swarm, leech, data, &["have_valid"])?;
            Ok(row
                .get("have_valid")
                .and_then(Value::as_u64)
                .is_some_and(|have| have > 0))
        })?;
    }
    let (nodes, field) = if kind == Kind::SpeedUp {
        (round.seeders, "uploaded_ever")
    } else {
        (round.leechers, "downloaded_ever")
    };
    let remote_nodes = if kind == Kind::SpeedUp {
        round.leechers
    } else {
        round.seeders
    };
    let peer_nodes = remote_nodes;
    for &node in nodes {
        assert_rate(
            swarm,
            node,
            data,
            field,
            limit.expected,
            peer_nodes,
            swarm.subnet,
        )?;
        swarm.stop(node)?;
        swarm.start(node)?;
        let mut baseline = None;
        super::runtime::wait(Duration::from_secs(30), || {
            let row = entry(swarm, node, data, &[field, "peers_connected"])?;
            if row.is_null() {
                return Ok(false);
            }
            let connected = row
                .get("peers_connected")
                .and_then(Value::as_u64)
                .is_some_and(|peers| peers >= peer_nodes.len() as u64);
            let bytes = row
                .get(field)
                .and_then(Value::as_u64)
                .ok_or_else(|| fail("invalid post-restart rate counter"))?;
            let start = *baseline.get_or_insert(bytes);
            Ok(connected && bytes > start)
        })?;
        assert_rate(
            swarm,
            node,
            data,
            field,
            limit.expected,
            peer_nodes,
            swarm.subnet,
        )?;
    }
    Ok(())
}

fn assert_rate(
    swarm: &Swarm,
    node: Node,
    data: &Data,
    field: &str,
    expected: u32,
    peer_nodes: &[Node],
    subnet: u8,
) -> Result<()> {
    let params = json!({
        "hash": data.hash,
        "field": field,
        "peer_nodes": peer_nodes
            .iter()
            .map(|peer| json!({
                "address": format!("{}:9091", peer.ip(subnet)),
                "legacy": peer.reference()
            }))
            .collect::<Vec<_>>()
    });
    let reply = swarm.rpc(node, "swarm_measure", &params)?;
    let rate = reply
        .as_f64()
        .ok_or_else(|| fail("rate was not measured"))?;
    let expected = f64::from(expected) * 1000.0;
    ensure(
        (expected * 0.95..=expected * 1.05).contains(&rate),
        format!(
            "{}: {rate:.0} B/s, expected {expected:.0} B/s",
            node.service()
        ),
    )
}

pub(super) async fn fixture_rpc(mut rpc: Rpc, method: &str, params: &Value) -> Result<Value> {
    if method == "swarm_measure" {
        rate_sample::sample(&mut rpc, params).await
    } else {
        rpc.call(method, params).await
    }
}

fn collect_edges(samples: &[(f64, u64)]) -> Vec<(f64, u64, usize)> {
    let Some(&(mut increased, _)) = samples.first() else {
        return Vec::new();
    };
    let mut edges = Vec::new();
    for (index, pair) in samples.windows(2).enumerate() {
        if let [(previous_time, previous_bytes), (time, bytes)] = pair
            && bytes > previous_bytes
        {
            if time - increased >= 0.15 {
                edges.push((*previous_time, *previous_bytes, index));
            }
            increased = *time;
        }
    }
    edges
}

#[cfg(test)]
fn tick_aligned(samples: &[(f64, u64)]) -> Option<f64> {
    tick_aligned_window(samples).map(|(rate, _, _)| rate)
}

fn tick_aligned_window(samples: &[(f64, u64)]) -> Option<(f64, usize, usize)> {
    let edges = collect_edges(samples);
    let (&(start, bytes, start_index), rest) = edges.split_first()?;
    let &(end, final_bytes, end_index) = rest.iter().min_by(|a, b| {
        (a.0 - start - 6.0)
            .abs()
            .total_cmp(&(b.0 - start - 6.0).abs())
    })?;
    let span = end - start;
    let ticks = (span / 0.5).round();
    (ticks >= 11.0 && (span - ticks * 0.5).abs() <= 0.15)
        .then(|| ((final_bytes - bytes) as f64 / span, start_index, end_index))
}

fn tick_window(samples: &[(f64, u64)]) -> Result<(f64, usize, usize)> {
    tick_aligned_window(samples)
        .ok_or_else(|| fail("bandwidth window contained no aligned 500 ms ticks"))
}

#[cfg(test)]
mod tests {
    use super::tick_aligned;

    #[test]
    fn accepts_whole_bursts_and_rejects_unaligned_samples() {
        let samples: Vec<_> = (0..=800)
            .map(|n| {
                let pitch = n / 50;
                (
                    f64::from(n) / 100.0,
                    u64::try_from(pitch).unwrap_or_default() * 250_000,
                )
            })
            .collect();
        assert!(tick_aligned(&samples).is_some_and(|rate| (rate - 500_000.0).abs() < 1.0));
        assert_eq!(
            tick_aligned(&[(0.0, 0), (0.1, 1), (0.2, 2), (0.3, 3)]),
            None
        );
    }
}
