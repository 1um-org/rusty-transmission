//! Tracker outcome counters. Only the scheme is inspected; no URL or hostname is retained.

use super::{Announcer, DueAnnounce, DueScrape};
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

    /// Call from the HTTP completion path for every finished operation.
    pub fn note_http(&mut self, webseed: bool, result: &Result<Vec<u8>, EngineError>) {
        self.counters.http_outcome(webseed, result);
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
    }
}
