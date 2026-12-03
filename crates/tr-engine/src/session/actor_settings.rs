//! Validate live configuration off the actor and commit compatible settings.

use std::collections::BTreeMap;
use std::io;

use http::HeaderMap;
use tr_codec::InfoHash;
use tr_codec::json::Value;
use tr_codec::wire::tracker_dht::UdpAnnounceReq;

use super::actor_commands::{object, respond, udp_announce};
use super::actor_fetch::FetchJob;
use super::{Completion, SessionActor};
use crate::discovery::announcer::AnnounceEvent;
use crate::discovery::tracker_http::announce_url;
use crate::discovery::tracker_udp::{TrackerRequest, UdpOptions, UdpTracker};
use crate::disk::DiskJobKind;
use crate::error::EngineError;
use crate::net::udp_mux::UdpProtocol;
use crate::net::{FamilyPolicy, IpFamily, dns, ssrf::SsrfPolicy};
use crate::seams::{EnvMode, RngMode};
use crate::session::listeners::{UdpIngress, UdpIngressReceiver};
use crate::session::on_io::transport_prefs;
use crate::session::{Reply, settings};
use crate::spawner::DnsProcPool;

impl SessionActor {
    pub(super) fn session_view(&self) -> crate::view::session_view::SessionView<'_> {
        let tcp_pref = transport_prefs(&self.inbox.config.raw_settings).1;
        crate::view::session_view::SessionView {
            settings: &self.inbox.config.raw_settings,
            config_dir: &self.inbox.config.config_dir,
            download_dir_free_space: self.work.free_space,
            blocklist_size: self.inbox.state.blocklist.ranges().len(),
            session_id: &self.session_id,
            tcp_enabled: self.network.port.is_some() && tcp_pref,
        }
    }
}

impl SessionActor {
    pub(super) fn apply_settings(
        &mut self,
        change: settings::SettingsChange,
    ) -> Result<(), EngineError> {
        if change.rebind {
            let mut config = self.inbox.config.clone();
            config.raw_settings = change.raw.clone();
            let dns = self
                .work
                .dns
                .as_mut()
                .ok_or_else(|| super::busy("DNS/process pool is busy"))?;
            let mut next =
                super::Network::start(&config, &self.inbox.state, &self.inbox.seams, dns)?;
            next.local.generation = self.network.local.generation.wrapping_add(1);
            let current: Vec<_> = self.network.peers_by_id.keys().copied().collect();
            for peer in current {
                self.disconnect(peer);
            }
            self.network = next;
            self.register_torrents();
        }
        let raw = &mut self.inbox.config;
        let clock = &self.inbox.seams.clock;
        settings::apply(raw, &mut self.inbox.state, change, clock);
        let utp_ok = transport_prefs(&self.inbox.config.raw_settings).0;
        let has_port = self.network.port.is_some();
        self.network.utp.set_enabled(utp_ok && has_port);
        self.publish(crate::session::EngineEvent::SessionChanged);
        Ok(())
    }
}

pub(super) struct SettingsDone {
    reply: Reply<Value>,
    prior: Value,
    result: Result<settings::SettingsChange, EngineError>,
}

impl SessionActor {
    pub(super) fn prepare_settings(&mut self, args: Value, reply: Reply<Value>) {
        if let Err(error) = self.work.reserve() {
            return respond(reply, Err(error));
        }
        let cfg = self.inbox.config.clone();
        let prior = cfg.raw_settings.clone();
        let _ = self.work.disk(
            DiskJobKind::Read,
            move || settings::prepare(&cfg, &args),
            |result| {
                Completion::Settings(Box::new(SettingsDone {
                    reply,
                    prior,
                    result: result.and_then(std::convert::identity),
                }))
            },
        );
    }

    pub(super) fn finish_settings(&mut self, done: SettingsDone) {
        let result = if self.inbox.config.raw_settings == done.prior {
            done.result
                .and_then(|change| self.apply_settings(change))
                .map(|()| object([]))
        } else {
            Err(super::busy(
                "session settings changed while validating the request",
            ))
        };
        respond(done.reply, result);
    }
}

enum StopJob {
    Http(FetchJob),
    Udp(String, UdpAnnounceReq),
}

pub(super) struct StoppedAnnouncements {
    jobs: BTreeMap<InfoHash, Vec<StopJob>>,
    options: UdpOptions,
    rng: RngMode,
}

