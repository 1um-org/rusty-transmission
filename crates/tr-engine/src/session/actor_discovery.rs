//! Dispatch scheduled tracker operations and fold their replies into session state.

use std::net::SocketAddr;

use tr_codec::Port;
use tr_codec::url::Url;
use tr_codec::wire::tracker_dht::UdpResponse;

use crate::discovery::announcer::{
    AnnounceUpdate, DueAnnounce, DueScrape, ScrapeUpdate, TrackerCounts,
};
use crate::discovery::tracker_http::{announce_url, scrape_url};
use crate::discovery::tracker_udp::{TrackerRequest, UdpOptions, UdpOutcome};
use crate::error::EngineError;
use crate::net::{FamilyPolicy, dns::resolve_counted, ip_cache::IpQuery, telemetry::NetCounters};
use crate::peer::PeerSource;

use super::actor_fetch::Operation;
use super::actor_wire::compact_addr;
use super::{Completion, SessionActor};

#[path = "actor_discovery_job.rs"]
mod actor_discovery_job;
pub(in crate::session::actor) use actor_discovery_job::{Dispatched, TrackerJob};
#[path = "actor_discovery_seed.rs"]
mod actor_discovery_seed;
pub(in crate::session) use actor_discovery_seed::effective_trackers;

pub(super) struct ResolvedTracker {
    request: TrackerRequest,
    job: TrackerJob,
    endpoints: Result<Vec<SocketAddr>, EngineError>,
    net: NetCounters,
}

impl SessionActor {
    pub(super) fn maintenance(&mut self, now: tokio::time::Instant) -> Result<(), EngineError> {
        self.flush_pending_torrent_syncs(now);
        self.retry_completion_moves();
        if let Err(error) = self.start_verify() {
            log::debug!("Verify could not start: {error}");
        }
        let now_unix = self.inbox.seams.clock.now_unix();
        self.inbox.state.torrents.refresh_queue_stalled(now_unix);
        self.promote_queued(now_unix);
        self.pulse_peer_bandwidth();
        self.dial_peers();
        let (due, expired) = self.network.discovery.upkeep(now_unix, now.into_std());
        let udp = &mut self.network.discovery.udp_tracker;
        udp.retransmit(&self.network.udp.tx, now.into_std());
        self.network.http_in_flight.idle.evict(now);
        for outcome in expired {
            self.tracker_udp_result(outcome);
        }
        self.dispatch_upkeep(due);
        self.pulse_local(now);
        self.enforce_seed_limits(now_unix);
        Ok(())
    }

    pub(super) fn dispatch_tracker(&mut self, job: TrackerJob) {
        let Ok(url) = Url::parse_tracker(job.url()) else {
            return self.tracker_failed(job);
        };
        if url.scheme == "udp" {
            self.udp_tracker(job, &url);
        } else {
            let url = match &job {
                TrackerJob::Scrape(scrape, _) => scrape_url(&scrape.url, &scrape.hashes),
                TrackerJob::Announce(announce, _) => {
                    self.announce_request(announce).and_then(|request| {
                        announce_url(&announce.url, &request, self.inbox.config.profile)
                    })
                }
            };
            match url {
                Ok(url) => self.http(Operation::Tracker(job), url, http::HeaderMap::new(), None),
                Err(error) => self.tracker_preflight_error(job, error),
            }
        }
    }

