//! Zero-copy command surface, startup wiring, and synchronous eligibility control for `DhtHandle`.

use std::{collections::BTreeMap, collections::VecDeque, io, net::SocketAddr};

use bytes::Bytes;
use tokio::sync::{mpsc, oneshot, watch};
use tokio::time::Instant;
use tr_codec::wire::krpc::KrpcWant;
use tr_codec::{InfoHash, Port};

use super::{
    Actor, DHT_COMMAND_CAPACITY, DhtCmd, DhtConfig, DhtControl, DhtHandle, DhtTelemetryDetail,
    DhtTelemetrySnapshot, MAX_DATAGRAM, queue_dns_handle,
};
use crate::discovery::dht_krpc::Krpc;
use crate::discovery::dht_persist::{self, DnsQueue, Identity};
use crate::discovery::dht_table::Routing;
use crate::discovery::{DhtEvent, DiscoveryPolicy};
use crate::disk::ConfinedDir;
use crate::error::EngineError;
use crate::net::{IpFamily, udp_mux::UdpTx};
use crate::seams::{DnsHandle, EngineSeams};
use crate::spawner::{DnsProcPool, ReactorTasks};

pub trait IntoDhtBytes {
    fn byte_len(&self) -> usize;
    fn into_dht_bytes(self) -> Bytes;
}

impl IntoDhtBytes for Bytes {
    fn byte_len(&self) -> usize {
        self.len()
    }
    fn into_dht_bytes(self) -> Bytes {
        self
    }
}
impl IntoDhtBytes for &Bytes {
    fn byte_len(&self) -> usize {
        self.len()
    }
    fn into_dht_bytes(self) -> Bytes {
        self.clone()
    }
}
impl IntoDhtBytes for Vec<u8> {
    fn byte_len(&self) -> usize {
        self.len()
    }
    fn into_dht_bytes(self) -> Bytes {
        Bytes::from(self)
    }
}
impl IntoDhtBytes for &Vec<u8> {
    fn byte_len(&self) -> usize {
        self.len()
    }
    fn into_dht_bytes(self) -> Bytes {
        Bytes::copy_from_slice(self)
    }
}
impl IntoDhtBytes for &[u8] {
    fn byte_len(&self) -> usize {
        self.len()
    }
    fn into_dht_bytes(self) -> Bytes {
        Bytes::copy_from_slice(self)
    }
}

impl DhtControl {
    pub(in crate::discovery) fn with_active(active: bool) -> Self {
        Self {
            active,
            next_gen: 0,
            eligible: BTreeMap::new(),
        }
    }
    pub(in crate::discovery) fn announce(&mut self, hash: InfoHash) -> u64 {
        if let Some(&g) = self.eligible.get(&hash) {
            return g;
        }
        self.next_gen = self.next_gen.wrapping_add(1).max(1);
        let g = self.next_gen;
        self.eligible.insert(hash, g);
        g
    }
    pub(in crate::discovery) fn cancel(&mut self, hash: InfoHash) -> Option<u64> {
        self.eligible.remove(&hash)
    }
    pub(in crate::discovery) fn is_eligible(&self, hash: InfoHash, generation: u64) -> bool {
        self.active && self.eligible.get(&hash) == Some(&generation)
    }
}

impl DhtHandle {
    pub fn start(
        cfg: DhtConfig,
        seams: &EngineSeams,
        policy: DiscoveryPolicy,
        udp: UdpTx,
        peers: mpsc::Sender<DhtEvent>,
        tasks: &mut ReactorTasks<()>,
        dns: &mut DnsProcPool,
    ) -> Result<Self, EngineError> {
        let shared = DnsHandle::new(2, 16);
        Self::launch(
            cfg,
            seams,
            policy,
            udp,
            peers,
            tasks,
            (shared, Some(dns), true),
        )
    }

