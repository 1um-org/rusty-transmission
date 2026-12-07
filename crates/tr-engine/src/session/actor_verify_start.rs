#![forbid(unsafe_code)]

//! Verification start/dispatch helpers and unified torrent I/O fault teardown.

use crate::discovery::announcer::AnnounceEvent;
use crate::disk::DiskJobKind;
use crate::disk::open_files::OpenFiles;
use crate::error::EngineError;
use crate::session::actor::SessionActor;
use crate::session::actor::actor_work::{Completion, VerifyCompletion, VerifySlot, VerifyWork};
use crate::session::io_faults::{IoFault, record_io_fault};
use crate::session::on_io::{layout_spec, open_layout_checked};
use crate::torrent::state::TorrentEntry;
use crate::torrent::verify::{VERIFY_SPAN_SIZE, VerifyCursor, VerifyStep, VerifyTarget};
use crate::torrent::{TorrentId, TorrentState};

impl SessionActor {
    pub(super) fn dispatch_verify<F>(
        &mut self,
        id: TorrentId,
        generation: u64,
        progress: f64,
        job: F,
    ) -> Result<(), EngineError>
    where
        F: FnOnce() -> Result<(Option<Box<VerifyWork>>, VerifyStep), EngineError> + Send + 'static,
    {
        self.work.reserve()?;
        self.work.disk(DiskJobKind::Verify, job, move |result| {
            Completion::Verify(VerifyCompletion {
                id,
                generation,
                result: result.and_then(std::convert::identity),
            })
        })?;
        self.work.verifying = VerifySlot::Running(id, progress);
        self.work.torrent_jobs.insert(id);
        Ok(())
    }

    pub(in crate::session) fn start_verify(&mut self) -> Result<(), EngineError> {
        loop {
            let Some((id, generation)) = self.inbox.state.torrents.verify.active() else {
                if matches!(self.work.verifying, VerifySlot::Paused(..)) {
                    self.work.verifying = VerifySlot::Idle;
                }
                return Ok(());
            };
            if matches!(self.work.verifying, VerifySlot::Running(..))
                || self.work.torrent_jobs.contains(&id)
            {
                return Ok(());
            }
            if self.inbox.state.cache.has_torrent_blocks(id.0) {
                // Cached blocks must reach disk first or verify would hash them as missing;
                // arm the disk flush timer so sub-piece blocks drain without waiting forever.
                self.rearm_disk_flush();
                return Ok(());
            }
            if let VerifySlot::Paused(pid, pgen, work) = std::mem::take(&mut self.work.verifying)
                && (pid, pgen) == (id, generation)
            {
                if self.work.reserve().is_err() || !self.work.disk.has_capacity() {
                    self.work.verifying = VerifySlot::Paused(id, generation, work);
                    return Ok(());
                }
                let progress = work.progress();
                return self
                    .dispatch_verify(id, generation, progress, move || Ok(step_verify_work(work)));
            }
            let Some(entry) = self.inbox.state.torrents.torrents.get(&id) else {
                return Ok(());
            };
            let spec = match layout_spec(entry) {
                Ok(spec) => spec,
                Err(error) => {
                    let now = self.inbox.seams.clock.now_unix();
                    self.fail_torrent_io(id, IoFault::Layout, &error.to_string(), now);
                    continue;
                }
            };
            let (profile, blocks) = (self.inbox.config.profile, entry.torrent.blocks);
            let wanted: Vec<bool> = (0..entry
                .torrent
                .file_pieces
                .as_ref()
                .map_or(0, |m| m.file_count()))
                .map(|f| crate::torrent::storage_loc::file_wanted(entry, f))
                .collect();
            let hashes = entry
                .torrent
                .metainfo
                .as_ref()
                .map_or_else(Vec::new, |m| m.pieces.clone());
            return self.dispatch_verify(id, generation, 0.0, move || {
                let (layout, any_found) = open_layout_checked(spec, profile)?;
                if !any_found {
                    return Ok((None, VerifyStep::Finished));
                }
                let target = VerifyTarget {
                    torrent_id: id,
                    verify_gen: generation,
                    root: layout.root,
                    profile,
                    file_paths: layout.paths,
                    blocks,
                    file_pieces: layout.file_pieces,
                    piece_hashes: hashes,
                };
                let w = |i: usize| wanted.get(i).copied().unwrap_or(false);
                let bad = target.missing_wanted_empty_pieces(w);
                let work = Box::new(VerifyWork {
                    target,
                    cursor: VerifyCursor::with_bad_pieces(bad),
                    files: OpenFiles::new(),
                    buf: vec![0; VERIFY_SPAN_SIZE],
                });
                Ok(step_verify_work(work))
            });
        }
    }

