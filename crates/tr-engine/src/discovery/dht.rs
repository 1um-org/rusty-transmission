use std::collections::VecDeque;
use std::io;
use std::net::{IpAddr, SocketAddr};
use std::path::PathBuf;
use std::time::Duration;

use tokio::sync::{mpsc, oneshot};
use tokio::time::{Instant, sleep_until};
use tr_codec::wire::krpc::{KrpcMessage, KrpcWant};
use tr_codec::{InfoHash, Port};

use super::dht_krpc::Krpc;
use super::dht_persist::{self, Identity, MAX_NODES};
use super::dht_table::Routing;
use super::{DhtEvent, DiscoveryPolicy};
use crate::disk::ConfinedDir;
use crate::error::EngineError;
use crate::net::{IpFamily, dns, udp_mux::UdpTx};
use crate::seams::{ClockMode, EngineSeams};
use crate::spawner::{DnsProcPool, ReactorTasks};

pub const DHT_COMMAND_CAPACITY: usize = 256;
const MAX_DATAGRAM: usize = 4096;

pub struct DhtConfig {
    /// Relative to `state_dir`. An empty path disables file-based bootstrap.
    pub bootstrap_file: PathBuf,
    /// An empty host disables DNS bootstrap. The upstream default is `dht.transmissionbt.com`.
    pub bootstrap_host: String,
    pub max_nodes: usize,
    pub state_dir: ConfinedDir,
    pub v4_enabled: bool,
    pub v6_enabled: bool,
}

enum DhtCmd {
    Packet(SocketAddr, Vec<u8>),
    Announce(InfoHash, Port),
    AddNode(SocketAddr),
    ShutdownSave(oneshot::Sender<Option<Vec<u8>>>),
}

#[derive(Clone)]
pub struct DhtHandle(mpsc::Sender<DhtCmd>);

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
        let enabled = KrpcWant {
            v4: cfg.v4_enabled && policy.allows_dht(false, IpFamily::V4),
            v6: cfg.v6_enabled && policy.allows_dht(false, IpFamily::V6),
        };
        if !enabled.v4 && !enabled.v6 {
            return Err(EngineError::PrivacyBlocked(
                "DHT has no enabled bind family".into(),
            ));
        }
        let mut rng = seams.rng.clone();
        let now = seams.clock.now_unix();
        let (identity, mut nodes) =
            Identity::load(&cfg.state_dir, policy.profile(), &mut rng, now)?;
        let mut hosts =
            dht_persist::bootstrap_hosts(&cfg.state_dir, &cfg.bootstrap_file, policy.profile())?;
        if !cfg.bootstrap_host.is_empty() {
            hosts.push((cfg.bootstrap_host, 6881));
        }
        let mut secret = [0; 32];
        rng.fill_bytes(&mut secret)?;
        let krpc = Krpc::new(identity.id, udp, peers, enabled, secret, now);
        nodes.retain(|&node| krpc.allows(node));
        let mut pending_dns = Vec::new();
        for (host, port) in hosts {
            if let Ok(ip) = host.parse::<IpAddr>() {
                let addr = SocketAddr::new(ip, port);
                if krpc.allows(addr) && !nodes.contains(&addr) && nodes.len() < MAX_NODES * 2 {
                    nodes.push(addr);
                }
            } else if let Ok(reply) = dns::submit_lookup(dns, &host, port, enabled.v6)
                .inspect_err(|e| log::debug!("DHT bootstrap DNS lookup skipped for {host}: {e}"))
            {
                pending_dns.push(reply);
            }
        }
        let (tx, rx) = mpsc::channel(DHT_COMMAND_CAPACITY);
        let routing = Routing::new(identity.id, cfg.max_nodes);
        let actor = Actor {
            identity,
            krpc,
            routing,
            clock: seams.clock.clone(),
            enabled,
            seeds: nodes.clone(),
        };
        tasks
            .spawn(actor.run(rx, nodes.into(), pending_dns))
            .map_err(io::Error::other)?;
        Ok(Self(tx))
    }

    pub fn handle_packet(&self, src: SocketAddr, buf: &[u8]) {
        if buf.len() <= MAX_DATAGRAM
            && let Ok(permit) = self.0.try_reserve()
        {
            permit.send(DhtCmd::Packet(src, buf.to_vec()));
        }
    }

    /// Announce a torrent whose metadata has already established that it is public.
    pub fn announce(&self, ih: InfoHash, port: Port) {
        self.announce_torrent(ih, port, false);
    }

    pub fn announce_torrent(&self, ih: InfoHash, port: Port, private: bool) {
        if !private {
            let _ = self.0.try_send(DhtCmd::Announce(ih, port));
        }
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
        self.0
            .send(DhtCmd::ShutdownSave(tx))
            .await
            .map_err(|_| io::Error::new(io::ErrorKind::BrokenPipe, "DHT actor stopped"))?;
        let snapshot = rx
            .await
            .map_err(|error| io::Error::new(io::ErrorKind::BrokenPipe, error))?;
        if let Some(bytes) = snapshot.filter(|_| write_dat) {
            dht_persist::save(dir, &bytes)?;
            return Ok(true);
        }
        Ok(false)
    }
}

