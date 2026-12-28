#![forbid(unsafe_code)]

//! Finish a BEP 9 exchange without moving live torrent state into a worker.

use crate::peer::wire::WireOptions;
use bytes::Bytes;
use tr_codec::InfoHash;
use tr_codec::metainfo::TorrentMetainfo;
use tr_codec::wire::ltep::UtMetadata;

use crate::discovery::announcer::AnnounceEvent;
use crate::disk::{ConfinedDir, DiskJobKind};
use crate::error::{EngineError, TorrentError};
use crate::peer::PeerConnectionId;
use crate::session::on_io::MetadataServeDone;
use crate::session::on_peer::{PeerControl, effective_peer_limit};
use crate::session::peer_strikes::StrikeReason;
use crate::stats::telemetry::DisconnectReason;
use crate::torrent::magnet_dl::MagnetDownload;
use crate::torrent::state::{TorrentEntry, is_complete};
use crate::torrent::{Torrent, TorrentId, TorrentState};

use super::actor_peer::torrent_changed;
use super::actor_persist::Completion;
use super::{SessionActor, accepts_wire};

#[path = "actor_metadata_fail.rs"]
mod fail;
#[path = "actor_metadata_retry.rs"]
mod retry;

#[derive(Clone, Copy)]
pub(in crate::session::actor) struct MetadataKey {
    pub(in crate::session::actor) peer: Option<PeerConnectionId>,
    pub(in crate::session::actor) torrent: TorrentId,
    pub(in crate::session::actor) hash: InfoHash,
    pub(in crate::session::actor) generation: u64,
    pub(in crate::session::actor) size: u32,
}

pub(in crate::session::actor) struct MetadataInstallDone {
    pub(in crate::session::actor) key: MetadataKey,
    pub(in crate::session::actor) result: Result<MetadataResult, EngineError>,
}

pub(in crate::session::actor) enum MetadataDiskDone {
    Install(Box<MetadataInstallDone>),
    Serve(MetadataServeDone),
}

pub(in crate::session::actor) struct MetadataResult {
    pub(in crate::session::actor) download: MagnetDownload,
    pub(in crate::session::actor) metainfo: Result<TorrentMetainfo, TorrentError>,
}

impl SessionActor {
    pub(super) fn try_stage_metadata(
        &mut self,
        peer: PeerConnectionId,
        torrent: TorrentId,
        piece: u32,
        total_size: u32,
        bytes: Bytes,
    ) -> Result<bool, EngineError> {
        if self.work.ownership.slot_taken(&torrent)
            || self.network.peers_by_id.get(&peer) != Some(&torrent)
        {
            return Ok(false);
        }
        let torrents = &self.inbox.state.torrents.torrents;
        let Some(entry) = torrents
            .get(&torrent)
            .filter(|e| accepts_wire(e) && !e.torrent.has_metadata())
        else {
            return Ok(false);
        };
        let key = MetadataKey {
            peer: Some(peer),
            torrent,
            hash: entry.torrent.info_hash,
            generation: entry.torrent.verify_generation,
            size: total_size,
        };
        let (now_ms, peer_ip) = (
            self.now_utp(),
            self.network
                .book
                .get(peer)
                .map(|a| a.connection.addr.socket_addr().ip()),
        );
        let Some((_, download)) = self
            .network
            .metadata
            .get_mut(&torrent)
            .filter(|(s, _)| *s == total_size)
        else {
            return Ok(false);
        };
        let before = download.percent();
        let complete = match download.accept_piece_at(piece as usize, &bytes, now_ms) {
            // A download left complete by a refused reserve is retried on the next piece.
            Ok(done) => {
                if let Some(ip) = peer_ip.filter(|_| download.percent() > before) {
                    download.note_contributor(peer.0, ip);
                }
                done || download.percent() >= 1.0
            }
            Err(error) => {
                log::debug!("metadata piece rejected: {error}");
                self.strike_peer(peer, StrikeReason::Metadata);
                self.disconnect_with(peer, DisconnectReason::ProtocolError);
                return Ok(false);
            }
        };
        if !complete {
            return Ok(true);
        }
        if self.work.admit().is_err() {
            // Completed metadata stays staged; the next piece or tick retries.
            return Ok(true);
        }
        self.submit_metadata(torrent, key)
    }

