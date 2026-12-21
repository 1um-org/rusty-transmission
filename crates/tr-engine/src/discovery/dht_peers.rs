#![forbid(unsafe_code)]

//! DHT announced peer storage (4,096 global cap) and inbound/maintenance rate limiters.

use std::collections::{BTreeMap, HashMap};
use std::net::SocketAddr;

use tr_codec::InfoHash;

use crate::net::IpFamily;

const PEER_TTL: i64 = 32 * 60;
pub(super) const MAX_STORED_PEERS: usize = 4_096;
const MAX_PEERS_PER_HASH: usize = 512;
pub(super) const RECENT_PROBE_TTL: i64 = 10 * 60;
pub(super) const MAX_RECENT_PROBES: usize = 2_048;
const BOOTSTRAP_QPS: i64 = 20;
const BOOTSTRAP_BURST: i64 = 80;
const STEADY_QPS: i64 = 4;
const STEADY_BURST: i64 = 8;

#[derive(Default)]
pub(super) struct PeerStorage {
    entries: BTreeMap<InfoHash, BTreeMap<SocketAddr, i64>>,
    total: usize,
}

impl PeerStorage {
    pub const fn len(&self) -> usize {
        self.total
    }

    pub fn remove(&mut self, hash: InfoHash) {
        if let Some(removed) = self.entries.remove(&hash) {
            self.total = self.total.saturating_sub(removed.len());
        }
    }

    pub fn expire(&mut self, now: i64) {
        let mut count = 0usize;
        self.entries.retain(|_, peers| {
            peers.retain(|_, expires| *expires > now);
            count = count.saturating_add(peers.len());
            !peers.is_empty()
        });
        self.total = count;
    }

    pub fn insert(&mut self, hash: InfoHash, addr: SocketAddr, now: i64) {
        let deadline = now.saturating_add(PEER_TTL);
        if let Some(exp) = self.entries.get_mut(&hash).and_then(|p| p.get_mut(&addr)) {
            *exp = deadline;
            return;
        }
        if self
            .entries
            .get(&hash)
            .is_some_and(|p| p.len() >= MAX_PEERS_PER_HASH)
            && let Some(peers) = self.entries.get_mut(&hash)
            && let Some(old) = peers.iter().min_by_key(|(_, e)| **e).map(|(&a, _)| a)
        {
            peers.remove(&old);
            self.total = self.total.saturating_sub(1);
        }
        if self.total >= MAX_STORED_PEERS {
            self.expire(now);
        }
        if self.total >= MAX_STORED_PEERS {
            let oldest = self
                .entries
                .iter()
                .flat_map(|(&h, p)| p.iter().map(move |(&a, &e)| (e, h, a)))
                .min_by_key(|(e, _, _)| *e);
            if let Some((_, oh, oa)) = oldest {
                let empty = self.entries.get_mut(&oh).is_some_and(|p| {
                    if p.remove(&oa).is_some() {
                        self.total = self.total.saturating_sub(1);
                    }
                    p.is_empty()
                });
                if empty {
                    self.entries.remove(&oh);
                }
            }
        }
        if self.total < MAX_STORED_PEERS {
            self.entries.entry(hash).or_default().insert(addr, deadline);
            self.total = self.total.saturating_add(1);
        }
    }

    pub fn get(
        &self,
        hash: InfoHash,
        family: IpFamily,
        now: i64,
    ) -> impl Iterator<Item = SocketAddr> + '_ {
        self.entries
            .get(&hash)
            .into_iter()
            .flat_map(|peers| peers.iter())
            .filter_map(move |(&addr, &expires)| {
                (expires > now && IpFamily::of(addr.ip()) == family).then_some(addr)
            })
    }
}

pub(super) struct RateLimit {
    tokens: i64,
    last_refill: i64,
}

impl RateLimit {
    pub fn new(now: i64) -> Self {
        Self {
            tokens: 400,
            last_refill: now,
        }
    }

    pub fn take(&mut self, now: i64) -> bool {
        if self.tokens == 0 {
            self.tokens = now
                .saturating_sub(self.last_refill)
                .saturating_mul(100)
                .clamp(0, 400);
            self.last_refill = now;
        }
        if self.tokens == 0 {
            return false;
        }
        self.tokens -= 1;
        true
    }
}

struct MaintBudget {
    tokens: i64,
    last_sec: i64,
}

impl MaintBudget {
    const fn new(now: i64) -> Self {
        Self {
            tokens: BOOTSTRAP_BURST,
            last_sec: now,
        }
    }

