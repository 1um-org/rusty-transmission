//! Apply settings changes, rebinding listeners in place when the port changes.

use std::mem::{swap, take};
use std::path::PathBuf;

use tr_codec::json::Value;

use super::Network;
use super::SessionActor;
use super::actor_peer::torrent_changed;
use crate::discovery::announcer::AnnounceEvent;
use crate::discovery::dht::{DhtConfig, DhtHandle};
use crate::discovery::lpd::Lpd;
use crate::discovery::portmap::Portmap;
use crate::discovery::{DiscoveryPolicy, DiscoveryToggles};
use crate::error::EngineError;
use crate::net::IpFamily;
use crate::net::bind::BindAddresses;
use crate::seams::PrivacyProfile;
use crate::session::listeners::dht_event_channel;
use crate::session::on_io::transport_prefs;
use crate::session::on_peer::effective_peer_limit;
use crate::session::settings;
use crate::torrent::state::is_complete;

/// Settings that decide where torrent data lives; only these invalidate layouts.
const STORAGE_KEYS: [&str; 3] = ["download_dir", "incomplete_dir", "incomplete_dir_enabled"];

fn discovery_toggled(prev: &Value, next: &Value) -> bool {
    ["dht_enabled", "lpd_enabled", "port_forwarding_enabled"]
        .iter()
        .any(|k| settings::flag(prev, k, false) != settings::flag(next, k, false))
}

fn str_setting<'a>(src: &'a Value, key: &str) -> &'a str {
    src.get(key).and_then(Value::as_str).unwrap_or_default()
}

pub(super) fn discovery_policy(
    profile: PrivacyProfile,
    addresses: BindAddresses,
    raw: &Value,
) -> (DiscoveryPolicy, bool) {
    let proxied = !raw
        .get("proxy_url")
        .and_then(Value::as_str)
        .unwrap_or_default()
        .is_empty();
    let mut toggles = DiscoveryToggles::defaults_for(profile);
    toggles.dht = settings::flag(raw, "dht_enabled", false);
    toggles.lpd = settings::flag(raw, "lpd_enabled", false);
    toggles.portmap = settings::flag(raw, "port_forwarding_enabled", false);
    let kernel_udp = !(profile.is_strict() && proxied);
    if !kernel_udp {
        toggles.dht = false;
        toggles.lpd = false;
        toggles.portmap = false;
    }
    (
        DiscoveryPolicy::new(profile, addresses, toggles),
        kernel_udp,
    )
}

impl SessionActor {
    pub(super) fn apply_settings(
        &mut self,
        change: settings::SettingsChange,
    ) -> Result<(), EngineError> {
        let toggled = change.network_flags_changed
            && discovery_toggled(&self.inbox.config.raw_settings, &change.raw);
        let rebind = change.rebind && !self.same_listener_binding(&change.raw);
        if rebind {
            self.rebind_network(change.raw.clone())?;
        } else if toggled {
            self.apply_discovery_toggles(&change.raw)?;
        }
        if change.network_flags_changed {
            self.network.manager.global_limit = super::actor_network::global_limit(&change.raw);
            for (&id, entry) in &self.inbox.state.torrents.torrents {
                let limit = effective_peer_limit(entry, &change.raw);
                self.network.manager.register_torrent(id, Some(limit));
            }
        }
        let paths_changed = STORAGE_KEYS
            .iter()
            .any(|k| self.inbox.config.raw_settings.get(k) != change.raw.get(k));
        let cache_mib = |v: &Value| settings::number(v, "cache_size_mib", 4).min(64) as usize;
        let new_cache = cache_mib(&change.raw);
        let cache_changed = new_cache != cache_mib(&self.inbox.config.raw_settings);
        let raw = &mut self.inbox.config;
        let clock = &self.inbox.seams.clock;
        let demoted = settings::apply(raw, &mut self.inbox.state, change, clock);
        let now = clock.now_unix();
        for (id, hash) in &demoted {
            let done = self
                .inbox
                .state
                .torrents
                .torrents
                .get(id)
                .is_some_and(|e| is_complete(&e.torrent));
            self.network.manager.set_torrent_state(*id, false, done);
            self.network
                .discovery
                .announcer
                .queue_event(*hash, AnnounceEvent::Stopped, now);
            for p in self.network.book.torrent_peers(*id).to_vec() {
                self.disconnect(p);
            }
            self.publish(torrent_changed(*id));
        }
        if !demoted.is_empty() {
            self.touch_view();
        }
        if paths_changed {
            let ids: Vec<_> = self.inbox.state.torrents.torrents.keys().copied().collect();
            for id in ids {
                self.prepare_layout(id);
            }
        }
        if cache_changed {
            self.inbox
                .state
                .cache
                .set_max_bytes(new_cache * 1024 * 1024);
            self.flush_wire_disk_if_needed(true);
        }
        let utp_ok = transport_prefs(&self.inbox.config.raw_settings).0;
        let has_port = self.network.port.is_some();
        self.network.utp.set_enabled(utp_ok && has_port);
        self.publish(crate::session::EngineEvent::SessionChanged);
        Ok(())
    }