    pub(super) fn finish_metadata(&mut self, done: MetadataDiskDone) {
        let MetadataDiskDone::Install(install) = done else {
            if let MetadataDiskDone::Serve(done) = done {
                self.finish_serve_metadata(done);
            }
            return;
        };
        let MetadataInstallDone { key, result } = *install;
        self.work.ownership.release_job(&key.torrent);
        self.pump_layouts();
        let entry = self.inbox.state.torrents.torrents.get(&key.torrent);
        if !entry.is_some_and(|e| current_metadata(e, key)) {
            return;
        }
        let MetadataResult { download, metainfo } = match result {
            Ok(result) => result,
            Err(error) => {
                log::warn!("metadata disk job failed: {error}");
                if self
                    .inbox
                    .state
                    .torrents
                    .torrents
                    .get(&key.torrent)
                    .is_some_and(accepts_wire)
                {
                    self.restart_metadata(key);
                }
                if let Some(p) = key.peer {
                    self.disconnect_with(p, DisconnectReason::IoError);
                }
                return;
            }
        };
        let metainfo = match metainfo {
            Ok(metainfo) => metainfo,
            Err(error) => {
                self.on_metadata_install_error(key, &download, &error);
                return;
            }
        };
        let Some(entry) = self.inbox.state.torrents.torrents.get_mut(&key.torrent) else {
            return;
        };
        let (name, is_private) = (metainfo.name.clone(), metainfo.is_private);
        let mut trackers = metainfo.announce_list.clone();
        if !is_private {
            crate::session::settings::merge_default_trackers(
                &self.inbox.config.raw_settings,
                &mut trackers,
                false,
            );
        }
        if let Err(error) = entry.torrent.apply_metainfo(metainfo) {
            log::warn!("metadata completion could not update the torrent: {error}");
            if let Some(p) = key.peer {
                self.disconnect_with(p, DisconnectReason::ProtocolError);
            }
            return;
        }
        entry.resume.name = Some(name);
        fail::on_installed(entry);
        let now = self.inbox.seams.clock.now_unix();
        entry.mark_edited(now);
        let done = is_complete(&entry.torrent);
        let running = entry.torrent.state == TorrentState::Running;
        let peer_limit = effective_peer_limit(entry, &self.inbox.config.raw_settings);
        self.inbox.state.magnets.remove(&key.hash);
        let peers: Vec<_> = self
            .network
            .peers_by_id
            .iter()
            .filter_map(|(&p, &t)| (t == key.torrent).then_some(p))
            .collect();
        peers
            .into_iter()
            .for_each(|p| self.disconnect_with(p, DisconnectReason::StopOrShutdown));
        let mgr = &mut self.network.manager;
        if is_private {
            mgr.remove_torrent(key.torrent);
        }
        mgr.register_torrent(key.torrent, Some(peer_limit));
        mgr.set_torrent_state(key.torrent, running, done);
        if is_private {
            self.on_private_metadata_installed(key.torrent, key.hash);
        } else {
            self.reconcile_dht();
        }
        if running && is_private {
            // The magnet announced under the per-run identity; drop that row where it was made.
            let magnet = (self.network.peer_id.0, self.network.tracker_key);
            let ann = &mut self.network.discovery.announcer;
            ann.register_retiring(key.hash, &trackers, magnet, now);
            self.cancel_superseded_connects();
        } else {
            let ann = &mut self.network.discovery.announcer;
            ann.register(key.hash, &trackers, now);
        }
        let ann = &mut self.network.discovery.announcer;
        if running && !ann.is_running(key.hash) {
            ann.queue_event(key.hash, AnnounceEvent::Started, now);
        }
        self.prepare_layout(key.torrent);
        self.verify_installed(key.torrent, now);
        self.publish(torrent_changed(key.torrent));
    }
}

fn finalize(mut download: MagnetDownload, key: MetadataKey, dir: &ConfinedDir) -> MetadataResult {
    let torrent = Torrent::from_magnet(key.torrent, key.hash);
    let mut entry = TorrentEntry::new(torrent, String::new(), None, 0);
    let metainfo = download.finish(&mut entry, dir).and_then(|()| {
        let missing = || TorrentError::InvalidMetadata("missing completed metainfo".into());
        entry.torrent.metainfo.take().ok_or_else(missing)
    });
    MetadataResult { download, metainfo }
}

fn current_metadata(entry: &TorrentEntry, key: MetadataKey) -> bool {
    entry.torrent.id == key.torrent
        && entry.torrent.info_hash == key.hash
        && entry.torrent.verify_generation == key.generation
        && !entry.flags.is_deleting
        && !entry.torrent.has_metadata()
}

impl SessionActor {
    pub(super) fn send_metadata_msg(
        &mut self,
        peer: PeerConnectionId,
        msg: UtMetadata<'_>,
        options: WireOptions,
        now: u64,
    ) -> Result<(), EngineError> {
        let s = &mut self.inbox.state;
        let mut ctl = PeerControl {
            manager: &mut self.network.manager,
            bandwidth: &mut s.bandwidth,
            pool: &mut s.blocks,
        };
        let sent = self
            .network
            .book
            .queue_metadata(&mut ctl, peer, msg, options, now)?;
        if !sent {
            self.disconnect_with(peer, DisconnectReason::ChokeOrLimit);
        }
        Ok(())
    }
}

#[cfg(test)]
mod metadata_session_tests {
    use super::*;

    #[test]
    fn completion_is_current_unless_deleting_or_mismatched_generation() {
        let (peer, hash) = (PeerConnectionId(1), InfoHash::from_bytes([7; 20]));
        let key = MetadataKey {
            peer: Some(peer),
            torrent: TorrentId(4),
            hash,
            generation: 9,
            size: 16,
        };
        let torrent = Torrent::from_magnet(key.torrent, key.hash);
        let mut entry = TorrentEntry::new(torrent, String::new(), None, 0);
        entry.torrent.verify_generation = key.generation;
        assert!(current_metadata(&entry, key));
        entry.torrent.state = TorrentState::Queued;
        assert!(current_metadata(&entry, key));
        entry.torrent.state = TorrentState::Running;
        assert!(current_metadata(&entry, key));
        entry.flags.is_deleting = true;
        assert!(!current_metadata(&entry, key));
        entry.flags.is_deleting = false;
        entry.torrent.verify_generation += 1;
        assert!(!current_metadata(&entry, key));
    }
}
