//! Apply settings changes, rebinding listeners in place when the port changes.

use std::mem::{swap, take};

use tr_codec::json::Value;

use super::Network;
use super::SessionActor;
use super::actor_peer::torrent_changed;
use crate::discovery::announcer::AnnounceEvent;
use crate::error::EngineError;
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

impl SessionActor {
    pub(super) fn apply_settings(
        &mut self,
        change: settings::SettingsChange,
    ) -> Result<(), EngineError> {
        let toggled = change.network_flags_changed
            && discovery_toggled(&self.inbox.config.raw_settings, &change.raw);
        if change.rebind || toggled {
            // Dropping the old network tears down DHT/LPD/portmap that were disabled.
            self.rebind_network(change.raw.clone())?;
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
}
