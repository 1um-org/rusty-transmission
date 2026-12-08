//! Per-address strike counting with temporary bans.

use std::collections::BTreeMap;
use std::net::IpAddr;

use crate::stats::telemetry::Telemetry;

const BAN_THRESHOLD: u32 = 3;
const BAN_SECONDS: i64 = 3600;
const STALE_SECONDS: i64 = 86_400;
const MAX_ENTRIES: usize = 8192;
const PRUNE_INTERVAL_SECONDS: i64 = 60;

#[derive(Default)]
pub(super) struct PeerStrikes {
    /// address -> (strikes, last strike at, banned until)
    entries: BTreeMap<IpAddr, (u32, i64, i64)>,
    last_prune: Option<i64>,
    /// Counters since the last drain.
    issued: u64,
    map_full_drops: u64,
    banned: u64,
}

impl PeerStrikes {
    /// Records a strike; returns whether the address is now banned.
    pub(super) fn record_strike(&mut self, ip: IpAddr, now: i64) -> bool {
        if self.entries.len() >= MAX_ENTRIES && !self.entries.contains_key(&ip) {
            let oldest = self
                .entries
                .iter()
                .min_by_key(|&(_, &(_, last, _))| last)
                .map(|(&k, _)| k);
            if let Some(k) = oldest {
                self.entries.remove(&k);
                self.map_full_drops = self.map_full_drops.saturating_add(1);
            }
        }
        let entry = self.entries.entry(ip).or_insert((0, now, 0));
        entry.0 = entry.0.saturating_add(1);
        let newly_banned = entry.0 >= BAN_THRESHOLD && entry.2 <= now;
        entry.1 = now;
        if entry.0 >= BAN_THRESHOLD {
            entry.2 = now.saturating_add(BAN_SECONDS);
            entry.0 = 0;
        }
        let banned = entry.2 > now;
        self.issued = self.issued.saturating_add(1);
        self.banned = self.banned.saturating_add(u64::from(newly_banned));
        banned
    }

    pub(crate) fn drain_telemetry(&mut self, out: &mut Telemetry) {
        let s = &mut out.swarm;
        s.strikes_issued = s.strikes_issued.saturating_add(self.issued);
        s.strikes_map_full_drops = s.strikes_map_full_drops.saturating_add(self.map_full_drops);
        s.peers_banned = s.peers_banned.saturating_add(self.banned);
        (self.issued, self.map_full_drops, self.banned) = (0, 0, 0);
    }

    pub(super) fn is_banned(&self, ip: IpAddr, now: i64) -> bool {
        self.entries
            .get(&ip)
            .is_some_and(|&(_, _, until)| until > now)
    }

    /// Drops expired bans and stale strike counts; runs at most once per minute.
    pub(super) fn prune(&mut self, now: i64) {
        if self
            .last_prune
            .is_some_and(|t| now.saturating_sub(t) < PRUNE_INTERVAL_SECONDS && now >= t)
        {
            return;
        }
        self.last_prune = Some(now);
        self.entries.retain(|_, &mut (_, last, until)| {
            until > now || now.saturating_sub(last) < STALE_SECONDS
        });
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::net::Ipv4Addr;

    fn ip(n: u32) -> IpAddr {
        IpAddr::V4(Ipv4Addr::from(n))
    }

    #[test]
    fn caps_entries_evicting_oldest() {
        let mut s = PeerStrikes::default();
        for n in 0..MAX_ENTRIES as u32 + 10 {
            s.record_strike(ip(n), i64::from(n));
        }
        assert_eq!(s.entries.len(), MAX_ENTRIES);
        assert!(!s.entries.contains_key(&ip(0)));
        assert!(s.entries.contains_key(&ip(MAX_ENTRIES as u32 + 9)));
    }

    #[test]
    fn prune_is_rate_gated() {
        let mut s = PeerStrikes::default();
        s.record_strike(ip(1), 0);
        s.prune(STALE_SECONDS + 100);
        assert!(s.entries.is_empty());
        s.record_strike(ip(2), 0);
        s.prune(STALE_SECONDS + 130);
        assert_eq!(s.entries.len(), 1);
        s.prune(STALE_SECONDS + 160);
        assert!(s.entries.is_empty());
    }

    #[test]
    fn strikes_and_bans_drain() {
        let mut s = PeerStrikes::default();
        for _ in 0..BAN_THRESHOLD {
            s.record_strike(ip(1), 10);
        }
        s.record_strike(ip(2), 10);
        let mut t = Telemetry::default();
        s.drain_telemetry(&mut t);
        assert_eq!(t.swarm.strikes_issued, u64::from(BAN_THRESHOLD) + 1);
        assert_eq!(
            (t.swarm.peers_banned, t.swarm.strikes_map_full_drops),
            (1, 0)
        );
        for n in 0..MAX_ENTRIES as u32 + 1 {
            s.record_strike(ip(100 + n), 20 + i64::from(n));
        }
        s.drain_telemetry(&mut t);
        assert_eq!(t.swarm.strikes_map_full_drops, 3);
        s.drain_telemetry(&mut t);
        assert_eq!(t.swarm.peers_banned, 1);
    }
}
