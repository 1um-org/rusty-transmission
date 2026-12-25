//! Choke scheduling, peer upkeep, strikes and uTP orphan cleanup.

use crate::peer::mgr::DialOutcome;
use crate::peer::utp::UtpConnectionId;
use crate::peer::wire::WireOptions;
use crate::peer::{PeerConnectionId, TransportKind, grant_bandwidth_amount};
use crate::session::actor::SessionActor;
use crate::session::actor::actor_dial::{wanted_pieces, with_plan};
use crate::session::{on_peer::PeerControl, peer_strikes::StrikeReason};
use crate::stats::telemetry::DisconnectReason;
use crate::torrent::TorrentId;

#[path = "actor_wire_rechoke.rs"]
mod rechoke;

macro_rules! ctl {
    ($n:expr, $s:expr) => {
        PeerControl {
            manager: &mut $n.manager,
            bandwidth: &mut $s.bandwidth,
            pool: &mut $s.blocks,
        }
    };
}

impl SessionActor {
    /// Once-per-second upkeep: expiry, keepalives, idle drops, metadata pruning and DND sync.
    pub(in crate::session::actor) fn tick_peers_now(&mut self) {
        let (ms, options) = (self.now_utp(), self.wire_options());
        self.network.strikes.prune((ms / 1000) as i64);
        self.prune_stalled_metadata(ms);
        if self.network.book.active_torrents().next().is_none() {
            return;
        }
        self.tick_peers(options, ms);
        self.drop_redundant_seeds(self.inbox.seams.clock.now_unix());
    }

    pub(in crate::session::actor) fn tick_peers(&mut self, options: WireOptions, ms: u64) {
        let (net, state) = (&mut self.network, &mut self.inbox.state);
        let mut control = ctl!(net, state);
        for id in net.book.tick(&mut control, options, ms) {
            log::debug!("Dropping idle peer {id:?}");
            self.disconnect_with(id, DisconnectReason::IdleTimeout);
        }
        let active: Vec<_> = self.network.book.active_torrents().collect();
        for id in active {
            self.sync_peer_dnd(id);
            self.refill_stalled_torrent_peers(id, options, ms);
        }
        self.tick_metadata_requests(options, ms);
    }

    /// Cancels requests for DND pieces and refreshes `Interested` for every peer of `id`.
    pub(in crate::session::actor) fn sync_peer_dnd(&mut self, id: TorrentId) {
        let (options, ms) = (self.wire_options(), self.now_utp());
        let (net, state) = (&mut self.network, &mut self.inbox.state);
        let Some(entry) = state.torrents.torrents.get(&id) else {
            return;
        };
        let key = (entry.flags.dnd_epoch, entry.torrent.checked_pieces.count());
        let dnd_changed = match self.work.dnd_synced.get(&id) {
            Some(&(prev_dnd, _)) => prev_dnd != entry.flags.dnd_epoch,
            None => entry.flags.dnd_epoch != 0,
        };
        if dnd_changed {
            net.manager.clear_seed_cooldowns(id);
        }
        if self.work.dnd_synced.get(&id) == Some(&key) {
            return;
        }
        self.work.dnd_synced.insert(id, key);
        let (wanted, have) = (wanted_pieces(entry), &entry.torrent.checked_pieces);
        let mut control = ctl!(net, state);
        net.book
            .sync_dnd(&mut control, id, (&wanted, have), options, ms);
        let peers: Vec<PeerConnectionId> = net.book.torrent_peers(id).to_vec();
        for peer in peers {
            self.refill_peer(peer, id, options, ms);
        }
    }

