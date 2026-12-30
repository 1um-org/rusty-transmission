//! Owned scratch data backing the borrowed `TorrentMetrics` slices of `torrent_get` rows.

use crate::discovery::announcer::{AnnounceAttemptInfo, TrackerRunState};
use crate::peer::{PeerDirection, TransportKind};
use crate::session::actor::SessionActor;
use crate::torrent::TorrentId;
use crate::torrent::peers_stats::{
    TrackerAttempt, TrackerOperationStats, TrackerState, TrackerTierStats, desired_available,
};
use crate::torrent::state::{Activity, TorrentEntry};
use crate::view::torrent_nested::PeerView;
use crate::view::torrent_scalars::{TorrentMetrics, TrackerError};

use super::actor_view_metrics::Lazy;
use super::actor_view_row::missing_bytes;

#[derive(Default)]
pub(super) struct Scratch<'a> {
    availability: Vec<i8>,
    tracker_stats: Vec<TrackerTierStats>,
    error: Option<&'a str>,
    desired_available: u64,
    manual_announce_time: i64,
}

impl SessionActor {
    pub(super) fn has_sending_peer(&self, id: TorrentId) -> bool {
        let book = &self.network.book;
        book.torrent_peers(id)
            .iter()
            .any(|&pid| book.get(pid).is_some_and(|peer| peer.pieces.pending() > 0))
    }

    /// Returns `(has_local_error, has_tracker_error)` for this torrent.
    pub(in crate::session::actor) fn error_flags(&self, entry: &TorrentEntry) -> (bool, bool) {
        let announcer = &self.network.discovery.announcer;
        (
            entry.flags.local_error.is_some(),
            announcer.tracker_error(entry.torrent.info_hash).is_some(),
        )
    }

