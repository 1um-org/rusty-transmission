//! Apply settings changes, rebinding listeners in place when the port changes.

use tr_codec::json::Value;

use super::{SessionActor, actor_peer::torrent_changed};
use crate::discovery::{announcer::AnnounceEvent, dht::DhtHandle, lpd::Lpd, portmap::Portmap};
use crate::error::EngineError;
use crate::net::{IpFamily, proxy::ProxyConfig};
use crate::session::listeners::{dht_event_channel, start_session_dht};
use crate::session::{on_io::transport_prefs, on_peer::effective_peer_limit, settings};
use crate::torrent::state::is_done;

#[path = "actor_rebind_bind.rs"]
mod actor_rebind_bind;
use actor_rebind_bind::str_setting;

pub(super) fn kernel_udp(profile: crate::seams::PrivacyProfile, raw: &Value) -> bool {
    !(profile.is_strict() && !str_setting(raw, "proxy_url").is_empty())
}

pub(super) fn busy_dns() -> EngineError {
    super::busy("DNS/process pool is busy")
}

pub(super) fn discovery_policy(
    profile: crate::seams::PrivacyProfile,
    addresses: crate::net::bind::BindAddresses,
    raw: &Value,
) -> (crate::discovery::DiscoveryPolicy, bool) {
    let udp = kernel_udp(profile, raw);
    let mut toggles = crate::discovery::DiscoveryToggles::defaults_for(profile);
    toggles.dht = udp && settings::flag(raw, "dht_enabled", false);
    toggles.lpd = udp && settings::flag(raw, "lpd_enabled", false);
    toggles.portmap = udp && settings::flag(raw, "port_forwarding_enabled", false);
    (
        crate::discovery::DiscoveryPolicy::new(profile, addresses, toggles),
        udp,
    )
}