    fn take(&mut self, ready: bool, now: i64) -> bool {
        let (rate, burst) = if ready {
            (STEADY_QPS, STEADY_BURST)
        } else {
            (BOOTSTRAP_QPS, BOOTSTRAP_BURST)
        };
        let elapsed = now.saturating_sub(self.last_sec);
        if elapsed > 0 {
            self.tokens = self.tokens.saturating_add(elapsed.saturating_mul(rate));
            self.last_sec = now;
        } else if now < self.last_sec {
            self.last_sec = now;
        }
        self.tokens = self.tokens.min(burst);
        if self.tokens <= 0 {
            return false;
        }
        self.tokens -= 1;
        true
    }
}

pub(super) struct MaintState {
    v4: MaintBudget,
    v6: MaintBudget,
    recent_probes: HashMap<SocketAddr, i64>,
}

impl MaintState {
    pub fn new(now: i64) -> Self {
        Self {
            v4: MaintBudget::new(now),
            v6: MaintBudget::new(now),
            recent_probes: HashMap::new(),
        }
    }

    pub fn take_budget(&mut self, addr: SocketAddr, ready: bool, now: i64) -> bool {
        match IpFamily::of(addr.ip()) {
            IpFamily::V4 => self.v4.take(ready, now),
            IpFamily::V6 => self.v6.take(ready, now),
        }
    }

    pub fn admit_probe(&mut self, addr: SocketAddr, now: i64, force_seed: bool) -> bool {
        let deadline = now.saturating_add(RECENT_PROBE_TTL);
        if !force_seed
            && self
                .recent_probes
                .get(&addr)
                .is_some_and(|&exp| exp > now && exp <= deadline)
        {
            return false;
        }
        if !self.recent_probes.contains_key(&addr) && self.recent_probes.len() >= MAX_RECENT_PROBES
        {
            self.expire(now);
            if self.recent_probes.len() >= MAX_RECENT_PROBES
                && let Some(old) = self
                    .recent_probes
                    .iter()
                    .min_by_key(|(_, e)| **e)
                    .map(|(&a, _)| a)
            {
                self.recent_probes.remove(&old);
            }
        }
        self.recent_probes.insert(addr, deadline);
        true
    }

    pub fn expire(&mut self, now: i64) {
        self.recent_probes.retain(|_, exp| *exp > now);
    }
}

#[cfg(test)]
mod tests {
    use std::net::{Ipv4Addr, Ipv6Addr, SocketAddr};

    use tr_codec::InfoHash;

    use super::{MAX_STORED_PEERS, MaintState, PEER_TTL, PeerStorage, RECENT_PROBE_TTL};
    use crate::net::IpFamily;

    #[test]
    fn peer_storage_global_cap_and_independent_v4_v6_budgets() {
        let mut store = PeerStorage::default();
        for n in 0..5_000u32 {
            let [a, b, c, d] = n.to_be_bytes();
            let mut h = [0u8; 20];
            let [h0, h1, h2, h3, ..] = &mut h;
            (*h0, *h1, *h2, *h3) = (a, b, c, d);
            let port = 1024 + u16::try_from(n % 40_000).unwrap_or(0);
            store.insert(
                InfoHash::from_bytes(h),
                SocketAddr::from((Ipv4Addr::new(10, b, c, d), port)),
                1_000 + i64::from(n / 10),
            );
            assert!(store.len() <= MAX_STORED_PEERS);
        }
        assert_eq!(store.len(), MAX_STORED_PEERS);
        let [a, b, c, d] = 4_999u32.to_be_bytes();
        let mut last = [0u8; 20];
        let [h0, h1, h2, h3, ..] = &mut last;
        (*h0, *h1, *h2, *h3) = (a, b, c, d);
        let h_last = InfoHash::from_bytes(last);
        assert_eq!(store.get(h_last, IpFamily::V4, 1_500).count(), 1);
        store.expire(1_500 + PEER_TTL);
        assert_eq!(store.len(), 0);

        let mut maint = MaintState::new(1_000);
        let (v4, v6) = (
            SocketAddr::from((Ipv4Addr::LOCALHOST, 6881)),
            SocketAddr::from((Ipv6Addr::LOCALHOST, 6881)),
        );
        assert!(
            maint.admit_probe(v4, 1_000, false)
                && !maint.admit_probe(v4, 1_000 + RECENT_PROBE_TTL - 1, false)
        );
        assert!(maint.admit_probe(v4, 1_000 + RECENT_PROBE_TTL + 1, false));
        // Exhausting V4 steady budget (burst 8, refill 4/s) leaves V6 bootstrap budget (80) untouched.
        assert_eq!(
            (0..20)
                .filter(|_| maint.take_budget(v4, true, 1_000))
                .count(),
            8
        );
        assert_eq!(
            (0..20)
                .filter(|_| maint.take_budget(v4, true, 1_001))
                .count(),
            4
        );
        assert_eq!(
            (0..90)
                .filter(|_| maint.take_budget(v6, false, 1_000))
                .count(),
            80
        );
        assert_eq!(
            (0..30)
                .filter(|_| maint.take_budget(v6, false, 1_001))
                .count(),
            20
        );
    }
}
