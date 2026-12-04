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
            }
            self.prepare_layout(id);
        }
        if !ids.is_empty() {
            self.register_torrents();
            self.touch_view();
        }
        Ok(ids.len())
    }
}
