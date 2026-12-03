//! Per-address strike counting with temporary bans.

use std::collections::BTreeMap;
use std::net::IpAddr;

const BAN_THRESHOLD: u32 = 3;
const BAN_SECONDS: i64 = 3600;
const STALE_SECONDS: i64 = 86_400;

#[derive(Default)]
pub(super) struct PeerStrikes {
    /// address -> (strikes, last strike at, banned until)
    entries: BTreeMap<IpAddr, (u32, i64, i64)>,
}

impl PeerStrikes {
    /// Records a strike; returns whether the address is now banned.
    pub(super) fn record_strike(&mut self, ip: IpAddr, now: i64) -> bool {
        let entry = self.entries.entry(ip).or_insert((0, now, 0));
        entry.0 = entry.0.saturating_add(1);
        entry.1 = now;
        if entry.0 >= BAN_THRESHOLD {
            entry.2 = now.saturating_add(BAN_SECONDS);
            entry.0 = 0;
        }
        entry.2 > now
    }

    pub(super) fn is_banned(&self, ip: IpAddr, now: i64) -> bool {
        self.entries
            .get(&ip)
            .is_some_and(|&(_, _, until)| until > now)
    }

    /// Drops expired bans and strike counts that have gone stale.
    pub(super) fn prune(&mut self, now: i64) {
        self.entries.retain(|_, &mut (_, last, until)| {
            until > now || now.saturating_sub(last) < STALE_SECONDS
        });
    }
}
