//! Tracker job envelope that tracks when a request really reached the network.

use std::time::Instant;

use crate::discovery::announcer::{DueAnnounce, DueScrape};

/// Network-dispatch stamp: `None` until the HTTP pump or UDP tracker actually sends.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(in crate::session::actor) struct Dispatched(Option<Instant>);

impl Dispatched {
    pub(in crate::session::actor) const fn pending() -> Self {
        Self(None)
    }

    /// Whole milliseconds since dispatch; `None` when the request never left the process.
    pub(in crate::session::actor) fn latency_ms(self) -> Option<u64> {
        let at = self.0?;
        Some(u64::try_from(at.elapsed().as_millis()).unwrap_or(u64::MAX))
    }
}

pub(in crate::session::actor) enum TrackerJob {
    Announce(DueAnnounce, Dispatched),
    Scrape(DueScrape, Dispatched),
}

impl TrackerJob {
    pub(in crate::session::actor) fn url(&self) -> &str {
        match self {
            Self::Announce(announce, _) => &announce.url,
            Self::Scrape(scrape, _) => &scrape.url,
        }
    }

    /// Starts the latency clock; call exactly when the request is handed to the network.
    pub(in crate::session::actor) fn mark_sent(&mut self) {
        let (Self::Announce(_, sent) | Self::Scrape(_, sent)) = self;
        if sent.0.is_none() {
            *sent = Dispatched(Some(Instant::now()));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn latency_exists_only_after_dispatch() {
        assert_eq!(Dispatched::pending().latency_ms(), None);
        assert!(Dispatched(Some(Instant::now())).latency_ms().is_some());
    }
}

#[cfg(test)]
mod outcome_tests {
    use super::*;
    use crate::discovery::announcer::Announcer;
    use crate::discovery::telemetry::TrackerOutcomeReason as Reason;
    use crate::discovery::tracker_udp::TrackerRequest;
    use crate::error::EngineError;
    use crate::net::telemetry::NetCounters;
    use crate::seams::ManualClock;
    use crate::session::actor::actor_discovery::ResolvedTracker;
    use crate::session::actor::actor_verify::post::memleak_tests::make_actor;
    use crate::stats::telemetry::Telemetry;
    use std::io::{Error, ErrorKind};
    use tr_codec::InfoHash;
    use tr_codec::metainfo::AnnounceList;

    use crate::net::udp_mux::{UdpOutPacket, UdpTx, classify};
    use crate::session::{actor::SessionActor, listeners::UdpIngress};
    type R<T = ()> = Result<T, Box<dyn std::error::Error>>;

    fn start(
        actor: &mut SessionActor,
        endpoints: Result<Vec<std::net::SocketAddr>, EngineError>,
    ) -> R<tokio::sync::mpsc::Receiver<UdpOutPacket>> {
        let (tx, rx) = UdpTx::channel();
        actor.network.udp.tx = tx;
        dispatch(actor, endpoints)?;
        Ok(rx)
    }

    fn dispatch(
        actor: &mut SessionActor,
        endpoints: Result<Vec<std::net::SocketAddr>, EngineError>,
    ) -> R {
        let hash = InfoHash::from_bytes([1; 20]);
        let now = actor.inbox.seams.clock.now_unix();
        let ann = &mut actor.network.discovery.announcer;
        *ann = Announcer::new(true);
        let list = AnnounceList::from_tiers(&[vec!["udp://tracker.example:6969/announce".into()]]);
        ann.register(hash, &list, now);
        let due = ann.tick(now).scrapes.into_iter().next().ok_or("due")?;
        let mut net = NetCounters::default();
        if let Err(error) = &endpoints {
            let filtered =
                matches!(error, EngineError::Io(e) if e.kind() == ErrorKind::AddrNotAvailable);
            net.dns(false, filtered);
        }
        actor.start_udp_tracker(ResolvedTracker {
            job: TrackerJob::Scrape(due, Dispatched::pending()),
            request: TrackerRequest::Scrape(vec![hash]),
            endpoints,
            net,
        });
        Ok(())
    }

    #[tokio::test]
    async fn udp_closed_queue_has_no_dispatch_latency() -> R {
        let (mut actor, _tmp) = make_actor(&ManualClock::new(200_000_000), "udp-unsent")?;
        actor.network.udp.tx = UdpTx::channel().0;
        dispatch(&mut actor, Ok(vec!["8.8.8.8:6969".parse()?]))?;
        outcome(&mut actor, Reason::UdpSend, false);
        Ok(())
    }

    fn reply(actor: &mut SessionActor, request: UdpOutPacket, action: u32, body: &[u8]) -> R {
        let mut bytes = action.to_be_bytes().to_vec();
        bytes.extend_from_slice(request.payload.get(12..16).ok_or("transaction")?);
        bytes.extend_from_slice(body);
        actor.on_udp(UdpIngress::Datagram {
            protocol: classify(&bytes),
            source: request.destination,
            bytes: bytes.into(),
        })?;
        Ok(())
    }

    fn outcome(actor: &mut SessionActor, reason: Reason, sent: bool) -> Telemetry {
        let mut tel = Telemetry::default();
        for _ in 0..2 {
            actor.network.discovery.announcer.drain_telemetry(&mut tel);
            actor.network.discovery.udp_tracker.drain_timeouts(&mut tel);
        }
        let d = &tel.discovery;
        assert_eq!(
            (d.tracker_udp_err, d.tracker_udp_ok, d.tracker_http_err),
            (u64::from(!reason.is_ok()), u64::from(reason.is_ok()), 0)
        );
        assert_eq!(
            d.tracker_outcomes_by_reason,
            d.tracker_udp_outcomes_by_reason
        );
        assert_eq!(d.tracker_outcomes_by_reason.iter().sum::<u64>(), 1);
        assert_eq!(
            d.tracker_outcomes_by_reason.get(reason.index()),
            Some(&1),
            "{reason:?}"
        );
        assert_eq!(
            d.tracker_latency_ms_buckets.iter().sum::<u64>(),
            u64::from(sent)
        );
        tel
    }

    #[tokio::test]
    async fn udp_lookup_would_block_is_dns_but_queue_pressure_is_local() -> R {
        let blocked = || Error::from(ErrorKind::WouldBlock);
        for (error, reason) in [
            (
                crate::net::dns::tag_dns_error(blocked()).into(),
                Reason::Dns,
            ),
            (blocked().into(), Reason::Local),
            (Error::from(ErrorKind::AddrNotAvailable).into(), Reason::Tcp),
            (
                EngineError::PrivacyBlocked("disabled family".into()),
                Reason::Privacy,
            ),
        ] {
            let (mut actor, _tmp) = make_actor(&ManualClock::new(200_000_000), "udp-resolve")?;
            let _rx = start(&mut actor, Err(error))?;
            let dns = outcome(&mut actor, reason, false).network_privacy;
            assert_eq!(dns.dns_err, u64::from(reason != Reason::Tcp));
        }
        Ok(())
    }

    #[tokio::test]
    async fn udp_begin_counts_ssrf_once() -> R {
        let (mut actor, _tmp) = make_actor(&ManualClock::new(200_000_000), "udp-ssrf")?;
        let mut rx = start(&mut actor, Ok(vec!["127.0.0.1:6969".parse()?]))?;
        assert!(rx.try_recv().is_err());
        let tel = outcome(&mut actor, Reason::Privacy, false);
        assert_eq!(
            tel.network_privacy
                .ssrf_blocks_by_reason
                .iter()
                .sum::<u64>(),
            1
        );
        Ok(())
    }

    #[tokio::test]
    async fn udp_connect_replies_record_one_failure() -> R {
        for reason in [Reason::UdpSend, Reason::Reject, Reason::Malformed] {
            let (mut actor, _tmp) = make_actor(&ManualClock::new(200_000_000), "udp-packet")?;
            let mut rx = start(&mut actor, Ok(vec!["8.8.8.8:6969".parse()?]))?;
            let connect = rx.try_recv()?;
            match reason {
                Reason::UdpSend => {
                    rx.close();
                    reply(&mut actor, connect, 0, &1u64.to_be_bytes())?;
                }
                Reason::Reject => reply(&mut actor, connect, 3, b"DNS timeout 414")?,
                _ => reply(&mut actor, connect, 0, &[])?,
            }
            outcome(&mut actor, reason, true);
        }
        Ok(())
    }

    #[tokio::test]
    async fn udp_connect_timeout_then_fallback_success() -> R {
        let (mut actor, _tmp) = make_actor(&ManualClock::new(200_000_000), "udp-fallback")?;
        let first = "8.8.8.8:6969".parse()?;
        let second = "8.8.4.4:6969".parse()?;
        let mut rx = start(&mut actor, Ok(vec![first, second]))?;
        assert_eq!(rx.try_recv()?.destination, first);
        let expired = actor
            .network
            .discovery
            .udp_tracker
            .expire(Instant::now() + std::time::Duration::from_secs(120));
        for attempt in expired {
            actor.tracker_udp_result(attempt);
        }
        let connect = rx.try_recv()?;
        assert_eq!(connect.destination, second);
        reply(&mut actor, connect, 0, &1u64.to_be_bytes())?;
        reply(&mut actor, rx.try_recv()?, 2, &[0; 12])?;
        let tel = outcome(&mut actor, Reason::Ok, true);
        assert_eq!(tel.discovery.tracker_udp_timeouts_by_phase, [1, 0, 0]);
        Ok(())
    }

    #[tokio::test]
    async fn udp_coalescing_counts_in_discovery_counters_and_cooldown_skips_dead_addr() -> R {
        let (mut actor, _tmp) = make_actor(&ManualClock::new(200_000_000), "udp-coalesce")?;
        let (tx, mut rx) = UdpTx::channel();
        actor.network.udp.tx = tx;
        let opts = actor.udp_options();
        let dead: std::net::SocketAddr = "8.8.8.8:6969".parse()?;
        let alive: std::net::SocketAddr = "8.8.4.4:6969".parse()?;
        let h1 = InfoHash::from_bytes([10; 20]);
        let h2 = InfoHash::from_bytes([11; 20]);
        actor.begin_udp_addresses(TrackerRequest::Scrape(vec![h1]), vec![dead, alive], opts)?;
        actor.begin_udp_addresses(TrackerRequest::Scrape(vec![h2]), vec![dead, alive], opts)?;
        assert_eq!(
            actor
                .network
                .discovery
                .announcer
                .discovery_counters()
                .udp_connect_coalesced(),
            1
        );
        assert_eq!(rx.try_recv()?.destination, dead);
        assert!(rx.try_recv().is_err());

        // Expire the coalesced connect -> dead enters cooldown; fallback tries alive (coalesced!).
        let expired = actor
            .network
            .discovery
            .udp_tracker
            .expire(Instant::now() + std::time::Duration::from_secs(120));
        assert_eq!(expired.len(), 2);
        assert!(
            actor
                .network
                .discovery
                .udp_tracker
                .endpoint_cooldown(dead, Instant::now())
                .is_some()
        );

        // Next request with [dead, alive] skips dead immediately and sends to alive.
        actor.begin_udp_addresses(
            TrackerRequest::Scrape(vec![InfoHash::from_bytes([12; 20])]),
            vec![dead, alive],
            actor.udp_options(),
        )?;
        assert_eq!(rx.try_recv()?.destination, alive);
        assert!(rx.try_recv().is_err());
        Ok(())
    }
}
