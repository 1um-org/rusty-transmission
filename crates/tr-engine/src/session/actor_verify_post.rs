//! Upload completion and post-verify file naming.

use std::path::{Path, PathBuf};

use bytes::Bytes;

use crate::disk::ConfinedDir;
use crate::error::EngineError;
use crate::peer::{BlockRequest, PeerConnectionId};
use crate::seams::PrivacyProfile;
use crate::session::io_faults::{IoFault, record_io_fault};
use crate::session::on_peer::PeerControl;
use crate::session::settings;
use crate::torrent::completion::{
    Completeness, completeness, file_complete, paths_equal, update_file_path,
};
use crate::torrent::storage_loc::{file_subpath, file_wanted, find_file, refresh_current_dir};
use crate::torrent::{TorrentId, TorrentState};

use super::{Completion, SessionActor, accepts_wire};
use crate::disk::DiskJobKind;
use crate::session::actor::actor_work::VerifiedPathsDone;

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
        if !self
            .inbox
            .state
            .torrents
            .torrents
            .get(&id)
            .is_some_and(accepts_wire)
        {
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
        let (mgr, bw, pool) = (
            &mut self.network.manager,
            &mut state.bandwidth,
            &mut state.blocks,
        );
        let mut c = PeerControl {
            manager: mgr,
            bandwidth: bw,
            pool,
        };
        let book = &mut self.network.book;
        let queued = book.queue_upload(&mut c, peer, req, bytes, o, now);
        // Drop peer if request is still held (neither sent nor released) so upload slot cannot leak.
        let (held, gone) = (
            book.get(peer).is_some_and(|a| a.uploads.contains(&req)),
            book.get(peer).is_none(),
        );
        if queued.is_ok() {
            let mono = self.now_utp();
            if let Some(e) = self.inbox.state.torrents.torrents.get_mut(&id) {
                e.flags.touch_activity_mono(mono);
            }
        }
        if queued.is_err() || gone {
            self.disconnect(peer);
        } else if held && self.work.upload_queue.len() < 4096 {
            self.work.upload_queue.push_front((peer, id, req));
        } else if held {
            self.disconnect(peer);
        }
        self.prune_utp_orphans();
    }

    /// Restores/strips `.part` suffixes, creates empty wanted files, and stats mtimes off-reactor.
    pub(in crate::session) fn refresh_verified_paths(
        &mut self,
        id: TorrentId,
        now: i64,
        finished: bool,
        pending_move: Option<Completeness>,
    ) {
        let profile = self.inbox.config.profile;
        let rename = settings::flag(
            &self.inbox.config.raw_settings,
            "rename_partial_files",
            true,
        );
        let Some(entry) = self.inbox.state.torrents.torrents.get(&id) else {
            self.work.torrent_jobs.remove(&id);
            self.work.pending_verify_moves.remove(&id);
            return;
        };
        let (dl, inc) = (
            entry.resume.download_dir.clone(),
            entry.resume.incomplete_dir.clone(),
        );
        // A paused checksum-only check must leave untouched user files alone.
        let untouched = entry.resume.downloaded.unwrap_or(0) == 0 && !entry.flags.start_when_stable;
        let need_empty = finished && completeness(entry) != Completeness::Leech;
        let map = entry.torrent.file_pieces.as_ref();
        let file_count = map.map_or(0, |m| m.file_count());
        let files: Vec<_> = (0..file_count)
            .filter_map(|f| {
                let path = PathBuf::from(file_subpath(entry, f)?);
                let complete = file_complete(&entry.torrent, f);
                let zero =
                    map.is_some_and(|m| m.byte_span_for_file(f).is_some_and(|s| s.begin == s.end));
                Some((
                    f,
                    path,
                    complete,
                    need_empty && file_wanted(entry, f) && zero,
                ))
            })
            .collect();
        self.work.close_torrent_files(id);
        self.work.torrent_jobs.insert(id);
        if let Some(prev) = pending_move {
            self.work.pending_verify_moves.insert(id, prev);
        }
        let job = move || {
            run_verified_paths(
                dl.as_deref(),
                inc.as_deref(),
                &files,
                (profile, rename, untouched, need_empty, finished),
            )
        };
        let submitted = self.work.disk(DiskJobKind::DurableWrite, job, move |res| {
            let mtimes = res.and_then(std::convert::identity);
            Completion::VerifiedPaths(Box::new(VerifiedPathsDone {
                id,
                now,
                finished,
                pending_move,
                file_count,
                mtimes,
            }))
        });
        if submitted.is_err() {
            self.work.torrent_jobs.remove(&id);
            self.work.pending_verify_moves.remove(&id);
            if finished {
                if let Some(prev) = pending_move {
                    self.recheck_after_commit(id, prev, true, Some(0));
                } else {
                    self.recheck_after_verify(id, now);
                }
            }
        }
    }

    pub(in crate::session) fn finish_verified_paths(&mut self, done: VerifiedPathsDone) {
        let id = done.id;
        // Release `torrent_jobs` BEFORE deferred moves or layout invalidation.
        self.work.torrent_jobs.remove(&id);
        let pending_move = self
            .work
            .pending_verify_moves
            .remove(&id)
            .or(done.pending_move);
        self.work.close_torrent_files(id);
        let mtimes = match done.mtimes {
            Ok(mtimes) => mtimes,
            Err(error) => {
                if let Some(entry) = self.inbox.state.torrents.torrents.get_mut(&id) {
                    record_io_fault(entry, IoFault::Write, &error.to_string(), done.now);
                    entry.flags.mark_dirty(&mut entry.torrent);
                }
                if !self.work.closing {
                    self.invalidate_layout(id);
                }
                return self.touch_view();
            }
        };
        if done.finished
            && let Some(entry) = self.inbox.state.torrents.torrents.get_mut(&id)
        {
            apply_verified_mtimes(entry, done.file_count, &mtimes);
        }
        if self.work.closing {
            if done.finished && pending_move.is_none() {
                self.recheck_after_verify(id, done.now);
            }
            return;
        }
        let move_dest = self.stranded_move_dest(id);
        if let Some(prev) = pending_move.filter(|_| move_dest.is_some()) {
            self.recheck_after_commit(id, prev, true, Some(0));
            if let Some((hash, dest)) = self.stranded_move_dest(id) {
                self.finish_completion_move(id, hash, dest, false);
            }
        } else if done.finished {
            self.recheck_after_verify(id, done.now);
            if let Some((hash, dest)) = move_dest {
                self.finish_completion_move(id, hash, dest, false);
            }
        } else if let Some((hash, dest)) = move_dest.filter(|_| {
            self.inbox
                .state
                .torrents
                .torrents
                .get(&id)
                .is_some_and(|e| e.resume.done_date.is_some())
        }) {
            self.finish_completion_move(id, hash, dest, false);
        }
        self.invalidate_layout(id);
        if self.work.pending_pieces.contains_key(&id) {
            self.flush_wire_disk_if_needed(true);
        }
        self.touch_view();
    }

    fn stranded_move_dest(&self, id: TorrentId) -> Option<(tr_codec::InfoHash, PathBuf)> {
        if self.work.pending_move_torrents.contains(&id) {
            return None;
        }
        let e = self.inbox.state.torrents.torrents.get(&id)?;
        let dl = e.resume.download_dir.as_deref().filter(|d| !d.is_empty())?;
        let inc = e
            .resume
            .incomplete_dir
            .as_deref()
            .filter(|i| !i.is_empty())?;
        (!matches!(e.torrent.state, TorrentState::Relocating(_))
            && completeness(e) != Completeness::Leech
            && !paths_equal(inc, dl))
        .then(|| (e.torrent.info_hash, PathBuf::from(dl)))
    }

    /// Leech unless a completion date already exists, so verify never rewrites it.
    pub(in crate::session) fn previous_completeness(&self, id: TorrentId) -> Completeness {
        match self.inbox.state.torrents.torrents.get(&id) {
            Some(e) if e.resume.done_date.is_some() => completeness(e),
            _ => Completeness::Leech,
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
            current_dir: Path::new(&dir),
            now,
        };
        if recheck_completeness(entry, check)
            .iter()
            .any(|a| matches!(a, CompletionAction::CloseFiles))
        {
            self.work.close_torrent_files(id);
        }
        self.touch_view();
    }

    /// On completion, creates wanted zero-byte files that never received a write.
    pub(in crate::session) fn create_empty_files_on_done(&mut self, id: TorrentId) {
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
            .filter(|&f| {
                file_wanted(entry, f) && map.byte_span_for_file(f).is_some_and(|s| s.begin == s.end)
            })
            .filter_map(|f| file_subpath(entry, f).map(Path::new));
        if let Err(e) =
            crate::session::actor::actor_layout::create_empty_files(&root, profile, subs)
        {
            log::warn!("Creating empty files failed for torrent {}: {e}", id.0);
        }
    }
}

