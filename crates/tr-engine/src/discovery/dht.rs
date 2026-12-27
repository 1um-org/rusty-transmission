//! Mainline DHT actor task, idle timer suspension, and coalesced telemetry publication.

use std::collections::{BTreeMap, VecDeque};
use std::net::{SocketAddr, ToSocketAddrs as _};
use std::path::PathBuf;
use std::time::Duration;

use bytes::Bytes;
use tokio::sync::{mpsc, oneshot, watch};
use tokio::time::{Instant, MissedTickBehavior, interval, interval_at, sleep_until};
use tr_codec::wire::krpc::{KrpcMessage, KrpcWant};
use tr_codec::{InfoHash, Port};

use super::dht_krpc::Krpc;
use super::dht_persist::{DnsQueue, Identity, bootstrap_delay, next_dns, record_dns_seeds};
use super::dht_table::Routing;
use crate::disk::ConfinedDir;
use crate::error::EngineError;
use crate::net::{IpFamily, dns};
use crate::seams::{ClockMode, DnsHandle};
use crate::spawner::submit_dns;

pub const DHT_COMMAND_CAPACITY: usize = 256;
const MAX_DATAGRAM: usize = 4096;
const DNS_REFRESH_INTERVAL: Duration = Duration::from_secs(300);

#[derive(Debug)]
pub struct DhtConfig {
    pub bootstrap_file: PathBuf,
    pub bootstrap_host: String,
    pub max_nodes: usize,
    pub state_dir: ConfinedDir,
    pub v4_enabled: bool,
    pub v6_enabled: bool,
}

#[derive(Clone, Debug, Default)]
pub(super) struct DhtControl {
    pub(super) active: bool,
    pub(super) next_gen: u64,
    pub(super) eligible: BTreeMap<InfoHash, u64>,
}

pub(super) enum DhtCmd {
    Packet(SocketAddr, Bytes),
    /// The reply says whether a search accepted the hash; dropping it means no.
    Announce(InfoHash, Port, u64, oneshot::Sender<bool>),
    Cancel(InfoHash, Option<u64>),
    AddNode(SocketAddr),
    SetDns(DnsHandle),
    ShutdownSave(oneshot::Sender<Option<Vec<u8>>>),
    #[cfg(test)]
    DnsLookups(oneshot::Sender<u64>),
    #[cfg(test)]
    DnsPending(oneshot::Sender<usize>),
    #[cfg(test)]
    SetBootstrapHost(String),
}

#[derive(Clone, Debug)]
pub struct DhtHandle(
    pub(super) mpsc::Sender<DhtCmd>,
    pub(super) watch::Receiver<DhtTelemetrySnapshot>,
    pub(super) watch::Receiver<DhtTelemetryDetail>,
    pub(super) watch::Sender<DhtControl>,
);

pub use super::dht_telemetry::{DhtTelemetryDetail, DhtTelemetrySnapshot};

#[path = "dht_handle.rs"]
mod dht_handle;
pub use dht_handle::IntoDhtBytes;

impl DhtConfig {
    pub const DEFAULT_BOOTSTRAP: &str = "dht.transmissionbt.com";
}

pub(super) fn queue_dns_handle(
    handle: &DnsHandle,
    hosts: &[(String, u16)],
    v6: bool,
    use_cache: bool,
    queue: &mut DnsQueue,
) -> u64 {
    let mut queued = 0;
    for (host, port) in hosts {
        if use_cache && let Some(cached) = handle.cached(host, *port) {
            let (tx, rx) = oneshot::channel();
            let _ = tx.send(dns::filter_addresses(cached, v6));
            queue.push_back(rx);
            queued += 1;
            continue;
        }
        let (h, name, p) = (handle.clone(), host.clone(), *port);
        if let Ok(reply) = submit_dns(handle, move || -> Result<Vec<SocketAddr>, EngineError> {
            let raw = (name.as_str(), p).to_socket_addrs()?.collect::<Vec<_>>();
            if !raw.is_empty() {
                h.store(&name, p, raw.clone(), Duration::from_secs(60));
            }
            dns::filter_addresses(raw, v6)
        }) {
            queue.push_back(reply);
            queued += 1;
        }
    }
    queued
}

