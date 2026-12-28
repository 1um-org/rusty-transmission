//! Validate live configuration off the actor and commit compatible settings.

use std::collections::{BTreeMap, BTreeSet, VecDeque};

use http::HeaderMap;
use tokio::time::Instant;
use tr_codec::InfoHash;
use tr_codec::json::Value;
use tr_codec::wire::tracker_dht::UdpAnnounceReq;

use super::actor_commands::{object, respond, udp_announce};
use super::actor_fetch::FetchJob;
use super::{Completion, SessionActor};
use crate::discovery::announcer::{AnnounceEvent, DueAnnounce};
use crate::discovery::tracker_http::announce_url;
use crate::discovery::tracker_udp::{TrackerRequest, UdpOptions, UdpTracker};
use crate::disk::DiskJobKind;
use crate::error::EngineError;
use crate::net::http_caps::ResponseKind;
use crate::net::tls::SharedTlsConfig;
use crate::net::udp_mux::UdpProtocol;
use crate::net::{IpFamily, dns, ssrf::SsrfPolicy};
use crate::seams::{EnvMode, RngMode};
use crate::session::listeners::{UdpIngress, UdpIngressReceiver};
use crate::session::on_io::transport_prefs;
use crate::session::{Reply, settings};
use crate::spawner::DnsProcPool;

