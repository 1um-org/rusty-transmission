//! Peer and discovery ingress for the session reactor.

use std::{collections::BTreeMap, io};

use tokio::sync::mpsc;
use tr_codec::{PeerId, Port, json::Value};

use crate::discovery::DhtEvent;
use crate::discovery::announcer::{AnnounceEvent, Announcer};
use crate::discovery::tracker_udp::UdpTracker;
use crate::error::EngineError;
use crate::net::{IpFamily, bind::BindAddresses, bind::SocketOptions, ip_cache::IpCache};
use crate::net::{ssrf::SsrfPolicy, udp_mux::UdpTx};
use crate::peer::utp::{Mux, UtpCommandRx, UtpConnectionId};
use crate::peer::wire::{PeerIoEventSender, PeerIoEvents, peer_io_event_channel};
use crate::peer::{
    PeerConnectionId, handshake::HandshakeOutcome, io::PeerTransport, mgr::PeerManager,
};
use crate::seams::{DnsHandle, EngineSeams, EnvMode};
use crate::session::listeners::{
    AcceptedPeer, DhtRuntimeState, PendingHandshakes, UdpIngressReceiver, dht_event_channel,
    start_bound_udp, start_session_dht,
};
use crate::session::{
    EngineConfig, init::StartupState, mediators::DiscoveryMediator, on_peer::PeerBook, settings,
    timers::SessionTimers,
};
use crate::spawner::{DnsProcPool, ReactorTasks};
use crate::torrent::TorrentState;

#[path = "actor_network_ingress.rs"]
mod actor_network_ingress;

#[derive(Default)]
pub(super) struct HttpInFlight {
    pub(super) total: usize,
    pub(super) tracker: usize,
    pub(super) webseed: usize,
    pub(super) metainfo: usize,
    pub(super) other: usize,
    pub(super) tls_cooldown: crate::net::tls::TlsCooldown,
    pub(super) idle: super::actor_fetch::IdlePool,
}

pub(super) struct HandshakeReady {
    pub(super) outcome: HandshakeOutcome,
    pub(super) transport: PeerTransport,
    pub(super) utp: Option<UtpConnectionId>,
}

pub(super) struct Network {
    pub(super) discovery: DiscoveryMediator,
    pub(super) dial: super::actor_dial::DialState,
    pub(super) local: super::actor_local::LocalDiscovery,
    pub(super) tcp: mpsc::Receiver<AcceptedPeer>,
    pub(super) udp: UdpIngressReceiver,
    pub(super) dht: mpsc::Receiver<DhtEvent>,
    pub(super) peers: PeerIoEvents,
    pub(super) peer_tx: PeerIoEventSender,
    pub(super) handshakes: PendingHandshakes<HandshakeReady>,
    pub(super) utp: Mux,
    pub(super) utp_commands: UtpCommandRx,
    pub(super) timers: SessionTimers,
    pub(super) tasks: ReactorTasks<()>,
    pub(super) sockets: ReactorTasks<Result<(), EngineError>>,
    pub(super) book: PeerBook,
    pub(super) manager: PeerManager,
    pub(super) utp_ids: BTreeMap<PeerConnectionId, UtpConnectionId>,
    pub(super) peers_by_id: BTreeMap<PeerConnectionId, crate::torrent::TorrentId>,
    pub(super) port: Option<Port>,
    pub(super) layouts: BTreeMap<crate::torrent::TorrentId, crate::session::on_io::ReadyLayout>,
    pub(super) metadata:
        BTreeMap<crate::torrent::TorrentId, (u32, crate::torrent::magnet_dl::MagnetDownload)>,
    pub(super) tracker_jobs: BTreeMap<u32, super::actor_discovery::TrackerJob>,
    pub(super) chokers: BTreeMap<crate::torrent::TorrentId, crate::peer::choke::ChokeScheduler>,
    pub(super) choke_seed: u64,
    pub(super) peer_id: PeerId,
    pub(super) tracker_key: u32,
    pub(super) dns: DnsHandle,
    pub(super) tls: Option<crate::net::tls::SharedTlsConfig>,
    pub(super) http_in_flight: HttpInFlight,
    pub(super) http_cancel: tokio::sync::watch::Sender<bool>,
    pub(super) layout_queue: crate::session::layout_queue::LayoutQueue,
    pub(super) layout_gen: BTreeMap<crate::torrent::TorrentId, u64>,
    pub(super) layout_epoch: u64,
    pub(super) strikes: crate::session::peer_strikes::PeerStrikes,
    pub(super) active_webseeds: std::collections::BTreeSet<crate::torrent::TorrentId>,
    pub(super) dht_cursor: Option<crate::torrent::TorrentId>,
    pub(super) dht_end: Option<crate::torrent::TorrentId>,
    pub(in crate::session) dht_runtime: DhtRuntimeState,
    pub(super) mse_index: crate::peer::handshake::mse::Req2Index,
}

