//! Activate torrents restored at boot.

use std::io;

use crate::error::EngineError;
use crate::session::cmd_torrent::cmd_torrent_set::set_bandwidth;

use crate::session::actor::SessionActor;

impl SessionActor {
    pub(in crate::session) fn activate_restored(
        &mut self,
        paused: bool,
    ) -> Result<usize, EngineError> {
        let ids = std::mem::take(&mut self.inbox.restored);
        let now = self.inbox.seams.clock.now_unix();
        for &id in &ids {
            if paused {
                let torrents = &mut self.inbox.state.torrents;
                torrents.stop(id, now, true).map_err(io::Error::other)?;
            }
            let state = &mut self.inbox.state;
            if let Some(entry) = state.torrents.torrents.get(&id) {
                set_bandwidth(&mut state.bandwidth, entry, &self.inbox.config);
                let torrent = &entry.torrent;
                if let Some(meta) = &torrent.metainfo {
                    self.network.discovery.announcer.register(
                        torrent.info_hash,
                        &meta.announce_list,
                        now,
                    );
                    if !meta.webseeds.is_empty() {
                        self.network.active_webseeds.insert(torrent.id);
                    }
                }
                self.network
                    .mse_index
                    .insert_for(torrent.id.0, torrent.info_hash);
            }
            self.prepare_layout(id);
        }
        if !ids.is_empty() {
            self.touch_view();
        }
        Ok(ids.len())
    }
}
