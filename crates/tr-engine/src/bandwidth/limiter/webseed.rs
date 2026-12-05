use super::{BandwidthTree, Direction, TorrentKey};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct WebseedReservation {
    key: TorrentKey,
    bytes: u64,
    group: Option<usize>,
    session: bool,
    signature: [Option<u64>; 3],
    borrowed: (u64, u64, u64),
}

impl BandwidthTree {
    pub(crate) fn reserve_webseed(
        &mut self,
        key: TorrentKey,
        requested: u64,
    ) -> WebseedReservation {
        self.reserve_webseed_limited(key, requested, 0)
    }

    pub(crate) fn refund_webseed(&mut self, reservation: WebseedReservation, used: u64) {
        self.finish_webseed(reservation, used, 0);
    }

    pub(crate) fn webseed_capacity(&self, key: TorrentKey, requested: u64, burst: u64) -> u64 {
        let Some(node) = self.torrents.get(&key) else {
            return 0;
        };
        let group = node
            .config
            .honors_session_limits
            .then_some(node.group)
            .flatten()
            .and_then(|i| self.groups.get(i));
        let session = node.config.honors_session_limits
            && group.is_none_or(|g| g.honors_session_limits(Direction::Download));
        if node.config.limits.download == Some(0)
            || group.and_then(|g| g.limit(Direction::Download)) == Some(0)
            || (session && self.session.download == Some(0))
        {
            return 0;
        }
        let mut bytes = node
            .bands
            .down
            .webseed_capacity(node.config.limits.download, burst)
            .min(requested);
        if let Some(group) = group {
            bytes = bytes.min(
                group
                    .bands
                    .down
                    .webseed_capacity(group.limit(Direction::Download), burst),
            );
        }
        if session {
            bytes = bytes.min(
                self.bands
                    .down
                    .webseed_capacity(self.session.download, burst),
            );
        }
        bytes
    }

    /// Reserve a request, permitting one block of bounded debt at low rates.
    pub(crate) fn reserve_webseed_limited(
        &mut self,
        key: TorrentKey,
        requested: u64,
        burst: u64,
    ) -> WebseedReservation {
        let Some(node) = self.torrents.get(&key) else {
            return WebseedReservation::empty(key);
        };
        let group_idx = node
            .config
            .honors_session_limits
            .then_some(node.group)
            .flatten();
        let group = group_idx.and_then(|i| self.groups.get(i));
        let session = node.config.honors_session_limits
            && group.is_none_or(|g| g.honors_session_limits(Direction::Download));
        let signature = [
            node.config.limits.download,
            group.and_then(|g| g.limit(Direction::Download)),
            session.then_some(self.session.download).flatten(),
        ];
        if signature.into_iter().flatten().any(|rate| rate == 0) {
            return WebseedReservation::empty(key);
        }
        let mut bytes = node
            .bands
            .down
            .webseed_capacity(node.config.limits.download, burst)
            .min(requested);
        if let Some(g) = group {
            bytes = bytes.min(
                g.bands
                    .down
                    .webseed_capacity(g.limit(Direction::Download), burst),
            );
        }
        if session {
            bytes = bytes.min(
                self.bands
                    .down
                    .webseed_capacity(self.session.download, burst),
            );
        }
        let mut borrowed = (0, 0, 0);
        if bytes > 0 {
            if let Some(node) = self.torrents.get_mut(&key) {
                borrowed.0 = node
                    .bands
                    .down
                    .reserve_webseed(bytes, node.config.limits.download.is_some());
            }
            if let Some(group) = group_idx.and_then(|i| self.groups.get_mut(i)) {
                let limited = group.limit(Direction::Download).is_some();
                borrowed.1 = group.bands.down.reserve_webseed(bytes, limited);
            }
            if session {
                borrowed.2 = self
                    .bands
                    .down
                    .reserve_webseed(bytes, self.session.download.is_some());
            }
        }
        WebseedReservation {
            key,
            bytes,
            group: group_idx,
            session,
            signature,
            borrowed,
        }
    }

    /// Reconcile reserved payload; failures retain their attempted charge by passing all bytes.
    pub(crate) fn finish_webseed(
        &mut self,
        reservation: WebseedReservation,
        used: u64,
        now_ms: i64,
    ) {
        let used = used.min(reservation.bytes);
        let same = self.webseed_signature(reservation.key) == reservation.signature;
        let history_group = self.torrents.get(&reservation.key).and_then(|n| n.group);
        if let Some(node) = self.torrents.get_mut(&reservation.key) {
            if same {
                node.bands
                    .down
                    .refund_webseed(reservation.bytes, used, reservation.borrowed.0);
            }
            node.bands.down.raw.add(now_ms, used);
        }
        if let Some(group) = reservation.group.and_then(|i| self.groups.get_mut(i)) {
            if same {
                group
                    .bands
                    .down
                    .refund_webseed(reservation.bytes, used, reservation.borrowed.1);
            }
        }
        if let Some(group) = history_group.and_then(|i| self.groups.get_mut(i)) {
            group.bands.down.raw.add(now_ms, used);
        }
        if reservation.session && same {
            self.bands
                .down
                .refund_webseed(reservation.bytes, used, reservation.borrowed.2);
        }
        self.bands.down.raw.add(now_ms, used);
    }

    fn webseed_signature(&self, key: TorrentKey) -> [Option<u64>; 3] {
        let Some(node) = self.torrents.get(&key) else {
            return [None; 3];
        };
        let group_idx = node
            .config
            .honors_session_limits
            .then_some(node.group)
            .flatten();
        let group = group_idx.and_then(|i| self.groups.get(i));
        let session = node.config.honors_session_limits
            && group.is_none_or(|g| g.honors_session_limits(Direction::Download));
        [
            node.config.limits.download,
            group.and_then(|g| g.limit(Direction::Download)),
            session.then_some(self.session.download).flatten(),
        ]
    }
}

impl WebseedReservation {
    fn empty(key: TorrentKey) -> Self {
        Self {
            key,
            bytes: 0,
            group: None,
            session: false,
            signature: [None; 3],
            borrowed: (0, 0, 0),
        }
    }

    pub(crate) fn bytes(self) -> u64 {
        self.bytes
    }
}

#[cfg(test)]
#[path = "webseed_tests.rs"]
mod tests;
