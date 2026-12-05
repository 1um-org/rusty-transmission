//! Expected peer RPCs and topology checks for swarm rate sampling.

use std::net::SocketAddr;

use serde_json::Value;

use super::super::{Result, Rpc, ensure, fail};

pub(super) fn parse(params: &Value) -> Result<(Vec<Rpc>, Vec<String>)> {
    let nodes = params
        .get("peer_nodes")
        .and_then(Value::as_array)
        .ok_or_else(|| fail("missing rate peer nodes"))?;
    ensure(
        matches!(nodes.len(), 1 | 2),
        "rate sample expects remote peers",
    )?;
    let mut ips = Vec::with_capacity(nodes.len());
    let rpcs = nodes
        .iter()
        .map(|peer| {
            let address = peer
                .get("address")
                .and_then(Value::as_str)
                .ok_or_else(|| fail("invalid rate peer address"))?
                .parse::<SocketAddr>()
                .map_err(|error| fail(format!("invalid peer socket: {error}")))?;
            ips.push(address.ip().to_string());
            let legacy = peer
                .get("legacy")
                .and_then(Value::as_bool)
                .ok_or_else(|| fail("invalid peer RPC dialect"))?;
            Ok(Rpc::new(address, legacy))
        })
        .collect::<Result<Vec<_>>>()?;
    Ok((rpcs, ips))
}

pub(super) fn check_topology(torrent: &Value, expected: &[String]) -> Result<()> {
    let peers = torrent
        .get("peers")
        .and_then(Value::as_array)
        .ok_or_else(|| fail("N=2 torrent has no peer list"))?;
    let count = torrent
        .get("peers_connected")
        .and_then(Value::as_u64)
        .ok_or_else(|| fail("N=2 torrent has no connection count"))?;
    let mut actual = peers
        .iter()
        .map(|peer| {
            peer.get("address")
                .and_then(Value::as_str)
                .map(str::to_owned)
                .ok_or_else(|| fail("N=2 peer has no address"))
        })
        .collect::<Result<Vec<_>>>()?;
    let mut expected = expected.to_vec();
    actual.sort_unstable();
    expected.sort_unstable();
    ensure(
        actual == expected && count == expected.len() as u64,
        "N=2 rate torrent has unexpected peers",
    )
}
