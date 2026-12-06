//! Apply settings changes, rebinding listeners in place when the port changes.

use std::mem::{replace, swap, take};
use std::net::IpAddr;
use std::path::PathBuf;

use tokio::sync::mpsc;
use tr_codec::json::Value;

use super::{Network, SessionActor, actor_peer::torrent_changed};
use crate::discovery::announcer::AnnounceEvent;
use crate::discovery::dht::{DhtConfig, DhtHandle};
use crate::discovery::{DiscoveryPolicy, DiscoveryToggles, lpd::Lpd, portmap::Portmap};
use crate::error::EngineError;
use crate::net::{IpFamily, bind::BindAddresses, proxy::ProxyConfig, udp_mux::UdpTx};
use crate::seams::PrivacyProfile;
use crate::session::listeners::{UdpIngressReceiver, dht_event_channel};
use crate::session::on_peer::effective_peer_limit;
use crate::session::{layout_queue::LayoutQueue, on_io::transport_prefs, settings};
use crate::spawner::ReactorTasks;
use crate::torrent::state::is_complete;

fn str_setting<'a>(src: &'a Value, key: &str) -> &'a str {
    src.get(key).and_then(Value::as_str).unwrap_or_default()
}

fn kernel_udp(profile: PrivacyProfile, raw: &Value) -> bool {
    !(profile.is_strict() && !str_setting(raw, "proxy_url").is_empty())
}

fn busy_dns() -> EngineError {
    super::busy("DNS/process pool is busy")
}

fn ip_clash(a: Option<IpAddr>, b: Option<IpAddr>) -> bool {
    matches!((a, b), (Some(x), Some(y)) if x == y || x.is_unspecified() || y.is_unspecified())
}

pub(super) fn discovery_policy(
    profile: PrivacyProfile,
    addresses: BindAddresses,
    raw: &Value,
) -> (DiscoveryPolicy, bool) {
    let udp = kernel_udp(profile, raw);
    let mut toggles = DiscoveryToggles::defaults_for(profile);
    toggles.dht = udp && settings::flag(raw, "dht_enabled", false);
    toggles.lpd = udp && settings::flag(raw, "lpd_enabled", false);
    toggles.portmap = udp && settings::flag(raw, "port_forwarding_enabled", false);
    (DiscoveryPolicy::new(profile, addresses, toggles), udp)
}

impl SessionActor {
    pub(super) fn apply_settings(
        &mut self,
        change: settings::SettingsChange,
    ) -> Result<(), EngineError> {
        let keys = ["dht_enabled", "lpd_enabled", "port_forwarding_enabled"];
        let flag = |v, k| settings::flag(v, k, false);
        let cfg = &self.inbox.config.raw_settings;
        let mut run_toggles = change.network_flags_changed
            && keys.iter().any(|k| flag(cfg, k) != flag(&change.raw, k));
        let profile = self.inbox.config.profile;
        if change.rebind && !self.same_listener_binding(&change.raw) {
            let same_binds = self.parse_binding(&change.raw).is_some_and(|(s, _)| s);
            let old_udp = kernel_udp(profile, &self.inbox.config.raw_settings);
            if same_binds && old_udp == kernel_udp(profile, &change.raw) {
                let url = change.raw.get("proxy_url").and_then(Value::as_str);
                self.network.dial.proxy = ProxyConfig::from_settings(url, &self.inbox.seams.env)?;
            } else {
                self.rebind_network(change.raw.clone())?;
                run_toggles = false;
            }
        }
        if run_toggles {
            self.apply_discovery_toggles(&change.raw)?;
        }
        if change.network_flags_changed {
            self.network.manager.global_limit = super::actor_network::global_limit(&change.raw);
            for (&id, entry) in &self.inbox.state.torrents.torrents {
                let limit = effective_peer_limit(entry, &change.raw);
                self.network.manager.register_torrent(id, Some(limit));
            }
        }
        let paths_changed = ["download_dir", "incomplete_dir", "incomplete_dir_enabled"]
            .iter()
            .any(|k| self.inbox.config.raw_settings.get(k) != change.raw.get(k));
        let cache_mib = |v: &Value| settings::number(v, "cache_size_mib", 4).min(64) as usize;
        let new_cache = cache_mib(&change.raw);
        let cache_changed = new_cache != cache_mib(&self.inbox.config.raw_settings);
        let clock = &self.inbox.seams.clock;
        let demoted = settings::apply(&mut self.inbox.config, &mut self.inbox.state, change, clock);
        let now = clock.now_unix();
        for (id, hash) in &demoted {
            let torrents = &self.inbox.state.torrents.torrents;
            let done = torrents.get(id).is_some_and(|e| is_complete(&e.torrent));
            self.network.manager.set_torrent_state(*id, false, done);
            let ann = &mut self.network.discovery.announcer;
            ann.queue_event(*hash, AnnounceEvent::Stopped, now);
            for p in self.network.book.torrent_peers(*id).to_vec() {
                self.disconnect(p);
            }
            self.publish(torrent_changed(*id));
        }
        if !demoted.is_empty() {
            self.touch_view();
        }
        if paths_changed {
            let st = &self.inbox.state;
            let ids: Vec<_> = st
                .torrents
                .torrents
                .iter()
                .filter(|&(id, e)| super::accepts_wire(e) || st.cache.has_torrent_blocks(id.0))
                .map(|(id, _)| *id)
                .collect();
            for id in ids {
                self.invalidate_layout(id);
            }
        }
        if cache_changed {
            self.inbox.state.cache.set_max_bytes(new_cache << 20);
            self.flush_wire_disk_if_needed(true);
        }
        let raw_cfg = &self.inbox.config.raw_settings;
        let utp_ok = kernel_udp(profile, raw_cfg) && transport_prefs(raw_cfg).0;
        let has_port = self.network.port.is_some();
        self.network.utp.set_enabled(utp_ok && has_port);
        self.publish(crate::session::EngineEvent::SessionChanged);
        Ok(())
    }

