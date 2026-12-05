//! Peer and discovery ingress for the session reactor.

use std::collections::BTreeMap;
use std::io;
use std::path::PathBuf;

use tokio::sync::mpsc;
use tr_codec::{PeerId, Port};

use super::actor_wire::make_peer_id;
use crate::discovery::announcer::Announcer;
use crate::discovery::dht::{DhtConfig, DhtHandle};
use crate::discovery::{DhtEvent, DiscoveryPolicy, DiscoveryToggles};
use crate::error::EngineError;
use crate::net::IpFamily;
use crate::net::bind::{BindAddresses, SocketOptions};
use crate::net::ip_cache::IpCache;
use crate::net::udp_mux::UdpTx;
use crate::peer::PeerConnectionId;
use crate::peer::handshake::HandshakeOutcome;
use crate::peer::io::PeerTransport;
use crate::peer::mgr::PeerManager;
use crate::peer::utp::{Mux, UtpCommandRx, UtpConnectionId};
use crate::peer::wire::{PeerIoEventSender, PeerIoEvents, peer_io_event_channel};
use crate::seams::EngineSeams;
use crate::session::listeners::{
    AcceptedPeer, PendingHandshakes, TcpPeerListeners, UdpIngressReceiver, dht_event_channel,
    start_udp,
};
use crate::session::mediators::DiscoveryMediator;
use crate::session::on_peer::PeerBook;
use crate::session::timers::SessionTimers;
use crate::session::{EngineConfig, init::StartupState, settings};
use crate::spawner::{DnsProcPool, ReactorTasks};

#[path = "actor_network_ingress.rs"]
mod actor_network_ingress;

#[derive(Default)]
pub(super) struct HttpInFlight {
    pub(super) total: usize,
    pub(super) tracker: usize,
    pub(super) webseed: usize,
    pub(super) metainfo: usize,
    pub(super) other: usize,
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
    pub(super) dns: crate::seams::DnsHandle,
    pub(super) tls: Option<crate::net::tls::SharedTlsConfig>,
    pub(super) http_in_flight: HttpInFlight,
    pub(super) http_cancel: tokio::sync::watch::Sender<bool>,
    pub(super) layout_queue: crate::session::layout_queue::LayoutQueue,
    pub(super) layout_gen: BTreeMap<crate::torrent::TorrentId, u64>,
    pub(super) layout_epoch: u64,
    pub(super) strikes: crate::session::peer_strikes::PeerStrikes,
    pub(super) active_webseeds: std::collections::BTreeSet<crate::torrent::TorrentId>,
    pub(super) dht_cursor: Option<crate::torrent::TorrentId>,
    pub(super) mse_index: crate::peer::handshake::mse::Req2Index,
}

pub(super) fn global_limit(raw: &tr_codec::json::Value) -> usize {
    usize::try_from(settings::number(raw, "peer_limit_global", 200)).unwrap_or(usize::MAX)
}

