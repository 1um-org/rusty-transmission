//! Dispatch scheduled tracker operations and fold their replies into session state.

use std::io;
use std::net::SocketAddr;
use std::time::Instant;

use tr_codec::Port;
use tr_codec::url::Url;
use tr_codec::wire::tracker_dht::UdpResponse;

use crate::discovery::announcer::{
    AnnounceUpdate, DueAnnounce, DueScrape, ScrapeUpdate, TrackerCounts, TrackerFailure,
};
use crate::discovery::tracker_http::{announce_url, scrape_url};
use crate::discovery::tracker_udp::{TrackerRequest, UdpOptions, UdpOutcome};
use crate::error::EngineError;
use crate::net::FamilyPolicy;
use crate::net::dns::submit_lookup;
use crate::net::ip_cache::IpQuery;
use crate::peer::PeerSource;

use super::actor_fetch::Operation;
use super::actor_wire::compact_addr;
use super::{Completion, SessionActor};

pub(super) enum TrackerJob {
    Announce(DueAnnounce),
    Scrape(DueScrape),
}

impl TrackerJob {
    fn url(&self) -> &str {
        match self {
            Self::Announce(announce) => &announce.url,
            Self::Scrape(scrape) => &scrape.url,
        }
    }
}

pub(super) struct ResolvedTracker {
    request: TrackerRequest,
    job: TrackerJob,
    endpoint: Result<SocketAddr, EngineError>,
}

impl SessionActor {
    pub(super) fn maintenance(&mut self, now: tokio::time::Instant) -> Result<(), EngineError> {
        if let Err(error) = self.start_verify() {
            log::debug!("Verify could not start: {error}");
        }
        let now_unix = self.inbox.seams.clock.now_unix();
        self.promote_queued(now_unix);
        self.pulse_peer_bandwidth();
        self.dial_peers();
        let (due, expired) = self.network.discovery.upkeep(now_unix, now.into_std());
        for outcome in expired {
            self.tracker_udp_result(outcome);
        }
        for job in due
            .scrapes
            .into_iter()
            .map(TrackerJob::Scrape)
            .chain(due.announces.into_iter().map(TrackerJob::Announce))
        {
            self.dispatch_tracker(job);
        }
        self.pulse_local(now);
        Ok(())
    }

    fn dispatch_tracker(&mut self, job: TrackerJob) {
        let Ok(url) = Url::parse_tracker(job.url()) else {
            return self.tracker_failed(job);
        };
        if url.scheme == "udp" {
            self.udp_tracker(job, &url);
        } else {
            let url = match &job {
                TrackerJob::Scrape(scrape) => scrape_url(&scrape.url, &scrape.hashes),
                TrackerJob::Announce(announce) => {
                    self.announce_request(announce).and_then(|request| {
                        announce_url(&announce.url, &request, self.inbox.config.profile)
                    })
                }
            };
            match url {
                Ok(url) => self.http(Operation::Tracker(job), url, http::HeaderMap::new(), None),
                Err(_) => self.tracker_failed(job),
            }
        }
    }

    fn udp_tracker(&mut self, job: TrackerJob, url: &Url) {
        if self.udp_options().check_privacy().is_err() {
            return self.tracker_failed(job);
        }
        let request = match &job {
            TrackerJob::Scrape(scrape) => TrackerRequest::Scrape(scrape.hashes.clone()),
            TrackerJob::Announce(announce) => match self.announce_request(announce) {
                Ok(a) => TrackerRequest::Announce(super::actor_commands::udp_announce(&a)),
                Err(_) => return self.tracker_failed(job),
            },
        };
        if let Ok(ip) = url.host_wo_brackets.parse() {
            return self.start_udp_tracker(ResolvedTracker {
                request,
                job,
                endpoint: Ok(SocketAddr::new(ip, url.port)),
            });
        }
        if self.work.reserve().is_err() {
            return self.tracker_failed(job);
        }
        let Some(pool) = self.work.dns.as_mut() else {
            return self.tracker_failed(job);
        };
        let dual = self.network.discovery.policy.family_policy() == FamilyPolicy::DualStack;
        let Ok(reply) = submit_lookup(pool, &url.host_wo_brackets, url.port, dual) else {
            return self.tracker_failed(job);
        };
        let _ = self.work.spawn(async move {
            let endpoint = reply
                .await
                .map_err(io::Error::other)
                .map_err(EngineError::from)
                .and_then(std::convert::identity)
                .and_then(|addresses| {
                    addresses
                        .into_iter()
                        .next()
                        .ok_or_else(|| io::Error::other("no tracker address").into())
                });
            Completion::ResolvedTracker(Box::new(ResolvedTracker {
                endpoint,
                request,
                job,
            }))
        });
    }

