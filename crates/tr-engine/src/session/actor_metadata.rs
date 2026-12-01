#![forbid(unsafe_code)]

//! Finish a BEP 9 exchange without moving live torrent state into a worker.

use crate::peer::wire::WireOptions;
use crate::session::on_peer::PeerControl;
use bytes::Bytes;
use tr_codec::InfoHash;
use tr_codec::metainfo::TorrentMetainfo;
use tr_codec::wire::ltep::UtMetadata;

use crate::disk::{ConfinedDir, DiskJobKind};
use crate::error::{EngineError, TorrentError};
use crate::peer::PeerConnectionId;
use crate::session::cmd_torrent::command_error;
use crate::torrent::magnet_dl::MagnetDownload;
use crate::torrent::state::{TorrentEntry, is_complete};
use crate::torrent::{Torrent, TorrentId};

use super::actor_peer::torrent_changed;
use super::actor_persist::Completion;
use super::{SessionActor, accepts_wire};

#[derive(Clone, Copy)]
struct MetadataKey {
    peer: PeerConnectionId,
    torrent: TorrentId,
    hash: InfoHash,
    generation: u64,
    size: u32,
}

pub(super) struct MetadataDiskDone {
    key: MetadataKey,
    result: Result<MetadataResult, EngineError>,
}

struct MetadataResult {
    download: MagnetDownload,
    metainfo: Result<TorrentMetainfo, TorrentError>,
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
        if self.work.torrent_jobs.contains(&torrent)
            || self.network.peers_by_id.get(&peer) != Some(&torrent)
        {
            return Ok(false);
        }
        let Some(entry) = self
            .inbox
            .state
            .torrents
            .torrents
            .get(&torrent)
            .filter(|entry| accepts_wire(entry) && !entry.torrent.has_metadata())
        else {
            return Ok(false);
        };
        let key = MetadataKey {
            peer,
            torrent,
            hash: entry.torrent.info_hash,
            generation: entry.torrent.verify_generation,
            size: total_size,
        };
        let Some((size, download)) = self.network.metadata.get_mut(&torrent) else {
            return Ok(false);
        };
        if *size != total_size {
            return Ok(false);
        }
        let complete = match download.accept_piece(piece as usize, &bytes) {
            Ok(complete) => complete,
            Err(error) => {
                log::debug!("metadata piece rejected: {error}");
                self.disconnect(peer);
                return Ok(false);
            }
        };
        if !complete {
            return Ok(true);
        }
        if self.work.reserve().is_err() {
            download.reset().map_err(command_error)?;
            return Ok(true);
        }
        let dir = self.inbox.state.dirs.torrents.try_clone()?;
        let Some((_, download)) = self.network.metadata.remove(&torrent) else {
            return Ok(false);
        };
        let submitted = self.work.disk(
            DiskJobKind::DurableWrite,
            move || finalize(download, key, &dir),
            move |result| Completion::Metadata(Box::new(MetadataDiskDone { key, result })),
        );
        if let Err(error) = submitted {
            log::debug!("metadata finalization deferred: {error}");
            self.restart_metadata(key);
            return Ok(true);
        }
        self.work.torrent_jobs.insert(torrent);
        Ok(false)
    }

    pub(super) fn finish_metadata(&mut self, done: MetadataDiskDone) {
        let MetadataDiskDone { key, result } = done;
        self.work.torrent_jobs.remove(&key.torrent);
        let active = self
            .inbox
            .state
            .torrents
            .torrents
            .get(&key.torrent)
            .is_some_and(|entry| current_metadata(entry, key));
        if !active {
            return;
        }
        let MetadataResult {
            mut download,
            metainfo,
        } = match result {
            Ok(result) => result,
            Err(error) => {
                log::warn!("metadata disk job failed: {error}");
                self.restart_metadata(key);
                self.disconnect(key.peer);
                return;
            }
        };
        let metainfo = match metainfo {
            Ok(metainfo) => metainfo,
            Err(error) => {
                log::debug!("metadata installation failed: {error}");
                if download.reset().is_ok() {
                    self.network
                        .metadata
                        .insert(key.torrent, (key.size, download));
                }
                self.disconnect(key.peer);
                return;
            }
        };
        let Some(entry) = self.inbox.state.torrents.torrents.get_mut(&key.torrent) else {
            return;
        };
        let name = metainfo.name.clone();
        let trackers = metainfo.announce_list.clone();
        let is_private = metainfo.is_private;
        if let Err(error) = entry.torrent.apply_metainfo(metainfo) {
            log::warn!("metadata completion could not update the torrent: {error}");
            self.disconnect(key.peer);
            return;
        }
        entry.resume.name = Some(name);
        let now = self.inbox.seams.clock.now_unix();
        entry.mark_edited(now);
        let done = is_complete(&entry.torrent);
        let peer_limit = entry.resume.max_peers.map(usize::from);
        self.inbox.state.magnets.remove(&key.hash);
        let peers: Vec<_> = self
            .network
            .peers_by_id
            .iter()
            .filter_map(|(&peer, &torrent)| (torrent == key.torrent).then_some(peer))
            .collect();
        for peer in peers {
            self.disconnect(peer);
        }
        if is_private {
            self.network.manager.remove_torrent(key.torrent);
        }
        self.network
            .manager
            .register_torrent(key.torrent, peer_limit);
        self.network
            .manager
            .set_torrent_state(key.torrent, true, done);
        let announcer = &mut self.network.discovery.announcer;
        announcer.register(key.hash, &trackers, now);
        announcer.queue_event(
            key.hash,
            crate::discovery::announcer::AnnounceEvent::Started,
            now,
        );
        self.prepare_layout(key.torrent);
        self.publish(torrent_changed(key.torrent));
    }

    fn restart_metadata(&mut self, key: MetadataKey) {
        if let Some(magnet) = self.inbox.state.magnets.get(&key.hash)
            && let Ok(download) = MagnetDownload::new(magnet.clone(), key.size as usize)
        {
            self.network
                .metadata
                .insert(key.torrent, (key.size, download));
        }
    }
}

