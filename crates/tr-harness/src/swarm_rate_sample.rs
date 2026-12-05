//! Concurrent peer and aggregate counter sampling for rate tests.

use std::net::SocketAddr;
use std::time::{Duration, Instant};

use serde_json::{Value, json};

use super::{Result, Rpc, ensure, fail};
#[path = "swarm_rate_peers.rs"]
mod peers;

pub(super) async fn sample(rpc: &mut Rpc, params: &Value) -> Result<Value> {
    let hash = params
        .get("hash")
        .and_then(Value::as_str)
        .ok_or_else(|| fail("missing rate torrent"))?;
    let field = params
        .get("field")
        .and_then(Value::as_str)
        .filter(|name| matches!(*name, "uploaded_ever" | "downloaded_ever"))
        .ok_or_else(|| fail("invalid rate counter"))?;
    let (mut peer_rpcs, peer_ips) = peers::parse(params)?;
    let peer_field = if field == "uploaded_ever" {
        "downloaded_ever"
    } else {
        "uploaded_ever"
    };
    let fields = if peer_ips.len() == 2 {
        vec![field, "percent_done", "peers", "peers_connected"]
    } else {
        vec![field, "percent_done"]
    };
    let args = json!({"ids":[hash],"fields":fields});
    let peer_args = json!({"ids":[hash],"fields":[peer_field]});
    tokio::time::sleep(Duration::from_secs(4)).await;
    let start = Instant::now();
    let mut samples = Vec::new();
    let mut peer_samples = Vec::new();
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
        if peer_ips.len() == 2 {
            peers::check_topology(torrent, &peer_ips)?;
        }
        let mut peer_counters = Vec::with_capacity(peer_rpcs.len());
        for peer in &mut peer_rpcs {
            let count = peer
                .call("torrent_get", &peer_args)
                .await?
                .pointer("/torrents/0")
                .and_then(|row| row.get(peer_field))
                .and_then(Value::as_u64)
                .ok_or_else(|| fail("invalid remote rate counter"))?;
            peer_counters.push(count);
        }
        samples.push((start.elapsed().as_secs_f64(), bytes));
        peer_samples.push(peer_counters);
        if start.elapsed() >= Duration::from_secs(8) {
            break;
        }
        tokio::time::sleep(Duration::from_millis(100)).await;
    }
    let (rate, first, last) = super::tick_window(&samples)?;
    let shared_before = samples
        .get(first)
        .map(|sample| sample.1)
        .ok_or_else(|| fail("missing initial aggregate counter"))?;
    let shared_after = samples
        .get(last)
        .map(|sample| sample.1)
        .ok_or_else(|| fail("missing final aggregate counter"))?;
    let total = shared_after
        .checked_sub(shared_before)
        .ok_or_else(|| fail("aggregate rate counter reset inside measurement"))?;
    let before = peer_samples
        .get(first)
        .ok_or_else(|| fail("missing initial remote counters"))?;
    let after = peer_samples
        .get(last)
        .ok_or_else(|| fail("missing final remote counters"))?;
    for (index, (before, after)) in before.iter().zip(after).enumerate() {
        let delta = after
            .checked_sub(*before)
            .ok_or_else(|| fail("remote rate counter reset inside measurement"))?;
        ensure(
            u128::from(delta) * 10 >= u128::from(total),
            format!("peer {index} contributed less than 10% of aggregate rate window"),
        )?;
    }
    Ok(json!(rate))
}