    /// Swap listeners (TCP/UDP/LPD/portmap/DHT) while keeping layouts, metadata and announcer.
    fn rebind_network(&mut self, raw: Value) -> Result<(), EngineError> {
        let mut config = self.inbox.config.clone();
        config.raw_settings = raw;
        let dns = self
            .work
            .dns
            .as_mut()
            .ok_or_else(|| super::busy("DNS/process pool is busy"))?;
        // Fallible bind happens before anything is torn down.
        let mut next = Network::start(&config, &self.inbox.state, &self.inbox.seams, dns)?;
        next.local.generation = self.network.local.generation.wrapping_add(1);
        next.local.lpd_gen = self.network.local.lpd_gen.wrapping_add(1);
        let current: Vec<_> = self.network.peers_by_id.keys().copied().collect();
        for peer in current {
            self.disconnect(peer);
        }
        let mut old = std::mem::replace(&mut self.network, next);
        // Old UDP txids die with the old socket: reset in-flight markers, drop the jobs.
        old.discovery.announcer.abort_udp_in_flight();
        old.tracker_jobs.clear();
        let net = &mut self.network;
        net.layouts = take(&mut old.layouts);
        net.metadata = take(&mut old.metadata);
        net.active_webseeds = take(&mut old.active_webseeds);
        net.layout_queue = std::mem::replace(
            &mut old.layout_queue,
            crate::session::layout_queue::LayoutQueue::new(64),
        );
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
        let prior = std::mem::replace(&mut self.inbox.config.raw_settings, config.raw_settings);
        self.register_torrents();
        self.inbox.config.raw_settings = prior;
        swap(
            &mut self.network.discovery.announcer,
            &mut old.discovery.announcer,
        );
        self.pump_layouts();
        Ok(())
    }

    fn same_listener_binding(&self, raw: &Value) -> bool {
        let Ok(addresses) = BindAddresses::parse(
            str_setting(raw, "bind_address_ipv4"),
            str_setting(raw, "bind_address_ipv6"),
            self.inbox.config.profile,
        ) else {
            return false;
        };
        let Ok(requested) = raw
            .get("peer_port")
            .map(|port| port.as_u64().unwrap_or(51413))
            .map(u16::try_from)
            .transpose()
        else {
            return false;
        };
        let same_port = match (requested, self.network.port) {
            (Some(req), Some(live)) => req == live.get(),
            (None, None) => true,
            _ => false,
        };
        let prior_proxied = !str_setting(&self.inbox.config.raw_settings, "proxy_url").is_empty();
        let next_proxied = !str_setting(raw, "proxy_url").is_empty();
        same_port
            && addresses == self.network.discovery.policy.binds()
            && prior_proxied == next_proxied
    }

    /// Toggle DHT/LPD/portmap in place while keeping live TCP/UDP listeners bound.
    fn apply_discovery_toggles(&mut self, raw: &Value) -> Result<(), EngineError> {
        let (policy, _) = discovery_policy(
            self.inbox.config.profile,
            self.network.discovery.policy.binds(),
            raw,
        );
        let port = self.network.port;
        let mut rng = self.inbox.seams.rng.clone();
        let allow_portmap =
            policy.allows_portmap(IpFamily::V4) || policy.allows_portmap(IpFamily::V6);
        let new_portmap = match port.filter(|_| allow_portmap) {
            Some(port)
                if self.network.discovery.portmap.is_none()
                    && !self.network.local.portmap_busy() =>
            {
                Some(Portmap::new(policy, port, &mut rng)?)
            }
            _ => None,
        };
        let new_dht = match port.filter(|_| policy.enabled().dht) {
            Some(port) if self.network.discovery.dht.is_none() => {
                let dns = self
                    .work
                    .dns
                    .as_mut()
                    .ok_or_else(|| super::busy("DNS/process pool is busy"))?;
                let (dht_tx, dht_rx) = dht_event_channel();
                let addresses = policy.binds();
                let handle = DhtHandle::start(
                    DhtConfig {
                        port,
                        bootstrap_file: PathBuf::from("dht.bootstrap"),
                        bootstrap_host: DhtConfig::DEFAULT_BOOTSTRAP.to_owned(),
                        max_nodes: 300,
                        state_dir: self.inbox.state.dirs.config.try_clone()?,
                        v4_enabled: addresses.ipv4_enabled,
                        v6_enabled: addresses.ipv6.is_some(),
                    },
                    &self.inbox.seams,
                    policy,
                    self.network.udp.tx.clone(),
                    dht_tx,
                    &mut self.network.tasks,
                    dns,
                )?;
                Some((handle, dht_rx))
            }
            _ => None,
        };
        if !policy.enabled().dht {
            self.network.discovery.dht = None;
            self.network.dht = dht_event_channel().1;
            self.network.dht_cursor = None;
            self.network.local.dht_sweeping = false;
        } else if let Some((handle, dht_rx)) = new_dht {
            self.network.discovery.dht = Some(handle);
            self.network.dht = dht_rx;
            self.network.dht_cursor = None;
            self.network.local.dht_sweeping = false;
        }
        if !policy.enabled().lpd {
            self.network.discovery.lpd = None;
            self.network.local.reset_lpd();
        } else if let Some(port) = port
            && self.network.discovery.lpd.is_none()
            && !self.network.local.lpd_busy
        {
            self.network.discovery.lpd = Lpd::bind(policy, port, &mut rng)
                .inspect_err(|err| log::warn!("LPD sockets unavailable: {err}"))
                .ok();
        }
        if !allow_portmap {
            self.network.discovery.portmap = None;
            self.network.local.reset_portmap();
        } else if let Some(portmap) = new_portmap {
            self.network.discovery.portmap = Some(portmap);
        }
        self.network.discovery.policy = policy;
        Ok(())
    }
}
