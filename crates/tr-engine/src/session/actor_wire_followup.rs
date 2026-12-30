//! Per-batch peer follow-ups: interest sync and refill run once per (peer, torrent), under a
//! wall-clock budget so one batch cannot stall the reactor.

use std::collections::BTreeMap;
use std::ops::Bound;
use std::time::{Duration, Instant};

use crate::error::EngineError;
use crate::peer::wire::WireOptions;
use crate::peer::{PeerConnectionId, PeerIoEvent};
use crate::session::actor::SessionActor;
use crate::torrent::TorrentId;

/// Wall time for one batch's events, and again for its follow-ups.
const BUDGET: Duration = Duration::from_millis(5);

type Key = (PeerConnectionId, TorrentId);

#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
struct Due {
    interest: bool,
    refill: bool,
}

#[derive(Debug, Default)]
pub(in crate::session::actor) struct Followups {
    due: BTreeMap<Key, Due>,
    /// Last key taken; the next one follows it so leftovers are not starved.
    last: Option<Key>,
}

impl Followups {
    pub(super) fn note(
        &mut self,
        peer: PeerConnectionId,
        torrent: TorrentId,
        interest: bool,
        refill: bool,
    ) {
        if interest || refill {
            let due = self.due.entry((peer, torrent)).or_default();
            due.interest |= interest;
            due.refill |= refill;
        }
    }

    fn take_next(&mut self) -> Option<(Key, Due)> {
        let after = self.last.map_or(Bound::Unbounded, Bound::Excluded);
        let next = self.due.range((after, Bound::Unbounded)).next();
        let key = *next.or_else(|| self.due.iter().next())?.0;
        self.last = Some(key);
        self.due.remove(&key).map(|due| (key, due))
    }
}

pub(in crate::session::actor) fn micros(since: Instant) -> u64 {
    u64::try_from(since.elapsed().as_micros()).unwrap_or(u64::MAX)
}

impl SessionActor {
    #[cfg(test)]
    pub(in crate::session::actor) fn on_peer_batch(
        &mut self,
        first: PeerIoEvent,
    ) -> Result<(), EngineError> {
        self.on_peer_batch_counted(first).map(|_| ())
    }

    pub(in crate::session::actor) fn on_peer_batch_counted(
        &mut self,
        first: PeerIoEvent,
    ) -> Result<bool, EngineError> {
        let options = self.wire_options();
        let now = self.now_utp();
        let now_unix = self.inbox.seams.clock.now_unix();
        let started = Instant::now();
        let mut next = Some(first);
        let mut after = std::mem::take(&mut self.peer_work.followups);
        let mut handled = false;
        for i in 0..32 {
            let Some(event) = next else { break };
            match self.on_peer_event(event, options, now, now_unix, &mut after) {
                Ok(did) => handled |= did,
                Err(error) => log::debug!("Peer event dropped: {error}"),
            }
            let over = started.elapsed() >= BUDGET;
            if over {
                let t = self.tel();
                t.peer_batch_budget_hits = t.peer_batch_budget_hits.saturating_add(1);
            }
            // Events left queued keep their order and are read by the next batch.
            next = (i + 1 < 32 && !over && !self.work.closing)
                .then(|| self.network.peers.try_recv().ok())
                .flatten();
        }
        self.peer_work.followups = after;
        let wire = micros(started);
        let refill_started = Instant::now();
        handled |= self.run_followups(options, now);
        let refill = micros(refill_started);
        let flush_started = Instant::now();
        self.flush_wire_disk_if_needed(false);
        let flush = micros(flush_started);
        let t = self.tel();
        t.peer_wire_us = t.peer_wire_us.saturating_add(wire);
        t.peer_refill_us = t.peer_refill_us.saturating_add(refill);
        t.peer_flush_us = t.peer_flush_us.saturating_add(flush);
        Ok(handled)
    }

    /// Runs follow-ups an earlier batch had no time for.
    pub(in crate::session::actor) fn resume_followups(&mut self) {
        if !self.peer_work.followups.due.is_empty() && !self.work.closing {
            let (options, now) = (self.wire_options(), self.now_utp());
            self.run_followups(options, now);
        }
    }

    /// Runs at least one, then stops at the budget; disconnected peers are skipped.
    fn run_followups(&mut self, options: WireOptions, now: u64) -> bool {
        let started = Instant::now();
        let mut ran = false;
        while let Some(((peer, torrent), due)) = self.peer_work.followups.take_next() {
            if self.network.book.get(peer).is_some() {
                ran = true;
                if due.interest {
                    self.sync_peer_interest(peer, torrent, options, now);
                }
                if due.refill {
                    self.refill_peer(peer, torrent, options, now);
                }
            }
            if started.elapsed() >= BUDGET {
                break;
            }
        }
        ran
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn repeated_events_coalesce_and_leftovers_are_taken_in_turn() {
        let (a, b, t) = (PeerConnectionId(1), PeerConnectionId(2), TorrentId(1));
        let mut after = Followups::default();
        for _ in 0..16 {
            after.note(a, t, true, false);
            after.note(a, t, false, true);
        }
        after.note(b, t, false, false);
        let due = Due {
            interest: true,
            refill: true,
        };
        assert_eq!(after.take_next(), Some(((a, t), due)));
        assert_eq!(after.take_next(), None);
        // A low id that comes straight back waits for the ones behind it.
        after.note(a, t, true, false);
        after.note(b, t, true, false);
        assert_eq!(after.take_next().map(|(k, _)| k.0), Some(b));
        assert_eq!(after.take_next().map(|(k, _)| k.0), Some(a));
    }
}