pub(super) fn global_limit(raw: &Value) -> usize {
    usize::try_from(settings::number(raw, "peer_limit_global", 2000)).unwrap_or(usize::MAX)
}

impl Network {
    pub(super) fn start(
        config: &EngineConfig,
        state: &StartupState,
        seams: &EngineSeams,
        _dns: &mut DnsProcPool,
        live_rpc_port: u16,
    ) -> Result<Self, EngineError> {
        let raw = &config.raw_settings;
        let s = |k| raw.get(k).and_then(Value::as_str).unwrap_or_default();
        let addresses = BindAddresses::parse(
            s("bind_address_ipv4"),
            s("bind_address_ipv6"),
            config.profile,
        )?;
        let (policy, kernel_udp) =
            super::actor_rebind::discovery_policy(config.profile, addresses, raw);
        let requested = raw
            .get("peer_port")
            .map(|port| u16::try_from(port.as_u64().unwrap_or(51413)))
            .transpose()
            .map_err(io::Error::other)?;
        let (utp_pref, tcp_ok, _) = crate::session::on_io::transport_prefs(raw);
        let utp_enabled = kernel_udp && utp_pref;
        let bound = crate::session::peer_sockets::PeerBindPlan {
            addresses,
            requested,
            tcp: tcp_ok,
            udp: kernel_udp.then_some((SocketOptions::peer_udp(utp_enabled), seams.udp)),
        }
        .bind()?;
        let (tcp_bound, port, udp_bound) = (bound.tcp, bound.port, bound.udp);
        let (mut sockets, mut tasks) = (ReactorTasks::default(), ReactorTasks::default());
        let tcp = tcp_bound.map_or_else(|| Ok(mpsc::channel(1).1), |b| b.start(&mut sockets))?;
        let udp = udp_bound.map_or_else(
            || {
                Ok(UdpIngressReceiver {
                    tx: UdpTx::channel().0,
                    packets: mpsc::channel(1).1,
                })
            },
            |b| start_bound_udp(b, &mut sockets),
        )?;
        let dns_handle = DnsHandle::new(16, 256);
        let (dht_tx, dht) = dht_event_channel();
        let dht_handle = port
            .filter(|_| policy.enabled().dht)
            .map(|_| {
                start_session_dht(
                    &state.dirs.config,
                    seams,
                    policy,
                    udp.tx.clone(),
                    dht_tx,
                    &mut tasks,
                    dns_handle.clone(),
                )
            })
            .transpose()?;
        let mut rng = seams.rng.clone();
        let lpd = port.filter(|_| policy.enabled().lpd).and_then(|p| {
            crate::discovery::lpd::Lpd::bind(policy, p, &mut rng)
                .inspect_err(|err| log::warn!("LPD sockets unavailable: {err}"))
                .ok()
        });
        let portmap = port
            .filter(|_| policy.allows_portmap(IpFamily::V4) || policy.allows_portmap(IpFamily::V6))
            .map(|p| crate::discovery::portmap::Portmap::new(policy, p, &mut rng))
            .transpose()?;
        let peer_id = make_peer_id(&mut rng)?;
        let ssrf = SsrfPolicy::new(
            config.profile,
            Some(config.allow_private_fetch),
            config.allow_any_fetch_target,
            live_rpc_port,
            &EnvMode::Fixed(Default::default()),
        )?;
        let discovery = DiscoveryMediator {
            dht: dht_handle,
            lpd,
            portmap,
            policy,
            announcer: Announcer::new(settings::flag(raw, "scrape_paused_torrents_enabled", true)),
            udp_tracker: UdpTracker::default().with_ssrf(ssrf),
            ip_cache: IpCache::new(config.profile, addresses),
        };
        let (peer_tx, peers) = peer_io_event_channel();
        let (choke_seed, tracker_key) = (rng.next_u64()?, rng.next_u64()? as u32);
        let (mut utp, utp_commands) = Mux::new(udp.tx.clone(), policy.family_policy(), rng);
        utp.set_enabled(utp_enabled && port.is_some());
        let timers = SessionTimers::new(tokio::time::Instant::now(), &mut utp)?;
        Ok(Self {
            discovery,
            dial: super::actor_dial::DialState::new(config, &seams.env)?,
            local: super::actor_local::LocalDiscovery::default(),
            tcp,
            udp,
            dht,
            peers,
            peer_tx,
            utp,
            utp_commands,
            timers,
            tasks,
            sockets,
            book: PeerBook::default(),
            manager: PeerManager::new(global_limit(raw), policy.family_policy()),
            handshakes: PendingHandshakes::default(),
            utp_ids: BTreeMap::new(),
            peers_by_id: BTreeMap::new(),
            port,
            layouts: BTreeMap::new(),
            metadata: BTreeMap::new(),
            tracker_jobs: BTreeMap::new(),
            chokers: BTreeMap::new(),
            choke_seed,
            peer_id,
            tracker_key,
            dns: dns_handle,
            tls: None,
            http_in_flight: HttpInFlight::default(),
            http_cancel: tokio::sync::watch::channel(false).0,
            layout_queue: crate::session::layout_queue::LayoutQueue::new(64),
            layout_gen: BTreeMap::new(),
            layout_epoch: 0,
            strikes: Default::default(),
            active_webseeds: Default::default(),
            dht_cursor: None,
            dht_end: None,
            dht_runtime: DhtRuntimeState::default(),
            mse_index: Default::default(),
        })
    }

