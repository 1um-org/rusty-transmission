use std::time::Instant;

use tr_codec::wire::tracker_dht::{UdpResponse, encode_udp_connect, encode_udp_scrape};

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
        self.retransmit_at = None;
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
    /// Repeats each due connect request once, with its transaction ID, so that a reply to either
    /// datagram counts. The deadline stays the same. A full send queue is tried again next time.
    pub(crate) fn retransmit(&mut self, tx: &UdpTx, now: Instant) {
        for pending in self.pending.values_mut() {
            if let Some(connect) = pending.connect_transaction
                && pending.retransmit_at.is_some_and(|at| at <= now)
                && now < pending.deadline
                && tx.try_send(pending.destination, &encode_udp_connect(connect))
            {
                pending.retransmit_at = None;
            }
        }
    }

    /// Forgets a request still waiting for its Connect reply, so it is never sent.
    pub(crate) fn cancel_connecting(&mut self, transaction: u32) -> bool {
        let waiting = |p: &Pending| p.connect_transaction;
        let Some(connect) = self.pending.get(&transaction).and_then(waiting) else {
            return false;
        };
        // A shared Connect keeps its one repeat: hand it to another waiter.
        if let Some(gone) = self.pending.remove(&transaction)
            && gone.retransmit_at.is_some()
            && let Some(heir) = self
                .pending
                .values_mut()
                .find(|p| p.destination == gone.destination && waiting(p) == Some(connect))
        {
            heir.retransmit_at = gone.retransmit_at;
        }
        true
    }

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