    pub(super) fn fill_scratch<'a>(
        &'a self,
        entry: &TorrentEntry,
        lazy: Lazy,
        scratch: &mut Scratch<'a>,
    ) {
        let hash = entry.torrent.info_hash;
        let announcer = &self.network.discovery.announcer;
        scratch.availability.clear();
        scratch.tracker_stats.clear();
        scratch.error = None;
        scratch.desired_available = 0;
        scratch.manual_announce_time = 0;
        if lazy.availability || lazy.desired {
            self.fill_piece_availability(entry, &mut scratch.availability);
        }
        if lazy.desired {
            scratch.desired_available = self.desired_for(entry, &scratch.availability);
        }
        if lazy.trackers {
            scratch
                .tracker_stats
                .extend(
                    announcer
                        .tracker_stats(hash)
                        .into_iter()
                        .map(|row| TrackerTierStats {
                            peers_in_last_announce: row
                                .last_announce
                                .as_ref()
                                .and_then(|a| a.peers),
                            id: row.id,
                            tier: row.tier,
                            announce_url: row.announce_url,
                            scrape_url: row.scrape_url,
                            host_and_port: row.host_and_port,
                            sitename: row.sitename,
                            backup: row.backup,
                            announce: TrackerOperationStats {
                                state: tracker_state(row.state),
                                next_at: row.next_at,
                                last: row.last_announce.map(announce_attempt),
                            },
                            scrape: TrackerOperationStats {
                                state: tracker_state(row.scrape_state),
                                next_at: row.next_scrape_at,
                                last: None,
                            },
                            seeders: row.seeders,
                            leechers: row.leechers,
                            downloads: row.downloads,
                            downloaders: row.downloaders,
                        }),
                );
        }
        if lazy.error {
            scratch.error = announcer.tracker_error(hash);
        }
        if lazy.announce_time {
            scratch.manual_announce_time = announcer.manual_announce_time(hash);
        }
    }

    /// Fill `out` with the connected peers of one torrent, reusing its heap allocation.
    pub(super) fn fill_peer_views<'a>(&'a self, id: TorrentId, out: &mut Vec<PeerView<'a>>) {
        out.clear();
        let book = &self.network.book;
        let ids = book.torrent_peers(id);
        if ids.is_empty() {
            return;
        }
        let now_ms = self.now_utp();
        for &pid in ids {
            let Some(peer) = book.get(pid) else {
                continue;
            };
            let have = peer.inbound.availability();
            let progress = if have.has_all() {
                1.0
            } else if have.size() == 0 {
                0.0
            } else {
                have.count() as f64 / have.size() as f64
            };
            let (down, up) = book.rates(pid, now_ms);
            out.push(PeerView {
                connection: peer.connection,
                wire: &peer.wire,
                peer_id: peer.peer_id,
                client_name: peer.client_name.as_str(),
                flag_str: peer_flags(peer),
                progress,
                encrypted: peer.encrypted,
                downloading_from: peer.pieces.pending() > 0,
                uploading_to: !peer.uploads.is_empty(),
                rate_to_client: down,
                rate_to_peer: up,
                bytes_to_peer: peer.bytes_to_peer,
                bytes_to_client: peer.bytes_to_client,
            });
        }
    }

    /// Point the borrowed metric slices at the scratch buffers and peer views.
    pub(super) fn apply_scratch<'a>(
        scratch: &'a Scratch<'a>,
        peers: &'a [PeerView<'a>],
        m: &mut TorrentMetrics<'a>,
    ) {
        m.availability = &scratch.availability;
        m.tracker_stats = &scratch.tracker_stats;
        m.peers = peers;
        m.desired_available = scratch.desired_available;
        m.manual_announce_time = scratch.manual_announce_time;
        if let Some(text) = scratch.error {
            m.error = TrackerError::Error(text);
        }
    }

    fn fill_piece_availability(&self, entry: &TorrentEntry, counts: &mut Vec<i8>) {
        let book = &self.network.book;
        let pieces = entry.torrent.blocks.piece_count() as usize;
        counts.clear();
        counts.resize(pieces, 0);
        for &pid in book.torrent_peers(entry.torrent.id) {
            let Some(peer) = book.get(pid) else { continue };
            let have = peer.inbound.availability();
            for (piece, slot) in counts.iter_mut().enumerate() {
                if have.test(piece) {
                    *slot = slot.saturating_add(1);
                }
            }
        }
    }

    fn desired_for(&self, entry: &TorrentEntry, availability: &[i8]) -> u64 {
        let torrent = &entry.torrent;
        let queue = &self.inbox.state.torrents.queue_cfg;
        let downloading = entry.activity(queue) == Activity::Download;
        let mut seen = tr_codec::bitfield::Bitfield::new(availability.len());
        for (piece, &n) in availability.iter().enumerate() {
            seen.set(piece, n > 0);
        }
        let missing = (0..torrent.blocks.piece_count())
            .filter(|&p| !torrent.checked_pieces.test(p as usize))
            .map(|p| (p as usize, u64::from(torrent.blocks.piece_size_at(p))));
        desired_available(
            downloading,
            false,
            Some(&seen),
            missing_bytes(torrent),
            missing,
        )
    }
}

fn announce_attempt(a: AnnounceAttemptInfo) -> TrackerAttempt {
    TrackerAttempt {
        started_at: a.started_at,
        finished_at: a.finished_at,
        result: a.result,
        succeeded: a.succeeded,
        timed_out: a.timed_out,
    }
}

fn tracker_state(state: TrackerRunState) -> TrackerState {
    match state {
        TrackerRunState::Inactive => TrackerState::Inactive,
        TrackerRunState::Waiting => TrackerState::Waiting,
        TrackerRunState::Queued => TrackerState::Queued,
        TrackerRunState::Active => TrackerState::Active,
    }
}

