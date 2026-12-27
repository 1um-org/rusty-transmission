//! Applies a hash-checked piece: blame for a bad one, have-broadcast and stamps for a good one.

use crate::session::on_io::on_piece_failed;
use crate::session::on_peer::PeerControl;
use crate::session::peer_strikes::StrikeReason;
use crate::session::scripts::CheckedPiece;
use crate::session::timers::{PieceSource, corrupt_source, sole};
use crate::torrent::verify::apply_piece_result;
use crate::torrent::{TorrentId, TorrentState};

use crate::session::actor::SessionActor;
use crate::session::actor::actor_peer::torrent_changed;

impl SessionActor {
    pub(in crate::session::actor) fn commit_piece(&mut self, checked: CheckedPiece) {
        let sources = self.work.piece_blame.take(checked.id, checked.piece);
        let culprit = sole(&sources);
        let plans = &mut self.network.dial.want_plans;
        crate::session::actor::actor_dial::clear_partial(plans, checked.id, checked.piece);
        let now = self.inbox.seams.clock.now_unix();
        let options = self.wire_options();
        let ms = self.now_utp();
        let state = &mut self.inbox.state;
        let Some(entry) = state.torrents.torrents.get_mut(&checked.id).filter(|e| {
            !e.flags.is_deleting && !matches!(e.torrent.state, TorrentState::Relocating(_))
        }) else {
            return;
        };
        let piece_bytes = u64::from(entry.torrent.blocks.piece_size_at(checked.piece));
        let telemetry = self.network.manager.telemetry_mut();
        telemetry.note_piece_hash(checked.passed, piece_bytes);
        if !checked.passed {
            telemetry.note_corrupt_source(corrupt_source(culprit), piece_bytes);
        }
        let ws = &mut self.work.webseeds;
        ws.piece_checked(&entry.torrent, culprit, checked.passed);
        if !checked.passed {
            let _ = on_piece_failed(entry, checked.piece, now);
            if culprit.is_none() {
                let (id, piece, hashes) = (checked.id, checked.piece, checked.block_hashes);
                let blame = &mut self.work.piece_blame;
                blame.keep_failed(id, piece, sources, hashes);
            }
            if matches!(culprit, Some(PieceSource::Webseed { .. })) {
                return;
            }
            let ann = &mut self.network.discovery.announcer;
            ann.corrupt(entry.torrent.info_hash, piece_bytes);
            if let Some(PieceSource::Peer(ip)) = culprit {
                self.strike_ip(ip, StrikeReason::PieceHash);
            }
            return;
        }
        apply_piece_result(&mut entry.torrent, checked.piece, true);
        for &(file, stamp) in &checked.files {
            crate::torrent::state::record_file_stamp(entry, file, stamp);
            let mtimes = &mut entry.resume.mtimes;
            mtimes.resize(mtimes.len().max(file + 1), 0);
            if let Some(slot) = mtimes.get_mut(file) {
                *slot = stamp.mtime;
            }
        }
        entry.flags.mark_dirty(&mut entry.torrent);
        entry.torrent.mark_changed(now);
        let updated: Vec<_> = checked
            .files
            .iter()
            .filter_map(|&(f, _)| {
                crate::torrent::storage_loc::file_subpath(entry, f)
                    .map(|p| (f, std::path::PathBuf::from(p)))
            })
            .collect();
        let mut control = PeerControl {
            manager: &mut self.network.manager,
            bandwidth: &mut state.bandwidth,
            pool: &mut state.blocks,
        };
        let book = &mut self.network.book;
        let _ = book.broadcast_have(&mut control, checked.id, checked.piece, options, ms);
        self.prune_utp_orphans();
        if !updated.is_empty() {
            self.work.close_torrent_files(checked.id);
            if let Some(ready) = self.network.layouts.get_mut(&checked.id) {
                for (f, p) in updated {
                    if let Some(slot) = ready.paths.get_mut(f) {
                        *slot = p;
                    }
                }
            }
        }
        self.publish(torrent_changed(checked.id));
        self.punish_bad_blocks(checked.id, checked.piece, &checked.block_hashes);
    }

    /// Strikes the peers and pauses the webseeds whose blocks of an earlier failed copy differ
    /// from the good one.
    fn punish_bad_blocks(&mut self, id: TorrentId, piece: u32, good: &[[u8; 20]]) {
        for source in self.work.piece_blame.resolve(id, piece, good) {
            if let PieceSource::Peer(ip) = source {
                self.strike_ip(ip, StrikeReason::PieceHash);
            } else if let Some(entry) = self.inbox.state.torrents.torrents.get(&id) {
                let ws = &mut self.work.webseeds;
                ws.piece_checked(&entry.torrent, Some(source), false);
            }
        }
    }
}
