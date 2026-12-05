//! Choke scheduling, peer upkeep, strikes and uTP orphan cleanup.

use std::collections::BTreeMap;

use crate::bandwidth::{BandwidthScope, BandwidthTree, Direction};
use crate::peer::PeerConnectionId;
use crate::peer::choke::{ChokePeerInput, ChokeScheduler, RechokeConfig, choke_rate};
use crate::peer::wire::WireOptions;
use crate::session::actor::actor_dial::wanted_pieces;
use crate::session::actor::{SessionActor, accepts_wire};
use crate::session::on_peer::PeerControl;
use crate::session::settings;
use crate::torrent::TorrentId;
use crate::torrent::limits::SessionLimitValues;
use crate::torrent::state::{TorrentEntry, is_complete};

macro_rules! ctl {
    ($n:expr, $s:expr) => {
        PeerControl {
            manager: &mut $n.manager,
            bandwidth: &mut $s.bandwidth,
            pool: &mut $s.blocks,
        }
    };
}

fn rechoke_cfg(
    entry: Option<&TorrentEntry>,
    bw: &BandwidthTree,
    defaults: SessionLimitValues,
    upload_slots: usize,
    now: i64,
) -> RechokeConfig {
    let Some(e) = entry else {
        return RechokeConfig {
            upload_slots,
            ..RechokeConfig::default()
        };
    };
    let limits = e.limits(defaults);
    let honors = limits.honors_session_limits();
    let group = e
        .resume
        .group
        .as_deref()
        .filter(|_| honors)
        .and_then(|n| bw.group(n));
    let hit = |scope, cap: Option<u64>| {
        cap.is_some_and(|c| {
            bw.rates(scope, Direction::Upload, now)
                .is_some_and(|r| r.raw_bytes_per_second >= c)
        })
    };
    let own = limits.upload.enabled.then_some(limits.upload.desired_bps);
    let is_maxed_out = hit(BandwidthScope::Torrent(e.torrent.id.into()), own)
        || group.is_some_and(|g| hit(BandwidthScope::Group(g.name()), g.limit(Direction::Upload)))
        || (honors
            && group.is_none_or(|g| g.honors_session_limits(Direction::Upload))
            && hit(BandwidthScope::Session, bw.session.upload));
    let client_can_upload = limits.is_piece_transfer_allowed(Direction::Upload, bw.session)
        && group.is_none_or(|g| g.limit(Direction::Upload) != Some(0));
    RechokeConfig {
        upload_slots,
        client_can_upload,
        is_maxed_out,
    }
}

impl SessionActor {
    pub(in crate::session::actor) fn rechoke(&mut self) {
        let (ms, options) = (self.now_utp(), self.wire_options());
        let now = i64::try_from(ms).unwrap_or(i64::MAX);
        self.network.strikes.prune((ms / 1000) as i64);
        let torrents = &self.inbox.state.torrents.torrents;
        self.network
            .chokers
            .retain(|id, _| torrents.contains_key(id));
        if self.network.peers_by_id.is_empty() {
            self.prune_utp_orphans();
            return;
        }
        let n = &self.network;
        let mut groups: BTreeMap<TorrentId, Vec<ChokePeerInput>> = BTreeMap::new();
        for (&id, &tid) in &n.peers_by_id {
            let Some(p) = n.book.get(id) else { continue };
            let entry = torrents.get(&tid);
            let done = entry.is_some_and(|e| is_complete(&e.torrent));
            let priv_t =
                entry.is_some_and(|e| e.torrent.metainfo.as_ref().is_some_and(|m| m.is_private));
            let (dl, ul) = (p.rates.download.rate(ms), p.rates.upload.rate(ms));
            groups.entry(tid).or_default().push(ChokePeerInput {
                id,
                rate: choke_rate(done, priv_t, dl, ul),
                is_interested: p.wire.remote_interested,
                was_choked: p.wire.local_choking,
                is_upload_only: p.inbound.is_upload_only(),
            });
        }
        let raw = &self.inbox.config.raw_settings;
        let slots = settings::upload_slots_per_torrent(raw);
        let defaults = SessionLimitValues {
            download_bps: settings::number(raw, "speed_limit_down", 100).saturating_mul(1000),
            upload_bps: settings::number(raw, "speed_limit_up", 100).saturating_mul(1000),
            ..SessionLimitValues::default()
        };
        let (net, state) = (&mut self.network, &mut self.inbox.state);
        let mut decisions = Vec::new();
        for (tid, peers) in &groups {
            let entry = state.torrents.torrents.get(tid);
            let cfg = rechoke_cfg(entry, &state.bandwidth, defaults, slots, now);
            let sched = net
                .chokers
                .entry(*tid)
                .or_insert_with(|| ChokeScheduler::new(net.choke_seed ^ tid.0));
            decisions.extend(sched.rechoke_uploads(peers, cfg, now));
        }
        let mut control = ctl!(net, state);
        for d in decisions {
            net.book
                .set_choke(&mut control, d.peer, d.choke, options, ms);
            if d.choke {
                self.work.upload_queue.retain(|(p, ..)| *p != d.peer);
            }
        }
        self.prune_utp_orphans();
    }

