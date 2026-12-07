use super::band::Band;
use super::{BandwidthScope, BandwidthTree, Direction, Rates, TorrentKey};

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct WebseedReservation {
    key: TorrentKey,
    pub(crate) bytes: u64,
    allowance: u64,
    epoch: u64,
    group_name: Option<String>,
    group_scope: bool,
    torrent_scope: bool,
    session_scope: bool,
    borrowed: (u64, u64, u64),
}

impl BandwidthTree {
    pub fn set_torrent_webseed(&mut self, key: TorrentKey, active: bool) {
        if let Some(node) = self.torrents.get_mut(&key) {
            node.webseed = active;
        }
    }

    pub fn has_webseed_torrents(&self) -> bool {
        self.torrents.values().any(|t| t.webseed)
    }

    pub(crate) fn sync_webseeds(&mut self, mut is_active: impl FnMut(TorrentKey) -> bool) {
        for (&key, node) in &mut self.torrents {
            node.webseed = is_active(key);
        }
    }

    pub(crate) fn has_active_limit(&self, dir: Direction) -> bool {
        self.bands.get(dir).has_limit_or_debt(self.session.get(dir))
            || self
                .groups
                .iter()
                .any(|g| g.bands.get(dir).has_limit_or_debt(g.limit(dir)))
            || self.torrents.values().any(|t| {
                t.bands.get(dir).has_limit_or_debt(t.config.limits.get(dir))
                    || (dir == Direction::Download && t.webseed_allowance > 0)
            })
            || self
                .peers
                .values()
                .any(|p| p.bands.get(dir).has_limit_or_debt(p.config.limits.get(dir)))
    }

    pub fn has_any_active_limit(&self) -> bool {
        self.has_active_limit(Direction::Download) || self.has_active_limit(Direction::Upload)
    }

    pub(super) fn unlimited_grants(&self) -> Vec<super::PeerGrant> {
        let mut grants: Vec<_> = self
            .peers
            .iter()
            .filter_map(|(&peer, node)| {
                let priority = node
                    .config
                    .priority
                    .min(self.torrents.get(&node.torrent)?.priority);
                Some(super::PeerGrant {
                    peer,
                    priority,
                    round: priority,
                    bytes: u64::MAX,
                })
            })
            .collect();
        grants.sort_by_key(|a| std::cmp::Reverse(a.round));
        grants
    }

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

    fn webseed_scope(
        &self,
        key: TorrentKey,
        requested: u64,
        burst: u64,
    ) -> Option<(u64, Option<usize>, [bool; 3])> {
        let node = self.torrents.get(&key)?;
        let group_idx = node
            .config
            .honors_session_limits
            .then_some(node.group)
            .flatten();
        let group = group_idx.and_then(|i| self.groups.get(i));
        let session = node.config.honors_session_limits
            && group.is_none_or(|g| g.honors_session_limits(Direction::Download));
        let (t_lim, g_lim, s_lim) = (
            node.config.limits.download,
            group.and_then(|g| g.limit(Direction::Download)),
            session.then_some(self.session.download).flatten(),
        );
        if [t_lim, g_lim, s_lim].into_iter().flatten().any(|r| r == 0) {
            return None;
        }
        let (mut avail, mut max_debt, mut limited) = (u64::MAX, 0u64, false);
        let mut check = |band: &Band, lim: Option<u64>| {
            if lim.is_some() {
                limited = true;
                avail = avail.min(
                    band.left
                        .unwrap_or(0)
                        .saturating_add(node.webseed_allowance),
                );
                max_debt = max_debt.max(band.webseed_debt);
            }
        };
        check(&node.bands.down, t_lim);
        if let Some(g) = group {
            check(&g.bands.down, g_lim);
        }
        if session {
            check(&self.bands.down, s_lim);
        }
        let bytes = if limited {
            avail.max(burst.saturating_sub(max_debt)).min(requested)
        } else {
            requested
        };
        Some((
            bytes,
            group_idx,
            [t_lim.is_some(), g_lim.is_some(), s_lim.is_some()],
        ))
    }

    pub(crate) fn webseed_capacity(&self, key: TorrentKey, requested: u64, burst: u64) -> u64 {
        self.webseed_scope(key, requested, burst)
            .map_or(0, |(b, _, _)| b)
    }

