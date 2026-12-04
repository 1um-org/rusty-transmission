//! Upload completion and post-verify file naming.

use bytes::Bytes;

use crate::disk::ConfinedDir;
use crate::error::EngineError;
use crate::peer::{BlockRequest, PeerConnectionId};
use crate::session::io_faults::{IoFault, record_io_fault};
use crate::session::on_peer::PeerControl;
use crate::session::settings;
use crate::torrent::TorrentId;
use crate::torrent::completion::{Completeness, file_complete, update_file_path};
use crate::torrent::storage_loc::{file_subpath, find_file, refresh_current_dir};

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
        // A paused checksum-only check must leave untouched user files alone.
        let untouched = entry.resume.downloaded.unwrap_or(0) == 0 && !entry.flags.start_when_stable;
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
            .filter(|(_, complete)| *complete || !untouched)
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

impl SessionActor {
    /// Records on-disk mtimes of verified complete files so restarts do not misjudge tampering.
    pub(in crate::session) fn record_verified_mtimes(&mut self, id: TorrentId) {
        use std::os::unix::fs::MetadataExt;
        let profile = self.inbox.config.profile;
        let Some(entry) = self.inbox.state.torrents.torrents.get_mut(&id) else {
            return;
        };
        let Ok(Some(base)) = refresh_current_dir(entry, profile) else {
            return;
        };
        let Ok(root) = ConfinedDir::open_root(&base, profile) else {
            return;
        };
        let count = entry
            .torrent
            .file_pieces
            .as_ref()
            .map_or(0, |m| m.file_count());
        let mut mtimes = std::mem::take(&mut entry.resume.mtimes);
        mtimes.resize(count, 0);
        let mut changed = false;
        for (f, slot) in mtimes.iter_mut().enumerate() {
            if !file_complete(&entry.torrent, f) {
                continue;
            }
            let Some(sub) = file_subpath(entry, f) else {
                continue;
            };
            let Ok(Some(found)) = find_file(&root, std::path::Path::new(sub), profile) else {
                continue;
            };
            let opts = crate::disk::FileOpenOptions::new(nix::fcntl::OFlag::O_RDONLY, 0);
            if let Ok((file, _)) = root.open_file(&found, opts, profile)
                && let Ok(meta) = file.metadata()
                && *slot != meta.mtime()
            {
                *slot = meta.mtime();
                changed = true;
            }
        }
        entry.resume.mtimes = mtimes;
        if changed {
            entry.flags.mark_dirty(&mut entry.torrent);
        }
    }

    /// Leech unless a completion date already exists, so verify never rewrites it.
    pub(in crate::session) fn previous_completeness(&self, id: TorrentId) -> Completeness {
        match self.inbox.state.torrents.torrents.get(&id) {
            Some(e) if e.resume.done_date.is_some() => crate::torrent::completion::completeness(e),
            _ => Completeness::Leech,
        }
    }

    pub(in crate::session) fn strip_parts_inline(&mut self, id: TorrentId) {
        use crate::torrent::{completion as c, storage_loc as sl};
        let (profile, cfg) = (self.inbox.config.profile, &self.inbox.config.raw_settings);
        let rename = settings::flag(cfg, "rename_partial_files", true);
        self.inbox.state.open_files.close_torrent(id.0);
        self.work.close_torrent_files(id);
        let Some(entry) = self.inbox.state.torrents.torrents.get(&id) else {
            return;
        };
        let untouched = entry.resume.downloaded.unwrap_or(0) == 0 && !entry.flags.start_when_stable;
        let base = sl::refresh_current_dir(entry, profile).ok().flatten();
        let count = entry
            .torrent
            .file_pieces
            .as_ref()
            .map_or(0, |m| m.file_count());
        if let Some(root) = base.and_then(|b| ConfinedDir::open_root(&b, profile).ok()) {
            for f in 0..count {
                let done = c::file_complete(&entry.torrent, f);
                if let Some(path) = sl::file_subpath(entry, f).filter(|_| done || !untouched) {
                    c::update_file_path(&root, path.as_ref(), done, rename, profile);
                }
            }
        }
    }

    /// Completion found by verify: sets `done_date` without announcing or running the done hook.
    pub(in crate::session) fn recheck_after_verify(&mut self, id: TorrentId, now: i64) {
        use crate::torrent::completion::{CompletionAction, CompletionCheck, recheck_completeness};
        let previous = self.previous_completeness(id);
        let Some(entry) = self.inbox.state.torrents.torrents.get_mut(&id) else {
            return;
        };
        let dir = entry.resume.download_dir.clone().unwrap_or_default();
        let check = CompletionCheck {
            previous,
            verify_when_complete: false,
            just_verified: true,
            downloaded_this_session: 0,
            current_dir: std::path::Path::new(&dir),
            now,
        };
        let actions = recheck_completeness(entry, check);
        if actions
            .iter()
            .any(|a| matches!(a, CompletionAction::CloseFiles))
        {
            self.work.close_torrent_files(id);
            self.create_empty_files_on_done(id);
        }
        self.touch_view();
    }
}

impl SessionActor {
    /// On completion, creates wanted zero-byte files that never received a write.
    pub(in crate::session) fn create_empty_files_on_done(&mut self, id: TorrentId) {
        use crate::torrent::storage_loc::file_wanted;
        let profile = self.inbox.config.profile;
        let Some(entry) = self.inbox.state.torrents.torrents.get(&id) else {
            return;
        };
        let (Ok(Some(base)), Some(map)) = (
            refresh_current_dir(entry, profile),
            entry.torrent.file_pieces.as_ref(),
        ) else {
            return;
        };
        let Ok(root) = ConfinedDir::open_root(&base, profile) else {
            return;
        };
        let subs = (0..map.file_count())
            .filter(|&f| file_wanted(entry, f))
            .filter(|&f| map.byte_span_for_file(f).is_some_and(|s| s.begin == s.end))
            .filter_map(|f| file_subpath(entry, f).map(std::path::Path::new));
        crate::session::actor::actor_layout::create_empty_files(&root, profile, subs);
    }
}
