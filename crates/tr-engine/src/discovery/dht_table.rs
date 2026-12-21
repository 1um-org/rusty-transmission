//! Dual-stack Kademlia routing table for Mainline DHT.

use std::net::SocketAddr;

use tr_codec::wire::krpc::{KrpcNode, KrpcReply, KrpcWant};

use super::dht_persist::compact_addr;
use crate::net::IpFamily;

pub(super) type NodeId = [u8; 20];

const INITIAL_CAPACITY: usize = 128;
const GOOD_HEARD: i64 = 900;
const GOOD_REPLY: i64 = 7200;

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
                .is_some_and(|t| t.min(now) >= now.saturating_sub(GOOD_REPLY))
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
    count: usize,
}

impl Table {
    pub fn new(local: NodeId, max_nodes: usize) -> Self {
        let root = Bucket {
            first: [0; 20],
            depth: 0,
            capacity: INITIAL_CAPACITY,
            nodes: Vec::new(),
        };
        Self {
            local,
            buckets: vec![root],
            max_nodes: max_nodes.clamp(1, 4096),
            count: 0,
        }
    }

    pub fn can_admit(&self, id: NodeId, now: i64) -> bool {
        if id == self.local {
            return false;
        }
        let pos = self.buckets.partition_point(|b| b.first <= id);
        let Some(bucket) = self.buckets.get(pos.saturating_sub(1)) else {
            return false;
        };
        if let Some(existing) = bucket.nodes.iter().find(|n| n.id == id) {
            return !existing.good(now);
        }
        if (bucket.nodes.len() < bucket.capacity && self.count < self.max_nodes)
            || bucket.nodes.iter().any(|entry| !entry.good(now))
        {
            return true;
        }
        self.count < self.max_nodes
            && split_point(bucket.first, bucket.depth).is_some()
            && self.buckets.partition_point(|e| e.first <= self.local) == pos
    }

    pub fn heard(&mut self, id: NodeId, addr: SocketAddr, now: i64, confirmed: bool) {
        if id == self.local {
            return;
        }
        loop {
            let count = self.count;
            let pos = self.buckets.partition_point(|b| b.first <= id);
            let Some(bucket) = self.buckets.get_mut(pos.saturating_sub(1)) else {
                return;
            };
            if let Some(node) = bucket.nodes.iter_mut().find(|n| n.id == id) {
                if confirmed || node.addr == addr {
                    (node.addr, node.heard) = (addr, now);
                    if confirmed {
                        (node.reply, node.missed) = (Some(now), 0);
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
                self.count = self.count.saturating_add(1);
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
            let local_pos = self.buckets.partition_point(|e| e.first <= self.local);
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
        let depth = lower.depth + 1;
        let mut upper = Bucket {
            first: midpoint,
            depth,
            capacity: lower.capacity,
            nodes: Vec::new(),
        };
        lower.depth = depth;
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
        self.buckets.iter().flat_map(|b| &b.nodes)
    }
    pub const fn node_count(&self) -> usize {
        self.count
    }
    pub fn ready(&self, now: i64) -> bool {
        self.good_addrs(now).take(40).count() == 40
    }
    pub fn good_addrs(&self, now: i64) -> impl Iterator<Item = SocketAddr> + '_ {
        self.nodes().filter(move |n| n.good(now)).map(|n| n.addr)
    }
    pub fn closest(&self, target: NodeId, now: i64, n: usize) -> Vec<Node> {
        let mut nodes: Vec<_> = self.nodes().filter(|x| x.good(now)).copied().collect();
        if nodes.is_empty() {
            nodes = self.nodes().filter(|x| x.missed <= 2).copied().collect();
        }
        nodes.sort_unstable_by_key(|x| distance(x.id, target));
        nodes.truncate(n);
        nodes
    }
    fn nodes_mut(&mut self) -> impl Iterator<Item = &mut Node> {
        self.buckets.iter_mut().flat_map(|b| &mut b.nodes)
    }
    fn refresh_targets(&mut self, now: i64) -> Vec<SocketAddr> {
        let cutoff = now.saturating_sub(60);
        let mut nodes: Vec<_> = self.nodes_mut().filter(|x| x.refresh <= cutoff).collect();
        nodes.sort_unstable_by_key(|x| (x.refresh, x.id));
        nodes
            .into_iter()
            .take(4)
            .map(|x| {
                x.refresh = now;
                x.addr
            })
            .collect()
    }
    #[cfg(test)]
    pub fn capacities(&self) -> Vec<usize> {
        self.buckets.iter().map(|b| b.capacity).collect()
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
            .any(|n| n.addr == addr && n.reply.is_some())
    }
    pub fn can_admit(&self, id: NodeId, addr: SocketAddr, now: i64) -> bool {
        self.table(IpFamily::of(addr.ip())).can_admit(id, now)
    }
    pub fn family_ready(&self, addr: SocketAddr, now: i64) -> bool {
        self.table(IpFamily::of(addr.ip())).ready(now)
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
        for node in nodes.filter(|n| n.addr == addr) {
            node.missed = node.missed.saturating_add(1);
        }
    }
    pub fn refresh_targets(&mut self, family: IpFamily, now: i64) -> Vec<SocketAddr> {
        self.table_mut(family).refresh_targets(now)
    }
    pub fn fill_nodes(
        &self,
        enabled: KrpcWant,
        reply: &mut KrpcReply,
        target: NodeId,
        want: KrpcWant,
        src: SocketAddr,
        now: i64,
    ) {
        let default = !want.v4 && !want.v6;
        let closest = |f| {
            self.table(f)
                .closest(target, now, 8)
                .into_iter()
                .filter(|n| n.addr != src)
                .map(|n| KrpcNode {
                    id: n.id,
                    addr: compact_addr(n.addr),
                })
                .collect()
        };
        if enabled.v4 && (want.v4 || default && src.is_ipv4()) {
            reply.nodes = closest(IpFamily::V4);
        }
        if enabled.v6 && (want.v6 || default && src.is_ipv6()) {
            reply.nodes6 = closest(IpFamily::V6);
        }
    }
}