impl SessionActor {
    pub(super) async fn apply_settings(
        &mut self,
        change: settings::SettingsChange,
    ) -> Result<(), EngineError> {
        let keys = ["dht_enabled", "lpd_enabled", "port_forwarding_enabled"];
        let flag = |v, k| settings::flag(v, k, false);
        let cfg = &self.inbox.config.raw_settings;
        let mut run_toggles = change.network_flags_changed
            && keys.iter().any(|k| flag(cfg, k) != flag(&change.raw, k));
        let profile = self.inbox.config.profile;
        let tcp_flipped = transport_prefs(cfg).1 != transport_prefs(&change.raw).1;
        let rebind = change.rebind || self.network.port.is_none();
        if tcp_flipped || (rebind && !self.same_listener_binding(&change.raw)) {
            let same_binds = self.parse_binding(&change.raw).is_some_and(|(s, _)| s);
            let old_udp = kernel_udp(profile, &self.inbox.config.raw_settings);
            if !tcp_flipped && same_binds && old_udp == kernel_udp(profile, &change.raw) {
                let url = change.raw.get("proxy_url").and_then(Value::as_str);
                self.network.dial.proxy = ProxyConfig::from_settings(url, &self.inbox.seams.env)?;
            } else {
                self.reconcile_dht();
                self.network.dns.clear();
                self.rebind_network(change.raw.clone()).await?;
                self.network.dns.clear();
                run_toggles = false;
            }
        }
        if run_toggles {
            let old_dht = self.apply_discovery_toggles(&change.raw)?;
            let old_detail = old_dht.as_ref().map(|h| h.detail_receiver().clone());
            if old_dht.is_some() || self.network.discovery.dht.is_none() {
                self.finish_dht_stop(old_dht).await;
                self.fold_dht_detail(old_detail.map(|rx| *rx.borrow()), true);
            }
        }
        if change.rebind {
            self.network.local.rebind_retry = None;
        }
        if change.network_flags_changed {
            self.network.manager.global_limit = super::actor_network::global_limit(&change.raw);
            for (&id, entry) in &self.inbox.state.torrents.torrents {
                let limit = effective_peer_limit(entry, &change.raw);
                self.network.manager.register_torrent(id, Some(limit));
            }
        }
        // A prepared layout captures the paths and the preallocation mode.
        let layout_changed = [
            "download_dir",
            "incomplete_dir",
            "incomplete_dir_enabled",
            "preallocation",
        ]
        .iter()
        .any(|k| self.inbox.config.raw_settings.get(k) != change.raw.get(k));
        let trackers_changed = self.inbox.config.raw_settings.get("default_trackers")
            != change.raw.get("default_trackers");
        let cache_mib = |v: &Value| settings::cache_size_mib(v) as usize;
        let new_cache = cache_mib(&change.raw);
        let cache_changed = new_cache != cache_mib(&self.inbox.config.raw_settings);
        let scrape_paused = settings::flag(&change.raw, "scrape_paused_torrents_enabled", true);
        let now_unix = self.inbox.seams.clock.now_unix();
        self.network
            .discovery
            .announcer
            .set_scrape_paused(scrape_paused, now_unix);
        let was_bl = self.inbox.state.blocklist.is_enabled();
        let demoted = settings::apply(
            &mut self.inbox.config,
            &mut self.inbox.state,
            change,
            &self.inbox.seams.clock,
        );
        if !was_bl && self.inbox.state.blocklist.is_enabled() {
            let blocked = self
                .network
                .manager
                .prune_blocked(&self.inbox.state.blocklist);
            for peer in blocked {
                self.disconnect_with(peer, crate::stats::telemetry::DisconnectReason::Banned);
            }
        }
        let now = self.inbox.seams.clock.now_unix();
        if trackers_changed {
            self.sync_default_trackers(now);
        }
        for (id, hash) in &demoted {
            let map = &self.inbox.state.torrents.torrents;
            self.network
                .manager
                .set_torrent_state(*id, false, map.get(id).is_some_and(is_done));
            self.cancel_dht_hash(*hash);
            let ev = AnnounceEvent::Stopped;
            self.network.discovery.announcer.queue_event(*hash, ev, now);
            for p in self.network.book.torrent_peers(*id).to_vec() {
                self.disconnect_with(p, crate::stats::telemetry::DisconnectReason::StopOrShutdown);
            }
            self.publish(torrent_changed(*id));
        }
        if !demoted.is_empty() {
            self.touch_view();
        }
        if layout_changed {
            let (st, mut ids) = (&self.inbox.state, Vec::new());
            for (&id, e) in &st.torrents.torrents {
                if super::accepts_wire(e) || st.cache.has_torrent_blocks(id.0) {
                    ids.push(id);
                }
            }
            for id in ids {
                self.invalidate_layout(id);
            }
        }
        if cache_changed {
            self.inbox.state.cache.set_max_bytes(new_cache << 20);
            self.inbox.state.blocks.fit_cache(new_cache << 20);
            self.flush_wire_disk_if_needed(true);
        }
        let raw_cfg = &self.inbox.config.raw_settings;
        let utp_ok = kernel_udp(profile, raw_cfg) && transport_prefs(raw_cfg).0;
        self.network
            .utp
            .set_enabled(utp_ok && self.network.port.is_some());
        self.reconcile_dht();
        self.publish(crate::session::EngineEvent::SessionChanged);
        Ok(())
    }

    /// Toggle DHT/LPD/portmap in place while keeping live TCP/UDP listeners bound.
    #[inline(never)]
    fn apply_discovery_toggles(&mut self, raw: &Value) -> Result<Option<DhtHandle>, EngineError> {
        let binds = self.network.discovery.policy.binds();
        let (policy, _) = discovery_policy(self.inbox.config.profile, binds, raw);
        let port = self.network.port;
        let mut rng = self.inbox.seams.rng.clone();
        let allow_pm = policy.allows_portmap(IpFamily::V4) || policy.allows_portmap(IpFamily::V6);
        let disc = &self.network.discovery;
        let new_pm = port
            .filter(|_| allow_pm && disc.portmap.is_none() && !self.network.local.portmap_busy())
            .map(|p| Portmap::new(policy, p, &mut rng))
            .transpose()?;
        let new_dht = if port.is_some() && policy.enabled().dht && disc.dht.is_none() {
            let (tx, rx) = dht_event_channel();
            let h = start_session_dht(
                &self.inbox.state.dirs.config,
                &self.inbox.seams,
                policy,
                self.network.udp.tx.clone(),
                tx,
                &mut self.network.tasks,
                self.network.dns.clone(),
            )?;
            Some((h, rx))
        } else {
            None
        };
        let n = &mut self.network;
        let old_dht = if !policy.enabled().dht || new_dht.is_some() {
            let (h, rx) =
                new_dht.map_or_else(|| (None, dht_event_channel().1), |(h, r)| (Some(h), r));
            let old = std::mem::replace(&mut n.discovery.dht, h);
            (n.dht, n.dht_cursor, n.local.dht_sweeping) = (rx, None, false);
            old
        } else {
            None
        };
        if !policy.enabled().lpd {
            n.discovery.lpd = None;
            n.local.reset_lpd();
        } else if let Some(port) = port
            && n.discovery.lpd.is_none()
            && !n.local.lpd_busy
        {
            n.discovery.lpd = Lpd::bind(policy, port, &mut rng)
                .inspect_err(|err| log::warn!("LPD sockets unavailable: {err}"))
                .ok();
        }
        let stale_pm = (!allow_pm)
            .then(|| {
                n.local.reset_portmap();
                n.discovery.portmap.take()
            })
            .flatten();
        if allow_pm && let Some(portmap) = new_pm {
            n.discovery.portmap = Some(portmap);
        }
        n.discovery.policy = policy;
        if let Some(pm) = stale_pm {
            self.unmap_stale_portmap(pm);
        }
        Ok(old_dht)
    }
}

