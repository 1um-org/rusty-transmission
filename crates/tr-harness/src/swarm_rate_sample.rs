//! Concurrent peer and aggregate counter sampling for rate tests.

use std::time::{Duration, Instant};

use serde_json::{Value, json};

use super::rpc::Rpc;
use super::{Result, ensure, fail};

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
    let ips = params
        .get("peer_ips")
        .and_then(Value::as_array)
        .map(|ips| {
            ips.iter()
                .map(|ip| {
                    ip.as_str()
                        .map(str::to_owned)
                        .ok_or_else(|| fail("invalid rate peer address"))
                })
                .collect::<Result<Vec<_>>>()
        })
        .transpose()?
        .unwrap_or_default();
    ensure(
        ips.is_empty() || ips.len() == 2,
        "rate sample expects two remote peers",
    )?;
    let peer_field = if field == "uploaded_ever" {
        "rate_to_peer"
    } else {
        "rate_to_client"
    };
    let mut fields = vec![field, "percent_done"];
    if !ips.is_empty() {
        fields.push("peers");
    }
    let args = json!({"ids":[hash],"fields":fields});
    tokio::time::sleep(Duration::from_secs(4)).await;
    let start = Instant::now();
    let mut samples = Vec::new();
    let mut peer_active = vec![false; ips.len()];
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
        if !ips.is_empty() {
            let active = peer_rates(torrent, &ips, peer_field)?;
            for (seen, rate) in peer_active.iter_mut().zip(active) {
                *seen |= rate > 0;
            }
        }
        if start.elapsed() >= Duration::from_secs(8) {
            break;
        }
        tokio::time::sleep(Duration::from_millis(20)).await;
    }
    for (ip, active) in ips.iter().zip(peer_active) {
        ensure(
            active,
            format!("peer {ip} had no transfer in aggregate rate window"),
        )?;
    }
    Ok(json!(super::tick_aligned(&samples).ok_or_else(|| {
        let first = samples.first().copied().unwrap_or((0.0, 0));
        let last = samples.last().copied().unwrap_or((0.0, 0));
        let edges = super::collect_edges(&samples);
        fail(format!(
            "bandwidth window contained no aligned 500 ms ticks (n={}, first={first:?}, last={last:?}, edges={edges:?})",
            samples.len()
        ))
    })?))
}

fn peer_rates(torrent: &Value, ips: &[String], field: &str) -> Result<Vec<u64>> {
    let peers = torrent
        .get("peers")
        .and_then(Value::as_array)
        .ok_or_else(|| fail("rate torrent has no peer rates"))?;
    ips.iter()
        .map(|ip| {
            peers
                .iter()
                .filter(|peer| peer.get("address").and_then(Value::as_str) == Some(ip))
                .try_fold(0u64, |total, peer| {
                    let rate = peer
                        .get(field)
                        .and_then(Value::as_u64)
                        .ok_or_else(|| fail("invalid peer rate"))?;
                    total
                        .checked_add(rate)
                        .ok_or_else(|| fail("peer rate sum overflow"))
                })
        })
        .collect()
}