    /// Stops a torrent on an I/O fault, drops peers/layout, and notifies trackers.
    pub(in crate::session) fn fail_torrent_io(
        &mut self,
        id: TorrentId,
        fault: IoFault,
        detail: &str,
        now: i64,
    ) {
        self.stop_faulted_torrent(id, now, |entry| {
            record_io_fault(entry, fault, detail, now);
        });
    }

    pub(in crate::session) fn stop_faulted_torrent(
        &mut self,
        id: TorrentId,
        now: i64,
        record: impl FnOnce(&mut TorrentEntry),
    ) {
        let info = self.inbox.state.torrents.torrents.get(&id).map(|e| {
            (
                e.torrent.info_hash,
                e.torrent.state == TorrentState::Running,
            )
        });
        let _ = self.inbox.state.torrents.stop(id, now, false);
        if let Some(entry) = self.inbox.state.torrents.torrents.get_mut(&id) {
            record(entry);
            entry.flags.mark_dirty(&mut entry.torrent);
            entry.torrent.mark_changed(now);
        }
        self.clear_layout_state(id);
        self.network.layout_queue.remove(id);
        self.network.local.layout_pending.remove(&id);
        self.work.close_torrent_files(id);
        self.work.retry_moves.remove(&id);
        self.network.dial.want_plans.remove(&id);
        self.cancel_paused_verify(id);
        for peer in self.network.book.torrent_peers(id).to_vec() {
            self.disconnect(peer);
        }
        if let Some((hash, was_running)) = info {
            let ann = &mut self.network.discovery.announcer;
            if was_running || ann.is_running(hash) {
                ann.queue_event(hash, AnnounceEvent::Stopped, now);
            }
        }
        self.sync_swarm_state(id);
        self.touch_view();
    }
}

pub(super) fn step_verify_work(mut work: Box<VerifyWork>) -> (Option<Box<VerifyWork>>, VerifyStep) {
    let step = work
        .cursor
        .step_span(&work.target, &mut work.files, &mut work.buf);
    (Some(work), step)
}

#[cfg(test)]
mod tests {
    use std::error::Error;
    use tr_codec::InfoHash;
    use tr_codec::metainfo::{TorrentFile, TorrentMetainfo};

    use super::*;
    use crate::seams::ManualClock;
    use crate::session::actor::actor_verify::post::memleak_tests::make_actor;
    use crate::torrent::lifecycle::AddTorrentParams;

    fn meta(tag: u8) -> TorrentMetainfo {
        TorrentMetainfo {
            info_hash: Some(InfoHash::from_bytes([tag; 20])),
            name: format!("t{tag}"),
            piece_size: 16_384,
            piece_count: 1,
            pieces: vec![[tag; 20]],
            total_size: 16_384,
            files: vec![TorrentFile {
                path: format!("f{tag}.bin"),
                length: 16_384,
                begin_piece: 0,
                end_piece: 1,
                is_pad: false,
            }],
            ..TorrentMetainfo::default()
        }
    }

    #[tokio::test(flavor = "current_thread")]
    async fn layout_spec_error_faults_head_and_starts_next_verify() -> Result<(), Box<dyn Error>> {
        let (mut actor, tmp) = make_actor(&ManualClock::new(200_000_000), "verify-wedge")?;
        let dl = tmp.0.join("downloads").to_string_lossy().into_owned();
        let add =
            |actor: &mut SessionActor, tag: u8, dir: String| -> Result<TorrentId, Box<dyn Error>> {
                let m = meta(tag);
                let h = m.info_hash.ok_or("hash")?;
                Ok(actor.inbox.state.torrents.add(AddTorrentParams {
                    info_hash: h,
                    metainfo: Some(m),
                    resume_bytes: None,
                    is_new_torrent: false,
                    ctor_paused: Some(true),
                    download_dir: dir,
                    incomplete_dir: None,
                    now_unix: 100,
                    has_local_data_override: Some(false),
                })?)
            };
        let bad = add(&mut actor, 1, String::new())?;
        let good = add(&mut actor, 2, dl)?;
        actor.inbox.state.torrents.request_verify(bad, 101)?;
        actor.inbox.state.torrents.request_verify(good, 102)?;
        assert_eq!(
            actor.inbox.state.torrents.verify.active().map(|(id, _)| id),
            Some(bad)
        );

        actor.start_verify()?;

        let e_bad = actor.inbox.state.torrents.torrents.get(&bad).ok_or("bad")?;
        assert_eq!(e_bad.torrent.state, TorrentState::Stopped);
        assert!(
            e_bad.flags.local_error.as_deref().is_some_and(
                |m| m.starts_with("layout error:") && m.contains("missing download dir")
            )
        );
        assert_eq!(
            actor.inbox.state.torrents.verify.active().map(|(id, _)| id),
            Some(good)
        );
        assert!(matches!(actor.work.verifying, VerifySlot::Running(id, _) if id == good));
        assert!(actor.work.torrent_jobs.contains(&good));
        Ok(())
    }
}
