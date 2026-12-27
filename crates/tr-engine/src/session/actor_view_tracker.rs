//! Tracker UDP dispatch, HTTP reply parsing, and bounded outcome classification.

use std::io::{self, ErrorKind};
use std::net::SocketAddr;

use tr_codec::CodecError;

use crate::discovery::announcer::{AnnounceUpdate, ScrapeUpdate, TrackerCounts, TrackerFailure};
use crate::discovery::telemetry::TrackerOutcomeReason;
use crate::discovery::tracker_http::{parse_announce, parse_scrape};
use crate::discovery::tracker_udp::{TrackerRequest, UdpFailure, UdpOptions};
use crate::error::EngineError;
use crate::net::FamilyPolicy;
use crate::session::actor::SessionActor;
use crate::session::actor::actor_discovery::TrackerJob;

#[path = "actor_view_tracker_cause.rs"]
mod actor_view_tracker_cause;
#[path = "actor_view_tracker_kind.rs"]
mod actor_view_tracker_kind;
pub(in crate::session) use actor_view_tracker_kind::TrackerErrorKind;

impl SessionActor {
    pub(in crate::session::actor) fn begin_udp_addresses(
        &mut self,
        request: TrackerRequest,
        addresses: Vec<SocketAddr>,
        options: UdpOptions,
    ) -> Result<u32, EngineError> {
        let mut addresses = addresses.into_iter();
        let mut last = None;
        while let Some(endpoint) = addresses.next() {
            let fallback = addresses.as_slice().to_vec();
            self.network
                .discovery
                .udp_tracker
                .arm_fallback(endpoint, request.clone(), fallback);
            let before = self.network.discovery.udp_tracker.udp_connect_coalesced();
            let res = self.network.discovery.udp_tracker.begin(
                &self.network.udp.tx,
                &mut self.inbox.seams.rng,
                endpoint,
                request.clone(),
                options,
            );
            let coalesced = self
                .network
                .discovery
                .udp_tracker
                .udp_connect_coalesced()
                .saturating_sub(before);
            if coalesced > 0 {
                self.network
                    .discovery
                    .announcer
                    .note_udp_connect_coalesced(coalesced);
            }
            match res {
                Ok(id) => return Ok(id),
                Err(error) if matches!(&error, EngineError::Io(io) if io.kind() == ErrorKind::WouldBlock) =>
                {
                    return Err(error);
                }
                Err(error) => {
                    self.network
                        .discovery
                        .announcer
                        .net_counters()
                        .ssrf_watch(&error);
                    last = Some(error);
                }
            }
        }
        Err(last.unwrap_or_else(|| io::Error::other("no tracker address").into()))
    }

    pub(in crate::session::actor) fn tracker_failed(&mut self, job: TrackerJob) {
        self.tracker_failed_kind(job, TrackerErrorKind::RequestFailed);
    }

    pub(in crate::session::actor) fn tracker_failed_privacy(&mut self, job: TrackerJob) {
        self.tracker_failed_kind(job, TrackerErrorKind::PrivacyBlocked);
    }

    pub(in crate::session::actor) fn tracker_failed_udp(
        &mut self,
        job: TrackerJob,
        failure: Option<UdpFailure>,
        message: Option<&str>,
    ) {
        match failure {
            Some(UdpFailure::Timeout) => self.tracker_failed_kind(job, TrackerErrorKind::TimedOut),
            Some(UdpFailure::Send) => self.tracker_failed_kind(job, TrackerErrorKind::UdpSend),
            Some(UdpFailure::Protocol) => {
                self.tracker_failed_kind(job, TrackerErrorKind::InvalidResponse)
            }
            Some(UdpFailure::Tracker) => self.tracker_rejected(job, message),
            None => self.tracker_failed_kind(job, TrackerErrorKind::InvalidResponse),
        }
    }

