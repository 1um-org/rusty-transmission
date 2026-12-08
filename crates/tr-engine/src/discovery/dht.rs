use std::{collections::VecDeque, io, net::SocketAddr, path::PathBuf, time::Duration};

use tokio::sync::{mpsc, oneshot};
use tokio::time::{Instant, sleep_until};
use tr_codec::wire::krpc::{KrpcMessage, KrpcWant};
use tr_codec::{InfoHash, Port};

use super::dht_krpc::Krpc;
use super::dht_persist::{self, DnsQueue, Identity, bootstrap_delay, next_dns, record_dns_seeds};
use super::dht_table::Routing;
use super::{DhtEvent, DiscoveryPolicy};
use crate::disk::ConfinedDir;
use crate::error::EngineError;
use crate::net::{IpFamily, udp_mux::UdpTx};
use crate::seams::{ClockMode, EngineSeams};
use crate::spawner::{DnsProcPool, ReactorTasks};

pub const DHT_COMMAND_CAPACITY: usize = 256;
const MAX_DATAGRAM: usize = 4096;
const DNS_REFRESH_INTERVAL: Duration = Duration::from_secs(300);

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
    #[cfg(test)]
    DnsLookups(oneshot::Sender<u64>),
    #[cfg(test)]
    SetBootstrapHost(String),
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
            let msg = "DHT has no enabled bind family".into();
            return Err(EngineError::PrivacyBlocked(msg));
        }
        let (mut rng, now, profile) = (seams.rng.clone(), seams.clock.now_unix(), policy.profile());
        let (identity, mut nodes) = Identity::load(&cfg.state_dir, profile, &mut rng, now)?;
        let mut hosts = dht_persist::bootstrap_hosts(&cfg.state_dir, &cfg.bootstrap_file, profile)?;
        if !cfg.bootstrap_host.is_empty() {
            hosts.push((cfg.bootstrap_host, 6881));
        }
        let mut secret = [0; 32];
        rng.fill_bytes(&mut secret)?;
        let krpc = Krpc::new(identity.id, udp, peers, enabled, secret, now);
        nodes.retain(|&node| krpc.allows(node));
        let mut pending_dns = DnsQueue::new();
        let bootstrap_hosts =
            dht_persist::collect_bootstrap_hosts(hosts, &mut nodes, &|addr| krpc.allows(addr));
        dht_persist::queue_dns_hosts(dns, &bootstrap_hosts, enabled.v6, &mut pending_dns);
        let (tx, rx) = mpsc::channel(DHT_COMMAND_CAPACITY);
        let actor = Actor {
            routing: Routing::new(identity.id, cfg.max_nodes),
            identity,
            krpc,
            clock: seams.clock.clone(),
            enabled,
            seeds: nodes.clone(),
            dns_seeds: Vec::new(),
            bootstrap_hosts,
            dns: DnsProcPool::new(2),
            last_dns_refresh: (!pending_dns.is_empty()).then(Instant::now),
            #[cfg(test)]
            dns_lookups: pending_dns.len() as u64,
        };
        let run = actor.run(rx, nodes.into(), pending_dns);
        tasks.spawn(run).map_err(io::Error::other)?;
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
        let pipe = || io::Error::new(io::ErrorKind::BrokenPipe, "DHT actor stopped");
        let sent = self.0.send(DhtCmd::ShutdownSave(tx)).await;
        sent.map_err(|_| pipe())?;
        let snapshot = rx.await.map_err(|_| pipe())?;
        if let Some(bytes) = snapshot.filter(|_| write_dat) {
            dht_persist::save(dir, &bytes)?;
            return Ok(true);
        }
        Ok(false)
    }

    #[cfg(test)]
    pub(super) async fn dns_lookups(&self) -> u64 {
        let (tx, rx) = oneshot::channel();
        let _ = self.0.send(DhtCmd::DnsLookups(tx)).await;
        rx.await.unwrap_or_default()
    }
    #[cfg(test)]
    pub(super) async fn set_bootstrap_host(&self, host: String) {
        let _ = self.0.send(DhtCmd::SetBootstrapHost(host)).await;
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
    dns_seeds: Vec<SocketAddr>,
    bootstrap_hosts: Vec<(String, u16)>,
    dns: DnsProcPool,
    last_dns_refresh: Option<Instant>,
    #[cfg(test)]
    dns_lookups: u64,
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
        mut pending_dns: DnsQueue,
    ) {
        let mut bootstrapped = 0usize;
        let mut refresh_seeds = Vec::new();
        let mut next_bootstrap = Instant::now() + Duration::from_millis(100);
        let mut requests = tokio::time::interval(Duration::from_secs(1));
        requests.set_missed_tick_behavior(tokio::time::MissedTickBehavior::Skip);
        let period = Duration::from_secs(60);
        let mut maintenance = tokio::time::interval_at(Instant::now() + period, period);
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
                        Some(DhtCmd::Announce(h, p)) => self.krpc.start_lookup(h, p, &self.routing, now),
                        Some(DhtCmd::AddNode(addr)) => self.krpc.probe(addr, now),
                        Some(DhtCmd::ShutdownSave(reply)) => {
                            let _ = reply.send(self.identity.snapshot(&self.routing, now));
                            break;
                        }
                        #[cfg(test)]
                        Some(DhtCmd::DnsLookups(reply)) => { let _ = reply.send(self.dns_lookups); }
                        #[cfg(test)]
                        Some(DhtCmd::SetBootstrapHost(host)) => self.bootstrap_hosts = vec![(host, 6881)],
                        None => break,
                    }
                }
                resolved = next_dns(&mut pending_dns), if !pending_dns.is_empty() => {
                    self.dns.pump();
                    let was_empty = bootstrap.is_empty();
                    if let Some(Ok(addrs)) = resolved {
                        let krpc = &self.krpc;
                        record_dns_seeds(addrs, &mut refresh_seeds, &mut bootstrap, &|a| krpc.allows(a));
                    }
                    if pending_dns.is_empty() && !refresh_seeds.is_empty() {
                        self.dns_seeds = std::mem::take(&mut refresh_seeds);
                    }
                    if was_empty && !bootstrap.is_empty() {
                        (bootstrapped, next_bootstrap) = (0, Instant::now());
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
                                let delay = Duration::from_secs(bootstrap_delay(bootstrapped));
                                next_bootstrap = Instant::now() + delay;
                                break;
                            }
                        }
                    }
                }
                _ = requests.tick() => self.krpc.tick(self.clock.now_unix(), &mut self.routing),
                _ = maintenance.tick() => {
                    self.dns.pump();
                    let now = self.clock.now_unix();
                    self.krpc.expire_peers(now);
                    for family in [IpFamily::V4, IpFamily::V6] {
                        for addr in self.routing.refresh_targets(family, now) {
                            self.krpc.refresh(addr, now);
                        }
                    }
                    if !self.ready(now) {
                        let dns_due = !self.bootstrap_hosts.is_empty()
                            && pending_dns.is_empty()
                            && self.last_dns_refresh.is_none_or(|at| {
                                Instant::now().saturating_duration_since(at) >= DNS_REFRESH_INTERVAL
                            });
                        if dns_due {
                            refresh_seeds.clear();
                            let queued = dht_persist::queue_dns_hosts(
                                &mut self.dns,
                                &self.bootstrap_hosts,
                                self.enabled.v6,
                                &mut pending_dns,
                            );
                            if queued > 0 {
                                self.last_dns_refresh = Some(Instant::now());
                                #[cfg(test)]
                                {
                                    self.dns_lookups += queued;
                                }
                            }
                        }
                        if bootstrap.is_empty() {
                            for &addr in self.seeds.iter().chain(&self.dns_seeds) {
                                if !self.family_ready(IpFamily::of(addr.ip()), now)
                                    && !bootstrap.contains(&addr)
                                {
                                    bootstrap.push_back(addr);
                                }
                            }
                            if !bootstrap.is_empty() {
                                (bootstrapped, next_bootstrap) = (0, Instant::now());
                            }
                        }
                    }
                }
            }
        }
    }
}
