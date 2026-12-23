use std::time::Instant;

use tr_codec::wire::tracker_dht::{UdpResponse, encode_udp_scrape};

use super::{ANNOUNCE_TIMEOUT, Pending, SCRAPE_TIMEOUT, TrackerRequest, deadline};
use crate::net::udp_mux::UdpTx;

impl Pending {
    pub(super) fn send_request(
        &mut self,
        tx: &UdpTx,
        id: u64,
        transaction: u32,
        now: Instant,
    ) -> bool {
        self.connect_transaction = None;
        match &mut self.request {
            TrackerRequest::Announce(request) => {
                request.conn_id = id;
                request.tid = transaction;
                self.deadline = deadline(now, ANNOUNCE_TIMEOUT);
                tx.try_send(self.destination, &request.encode())
            }
            TrackerRequest::Scrape(hashes) => {
                let mut payload = Vec::new();
                encode_udp_scrape(id, transaction, hashes, &mut payload);
                self.deadline = deadline(now, SCRAPE_TIMEOUT);
                tx.try_send_vec(self.destination, payload)
            }
        }
    }

    pub(super) fn matches(&self, response: &UdpResponse) -> bool {
        match (&self.request, response) {
            (TrackerRequest::Announce(_), UdpResponse::Announce { .. }) => true,
            (TrackerRequest::Scrape(hashes), UdpResponse::Scrape { entries, .. }) => {
                entries.len() == hashes.len()
            }
            _ => false,
        }
    }
}

impl super::UdpTracker {
    // Count each expired endpoint attempt, including those recovered by fallback.
    pub(super) fn note_timeout(&mut self, pending: &Pending) {
        let [connect, announce, scrape] = &mut self.timeouts;
        let count = match (&pending.connect_transaction, &pending.request) {
            (Some(_), _) => connect,
            (_, TrackerRequest::Announce(_)) => announce,
            (_, TrackerRequest::Scrape(_)) => scrape,
        };
        *count = count.saturating_add(1);
    }

    pub(crate) fn drain_timeouts(&mut self, tel: &mut crate::stats::telemetry::Telemetry) {
        let dst = &mut tel.discovery.tracker_udp_timeouts_by_phase;
        for (slot, delta) in dst.iter_mut().zip(std::mem::take(&mut self.timeouts)) {
            *slot = slot.saturating_add(delta);
        }
    }
}
