//! Local discovery and port mapping workers.

use std::collections::BTreeMap;
use std::net::SocketAddr;
use std::time::Duration;

use tokio::sync::oneshot;
use tokio::time::{Instant, timeout};
use tr_codec::InfoHash;

use crate::discovery::lpd::{LPD_TORRENT_INTERVAL_SECS, Lpd, LpdTorrent};
use crate::discovery::natpmp::{Gateway, discover_gateway};
use crate::discovery::portmap::Portmap;
use crate::disk::DiskJobKind;
use crate::error::EngineError;
use crate::peer::PeerSource;
use crate::torrent::state::is_complete;

use super::{Completion, SessionActor, accepts_wire};

#[path = "actor_local_dht.rs"]
mod actor_local_dht;

#[derive(Default)]
pub(super) struct LocalDiscovery {
    pub(super) generation: u64,
    pub(super) lpd_gen: u64,
    pub(super) lpd_due: BTreeMap<InfoHash, i64>,
    portmap_cancel: Option<oneshot::Sender<()>>,
    pub(super) portmap_busy: bool,
    pub(super) lpd_busy: bool,
    layout_epoch: u64,
    lpd_next: i64,
    pub(super) seed_cursor: Option<crate::torrent::TorrentId>,
    pub(super) dht_sweeping: bool,
    pub(super) dht_due: BTreeMap<InfoHash, i64>,
    pub(super) dht_admit: actor_local_dht::DhtAdmission,
    pub(super) layout_pending: BTreeMap<crate::torrent::TorrentId, u64>,
    pub(super) rebind_retry: Option<(Option<tr_codec::Port>, Instant)>,
}

impl LocalDiscovery {
    pub(super) fn reserve_layout(&mut self, id: crate::torrent::TorrentId) -> u64 {
        self.layout_epoch = self.layout_epoch.wrapping_add(1);
        self.layout_pending.insert(id, self.layout_epoch);
        self.layout_epoch
    }

    pub(super) fn portmap_busy(&self) -> bool {
        self.portmap_busy
    }

    pub(super) fn cancel_portmap(&mut self) {
        if let Some(cancel) = self.portmap_cancel.take() {
            let _ = cancel.send(());
        }
    }

    pub(super) fn reset_portmap(&mut self) {
        self.cancel_portmap();
        self.portmap_busy = false;
        self.generation = self.generation.wrapping_add(1);
    }

    pub(super) fn remove_lpd_due(&mut self, hash: &InfoHash) {
        self.lpd_due.remove(hash);
    }
    pub(super) fn retain_lpd_due(&mut self, mut keep: impl FnMut(&InfoHash) -> bool) {
        self.lpd_due.retain(|hash, _| keep(hash));
    }
    pub(super) fn reset_lpd(&mut self) {
        self.lpd_busy = false;
        self.lpd_gen = self.lpd_gen.wrapping_add(1);
        self.lpd_due.clear();
    }
}

pub(super) enum LocalCompletion {
    Lpd(u64, Lpd, Option<(SocketAddr, Vec<u8>)>),
    IpRoute(Option<super::actor_view::IpRouteDone>),
    Gateway(u64, Portmap, Result<Option<Gateway>, EngineError>),
    Portmap(u64, Portmap),
}

impl SessionActor {
    pub(super) fn pulse_local(&mut self, now: Instant) {
        self.pulse_lpd();
        if self.work.admit().is_err()
            || self
                .network
                .discovery
                .portmap
                .as_ref()
                .is_none_or(|map| now < map.next_pulse())
        {
            return;
        }
        let generation = self.network.local.generation;
        if let Some(portmap) = self.network.discovery.portmap.take() {
            let queued = self
                .work
                .disk(DiskJobKind::Read, discover_gateway, move |result| {
                    Completion::Local(Box::new(LocalCompletion::Gateway(
                        generation,
                        portmap,
                        result.and_then(std::convert::identity),
                    )))
                });
            if queued.is_ok() {
                self.network.local.portmap_busy = true;
                self.work.portmap_in_flight += 1;
            }
        }
    }

    fn pulse_lpd(&mut self) {
        if self.work.reserve().is_err() {
            return;
        }
        let Some(mut lpd) = self.network.discovery.lpd.take() else {
            return;
        };
        let now = self.inbox.seams.clock.now_unix();
        if now >= self.network.local.lpd_next || self.network.local.lpd_next > now.saturating_add(5)
        {
            self.network.local.lpd_next = now.saturating_add(5);
            self.announce_lpd_torrents(&mut lpd, now);
        }
        let generation = self.network.local.lpd_gen;
        self.network.local.lpd_busy = self
            .work
            .spawn(async move {
                let packet = timeout(Duration::from_millis(500), lpd.recv())
                    .await
                    .ok()
                    .and_then(Result::ok);
                Completion::Local(Box::new(LocalCompletion::Lpd(generation, lpd, packet)))
            })
            .is_ok();
    }

