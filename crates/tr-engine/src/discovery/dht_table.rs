use std::collections::BTreeMap;
use std::net::SocketAddr;

use tr_codec::InfoHash;

use crate::net::IpFamily;

pub(super) type NodeId = [u8; 20];

const INITIAL_CAPACITY: usize = 128;
const GOOD_HEARD: i64 = 900;
const GOOD_REPLY: i64 = 7200;
const PEER_TTL: i64 = 32 * 60;

#[derive(Clone, Copy)]
pub(super) struct Node {
    pub id: NodeId,
    pub addr: SocketAddr,
    heard: i64,
    reply: Option<i64>,
    refresh: i64,
    missed: u8,
}

impl Node {
    fn good(self, now: i64) -> bool {
        self.missed <= 2
            && self.heard.min(now) >= now.saturating_sub(GOOD_HEARD)
            && self
                .reply
                .is_some_and(|time| time.min(now) >= now.saturating_sub(GOOD_REPLY))
    }
}

struct Bucket {
    first: NodeId,
    depth: usize,
    capacity: usize,
    nodes: Vec<Node>,
}

pub(super) struct Table {
    local: NodeId,
    buckets: Vec<Bucket>,
    max_nodes: usize,
}

impl Table {
    pub fn new(local: NodeId, max_nodes: usize) -> Self {
        Self {
            local,
            buckets: vec![Bucket {
                first: [0; 20],
                depth: 0,
                capacity: INITIAL_CAPACITY,
                nodes: Vec::new(),
            }],
            max_nodes: max_nodes.clamp(1, 4096),
        }
    }

    pub fn heard(&mut self, id: NodeId, addr: SocketAddr, now: i64, confirmed: bool) {
        if id == self.local {
            return;
        }
        loop {
            let count = self.nodes().count();
            let pos = self.buckets.partition_point(|bucket| bucket.first <= id);
            let Some(bucket) = self.buckets.get_mut(pos.saturating_sub(1)) else {
                return;
            };
            if let Some(node) = bucket.nodes.iter_mut().find(|node| node.id == id) {
                if confirmed || node.addr == addr {
                    node.addr = addr;
                    node.heard = now;
                    if confirmed {
                        node.reply = Some(now);
                        node.missed = 0;
                    }
                }
                return;
            }
            let node = Node {
                id,
                addr,
                heard: now,
                reply: confirmed.then_some(now),
                refresh: now,
                missed: 0,
            };
            if bucket.nodes.len() < bucket.capacity && count < self.max_nodes {
                bucket.nodes.push(node);
                return;
            }
            if let Some(stale) = bucket.nodes.iter_mut().find(|entry| !entry.good(now)) {
                if confirmed || stale.heard < now.saturating_sub(GOOD_HEARD) {
                    *stale = node;
                }
                return;
            }
            let Some(midpoint) = split_point(bucket.first, bucket.depth) else {
                return;
            };
            let local_pos = self
                .buckets
                .partition_point(|entry| entry.first <= self.local);
            if local_pos != pos || count >= self.max_nodes {
                return;
            }
            self.split(pos.saturating_sub(1), midpoint);
        }
    }

    fn split(&mut self, index: usize, midpoint: NodeId) {
        let Some(lower) = self.buckets.get_mut(index) else {
            return;
        };
        let mut upper = Bucket {
            first: midpoint,
            depth: lower.depth + 1,
            capacity: lower.capacity,
            nodes: Vec::new(),
        };
        lower.depth = upper.depth;
        let local_bucket = if self.local < midpoint {
            &mut *lower
        } else {
            &mut upper
        };
        local_bucket.capacity = (local_bucket.capacity / 2).max(8);
        lower.nodes.retain(|node| {
            if node.id < midpoint {
                true
            } else {
                upper.nodes.push(*node);
                false
            }
        });
        self.buckets.insert(index + 1, upper);
    }

    fn nodes(&self) -> impl Iterator<Item = &Node> {
        self.buckets.iter().flat_map(|bucket| &bucket.nodes)
    }
    pub fn node_count(&self) -> usize {
        self.nodes().count()
    }

    pub fn ready(&self, now: i64) -> bool {
        self.good_addrs(now).take(40).count() == 40
    }