pub(super) struct SettingsDone {
    reply: Reply<Value>,
    prior: Value,
    result: Result<settings::SettingsChange, EngineError>,
}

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

    pub(super) fn prepare_settings(&mut self, args: Value, reply: Reply<Value>) {
        if let Err(error) = self.work.admit() {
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

    pub(super) async fn finish_settings(&mut self, done: SettingsDone) {
        let result = if self.inbox.config.raw_settings == done.prior {
            match done.result {
                Ok(change) => self.apply_settings(change).await.map(|()| object([])),
                Err(error) => Err(error),
            }
        } else {
            Err(super::busy(
                "session settings changed while validating the request",
            ))
        };
        if let Err(error) = &result
            && self.inbox.config.profile.is_strict()
        {
            let net = self.network.discovery.announcer.net_counters();
            net.vpn_setting_watch(error);
        }
        respond(done.reply, result);
    }

    pub(super) fn prepare_stopped(&mut self, until: Instant) -> StoppedAnnouncements {
        self.network.tracker_jobs.clear();
        let now = self.inbox.seams.clock.now_unix();
        let announcer = &mut self.network.discovery.announcer;
        announcer.abort_in_flight(true);
        let torrents = &self.inbox.state.torrents.torrents;
        for entry in torrents.values().filter(|e| super::accepts_wire(e)) {
            announcer.queue_event(entry.torrent.info_hash, AnnounceEvent::Stopped, now);
        }
        let options = self.udp_options();
        let ssrf = self.ssrf_policy().ok();
        let mut jobs = BTreeMap::<_, Vec<_>>::new();
        let mut retiring = BTreeSet::new();
        // Ticks are budgeted and a tier yields one retiring tracker at a time. A torrent's first
        // stop is built as soon as it is due; extra ones wait until no first stop is left.
        let mut started = BTreeSet::new();
        let mut extras = VecDeque::new();
        while Instant::now() < until {
            let due = self.network.discovery.announcer.tick(now).announces;
            let batch = if due.is_empty() {
                let Some(extra) = extras.pop_front() else {
                    break;
                };
                vec![extra]
            } else {
                let (first, more) = split_first_stops(due, &mut started);
                extras.extend(more);
                first
            };
            for due in batch {
                if Instant::now() >= until {
                    break;
                }
                let request = self.announce_request(&due);
                if due.retired.is_some() {
                    retiring.insert(due.tier.info_hash);
                    self.network.discovery.announcer.finish_announce(
                        &due,
                        Ok(Default::default()),
                        now,
                        &mut self.inbox.seams.rng,
                    );
                }
                let Ok(request) = request else {
                    continue;
                };
                let job = if due.url.starts_with("udp://") {
                    if options.check_privacy().is_err() || ssrf.is_none() {
                        continue;
                    }
                    StopJob::Udp(due.url.clone(), udp_announce(&request))
                } else {
                    let Ok(url) = announce_url(&due.url, &request, self.inbox.config.profile)
                    else {
                        continue;
                    };
                    let Ok(job) = self.fetch_job(url, http::HeaderMap::new(), None) else {
                        continue;
                    };
                    StopJob::Http(job)
                };
                jobs.entry(due.tier.info_hash).or_default().push(job);
            }
        }
        let rng = self.inbox.seams.rng.clone();
        let tls = self.network.tls.clone();
        StoppedAnnouncements {
            jobs,
            retiring,
            options,
            rng,
            ssrf,
            tls,
        }
    }

    pub(super) fn ssrf_policy(&self) -> Result<SsrfPolicy, EngineError> {
        let pin = &self.reload_pin;
        let redirects = pin.allowed_redirect_origins().join(",");
        let overrides =
            EnvMode::Fixed([("TR_ALLOWED_REDIRECT_ORIGINS".into(), redirects.into())].into());
        SsrfPolicy::new(
            self.inbox.config.profile,
            Some(pin.allow_private_fetch()),
            pin.allow_any_fetch_target(),
            pin.live_rpc_port(),
            &overrides,
        )
    }

    pub(super) fn fetch_job(
        &self,
        url: String,
        headers: HeaderMap,
        family: Option<IpFamily>,
    ) -> Result<FetchJob, EngineError> {
        let config = &self.inbox.config;
        let proxy = config.raw_settings.get("proxy_url").and_then(Value::as_str);
        let policy = self.network.discovery.policy;
        let mut bind = policy.binds();
        if family == Some(IpFamily::V6) {
            bind.ipv4_enabled = false;
        }
        Ok(FetchJob {
            url,
            headers,
            env: self.inbox.seams.env.clone(),
            policy: self.ssrf_policy()?,
            cookies: self.inbox.state.cookies.clone(),
            raw_proxy: proxy.map(str::to_owned),
            profile: config.profile,
            bind,
            ipv6: family != Some(IpFamily::V4) && policy.family_policy().allows(IpFamily::V6),
            now: self.inbox.seams.clock.now_unix(),
        })
    }
}

/// Splits a tick's stops into each torrent's first one and the rest, across ticks.
fn split_first_stops(
    due: Vec<DueAnnounce>,
    started: &mut BTreeSet<InfoHash>,
) -> (Vec<DueAnnounce>, Vec<DueAnnounce>) {
    due.into_iter()
        .filter(|due| due.event == AnnounceEvent::Stopped)
        .partition(|due| started.insert(due.tier.info_hash))
}

enum StopJob {
    Http(FetchJob),
    Udp(String, UdpAnnounceReq),
}

pub(super) struct StoppedAnnouncements {
    jobs: BTreeMap<InfoHash, Vec<StopJob>>,
    /// Owed a retirement stop even when not active, such as while verifying.
    retiring: BTreeSet<InfoHash>,
    options: UdpOptions,
    rng: RngMode,
    ssrf: Option<SsrfPolicy>,
    tls: Option<SharedTlsConfig>,
}

impl StoppedAnnouncements {
    pub(super) async fn run(
        mut self,
        active: Vec<InfoHash>,
        dns: &mut DnsProcPool,
        mut udp: UdpIngressReceiver,
    ) {
        let _ = tokio::time::timeout(std::time::Duration::from_secs(2), async {
            // Every torrent's first stop goes before anyone's extra ones.
            let mut ordered: Vec<_> = active
                .iter()
                .chain(&self.retiring)
                .filter_map(|hash| self.jobs.remove(hash))
                .flat_map(|jobs| jobs.into_iter().enumerate())
                .collect();
            ordered.sort_by_key(|&(round, _)| round);
            {
                for (_, job) in ordered {
                    let secs = std::time::Duration::from_secs(1);
                    match job {
                        StopJob::Http(job) => {
                            if self.tls.is_none() && job_needs_tls(&job) {
                                self.tls = SharedTlsConfig::from_env(&job.env).ok();
                            }
                            let mut transferred = 0;
                            let tls = self.tls.as_ref();
                            let fut = job.run_op_tls(
                                dns,
                                tls,
                                ResponseKind::Announce,
                                None,
                                &mut transferred,
                            );
                            let _ = tokio::time::timeout(secs, fut).await;
                        }
                        StopJob::Udp(url, request) => {
                            let fut = self.send_udp(&url, request, dns, &mut udp);
                            let _ = tokio::time::timeout(secs, fut).await;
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
        let allow_v6 = self.options.family.allows(IpFamily::V6);
        let Some(endpoint) = dns::resolve(pool, &target.host_wo_brackets, target.port, allow_v6)
            .await?
            .into_iter()
            .find(|&addr| self.options.family.allows_addr(addr))
        else {
            return Ok(());
        };
        let Some(ssrf) = self.ssrf.clone() else {
            return Ok(());
        };
        self.options.now = std::time::Instant::now();
        let mut tracker = UdpTracker::default().with_ssrf(ssrf);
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

fn job_needs_tls(job: &FetchJob) -> bool {
    job.url.starts_with("https://")
        || job
            .raw_proxy
            .as_deref()
            .is_some_and(|p| p.trim_start().to_ascii_lowercase().starts_with("https"))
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

#[cfg(test)]
#[path = "actor_settings_tests.rs"]
mod tests;
