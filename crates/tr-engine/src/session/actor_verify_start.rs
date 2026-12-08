#![forbid(unsafe_code)]

//! Verification start/dispatch helpers and unified torrent I/O fault teardown.

use crate::discovery::announcer::AnnounceEvent;
use crate::disk::{DiskJobKind, cache::is_pad_path, open_files::OpenFiles};
use crate::error::EngineError;
use crate::session::actor::SessionActor;
use crate::session::actor::actor_work::{
    Completion, VerifyCompletion, VerifyOut, VerifySlot, VerifyWork,
};
use crate::session::io_faults::{IoFault, record_io_fault};
use crate::session::on_io::{layout_spec, open_layout_checked};
use crate::torrent::state::TorrentEntry;
use crate::torrent::storage_loc::file_wanted;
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
        F: FnOnce() -> Result<VerifyOut, EngineError> + Send + 'static,
    {
        self.work.reserve()?;
        self.work.disk(DiskJobKind::Verify, job, move |result| {
            Completion::Verify(VerifyCompletion {
                id,
                generation,
                result: result.and_then(std::convert::identity),
            })
        })?;
        self.tel().verify_enqueued += 1;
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
                // Flush cached sub-piece blocks before verify hashes them as missing.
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
            let (profile, t) = (self.inbox.config.profile, &entry.torrent);
            let blocks = t.blocks;
            let fcount = t.file_pieces.as_ref().map_or(0, |m| m.file_count());
            let wanted: Vec<bool> = (0..fcount).map(|f| file_wanted(entry, f)).collect();
            let meta = t.metainfo.as_ref();
            let hashes = meta.map_or_else(Vec::new, |m| m.pieces.clone());
            let preserved = self.preserved_unmounted_hash(id).is_some();
            let has_pad = spec.paths.iter().any(|p| is_pad_path(p));
            return self.dispatch_verify(id, generation, 0.0, move || {
                let (root_path, layout, any_found) = open_layout_checked(spec, profile)?;
                if !any_found && (preserved || !has_pad) {
                    return Ok((None, VerifyStep::Finished, Some(false), Some(root_path)));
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
                let skip_physical = !any_found;
                let w = |i: usize| wanted.get(i).copied().unwrap_or(false);
                let bad = target.missing_wanted_empty_pieces_checked(skip_physical, w);
                let work = Box::new(VerifyWork {
                    target,
                    cursor: VerifyCursor::with_bad_pieces(bad).with_skip_physical(skip_physical),
                    files: OpenFiles::new(),
                    buf: vec![0; VERIFY_SPAN_SIZE],
                    root_path,
                });
                let (work, step, _, root) = step_verify_work(work);
                Ok((work, step, Some(any_found), root))
            });
        }
    }
    pub(super) fn preserved_unmounted_hash(&self, id: TorrentId) -> Option<tr_codec::InfoHash> {
        let e = self.inbox.state.torrents.torrents.get(&id)?;
        let h = e.torrent.info_hash;
        let has_data =
            e.torrent.checked_pieces.count() > 0 || e.torrent.completed_blocks.count() > 0;
        (has_data
            && self.inbox.state.preserve_resume.contains(&h)
            && !self.inbox.state.unreadable_resume.contains(&h))
        .then_some(h)
    }
    /// Stops a torrent on an I/O fault, drops peers/layout, and notifies trackers.
    pub(in crate::session) fn fail_torrent_io(
        &mut self,
        id: TorrentId,
        fault: IoFault,
        detail: &str,
        now: i64,
    ) {
        self.count_fault(fault);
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

pub(super) fn step_verify_work(mut work: Box<VerifyWork>) -> VerifyOut {
    let w = &mut *work;
    let step = w.cursor.step_span(&w.target, &mut w.files, &mut w.buf);
    let root = Some(w.root_path.clone());
    (Some(work), step, None, root)
}

#[cfg(test)]
mod tests {
    use std::error::Error;
    use tr_codec::metainfo::{TorrentFile, TorrentMetainfo};
    use tr_codec::{InfoHash, crypto::sha1_digest};

    use super::*;
    use crate::seams::ManualClock;
    use crate::session::actor::actor_verify::post::memleak_tests::make_actor;
    use crate::torrent::lifecycle::AddTorrentParams;

    fn add_tor(
        a: &mut SessionActor,
        tag: u8,
        pieces: Vec<[u8; 20]>,
        files: &[(&str, bool)],
        dir: &str,
        at: i64,
    ) -> Result<TorrentId, Box<dyn Error>> {
        let (info_hash, count) = (InfoHash::from_bytes([tag; 20]), pieces.len() as u32);
        let tfiles = files
            .iter()
            .enumerate()
            .map(|(i, &(p, is_pad))| TorrentFile {
                path: p.into(),
                length: 16_384,
                begin_piece: i as u32,
                end_piece: i as u32 + 1,
                is_pad,
            })
            .collect();
        let meta = TorrentMetainfo {
            info_hash: Some(info_hash),
            name: format!("t{tag}"),
            piece_size: 16_384,
            piece_count: count,
            pieces,
            total_size: u64::from(count) * 16_384,
            files: tfiles,
            ..TorrentMetainfo::default()
        };
        let id = a.inbox.state.torrents.add(AddTorrentParams {
            info_hash,
            metainfo: Some(meta),
            resume_bytes: None,
            is_new_torrent: false,
            ctor_paused: Some(true),
            download_dir: dir.to_owned(),
            incomplete_dir: None,
            now_unix: 100,
            has_local_data_override: Some(false),
        })?;
        a.inbox.state.torrents.request_verify(id, at)?;
        Ok(id)
    }

    #[tokio::test(flavor = "current_thread")]
    async fn layout_spec_error_faults_head_and_starts_next_verify() -> Result<(), Box<dyn Error>> {
        let (mut actor, tmp) = make_actor(&ManualClock::new(200_000_000), "verify-wedge")?;
        let dl = tmp.0.join("downloads").to_string_lossy().into_owned();
        let bad = add_tor(&mut actor, 1, vec![[1; 20]], &[("f1.bin", false)], "", 101)?;
        let good = add_tor(&mut actor, 2, vec![[2; 20]], &[("f2.bin", false)], &dl, 102)?;
        let active = |a: &SessionActor| a.inbox.state.torrents.verify.active().map(|(i, _)| i);
        assert_eq!(active(&actor), Some(bad));
        actor.start_verify()?;
        let e = actor.inbox.state.torrents.torrents.get(&bad).ok_or("bad")?;
        let err = e.flags.local_error.as_deref();
        assert!(e.torrent.state == TorrentState::Stopped && err.is_some_and(|m| m.contains("dir")));
        assert_eq!(active(&actor), Some(good));
        assert!(matches!(actor.work.verifying, VerifySlot::Running(id, _) if id == good));
        assert!(actor.work.torrent_jobs.contains(&good));
        Ok(())
    }

    async fn drain(a: &mut SessionActor) -> Result<(), Box<dyn Error>> {
        while a.work.pending > 0 {
            let ev = a.work.completed.recv().await.ok_or("ev")?;
            a.work.pending = a.work.pending.saturating_sub(1);
            a.on_completion(ev).await;
            a.work.disk.pump();
        }
        Ok(())
    }

    #[tokio::test(flavor = "current_thread")]
    async fn verify_passes_pad_pieces_when_no_physical_files_exist() -> Result<(), Box<dyn Error>> {
        let (mut actor, tmp) = make_actor(&ManualClock::new(200_000_000), "verify-pad")?;
        let (dl, miss) = (tmp.0.join("downloads"), tmp.0.join("missing/dl"));
        let (d, m) = (dl.to_string_lossy(), miss.to_string_lossy());
        std::fs::write(tmp.0.join("a.bin"), [0x55u8; 16_384])?;
        let (zero, f1) = (sha1_digest(&[0u8; 16_384]), [(".pad/16384", true)]);
        let p_id = add_tor(&mut actor, 0x11, vec![zero], &f1, &d, 101)?;
        let p2 = vec![sha1_digest(&[0x55u8; 16_384]), zero];
        let f2 = [("a.bin", false), (".pad/16384", true)];
        let m_id = add_tor(&mut actor, 0x22, p2, &f2, &m, 102)?;
        actor.start_verify()?;
        drain(&mut actor).await?;
        let t = &actor.inbox.state.torrents.torrents;
        let (ep, em) = (t.get(&p_id).ok_or("p")?, t.get(&m_id).ok_or("m")?);
        let cp = &em.torrent.checked_pieces;
        assert!(ep.torrent.checked_pieces.test(0) && !dl.join(".pad").exists());
        assert!(!cp.test(0) && cp.test(1) && !tmp.0.join("missing").exists());
        let all = crate::view::TorrentGetIds::All;
        actor.with_context(|c| c.action(&all, crate::session::TorrentAction::Start))?;
        actor.prepare_layout(m_id);
        drain(&mut actor).await?;
        let em = actor.inbox.state.torrents.torrents.get(&m_id).ok_or("m2")?;
        assert!(em.torrent.state == TorrentState::Running && em.flags.local_error.is_none());
        Ok(())
    }
}