    pub(super) fn udp_options(&self) -> UdpOptions {
        UdpOptions {
            family: self.network.discovery.policy.family_policy(),
            profile: self.inbox.config.profile,
            proxied: self
                .inbox
                .config
                .raw_settings
                .get("proxy_url")
                .and_then(tr_codec::json::Value::as_str)
                .is_some_and(|url| !url.is_empty()),
            now: Instant::now(),
        }
    }

    pub(super) fn start_udp_tracker(&mut self, resolved: ResolvedTracker) {
        let options = self.udp_options();
        let ResolvedTracker {
            endpoint,
            request,
            job,
        } = resolved;
        let result = endpoint.and_then(|endpoint| {
            self.network.discovery.udp_tracker.begin(
                &self.network.udp.tx,
                &mut self.inbox.seams.rng,
                endpoint,
                request,
                options,
            )
        });
        match result {
            Ok(id) => {
                self.network.tracker_jobs.insert(id, job);
            }
            Err(_) => self.tracker_failed(job),
        }
    }

    pub(super) fn tracker_udp_result(&mut self, outcome: UdpOutcome) {
        let Some(job) = self.network.tracker_jobs.remove(&outcome.transaction) else {
            return;
        };
        match (job, outcome.result) {
            (
                TrackerJob::Announce(job),
                Ok(UdpResponse::Announce {
                    interval,
                    seeders,
                    leechers,
                    peers,
                    ..
                }),
            ) => {
                let counts = TrackerCounts {
                    seeders: Some(seeders.into()),
                    leechers: Some(leechers.into()),
                    ..TrackerCounts::default()
                };
                self.tracker_announced(
                    job,
                    AnnounceUpdate {
                        interval: interval.into(),
                        min_interval: 0,
                        counts,
                        tracker_id: None,
                    },
                    peers.into_iter().map(compact_addr),
                );
            }
            (TrackerJob::Scrape(job), Ok(UdpResponse::Scrape { entries, .. })) => {
                let rows =
                    job.hashes
                        .iter()
                        .copied()
                        .zip(entries.into_iter().map(|[seeders, downloads, leechers]| {
                            TrackerCounts {
                                seeders: Some(seeders.into()),
                                downloads: Some(downloads.into()),
                                leechers: Some(leechers.into()),
                                downloaders: None,
                            }
                        }))
                        .collect();
                self.tracker_scraped(
                    job,
                    ScrapeUpdate {
                        min_interval: 0,
                        rows,
                    },
                );
            }
            (job, _) => self.tracker_failed(job),
        }
    }

    pub(super) fn tracker_announced(
        &mut self,
        request: DueAnnounce,
        update: AnnounceUpdate,
        peers: impl IntoIterator<Item = SocketAddr>,
    ) {
        let now = self.inbox.seams.clock.now_unix();
        let state = &self.inbox.state;
        let discovery = &mut self.network.discovery;
        if discovery
            .announcer
            .finish_announce(&request, Ok(update), now, &mut self.inbox.seams.rng)
            && let Some(torrent) = state.torrents.id_by_hash(&request.tier.info_hash)
        {
            for peer in discovery.tracker_peers(peers, &state.blocklist) {
                let _ = self.network.manager.add_candidate(
                    torrent,
                    peer,
                    PeerSource::Tracker,
                    &state.blocklist,
                );
            }
        }
    }

    pub(super) fn tracker_scraped(&mut self, request: DueScrape, update: ScrapeUpdate) {
        let now = self.inbox.seams.clock.now_unix();
        self.network.discovery.announcer.finish_scrape(
            &request,
            Ok(update),
            now,
            &mut self.inbox.seams.rng,
        );
    }

    pub(super) fn tracker_failed(&mut self, job: TrackerJob) {
        let now = self.inbox.seams.clock.now_unix();
        let rng = &mut self.inbox.seams.rng;
        let announcer = &mut self.network.discovery.announcer;
        let failure = TrackerFailure {
            message: "tracker request failed",
            retry_after: 0,
        };
        match job {
            TrackerJob::Announce(job) => {
                announcer.finish_announce(&job, Err(failure), now, rng);
            }
            TrackerJob::Scrape(job) => {
                announcer.finish_scrape(&job, Err(failure), now, rng);
            }
        }
    }
    pub(super) fn finish_ip(&mut self, port: Port, query: IpQuery, status: u16, bytes: &[u8]) {
        if self.network.port != Some(port) {
            return;
        }
        let now = self.inbox.seams.clock.now_unix();
        let _ = self
            .network
            .discovery
            .ip_cache
            .finish_query(query, status, bytes, now);
    }
}
