//! Allocation-free free-slot check used when starting a stopped torrent.

use super::{TResult, TorrentLifecycle};
use crate::error::TorrentError;
use crate::torrent::TorrentId;
use crate::torrent::queue::is_stalled_for_queue;
use crate::torrent::state::{Activity, QueueDirection, is_done, queue_direction};

impl TorrentLifecycle {
    /// Counts active slots only when a stopped torrent could actually be queued.
    pub(super) fn start_would_queue(&self, id: TorrentId, now: i64) -> TResult<bool> {
        let e = self.torrents.get(&id).ok_or(TorrentError::NotFound)?;
        if e.activity(&self.queue_cfg) != Activity::Stopped {
            return Ok(false);
        }
        let cfg = &self.queue_cfg;
        let (enabled, max, target) = match queue_direction(is_done(e)) {
            QueueDirection::Up => (cfg.seed_queue_enabled, cfg.seed_queue_size, Activity::Seed),
            QueueDirection::Down => (
                cfg.download_queue_enabled,
                cfg.download_queue_size,
                Activity::Download,
            ),
        };
        if !enabled {
            return Ok(false);
        }
        // Early exit once the slots are exhausted.
        let mut active = 0usize;
        for other in self.torrents.values() {
            let c = other.to_candidate(cfg, now);
            let stalled = is_stalled_for_queue(
                c.idle_secs,
                cfg.queue_stalled_enabled,
                cfg.queue_stalled_minutes,
            );
            if c.activity == target && !stalled {
                active += 1;
                if active >= max {
                    return Ok(true);
                }
            }
        }
        Ok(max == 0)
    }
}

#[cfg(test)]
mod tests {
    use tr_codec::bitfield::Bitfield;
    use tr_codec::resume::ResumeData;

    use crate::torrent::TorrentState;
    use crate::torrent::lifecycle::{AddTorrentParams, TorrentLifecycle};
    use crate::torrent::queue::QueueConfig;
    use crate::torrent::state::{Activity, is_complete, is_done};
    use crate::torrent::torrent_core_tests::{TestResult, ih, meta};

    fn pair_params(tag: u8) -> AddTorrentParams<'static> {
        AddTorrentParams {
            info_hash: ih(tag),
            metainfo: Some(meta(
                tag,
                "pair",
                16_384,
                &[("a.bin", &[tag; 16_384]), ("b.bin", &[tag; 16_384])],
            )),
            resume_bytes: None,
            is_new_torrent: false,
            ctor_paused: Some(false),
            download_dir: "/dl".into(),
            incomplete_dir: None,
            now_unix: 1_000,
            has_local_data_override: Some(true),
        }
    }

    fn partial_seed_resume() -> Box<ResumeData> {
        let mut blocks = Bitfield::new(2);
        blocks.set(0, true);
        let mut pieces = Bitfield::new(2);
        pieces.set(0, true);
        Box::new(ResumeData {
            paused: Some(false),
            blocks: Some(blocks),
            pieces: Some(pieces),
            dnd: vec![false, true],
            ..Default::default()
        })
    }

    #[test]
    fn partial_seed_dnd_uses_seed_queue_slots_promote_and_verify() -> TestResult {
        let cfg = QueueConfig {
            download_queue_enabled: true,
            download_queue_size: 1,
            seed_queue_enabled: true,
            seed_queue_size: 1,
            ..QueueConfig::default()
        };
        let mut lc = TorrentLifecycle::new(cfg);

        // Occupy the single download slot with a leecher.
        let dl1 = lc.add(pair_params(1))?;
        assert_eq!(
            lc.torrents.get(&dl1).ok_or("dl1")?.activity(&cfg),
            Activity::Download
        );

        // A PartialSeed (wanted file complete, second file DND) must take the seed slot, not queue.
        let ps1 = lc.add_with_resume(pair_params(2), Some(partial_seed_resume()))?;
        let e_ps1 = lc.torrents.get(&ps1).ok_or("ps1")?;
        assert!(!is_complete(&e_ps1.torrent) && is_done(e_ps1));
        assert_eq!(e_ps1.resume.done_date, Some(1_000));
        assert_eq!(e_ps1.torrent.state, TorrentState::Running);
        assert_eq!(e_ps1.activity(&cfg), Activity::Seed);

        // A second PartialSeed sees the seed queue full and enters SeedWait.
        let ps2 = lc.add_with_resume(pair_params(3), Some(partial_seed_resume()))?;
        let e_ps2 = lc.torrents.get(&ps2).ok_or("ps2")?;
        assert_eq!(e_ps2.torrent.state, TorrentState::Queued);
        assert_eq!(e_ps2.activity(&cfg), Activity::SeedWait);

        // Stopping ps1 frees the seed slot so promote_queued promotes ps2 from up_q.
        lc.stop(ps1, 1_010, true)?;
        assert_eq!(lc.promote_queued(1_011), vec![(ps2, ih(3))]);
        assert_eq!(
            lc.torrents.get(&ps2).ok_or("ps2")?.activity(&cfg),
            Activity::Seed
        );

        // Completing verification on ps2 while ps1 occupies the seed slot queues ps2 as SeedWait.
        let vgen = lc.request_verify(ps2, 1_012)?;
        lc.start(ps1, false, Some(true), 1_013, true)?;
        assert!(lc.complete_verify(ps2, vgen, 1_014)?);
        let e_ps2 = lc.torrents.get(&ps2).ok_or("ps2")?;
        assert_eq!(e_ps2.torrent.state, TorrentState::Queued);
        assert_eq!(e_ps2.activity(&cfg), Activity::SeedWait);
        Ok(())
    }
}
