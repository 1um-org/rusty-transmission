//! Project session and torrent views from the current actor revision.

use std::io;
use std::net::IpAddr;

use tr_codec::json::Value;

use super::actor_discovery::TrackerJob;
use crate::discovery::announcer::{AnnounceUpdate, DueAnnounce, ScrapeUpdate, TrackerCounts};
use crate::discovery::tracker_http::{AnnounceRequest, parse_announce, parse_scrape};
use crate::net::{FamilyPolicy, IpFamily};
use crate::torrent::state::is_complete;

use crate::bandwidth::{BandwidthScope, Direction, TorrentKey};
use crate::error::EngineError;
use crate::session::settings;
use crate::torrent::limits::SessionLimitValues;
use crate::view::session_view::SessionStatsView;
use crate::view::torrent_scalars::{TorrentMetrics, TorrentView};
use crate::view::{TorrentGetMode, TorrentGetPage, TorrentGetReq, torrent_get_page};

use super::{SessionActor, accepts_wire};

impl SessionActor {
    pub(super) fn torrent_get(
        &self,
        req: &TorrentGetReq,
        mode: TorrentGetMode,
    ) -> Result<TorrentGetPage, EngineError> {
        let state = &self.inbox.state;
        let raw = &self.inbox.config.raw_settings;
        let limit_defaults = SessionLimitValues {
            download_bps: settings::number(raw, "speed_limit_down", 100).saturating_mul(1000),
            upload_bps: settings::number(raw, "speed_limit_up", 100).saturating_mul(1000),
            seed_ratio: raw
                .get("ratio_limit")
                .and_then(Value::as_f64)
                .unwrap_or(2.0),
            seed_idle_minutes: u16::try_from(settings::number(raw, "idle_seeding_limit", 30))
                .unwrap_or(u16::MAX),
        };
        let dir = self.inbox.config.config_dir.join("torrents");
        let torrents = &state.torrents.torrents;
        let views: Vec<_> = torrents
            .values()
            .map(|entry| {
                let scope = BandwidthScope::Torrent(TorrentKey::from(entry.torrent.id));
                TorrentView {
                    entry,
                    queue: &state.torrents.queue_cfg,
                    limit_defaults,
                    torrent_dir: &dir,
                    metrics: TorrentMetrics {
                        magnet: state.magnets.get(&entry.torrent.info_hash),
                        swarm: {
                            let mut s = self
                                .network
                                .book
                                .swarm_stats(&self.network.manager, entry.torrent.id);
                            s.webseeds_sending_to_us =
                                self.work.webseeds.sending_to(entry.torrent.id);
                            s
                        },
                        queue_position: state.torrents.queue.get_pos(entry.torrent.id),
                        rate_download: self.rate(scope, Direction::Download),
                        rate_upload: self.rate(scope, Direction::Upload),
                        ..TorrentMetrics::default()
                    },
                }
            })
            .collect();
        Ok(torrent_get_page(
            req,
            mode,
            self.revision,
            self.inbox.seams.clock.now_unix(),
            &views,
            &self.removed,
        )?)
    }

    pub(super) fn session_stats(&self) -> Value {
        let state = &self.inbox.state;
        SessionStatsView {
            stats: &state.stats,
            clock: &self.inbox.seams.clock,
            torrent_count: state.torrents.torrents.len(),
            active_torrent_count: state
                .torrents
                .torrents
                .values()
                .filter(|entry| accepts_wire(entry))
                .count(),
            download_bps: self.rate(BandwidthScope::Session, Direction::Download),
            upload_bps: self.rate(BandwidthScope::Session, Direction::Upload),
        }
        .session_stats()
    }

    fn rate(&self, scope: BandwidthScope<'_>, direction: Direction) -> u64 {
        self.inbox
            .state
            .bandwidth
            .rates(scope, direction, self.inbox.seams.clock.now_millis())
            .map_or(0, |r| r.piece_bytes_per_second)
    }
}

pub(super) fn port_result(family: Option<crate::net::IpFamily>, bytes: &[u8]) -> Value {
    use crate::net::IpFamily::{V4, V6};

    let open = ("port_is_open", bytes.starts_with(b"1").into());
    let protocol = match family {
        Some(V4) => "ipv4",
        Some(V6) => "ipv6",
        None => return super::actor_commands::object([open]),
    };
    super::actor_commands::object([open, ("ip_protocol", protocol.into())])
}