    fn disconnect_all(&mut self) {
        for peer in self.network.peers_by_id.keys().copied().collect::<Vec<_>>() {
            self.disconnect(peer);
        }
    }

    /// Swap listeners (TCP/UDP/LPD/portmap/DHT) while keeping layouts, metadata and announcer.
    fn rebind_network(&mut self, raw: Value) -> Result<(), EngineError> {
        let mut config = self.inbox.config.clone();
        config.raw_settings = raw;
        if self.work.dns.is_none() {
            return Err(busy_dns());
        }
        let pb = self.parse_binding(&config.raw_settings);
        if pb.is_some_and(|(_, o)| o) {
            self.drop_sockets();
        }
        let dns = self.work.dns.as_mut().ok_or_else(busy_dns)?;
        // Fallible bind happens before teardown unless the new IP/port overlaps live sockets.
        let mut next = Network::start(&config, &self.inbox.state, &self.inbox.seams, dns)?;
        next.local.generation = self.network.local.generation.wrapping_add(1);
        next.local.lpd_gen = self.network.local.lpd_gen.wrapping_add(1);
        self.disconnect_all();
        let mut old = replace(&mut self.network, next);
        // Old UDP txids die with the old socket: reset in-flight markers, drop the jobs.
        old.discovery.announcer.abort_udp_in_flight();
        old.tracker_jobs.clear();
        let net = &mut self.network;
        if net.discovery.policy.binds() == old.discovery.policy.binds() {
            swap(&mut net.discovery.ip_cache, &mut old.discovery.ip_cache);
        }
        net.layouts = take(&mut old.layouts);
        net.metadata = take(&mut old.metadata);
        net.active_webseeds = take(&mut old.active_webseeds);
        net.layout_queue = replace(&mut old.layout_queue, LayoutQueue::new(64));
        net.layout_gen = take(&mut old.layout_gen);
        net.layout_epoch = old.layout_epoch;
        swap(&mut net.http_in_flight, &mut old.http_in_flight);
        swap(&mut net.http_cancel, &mut old.http_cancel);
        swap(&mut net.tls, &mut old.tls);
        swap(&mut net.strikes, &mut old.strikes);
        swap(&mut net.dns, &mut old.dns);
        for &id in old.local.layout_pending.keys() {
            net.layout_queue.remove(id);
            net.local.reserve_layout(id);
            net.layout_queue.enqueue(id);
        }
        // register_torrents reads the live settings; expose the new ones until apply commits them.
        let prior = replace(&mut self.inbox.config.raw_settings, config.raw_settings);
        self.register_torrents();
        self.inbox.config.raw_settings = prior;
        let ann = &mut self.network.discovery.announcer;
        swap(ann, &mut old.discovery.announcer);
        self.pump_layouts();
        Ok(())
    }

