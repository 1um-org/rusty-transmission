//! Allocation-free free-slot check used when starting a stopped torrent.

use super::{TResult, TorrentLifecycle};
use crate::error::TorrentError;
use crate::torrent::queue::is_stalled_for_queue;
use crate::torrent::state::{Activity, QueueDirection, is_done, queue_direction};
use crate::torrent::{TorrentId, TorrentState};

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

    /// Records which running torrents are stalled, so a restart keeps them out of the queue slots.
    pub fn refresh_queue_stalled(&mut self, now: i64) {
        let cfg = self.queue_cfg;
        for e in self.torrents.values_mut() {
            let stalled = match e.torrent.state {
                TorrentState::Running => is_stalled_for_queue(
                    e.to_candidate(&cfg, now).idle_secs,
                    cfg.queue_stalled_enabled,
                    cfg.queue_stalled_minutes,
                ),
                TorrentState::Queued => false,
                // Stopped (shutdown) and verifying torrents keep what they had.
                _ => continue,
            };
            let value = stalled.then_some(true);
            if e.resume.queue_stalled != value {
                e.resume.queue_stalled = value;
                e.flags.mark_dirty(&mut e.torrent);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use std::time::{Duration, Instant};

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

    #[test]
    fn restart_keeps_stalled_downloads_out_of_queue_slots() -> TestResult {
        let cfg = QueueConfig {
            download_queue_size: 1,
            ..QueueConfig::default()
        };
        let mut lc = TorrentLifecycle::new(cfg);
        let stalled = lc.add(pair_params(1))?;
        let idle = Instant::now().checked_sub(Duration::from_secs(31 * 60));
        lc.entry_mut(stalled)?.flags.last_active_instant = Some(idle.ok_or("uptime")?);
        let healthy = lc.add(pair_params(2))?;
        let queued = lc.add(pair_params(3))?;

        // Two restarts in a row: the second must still know which torrent was stalled.
        let mut ids = [stalled, healthy, queued];
        for _ in 0..2 {
            lc.refresh_queue_stalled(1_000);
            let mut next = TorrentLifecycle::new(cfg);
            let mut restored = ids;
            for (slot, (tag, id)) in restored.iter_mut().zip((1..).zip(ids)) {
                lc.stop(id, 1_000, false)?; // what shutdown does before saving
                let resume = Box::new(lc.entry_mut(id)?.snapshot_resume());
                *slot = next.add_with_resume(pair_params(tag), Some(resume))?;
            }
            (lc, ids) = (next, restored);
            let states = ids.map(|id| lc.torrents.get(&id).map(|e| &e.torrent.state));
            let running = Some(&TorrentState::Running);
            assert_eq!(states, [running, running, Some(&TorrentState::Queued)]);
        }

        // A manual pause forgets the stall, so the next start waits for a slot again.
        lc.stop(ids[0], 1_000, true)?;
        lc.start(ids[0], false, Some(true), 1_000, true)?;
        let state = &lc.entry_mut(ids[0])?.torrent.state;
        assert_eq!(*state, TorrentState::Queued);
        Ok(())
    }
}
