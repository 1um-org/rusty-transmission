//! Owned scratch data backing the borrowed `TorrentMetrics` slices of `torrent_get` rows.

use crate::discovery::announcer::TrackerRunState;
use crate::peer::{PeerConnectionId, PeerDirection, TransportKind};
use crate::session::actor::SessionActor;
use crate::torrent::peers_stats::{
    TrackerOperationStats, TrackerState, TrackerTierStats, desired_available,
};
use crate::torrent::state::{Activity, TorrentEntry};
use crate::view::torrent_nested::PeerView;
use crate::view::torrent_scalars::{TorrentMetrics, TrackerError};

use super::actor_view_metrics::Lazy;
use super::actor_view_row::missing_bytes;

#[derive(Default)]
pub(super) struct Scratch {
    availability: Vec<i8>,
    tracker_stats: Vec<TrackerTierStats>,
    error: Option<String>,
    desired_available: u64,
    manual_announce_time: i64,
    flags: Vec<(PeerConnectionId, String)>,
}

impl SessionActor {
    pub(super) fn view_scratches(&self, slice: &[&TorrentEntry], lazy: Lazy) -> Vec<Scratch> {
        slice
            .iter()
            .map(|entry| self.view_scratch(entry, lazy))
            .collect()
    }

    pub(super) fn peer_view_rows<'a>(&'a self, scratch: &'a [Scratch]) -> Vec<Vec<PeerView<'a>>> {
        scratch.iter().map(|s| self.peer_views(s)).collect()
    }

    fn view_scratch(&self, entry: &TorrentEntry, lazy: Lazy) -> Scratch {
        let id = entry.torrent.id;
        let hash = entry.torrent.info_hash;
        let announcer = &self.network.discovery.announcer;
        let mut scratch = Scratch::default();
        if lazy.availability || lazy.desired {
            scratch.availability = self.piece_availability(entry);
        }
        if lazy.desired {
            scratch.desired_available = self.desired_for(entry, &scratch.availability);
        }
        if lazy.trackers {
            scratch.tracker_stats = announcer
                .tracker_stats(hash)
                .into_iter()
                .map(|row| TrackerTierStats {
                    id: row.id,
                    tier: row.tier,
                    announce_url: row.announce_url,
                    scrape_url: row.scrape_url,
                    host_and_port: row.host_and_port,
                    sitename: row.sitename,
                    backup: row.backup,
                    announce: TrackerOperationStats {
                        state: match row.state {
                            TrackerRunState::Inactive => TrackerState::Inactive,
                            TrackerRunState::Waiting => TrackerState::Waiting,
                            TrackerRunState::Queued => TrackerState::Queued,
                            TrackerRunState::Active => TrackerState::Active,
                        },
                        next_at: row.next_at,
                        last: None,
                    },
                    seeders: row.seeders,
                    leechers: row.leechers,
                    downloads: row.downloads,
                    downloaders: row.downloaders,
                    ..TrackerTierStats::default()
                })
                .collect();
        }
        if lazy.error {
            scratch.error = announcer.tracker_error(hash).map(str::to_owned);
        }
        if lazy.announce_time {
            scratch.manual_announce_time = announcer.manual_announce_time(hash);
        }
        if lazy.peers {
            let book = &self.network.book;
            for &pid in book.torrent_peers(id) {
                if let Some(peer) = book.get(pid) {
                    scratch.flags.push((pid, peer_flags(peer)));
                }
            }
        }
        scratch
    }

    /// Peers of one torrent, borrowing their flag strings from `scratch`.
    pub(super) fn peer_views<'a>(&'a self, scratch: &'a Scratch) -> Vec<PeerView<'a>> {
        let book = &self.network.book;
        let now_ms = self.now_utp();
        scratch
            .flags
            .iter()
            .filter_map(|(pid, flags)| {
                let peer = book.get(*pid)?;
                let have = peer.inbound.availability();
                let progress = if have.has_all() {
                    1.0
                } else if have.size() == 0 {
                    0.0
                } else {
                    have.count() as f64 / have.size() as f64
                };
                let (down, up) = book.rates(*pid, now_ms);
                Some(PeerView {
                    connection: peer.connection,
                    wire: &peer.wire,
                    peer_id: peer.peer_id,
                    client_name: "",
                    flag_str: flags.as_str(),
                    progress,
                    encrypted: peer.encrypted,
                    downloading_from: peer.pieces.pending() > 0,
                    uploading_to: !peer.uploads.is_empty(),
                    rate_to_client: down,
                    rate_to_peer: up,
                    bytes_to_peer: 0,
                    bytes_to_client: 0,
                })
            })
            .collect()
    }

    /// Point the borrowed metric slices at the scratch buffers and peer views.
    pub(super) fn apply_scratch<'a>(
        scratch: &'a Scratch,
        peers: &'a [PeerView<'a>],
        m: &mut TorrentMetrics<'a>,
    ) {
        m.availability = &scratch.availability;
        m.tracker_stats = &scratch.tracker_stats;
        m.peers = peers;
        m.desired_available = scratch.desired_available;
        m.manual_announce_time = scratch.manual_announce_time;
        if let Some(text) = scratch.error.as_deref() {
            m.error = TrackerError::Error(text);
        }
    }

    fn piece_availability(&self, entry: &TorrentEntry) -> Vec<i8> {
        let book = &self.network.book;
        let pieces = entry.torrent.blocks.piece_count() as usize;
        let mut counts = vec![0i8; pieces];
        for &pid in book.torrent_peers(entry.torrent.id) {
            let Some(peer) = book.get(pid) else { continue };
            let have = peer.inbound.availability();
            for (piece, slot) in counts.iter_mut().enumerate() {
                if have.test(piece) {
                    *slot = slot.saturating_add(1);
                }
            }
        }
        counts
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

fn peer_flags(peer: &crate::session::on_peer::ActivePeer) -> String {
    let (wire, mut out) = (&peer.wire, String::new());
    let mut push = |on: bool, c: char| {
        if on {
            out.push(c);
        }
    };
    push(wire.local_interested && !wire.remote_choking, 'D');
    push(wire.local_interested && wire.remote_choking, 'd');
    push(wire.remote_interested && !wire.local_choking, 'U');
    push(wire.remote_interested && wire.local_choking, 'u');
    push(!wire.local_interested && !wire.remote_choking, 'K');
    push(!wire.remote_interested && !wire.local_choking, '?');
    push(peer.encrypted, 'E');
    push(peer.connection.direction == PeerDirection::Inbound, 'I');
    push(peer.connection.transport == TransportKind::Utp, 'T');
    out
}
