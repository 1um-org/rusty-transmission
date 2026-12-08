//! Refresh verified file paths and record post-verify file mtimes.

use std::path::{Path, PathBuf};

use super::{create_empty_files, verified_completeness};
use crate::disk::{ConfinedDir, DiskJobKind, FileOpenOptions};
use crate::error::EngineError;
use crate::seams::PrivacyProfile;
use crate::session::actor::SessionActor;
use crate::session::actor::actor_work::{Completion, VerifiedPathsDone};
use crate::session::io_faults::IoFault;
use crate::session::settings;
use crate::torrent::completion::{
    Completeness, completeness, file_complete, paths_equal, update_file_path,
};
use crate::torrent::state::{FileStamp, TorrentEntry, is_done, record_file_stamp};
use crate::torrent::storage_loc::{file_subpath, file_wanted, find_file, is_pad_file};
use crate::torrent::{TorrentId, TorrentState};

impl SessionActor {
    /// Restores/strips `.part` suffixes, creates empty wanted files, and stats mtimes off-reactor.
    pub(in crate::session) fn refresh_verified_paths(
        &mut self,
        id: TorrentId,
        now: i64,
        finished: bool,
        pending_move: Option<Completeness>,
        verified_root: Option<PathBuf>,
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
        let (dl, inc, done) = (
            entry.resume.download_dir.clone(),
            entry.resume.incomplete_dir.clone(),
            is_done(entry),
        );
        // A paused checksum-only check must leave untouched user files alone.
        let untouched = !entry.flags.start_when_stable;
        let need_empty = finished && completeness(entry) != Completeness::Leech;
        let map = entry.torrent.file_pieces.as_ref();
        let file_count = map.map_or(0, |m| m.file_count());
        let files: Vec<_> = (0..file_count)
            .filter_map(|f| {
                if is_pad_file(&entry.torrent, f) {
                    return None;
                }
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
        let job_root = verified_root.clone();
        let job = move || {
            run_verified_paths(
                dl.as_deref(),
                inc.as_deref(),
                job_root.as_deref(),
                &files,
                (profile, rename, untouched, need_empty, finished, done),
            )
        };
        let submitted = self.work.disk(DiskJobKind::DurableWrite, job, move |res| {
            let mtimes = res.and_then(std::convert::identity);
            Completion::VerifiedPaths(Box::new(VerifiedPathsDone {
                id,
                now,
                finished,
                pending_move,
                verified_root,
                file_count,
                mtimes,
            }))
        });
        if submitted.is_err() {
            self.work.torrent_jobs.remove(&id);
            self.work.pending_verify_moves.remove(&id);
            self.pump_layouts();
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
                self.fail_torrent_io(id, IoFault::Write, &error.to_string(), done.now);
                if !self.work.closing {
                    self.pump_layouts();
                }
                return;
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
        let ready_dest = move_dest.as_ref().filter(|(_, _, busy)| !busy);
        if let Some(prev) = pending_move.filter(|_| ready_dest.is_some()) {
            self.recheck_after_commit(id, prev, true, Some(0));
            if let Some((hash, dest, false)) = self.stranded_move_dest(id) {
                self.finish_completion_move(id, hash, done.verified_root.clone(), dest, false);
            }
        } else if done.finished {
            self.recheck_after_verify(id, done.now);
            if let Some((hash, dest, busy)) = move_dest {
                if busy {
                    self.finish_move_defer(id, false, true);
                } else {
                    self.finish_completion_move(id, hash, done.verified_root.clone(), dest, false);
                }
            }
        } else if let Some((hash, dest, busy)) = move_dest.filter(|_| {
            self.inbox
                .state
                .torrents
                .torrents
                .get(&id)
                .is_some_and(|e| e.resume.done_date.is_some())
        }) {
            if busy {
                self.finish_move_defer(id, false, true);
            } else {
                self.finish_completion_move(id, hash, done.verified_root.clone(), dest, false);
            }
        }
        self.invalidate_layout(id);
        if self.work.pending_pieces.contains_key(&id) {
            self.flush_wire_disk_if_needed(true);
        }
        self.touch_view();
    }

    fn stranded_move_dest(&self, id: TorrentId) -> Option<(tr_codec::InfoHash, PathBuf, bool)> {
        if self.work.pending_move_torrents.contains(&id) || self.work.retry_moves.contains_key(&id)
        {
            return None;
        }
        let e = self.inbox.state.torrents.torrents.get(&id)?;
        if e.flags.local_error.is_some() {
            return None;
        }
        let dl = e.resume.download_dir.as_deref().filter(|d| !d.is_empty())?;
        let inc = e
            .resume
            .incomplete_dir
            .as_deref()
            .filter(|i| !i.is_empty())?;
        let busy = self.work.pending_pieces.contains_key(&id)
            || self.inbox.state.cache.has_torrent_blocks(id.0);
        (!matches!(e.torrent.state, TorrentState::Relocating(_))
            && verified_completeness(e) != Completeness::Leech
            && !paths_equal(inc, dl))
        .then(|| (e.torrent.info_hash, PathBuf::from(dl), busy))
    }
}

fn run_verified_paths(
    dl: Option<&str>,
    inc: Option<&str>,
    verified_root: Option<&Path>,
    files: &[(usize, PathBuf, bool, bool)],
    (profile, rename, untouched, need_empty, finished, done): (
        PrivacyProfile,
        bool,
        bool,
        bool,
        bool,
        bool,
    ),
) -> Result<Vec<(usize, bool, FileStamp)>, EngineError> {
    let base: &Path = if let Some(vr) = verified_root.filter(|p| !p.as_os_str().is_empty()) {
        vr
    } else {
        let (inc, dl) = (inc.filter(|p| !p.is_empty()), dl.filter(|p| !p.is_empty()));
        let [first, second] = if done { [dl, inc] } else { [inc, dl] };
        let hit = (first.is_some() && second.is_some()).then(|| {
            [first, second].into_iter().flatten().find(|&b| {
                ConfinedDir::open_root(b, profile).is_ok_and(|r| {
                    files
                        .iter()
                        .any(|(_, p, _, _)| matches!(find_file(&r, p, profile), Ok(Some(_))))
                })
            })
        });
        let Some(base) = hit.flatten().or(first).or(second) else {
            return Ok(Vec::new());
        };
        Path::new(base)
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
        create_empty_files(&root, profile, empty)?;
    }
    if !finished {
        return Ok(Vec::new());
    }
    let opts = FileOpenOptions::new(nix::fcntl::OFlag::O_RDONLY, 0);
    let mut out = Vec::new();
    for &(f, ref path, complete, _) in files {
        if let Ok(Some(found)) = find_file(&root, path, profile)
            && let Ok((file, _)) = root.open_file(&found, opts, profile)
            && let Ok(meta) = file.metadata()
        {
            out.push((f, complete, FileStamp::from_meta(&meta)));
        }
    }
    Ok(out)
}

fn apply_verified_mtimes(
    entry: &mut TorrentEntry,
    count: usize,
    updates: &[(usize, bool, FileStamp)],
) {
    let mut mtimes = vec![0; count];
    entry.file_stamps.clear();
    entry.file_stamps.resize(count, None);
    for &(f, _complete, stamp) in updates {
        record_file_stamp(entry, f, stamp);
        if let Some(slot) = mtimes.get_mut(f) {
            *slot = stamp.mtime;
        }
    }
    if entry.resume.mtimes != mtimes {
        entry.resume.mtimes = mtimes;
        entry.flags.mark_dirty(&mut entry.torrent);
    }
}
