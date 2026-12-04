//! Upload completion and post-verify file naming.

use bytes::Bytes;

use crate::disk::ConfinedDir;
use crate::error::EngineError;
use crate::peer::{BlockRequest, PeerConnectionId};
use crate::session::io_faults::{IoFault, record_io_fault};
use crate::session::on_peer::PeerControl;
use crate::session::settings;
use crate::torrent::TorrentId;
use crate::torrent::completion::{file_complete, update_file_path};
use crate::torrent::storage_loc::{file_subpath, refresh_current_dir};

use super::{Completion, SessionActor, accepts_wire};
use crate::disk::DiskJobKind;

impl SessionActor {
    pub(in crate::session) fn read_upload(
        &mut self,
        peer: PeerConnectionId,
        torrent: TorrentId,
        request: BlockRequest,
    ) {
        if self.work.upload_queue.len() >= 4096 {
            return self.disconnect(peer);
        }
        self.work.upload_queue.push_back((peer, torrent, request));
        self.pump_uploads();
    }

    pub(in crate::session) fn finish_upload(
        &mut self,
        peer: PeerConnectionId,
        req: BlockRequest,
        res: Result<Bytes, EngineError>,
    ) {
        self.work
            .sub_upload_inflight(peer, 13 + req.length as usize);
        let Some(&id) = self.network.peers_by_id.get(&peer) else {
            return;
        };
        let torrents = &mut self.inbox.state.torrents.torrents;
        if !torrents.get(&id).is_some_and(accepts_wire) {
            return self.disconnect(peer);
        }
        let bytes = match res {
            Ok(bytes) => bytes,
            Err(EngineError::Io(e)) if e.kind() == std::io::ErrorKind::NotFound => {
                // The layout moved or is being relocated: drop this request, refresh the layout.
                self.invalidate_layout(id);
                return self.pump_uploads();
            }
            Err(error) => {
                let now = self.inbox.seams.clock.now_unix();
                if let Some(entry) = self.inbox.state.torrents.torrents.get_mut(&id) {
                    record_io_fault(entry, IoFault::Read, &error.to_string(), now);
                }
                self.work.close_torrent_files(id);
                self.touch_view();
                return self.disconnect(peer);
            }
        };
        let (o, now, state) = (self.wire_options(), self.now_utp(), &mut self.inbox.state);
        let mut c = PeerControl {
            manager: &mut self.network.manager,
            bandwidth: &mut state.bandwidth,
            pool: &mut state.blocks,
        };
        let book = &mut self.network.book;
        let queued = book.queue_upload(&mut c, peer, req, &bytes, o, now);
        // A request still held by the peer was neither sent nor released; drop the peer so
        // the upload slot cannot leak.
        let held = book.get(peer).is_some_and(|a| a.uploads.contains(&req));
        let gone = book.get(peer).is_none();
        if queued.is_ok() {
            let mono = self.now_utp();
            if let Some(e) = self.inbox.state.torrents.torrents.get_mut(&id) {
                e.flags.touch_activity_mono(mono);
            }
        }
        if queued.is_err() || gone {
            self.disconnect(peer);
        } else if held {
            if self.work.upload_queue.len() < 4096 {
                self.work.upload_queue.push_front((peer, id, req));
            } else {
                self.disconnect(peer);
            }
        }
        self.prune_utp_orphans();
    }

    /// Restores or strips `.part` suffixes after verification and refreshes cached layouts.
    pub(in crate::session) fn refresh_verified_paths(&mut self, id: TorrentId, _now: i64) {
        let profile = self.inbox.config.profile;
        let rename = settings::flag(
            &self.inbox.config.raw_settings,
            "rename_partial_files",
            true,
        );
        let Some(entry) = self.inbox.state.torrents.torrents.get(&id) else {
            return;
        };
        let Ok(Some(base)) = refresh_current_dir(entry, profile) else {
            return;
        };
        let renames: Vec<(std::path::PathBuf, bool)> = entry
            .torrent
            .file_pieces
            .as_ref()
            .map(|m| (0..m.file_count()).collect::<Vec<_>>())
            .unwrap_or_default()
            .into_iter()
            .filter_map(|f| {
                let path = file_subpath(entry, f)?;
                Some((
                    std::path::PathBuf::from(path),
                    file_complete(&entry.torrent, f),
                ))
            })
            .collect();
        self.inbox.state.open_files.close_torrent(id.0);
        self.work.close_torrent_files(id);
        let _ = self.work.disk(
            DiskJobKind::DurableWrite,
            move || -> Result<(), EngineError> {
                let root = ConfinedDir::open_root(&base, profile)?;
                for (path, complete) in &renames {
                    update_file_path(&root, path, *complete, rename, profile);
                }
                Ok(())
            },
            move |_| Completion::VerifiedPaths(id),
        );
    }
}
