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

const UNLIMITED: Limit = Limit {
    session: None,
    torrent: None,
    alternate: None,
    group: None,
    honor_session: true,
    expected: 0,
};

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
        })
        .map_err(|err| fail(format!("rate pre-sample ({}): {err}", leech.service())))?;
    }
    let (nodes, peer_nodes, field, short, long) = if kind == Kind::SpeedUp {
        (
            round.seeders,
            round.leechers,
            "uploaded_ever",
            "up",
            "upload",
        )
    } else {
        (
            round.leechers,
            round.seeders,
            "downloaded_ever",
            "down",
            "download",
        )
    };
    for &node in nodes {
        assert_rate(
            swarm,
            node,
            data,
            field,
            limit.expected,
            peer_nodes,
            swarm.subnet,
        )
        .map_err(|err| fail(format!("pre-restart rate ({}): {err}", node.service())))?;
        swarm.stop(node)?;
        if node.reference() && limit.group.is_some() {
            swarm.normalize_reference_groups(node)?;
        }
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
        })
        .map_err(|err| {
            let diag = entry(
                swarm,
                node,
                data,
                &["status", "error", "error_string", "peers_connected", field],
            )
            .ok();
            fail(format!(
                "rate post-restart ({}): {err} ({diag:?})",
                node.service()
            ))
        })?;
        assert_rate(
            swarm,
            node,
            data,
            field,
            limit.expected,
            peer_nodes,
            swarm.subnet,
        )
        .map_err(|err| fail(format!("post-restart rate ({}): {err}", node.service())))?;
        // Both pre- and post-restart rate assertions passed; drain the rest of the 96 MiB payload.
        configure_limit(swarm, node, data, UNLIMITED, short, long)?;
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
