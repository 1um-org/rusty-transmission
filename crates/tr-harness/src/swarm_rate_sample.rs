//! Concurrent peer and aggregate counter sampling for rate tests.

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
        let sampled_at = start.elapsed().as_secs_f64();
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
        samples.push((sampled_at, bytes));
        peer_samples.push(peer_counters);
        if start.elapsed() >= Duration::from_secs(8) {
            break;
        }
        tokio::time::sleep(Duration::from_millis(50)).await;
    }
    let (rate, first, last) = tick_window(&samples)?;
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
    let mut best: Option<(f64, f64, usize, usize)> = None;
    for (offset, &(start, bytes, start_index)) in edges.iter().enumerate() {
        for &(end, final_bytes, end_index) in edges.get(offset + 1..).unwrap_or_default() {
            let span = end - start;
            let ticks = (span / 0.5).round();
            let err = (span - ticks * 0.5).abs();
            if ticks >= 11.0 && err <= 0.15 {
                let score = (span - 6.0).abs();
                if best.is_none_or(|(best_score, ..)| score < best_score) {
                    best = Some((
                        score,
                        (final_bytes - bytes) as f64 / span,
                        start_index,
                        end_index,
                    ));
                }
            }
        }
    }
    best.map(|(_, rate, first, last)| (rate, first, last))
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
        let mut skewed = samples;
        if let Some(first_edge) = skewed.get_mut(49) {
            first_edge.0 -= 0.2;
        }
        assert!(tick_aligned(&skewed).is_some_and(|rate| (rate - 500_000.0).abs() < 1.0));
        assert_eq!(
            tick_aligned(&[(0.0, 0), (0.1, 1), (0.2, 2), (0.3, 3)]),
            None
        );
    }
}
