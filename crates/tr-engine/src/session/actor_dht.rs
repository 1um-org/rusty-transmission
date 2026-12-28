//! Paginated DHT announces, eligibility, cancellation, idle suspension, and telemetry folding.

use std::collections::{BTreeMap, BTreeSet};
use std::ops::Bound::{Excluded, Included, Unbounded};

use tokio::sync::oneshot::{self, error::TryRecvError};
use tr_codec::InfoHash;

use crate::discovery::dht::DhtTelemetryDetail;
use crate::session::actor::{SessionActor, close_conn};
use crate::session::on_peer::PeerBook;
use crate::torrent::{
    TorrentId,
    state::{Privacy, TorrentEntry},
};

const DHT_PAGE: usize = 32;
const DHT_RETRY_MIN_SECS: i64 = 5;
const DHT_RETRY_MAX_SECS: i64 = 5 * 60;

/// Per-handle DHT announce schedule; replaced as one unit when the handle changes.
#[derive(Default)]
pub(in crate::session) struct DhtSchedule {
    pub(in crate::session) sweeping: bool,
    pub(in crate::session) due: BTreeMap<InfoHash, i64>,
    pub(in crate::session) admit: DhtAdmission,
    pub(in crate::session) cursor: Option<TorrentId>,
    pub(in crate::session) end: Option<TorrentId>,
}

/// Announces the DHT has not admitted yet. `DhtSchedule::due` holds the retry time.
#[derive(Default)]
pub(in crate::session) struct DhtAdmission {
    pending: Vec<(InfoHash, oneshot::Receiver<bool>)>,
    /// Oldest retry time first, so refused torrents take turns.
    retry: BTreeSet<(i64, InfoHash)>,
    failures: BTreeMap<InfoHash, u32>,
}

impl DhtAdmission {
    fn refuse(&mut self, hash: InfoHash, now: i64, due: &mut BTreeMap<InfoHash, i64>) {
        let failures = self.failures.entry(hash).or_default();
        let delay = (DHT_RETRY_MIN_SECS << (*failures).min(6)).min(DHT_RETRY_MAX_SECS);
        *failures = failures.saturating_add(1);
        let at = now.saturating_add(delay);
        due.insert(hash, at);
        self.retry.insert((at, hash));
    }

    fn collect(&mut self, now: i64, due: &mut BTreeMap<InfoHash, i64>) {
        for (hash, mut reply) in std::mem::take(&mut self.pending) {
            let admitted = match reply.try_recv() {
                Err(TryRecvError::Empty) => {
                    self.pending.push((hash, reply));
                    continue;
                }
                result => result.unwrap_or(false),
            };
            // No `dht_due` entry means the torrent was cancelled meanwhile.
            if admitted || !due.contains_key(&hash) {
                self.failures.remove(&hash);
            } else {
                self.refuse(hash, now, due);
            }
        }
    }

    /// Up to `limit` refused hashes whose retry time has come.
    fn take_ready(
        &mut self,
        limit: usize,
        now: i64,
        due: &BTreeMap<InfoHash, i64>,
    ) -> Vec<InfoHash> {
        let mut ready = Vec::new();
        while ready.len() < limit
            && let Some(&(at, hash)) = self.retry.first()
            && at <= now
        {
            self.retry.pop_first();
            if due.get(&hash) == Some(&at) {
                ready.push(hash);
            } else {
                self.failures.remove(&hash);
            }
        }
        ready
    }
}

impl SessionActor {
    pub(in crate::session) fn announce_dht(&mut self) {
        self.refresh_global_ip();
        self.reconcile_dht();
        // A running sweep keeps its cursor: restarting here would starve the tail of large sets.
        if self.network.dht_runtime.effective_running && !self.network.local.dht.sweeping {
            self.start_dht_sweep();
        }
    }

    /// A sweep ends at the newest torrent present now, so later additions cannot extend it.
    fn start_dht_sweep(&mut self) {
        let last = self.inbox.state.torrents.torrents.last_key_value();
        let sched = &mut self.network.local.dht;
        sched.end = last.map(|(&id, _)| id);
        sched.cursor = None;
        sched.sweeping = sched.end.is_some();
    }

