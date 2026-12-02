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

#[derive(Default)]
pub(super) struct LocalDiscovery {
    pub(super) generation: u64,
    lpd_due: BTreeMap<InfoHash, i64>,
    portmap_cancel: Option<oneshot::Sender<()>>,
    portmap_busy: bool,
    layout_epoch: u64,
    pub(super) layout_pending: BTreeMap<crate::torrent::TorrentId, u64>,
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
        if self.work.reserve().is_err()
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
            self.network.local.portmap_busy = queued.is_ok();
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
        let due = &self.network.local.lpd_due;
        let torrents: Vec<_> = self
            .inbox
            .state
            .torrents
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
                        .is_some_and(|meta| meta.is_private),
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
        let generation = self.network.local.generation;
        let _ = self.work.spawn(async move {
            let packet = timeout(Duration::from_millis(500), lpd.recv())
                .await
                .ok()
                .and_then(Result::ok);
            Completion::Local(Box::new(LocalCompletion::Lpd(generation, lpd, packet)))
        });
    }

    pub(super) fn finish_local(&mut self, done: LocalCompletion) {
        let current = self.network.local.generation;
        match done {
            LocalCompletion::IpRoute(Some(done)) => self.finish_ip_route(done),
            LocalCompletion::IpRoute(None) => {}
            LocalCompletion::Lpd(generation, lpd, packet) if generation == current => {
                self.network.discovery.lpd = Some(lpd);
                if let Some((source, bytes)) = packet {
                    self.lpd_peers(source, &bytes);
                }
            }
            LocalCompletion::Gateway(generation, mut portmap, gateway) if generation == current => {
                if self.work.closing || gateway.is_err() {
                    self.finish_local(LocalCompletion::Portmap(generation, portmap));
                    return;
                }
                let gateway = gateway.ok().flatten();
                let (cancel, cancelled) = oneshot::channel();
                self.network.local.portmap_cancel = Some(cancel);
                let _ = self.work.spawn(async move {
                    tokio::select! {
                        biased;
                        _ = cancelled => {}
                        () = portmap.pulse(gateway.as_ref()) => {}
                    }
                    Completion::Local(Box::new(LocalCompletion::Portmap(generation, portmap)))
                });
            }
            LocalCompletion::Portmap(generation, portmap) if generation == current => {
                self.network.discovery.portmap = Some(portmap);
                self.network.local.portmap_cancel = None;
                self.network.local.portmap_busy = false;
            }
            LocalCompletion::Lpd(..)
            | LocalCompletion::Gateway(..)
            | LocalCompletion::Portmap(..) => {}
        }
    }

    fn lpd_peers(&mut self, source: SocketAddr, bytes: &[u8]) {
        let state = &self.inbox.state;
        let is_public = |hash| {
            state
                .torrents
                .id_by_hash(&hash)
                .and_then(|id| state.torrents.torrents.get(&id))
                .is_some_and(|entry| {
                    accepts_wire(entry)
                        && !entry
                            .torrent
                            .metainfo
                            .as_ref()
                            .is_some_and(|meta| meta.is_private)
                })
        };
        let now = self.inbox.seams.clock.now_unix();
        for peer in
            self.network
                .discovery
                .lpd_peers(source, bytes, now, is_public, &state.blocklist)
        {
            if let Some(id) = state.torrents.id_by_hash(&peer.info_hash) {
                let _ = self.network.manager.add_candidate(
                    id,
                    peer.address,
                    PeerSource::Lpd,
                    &state.blocklist,
                );
            }
        }
    }

    pub(super) fn announce_dht(&mut self) {
        self.refresh_global_ip();
        let (Some(dht), Some(port)) = (&self.network.discovery.dht, self.network.port) else {
            return;
        };
        for entry in self
            .inbox
            .state
            .torrents
            .torrents
            .values()
            .filter(|entry| self.accepts_handshake(entry))
        {
            let private = entry
                .torrent
                .metainfo
                .as_ref()
                .is_some_and(|meta| meta.is_private);
            dht.announce_torrent(entry.torrent.info_hash, port, private);
        }
    }

    pub(super) fn wire_options(&self) -> crate::peer::wire::WireOptions {
        crate::peer::wire::WireOptions {
            dht_enabled: self.network.discovery.dht.is_some(),
            pex_enabled: super::settings::flag(
                &self.inbox.config.raw_settings,
                "pex_enabled",
                true,
            ),
        }
    }

    pub(super) fn pulse_peer_bandwidth(&mut self) {
        use crate::bandwidth::{BANDWIDTH_PERIOD_MS, Direction};
        use crate::peer::io::grant_bandwidth;

        let bandwidth = &mut self.inbox.state.bandwidth;
        for dir in [Direction::Download, Direction::Upload] {
            bandwidth.allocate(dir, BANDWIDTH_PERIOD_MS, &mut self.inbox.seams.rng);
        }
        let drop_peers: Vec<_> = self
            .network
            .peers_by_id
            .keys()
            .copied()
            .filter(|&peer| {
                self.network.book.mailbox(peer).is_none_or(|mailbox| {
                    grant_bandwidth(bandwidth, peer, mailbox, u64::MAX, u64::MAX).is_err()
                })
            })
            .collect();
        drop_peers.into_iter().for_each(|p| self.disconnect(p));
        let (options, now_ms) = (self.wire_options(), self.inbox.seams.clock.now_millis());
        let state = &mut self.inbox.state;
        let mut control = crate::session::on_peer::PeerControl {
            manager: &mut self.network.manager,
            bandwidth: &mut state.bandwidth,
            pool: &mut state.blocks,
        };
        let torrents = &state.torrents.torrents;
        self.network
            .book
            .broadcast_pex(&mut control, torrents, options, now_ms);
        self.pump_http();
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
        .filter(|&family| profile.allows(family))
        .filter_map(|family| {
            let _ = cache.refresh_source(family, now);
            cache.begin_query(family, now).ok().flatten()
        })
        .collect();
    super::actor_view::IpRouteDone {
        port,
        cache,
        queries,
    }
}