fn finalize(mut download: MagnetDownload, key: MetadataKey, dir: &ConfinedDir) -> MetadataResult {
    let torrent = Torrent::from_magnet(key.torrent, key.hash);
    let mut entry = TorrentEntry::new(torrent, String::new(), None, 0);
    let metainfo = download.finish(&mut entry, dir).and_then(|()| {
        entry
            .torrent
            .metainfo
            .take()
            .ok_or_else(|| TorrentError::InvalidMetadata("missing completed metainfo".into()))
    });
    MetadataResult { download, metainfo }
}

fn current_metadata(entry: &TorrentEntry, key: MetadataKey) -> bool {
    entry.torrent.id == key.torrent
        && entry.torrent.info_hash == key.hash
        && entry.torrent.verify_generation == key.generation
        && accepts_wire(entry)
        && !entry.torrent.has_metadata()
}

impl SessionActor {
    pub(super) fn request_metadata(
        &mut self,
        peer: PeerConnectionId,
        torrent: TorrentId,
        options: WireOptions,
        now: u64,
    ) -> Result<(), EngineError> {
        let current = self.inbox.seams.clock.now_unix();
        let Some((_, download)) = self.network.metadata.get_mut(&torrent) else {
            return Ok(());
        };
        let Some(piece) = download
            .next_request(current)
            .and_then(|p| u32::try_from(p).ok())
        else {
            return Ok(());
        };
        let Some(active) = self.network.book.get(peer) else {
            return Ok(());
        };
        let Some(frame) = active.wire.encode_metadata(UtMetadata::Request { piece })? else {
            return Ok(());
        };
        let state = &mut self.inbox.state;
        let mut control = PeerControl {
            manager: &mut self.network.manager,
            bandwidth: &mut state.bandwidth,
            pool: &mut state.blocks,
        };
        if !self
            .network
            .book
            .queue_extension(&mut control, peer, &frame, options, now)?
        {
            self.disconnect(peer);
        }
        Ok(())
    }
}

#[cfg(test)]
mod metadata_session_tests {
    use crate::torrent::TorrentState;

    use super::*;

    #[test]
    fn completion_is_current_only_for_the_matching_running_generation() {
        let key = MetadataKey {
            peer: PeerConnectionId(1),
            torrent: TorrentId(4),
            hash: InfoHash::from_bytes([7; 20]),
            generation: 9,
            size: 16,
        };
        let torrent = Torrent::from_magnet(key.torrent, key.hash);
        let mut entry = TorrentEntry::new(torrent, String::new(), None, 0);
        entry.torrent.verify_generation = key.generation;
        assert!(!current_metadata(&entry, key));
        entry.torrent.state = TorrentState::Running;
        assert!(current_metadata(&entry, key));
        entry.torrent.verify_generation += 1;
        assert!(!current_metadata(&entry, key));
    }
}
