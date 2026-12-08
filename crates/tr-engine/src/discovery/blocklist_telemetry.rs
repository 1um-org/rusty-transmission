//! Blocklist counters. `Blocklist::is_blocked` stays `&self` and counter-free; callers that hold
//! the list mutably bump hits through `note_hit`.

use std::fmt;

use super::blocklist::Blocklist;
use crate::stats::telemetry::Telemetry;

#[derive(Default, Clone)]
pub struct BlocklistCounters {
    hits: u64,
    reload_ok: u64,
    reload_err: u64,
}

impl fmt::Debug for BlocklistCounters {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("BlocklistCounters")
    }
}

impl Blocklist {
    pub fn rule_count(&self) -> usize {
        self.ranges().len()
    }

    pub fn note_hit(&mut self) {
        self.counters.hits = self.counters.hits.saturating_add(1);
    }

    pub fn note_reload(&mut self, ok: bool) {
        let slot = if ok {
            &mut self.counters.reload_ok
        } else {
            &mut self.counters.reload_err
        };
        *slot = slot.saturating_add(1);
    }

    /// Moves the outgoing snapshot's pending counters onto this freshly loaded one.
    pub fn inherit_counters(&mut self, prior: &mut Self) {
        self.counters = std::mem::take(&mut prior.counters);
    }

    pub fn drain_telemetry(&mut self, out: &mut Telemetry) {
        let d = &mut out.discovery;
        let c = std::mem::take(&mut self.counters);
        d.blocklist_rules = u64::try_from(self.rule_count()).unwrap_or(u64::MAX);
        d.blocklist_hits = d.blocklist_hits.saturating_add(c.hits);
        d.blocklist_reload_ok = d.blocklist_reload_ok.saturating_add(c.reload_ok);
        d.blocklist_reload_err = d.blocklist_reload_err.saturating_add(c.reload_err);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn counts_reloads_hits_and_rules_across_snapshots() {
        let mut old = Blocklist::new(true);
        old.note_hit();
        old.note_reload(false);
        let mut fresh = Blocklist::default();
        assert!(fresh.reload(b"bad:1.2.3.0-1.2.3.255\n").is_ok());
        fresh.inherit_counters(&mut old);
        fresh.note_reload(true);
        let mut t = Telemetry::default();
        fresh.drain_telemetry(&mut t);
        let d = &t.discovery;
        assert_eq!((d.blocklist_rules, d.blocklist_hits), (1, 1));
        assert_eq!((d.blocklist_reload_ok, d.blocklist_reload_err), (1, 1));
        old.drain_telemetry(&mut t);
        assert_eq!(t.discovery.blocklist_hits, 1);
        assert!(!format!("{old:?}").is_empty());
    }
}