impl SessionActor {
    pub(super) fn announce_request<'a>(
        &self,
        announce: &'a DueAnnounce,
    ) -> Result<AnnounceRequest<'a>, EngineError> {
        let state = &self.inbox.state;
        let hash = announce.tier.info_hash;
        let entry = state
            .torrents
            .id_by_hash(&hash)
            .and_then(|id| state.torrents.torrents.get(&id))
            .ok_or_else(|| io::Error::new(io::ErrorKind::NotFound, "tracker torrent is missing"))?;
        let port = self
            .network
            .discovery
            .portmap
            .as_ref()
            .and_then(|portmap| portmap.advertised_port())
            .or(self.network.port)
            .ok_or_else(|| io::Error::other("no peer listener"))?;
        let blocks = entry.torrent.blocks;
        let missing: u64 = (0..blocks.block_count())
            .filter(|&b| !entry.torrent.completed_blocks.test(b as usize))
            .map(|b| u64::from(blocks.block_size_at(b)))
            .sum();
        let ipv4 = self
            .network
            .discovery
            .ip_cache
            .global_addr(IpFamily::V4)
            .ok()
            .flatten()
            .and_then(|ip| match ip {
                IpAddr::V4(ip) => Some(ip),
                _ => None,
            });
        let ipv6 = self
            .network
            .discovery
            .ip_cache
            .global_addr(IpFamily::V6)
            .ok()
            .flatten()
            .and_then(|ip| match ip {
                IpAddr::V6(ip) => Some(ip),
                _ => None,
            });
        Ok(AnnounceRequest {
            info_hash: hash,
            peer_id: self.network.peer_id.0,
            port: port.get(),
            uploaded: entry.resume.uploaded.unwrap_or_default(),
            downloaded: entry.resume.downloaded.unwrap_or_default(),
            left: missing,
            corrupt: entry.resume.corrupt.unwrap_or_default(),
            key: u32::from(port.get()),
            num_want: 80,
            event: announce.event,
            partial_seed: !is_complete(&entry.torrent)
                && crate::torrent::completion::completeness(entry)
                    == crate::torrent::completion::Completeness::PartialSeed,
            require_crypto: self
                .inbox
                .config
                .raw_settings
                .get("encryption")
                .and_then(tr_codec::json::Value::as_str)
                == Some("required"),
            ipv4,
            ipv6,
            tracker_id: announce.tracker_token.as_deref(),
        })
    }

    pub(super) fn tracker_http_result(&mut self, job: TrackerJob, bytes: Vec<u8>) {
        match job {
            TrackerJob::Announce(job) => {
                let v6 = self.network.discovery.policy.family_policy() == FamilyPolicy::DualStack;
                let Ok(response) = parse_announce(&bytes, v6) else {
                    return self.tracker_failed(TrackerJob::Announce(job));
                };
                if response.failure.is_some() {
                    return self.tracker_failed(TrackerJob::Announce(job));
                }
                let counts = TrackerCounts {
                    seeders: response.complete,
                    leechers: response.incomplete,
                    downloads: response.downloaded,
                    downloaders: None,
                };
                self.tracker_announced(
                    job,
                    AnnounceUpdate {
                        interval: response.interval.unwrap_or(1800),
                        min_interval: response.min_interval.unwrap_or(0),
                        counts,
                        tracker_id: response.tracker_id,
                    },
                    response.peers.into_iter().chain(response.peers6),
                );
            }
            TrackerJob::Scrape(job) => {
                let Ok(response) = parse_scrape(&bytes) else {
                    return self.tracker_failed(TrackerJob::Scrape(job));
                };
                if response.failure.is_some() {
                    return self.tracker_failed(TrackerJob::Scrape(job));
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
                    ScrapeUpdate {
                        min_interval: response.min_interval.unwrap_or(0),
                        rows,
                    },
                );
            }
        }
    }
}

use super::actor_local::LocalCompletion;
use crate::disk::DiskJobKind;
use crate::net::bind::BindAddresses;
use crate::net::ip_cache::{IpCache, IpQuery};

pub(super) struct IpRouteDone {
    pub(super) port: tr_codec::Port,
    pub(super) cache: IpCache,
    pub(super) queries: Vec<IpQuery>,
}

impl SessionActor {
    pub(super) fn refresh_global_ip(&mut self) {
        if self.inbox.config.profile.is_strict() || self.work.reserve().is_err() {
            return;
        }
        let Some(port) = self.network.port else {
            return;
        };
        let config = &self.inbox.config;
        let addr = |name| {
            config
                .raw_settings
                .get(name)
                .and_then(Value::as_str)
                .unwrap_or_default()
        };
        let Ok(binds) = BindAddresses::parse(
            addr("bind_address_ipv4"),
            addr("bind_address_ipv6"),
            config.profile,
        ) else {
            return;
        };
        let fresh = IpCache::new(config.profile, binds);
        let cache = std::mem::replace(&mut self.network.discovery.ip_cache, fresh);
        let now = self.inbox.seams.clock.now_unix();
        let profile = self.network.discovery.policy.family_policy();
        let _ = self.work.disk(
            DiskJobKind::Read,
            move || super::actor_local::discover_ip_routes(cache, profile, now, port),
            |result| super::Completion::Local(Box::new(LocalCompletion::IpRoute(result.ok()))),
        );
    }
}
