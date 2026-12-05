//! Choke scheduling, peer upkeep, strikes and uTP orphan cleanup.

use crate::peer::PeerConnectionId;
use std::collections::BTreeMap;

use crate::peer::choke::{ChokePeerInput, ChokeScheduler, RechokeConfig};
use crate::peer::wire::WireOptions;
use crate::session::actor::actor_dial::wanted_pieces;
use crate::session::on_peer::PeerControl;
use crate::session::settings;
use crate::torrent::TorrentId;

use crate::session::actor::{SessionActor, accepts_wire};

impl SessionActor {
    pub(in crate::session::actor) fn rechoke(&mut self) {
        let (ms, options) = (self.now_utp(), self.wire_options());
        let now = i64::try_from(ms).unwrap_or(i64::MAX);
        let unix = self.inbox.seams.clock.now_unix();
        self.network.strikes.prune(unix);
        let n = &self.network;
        let torrents = &self.inbox.state.torrents.torrents;
        let mut groups: BTreeMap<TorrentId, Vec<ChokePeerInput>> = BTreeMap::new();
        for (&id, &tid) in &n.peers_by_id {
            let input = (|| {
                let p = n.book.get(id)?;
                let seeding = torrents
                    .get(&tid)
                    .is_some_and(|e| crate::torrent::state::is_complete(&e.torrent));
                let rate = if seeding {
                    p.rates.upload.rate(ms)
                } else {
                    p.rates.download.rate(ms)
                };
                Some(ChokePeerInput {
                    id,
                    rate,
                    is_interested: p.wire.remote_interested,
                    was_choked: p.wire.local_choking,
                    is_upload_only: p.inbound.availability().percent() == 1.0,
                })
            })();
            if let Some(input) = input {
                groups.entry(tid).or_default().push(input);
            }
        }
        let cfg = RechokeConfig {
            upload_slots: settings::upload_slots_per_torrent(&self.inbox.config.raw_settings),
            ..RechokeConfig::default()
        };
        let (network, state) = (&mut self.network, &mut self.inbox.state);
        let mut control = PeerControl {
            manager: &mut network.manager,
            bandwidth: &mut state.bandwidth,
            pool: &mut state.blocks,
        };
        network
            .chokers
            .retain(|id, _| state.torrents.torrents.contains_key(id));
        let mut decisions = Vec::new();
        for (tid, peers) in &groups {
            let seed = network.choke_seed ^ tid.0;
            let sched = network
                .chokers
                .entry(*tid)
                .or_insert_with(|| ChokeScheduler::new(seed));
            decisions.extend(sched.rechoke_uploads(peers, cfg, now));
        }
        for d in decisions {
            network
                .book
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
        let unix = self.inbox.seams.clock.now_unix();
        self.network.strikes.prune(unix);
        self.tick_peers(options, ms);
        let done = |id| {
            let torrents = &self.inbox.state.torrents.torrents;
            torrents
                .get(&id)
                .is_some_and(|e| crate::torrent::state::is_complete(&e.torrent))
        };
        for peer in self.network.book.seed_to_seed_peers(done) {
            log::debug!("Dropping redundant seed-to-seed peer {peer:?}");
            self.disconnect(peer);
        }
    }

    fn tick_peers(&mut self, options: WireOptions, ms: u64) {
        let (net, state) = (&mut self.network, &mut self.inbox.state);
        let mut control = PeerControl {
            manager: &mut net.manager,
            bandwidth: &mut state.bandwidth,
            pool: &mut state.blocks,
        };
        for id in net.book.tick(&mut control, options, ms) {
            log::debug!("Dropping idle peer {id:?}");
            self.disconnect(id);
        }
        let torrents = &self.inbox.state.torrents.torrents;
        self.network.metadata.retain(|id, _| {
            torrents
                .get(id)
                .is_some_and(|e| accepts_wire(e) && !e.torrent.has_metadata())
        });
        let active: Vec<_> = torrents
            .keys()
            .copied()
            .filter(|&id| !self.network.book.torrent_peers(id).is_empty())
            .collect();
        for id in active {
            self.sync_peer_dnd(id);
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
        let mut control = PeerControl {
            manager: &mut net.manager,
            bandwidth: &mut state.bandwidth,
            pool: &mut state.blocks,
        };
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
        let now = self.inbox.seams.clock.now_unix();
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
        let (_, tcp_ok, _) =
            crate::session::on_io::transport_prefs(&self.inbox.config.raw_settings);
        let Some((hash, peer)) = self.network.dial.waiting.remove(&id) else {
            return;
        };
        let ip = peer.socket_addr().ip();
        let unix = self.inbox.seams.clock.now_unix();
        if !self.work.closing
            && tcp_ok
            && !self.inbox.state.blocklist.is_blocked(ip)
            && !self.network.strikes.is_banned(ip, unix)
        {
            let _ = self.dial_tcp(peer, hash);
        }
    }

    pub(in crate::session::actor) fn pulse_peer_bandwidth(&mut self) {
        use crate::peer::grant_bandwidth_amount;
        use tokio::sync::mpsc::error::TrySendError;

        let grants = crate::session::timers::collect_grants(
            &mut self.inbox.state,
            &mut self.inbox.seams.rng,
        );
        let drop_peers: Vec<_> = self
            .network
            .peers_by_id
            .keys()
            .copied()
            .filter(|&peer| {
                self.network.book.mailbox(peer).is_none_or(|mailbox| {
                    let (read, write) = grants.get(&peer.0).copied().unwrap_or_default();
                    matches!(
                        grant_bandwidth_amount(mailbox, read, write),
                        Err(TrySendError::Closed(_))
                    )
                })
            })
            .collect();
        drop_peers.into_iter().for_each(|p| self.disconnect(p));
        let options = self.wire_options();
        let now_ms = i64::try_from(self.now_utp()).unwrap_or(i64::MAX);
        let state = &mut self.inbox.state;
        let mut control = PeerControl {
            manager: &mut self.network.manager,
            bandwidth: &mut state.bandwidth,
            pool: &mut state.blocks,
        };
        let torrents = &state.torrents.torrents;
        self.network
            .book
            .broadcast_pex(&mut control, torrents, options, now_ms);
        self.pump_http();
    }
}
