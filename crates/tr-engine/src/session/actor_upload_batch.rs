//! Completion of upload read batches: worker return, reset, and telemetry settlement.

use super::MAX_UPLOAD_WORKERS;
use crate::session::actor::SessionActor;
use crate::session::actor::actor_work::{UploadBatchDone, UploadWorker};

pub(super) fn reset_upload_worker(worker: &mut UploadWorker, epoch: u64) {
    worker.files.close_all();
    worker.layouts.clear();
    worker.fd_epoch = epoch;
}

impl SessionActor {
    #[inline(never)]
    pub(in crate::session) fn finish_upload_batch(&mut self, done: UploadBatchDone) {
        self.work.upload_active = self.work.upload_active.saturating_sub(1);
        let mut worker = done.worker;
        // Settle occupancy and fold counters first: the worker may be dropped below.
        self.note_checkin(done.open_at_checkout, worker.as_mut().map(|w| &mut w.files));
        let batch_failed = worker.is_none();
        let mut counted = false;
        for (peer, req, res) in done.items {
            let torrent_id = self.network.peers_by_id.get(&peer).copied();
            let should_count = !batch_failed || !counted;
            if self.finish_upload_counted(peer, req, res, should_count) {
                counted = true;
            }
            // Counted once the request is settled, so a resubmitted read is one miss.
            // Bypass when the cache is empty or this torrent has no cached blocks.
            if !self.upload_held(peer, &req)
                && !self.inbox.state.cache.is_empty()
                && torrent_id.is_some_and(|tid| self.inbox.state.cache.has_torrent_blocks(tid.0))
            {
                self.inbox.state.cache.note_upload_lookup(false);
            }
        }
        if let Some(mut worker) = worker
            && !self.work.closing
        {
            if done.epoch != self.work.fd_epoch {
                reset_upload_worker(&mut worker, self.work.fd_epoch);
            }
            if self.work.upload_workers.len() < MAX_UPLOAD_WORKERS {
                self.work.upload_workers.push(worker);
            }
        }
        if !self.work.closing {
            self.pump_uploads();
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::disk::open_files::{LayoutCache, OpenFiles};
    use crate::disk::prealloc::Preallocation;
    use crate::error::EngineError;
    use crate::peer::{BlockRequest, PeerConnectionId};
    use crate::seams::{ManualClock, PrivacyProfile, temp_root::unique_temp_root};
    use crate::session::actor::actor_transfer::upload::run_upload_batch;
    use crate::session::actor::actor_verify::post::memleak_tests::make_actor;
    use crate::session::io_faults::IoFault;
    use crate::session::on_io::ReadyLayout;
    use crate::torrent::lifecycle::AddTorrentParams;
    use crate::torrent::{TorrentId, TorrentState};
    use tr_codec::geometry::{BlockInfo, FilePieceMap};

    #[tokio::test(flavor = "current_thread")]
    async fn failed_batch_counts_one_read_fault_and_disconnects_every_peer()
    -> Result<(), Box<dyn std::error::Error>> {
        let (mut actor, _tmp) = make_actor(&ManualClock::new(200_000_000), "up-batch")?;
        let id = actor.inbox.state.torrents.add(AddTorrentParams {
            info_hash: tr_codec::InfoHash::from_bytes([6; 20]),
            metainfo: None,
            resume_bytes: None,
            is_new_torrent: true,
            ctor_paused: Some(true),
            download_dir: "/dl".into(),
            incomplete_dir: None,
            now_unix: 0,
            has_local_data_override: None,
        })?;
        if let Some(e) = actor.inbox.state.torrents.torrents.get_mut(&id) {
            e.torrent.state = TorrentState::Running;
        }
        let req = BlockRequest {
            piece: 0,
            offset: 0,
            length: 16_384,
        };
        let mut items = Vec::new();
        for n in 1..=3 {
            let peer = PeerConnectionId(n);
            actor.network.peers_by_id.insert(peer, id);
            let err = EngineError::Io(std::io::Error::other("batch failed"));
            items.push((peer, req, Err(err)));
        }
        actor.work.upload_active = 1;
        let done = UploadBatchDone {
            items,
            worker: None,
            epoch: 0,
            open_at_checkout: 0,
        };
        actor.finish_upload_batch(done);
        let reads = actor.tel().io_faults_by_kind.get(IoFault::Read.index());
        assert_eq!(reads, Some(&1));
        assert!(actor.network.peers_by_id.is_empty());
        Ok(())
    }

    #[tokio::test(flavor = "current_thread")]
    async fn async_move_failure_counts_one_write_fault() -> Result<(), Box<dyn std::error::Error>> {
        use crate::{disk::relocate::RelocateError, session::actor::actor_work::MoveDone};
        let (mut actor, _tmp) = make_actor(&ManualClock::new(200_000_000), "tel_move")?;
        let id = actor.inbox.state.torrents.add(AddTorrentParams {
            info_hash: tr_codec::InfoHash::from_bytes([4; 20]),
            metainfo: None,
            resume_bytes: None,
            is_new_torrent: true,
            ctor_paused: Some(true),
            download_dir: "/dl".into(),
            incomplete_dir: None,
            now_unix: 0,
            has_local_data_override: None,
        })?;
        let raw = format!(r#"{{"ids":{},"location":"/tmp/reloc","move":true}}"#, id.0);
        let args = tr_codec::json::parse(raw.as_bytes())?;
        let plan = actor.with_context(|c| c.prepare_move(&args))?;
        actor.with_context(|c| {
            c.mark_move_started(&plan.tickets);
            Ok(())
        })?;
        let source = EngineError::Io(std::io::Error::other("disk full"));
        let err = RelocateError {
            src: "/dl".into(),
            dst: "/tmp/reloc".into(),
            errno: None,
            source,
        };
        let ((reply, _rx), tickets) = (tokio::sync::oneshot::channel(), plan.tickets);
        let results = Ok(vec![Err(err)]);
        actor.finish_relocation(MoveDone {
            tickets,
            reply,
            results,
            deltas: Default::default(),
        });
        let writes = actor.tel().io_faults_by_kind.get(IoFault::Write.index());
        assert_eq!(writes, Some(&1));
        Ok(())
    }

    /// The first failure drops the worker's layout; the next read must stay a recoverable reject.
    #[test]
    fn every_read_of_a_batch_reports_not_found_when_the_root_is_missing()
    -> Result<(), Box<dyn std::error::Error>> {
        let blocks = BlockInfo::new(32_768, 16_384)?;
        let layout = ReadyLayout {
            root_path: unique_temp_root("up-missing-root"),
            file_pieces: FilePieceMap::from_file_sizes(&blocks, &[32_768])?,
            paths: vec!["f0".into()],
            preallocation: Preallocation::None,
            any_found: false,
            stamps: vec![None],
        };
        let worker = UploadWorker {
            files: OpenFiles::new(),
            layouts: LayoutCache::new(),
            fd_epoch: 0,
        };
        let id = TorrentId(1);
        let batch = [0, 1].map(|piece| {
            let (offset, length) = (0, 16_384);
            let req = BlockRequest {
                piece,
                offset,
                length,
            };
            let at = u64::from(piece) * 16_384;
            (PeerConnectionId(1), id, req, 16_397, at, 7)
        });
        let layouts = [(id, (7, layout))].into_iter().collect();
        let profile = PrivacyProfile::UpstreamCompat;
        let (items, _) = run_upload_batch(batch.into(), layouts, worker, profile);
        let kinds: Vec<_> = items
            .iter()
            .map(|(_, _, res)| match res {
                Err(EngineError::Io(error)) => Some(error.kind()),
                _ => None,
            })
            .collect();
        assert_eq!(kinds, [Some(std::io::ErrorKind::NotFound); 2]);
        Ok(())
    }
}