#[rustfmt::skip]
const PEER_FLAGS: [&str; 128] = [
    "K?", "K?T", "K?I", "K?IT", "K?E", "K?ET", "K?EI", "K?EIT",
    "K", "KT", "KI", "KIT", "KE", "KET", "KEI", "KEIT",
    "UK", "UKT", "UKI", "UKIT", "UKE", "UKET", "UKEI", "UKEIT",
    "uK", "uKT", "uKI", "uKIT", "uKE", "uKET", "uKEI", "uKEIT",
    "?", "?T", "?I", "?IT", "?E", "?ET", "?EI", "?EIT",
    "", "T", "I", "IT", "E", "ET", "EI", "EIT",
    "U", "UT", "UI", "UIT", "UE", "UET", "UEI", "UEIT",
    "u", "uT", "uI", "uIT", "uE", "uET", "uEI", "uEIT",
    "D?", "D?T", "D?I", "D?IT", "D?E", "D?ET", "D?EI", "D?EIT",
    "D", "DT", "DI", "DIT", "DE", "DET", "DEI", "DEIT",
    "DU", "DUT", "DUI", "DUIT", "DUE", "DUET", "DUEI", "DUEIT",
    "Du", "DuT", "DuI", "DuIT", "DuE", "DuET", "DuEI", "DuEIT",
    "d?", "d?T", "d?I", "d?IT", "d?E", "d?ET", "d?EI", "d?EIT",
    "d", "dT", "dI", "dIT", "dE", "dET", "dEI", "dEIT",
    "dU", "dUT", "dUI", "dUIT", "dUE", "dUET", "dUEI", "dUEIT",
    "du", "duT", "duI", "duIT", "duE", "duET", "duEI", "duEIT",
];

fn peer_flags(peer: &crate::session::on_peer::ActivePeer) -> &'static str {
    let wire = &peer.wire;
    let idx = (usize::from(wire.local_interested) << 6)
        | (usize::from(wire.remote_choking) << 5)
        | (usize::from(wire.remote_interested) << 4)
        | (usize::from(wire.local_choking) << 3)
        | (usize::from(peer.encrypted) << 2)
        | (usize::from(peer.connection.direction == PeerDirection::Inbound) << 1)
        | usize::from(peer.connection.transport == TransportKind::Utp);
    PEER_FLAGS.get(idx).copied().unwrap_or_default()
}

#[cfg(test)]
mod tests {
    use tr_codec::InfoHash;
    use tr_codec::metainfo::AnnounceList;

    use crate::discovery::TrackerErrorKind;
    use crate::discovery::announcer::{AnnounceEvent, AnnounceUpdate, TrackerFailure};
    use crate::seams::{ManualClock, RngMode};
    use crate::session::actor::actor_verify::post::memleak_tests::make_actor;
    use crate::torrent::{Torrent, TorrentId, state::TorrentEntry};

    #[tokio::test(flavor = "current_thread", start_paused = true)]
    async fn errored_count_includes_torrents_whose_every_tier_fails()
    -> Result<(), Box<dyn std::error::Error>> {
        let now = 200_000_000;
        let (mut actor, _tmp) = make_actor(&ManualClock::new(now), "errored")?;
        let mut rng = RngMode::Seeded(3);
        let list = AnnounceList::from_tiers(&[
            vec!["http://a.test/tr".into()],
            vec!["http://b.test/tr".into()],
        ]);
        // Healthy, one tier failing, every tier failing, and a local error on top of that.
        for (tag, failing) in [(1, 0), (2, 1), (3, 2), (4, 2)] {
            let hash = InfoHash::from_bytes([tag; 20]);
            let id = TorrentId(u64::from(tag));
            let torrent = Torrent::from_magnet(id, hash);
            let mut entry = TorrentEntry::new(torrent, "/dl".into(), None, 0);
            entry.flags.local_error = (tag == 4).then(|| "disk".into());
            actor.inbox.state.torrents.torrents.insert(id, entry);
            let ann = &mut actor.network.discovery.announcer;
            ann.register(hash, &list, now);
            ann.queue_event(hash, AnnounceEvent::Started, now);
            for due in ann.tick(now).announces {
                let result = if due.tier.tier < failing {
                    Err(TrackerFailure {
                        kind: TrackerErrorKind::InvalidResponse,
                    })
                } else {
                    Ok(AnnounceUpdate {
                        interval: 1800,
                        ..Default::default()
                    })
                };
                assert!(ann.finish_announce(&due, result, now, &mut rng));
            }
        }
        let counts = actor.torrent_counts();
        assert_eq!((counts.torrents_total, counts.torrents_errored), (4, 2));
        Ok(())
    }
}