impl SessionActor {
    pub(super) fn prepare_stopped(&mut self) -> StoppedAnnouncements {
        let pending = std::mem::take(&mut self.network.tracker_jobs);
        for (_, job) in pending {
            self.tracker_failed(job);
        }
        let now = self.inbox.seams.clock.now_unix();
        let announcer = &mut self.network.discovery.announcer;
        for entry in self
            .inbox
            .state
            .torrents
            .torrents
            .values()
            .filter(|e| super::accepts_wire(e))
        {
            announcer.queue_event(entry.torrent.info_hash, AnnounceEvent::Stopped, now);
        }
        let options = self.udp_options();
        let mut jobs = BTreeMap::<_, Vec<_>>::new();
        for due in self.network.discovery.announcer.tick(now).announces {
            if due.event != AnnounceEvent::Stopped {
                continue;
            }
            let Ok(request) = self.announce_request(&due) else {
                continue;
            };
            let job = if due.url.starts_with("udp://") {
                if options.check_privacy().is_err() {
                    continue;
                }
                StopJob::Udp(due.url.clone(), udp_announce(&request))
            } else {
                let Ok(url) = announce_url(&due.url, &request, self.inbox.config.profile) else {
                    continue;
                };
                let Ok(job) = self.fetch_job(url, http::HeaderMap::new(), None) else {
                    continue;
                };
                StopJob::Http(job)
            };
            jobs.entry(due.tier.info_hash).or_default().push(job);
        }
        let rng = self.inbox.seams.rng.clone();
        StoppedAnnouncements { jobs, options, rng }
    }
}

impl StoppedAnnouncements {
    pub(super) async fn run(
        mut self,
        active: Vec<InfoHash>,
        dns: &mut DnsProcPool,
        mut udp: UdpIngressReceiver,
    ) {
        let _ = tokio::time::timeout(std::time::Duration::from_secs(2), async {
            for hash in active {
                let Some(jobs) = self.jobs.remove(&hash) else {
                    continue;
                };
                for job in jobs {
                    let secs = std::time::Duration::from_secs(1);
                    match job {
                        StopJob::Http(job) => {
                            let _ = tokio::time::timeout(secs, job.run_op(dns, None)).await;
                        }
                        StopJob::Udp(url, request) => {
                            let _ = tokio::time::timeout(
                                secs,
                                self.send_udp(&url, request, dns, &mut udp),
                            )
                            .await;
                        }
                    }
                }
            }
        })
        .await;
    }

    async fn send_udp(
        &mut self,
        url: &str,
        request: UdpAnnounceReq,
        pool: &mut DnsProcPool,
        udp: &mut UdpIngressReceiver,
    ) -> Result<(), EngineError> {
        let target = tr_codec::url::Url::parse_tracker(url)?;
        let dual_stack = self.options.family == FamilyPolicy::DualStack;
        let Some(endpoint) = dns::resolve(pool, &target.host_wo_brackets, target.port, dual_stack)
            .await?
            .into_iter()
            .next()
        else {
            return Ok(());
        };
        self.options.now = std::time::Instant::now();
        let mut tracker = UdpTracker::default();
        let transaction = tracker.begin(
            &udp.tx,
            &mut self.rng,
            endpoint,
            TrackerRequest::Announce(request),
            self.options,
        )?;
        while let Some(packet) = udp.packets.recv().await {
            if let UdpIngress::Datagram {
                protocol: UdpProtocol::Tracker,
                source,
                bytes,
            } = packet
                && tracker
                    .receive(&udp.tx, source, &bytes, std::time::Instant::now())
                    .is_some_and(|result| result.transaction == transaction)
            {
                break;
            }
        }
        Ok(())
    }
}

impl SessionActor {
    pub(super) fn fetch_job(
        &self,
        url: String,
        headers: HeaderMap,
        family: Option<IpFamily>,
    ) -> Result<FetchJob, EngineError> {
        let config = &self.inbox.config;
        let raw = &config.raw_settings;
        let proxy = raw.get("proxy_url").and_then(Value::as_str);
        let rpc_port =
            u16::try_from(settings::number(raw, "rpc_port", 9091)).map_err(io::Error::other)?;
        let redirects = config.allowed_redirect_origins.join(",");
        let overrides =
            EnvMode::Fixed([("TR_ALLOWED_REDIRECT_ORIGINS".into(), redirects.into())].into());
        let policy = SsrfPolicy::new(
            config.profile,
            Some(config.allow_private_fetch),
            config.allow_any_fetch_target,
            rpc_port,
            &overrides,
        )?;
        Ok(FetchJob {
            url,
            headers,
            env: self.inbox.seams.env.clone(),
            policy,
            cookies: self.inbox.state.cookies.clone(),
            raw_proxy: proxy.map(str::to_owned),
            profile: config.profile,
            bind: self.network.discovery.policy.binds(),
            ipv6: family != Some(IpFamily::V4)
                && self.network.discovery.policy.family_policy() == FamilyPolicy::DualStack,
            now: self.inbox.seams.clock.now_unix(),
        })
    }
}

pub(super) fn handshake_attempt(
    peer: crate::peer::PeerAddr,
    transport: crate::peer::TransportKind,
    hash: Option<InfoHash>,
) -> crate::peer::handshake::HandshakeAttempt {
    use crate::peer::PeerDirection::{Inbound, Outbound};
    let direction = if hash.is_some() { Outbound } else { Inbound };
    crate::peer::handshake::HandshakeAttempt {
        peer,
        transport,
        direction,
        expected_hash: hash,
    }
}