pub(super) struct Actor {
    pub(super) tel_tx: watch::Sender<DhtTelemetrySnapshot>,
    pub(super) detail_tx: watch::Sender<DhtTelemetryDetail>,
    pub(super) ctrl_rx: watch::Receiver<DhtControl>,
    pub(super) identity: Identity,
    pub(super) krpc: Krpc,
    pub(super) routing: Routing,
    pub(super) clock: ClockMode,
    pub(super) enabled: KrpcWant,
    pub(super) active: bool,
    pub(super) seeds: Vec<SocketAddr>,
    pub(super) dns_seeds: Vec<SocketAddr>,
    pub(super) bootstrap_hosts: Vec<(String, u16)>,
    pub(super) dns: DnsHandle,
    pub(super) last_dns_refresh: Option<Instant>,
    #[cfg(test)]
    pub(super) dns_lookups: u64,
}

impl Actor {
    fn publish(&self) {
        self.tel_tx.send_replace(self.krpc.snapshot(&self.routing));
        self.detail_tx
            .send_replace(self.krpc.detail_snapshot(self.active));
    }
    fn family_ready(&self, f: IpFamily, now: i64) -> bool {
        let on = (f == IpFamily::V4 && self.enabled.v4) || (f == IpFamily::V6 && self.enabled.v6);
        !on || self.routing.table(f).ready(now)
    }
    fn ready(&self, now: i64) -> bool {
        self.family_ready(IpFamily::V4, now) && self.family_ready(IpFamily::V6, now)
    }

    fn refresh_dns(&mut self, cached: bool, pending: &mut DnsQueue, seeds: &mut Vec<SocketAddr>) {
        let due = !self.bootstrap_hosts.is_empty()
            && pending.is_empty()
            && self.last_dns_refresh.is_none_or(|t| {
                Instant::now().saturating_duration_since(t) >= DNS_REFRESH_INTERVAL
            });
        if due {
            seeds.clear();
            let hosts = &self.bootstrap_hosts;
            let q = queue_dns_handle(&self.dns, hosts, self.enabled.v6, cached, pending);
            if q > 0 {
                self.last_dns_refresh = Some(Instant::now());
                #[cfg(test)]
                {
                    self.dns_lookups += q;
                }
            }
        }
    }

    fn reseed(&self, now: i64, bootstrap: &mut VecDeque<SocketAddr>) -> bool {
        if !bootstrap.is_empty() {
            return false;
        }
        for &a in self.seeds.iter().chain(&self.dns_seeds) {
            if !self.family_ready(IpFamily::of(a.ip()), now) && !bootstrap.contains(&a) {
                bootstrap.push_back(a);
            }
        }
        !bootstrap.is_empty()
    }