    fn drop_sockets(&mut self) {
        self.disconnect_all();
        let n = &mut self.network;
        (n.discovery.lpd, n.discovery.dht, n.discovery.portmap) = (None, None, None);
        n.local.reset_portmap();
        n.local.reset_lpd();
        let (tx, packets) = (UdpTx::channel().0, mpsc::channel(1).1);
        n.tcp = mpsc::channel(1).1;
        n.udp = UdpIngressReceiver { tx, packets };
        n.dht = dht_event_channel().1;
        n.tasks = ReactorTasks::default();
        n.sockets = ReactorTasks::default();
        n.port = None;
        n.utp.set_enabled(false);
    }

    fn parse_binding(&self, raw: &Value) -> Option<(bool, bool)> {
        let v4 = str_setting(raw, "bind_address_ipv4");
        let v6 = str_setting(raw, "bind_address_ipv6");
        let addresses = BindAddresses::parse(v4, v6, self.inbox.config.profile).ok()?;
        let port_val = raw.get("peer_port").map(|p| p.as_u64().unwrap_or(51413));
        let req = port_val.map(u16::try_from).transpose().ok()?;
        let same_port = match (req, self.network.port) {
            (Some(r), Some(live)) => r == live.get(),
            (None, None) => true,
            _ => false,
        };
        let old = self.network.discovery.policy.binds();
        let ov = ip_clash(
            old.effective_ipv4().map(IpAddr::V4),
            addresses.effective_ipv4().map(IpAddr::V4),
        ) || ip_clash(old.ipv6.map(IpAddr::V6), addresses.ipv6.map(IpAddr::V6));
        let (a, b) = (
            same_port && addresses == old,
            req.is_some() && same_port && ov,
        );
        Some((a, b))
    }

    fn same_listener_binding(&self, raw: &Value) -> bool {
        let cfg = &self.inbox.config.raw_settings;
        self.parse_binding(raw).is_some_and(|(s, _)| s)
            && str_setting(cfg, "proxy_url") == str_setting(raw, "proxy_url")
    }

    /// Toggle DHT/LPD/portmap in place while keeping live TCP/UDP listeners bound.
    fn apply_discovery_toggles(&mut self, raw: &Value) -> Result<(), EngineError> {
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
            let dns = self.work.dns.as_mut().ok_or_else(busy_dns)?;
            let (tx, rx) = dht_event_channel();
            let a = policy.binds();
            let cfg = DhtConfig {
                bootstrap_file: PathBuf::from("dht.bootstrap"),
                bootstrap_host: DhtConfig::DEFAULT_BOOTSTRAP.to_owned(),
                max_nodes: 300,
                state_dir: self.inbox.state.dirs.config.try_clone()?,
                v4_enabled: a.ipv4_enabled,
                v6_enabled: a.ipv6.is_some(),
            };
            let (udp_tx, tasks) = (self.network.udp.tx.clone(), &mut self.network.tasks);
            let h = DhtHandle::start(cfg, &self.inbox.seams, policy, udp_tx, tx, tasks, dns)?;
            Some((h, rx))
        } else {
            None
        };
        let n = &mut self.network;
        if !policy.enabled().dht || new_dht.is_some() {
            let fallback = || (None, dht_event_channel().1);
            let (h, rx) = new_dht.map_or_else(fallback, |(h, rx)| (Some(h), rx));
            (n.discovery.dht, n.dht, n.dht_cursor, n.local.dht_sweeping) = (h, rx, None, false);
        }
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
        if !allow_pm {
            n.discovery.portmap = None;
            n.local.reset_portmap();
        } else if let Some(portmap) = new_pm {
            n.discovery.portmap = Some(portmap);
        }
        n.discovery.policy = policy;
        Ok(())
    }
}