    pub(in crate::session::actor) fn tracker_failed_http(
        &mut self,
        job: TrackerJob,
        error: &EngineError,
        status: Option<http::StatusCode>,
    ) {
        let cause = actor_view_tracker_cause::http_cause(error, status);
        let kind = TrackerErrorKind::http(error, status);
        self.tracker_failed_with_cause(job, kind, kind.outcome_reason(), Some(&cause));
    }

    pub(in crate::session::actor) fn tracker_preflight_error(
        &mut self,
        job: TrackerJob,
        error: EngineError,
    ) {
        use crate::discovery::tracker_udp::{DatagramSendError, EndpointCooldownError};
        match error {
            EngineError::PrivacyBlocked(_) => self.tracker_failed_privacy(job),
            EngineError::Io(e)
                if e.get_ref()
                    .is_some_and(|cause| cause.is::<DatagramSendError>()) =>
            {
                self.tracker_failed_kind(job, TrackerErrorKind::UdpSend)
            }
            EngineError::Io(e)
                if e.get_ref()
                    .is_some_and(|cause| cause.is::<EndpointCooldownError>()) =>
            {
                self.tracker_failed_kind(job, TrackerErrorKind::TimedOut)
            }
            _ => self.tracker_failed(job),
        }
    }

    pub(in crate::session::actor) fn tracker_resolve_error(
        &mut self,
        job: TrackerJob,
        error: EngineError,
    ) {
        match error {
            EngineError::PrivacyBlocked(_) => self.tracker_failed_privacy(job),
            EngineError::Io(e)
                if e.get_ref()
                    .is_some_and(|source| source.is::<crate::net::dns::LookupError>()) =>
            {
                self.tracker_failed_kind(job, TrackerErrorKind::DnsFailed)
            }
            EngineError::Io(e) if e.kind() == ErrorKind::WouldBlock => self.tracker_failed(job),
            EngineError::Io(e) if e.kind() == ErrorKind::AddrNotAvailable => {
                self.tracker_failed_kind(job, TrackerErrorKind::ConnectionFailed)
            }
            _ => self.tracker_failed_kind(job, TrackerErrorKind::DnsFailed),
        }
    }

    /// Fails a request whose HTTP 200 body could not be parsed.
    fn tracker_unparsed(&mut self, job: TrackerJob, error: &CodecError, body: &[u8]) {
        let cause = actor_view_tracker_cause::body_cause(error, body);
        self.tracker_failed_with_cause(
            job,
            TrackerErrorKind::InvalidResponse,
            TrackerOutcomeReason::Malformed,
            Some(&cause),
        );
    }

    fn tracker_rejected(&mut self, job: TrackerJob, message: Option<&str>) {
        let kind = TrackerErrorKind::classify_tracker_failure(message);
        self.tracker_failed_with_reason(job, kind, TrackerOutcomeReason::Reject);
    }

    fn tracker_failed_kind(&mut self, job: TrackerJob, kind: TrackerErrorKind) {
        self.tracker_failed_with_reason(job, kind, kind.outcome_reason());
    }

    fn tracker_failed_with_reason(
        &mut self,
        job: TrackerJob,
        kind: TrackerErrorKind,
        reason: TrackerOutcomeReason,
    ) {
        self.tracker_failed_with_cause(job, kind, reason, None);
    }

    fn tracker_failed_with_cause(
        &mut self,
        job: TrackerJob,
        kind: TrackerErrorKind,
        reason: TrackerOutcomeReason,
        cause: Option<&str>,
    ) {
        let failure = TrackerFailure {
            message: kind.as_str(),
            retry_after: 0,
        };
        let now = self.inbox.seams.clock.now_unix();
        let rng = &mut self.inbox.seams.rng;
        let announcer = &mut self.network.discovery.announcer;
        match job {
            TrackerJob::Announce(job, started) => {
                announcer.note_announce_outcome(&job, reason, started.latency_ms());
                announcer.finish_announce_with_cause(&job, Err(failure), now, rng, cause);
            }
            TrackerJob::Scrape(job, started) => {
                announcer.note_scrape_outcome(&job, reason, started.latency_ms());
                announcer.finish_scrape_with_cause(&job, Err(failure), now, rng, cause);
            }
        }
    }