    pub(in crate::session::actor) fn sync_peer_interest(
        &mut self,
        peer: PeerConnectionId,
        id: TorrentId,
        options: WireOptions,
        now: u64,
    ) {
        let (net, state) = (&mut self.network, &mut self.inbox.state);
        let Some(entry) = state.torrents.torrents.get(&id) else {
            return;
        };
        let mut control = ctl!(net, state);
        with_plan(&mut net.dial.want_plans, id, entry, |plan| {
            let views = (&plan.wanted, &entry.torrent.checked_pieces);
            net.book
                .sync_interest(&mut control, peer, views, options, now);
        });
    }

    /// Frees a global slot pre-handshake when the global peer limit is reached.
    pub(in crate::session::actor) fn evict_for_inbound(&mut self) {
        if self.network.manager.total_connected() >= self.network.manager.global_limit {
            self.evict_for_torrent_inbound(TorrentId(0));
        }
    }

    /// Drops the longest-idle (>= 30s) peer on `torrent` (or globally if full) for an inbound peer.
    pub(in crate::session::actor) fn evict_for_torrent_inbound(&mut self, torrent: TorrentId) {
        let now = self.now_utp();
        let idle: Vec<_> = self
            .network
            .book
            .idle_scores(now)
            .into_iter()
            .map(|(id, _, ms)| (id, ms))
            .collect();
        if let Some(id) = self
            .network
            .manager
            .evict_unproductive_peer(torrent, &idle, 30_000)
        {
            self.disconnect_with(id, DisconnectReason::ChokeOrLimit);
        }
    }

    pub(in crate::session::actor) fn strike_peer(&mut self, p: PeerConnectionId, by: StrikeReason) {
        if let Some(a) = self.network.book.get(p) {
            self.strike_ip(a.connection.addr.socket_addr().ip(), by);
        }
    }

    pub(in crate::session::actor) fn strike_ip(&mut self, ip: std::net::IpAddr, why: StrikeReason) {
        let now = self.now_utp() / 1000;
        if !self.network.strikes.record_strike(ip, now as i64, why) {
            return;
        }
        Self::log_peer_banned(log::logger(), ip);
        let (peers, book) = (&self.network.peers_by_id, &self.network.book);
        let hits = |&p: &PeerConnectionId| {
            book.get(p)
                .is_some_and(|a| a.connection.addr.socket_addr().ip() == ip)
        };
        let banned: Vec<_> = peers.keys().copied().filter(hits).collect();
        banned
            .into_iter()
            .for_each(|p| self.disconnect_with(p, DisconnectReason::Banned));
    }

    pub(in crate::session::actor) fn prune_utp_orphans(&mut self) {
        if self.network.utp_ids.is_empty() {
            return;
        }
        let (utp_ids, book) = (&self.network.utp_ids, &self.network.book);
        let gone: Vec<_> = utp_ids
            .keys()
            .copied()
            .filter(|&p| book.get(p).is_none())
            .collect();
        if gone.is_empty() {
            return;
        }
        let now = self.now_utp();
        for peer in gone {
            self.work.clear_peer_uploads(peer);
            self.network.peers_by_id.remove(&peer);
            self.network.dial.cursor.remove(&peer);
            if let Some(id) = self.network.utp_ids.remove(&peer) {
                crate::session::actor::close_conn(&mut self.network.utp, id, now);
            }
        }
        self.touch_view();
    }

    pub(in crate::session::actor) fn retry_utp_tcp(
        &mut self,
        id: UtpConnectionId,
        timed_out: bool,
    ) {
        let raw = &self.inbox.config.raw_settings;
        let (_, tcp_ok, _) = crate::session::on_io::transport_prefs(raw);
        let Some((hash, peer, connected)) = self.network.dial.waiting.remove(&id) else {
            return;
        };
        if !connected && !self.work.closing {
            let outcome = if timed_out {
                DialOutcome::Timeout
            } else {
                DialOutcome::Err
            };
            self.network
                .manager
                .telemetry_mut()
                .record_dial(TransportKind::Utp, outcome);
            if timed_out {
                self.note_utp_failed(peer.socket_addr(), self.inbox.seams.clock.now_unix());
            }
        }
        let ip = peer.socket_addr().ip();
        let mono_secs = (self.now_utp() / 1000) as i64;
        let mut dialed = false;
        let blocked = self.inbox.state.blocklist.is_blocked(ip);
        if blocked {
            self.inbox.state.blocklist.note_hit();
        }
        if !self.work.closing
            && tcp_ok
            && !blocked
            && !self.network.strikes.is_banned(ip, mono_secs)
        {
            dialed = matches!(self.dial_tcp(peer, hash), Ok(true));
        }
        if dialed {
            let f = &mut self.telemetry.transport.utp_to_tcp_fallbacks;
            *f = f.saturating_add(1);
        } else if !self.work.closing {
            self.record_dial_err(hash, peer.socket_addr(), timed_out);
        }
    }

