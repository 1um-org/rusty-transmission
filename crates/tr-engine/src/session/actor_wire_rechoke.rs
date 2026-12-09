//! Rechoke scheduler configuration and execution.

use std::collections::BTreeMap;

use crate::bandwidth::{BandwidthScope, BandwidthTree, Direction};
use crate::peer::choke::{ChokePeerInput, ChokeScheduler, RechokeConfig, choke_rate};
use crate::peer::{BlockRequest, PeerConnectionId};
use crate::session::actor::SessionActor;
use crate::session::actor::actor_work::Work;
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
                self.work.clear_peer_upload_queue(d.peer);
            }
        }
        self.prune_utp_orphans();
    }
}

type UploadEntry = (PeerConnectionId, TorrentId, BlockRequest);
type Pid = PeerConnectionId;

fn dec_peer_count(map: &mut BTreeMap<Pid, usize>, peer: Pid, n: usize) {
    if let Some(v) = map.get_mut(&peer) {
        *v = v.saturating_sub(n);
        if *v == 0 {
            map.remove(&peer);
        }
    }
}

impl Work {
    pub(in crate::session::actor) fn sub_upload_inflight(&mut self, p: Pid, n: usize) {
        dec_peer_count(&mut self.upload_inflight, p, n);
    }
    pub(in crate::session::actor) fn peer_upload_queued(&self, p: Pid) -> usize {
        self.upload_queued.get(&p).copied().unwrap_or(0)
    }
    pub(in crate::session::actor) fn push_upload_back(&mut self, item: UploadEntry) {
        *self.upload_queued.entry(item.0).or_default() += 1;
        self.upload_queue.push_back(item);
        self.upload_queue_peak = self.upload_queue_peak.max(self.upload_queue.len() as u64);
    }
    pub(in crate::session::actor) fn push_upload_front(&mut self, item: UploadEntry) {
        *self.upload_queued.entry(item.0).or_default() += 1;
        self.upload_queue.push_front(item);
        self.upload_queue_peak = self.upload_queue_peak.max(self.upload_queue.len() as u64);
    }
    pub(in crate::session::actor) fn pop_upload(&mut self) -> Option<UploadEntry> {
        let item = self.upload_queue.pop_front()?;
        dec_peer_count(&mut self.upload_queued, item.0, 1);
        Some(item)
    }
    pub(in crate::session::actor) fn remove_upload_req(&mut self, p: Pid, req: BlockRequest) {
        if self.upload_queued.contains_key(&p) {
            let before = self.upload_queue.len();
            self.upload_queue
                .retain(|&(peer, _, r)| peer != p || r != req);
            dec_peer_count(&mut self.upload_queued, p, before - self.upload_queue.len());
        }
    }
    pub(in crate::session::actor) fn clear_peer_upload_queue(&mut self, p: Pid) {
        if self.upload_queued.remove(&p).is_some() {
            self.upload_queue.retain(|(peer, ..)| *peer != p);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::peer::PeerIoEvent;
    use crate::peer::wire::{UPLOAD_CREDIT_LIMIT, WireOptions};
    use crate::seams::ManualClock;
    use crate::session::actor::actor_verify::post::memleak_tests::{
        Tmp, attach_fext_seed_peer, make_actor,
    };
    use bytes::Bytes;
    use tokio::net::TcpStream;
    use tr_codec::wire::bt_msg::BtMsg;

    type Res<T = ()> = Result<T, Box<dyn std::error::Error>>;
    type Rig = (SessionActor, Tmp, TorrentId, Pid, TcpStream);

    async fn seed_rig(tag: &str) -> Res<Rig> {
        let clock = ManualClock::new(200_000);
        let (mut actor, tmp) = make_actor(&clock, tag)?;
        let dl = tmp.0.join("downloads").to_string_lossy().into_owned();
        let (tid, pid, srv) = attach_fext_seed_peer(&mut actor, dl).await?;
        Ok((actor, tmp, tid, pid, srv))
    }

    async fn stop_rig(actor: &mut SessionActor, pid: Pid) {
        actor.disconnect(pid);
        actor.work.tasks.shutdown().await;
        actor.network.sockets.shutdown().await;
        actor.network.tasks.shutdown().await;
    }

    #[tokio::test(flavor = "current_thread")]
    async fn on_peer_batch_preserves_33rd_event_and_upload_credit() -> Res {
        let (mut actor, _tmp, tid, pid, _srv) = seed_rig("batch33").await?;
        let (st, net) = (&mut actor.inbox.state, &mut actor.network);
        let mut ctrl = PeerControl {
            manager: &mut net.manager,
            bandwidth: &mut st.bandwidth,
            pool: &mut st.blocks,
        };
        let msg = BtMsg::Piece {
            index: 0,
            offset: 0,
            block: &[0u8; 7987],
        };
        assert!(
            net.book
                .queue(&mut ctrl, pid, msg, WireOptions::default(), 1)?
        );
        assert_eq!(actor.network.book.peer_upload_backlog(pid), 8000);
        for i in 0..40usize {
            let ev = if i.is_multiple_of(2) {
                PeerIoEvent::Written {
                    peer: pid,
                    bytes: 400,
                    upload_credit: 400,
                    piece_bytes: 387,
                }
            } else {
                PeerIoEvent::Read {
                    peer: pid,
                    bytes: Bytes::from_static(&[0; 4]),
                }
            };
            actor.network.peer_tx.try_send(ev)?;
        }
        let first = actor.network.peers.try_recv()?;
        actor.on_peer_batch(first)?;
        let b = &actor.network.book;
        assert_eq!(
            (actor.network.peers.len(), b.peer_upload_backlog(pid)),
            (8, 1600)
        );
        let rest = actor.network.peers.try_recv()?;
        actor.on_peer_batch(rest)?;
        let (b, cap) = (&actor.network.book, UPLOAD_CREDIT_LIMIT);
        assert!(actor.network.peers.try_recv().is_err());
        assert_eq!(
            (b.peer_upload_backlog(pid), b.upload_credit_available()),
            (0, cap)
        );
        let a = b.get(pid).ok_or("peer")?;
        let up = actor
            .inbox
            .state
            .torrents
            .torrents
            .get(&tid)
            .and_then(|e| e.resume.uploaded);
        assert_eq!(
            (a.bytes_to_peer, a.bytes_to_client, up),
            (8000, 80, Some(20 * 387))
        );
        stop_rig(&mut actor, pid).await;
        Ok(())
    }

    #[test]
    fn upload_queue_counter_tracks_all_mutations_in_o1() {
        let mut w = Work::new();
        let (p1, p2, tid) = (PeerConnectionId(1), PeerConnectionId(2), TorrentId(1));
        let req = |piece| BlockRequest {
            piece,
            offset: 0,
            length: 16_384,
        };
        w.push_upload_back((p1, tid, req(0)));
        w.push_upload_front((p1, tid, req(1)));
        w.push_upload_back((p2, tid, req(2)));
        assert_eq!((w.peer_upload_queued(p1), w.peer_upload_queued(p2)), (2, 1));
        assert_eq!(w.pop_upload(), Some((p1, tid, req(1))));
        w.remove_upload_req(p1, req(0));
        w.clear_peer_upload_queue(p2);
        assert!(
            w.peer_upload_queued(p1) == 0
                && w.upload_queue.is_empty()
                && w.upload_queued.is_empty()
        );
    }
}