    /// Once-per-second upkeep: expiry, keepalives, idle drops, metadata pruning and DND sync.
    pub(in crate::session::actor) fn tick_peers_now(&mut self) {
        let (ms, options) = (self.now_utp(), self.wire_options());
        self.network.strikes.prune((ms / 1000) as i64);
        let torrents = &self.inbox.state.torrents.torrents;
        self.network.metadata.retain(|id, _| {
            torrents
                .get(id)
                .is_some_and(|e| accepts_wire(e) && !e.torrent.has_metadata())
        });
        if self.network.book.active_torrents().next().is_none() {
            return;
        }
        self.tick_peers(options, ms);
        let done = |id| {
            self.inbox
                .state
                .torrents
                .torrents
                .get(&id)
                .is_some_and(|e| is_complete(&e.torrent))
        };
        for peer in self.network.book.seed_to_seed_peers(done) {
            log::debug!("Dropping redundant seed-to-seed peer {peer:?}");
            self.disconnect(peer);
        }
    }

    fn tick_peers(&mut self, options: WireOptions, ms: u64) {
        let (net, state) = (&mut self.network, &mut self.inbox.state);
        let mut control = ctl!(net, state);
        for id in net.book.tick(&mut control, options, ms) {
            log::debug!("Dropping idle peer {id:?}");
            self.disconnect(id);
        }
        let active: Vec<_> = self.network.book.active_torrents().collect();
        for id in active {
            self.sync_peer_dnd(id);
        }
        if !self.network.metadata.is_empty() {
            let book = &self.network.book;
            let meta_peers: Vec<_> = self
                .network
                .metadata
                .keys()
                .copied()
                .flat_map(|tid| {
                    book.torrent_peers(tid).iter().filter_map(move |&pid| {
                        let p = book.get(pid)?;
                        let has_ut = p.wire.remote_extensions.ut_metadata.is_some_and(|i| i != 0);
                        (p.wire.allows_metadata() && has_ut).then_some((tid, pid))
                    })
                })
                .collect();
            for (tid, peer) in meta_peers {
                let _ = self.request_metadata(peer, tid, options, ms);
            }
        }
    }

    /// Cancels requests for DND pieces and refreshes `Interested` for every peer of `id`.
    pub(in crate::session::actor) fn sync_peer_dnd(&mut self, id: TorrentId) {
        let (options, ms) = (self.wire_options(), self.now_utp());
        let (net, state) = (&mut self.network, &mut self.inbox.state);
        let Some(entry) = state.torrents.torrents.get(&id) else {
            return;
        };
        let key = (entry.flags.dnd_epoch, entry.torrent.checked_pieces.count());
        if self.work.dnd_synced.get(&id) == Some(&key) {
            return;
        }
        self.work.dnd_synced.insert(id, key);
        let (wanted, have) = (wanted_pieces(entry), entry.torrent.checked_pieces.clone());
        let mut control = ctl!(net, state);
        net.book
            .sync_dnd(&mut control, id, (&wanted, &have), options, ms);
        let peers: Vec<PeerConnectionId> = net.book.torrent_peers(id).to_vec();
        for peer in peers {
            self.refill_peer(peer, id, options, ms);
        }
    }

