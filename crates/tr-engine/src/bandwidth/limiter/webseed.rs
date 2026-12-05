use super::{BandwidthTree, Direction, TorrentKey};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct WebseedReservation {
    key: TorrentKey,
    bytes: u64,
    signature: [Option<u64>; 3],
}

impl BandwidthTree {
    pub(crate) fn reserve_webseed(
        &mut self,
        key: TorrentKey,
        requested: u64,
    ) -> WebseedReservation {
        let signature = self.webseed_signature(key);
        let Some(node) = self.torrents.get(&key) else {
            return WebseedReservation { key, bytes: 0, signature };
        };
        let mut bytes = requested;
        bytes = node.bands.down.clamp(bytes);
        if let Some(group) = node.group.and_then(|i| self.groups.get(i)) {
            bytes = group.bands.down.clamp(bytes);
        }
        bytes = self.bands.down.clamp(bytes);
        if bytes > 0 {
            if let Some(node) = self.torrents.get_mut(&key) {
                node.bands.down.reserve(bytes);
                if let Some(group) = node.group.and_then(|i| self.groups.get_mut(i)) {
                    group.bands.down.reserve(bytes);
                }
            }
            self.bands.down.reserve(bytes);
        }
        WebseedReservation { key, bytes, signature }
    }

    pub(crate) fn refund_webseed(&mut self, reservation: WebseedReservation, used: u64) {
        if used >= reservation.bytes
            || self.webseed_signature(reservation.key) != reservation.signature
        {
            return;
        }
        let refund = reservation.bytes - used;
        if let Some(node) = self.torrents.get_mut(&reservation.key) {
            node.bands.down.left = node.bands.down.left.map(|left| left.saturating_add(refund));
            if let Some(group) = node.group.and_then(|i| self.groups.get_mut(i)) {
                group.bands.down.left = group.bands.down.left.map(|left| {
                    left.saturating_add(refund)
                });
            }
        }
        self.bands.down.left = self.bands.down.left.map(|left| left.saturating_add(refund));
    }

    fn webseed_signature(&self, key: TorrentKey) -> [Option<u64>; 3] {
        let Some(node) = self.torrents.get(&key) else {
            return [None; 3];
        };
        [
            node.config.limits.download,
            node.group
                .and_then(|i| self.groups.get(i))
                .and_then(|g| g.limit(Direction::Download)),
            self.session.download,
        ]
    }
}