    pub(in crate::session::actor) fn tracker_http_result(
        &mut self,
        job: TrackerJob,
        bytes: Vec<u8>,
    ) {
        match job {
            TrackerJob::Announce(job, started) => {
                let v6 = self.network.discovery.policy.family_policy() == FamilyPolicy::DualStack;
                let response = match parse_announce(&bytes, v6) {
                    Ok(response) => response,
                    Err(error) => {
                        let job = TrackerJob::Announce(job, started);
                        return self.tracker_unparsed(job, &error, &bytes);
                    }
                };
                if response.failure.is_some() {
                    return self.tracker_rejected(
                        TrackerJob::Announce(job, started),
                        response.failure.as_deref(),
                    );
                }
                let counts = TrackerCounts {
                    seeders: response.complete,
                    leechers: response.incomplete,
                    downloads: response.downloaded,
                    downloaders: None,
                };
                self.tracker_announced(
                    job,
                    started,
                    AnnounceUpdate {
                        interval: response.interval.unwrap_or(1800),
                        min_interval: response.min_interval.unwrap_or(0),
                        counts,
                        tracker_id: response.tracker_id,
                    },
                    response.peers.into_iter().chain(response.peers6),
                );
            }
            TrackerJob::Scrape(job, started) => {
                let response = match parse_scrape(&bytes) {
                    Ok(response) => response,
                    Err(error) => {
                        let job = TrackerJob::Scrape(job, started);
                        return self.tracker_unparsed(job, &error, &bytes);
                    }
                };
                if response.failure.is_some() {
                    return self.tracker_rejected(
                        TrackerJob::Scrape(job, started),
                        response.failure.as_deref(),
                    );
                }
                let rows = response
                    .files
                    .into_iter()
                    .map(|(hash, row)| {
                        (
                            hash,
                            TrackerCounts {
                                seeders: row.complete,
                                leechers: row.incomplete,
                                downloads: row.downloaded,
                                downloaders: row.downloaders,
                            },
                        )
                    })
                    .collect();
                self.tracker_scraped(
                    job,
                    started,
                    ScrapeUpdate {
                        min_interval: response.min_interval.unwrap_or(0),
                        rows,
                    },
                );
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use tr_codec::InfoHash;
    use tr_codec::metainfo::AnnounceList;

    use super::TrackerErrorKind as E;
    use crate::discovery::announcer::{AnnounceEvent, Announcer, TrackerFailure};
    use crate::seams::RngMode;

    #[test]
    fn timeout_sets_last_announce_timed_out_and_unregistered_stops_retry()
    -> Result<(), Box<dyn std::error::Error>> {
        let mut ann = Announcer::new(false);
        let list = AnnounceList::from_tiers(&[vec!["http://t.example/announce".into()]]);
        let (h1, h2) = (InfoHash::from_bytes([1; 20]), InfoHash::from_bytes([2; 20]));
        let mut rng = RngMode::Seeded(9);
        for (h, kind) in [(h1, E::TimedOut), (h2, E::UnregisteredTorrent)] {
            ann.register(h, &list, 100);
            ann.queue_event(h, AnnounceEvent::Started, 100);
            let due = ann.tick(100).announces.pop().ok_or("due")?;
            let f = TrackerFailure {
                message: kind.as_str(),
                retry_after: 0,
            };
            assert!(ann.finish_announce(&due, Err(f), 105, &mut rng));
        }
        let stats = ann.tracker_stats(h1);
        let last = stats
            .first()
            .and_then(|s| s.last_announce.as_ref())
            .ok_or("last")?;
        assert!(last.timed_out && !last.succeeded);
        let due_later = ann.tick(10_000).announces;
        assert!(due_later.iter().any(|a| a.tier.info_hash == h1));
        assert!(due_later.iter().all(|a| a.tier.info_hash != h2));
        Ok(())
    }
}