    pub fn good_addrs(&self, now: i64) -> impl Iterator<Item = SocketAddr> + '_ {
        self.nodes()
            .filter(move |node| node.good(now))
            .map(|node| node.addr)
    }

    pub fn closest(&self, target: NodeId, now: i64, n: usize) -> Vec<Node> {
        let mut nodes: Vec<_> = self
            .nodes()
            .filter(|node| node.good(now))
            .copied()
            .collect();
        if nodes.is_empty() {
            nodes = self
                .nodes()
                .filter(|node| node.missed <= 2)
                .copied()
                .collect();
        }
        nodes.sort_unstable_by_key(|node| distance(node.id, target));
        nodes.truncate(n);
        nodes
    }

    fn nodes_mut(&mut self) -> impl Iterator<Item = &mut Node> {
        self.buckets.iter_mut().flat_map(|bucket| &mut bucket.nodes)
    }

    fn refresh_targets(&mut self, now: i64) -> Vec<SocketAddr> {
        let mut nodes: Vec<_> = self
            .nodes_mut()
            .filter(|node| node.refresh <= now.saturating_sub(60))
            .collect();
        nodes.sort_unstable_by_key(|node| (node.refresh, node.id));
        nodes
            .into_iter()
            .take(4)
            .map(|node| {
                node.refresh = now;
                node.addr
            })
            .collect()
    }

    #[cfg(test)]
    pub fn capacities(&self) -> Vec<usize> {
        self.buckets.iter().map(|bucket| bucket.capacity).collect()
    }
}

fn split_point(mut first: NodeId, depth: usize) -> Option<NodeId> {
    *first.get_mut(depth / 8)? |= 0x80 >> (depth % 8);
    Some(first)
}

pub(super) fn distance(mut id: NodeId, target: NodeId) -> NodeId {
    for (byte, other) in id.iter_mut().zip(target) {
        *byte ^= other;
    }
    id
}

pub(super) struct Routing {
    v4: Table,
    v6: Table,
}

impl Routing {
    pub fn new(id: NodeId, max_nodes: usize) -> Self {
        Self {
            v4: Table::new(id, max_nodes),
            v6: Table::new(id, max_nodes),
        }
    }

    pub fn knows(&self, addr: SocketAddr) -> bool {
        self.table(IpFamily::of(addr.ip()))
            .nodes()
            .any(|node| node.addr == addr && node.reply.is_some())
    }

    pub fn table(&self, family: IpFamily) -> &Table {
        match family {
            IpFamily::V4 => &self.v4,
            IpFamily::V6 => &self.v6,
        }
    }

    fn table_mut(&mut self, family: IpFamily) -> &mut Table {
        match family {
            IpFamily::V4 => &mut self.v4,
            IpFamily::V6 => &mut self.v6,
        }
    }

    pub fn heard(&mut self, id: NodeId, addr: SocketAddr, now: i64, confirmed: bool) {
        self.table_mut(IpFamily::of(addr.ip()))
            .heard(id, addr, now, confirmed);
    }

    pub fn missed(&mut self, addr: SocketAddr) {
        let nodes = self.table_mut(IpFamily::of(addr.ip())).nodes_mut();
        for node in nodes.filter(|node| node.addr == addr) {
            node.missed = node.missed.saturating_add(1);
        }
    }

    pub fn refresh_targets(&mut self, family: IpFamily, now: i64) -> Vec<SocketAddr> {
        self.table_mut(family).refresh_targets(now)
    }
}

#[derive(Default)]
pub(super) struct PeerStorage(BTreeMap<InfoHash, BTreeMap<SocketAddr, i64>>);

impl PeerStorage {
    pub fn expire(&mut self, now: i64) {
        self.0.retain(|_, peers| {
            peers.retain(|_, expires| *expires > now);
            !peers.is_empty()
        });
    }

    pub fn insert(&mut self, hash: InfoHash, addr: SocketAddr, now: i64) {
        if self.0.len() >= 16_384 && !self.0.contains_key(&hash) {
            return;
        }
        let peers = self.0.entry(hash).or_default();
        if peers.len() < 2048 || peers.contains_key(&addr) {
            peers.insert(addr, now.saturating_add(PEER_TTL));
        }
    }

    pub fn get(
        &self,
        hash: InfoHash,
        family: IpFamily,
        now: i64,
    ) -> impl Iterator<Item = SocketAddr> + '_ {
        self.0
            .get(&hash)
            .into_iter()
            .flat_map(|peers| peers.iter())
            .filter_map(move |(&addr, &expires)| {
                (expires > now && IpFamily::of(addr.ip()) == family).then_some(addr)
            })
    }
}
