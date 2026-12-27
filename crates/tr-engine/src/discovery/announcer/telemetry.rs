//! Tracker outcome counters. Only the scheme is inspected; no URL or hostname is retained.

use super::{Announcer, DueAnnounce, DueScrape};
use crate::discovery::telemetry::TrackerOutcomeReason;
use crate::error::EngineError;
use crate::net::telemetry::NetCounters;
use crate::stats::telemetry::Telemetry;

fn is_udp(url: &str) -> bool {
    url.get(..6)
        .is_some_and(|s| s.eq_ignore_ascii_case("udp://"))
}

impl Announcer {
    /// Call once per finished announce, next to `finish_announce`.
    pub fn note_announce(&mut self, request: &DueAnnounce, ok: bool, latency_ms: u64) {
        self.counters.tracker(is_udp(&request.url), ok, latency_ms);
    }

    /// Call once per finished scrape batch.
    pub fn note_scrape(&mut self, request: &DueScrape, ok: bool, latency_ms: u64) {
        self.counters.tracker(is_udp(&request.url), ok, latency_ms);
    }

    /// Like `note_announce`; `None` latency means the request never reached the network, so the
    /// outcome is counted without touching the latency histogram.
    pub fn note_announce_at(&mut self, request: &DueAnnounce, ok: bool, latency_ms: Option<u64>) {
        self.counters
            .tracker_at(is_udp(&request.url), ok, latency_ms);
    }

    pub fn note_scrape_at(&mut self, request: &DueScrape, ok: bool, latency_ms: Option<u64>) {
        self.counters
            .tracker_at(is_udp(&request.url), ok, latency_ms);
    }

    /// Call once per finished announce with its bounded outcome reason and optional latency.
    pub fn note_announce_outcome(
        &mut self,
        request: &DueAnnounce,
        reason: TrackerOutcomeReason,
        latency_ms: Option<u64>,
    ) {
        self.counters
            .tracker_outcome(is_udp(&request.url), reason, latency_ms);
    }

    /// Call once per finished scrape batch with its bounded outcome reason and optional latency.
    pub fn note_scrape_outcome(
        &mut self,
        request: &DueScrape,
        reason: TrackerOutcomeReason,
        latency_ms: Option<u64>,
    ) {
        self.counters
            .tracker_outcome(is_udp(&request.url), reason, latency_ms);
    }

    /// Call from the HTTP completion path for every finished operation.
    pub fn note_http(&mut self, webseed: bool, result: &Result<Vec<u8>, EngineError>) {
        self.counters.http_outcome(webseed, result);
    }

    /// Payload bytes a webseed batch actually transferred, including partial transfers on error.
    pub fn note_webseed_bytes(&mut self, bytes: u64) {
        self.counters.webseed_payload(bytes);
    }

    /// Call only when the webseed scheduler really applied a backoff to the seed.
    pub fn note_webseed_backoff(&mut self) {
        self.counters.webseed_backoff();
    }

    pub fn note_udp_connect_coalesced(&mut self, count: u64) {
        self.counters.note_udp_connect_coalesced(count);
    }

    pub const fn discovery_counters(&self) -> &crate::discovery::telemetry::DiscoveryCounters {
        &self.counters
    }

    pub fn net_counters(&mut self) -> &mut NetCounters {
        &mut self.counters.net
    }

    pub fn drain_telemetry(&mut self, out: &mut Telemetry) {
        self.counters.drain_telemetry(out);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::stats::json::to_json;
    use crate::stats::telemetry::{MetaSnapshot, RpcTelemetrySnapshot};

    #[test]
    fn scheme_split_and_drain() {
        assert!(is_udp("UDP://t.invalid:1/a"));
        assert!(!is_udp("http://t.invalid/a"));
        assert!(!is_udp("ud"));
        let mut a = Announcer::new(false);
        a.counters.tracker(true, true, 2);
        a.net_counters().vpn_rollback();
        a.note_http(false, &Ok(Vec::new()));
        let mut t = Telemetry::default();
        a.drain_telemetry(&mut t);
        assert_eq!(t.discovery.tracker_udp_ok, 1);
        assert_eq!(t.network_privacy.vpn_strict_rebind_rollbacks, 1);
        assert_eq!(t.discovery.tracker_latency_ms_buckets, [0, 1, 0, 0, 0, 0]);
        assert_eq!(
            t.discovery.tracker_outcomes_by_reason,
            [1, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0]
        );
        assert_eq!(t.discovery.tracker_latency_gt500_buckets, [0, 0, 0, 0]);
    }

    #[test]
    fn gt500_buckets_preflight_and_zero_urls_exported() {
        let mut a = Announcer::new(false);
        // Preflight no-network failure: counts reason, never touches latency histograms.
        a.counters
            .tracker_outcome(false, TrackerOutcomeReason::Reject, None);
        // Boundary samples across <=500 and all four >500ms buckets.
        for (reason, ms) in [
            (TrackerOutcomeReason::Ok, 500),
            (TrackerOutcomeReason::Dns, 501),
            (TrackerOutcomeReason::Tcp, 1_000),
            (TrackerOutcomeReason::Tls, 1_001),
            (TrackerOutcomeReason::Timeout, 3_000),
            (TrackerOutcomeReason::Http4xx, 3_001),
            (TrackerOutcomeReason::Http5xx, 10_000),
            (TrackerOutcomeReason::Malformed, 10_001),
        ] {
            a.counters.tracker_outcome(false, reason, Some(ms));
        }
        let mut t = Telemetry::default();
        a.drain_telemetry(&mut t);
        let d = &t.discovery;
        assert_eq!((d.tracker_http_ok, d.tracker_http_err), (1, 8));
        assert_eq!(
            d.tracker_outcomes_by_reason,
            [1, 1, 1, 1, 1, 1, 1, 1, 1, 0, 0, 0]
        );
        assert_eq!(d.tracker_latency_ms_buckets, [0, 0, 0, 0, 1, 7]);
        assert_eq!(d.tracker_latency_gt500_buckets, [2, 2, 2, 1]);
        assert_eq!(
            d.tracker_latency_gt500_buckets.iter().sum::<u64>(),
            d.tracker_latency_ms_buckets.get(5).copied().unwrap_or(0)
        );
        let rendered = to_json(
            &t,
            &MetaSnapshot::default(),
            &RpcTelemetrySnapshot::default(),
        );
        assert!(!rendered.contains("http://") && !rendered.contains("udp://"));
    }

    #[test]
    fn webseed_outcome_never_guesses_bytes_or_backoffs() {
        let mut c = crate::discovery::telemetry::DiscoveryCounters::default();
        // A framed batch (8-byte header + 16-byte block) must not be counted as payload.
        c.http_outcome(true, &Ok(vec![0; 24]));
        c.http_outcome(true, &Err(EngineError::PrivacyBlocked("x".into())));
        c.webseed_payload(16);
        c.webseed_payload(u64::MAX);
        let mut t = Telemetry::default();
        c.drain_telemetry(&mut t);
        let d = &t.discovery;
        assert_eq!((d.webseed_ok, d.webseed_err), (1, 1));
        assert_eq!((d.webseed_bytes, d.webseed_backoffs), (u64::MAX, 0));
        c.webseed_backoff();
        c.drain_telemetry(&mut t);
        assert_eq!(t.discovery.webseed_backoffs, 1);
    }
}
