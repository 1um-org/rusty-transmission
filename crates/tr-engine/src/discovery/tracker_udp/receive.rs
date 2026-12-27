//! Datagram reception for connect, announce and scrape replies.

use std::net::SocketAddr;
use std::time::Instant;

use tr_codec::wire::tracker_dht::{UdpFamily, UdpResponse};

use super::{Pending, UdpFailure, UdpOutcome, UdpTracker};
use crate::net::IpFamily;
use crate::net::udp_mux::UdpTx;

impl UdpTracker {
    pub fn receive(
        &mut self,
        tx: &UdpTx,
        source: SocketAddr,
        packet: &[u8],
        now: Instant,
    ) -> Option<UdpOutcome> {
        let response_id = u32::from_be_bytes(packet.get(4..8)?.try_into().ok()?);
        let (&transaction, _) = self.pending.iter().find(|(id, pending)| {
            pending.destination == source
                && pending.connect_transaction.unwrap_or(**id) == response_id
        })?;
        let pending = self.pending.remove(&transaction)?;
        if let Some(connect_tid) = pending.connect_transaction {
            return self.receive_connect(
                tx,
                source,
                packet,
                now,
                transaction,
                pending,
                connect_tid,
            );
        }
        let family = if source.is_ipv4() {
            UdpFamily::V4
        } else {
            UdpFamily::V6
        };
        let mut tracker_message = None;
        let result = if now >= pending.deadline {
            self.note_timeout(&pending);
            self.record_endpoint_failure(source, now);
            Err(UdpFailure::Timeout)
        } else {
            match UdpResponse::decode(packet, family) {
                Ok(UdpResponse::Error(_, message)) => {
                    self.connections.remove(&source);
                    self.reset_health(source);
                    tracker_message = Some(message);
                    Err(UdpFailure::Tracker)
                }
                Ok(response) if pending.matches(&response) => {
                    self.reset_health(source);
                    Ok(response)
                }
                _ => {
                    self.record_endpoint_failure(source, now);
                    Err(UdpFailure::Protocol)
                }
            }
        };
        self.set_failure(IpFamily::of(source.ip()), result.as_ref().err().copied());
        let mut pending = pending;
        let fallback = pending.fallback_after(result.as_ref().err().copied());
        Some(UdpOutcome {
            destination: source,
            transaction,
            result,
            tracker_message,
            fallback,
        })
    }
    #[allow(clippy::too_many_arguments)]
    fn receive_connect(
        &mut self,
        tx: &UdpTx,
        source: SocketAddr,
        packet: &[u8],
        now: Instant,
        first_tx: u32,
        first_pending: Pending,
        connect_tid: u32,
    ) -> Option<UdpOutcome> {
        let sibling_ids: Vec<u32> = self
            .pending
            .iter()
            .filter_map(|(&id, p)| {
                (p.destination == source && p.connect_transaction == Some(connect_tid))
                    .then_some(id)
            })
            .collect();
        let mut waiters = Vec::with_capacity(1 + sibling_ids.len());
        waiters.push((first_tx, first_pending));
        for id in sibling_ids {
            if let Some(p) = self.pending.remove(&id) {
                waiters.push((id, p));
            }
        }
        let family = if source.is_ipv4() {
            UdpFamily::V4
        } else {
            UdpFamily::V6
        };
        let mut tracker_message: Option<String> = None;
        let failure = if waiters.first().is_some_and(|(_, p)| now >= p.deadline) {
            if let Some((_, first)) = waiters.first() {
                self.note_timeout(first);
            }
            self.record_endpoint_failure(source, now);
            UdpFailure::Timeout
        } else {
            match UdpResponse::decode(packet, family) {
                Ok(UdpResponse::Connect { conn_id, .. }) => {
                    self.remember_connection(source, conn_id, now);
                    self.reset_health(source);
                    let mut send_failures = Vec::new();
                    for (tx_id, mut waiter) in waiters {
                        if waiter.send_request(tx, conn_id, tx_id, now) {
                            self.pending.insert(tx_id, waiter);
                        } else {
                            let fallback = waiter.fallback_after(Some(UdpFailure::Send));
                            send_failures.push(UdpOutcome {
                                destination: source,
                                transaction: tx_id,
                                result: Err(UdpFailure::Send),
                                tracker_message: None,
                                fallback,
                            });
                        }
                    }
                    if send_failures.is_empty() {
                        return None;
                    }
                    self.set_failure(IpFamily::of(source.ip()), Some(UdpFailure::Send));
                    let mut iter = send_failures.into_iter();
                    let first = iter.next();
                    self.deferred_outcomes.extend(iter);
                    return first;
                }
                Ok(UdpResponse::Error(_, message)) => {
                    self.connections.remove(&source);
                    self.reset_health(source);
                    tracker_message = Some(message);
                    UdpFailure::Tracker
                }
                _ => {
                    self.record_endpoint_failure(source, now);
                    UdpFailure::Protocol
                }
            }
        };
        self.set_failure(IpFamily::of(source.ip()), Some(failure));
        let mut iter = waiters.into_iter().map(|(tx_id, mut waiter)| {
            let fallback = waiter.fallback_after(Some(failure));
            UdpOutcome {
                destination: source,
                transaction: tx_id,
                result: Err(failure),
                tracker_message: tracker_message.clone(),
                fallback,
            }
        });
        let first = iter.next();
        self.deferred_outcomes.extend(iter);
        first
    }
}