    /// Reserve a request, permitting one block of bounded debt at low rates.
    pub(crate) fn reserve_webseed_limited(
        &mut self,
        key: TorrentKey,
        requested: u64,
        burst: u64,
    ) -> WebseedReservation {
        let Some((bytes, group_idx, scopes)) = self.webseed_scope(key, requested, burst) else {
            return WebseedReservation {
                key,
                bytes: 0,
                allowance: 0,
                epoch: 0,
                group_name: None,
                group_scope: false,
                torrent_scope: false,
                session_scope: false,
                borrowed: (0, 0, 0),
            };
        };
        let group_name = self
            .torrents
            .get(&key)
            .and_then(|n| n.group)
            .and_then(|i| self.groups.get(i))
            .map(|g| g.name().to_owned());
        let (mut borrowed, mut allowance, mut epoch) = ((0, 0, 0), 0, 0);
        if bytes > 0 {
            let from_bands = self.torrents.get_mut(&key).map_or(0, |node| {
                allowance = bytes.min(node.webseed_allowance);
                node.webseed_allowance -= allowance;
                epoch = node.webseed_epoch;
                let rest = bytes - allowance;
                borrowed.0 = node.bands.down.reserve_webseed(rest, scopes[0]);
                rest
            });
            if let Some(group) = group_idx.and_then(|i| self.groups.get_mut(i)) {
                borrowed.1 = group.bands.down.reserve_webseed(from_bands, scopes[1]);
            }
            if scopes[2] {
                borrowed.2 = self.bands.down.reserve_webseed(from_bands, true);
            }
        }
        WebseedReservation {
            key,
            bytes,
            allowance,
            epoch,
            group_name,
            torrent_scope: scopes[0],
            group_scope: scopes[1],
            session_scope: scopes[2],
            borrowed,
        }
    }

    /// Reconcile reserved payload; failures retain their attempted charge by passing all bytes.
    pub(crate) fn finish_webseed(&mut self, r: WebseedReservation, used: u64, now_ms: i64) {
        let used = used.min(r.bytes);
        let used_allow = used.min(r.allowance);
        let (from_bands, used_bands) = (r.bytes - r.allowance, used - used_allow);
        if let Some(node) = self.torrents.get_mut(&r.key) {
            if node.webseed_epoch == r.epoch {
                node.webseed_allowance = node
                    .webseed_allowance
                    .saturating_add(r.allowance - used_allow);
            }
            if r.torrent_scope {
                node.bands.down.refund_webseed(
                    from_bands,
                    used_bands,
                    r.borrowed.0,
                    node.config.limits.download,
                );
            }
            node.bands.down.raw.add(now_ms, used);
        }
        if let Some(group) = r
            .group_name
            .as_deref()
            .and_then(|name| self.groups.iter_mut().find(|g| g.name() == name))
        {
            if r.group_scope {
                group.bands.down.refund_webseed(
                    from_bands,
                    used_bands,
                    r.borrowed.1,
                    group.limit(Direction::Download),
                );
            }
            group.bands.down.raw.add(now_ms, used);
        }
        if r.session_scope {
            self.bands.down.refund_webseed(
                from_bands,
                used_bands,
                r.borrowed.2,
                self.session.download,
            );
        }
        self.bands.down.raw.add(now_ms, used);
    }

    /// Record accepted webseed payload bytes in piece-rate history across ancestors.
    pub(crate) fn record_webseed_piece(&mut self, key: TorrentKey, bytes: u64, now_ms: i64) {
        if bytes == 0 {
            return;
        }
        if let Some(node) = self.torrents.get_mut(&key) {
            node.bands.down.piece.add(now_ms, bytes);
            if let Some(group) = node.group.and_then(|index| self.groups.get_mut(index)) {
                group.bands.down.piece.add(now_ms, bytes);
            }
        }
        self.bands.down.piece.add(now_ms, bytes);
    }
}

impl WebseedReservation {
    pub(crate) fn bytes(&self) -> u64 {
        self.bytes
    }
}

#[cfg(test)]
#[path = "webseed_tests.rs"]
mod tests;