    /// Frees a slot for an inbound peer by dropping the longest-idle peer when at a limit.
    pub(in crate::session::actor) fn evict_for_inbound(&mut self) {
        let now = self.now_utp();
        let scores = self.network.book.idle_scores(now);
        let Some(&(_, torrent, _)) = scores.iter().max_by_key(|s| s.2) else {
            return;
        };
        let idle: Vec<_> = scores.iter().map(|&(id, _, ms)| (id, ms)).collect();
        if let Some(id) = self
            .network
            .manager
            .evict_unproductive_peer(torrent, &idle, 30_000)
        {
            self.disconnect(id);
        }
    }

    pub(in crate::session::actor) fn strike_peer(&mut self, peer: PeerConnectionId) {
        let ip = self.network.book.get(peer);
        if let Some(ip) = ip.map(|a| a.connection.addr.socket_addr().ip()) {
            self.strike_ip(ip);
        }
    }

    pub(in crate::session::actor) fn strike_ip(&mut self, ip: std::net::IpAddr) {
        let now = (self.now_utp() / 1000) as i64;
        if self.network.strikes.record_strike(ip, now) {
            log::info!("Peer address {ip} is temporarily banned");
        }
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
        let net = &mut self.network;
        for peer in gone {
            net.peers_by_id.remove(&peer);
            net.dial.cursor.remove(&peer);
            if let Some(id) = net.utp_ids.remove(&peer) {
                crate::session::actor::close_conn(&mut net.utp, id, now);
            }
        }
        self.touch_view();
    }

    pub(in crate::session::actor) fn retry_utp_tcp(
        &mut self,
        id: crate::peer::utp::UtpConnectionId,
    ) {
        let raw = &self.inbox.config.raw_settings;
        let (_, tcp_ok, _) = crate::session::on_io::transport_prefs(raw);
        let Some((hash, peer)) = self.network.dial.waiting.remove(&id) else {
            return;
        };
        let ip = peer.socket_addr().ip();
        let mono_secs = (self.now_utp() / 1000) as i64;
        if !self.work.closing
            && tcp_ok
            && !self.inbox.state.blocklist.is_blocked(ip)
            && !self.network.strikes.is_banned(ip, mono_secs)
        {
            let _ = self.dial_tcp(peer, hash);
        }
    }

    pub(in crate::session::actor) fn pulse_peer_bandwidth(&mut self) {
        use crate::peer::grant_bandwidth_amount;
        use tokio::sync::mpsc::error::TrySendError::Closed;

        if !self.network.peers_by_id.is_empty() {
            let (st, rng) = (&mut self.inbox.state, &mut self.inbox.seams.rng);
            let grants = crate::session::timers::collect_grants(st, rng);
            let drop_peers: Vec<_> = self
                .network
                .peers_by_id
                .keys()
                .copied()
                .filter(|&peer| {
                    self.network.book.mailbox(peer).is_none_or(|mailbox| {
                        let (r, w) = grants.get(&peer.0).copied().unwrap_or_default();
                        matches!(grant_bandwidth_amount(mailbox, r, w), Err(Closed(_)))
                    })
                })
                .collect();
            drop_peers.into_iter().for_each(|p| self.disconnect(p));
            let options = self.wire_options();
            let now_ms = i64::try_from(self.now_utp()).unwrap_or(i64::MAX);
            let (net, state) = (&mut self.network, &mut self.inbox.state);
            let mut control = ctl!(net, state);
            net.book
                .broadcast_pex(&mut control, &state.torrents.torrents, options, now_ms);
        }
        self.pump_http();
    }
}
