//! Request admission: privacy and SSRF checks, connection reuse, and connect coalescing.

use std::io::{Error, ErrorKind};
use std::net::SocketAddr;

use tr_codec::wire::tracker_dht::encode_udp_connect;

use super::{
    CONNECT_RETRANSMIT, CONNECT_TIMEOUT, DatagramSendError, EndpointCooldownError, MAX_PENDING,
    MAX_SCRAPE_HASHES, Pending, TrackerRequest, UdpFailure, UdpOptions, UdpTracker, deadline,
    invalid,
};
use crate::error::EngineError;
use crate::net::IpFamily;
use crate::net::udp_mux::UdpTx;
use crate::seams::RngMode;

impl UdpTracker {
    pub fn begin(
        &mut self,
        tx: &UdpTx,
        rng: &mut RngMode,
        destination: SocketAddr,
        mut request: TrackerRequest,
        options: UdpOptions,
    ) -> Result<u32, EngineError> {
        let (fallback_request, fallback) = self.take_fallback(destination, &request);
        options.check_privacy()?;
        let family = IpFamily::of(destination.ip());
        options.family.require(family)?;
        if destination.port() == 0
            || matches!(destination, SocketAddr::V6(v6) if v6.ip().to_ipv4_mapped().is_some())
        {
            return Err(invalid("invalid UDP tracker endpoint"));
        }
        if let Some(policy) = &self.ssrf {
            policy.check_target(destination)?;
        }
        match &mut request {
            TrackerRequest::Scrape(hashes) if !(1..=MAX_SCRAPE_HASHES).contains(&hashes.len()) => {
                return Err(invalid("invalid UDP scrape hash count"));
            }
            TrackerRequest::Announce(req)
                if options.profile.is_strict() || destination.is_ipv6() =>
            {
                req.ip_v4 = 0;
            }
            _ => {}
        }
        if self
            .health
            .get(&destination)
            .is_some_and(|h| h.cooldown_until > options.now)
        {
            return Err(Error::new(ErrorKind::TimedOut, EndpointCooldownError).into());
        }
        if self.pending.len() >= MAX_PENDING {
            return Err(Error::new(ErrorKind::WouldBlock, "UDP tracker queue is full").into());
        }
        let transaction = self.allocate_transaction(rng, None)?;
        let mut pending = Pending {
            destination,
            request,
            fallback_request,
            connect_transaction: None,
            retransmit_at: None,
            deadline: deadline(options.now, CONNECT_TIMEOUT),
            fallback,
        };
        if let Some(&(id, _)) = self
            .connections
            .get(&destination)
            .filter(|(_, expires)| *expires > options.now)
        {
            if !pending.send_request(tx, id, transaction, options.now) {
                self.set_failure(family, Some(UdpFailure::Send));
                return Err(Error::new(ErrorKind::WouldBlock, DatagramSendError).into());
            }
            self.pending.insert(transaction, pending);
            return Ok(transaction);
        }
        if let Some((connect_tid, leader_deadline)) = self.pending.values().find_map(|p| {
            (p.destination == destination)
                .then(|| {
                    p.connect_transaction
                        .filter(|_| p.deadline > options.now)
                        .map(|tid| (tid, p.deadline))
                })
                .flatten()
        }) {
            pending.connect_transaction = Some(connect_tid);
            pending.retransmit_at = None;
            pending.deadline = leader_deadline;
            self.udp_connect_coalesced = self.udp_connect_coalesced.saturating_add(1);
            self.pending.insert(transaction, pending);
            return Ok(transaction);
        }
        let connect = self.allocate_transaction(rng, Some(transaction))?;
        pending.connect_transaction = Some(connect);
        pending.retransmit_at = Some(deadline(options.now, CONNECT_RETRANSMIT));
        if !tx.try_send(destination, &encode_udp_connect(connect)) {
            self.set_failure(family, Some(UdpFailure::Send));
            return Err(Error::new(ErrorKind::WouldBlock, DatagramSendError).into());
        }
        self.pending.insert(transaction, pending);
        Ok(transaction)
    }
}