    pub(super) async fn run(
        mut self,
        mut commands: mpsc::Receiver<DhtCmd>,
        mut bootstrap: VecDeque<SocketAddr>,
        mut pending_dns: DnsQueue,
    ) {
        let (mut bootstrapped, mut refresh_seeds, mut dirty) = (0usize, Vec::new(), false);
        let mut next_bootstrap = Instant::now() + Duration::from_millis(100);
        let (mut requests, period) = (interval(Duration::from_secs(1)), Duration::from_secs(60));
        let mut maintenance = interval_at(Instant::now() + period, period);
        requests.set_missed_tick_behavior(MissedTickBehavior::Skip);
        maintenance.set_missed_tick_behavior(MissedTickBehavior::Skip);
        loop {
            tokio::select! {
                biased;
                Ok(()) = self.ctrl_rx.changed() => {
                    let want = self.ctrl_rx.borrow_and_update().active;
                    self.krpc.purge_ineligible();
                    if want != self.active {
                        self.active = want;
                        if self.active {
                            requests.reset();
                            maintenance.reset();
                            let now = self.clock.now_unix();
                            if !self.ready(now) {
                                self.refresh_dns(true, &mut pending_dns, &mut refresh_seeds);
                                if self.reseed(now, &mut bootstrap) {
                                    (bootstrapped, next_bootstrap) = (0, Instant::now());
                                }
                            }
                        } else {
                            self.krpc.suspend();
                            bootstrap.clear();
                            pending_dns.clear();
                            refresh_seeds.clear();
                        }
                        self.publish();
                        dirty = false;
                    } else {
                        dirty = true;
                    }
                }
                cmd = commands.recv() => {
                    let now = self.clock.now_unix();
                    match cmd {
                        Some(DhtCmd::Packet(src, bytes)) => {
                            if self.active && self.krpc.allows(src) && let Ok(m) = KrpcMessage::decode(&bytes) {
                                self.krpc.packet(src, m, &mut self.routing, now);
                                dirty = true;
                            }
                        }
                        Some(DhtCmd::Announce(h, p, g, reply)) if self.active => {
                            let _ = reply.send(self.krpc.start_lookup_gen(h, p, g, &self.routing, now));
                            dirty = true;
                        }
                        Some(DhtCmd::Announce(..)) => {}
                        Some(DhtCmd::Cancel(h, g)) => { self.krpc.cancel(h, g); dirty = true; }
                        Some(DhtCmd::AddNode(a)) if self.active => {
                            self.krpc.probe_for(a, &self.routing, false, now);
                            dirty = true;
                        }
                        Some(DhtCmd::AddNode(_)) => {}
                        Some(DhtCmd::SetDns(dns)) => self.dns = dns,
                        Some(DhtCmd::ShutdownSave(reply)) => {
                            let _ = reply.send(self.identity.snapshot(&self.routing, now));
                            self.publish();
                            break;
                        }
                        #[cfg(test)]
                        Some(DhtCmd::DnsLookups(r)) => { let _ = r.send(self.dns_lookups); }
                        #[cfg(test)]
                        Some(DhtCmd::DnsPending(r)) => { let _ = r.send(pending_dns.len()); }
                        #[cfg(test)]
                        Some(DhtCmd::SetBootstrapHost(h)) => self.bootstrap_hosts = vec![(h, 6881)],
                        None => { self.publish(); break; }
                    }
                }
                resolved = next_dns(&mut pending_dns), if self.active && !pending_dns.is_empty() => {
                    let was_empty = bootstrap.is_empty();
                    if let Some(Ok(addrs)) = resolved {
                        let k = &self.krpc;
                        record_dns_seeds(addrs, &mut refresh_seeds, &mut bootstrap, &|a| k.allows(a));
                    }
                    if pending_dns.is_empty() && !refresh_seeds.is_empty() {
                        self.dns_seeds = std::mem::take(&mut refresh_seeds);
                    }
                    if was_empty && !bootstrap.is_empty() {
                        (bootstrapped, next_bootstrap) = (0, Instant::now());
                    }
                }
                _ = sleep_until(next_bootstrap), if self.active && !bootstrap.is_empty() => {
                    let now = self.clock.now_unix();
                    if self.ready(now) {
                        bootstrap.clear();
                    } else if let Some(a) = std::iter::from_fn(|| bootstrap.pop_front()).find(|a| !self.family_ready(IpFamily::of(a.ip()), now)) {
                        self.krpc.probe_for(a, &self.routing, true, now);
                        bootstrapped += 1;
                        next_bootstrap = Instant::now() + Duration::from_secs(bootstrap_delay(bootstrapped));
                        dirty = true;
                    }
                }
                _ = requests.tick(), if self.active => {
                    self.krpc.tick(self.clock.now_unix(), &mut self.routing);
                    if dirty {
                        self.publish();
                        dirty = false;
                    }
                }
                _ = maintenance.tick(), if self.active => {
                    let now = self.clock.now_unix();
                    self.krpc.expire_peers(now);
                    for f in [IpFamily::V4, IpFamily::V6] {
                        for a in self.routing.refresh_targets(f, now) {
                            self.krpc.refresh_for(a, &self.routing, now);
                        }
                    }
                    if !self.ready(now) {
                        self.refresh_dns(false, &mut pending_dns, &mut refresh_seeds);
                        if self.reseed(now, &mut bootstrap) {
                            (bootstrapped, next_bootstrap) = (0, Instant::now());
                        }
                    }
                    dirty = true;
                }
            }
        }
    }
}
