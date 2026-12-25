//! Per-batch peer follow-ups: interest sync and refill run once per (peer, torrent).

use std::collections::BTreeMap;

use crate::error::EngineError;
use crate::peer::wire::WireOptions;
use crate::peer::{PeerConnectionId, PeerIoEvent};
use crate::session::actor::SessionActor;
use crate::torrent::TorrentId;

#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
struct Due {
    interest: bool,
    refill: bool,
}

#[derive(Debug, Default)]
pub(super) struct Followups(BTreeMap<(PeerConnectionId, TorrentId), Due>);

impl Followups {
    pub(super) fn note(
        &mut self,
        peer: PeerConnectionId,
        torrent: TorrentId,
        interest: bool,
        refill: bool,
    ) {
        if interest || refill {
            let due = self.0.entry((peer, torrent)).or_default();
            due.interest |= interest;
            due.refill |= refill;
        }
    }
}

impl SessionActor {
    pub(in crate::session::actor) fn on_peer_batch(
        &mut self,
        first: PeerIoEvent,
    ) -> Result<(), EngineError> {
        let options = self.wire_options();
        let now = i64::try_from(self.now_utp()).unwrap_or(i64::MAX);
        let now_unix = self.inbox.seams.clock.now_unix();
        let mut next = Some(first);
        let mut after = Followups::default();
        for i in 0..32 {
            let Some(event) = next else { break };
            if let Err(error) = self.on_peer_event(event, options, now, now_unix, &mut after) {
                log::debug!("Peer event dropped: {error}");
            }
            next = (i + 1 < 32 && !self.work.closing)
                .then(|| self.network.peers.try_recv().ok())
                .flatten();
        }
        self.run_followups(after, options, now.max(0) as u64);
        self.flush_wire_disk_if_needed(false);
        Ok(())
    }

    /// Peers disconnected later in the batch are skipped.
    fn run_followups(&mut self, after: Followups, options: WireOptions, now: u64) {
        for ((peer, torrent), due) in after.0 {
            if self.network.book.get(peer).is_none() {
                continue;
            }
            if due.interest {
                self.sync_peer_interest(peer, torrent, options, now);
            }
            if due.refill {
                self.refill_peer(peer, torrent, options, now);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn repeated_events_coalesce_per_peer_and_torrent() {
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
        assert_eq!(after.0.into_iter().collect::<Vec<_>>(), [((a, t), due)]);
    }
}
