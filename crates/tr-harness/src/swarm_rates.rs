//! Bandwidth limit rounds and whole-tick sampling for each daemon.

use std::time::{Duration, Instant};

use serde_json::{Value, json};

use super::matrix::{Kind, Node, Round, Trace};
use super::rpc::Rpc;
use super::runtime::Swarm;
use super::transfer::entry;
use super::{Data, Result, ensure, fail};
use Node::{Product1 as P1, Reference1 as R1, Reference2 as R2};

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
    for (index, (seeders, leechers)) in sides.into_iter().enumerate() {
        // Keep one N=1 control rate and run the full matrix with two remote peers.
        let take = if index == 2 { RATES.len() } else { 1 };
        rounds.extend(RATES.into_iter().take(take).map(|trace| Round {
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
    for &node in nodes {
        // Measure the unchanged workload after a real daemon restart; no limits are reapplied.
        let before = entry(swarm, node, data, &[field, "peers_connected"])?;
        let bytes_before = before
            .get(field)
            .and_then(Value::as_u64)
            .ok_or_else(|| fail("invalid pre-restart rate counter"))?;
        swarm.stop(node)?;
        swarm.start(node)?;
        super::runtime::wait(Duration::from_secs(30), || {
            let row = entry(swarm, node, data, &[field, "peers_connected"])?;
            let connected = row
                .get("peers_connected")
                .and_then(Value::as_u64)
                .is_some_and(|peers| peers > 0);
            let progressed = row
                .get(field)
                .and_then(Value::as_u64)
                .is_some_and(|bytes| bytes > bytes_before);
            Ok(connected && progressed)
        })?;
        let reply = swarm.rpc(
            node,
            "swarm_measure",
            &json!({"hash":data.hash,"field":field}),
        )?;
        let rate = reply
            .as_f64()
            .ok_or_else(|| fail("rate was not measured"))?;
        let expected = f64::from(limit.expected) * 1000.0;
        ensure(
            (expected * 0.95..=expected * 1.05).contains(&rate),
            format!(
                "{}: {rate:.0} B/s, expected {expected:.0} B/s",
                node.service()
            ),
        )?;
    }
    Ok(())
}

pub(super) async fn fixture_rpc(mut rpc: Rpc, method: &str, params: &Value) -> Result<Value> {
    if method == "swarm_measure" {
        sample(&mut rpc, params).await
    } else {
        rpc.call(method, params).await
    }
}

async fn sample(rpc: &mut Rpc, params: &Value) -> Result<Value> {
    let hash = params
        .get("hash")
        .and_then(Value::as_str)
        .ok_or_else(|| fail("missing rate torrent"))?;
    let field = params
        .get("field")
        .and_then(Value::as_str)
        .filter(|name| matches!(*name, "uploaded_ever" | "downloaded_ever"))
        .ok_or_else(|| fail("invalid rate counter"))?;
    let args = json!({"ids":[hash],"fields":[field,"percent_done"]});
    tokio::time::sleep(Duration::from_secs(4)).await;
    let start = Instant::now();
    let mut samples = Vec::new();
    loop {
        let stats = rpc.call("torrent_get", &args).await?;
        let torrent = stats
            .pointer("/torrents/0")
            .ok_or_else(|| fail("rate torrent not found"))?;
        ensure(
            torrent
                .get("percent_done")
                .and_then(Value::as_f64)
                .is_some_and(|value| value < 1.0)
                || field == "uploaded_ever",
            "transfer completed before rate measurement",
        )?;
        let bytes = torrent
            .get(field)
            .and_then(Value::as_u64)
            .ok_or_else(|| fail("invalid rate counter"))?;
        samples.push((start.elapsed().as_secs_f64(), bytes));
        if start.elapsed() >= Duration::from_secs(8) {
            break;
        }
        tokio::time::sleep(Duration::from_millis(20)).await;
    }
    Ok(json!(tick_aligned(&samples).ok_or_else(|| {
        let first = samples.first().copied().unwrap_or((0.0, 0));
        let last = samples.last().copied().unwrap_or((0.0, 0));
        let edges = collect_edges(&samples);
        fail(format!(
            "bandwidth window contained no aligned 500 ms ticks (n={}, first={first:?}, last={last:?}, edges={edges:?})",
            samples.len()
        ))
    })?))
}

fn collect_edges(samples: &[(f64, u64)]) -> Vec<(f64, u64)> {
    let Some(&(mut increased, _)) = samples.first() else {
        return Vec::new();
    };
    let mut edges = Vec::new();
    for pair in samples.windows(2) {
        if let [(previous_time, previous_bytes), (time, bytes)] = pair
            && bytes > previous_bytes
        {
            if time - increased >= 0.15 {
                edges.push((*previous_time, *previous_bytes));
            }
            increased = *time;
        }
    }
    edges
}

fn tick_aligned(samples: &[(f64, u64)]) -> Option<f64> {
    let edges = collect_edges(samples);
    let (&(start, bytes), rest) = edges.split_first()?;
    let &(end, final_bytes) = rest.iter().min_by(|a, b| {
        (a.0 - start - 6.0)
            .abs()
            .total_cmp(&(b.0 - start - 6.0).abs())
    })?;
    let span = end - start;
    let ticks = (span / 0.5).round();
    (ticks >= 11.0 && (span - ticks * 0.5).abs() <= 0.15)
        .then(|| (final_bytes - bytes) as f64 / span)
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