    fn udp_tracker(&mut self, job: TrackerJob, url: &Url) {
        if self.udp_options().check_privacy().is_err() {
            return self.tracker_failed_privacy(job);
        }
        let request = match &job {
            TrackerJob::Scrape(scrape, _) => TrackerRequest::Scrape(scrape.hashes.clone()),
            TrackerJob::Announce(announce, _) => match self.announce_request(announce) {
                Ok(a) => TrackerRequest::Announce(super::actor_commands::udp_announce(&a)),
                Err(error) => return self.tracker_preflight_error(job, error),
            },
        };
        if let Ok(ip) = url.host_wo_brackets.parse() {
            return self.start_udp_tracker(ResolvedTracker {
                request,
                job,
                endpoints: Ok(vec![SocketAddr::new(ip, url.port)]),
                net: NetCounters::default(),
            });
        }
        if self.work.reserve().is_err() {
            return self.defer_tracker(job);
        }
        let dual = self.network.discovery.policy.family_policy() == FamilyPolicy::DualStack;
        let (dns, host, port) = (
            self.network.dns.clone(),
            url.host_wo_brackets.clone(),
            url.port,
        );
        let _ = self.work.spawn(async move {
            let mut net = NetCounters::default();
            let endpoints = resolve_counted(&dns, &host, port, dual, &mut net).await;
            Completion::ResolvedTracker(Box::new(ResolvedTracker {
                endpoints,
                request,
                job,
                net,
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
            now: std::time::Instant::now(),
        }
    }

    pub(super) fn start_udp_tracker(&mut self, resolved: ResolvedTracker) {
        let options = self.udp_options();
        let mut job = resolved.job;
        let ann = &mut self.network.discovery.announcer;
        ann.net_counters().merge(&resolved.net);
        if self.drop_superseded(&job) {
            return;
        }
        match resolved.endpoints {
            Ok(addresses) => match self.begin_udp_addresses(resolved.request, addresses, options) {
                Ok(id) => {
                    job.mark_sent();
                    self.network.tracker_jobs.insert(id, job);
                }
                Err(error) => self.tracker_preflight_error(job, error),
            },
            Err(error) => self.tracker_resolve_error(job, error),
        }
    }

    /// Releases a queued announce its tier no longer waits for; the caller must not send it.
    pub(super) fn drop_superseded(&mut self, job: &TrackerJob) -> bool {
        let ann = &mut self.network.discovery.announcer;
        let TrackerJob::Announce(due, _) = job else {
            return false;
        };
        if ann.is_announcing(due) {
            return false;
        }
        ann.defer_announce(due, self.inbox.seams.clock.now_unix());
        true
    }

    /// Cancels superseded UDP announces before a Connect reply can send their old identity.
    pub(super) fn cancel_superseded_connects(&mut self) {
        let ids: Vec<_> = self.network.tracker_jobs.keys().copied().collect();
        for id in ids {
            let Some(job) = self.network.tracker_jobs.remove(&id) else {
                continue;
            };
            let ann = &self.network.discovery.announcer;
            let superseded =
                matches!(&job, TrackerJob::Announce(due, _) if !ann.is_announcing(due));
            if superseded && self.network.discovery.udp_tracker.cancel_connecting(id) {
                self.drop_superseded(&job);
            } else {
                self.network.tracker_jobs.insert(id, job);
            }
        }
    }

    pub(super) fn tracker_udp_result(&mut self, outcome: UdpOutcome) {
        let crate::discovery::tracker_udp::UdpOutcome {
            transaction,
            result,
            tracker_message,
            fallback,
            ..
        } = outcome;
        let Some(job) = self.network.tracker_jobs.remove(&transaction) else {
            return;
        };
        if result.is_err()
            && let Some((request, addresses)) = fallback
        {
            if self.drop_superseded(&job) {
                return;
            }
            let options = self.udp_options();
            // Keep the last dispatched outcome if no fallback could be sent. Each
            // expired endpoint already contributed to the separate phase counters.
            if let Ok(id) = self.begin_udp_addresses(request, addresses, options) {
                self.network.tracker_jobs.insert(id, job);
                return;
            }
        }
        match (job, result) {
            (
                TrackerJob::Announce(job, started),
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
                    started,
                    AnnounceUpdate {
                        interval: interval.into(),
                        min_interval: 0,
                        counts,
                        tracker_id: None,
                    },
                    peers.into_iter().map(compact_addr),
                );
            }
            (TrackerJob::Scrape(job, started), Ok(UdpResponse::Scrape { entries, .. })) => {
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
                    started,
                    ScrapeUpdate {
                        min_interval: 0,
                        rows,
                    },
                );
            }
            (job, result) => {
                self.tracker_failed_udp(job, result.err(), tracker_message.as_deref());
            }
        }
    }

    pub(super) fn tracker_announced(
        &mut self,
        request: DueAnnounce,
        started: Dispatched,
        update: AnnounceUpdate,
        peers: impl IntoIterator<Item = SocketAddr>,
    ) {
        let now = self.inbox.seams.clock.now_unix();
        let state = &mut self.inbox.state;
        let discovery = &mut self.network.discovery;
        discovery
            .announcer
            .note_announce_at(&request, true, started.latency_ms());
        let mut any = false;
        let rng = &mut self.inbox.seams.rng;
        let finished = discovery
            .announcer
            .finish_announce(&request, Ok(update), now, rng);
        if finished {
            let peers: Vec<_> = peers.into_iter().collect();
            discovery
                .announcer
                .note_announce_peers(&request.tier, peers.len());
            // Peers for a retired identity (old magnet trackers) stay out of the new swarm.
            if request.retired.is_none()
                && let Some(torrent) = state.torrents.id_by_hash(&request.tier.info_hash)
            {
                for peer in discovery.tracker_peers(peers, &mut state.blocklist) {
                    if self
                        .network
                        .manager
                        .add_candidate(torrent, peer, PeerSource::Tracker, &state.blocklist)
                        .is_ok()
                    {
                        any = true;
                    }
                }
            }
        }
        if any && !self.work.closing {
            self.dial_peers();
        }
    }

    pub(super) fn tracker_scraped(
        &mut self,
        request: DueScrape,
        started: Dispatched,
        update: ScrapeUpdate,
    ) {
        let now = self.inbox.seams.clock.now_unix();
        let ann = &mut self.network.discovery.announcer;
        ann.note_scrape_at(&request, true, started.latency_ms());
        ann.finish_scrape(&request, Ok(update), now, &mut self.inbox.seams.rng);
    }

    pub(super) fn finish_ip(&mut self, port: Port, query: IpQuery, status: u16, bytes: &[u8]) {
        let now = self.inbox.seams.clock.now_unix();
        let cache = &mut self.network.discovery.ip_cache;
        if self.network.port != Some(port) {
            return cache.abort_pending(query);
        }
        let _ = cache.finish_query(query, status, bytes, now);
    }
}
