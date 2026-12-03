use std::net::SocketAddr;

use crate::discovery::{DiscoveryPolicy, blocklist::Blocklist};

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

pub fn filter_tracker_peers(
    policy: DiscoveryPolicy,
    blocklist: &Blocklist,
    peers: impl IntoIterator<Item = SocketAddr>,
) -> Vec<SocketAddr> {
    peers
        .into_iter()
        .filter(|peer| {
            peer.port() != 0
                && policy.family_policy().allows_addr(*peer)
                && !peer.ip().is_unspecified()
                && !peer.ip().is_multicast()
                && !blocklist.is_blocked(peer.ip())
        })
        .collect()
}
