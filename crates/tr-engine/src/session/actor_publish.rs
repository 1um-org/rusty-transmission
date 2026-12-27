//! Engine-event publication.

use super::{EngineEvent, SessionActor};

impl SessionActor {
    pub(in crate::session::actor) fn publish(&mut self, event: EngineEvent) {
        let now = self.inbox.seams.clock.now_unix();
        self.removed
            .prune(now.saturating_sub(crate::view::RECENTLY_ACTIVE_SECONDS));
        if let EngineEvent::TorrentRemoved(id) = event {
            self.removed.push(id, now);
            let tid = crate::torrent::TorrentId(id.into());
            self.network.layout_queue.remove(tid);
            self.network.local.layout_pending.remove(&tid);
            for peer in self.network.manager.remove_torrent(tid) {
                self.disconnect_with(
                    peer,
                    crate::stats::telemetry::DisconnectReason::StopOrShutdown,
                );
            }
        }
        let _ = self.inbox.events.send(event);
    }
}