impl Network {
    pub(super) fn start(
        config: &EngineConfig,
        state: &StartupState,
        seams: &EngineSeams,
        dns: &mut DnsProcPool,
    ) -> Result<Self, EngineError> {
        let raw = &config.raw_settings;
        let setting = |key| {
            raw.get(key)
                .and_then(tr_codec::json::Value::as_str)
                .unwrap_or_default()
        };
        let addresses = BindAddresses::parse(
            setting("bind_address_ipv4"),
            setting("bind_address_ipv6"),
            config.profile,
        )?;
        let proxied = !setting("proxy_url").is_empty();
        let mut policy = DiscoveryToggles::defaults_for(config.profile);
        policy.dht = settings::flag(raw, "dht_enabled", false);
        policy.lpd = settings::flag(raw, "lpd_enabled", false);
        policy.portmap = settings::flag(raw, "port_forwarding_enabled", false);
        let kernel_udp = !(config.profile.is_strict() && proxied);
        if !kernel_udp {
            policy.dht = false;
            policy.lpd = false;
            policy.portmap = false;
        }
        let policy = DiscoveryPolicy::new(config.profile, addresses, policy);
        let requested = raw
            .get("peer_port")
            .map(|port| port.as_u64().unwrap_or(51413))
            .map(u16::try_from)
            .transpose()
            .map_err(io::Error::other)?;
        let mut sockets = ReactorTasks::default();
        let mut tasks = ReactorTasks::default();
        let (tcp, port) = match requested {
            Some(port) => {
                let bound = TcpPeerListeners::bind(addresses, port, SocketOptions::default())?;
                let actual = bound
                    .local_addr(IpFamily::V4)?
                    .or(bound.local_addr(IpFamily::V6)?)
                    .ok_or_else(|| io::Error::other("missing TCP listener"))?
                    .port();
                (bound.start(&mut sockets)?, Some(Port::new(actual)?))
            }
            None => (mpsc::channel(1).1, None),
        };
        let utp_enabled = kernel_udp && crate::session::on_io::transport_prefs(raw).0;
        let udp = match port.filter(|_| kernel_udp) {
            Some(port) => start_udp(
                addresses,
                port.get(),
                SocketOptions::peer_udp(utp_enabled, None),
                seams.udp,
                &mut sockets,
            )?,
            None => UdpIngressReceiver {
                tx: UdpTx::channel().0,
                packets: mpsc::channel(1).1,
            },
        };
        let (dht_tx, dht) = dht_event_channel();
        let dht_handle = match port.filter(|_| policy.enabled().dht) {
            Some(port) => Some(DhtHandle::start(
                DhtConfig {
                    port,
                    bootstrap_file: PathBuf::from("dht.bootstrap"),
                    bootstrap_host: DhtConfig::DEFAULT_BOOTSTRAP.to_owned(),
                    max_nodes: 300,
                    state_dir: state.dirs.config.try_clone()?,
                    v4_enabled: addresses.ipv4_enabled,
                    v6_enabled: addresses.ipv6.is_some(),
                },
                seams,
                policy,
                udp.tx.clone(),
                dht_tx,
                &mut tasks,
                dns,
            )?),
            None => None,
        };
        let mut rng = seams.rng.clone();
        let lpd = port.filter(|_| policy.enabled().lpd).and_then(|port| {
            crate::discovery::lpd::Lpd::bind(policy, port, &mut rng)
                .inspect_err(|err| log::warn!("LPD sockets unavailable: {err}"))
                .ok()
        });
        let portmap = port
            .filter(|_| policy.allows_portmap(IpFamily::V4) || policy.allows_portmap(IpFamily::V6))
            .map(|port| crate::discovery::portmap::Portmap::new(policy, port, &mut rng))
            .transpose()?;
        let peer_id = make_peer_id(&mut rng)?;
        let discovery = DiscoveryMediator {
            dht: dht_handle,
            lpd,
            portmap,
            policy,
            announcer: Announcer::new(settings::flag(raw, "scrape_paused_torrents_enabled", true)),
            udp_tracker: Default::default(),
            ip_cache: IpCache::new(config.profile, addresses),
        };
        let (peer_tx, peers) = peer_io_event_channel();
        let choke_seed = rng.next_u64()?;
        let (mut utp, utp_commands) = Mux::new(udp.tx.clone(), policy.family_policy(), rng);
        utp.set_enabled(utp_enabled && port.is_some());
        let timers = SessionTimers::new(tokio::time::Instant::now(), &mut utp)?;
        let limit = global_limit(raw);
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
            manager: PeerManager::new(limit, policy.family_policy()),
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
            dns: crate::seams::DnsHandle::new(4, 64),
            tls: None,
            http_in_flight: HttpInFlight::default(),
            http_cancel: tokio::sync::watch::channel(false).0,
            layout_queue: crate::session::layout_queue::LayoutQueue::new(64),
            layout_gen: BTreeMap::new(),
            layout_epoch: 0,
            strikes: Default::default(),
            active_webseeds: Default::default(),
            dht_cursor: None,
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
        let now = self.inbox.seams.clock.now_unix();
        let net = &mut self.network;
        for entry in self.inbox.state.torrents.torrents.values() {
            let torrent = &entry.torrent;
            if let Some(meta) = &torrent.metainfo {
                net.discovery
                    .announcer
                    .register(torrent.info_hash, &meta.announce_list, now);
            }
            if torrent
                .metainfo
                .as_ref()
                .is_some_and(|m| !m.webseeds.is_empty())
            {
                net.active_webseeds.insert(torrent.id);
            }
            net.mse_index.insert_for(torrent.id.0, torrent.info_hash);
            let cap = entry.resume.max_peers.map(usize::from);
            net.manager.register_torrent(
                torrent.id,
                cap.or(Some(settings::peer_limit_per_torrent(
                    &self.inbox.config.raw_settings,
                ))),
            );
            net.manager.set_torrent_state(
                torrent.id,
                super::accepts_wire(entry),
                crate::torrent::state::is_complete(torrent),
            );
        }
    }
}
