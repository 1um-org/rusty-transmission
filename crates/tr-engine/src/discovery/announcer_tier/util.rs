use std::net::SocketAddr;

use crate::discovery::DiscoveryPolicy;
use crate::discovery::blocklist_telemetry::BlockCheck;

pub(super) fn derive_scrape_url(url: &str) -> Option<String> {
    if let Some((prefix, tail)) = url.rsplit_once('/')
        && let Some(suffix) = tail.strip_prefix("announce")
    {
        Some(format!("{prefix}/scrape{suffix}"))
    } else {
        url.starts_with("udp:").then(|| url.to_owned())
    }
}

pub fn retry_delay(failures: u32, jitter: u64) -> u64 {
    let jitter = jitter % 60;
    match failures {
        0 => 0,
        1 => 20,
        2 => 300 + jitter,
        3 => 900 + jitter,
        4 => 1800 + jitter,
        5 => 3600 + jitter,
        _ => 7200 + jitter,
    }
}

#[inline(never)]
fn filter_peers_inner(
    policy: DiscoveryPolicy,
    blocked: &mut dyn FnMut(std::net::IpAddr) -> bool,
    peers: &mut dyn Iterator<Item = SocketAddr>,
) -> Vec<SocketAddr> {
    peers
        .filter(|peer| {
            peer.port() != 0
                && policy.family_policy().allows_addr(*peer)
                && !peer.ip().is_unspecified()
                && !peer.ip().is_multicast()
                && !blocked(peer.ip())
        })
        .collect()
}

/// Drops unusable tracker peers. Pass `&mut Blocklist` to count each blocklisted peer as a hit.
pub fn filter_tracker_peers(
    policy: DiscoveryPolicy,
    mut blocklist: impl BlockCheck,
    peers: impl IntoIterator<Item = SocketAddr>,
) -> Vec<SocketAddr> {
    let mut blocked = |ip| blocklist.hit(ip);
    let mut it = peers.into_iter();
    filter_peers_inner(policy, &mut blocked, &mut it)
}