    pub(super) fn reap(&mut self) {
        while self.tasks.try_join_next().is_some() {}
        while let Some(result) = self.sockets.try_join_next() {
            match result {
                Ok(Ok(())) => {}
                Ok(Err(error)) => log::warn!("Peer listener stopped: {error}"),
                Err(error) => log::warn!("Peer listener task failed: {error}"),
            }
        }
    }
}

impl super::SessionActor {
    pub(super) fn register_torrents(&mut self) {
        let (now, raw) = (
            self.inbox.seams.clock.now_unix(),
            &self.inbox.config.raw_settings,
        );
        let (net, state) = (&mut self.network, &self.inbox.state);
        for entry in state.torrents.torrents.values() {
            let torrent = &entry.torrent;
            let meta = torrent.metainfo.as_ref();
            let magnet = state.magnets.get(&torrent.info_hash);
            let mut trackers = meta
                .map(|m| &m.announce_list)
                .or_else(|| magnet.map(|m| &m.announce_list))
                .cloned()
                .unwrap_or_default();
            if let Some(m) = meta {
                settings::merge_default_trackers(raw, &mut trackers, m.is_private);
            }
            net.discovery
                .announcer
                .register(torrent.info_hash, &trackers, now);
            if torrent.state == TorrentState::Running {
                net.discovery
                    .announcer
                    .queue_event(torrent.info_hash, AnnounceEvent::Started, now);
            }
            if meta.is_some_and(|m| !m.webseeds.is_empty()) {
                net.active_webseeds.insert(torrent.id);
            }
            net.mse_index.insert_for(torrent.id.0, torrent.info_hash);
            let limit = crate::session::on_peer::effective_peer_limit(entry, raw);
            net.manager.register_torrent(torrent.id, Some(limit));
            let done = crate::torrent::state::is_done(entry);
            net.manager
                .set_torrent_state(torrent.id, super::accepts_wire(entry), done);
        }
        self.network.dns.clear();
        if let Some(dht) = &self.network.discovery.dht {
            dht.set_dns(self.network.dns.clone());
        }
        self.reconcile_dht();
    }
}

fn make_peer_id(rng: &mut crate::seams::RngMode) -> io::Result<PeerId> {
    let mut bytes = [0; 12];
    rng.fill_bytes(&mut bytes)?;
    Ok(PeerId::from_random_bytes(PeerId::TR4140_PREFIX, bytes))
}
