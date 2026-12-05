//! Rechoke scheduler configuration and execution.

use std::collections::BTreeMap;

use crate::bandwidth::{BandwidthScope, BandwidthTree, Direction};
use crate::peer::choke::{ChokePeerInput, ChokeScheduler, RechokeConfig, choke_rate};
use crate::session::actor::SessionActor;
use crate::session::on_peer::PeerControl;
use crate::session::settings;
use crate::torrent::TorrentId;
use crate::torrent::limits::SessionLimitValues;
use crate::torrent::state::{TorrentEntry, is_complete};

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
        let mut control = PeerControl {
            manager: &mut net.manager,
            bandwidth: &mut state.bandwidth,
            pool: &mut state.blocks,
        };
        for d in decisions {
            net.book
                .set_choke(&mut control, d.peer, d.choke, options, ms);
            if d.choke {
                self.work.upload_queue.retain(|(p, ..)| *p != d.peer);
            }
        }
        self.prune_utp_orphans();
    }
}