#[cfg(test)]
mod tests {
    use http::HeaderMap;
    use tr_codec::json::Value;

    use crate::discovery::blocklist::Blocklist;
    use crate::net::{FamilyPolicy, IpFamily, bind::BindAddresses};
    use crate::peer::PeerSource;
    use crate::seams::{ManualClock, PrivacyProfile};
    use crate::session::actor::actor_verify::post::memleak_tests::make_actor;
    use crate::session::{mediators::reload_blocklist, settings::SettingsChange};
    use crate::torrent::TorrentId;

    type TestResult = Result<(), Box<dyn std::error::Error>>;

    async fn apply_key(actor: &mut super::SessionActor, key: &str, val: Value) -> TestResult {
        let mut raw = actor.inbox.config.raw_settings.clone();
        raw.as_object_mut().ok_or("obj")?.insert(key.into(), val);
        let c = SettingsChange {
            raw,
            rebind: false,
            network_flags_changed: false,
        };
        actor.apply_settings(c).await?;
        Ok(())
    }

    #[tokio::test(flavor = "current_thread")]
    async fn apply_settings_recovers_missing_port_prunes_blocklist_and_propagates_v6_only()
    -> TestResult {
        let clock = ManualClock::new(200_000_000);
        let (mut actor, _tmp) = make_actor(&clock, "rebind-f05")?;
        assert!(actor.network.port.is_none());
        let (ttl, ip) = (std::time::Duration::from_secs(60), "127.0.0.1:80".parse()?);
        actor
            .network
            .dns
            .store("tracker.example", 80, vec![ip], ttl);
        assert_eq!(actor.network.dns.cache_len(), 1);
        apply_key(&mut actor, "peer_port", Value::from(0u64)).await?;
        assert!(actor.network.port.is_some() && actor.network.dns.cache_len() == 0);

        let mut bl = Blocklist::new(false);
        reload_blocklist(&mut bl, b"bad:198.51.100.1-198.51.100.10\n")?;
        actor.inbox.state.blocklist = bl;
        let (tid, bad_ip) = (TorrentId(7), "198.51.100.7:51413".parse()?);
        actor.network.manager.register_torrent(tid, Some(20));
        let (mgr, bl_ref) = (&mut actor.network.manager, &actor.inbox.state.blocklist);
        assert!(mgr.add_candidate(tid, bad_ip, PeerSource::Tracker, bl_ref)?);
        apply_key(&mut actor, "blocklist_enabled", Value::from(true)).await?;
        assert!(
            actor
                .network
                .manager
                .swarm(tid)
                .is_some_and(|s| s.candidates.is_empty())
        );

        let v6_only = BindAddresses::parse("", "::1", PrivacyProfile::VpnStrict)?;
        let raw = &actor.inbox.config.raw_settings;
        let (policy, _) = super::discovery_policy(PrivacyProfile::VpnStrict, v6_only, raw);
        assert_eq!(policy.family_policy(), FamilyPolicy::V6Only);
        actor.network.discovery.policy = policy;
        let job = actor.fetch_job("http://[::1]:80/".into(), HeaderMap::new(), None)?;
        assert!(job.ipv6 && !job.bind.ipv4_enabled && job.bind.ipv6.is_some());
        let h = HeaderMap::new();
        let v4_job = actor.fetch_job("http://127.0.0.1:80/".into(), h, Some(IpFamily::V4))?;
        assert!(!v4_job.ipv6);
        tokio::join!(
            actor.network.sockets.shutdown(),
            actor.network.tasks.shutdown()
        );
        Ok(())
    }
}