    pub(in crate::session) fn announce_dht_page(&mut self) {
        self.reconcile_dht();
        let now = self.inbox.seams.clock.now_unix();
        let sched = &mut self.network.local.dht;
        sched.admit.collect(now, &mut sched.due);
        if !self.network.dht_runtime.effective_running {
            return;
        }
        let (Some(dht), Some(port)) = (self.network.discovery.dht.clone(), self.network.port)
        else {
            self.network.local.dht.sweeping = false;
            return;
        };
        let sched = &mut self.network.local.dht;
        let end = sched.end.filter(|_| sched.sweeping);
        // One page of attempts per tick. A running sweep keeps half from the retries.
        let share = if end.is_some() {
            DHT_PAGE / 2
        } else {
            DHT_PAGE
        };
        let mut hashes = sched.admit.take_ready(share, now, &sched.due);
        if let Some(end) = end {
            let lower = sched.cursor.map_or(Unbounded, Excluded);
            let (mut last, mut seen, mut active) = (sched.cursor, 0, Vec::new());
            let mut full = false;
            for (&id, entry) in self
                .inbox
                .state
                .torrents
                .torrents
                .range((lower, Included(end)))
                .take(DHT_PAGE)
            {
                if self.is_torrent_dht_eligible(entry) {
                    let hash = entry.torrent.info_hash;
                    let sched = &self.network.local.dht;
                    let due = sched.due.get(&hash).copied();
                    let waiting = due.is_some_and(|at| sched.admit.retry.contains(&(at, hash)));
                    // A retry taken above still has its old due time: never send it twice.
                    if !waiting
                        && PeerBook::dht_cooldown_allows(due, now)
                        && !hashes.contains(&hash)
                    {
                        // Out of budget: the next tick resumes at this torrent.
                        full = hashes.len() == DHT_PAGE;
                        if full {
                            break;
                        }
                        hashes.push(hash);
                    }
                    active.push((hash, id));
                }
                (last, seen) = (Some(id), seen + 1);
            }
            for (hash, id) in active {
                self.network.dht_runtime.active_torrents.insert(hash, id);
            }
            let sched = &mut self.network.local.dht;
            sched.cursor = last;
            sched.sweeping = full || (seen == DHT_PAGE && last < Some(end));
        }
        // Retries take whatever the sweep left unused.
        let sched = &mut self.network.local.dht;
        let spare = DHT_PAGE - hashes.len();
        hashes.extend(sched.admit.take_ready(spare, now, &sched.due));
        let next_due = now.saturating_add(PeerBook::DHT_TORRENT_INTERVAL_SECS);
        let sched = &mut self.network.local.dht;
        for hash in hashes {
            sched.due.insert(hash, next_due);
            match dht.announce_torrent(hash, port, false) {
                Some(reply) => sched.admit.pending.push((hash, reply)),
                None => sched.admit.refuse(hash, now, &mut sched.due),
            }
        }
    }

    pub(in crate::session) fn is_torrent_dht_eligible(&self, entry: &TorrentEntry) -> bool {
        if !self.accepts_handshake(entry) {
            return false;
        }
        match entry.privacy() {
            Privacy::Public => return true,
            Privacy::Private => return false,
            Privacy::Unknown => {}
        }
        if !PeerBook::tracker_first_enabled(&self.inbox.config.raw_settings, &self.inbox.seams.env)
        {
            return true;
        }
        let hash = entry.torrent.info_hash;
        let mag_trk = self
            .inbox
            .state
            .magnets
            .get(&hash)
            .is_some_and(|m| !m.announce_list.is_empty());
        !(mag_trk
            || !self
                .network
                .discovery
                .announcer
                .tracker_stats(hash)
                .is_empty())
    }

    pub(in crate::session) fn cancel_dht_hash(&mut self, hash: InfoHash) {
        self.network.dht_runtime.active_torrents.remove(&hash);
        self.network.local.dht.due.remove(&hash);
        if let Some(dht) = &self.network.discovery.dht {
            dht.cancel(hash);
        }
    }

