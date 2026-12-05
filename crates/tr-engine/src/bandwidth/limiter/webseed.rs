use tr_codec::crypto::Xoshiro256;

use super::{Band, BandwidthScope, BandwidthTree, Direction, Rates, TorrentKey};

pub(super) fn cap_share(share: u64, left: Option<u64>, weight: u64, total: u64) -> u64 {
    left.filter(|_| total > 0).map_or(share, |l| {
        share.min(((u128::from(l) * u128::from(weight)) / u128::from(total)) as u64)
    })
}

pub(super) fn shuffle<T>(items: &mut [T], rng: &mut Xoshiro256) {
    for len in (2..=items.len()).rev() {
        let swap_with = (rng.next_u64() % len as u64) as usize;
        items.swap(swap_with, len - 1);
    }
}

impl Band {
    fn webseed_capacity(&self, limit: Option<u64>, burst: u64) -> u64 {
        limit.map_or(u64::MAX, |_| {
            self.left
                .unwrap_or(0)
                .saturating_add(burst.saturating_sub(self.webseed_debt))
        })
    }

    fn reserve_webseed(&mut self, bytes: u64, limited: bool) -> u64 {
        if !limited {
            return 0;
        }
        let left = self.left.get_or_insert(0);
        let borrowed = bytes.saturating_sub(*left);
        self.webseed_debt = self.webseed_debt.saturating_add(borrowed);
        *left = left.saturating_sub(bytes);
        borrowed
    }

    fn refund_webseed(&mut self, reserved: u64, used: u64, borrowed: u64, limit: Option<u64>) {
        let Some(rate) = limit else {
            self.left = None;
            self.webseed_debt = 0;
            return;
        };
        let refund = reserved.saturating_sub(used);
        let repay = refund.min(borrowed).min(self.webseed_debt);
        self.webseed_debt = self.webseed_debt.saturating_sub(repay);
        let left = self.left.get_or_insert(0);
        let cap = rate.saturating_mul(crate::bandwidth::BANDWIDTH_PERIOD_MS) / 1000;
        *left = left.saturating_add(refund.saturating_sub(repay)).min(cap);
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct WebseedReservation {
    key: TorrentKey,
    pub(crate) bytes: u64,
    group_name: Option<String>,
    group_scope: bool,
    torrent_scope: bool,
    session_scope: bool,
    borrowed: (u64, u64, u64),
}

impl BandwidthTree {
    pub fn rates(&self, scope: BandwidthScope<'_>, dir: Direction, now_ms: i64) -> Option<Rates> {
        let bands = match scope {
            BandwidthScope::Session => &self.bands,
            BandwidthScope::Group(name) => &self.group(name)?.bands,
            BandwidthScope::Torrent(key) => &self.torrents.get(&key)?.bands,
            BandwidthScope::Peer(key) => &self.peers.get(&key)?.bands,
        };
        Some(bands.get(dir).rates(now_ms))
    }

    #[cfg(test)]
    pub(crate) fn reserve_webseed(
        &mut self,
        key: TorrentKey,
        requested: u64,
    ) -> WebseedReservation {
        self.reserve_webseed_limited(key, requested, 0)
    }

    #[cfg(test)]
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
        let group_name = node
            .group
            .and_then(|i| self.groups.get(i))
            .map(|g| g.name().to_owned());
        let group_limit = group.and_then(|g| g.limit(Direction::Download));
        let torrent_limit = node.config.limits.download;
        let torrent_scope = torrent_limit.is_some();
        let group_scope = group_limit.is_some();
        if [
            node.config.limits.download,
            group_limit,
            session.then_some(self.session.download).flatten(),
        ]
        .into_iter()
        .flatten()
        .any(|rate| rate == 0)
        {
            return WebseedReservation::empty(key);
        }
        let mut bytes = node
            .bands
            .down
            .webseed_capacity(torrent_limit, burst)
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
                borrowed.0 = node.bands.down.reserve_webseed(bytes, torrent_scope);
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
            group_name,
            group_scope,
            torrent_scope,
            session_scope: session && self.session.download.is_some(),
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
        if let Some(node) = self.torrents.get_mut(&reservation.key) {
            if reservation.torrent_scope {
                node.bands.down.refund_webseed(
                    reservation.bytes,
                    used,
                    reservation.borrowed.0,
                    node.config.limits.download,
                );
            }
            node.bands.down.raw.add(now_ms, used);
        }
        if let Some(group) = reservation
            .group_name
            .as_deref()
            .and_then(|name| self.groups.iter_mut().find(|g| g.name() == name))
        {
            if reservation.group_scope {
                group.bands.down.refund_webseed(
                    reservation.bytes,
                    used,
                    reservation.borrowed.1,
                    group.limit(Direction::Download),
                );
            }
            group.bands.down.raw.add(now_ms, used);
        }
        if reservation.session_scope {
            self.bands.down.refund_webseed(
                reservation.bytes,
                used,
                reservation.borrowed.2,
                self.session.download,
            );
        }
        self.bands.down.raw.add(now_ms, used);
    }
}

impl WebseedReservation {
    fn empty(key: TorrentKey) -> Self {
        Self {
            key,
            bytes: 0,
            group_name: None,
            group_scope: false,
            torrent_scope: false,
            session_scope: false,
            borrowed: (0, 0, 0),
        }
    }

    pub(crate) fn bytes(&self) -> u64 {
        self.bytes
    }
}

#[cfg(test)]
#[path = "webseed_tests.rs"]
mod tests;
