//! Local discovery and port mapping workers.

use super::actor_commands::object;
use crate::bandwidth::GroupUpdate;
use crate::session::EngineEvent;
use std::collections::BTreeMap;
use std::io;
use std::net::SocketAddr;
use std::time::Duration;
use tr_codec::json::Value;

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
    Lpd(Lpd, Option<(SocketAddr, Vec<u8>)>),
    IpRoute(Option<super::actor_view::IpRouteDone>),
    Gateway(Portmap, Result<Option<Gateway>, EngineError>),
    Portmap(Portmap),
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
        if let Some(portmap) = self.network.discovery.portmap.take() {
            let queued = self
                .work
                .disk(DiskJobKind::Read, discover_gateway, |result| {
                    Completion::Local(Box::new(LocalCompletion::Gateway(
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
        let _ = self.work.spawn(async move {
            let packet = timeout(Duration::from_millis(500), lpd.recv())
                .await
                .ok()
                .and_then(Result::ok);
            Completion::Local(Box::new(LocalCompletion::Lpd(lpd, packet)))
        });
    }

    pub(super) fn finish_local(&mut self, done: LocalCompletion) {
        match done {
            LocalCompletion::IpRoute(Some(done)) => self.finish_ip_route(done),
            LocalCompletion::IpRoute(None) => {}
            LocalCompletion::Lpd(lpd, packet) => {
                self.network.discovery.lpd = Some(lpd);
                if let Some((source, bytes)) = packet {
                    self.lpd_peers(source, &bytes);
                }
            }
            LocalCompletion::Gateway(mut portmap, gateway) => {
                if self.work.closing || gateway.is_err() {
                    self.finish_local(LocalCompletion::Portmap(portmap));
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
                    Completion::Local(Box::new(LocalCompletion::Portmap(portmap)))
                });
            }
            LocalCompletion::Portmap(portmap) => {
                self.network.discovery.portmap = Some(portmap);
                self.network.local.portmap_cancel = None;
                self.network.local.portmap_busy = false;
            }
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
}

pub(super) fn shutdown_peers(network: &super::Network) -> Vec<crate::peer::PeerIoMailbox> {
    network
        .peers_by_id
        .keys()
        .filter_map(|&id| network.book.mailbox(id).cloned())
        .collect()
}

impl SessionActor {
    pub(super) fn group_set(&mut self, args: &Value) -> Result<Value, EngineError> {
        let name = args.get("name").and_then(Value::as_str).unwrap_or_default();
        let update = GroupUpdate {
            download_limit: args.get("speed_limit_down").and_then(Value::as_i64),
            upload_limit: args.get("speed_limit_up").and_then(Value::as_i64),
            download_limited: args
                .get("speed_limit_down_enabled")
                .and_then(Value::as_bool),
            upload_limited: args.get("speed_limit_up_enabled").and_then(Value::as_bool),
            honors_session_limits: args.get("honors_session_limits").and_then(Value::as_bool),
        };
        self.inbox
            .state
            .bandwidth
            .update_group(name, update)
            .map_err(io::Error::other)?;
        self.publish(EngineEvent::SessionChanged);
        Ok(object([]))
    }
}

impl SessionActor {
    pub(super) fn activate_restored(&mut self, paused: bool) -> Result<usize, EngineError> {
        let ids = std::mem::take(&mut self.inbox.restored);
        let now = self.inbox.seams.clock.now_unix();
        for &id in &ids {
            if paused {
                self.inbox
                    .state
                    .torrents
                    .stop(id, now, true)
                    .map_err(io::Error::other)?;
            }
            self.prepare_layout(id);
        }
        if !ids.is_empty() {
            self.register_torrents();
            self.touch_view();
        }
        Ok(ids.len())
    }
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
