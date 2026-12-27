//! Discovery and network-privacy counters.

#[derive(Default)]
pub struct DiscoveryTelemetry {
    pub tracker_http_ok: u64,
    pub tracker_http_err: u64,
    pub tracker_udp_ok: u64,
    pub tracker_udp_err: u64,
    pub dht_effective_running: bool,
    pub dht_nodes_now: u64,
    pub dht_stored_peers: u64,
    pub dht_queries_sent: u64,
    pub dht_queries_ok: u64,
    pub dht_queries_timeout: u64,
    pub dht_krpc_errors: u64,
    pub dht_send_drops: u64,
    pub dht_rate_limit_drops: u64,
    pub dht_peers_found: u64,
    pub pex_peers: u64,
    pub lpd_peers: u64,
    pub webseed_ok: u64,
    pub webseed_err: u64,
    pub webseed_backoffs: u64,
    pub webseed_bytes: u64,
    pub portmap_upnp_ok: u64,
    pub portmap_upnp_err: u64,
    pub portmap_natpmp_ok: u64,
    pub portmap_natpmp_err: u64,
    pub blocklist_rules: u64,
    pub blocklist_hits: u64,
    pub blocklist_reload_ok: u64,
    pub blocklist_reload_err: u64,
    /// 0=bootstrap, 1=maint, 2=lookup, 3=announce.
    pub dht_queries_by_kind: [u64; 4],
    pub tracker_latency_ms_buckets: [u64; 6],
    /// 0=ok, 1=dns, 2=tcp, 3=tls, 4=timeout, 5=http_4xx, 6=http_5xx, 7=reject, 8=malformed,
    /// 9=privacy, 10=local (bad URL, full queue) or unclassified, 11=udp_send.
    pub tracker_outcomes_by_reason: [u64; 12],
    /// The UDP share of `tracker_outcomes_by_reason`; the rest is HTTP.
    pub tracker_udp_outcomes_by_reason: [u64; 12],
    /// 0=connect, 1=announce, 2=scrape; every expiry, also when another address is tried next.
    pub tracker_udp_timeouts_by_phase: [u64; 3],
    /// 0=500ms_1s, 1=1_3s, 2=3_10s, 3=gt10s.
    pub tracker_latency_gt500_buckets: [u64; 4],
}

#[derive(Default)]
pub struct NetworkPrivacyTelemetry {
    pub dns_hits: u64,
    pub dns_misses: u64,
    pub dns_err: u64,
    pub http_pool_hits: u64,
    pub http_pool_misses: u64,
    pub http_pool_stale: u64,
    pub proxy_connect_ok: u64,
    pub proxy_connect_err: u64,
    pub vpn_strict_rebind_rollbacks: u64,
    pub vpn_strict_setting_locks: u64,
    pub ssrf_blocks_by_reason: [u64; 8],
}