fn run_verified_paths(
    dl: Option<&str>,
    inc: Option<&str>,
    files: &[(usize, PathBuf, bool, bool)],
    (profile, rename, untouched, need_empty, finished): (PrivacyProfile, bool, bool, bool, bool),
) -> Result<Vec<(usize, bool, crate::torrent::state::FileStamp)>, EngineError> {
    let (inc, dl) = (inc.filter(|p| !p.is_empty()), dl.filter(|p| !p.is_empty()));
    let hit = inc.and_then(|_| {
        [dl, inc].into_iter().flatten().find(|&b| {
            ConfinedDir::open_root(b, profile).is_ok_and(|r| {
                files
                    .iter()
                    .any(|(_, p, _, _)| matches!(find_file(&r, p, profile), Ok(Some(_))))
            })
        })
    });
    let Some(base) = hit.or(inc).or(dl) else {
        return Ok(Vec::new());
    };
    let root = match ConfinedDir::open_root(base, profile) {
        Ok(root) => root,
        Err(err) if need_empty => return Err(err),
        Err(_) => return Ok(Vec::new()),
    };
    for (_, path, complete, _) in files {
        if *complete || !untouched {
            update_file_path(&root, path, *complete, rename, profile);
        }
    }
    if need_empty {
        let empty = files
            .iter()
            .filter(|(_, _, _, e)| *e)
            .map(|(_, p, _, _)| p.as_path());
        crate::session::actor::actor_layout::create_empty_files(&root, profile, empty)?;
    }
    if !finished {
        return Ok(Vec::new());
    }
    let opts = crate::disk::FileOpenOptions::new(nix::fcntl::OFlag::O_RDONLY, 0);
    let mut out = Vec::new();
    for &(f, ref path, complete, _) in files {
        if let Ok(Some(found)) = find_file(&root, path, profile)
            && let Ok((file, _)) = root.open_file(&found, opts, profile)
            && let Ok(meta) = file.metadata()
        {
            out.push((
                f,
                complete,
                crate::torrent::state::FileStamp::from_meta(&meta),
            ));
        }
    }
    Ok(out)
}

fn apply_verified_mtimes(
    entry: &mut crate::torrent::state::TorrentEntry,
    count: usize,
    updates: &[(usize, bool, crate::torrent::state::FileStamp)],
) {
    let mut mtimes = std::mem::take(&mut entry.resume.mtimes);
    mtimes.resize(count, 0);
    entry.file_stamps.clear();
    entry.file_stamps.resize(count, None);
    let mut changed = false;
    for &(f, complete, stamp) in updates {
        crate::torrent::state::record_file_stamp(entry, f, stamp);
        if complete
            && let Some(slot) = mtimes.get_mut(f)
            && *slot != stamp.mtime
        {
            *slot = stamp.mtime;
            changed = true;
        }
    }
    entry.resume.mtimes = mtimes;
    if changed {
        entry.flags.mark_dirty(&mut entry.torrent);
    }
}
