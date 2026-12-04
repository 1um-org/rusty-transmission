//! Upload read scheduling against cached torrent layouts.

use bytes::Bytes;

use crate::disk::ConfinedDir;
use crate::disk::DiskJobKind;
use crate::disk::cache::{BlockStorage, TorrentDiskIo, TorrentFileLayout};
use crate::disk::open_files::OpenFiles;
use crate::error::EngineError;
use crate::peer::wire::outbound::PEER_UPLOAD_CAP;
use tr_codec::json::Value;

use super::{Completion, SessionActor, WORK_CAPACITY, accepts_wire};

impl SessionActor {
    pub(in crate::session) fn pump_uploads(&mut self) {
        let mut deferred = Vec::new();
        while !self.work.closing && self.work.pending + 8 < WORK_CAPACITY {
            let Some((peer, torrent, req)) = self.work.upload_queue.pop_front() else {
                break;
            };
            let ok = self.network.peers_by_id.get(&peer) == Some(&torrent)
                && self
                    .network
                    .book
                    .get(peer)
                    .is_some_and(|a| a.uploads.contains(&req));
            if !ok {
                continue;
            }
            let frame_len = 13 + req.length as usize;
            let peer_used = (self.network.book.peer_upload_backlog(peer))
                .saturating_add(self.work.upload_inflight_for(peer));
            let global_avail = (self.network.book.upload_credit_available())
                .saturating_sub(self.work.upload_inflight_total());
            if peer_used.saturating_add(frame_len) > PEER_UPLOAD_CAP || global_avail < frame_len {
                deferred.push((peer, torrent, req));
                continue;
            }
            let Some(entry) = self
                .inbox
                .state
                .torrents
                .torrents
                .get(&torrent)
                .filter(|e| accepts_wire(e))
            else {
                continue;
            };
            let Some(layout) = self.network.layouts.get(&torrent).cloned() else {
                deferred.push((peer, torrent, req));
                continue;
            };
            let profile = self.inbox.config.profile;
            let offset =
                entry.torrent.blocks.byte_span_for_piece(req.piece).begin + u64::from(req.offset);
            let submitted = self.work.disk(
                DiskJobKind::Read,
                move || -> Result<Bytes, EngineError> {
                    let root = ConfinedDir::open_root(&layout.root_path, profile)?;
                    let mut files = OpenFiles::new();
                    let resolve = |_| {
                        Some(TorrentFileLayout {
                            root: &root,
                            file_pieces: &layout.file_pieces,
                            paths: &layout.paths,
                            preallocation: layout.preallocation,
                            profile,
                        })
                    };
                    let mut buf = vec![0; req.length as usize];
                    TorrentDiskIo {
                        open_files: &mut files,
                        resolve,
                    }
                    .read_torrent_bytes(torrent.0, offset, &mut buf)?;
                    Ok(Bytes::from(buf))
                },
                move |r| Completion::Upload(peer, req, r.and_then(std::convert::identity)),
            );
            if submitted.is_err() {
                self.work.upload_queue.push_front((peer, torrent, req));
                break;
            }
            self.work.add_upload_inflight(peer, frame_len);
        }
        self.work.upload_queue.extend(deferred);
    }
}

impl SessionActor {
    pub(in crate::session) fn invalidate_layout(&mut self, id: crate::torrent::TorrentId) {
        self.network.layouts.remove(&id);
        self.prepare_layout(id);
    }

    /// Relocates a finished torrent out of the incomplete directory.
    pub(super) fn start_completion_move(
        &mut self,
        hash: tr_codec::InfoHash,
        dest: std::path::PathBuf,
    ) {
        let mut args = Value::Object(Default::default());
        if let Value::Object(map) = &mut args {
            let ids = Value::Array(vec![Value::String(hash.to_hex())]);
            map.insert("ids".into(), ids);
            let loc = Value::String(dest.to_string_lossy().into_owned());
            map.insert("location".into(), loc);
            map.insert("move".into(), Value::Bool(true));
        }
        let (reply, _) = tokio::sync::oneshot::channel();
        self.set_location(args, reply);
    }
}