    pub(in crate::session::actor) fn pulse_peer_bandwidth(&mut self) {
        use tokio::sync::mpsc::error::TrySendError::Closed;
        if !self.network.active_webseeds.is_empty()
            || self.inbox.state.bandwidth.has_webseed_torrents()
        {
            let active = &self.network.active_webseeds;
            self.inbox
                .state
                .bandwidth
                .sync_webseeds(|k| active.contains(&TorrentId(k.0)));
        }
        let (st, rng) = (&mut self.inbox.state, &mut self.inbox.seams.rng);
        let grants = crate::session::timers::collect_grants(st, rng);
        if !self.network.peers_by_id.is_empty() {
            let drop_peers: Vec<_> = self
                .network
                .peers_by_id
                .keys()
                .copied()
                .filter(|&peer| {
                    self.network.book.mailbox(peer).is_none_or(|mailbox| {
                        let (r, w) = grants.as_ref().map_or((u64::MAX, u64::MAX), |g| {
                            g.get(&peer.0).copied().unwrap_or_default()
                        });
                        matches!(grant_bandwidth_amount(mailbox, r, w), Err(Closed(_)))
                    })
                })
                .collect();
            drop_peers
                .into_iter()
                .for_each(|p| self.disconnect_with(p, DisconnectReason::RemoteEof));
            let options = self.wire_options();
            let now_ms = i64::try_from(self.now_utp()).unwrap_or(i64::MAX);
            let (net, state) = (&mut self.network, &mut self.inbox.state);
            let mut control = ctl!(net, state);
            net.book
                .broadcast_pex(&mut control, &state.torrents.torrents, options, now_ms);
        }
        self.pump_http();
    }

    pub(in crate::session::actor) fn magnet_duplicate(
        &self,
        args: &tr_codec::json::Value,
    ) -> Option<Result<tr_codec::json::Value, crate::error::EngineError>> {
        use tr_codec::json::Value;
        let url = args.get("filename")?.as_str()?;
        if !url.starts_with("magnet:") {
            return None;
        }
        let hash = tr_codec::metainfo::magnet::parse_magnet(url)
            .ok()?
            .info_hash?;
        let (t, m) = (&self.inbox.state.torrents, &self.inbox.state.magnets);
        let Some(entry) = t.id_by_hash(&hash).and_then(|id| t.torrents.get(&id)) else {
            return self
                .work
                .pending_adds
                .contains(&hash)
                .then(|| Err(crate::session::actor::busy("torrent add already pending")));
        };
        let name = entry
            .resume
            .name
            .as_deref()
            .or_else(|| m.get(&hash).map(|x| x.name.as_str()))
            .filter(|n| !n.is_empty())
            .map_or_else(|| hash.to_hex(), str::to_owned);
        let id = u32::try_from(entry.torrent.id.0).map_or(Value::Null, Value::from);
        use crate::session::actor::actor_commands::object;
        let info = object([
            ("id", id),
            ("name", name.into()),
            ("hash_string", hash.to_hex().into()),
        ]);
        Some(Ok(object([("torrent_duplicate", info)])))
    }
}
