//! Paginated DHT announces: at most `DHT_PAGE` torrents per maintenance tick.

use std::ops::Bound::{Excluded, Unbounded};

use super::SessionActor;

const DHT_PAGE: usize = 32;

impl SessionActor {
    /// Starts a new announce sweep; pages are drained by `announce_dht_page`.
    pub(in crate::session) fn announce_dht(&mut self) {
        self.refresh_global_ip();
        self.network.dht_cursor = None;
        self.network.local.dht_sweeping = true;
    }

    pub(in crate::session) fn announce_dht_page(&mut self) {
        if !self.network.local.dht_sweeping {
            return;
        }
        let (Some(dht), Some(port)) = (&self.network.discovery.dht, self.network.port) else {
            self.network.local.dht_sweeping = false;
            return;
        };
        let lower = self.network.dht_cursor.map_or(Unbounded, Excluded);
        let mut last = None;
        let mut seen = 0;
        for (&id, entry) in self
            .inbox
            .state
            .torrents
            .torrents
            .range((lower, Unbounded))
            .take(DHT_PAGE)
        {
            (last, seen) = (Some(id), seen + 1);
            if !self.accepts_handshake(entry) {
                continue;
            }
            let private = entry
                .torrent
                .metainfo
                .as_ref()
                .is_some_and(|meta| meta.is_private);
            dht.announce_torrent(entry.torrent.info_hash, port, private);
        }
        self.network.dht_cursor = last;
        self.network.local.dht_sweeping = seen == DHT_PAGE;
    }
}
