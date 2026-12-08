use std::io::{self, ErrorKind};
use std::net::SocketAddr;

use crate::discovery::announcer::{AnnounceUpdate, ScrapeUpdate, TrackerCounts, TrackerFailure};
use crate::discovery::tracker_http::{parse_announce, parse_scrape};
use crate::discovery::tracker_udp::{TrackerRequest, UdpFailure, UdpOptions};
use crate::error::EngineError;
use crate::net::FamilyPolicy;
use crate::session::actor::SessionActor;
use crate::session::actor::actor_discovery::TrackerJob;

/// Structured tracker failure classification (`C11-37`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(in crate::session) enum TrackerErrorKind {
    UnregisteredTorrent,
    ScrapeTooLong,
    TimedOut,
    BadRequest,
    HttpError,
    ConnectionFailed,
    InvalidResponse,
    PrivacyBlocked,
    RequestFailed,
}

impl TrackerErrorKind {
    pub(in crate::session) fn classify(message: Option<&str>) -> Self {
        let Some(message) = message else {
            return Self::RequestFailed;
        };
        let lower = message.to_ascii_lowercase();
        let any = |xs: &[&str]| xs.iter().any(|s| lower.contains(s));
        if any(&["unregistered torrent", "torrent not registered"]) {
            Self::UnregisteredTorrent
        } else if (lower.contains("scrape") && lower.contains("too long"))
            || any(&["uri too long", "get string too long", "414"])
        {
            Self::ScrapeTooLong
        } else if any(&["timed out", "timeout"]) {
            Self::TimedOut
        } else if lower == "400" || any(&["bad request", "400 "]) {
            Self::BadRequest
        } else if any(&["privacy", "ssrf", "blocked"]) {
            Self::PrivacyBlocked
        } else if any(&["connection", "refused", "unreachable", "dns", "resolve"]) {
            Self::ConnectionFailed
        } else if any(&["invalid", "parse", "decode"]) {
            Self::InvalidResponse
        } else if any(&["403", "404", "429", "500", "502", "503", "504"]) {
            Self::HttpError
        } else {
            Self::RequestFailed
        }
    }

    pub(in crate::session) const fn as_str(self) -> &'static str {
        match self {
            Self::UnregisteredTorrent => "unregistered torrent",
            Self::ScrapeTooLong => "scrape too long",
            Self::TimedOut => "tracker request timed out",
            Self::BadRequest => "bad request",
            Self::HttpError => "tracker returned HTTP error",
            Self::ConnectionFailed => "could not connect to tracker",
            Self::InvalidResponse => "invalid tracker response",
            Self::PrivacyBlocked => "tracker blocked by privacy policy",
            Self::RequestFailed => "tracker request failed",
        }
    }
}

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
            match self.network.discovery.udp_tracker.begin(
                &self.network.udp.tx,
                &mut self.inbox.seams.rng,
                endpoint,
                request.clone(),
                options,
            ) {
                Ok(id) => return Ok(id),
                Err(error) if matches!(&error, EngineError::Io(io) if io.kind() == ErrorKind::WouldBlock) =>
                {
                    return Err(error);
                }
                Err(error) => last = Some(error),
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
        let kind = match failure {
            Some(UdpFailure::Timeout) => TrackerErrorKind::TimedOut,
            Some(UdpFailure::Send) => TrackerErrorKind::ConnectionFailed,
            Some(UdpFailure::Protocol) => TrackerErrorKind::InvalidResponse,
            Some(UdpFailure::Tracker) | None => TrackerErrorKind::classify(message),
        };
        self.tracker_failed_kind(job, kind);
    }

    pub(in crate::session::actor) fn tracker_failed_with_message(
        &mut self,
        job: TrackerJob,
        message: Option<&str>,
    ) {
        self.tracker_failed_kind(job, TrackerErrorKind::classify(message));
    }

    fn tracker_failed_kind(&mut self, job: TrackerJob, kind: TrackerErrorKind) {
        let failure = TrackerFailure {
            message: kind.as_str(),
            retry_after: 0,
        };
        let now = self.inbox.seams.clock.now_unix();
        let rng = &mut self.inbox.seams.rng;
        let announcer = &mut self.network.discovery.announcer;
        match job {
            TrackerJob::Announce(job, started) => {
                let ms = u64::try_from(started.elapsed().as_millis()).unwrap_or(u64::MAX);
                announcer.note_announce(&job, false, ms);
                announcer.finish_announce(&job, Err(failure), now, rng);
            }
            TrackerJob::Scrape(job, started) => {
                let ms = u64::try_from(started.elapsed().as_millis()).unwrap_or(u64::MAX);
                announcer.note_scrape(&job, false, ms);
                announcer.finish_scrape(&job, Err(failure), now, rng);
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
                let Ok(response) = parse_announce(&bytes, v6) else {
                    return self.tracker_failed_kind(
                        TrackerJob::Announce(job, started),
                        TrackerErrorKind::InvalidResponse,
                    );
                };
                if response.failure.is_some() {
                    return self.tracker_failed_with_message(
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
                let Ok(response) = parse_scrape(&bytes) else {
                    return self.tracker_failed_kind(
                        TrackerJob::Scrape(job, started),
                        TrackerErrorKind::InvalidResponse,
                    );
                };
                if response.failure.is_some() {
                    return self.tracker_failed_with_message(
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
    fn tracker_error_kind_classifies_all_failure_categories() {
        let cases = [
            (Some("Unregistered torrent"), E::UnregisteredTorrent),
            (Some("414 URI Too Long"), E::ScrapeTooLong),
            (Some("operation timed out"), E::TimedOut),
            (Some("400 Bad Request"), E::BadRequest),
            (Some("503 Service Unavailable"), E::HttpError),
            (Some("connection refused"), E::ConnectionFailed),
            (Some("invalid bencode decode"), E::InvalidResponse),
            (Some("blocked by SSRF privacy policy"), E::PrivacyBlocked),
            (Some("opaque error"), E::RequestFailed),
            (None, E::RequestFailed),
        ];
        for (input, expected) in cases {
            assert_eq!(E::classify(input), expected, "input={input:?}");
        }
    }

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
