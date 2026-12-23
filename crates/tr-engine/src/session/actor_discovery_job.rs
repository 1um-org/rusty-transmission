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
    use super::super::ResolvedTracker;
    use super::*;
    use crate::discovery::announcer::Announcer;
    use crate::discovery::telemetry::TrackerOutcomeReason as Reason;
    use crate::discovery::tracker_udp::{TrackerRequest, UdpFailure};
    use crate::error::EngineError;
    use crate::net::telemetry::NetCounters;
    use crate::seams::ManualClock;
    use crate::session::actor::actor_verify::post::memleak_tests::make_actor;
    use crate::stats::telemetry::Telemetry;
    use std::io::{Error, ErrorKind};
    use tr_codec::InfoHash;
    use tr_codec::metainfo::AnnounceList;

    #[tokio::test(flavor = "current_thread", start_paused = true)]
    async fn udp_failures_keep_the_stage_and_count_one_logical_outcome()
    -> Result<(), Box<dyn std::error::Error>> {
        let clock = ManualClock::new(200_000_000);
        let (mut actor, _tmp) = make_actor(&clock, "udp-reasons")?;
        actor.network.discovery.announcer = Announcer::new(true);
        let list = AnnounceList::from_tiers(&[vec!["udp://tracker.example:6969/announce".into()]]);
        let now = actor.inbox.seams.clock.now_unix();
        for (id, reason) in [
            (1, Reason::Dns),
            (2, Reason::Privacy),
            (3, Reason::Local),
            (4, Reason::UdpSend),
            (5, Reason::Reject),
            (6, Reason::Malformed),
            (7, Reason::UdpSend),
        ] {
            let hash = InfoHash::from_bytes([id; 20]);
            let ann = &mut actor.network.discovery.announcer;
            ann.register(hash, &list, now);
            let due = ann
                .tick(now)
                .scrapes
                .into_iter()
                .find(|a| a.hashes.contains(&hash))
                .ok_or("due")?;
            let mut job = TrackerJob::Scrape(due, Dispatched::pending());
            let sent = (4..=6).contains(&id);
            if id == 7 {
                // Closed datagram queue: no network latency, same send reason.
                actor.network.udp.tx = crate::net::udp_mux::UdpTx::channel().0;
                actor.start_udp_tracker(ResolvedTracker {
                    job,
                    request: TrackerRequest::Scrape(vec![hash]),
                    endpoints: Ok(vec!["8.8.8.8:6969".parse()?]),
                    net: NetCounters::default(),
                });
            } else if sent {
                job.mark_sent();
                let failure = match reason {
                    Reason::UdpSend => UdpFailure::Send,
                    Reason::Reject => UdpFailure::Tracker,
                    _ => UdpFailure::Protocol,
                };
                actor.tracker_failed_udp(job, Some(failure), Some("DNS timeout 414"));
            } else {
                let mut net = NetCounters::default();
                net.dns(false, false);
                let error = match reason {
                    Reason::Privacy => EngineError::PrivacyBlocked("disabled family".into()),
                    Reason::Local => Error::from(ErrorKind::WouldBlock).into(),
                    _ => Error::other("opaque").into(),
                };
                actor.start_udp_tracker(ResolvedTracker {
                    job,
                    request: TrackerRequest::Scrape(vec![hash]),
                    endpoints: Err(error),
                    net,
                });
            }
            let mut tel = Telemetry::default();
            actor.network.discovery.announcer.drain_telemetry(&mut tel);
            actor.network.discovery.announcer.drain_telemetry(&mut tel);
            let d = tel.discovery;
            assert_eq!(tel.network_privacy.dns_err, u64::from(id <= 3));
            assert_eq!((d.tracker_udp_err, d.tracker_http_err), (1, 0));
            assert_eq!(
                d.tracker_outcomes_by_reason,
                d.tracker_udp_outcomes_by_reason
            );
            assert_eq!(d.tracker_outcomes_by_reason.iter().sum::<u64>(), 1);
            assert_eq!(d.tracker_outcomes_by_reason.get(reason.index()), Some(&1));
            assert_eq!(
                d.tracker_latency_ms_buckets.iter().sum::<u64>(),
                u64::from(sent)
            );
        }
        Ok(())
    }
}