impl DhtConfig {
    pub const DEFAULT_BOOTSTRAP: &str = "dht.transmissionbt.com";
}

struct Actor {
    identity: Identity,
    krpc: Krpc,
    routing: Routing,
    clock: ClockMode,
    enabled: KrpcWant,
    seeds: Vec<SocketAddr>,
}

impl Actor {
    fn family_ready(&self, family: IpFamily, now: i64) -> bool {
        let on = (family == IpFamily::V4 && self.enabled.v4)
            || (family == IpFamily::V6 && self.enabled.v6);
        !on || self.routing.table(family).ready(now)
    }

    fn ready(&self, now: i64) -> bool {
        self.family_ready(IpFamily::V4, now) && self.family_ready(IpFamily::V6, now)
    }

    async fn run(
        mut self,
        mut commands: mpsc::Receiver<DhtCmd>,
        mut bootstrap: VecDeque<SocketAddr>,
        mut pending_dns: Vec<dns::DnsReply>,
    ) {
        let mut bootstrapped = 0usize;
        let mut next_bootstrap = Instant::now() + Duration::from_millis(100);
        let mut requests = tokio::time::interval(Duration::from_secs(1));
        requests.set_missed_tick_behavior(tokio::time::MissedTickBehavior::Skip);
        let mut maintenance = tokio::time::interval(Duration::from_secs(60));
        maintenance.set_missed_tick_behavior(tokio::time::MissedTickBehavior::Skip);
        loop {
            tokio::select! {
                cmd = commands.recv() => {
                    let now = self.clock.now_unix();
                    match cmd {
                        Some(DhtCmd::Packet(src, bytes)) => {
                            if self.krpc.allows(src) && let Ok(msg) = KrpcMessage::decode(&bytes) {
                                self.krpc.packet(src, msg, &mut self.routing, now);
                            }
                        }
                        Some(DhtCmd::Announce(hash, port)) => {
                            self.krpc.start_lookup(hash, port, &self.routing, now);
                        }
                        Some(DhtCmd::AddNode(addr)) => self.krpc.probe(addr, now),
                        Some(DhtCmd::ShutdownSave(reply)) => {
                            let _ = reply.send(self.identity.snapshot(&self.routing, now));
                            break;
                        }
                        None => break,
                    }
                }
                resolved = next_dns(&mut pending_dns), if !pending_dns.is_empty() => {
                    if let Some(Ok(addresses)) = resolved {
                        for addr in addresses.into_iter().take(MAX_NODES) {
                            if self.krpc.allows(addr) {
                                if self.seeds.len() < MAX_NODES * 2 && !self.seeds.contains(&addr) {
                                    self.seeds.push(addr);
                                }
                                if bootstrap.len() < MAX_NODES * 2 && !bootstrap.contains(&addr) {
                                    bootstrap.push_back(addr);
                                }
                            }
                        }
                    }
                }
                _ = sleep_until(next_bootstrap), if !bootstrap.is_empty() => {
                    let now = self.clock.now_unix();
                    if self.ready(now) {
                        bootstrap.clear();
                    } else {
                        while let Some(addr) = bootstrap.pop_front() {
                            if !self.family_ready(IpFamily::of(addr.ip()), now) {
                                self.krpc.probe(addr, now);
                                bootstrapped += 1;
                                next_bootstrap = Instant::now()
                                    + Duration::from_secs(bootstrap_delay(bootstrapped));
                                break;
                            }
                        }
                    }
                }
                _ = requests.tick() => self.krpc.tick(self.clock.now_unix(), &mut self.routing),
                _ = maintenance.tick() => {
                    let now = self.clock.now_unix();
                    self.krpc.expire_peers(now);
                    for family in [IpFamily::V4, IpFamily::V6] {
                        for addr in self.routing.refresh_targets(family, now) {
                            self.krpc.refresh(addr, now);
                        }
                    }
                    if !self.ready(now) && bootstrap.is_empty() {
                        for &addr in &self.seeds {
                            if !self.family_ready(IpFamily::of(addr.ip()), now) {
                                bootstrap.push_back(addr);
                            }
                        }
                        if !bootstrap.is_empty() {
                            bootstrapped = 0;
                            next_bootstrap = Instant::now();
                        }
                    }
                }
            }
        }
    }
}

fn bootstrap_delay(added: usize) -> u64 {
    match added {
        0..=7 => 2,
        8..=15 => 15,
        _ => 40,
    }
}

async fn next_dns(
    pending: &mut Vec<dns::DnsReply>,
) -> Option<Result<Vec<SocketAddr>, EngineError>> {
    let reply = pending.last_mut()?;
    let result = reply.await;
    pending.pop();
    result.ok()
}