    pub(in crate::session) fn on_private_metadata_installed(
        &mut self,
        id: TorrentId,
        hash: InfoHash,
    ) {
        self.network.book.clear_torrent_pex(id);
        self.network
            .dial
            .in_flight_proxy
            .retain(|&(h, _)| h != hash);
        let now_utp = self.now_utp();
        let waiting = &self.network.dial.waiting;
        let utp_drop: Vec<_> = waiting
            .iter()
            .filter_map(|(&u, &(h, ..))| (h == hash).then_some(u))
            .collect();
        for uid in utp_drop {
            self.network.dial.waiting.remove(&uid);
            close_conn(&mut self.network.utp, uid, now_utp);
        }
        for retry in self.network.handshakes.take_retries() {
            if retry.hash == hash {
                if let Some(uid) = retry.utp {
                    self.network.dial.waiting.remove(&uid);
                    close_conn(&mut self.network.utp, uid, now_utp);
                }
            } else {
                self.network.handshakes.push_retry(retry);
            }
        }
        self.network.local.remove_lpd_due(&hash);
        self.cancel_dht_hash(hash);
        self.reconcile_dht();
    }

    pub(in crate::session) fn fold_dht_detail(
        &mut self,
        snap: Option<DhtTelemetryDetail>,
        closing: bool,
    ) {
        let running = self.network.dht_runtime.effective_running;
        let seen = &mut self.network.dht_runtime.detail_seen;
        PeerBook::apply_dht_detail(&mut self.telemetry.discovery, seen, snap, running, closing);
    }

    pub(in crate::session) fn reconcile_dht(&mut self) {
        let map = &self.inbox.state.torrents;
        let stale: Vec<_> =
            self.network
                .dht_runtime
                .active_torrents
                .iter()
                .filter_map(|(&h, &tid)| {
                    let ok = map.torrents.get(&tid).is_some_and(|e| {
                        e.torrent.info_hash == h && self.is_torrent_dht_eligible(e)
                    });
                    (!ok).then_some(h)
                })
                .collect();
        for hash in stale {
            self.cancel_dht_hash(hash);
        }
        let map = &self.inbox.state.torrents;
        let due_drop: Vec<_> = self
            .network
            .local
            .dht
            .due
            .keys()
            .copied()
            .filter(|h| {
                !map.id_by_hash(h)
                    .and_then(|id| map.torrents.get(&id))
                    .is_some_and(|e| self.is_torrent_dht_eligible(e))
            })
            .collect();
        for hash in due_drop {
            self.network.local.dht.due.remove(&hash);
        }
        let now = self.inbox.seams.clock.now_unix();
        let (mut any_eligible, mut needs_sweep) = (false, false);
        for e in self.inbox.state.torrents.torrents.values() {
            if self.is_torrent_dht_eligible(e) {
                any_eligible = true;
                let h = e.torrent.info_hash;
                let due = self.network.local.dht.due.get(&h).copied();
                if !self.network.dht_runtime.active_torrents.contains_key(&h)
                    && PeerBook::dht_cooldown_allows(due, now)
                {
                    needs_sweep = true;
                }
            }
        }
        let configured = self.network.discovery.dht.is_some()
            && self.network.port.is_some()
            && self.network.discovery.policy.enabled().dht;
        let want = configured && any_eligible;
        self.network.dht_runtime.effective_running = want;
        if let Some(dht) = &self.network.discovery.dht {
            dht.set_active(want);
            let rx = dht.detail_receiver();
            if !self
                .network
                .dht_runtime
                .seen_rx
                .as_ref()
                .is_some_and(|p| p.same_channel(rx))
            {
                self.network.dht_runtime.seen_rx = Some(rx.clone());
                self.network.dht_runtime.detail_seen = DhtTelemetryDetail::default();
            }
            self.fold_dht_detail(Some(dht.telemetry_detail()), false);
        } else {
            self.network.dht_runtime.seen_rx = None;
            self.fold_dht_detail(None, true);
        }
        if !want {
            (
                self.network.local.dht.sweeping,
                self.network.local.dht.cursor,
            ) = (false, None);
        } else if needs_sweep && !self.network.local.dht.sweeping {
            self.start_dht_sweep();
        }
    }
}

#[cfg(test)]
#[path = "actor_dht_tests.rs"]
mod tests;