    #[expect(
        clippy::too_many_arguments,
        reason = "session passes shared DnsHandle and initial idle state"
    )]
    pub fn start_with_dns(
        cfg: DhtConfig,
        seams: &EngineSeams,
        policy: DiscoveryPolicy,
        udp: UdpTx,
        peers: mpsc::Sender<DhtEvent>,
        tasks: &mut ReactorTasks<()>,
        dns: DnsHandle,
        active: bool,
    ) -> Result<Self, EngineError> {
        Self::launch(cfg, seams, policy, udp, peers, tasks, (dns, None, active))
    }

    fn launch(
        cfg: DhtConfig,
        seams: &EngineSeams,
        policy: DiscoveryPolicy,
        udp: UdpTx,
        peers: mpsc::Sender<DhtEvent>,
        tasks: &mut ReactorTasks<()>,
        (shared_dns, legacy_pool, active): (DnsHandle, Option<&mut DnsProcPool>, bool),
    ) -> Result<Self, EngineError> {
        let enabled = KrpcWant {
            v4: cfg.v4_enabled && policy.allows_dht(false, IpFamily::V4),
            v6: cfg.v6_enabled && policy.allows_dht(false, IpFamily::V6),
        };
        if !enabled.v4 && !enabled.v6 {
            return Err(EngineError::PrivacyBlocked(
                "DHT has no enabled bind family".into(),
            ));
        }
        let (mut rng, now, profile) = (seams.rng.clone(), seams.clock.now_unix(), policy.profile());
        let (identity, mut nodes) = Identity::load(&cfg.state_dir, profile, &mut rng, now)?;
        let mut hosts = dht_persist::bootstrap_hosts(&cfg.state_dir, &cfg.bootstrap_file, profile)?;
        if !cfg.bootstrap_host.is_empty() {
            hosts.push((cfg.bootstrap_host, 6881));
        }
        let mut secret = [0; 32];
        rng.fill_bytes(&mut secret)?;
        let (ctrl_tx, ctrl_rx) = watch::channel(DhtControl::with_active(active));
        let krpc =
            Krpc::new(identity.id, udp, peers, enabled, secret, now).with_control(ctrl_rx.clone());
        nodes.retain(|&node| krpc.allows(node));
        let mut pending_dns = DnsQueue::new();
        let bootstrap_hosts =
            dht_persist::collect_bootstrap_hosts(hosts, &mut nodes, &|a| krpc.allows(a));
        if active {
            match legacy_pool {
                Some(pool) => {
                    let _ = dht_persist::queue_dns_hosts(
                        pool,
                        &bootstrap_hosts,
                        enabled.v6,
                        &mut pending_dns,
                    );
                }
                None => {
                    let _ = queue_dns_handle(
                        &shared_dns,
                        &bootstrap_hosts,
                        enabled.v6,
                        true,
                        &mut pending_dns,
                    );
                }
            }
        }
        let (tx, rx) = mpsc::channel(DHT_COMMAND_CAPACITY);
        let (tel_tx, tel_rx) = watch::channel(DhtTelemetrySnapshot::default());
        let (detail_tx, detail_rx) = watch::channel(DhtTelemetryDetail {
            effective_running: active,
            ..DhtTelemetryDetail::default()
        });
        let init_boot = if active {
            nodes.clone().into()
        } else {
            VecDeque::new()
        };
        let actor = Actor {
            tel_tx,
            detail_tx,
            ctrl_rx,
            routing: Routing::new(identity.id, cfg.max_nodes),
            identity,
            krpc,
            clock: seams.clock.clone(),
            enabled,
            active,
            seeds: nodes,
            dns_seeds: Vec::new(),
            bootstrap_hosts,
            dns: shared_dns,
            last_dns_refresh: (!pending_dns.is_empty()).then(Instant::now),
            #[cfg(test)]
            dns_lookups: pending_dns.len() as u64,
        };
        tasks
            .spawn(actor.run(rx, init_boot, pending_dns))
            .map_err(io::Error::other)?;
        Ok(Self(tx, tel_rx, detail_rx, ctrl_tx))
    }

    pub fn handle_packet(&self, src: SocketAddr, buf: impl IntoDhtBytes) {
        if self.3.borrow().active
            && buf.byte_len() <= MAX_DATAGRAM
            && let Ok(permit) = self.0.try_reserve()
        {
            permit.send(DhtCmd::Packet(src, buf.into_dht_bytes()));
        }
    }

    pub fn announce(&self, ih: InfoHash, port: Port) {
        self.announce_torrent(ih, port, false);
    }

    /// Queues a lookup. `None` means it was not queued; the receiver reports
    /// whether the DHT task then admitted it to a search.
    pub fn announce_torrent(
        &self,
        ih: InfoHash,
        port: Port,
        private: bool,
    ) -> Option<oneshot::Receiver<bool>> {
        if private {
            return None;
        }
        let mut generation = 0;
        self.3.send_modify(|ctrl| generation = ctrl.announce(ih));
        let (reply, admitted) = oneshot::channel();
        let cmd = DhtCmd::Announce(ih, port, generation, reply);
        self.0.try_send(cmd).ok().map(|()| admitted)
    }

    pub fn cancel(&self, ih: InfoHash) {
        let mut generation = None;
        self.3.send_modify(|ctrl| generation = ctrl.cancel(ih));
        let _ = self.0.try_send(DhtCmd::Cancel(ih, generation));
    }

    pub fn set_active(&self, active: bool) {
        self.3.send_if_modified(|ctrl| {
            let changed = ctrl.active != active;
            ctrl.active = active;
            changed
        });
    }

    pub fn is_active(&self) -> bool {
        self.3.borrow().active
    }

    pub fn set_dns(&self, dns: DnsHandle) {
        let _ = self.0.try_send(DhtCmd::SetDns(dns));
    }

    pub fn add_node(&self, addr: SocketAddr) {
        self.add_peer_node(addr, false);
    }

    pub fn add_peer_node(&self, addr: SocketAddr, private: bool) {
        if !private {
            let _ = self.0.try_send(DhtCmd::AddNode(addr));
        }
    }

    pub async fn shutdown_save(
        &self,
        dir: &ConfinedDir,
        write_dat: bool,
    ) -> Result<bool, EngineError> {
        let (tx, rx) = oneshot::channel();
        let pipe = || io::Error::new(io::ErrorKind::BrokenPipe, "DHT actor stopped");
        self.0
            .send(DhtCmd::ShutdownSave(tx))
            .await
            .map_err(|_| pipe())?;
        let snapshot = rx.await.map_err(|_| pipe())?;
        if let Some(bytes) = snapshot.filter(|_| write_dat) {
            dht_persist::save(dir, &bytes)?;
            return Ok(true);
        }
        Ok(false)
    }
}