    fn announce_lpd_torrents(&mut self, lpd: &mut Lpd, now: i64) {
        let live = &self.inbox.state.torrents;
        self.network
            .local
            .retain_lpd_due(|h| live.id_by_hash(h).is_some());
        let due = &self.network.local.lpd_due;
        let torrents: Vec<_> = live
            .torrents
            .values()
            .filter(|entry| self.accepts_handshake(entry))
            .map(|entry| {
                let info_hash = entry.torrent.info_hash;
                LpdTorrent {
                    info_hash,
                    private: entry
                        .torrent
                        .metainfo
                        .as_ref()
                        .is_some_and(|m| m.is_private),
                    downloading: !is_complete(&entry.torrent),
                    announce_after: due.get(&info_hash).copied().unwrap_or_default(),
                }
            })
            .collect();
        for hash in lpd.announce(now, &torrents) {
            self.network
                .local
                .lpd_due
                .insert(hash, now.saturating_add(LPD_TORRENT_INTERVAL_SECS));
        }
    }

    pub(super) fn unmap_stale_portmap(&mut self, mut pm: Portmap) {
        pm.drain_telemetry(&mut self.telemetry);
        while self.work.portmap_unmaps.try_join_next().is_some() {}
        let _ = self.work.portmap_unmaps.spawn(async move {
            let _ = pm.shutdown(Instant::now() + Duration::from_secs(2)).await;
        });
    }

    pub(super) fn finish_local(&mut self, done: LocalCompletion) {
        let (current, lpd_current) = (self.network.local.generation, self.network.local.lpd_gen);
        match done {
            LocalCompletion::IpRoute(Some(done)) => self.finish_ip_route(done),
            LocalCompletion::Lpd(generation, lpd, packet) if generation == lpd_current => {
                self.network.local.lpd_busy = false;
                self.network.discovery.lpd = Some(lpd);
                if let Some((source, bytes)) = packet {
                    self.lpd_peers(source, &bytes);
                }
            }
            LocalCompletion::IpRoute(None) | LocalCompletion::Lpd(..) => {}
            LocalCompletion::Gateway(generation, mut portmap, gateway) if generation == current => {
                let handle = (!self.work.closing && gateway.is_ok())
                    .then(|| self.work.reserve_handle().ok())
                    .flatten();
                let Some(handle) = handle else {
                    return self.finish_local(LocalCompletion::Portmap(generation, portmap));
                };
                let gateway = gateway.ok().flatten();
                let (cancel, cancelled) = oneshot::channel();
                self.network.local.portmap_cancel = Some(cancel);
                self.work.spawn_reserved(&handle, async move {
                    tokio::select! {
                        biased;
                        _ = cancelled => {}
                        () = portmap.pulse(gateway.as_ref()) => {}
                    }
                    Completion::Local(Box::new(LocalCompletion::Portmap(generation, portmap)))
                });
            }
            LocalCompletion::Portmap(generation, portmap) if generation == current => {
                self.work.portmap_in_flight = self.work.portmap_in_flight.saturating_sub(1);
                self.network.discovery.portmap = Some(portmap);
                self.network.local.portmap_cancel = None;
                self.network.local.portmap_busy = false;
            }
            LocalCompletion::Gateway(_, mut portmap, _)
            | LocalCompletion::Portmap(_, mut portmap) => {
                portmap.drain_telemetry(&mut self.telemetry);
                self.work.portmap_in_flight = self.work.portmap_in_flight.saturating_sub(1);
                self.unmap_stale_portmap(portmap);
            }
        }
    }

    fn lpd_peers(&mut self, source: SocketAddr, bytes: &[u8]) {
        let state = &mut self.inbox.state;
        let (torrents, blocklist) = (&state.torrents, &mut state.blocklist);
        let is_public = |hash| {
            torrents
                .id_by_hash(&hash)
                .and_then(|id| torrents.torrents.get(&id))
                .is_some_and(|e| {
                    accepts_wire(e) && !e.torrent.metainfo.as_ref().is_some_and(|m| m.is_private)
                })
        };
        let now = self.inbox.seams.clock.now_unix();
        let disc = &mut self.network.discovery;
        let mut added = 0u64;
        for peer in disc.lpd_peers(source, bytes, now, is_public, &mut *blocklist) {
            if let Some(id) = torrents.id_by_hash(&peer.info_hash) {
                let mgr = &mut self.network.manager;
                let new = mgr.add_candidate(id, peer.address, PeerSource::Lpd, blocklist);
                added = added.saturating_add(u64::from(matches!(new, Ok(true))));
            }
        }
        let l = &mut self.telemetry.discovery.lpd_peers;
        *l = l.saturating_add(added);
    }

    pub(super) fn wire_options(&self) -> crate::peer::wire::WireOptions {
        let raw = &self.inbox.config.raw_settings;
        crate::peer::wire::WireOptions {
            dht_enabled: self.network.discovery.dht.is_some(),
            pex_enabled: super::settings::flag(raw, "pex_enabled", true),
        }
    }
}

pub(super) fn shutdown_peers(network: &super::Network) -> Vec<crate::peer::PeerIoMailbox> {
    network
        .peers_by_id
        .keys()
        .filter_map(|&id| network.book.mailbox(id).cloned())
        .collect()
}

pub(super) fn discover_ip_routes(
    mut cache: crate::net::ip_cache::IpCache,
    profile: crate::net::FamilyPolicy,
    now: i64,
    port: tr_codec::Port,
) -> super::actor_view::IpRouteDone {
    use crate::net::IpFamily::{V4, V6};
    let queries = [V4, V6]
        .into_iter()
        .filter(|&f| profile.allows(f))
        .filter_map(|f| {
            let _ = cache.refresh_source(f, now);
            cache.begin_query(f, now).ok().flatten()
        })
        .collect();
    super::actor_view::IpRouteDone {
        port,
        cache,
        queries,
    }
}
