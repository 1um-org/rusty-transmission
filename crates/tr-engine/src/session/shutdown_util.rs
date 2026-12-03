//! Helpers for the close barrier.

use std::cmp::Reverse;

use tokio::sync::oneshot;
use tokio::time::{Instant, timeout_at};
use tr_codec::InfoHash;

use crate::error::EngineError;
use crate::session::init::StartupState;
use crate::spawner::DiskPool;
use crate::torrent::state::Activity;

pub(super) fn active_torrents(state: &StartupState) -> Vec<InfoHash> {
    let queue = &state.torrents.queue_cfg;
    let mut active: Vec<_> = state
        .torrents
        .torrents
        .values()
        .filter(|entry| matches!(entry.activity(queue), Activity::Download | Activity::Seed))
        .map(|entry| {
            (
                Reverse(entry.resume.downloaded.unwrap_or(0)),
                entry.torrent.info_hash,
            )
        })
        .collect();
    active.sort_unstable();
    active.into_iter().map(|(_, hash)| hash).collect()
}

pub(super) fn report_save(result: Result<(), EngineError>) -> bool {
    result
        .inspect_err(|e| log::warn!("Saving session state failed: {e}"))
        .is_ok()
}

pub(super) async fn await_disk<T>(
    disk: &mut DiskPool,
    mut reply: oneshot::Receiver<T>,
    deadline: Instant,
) -> Option<T> {
    timeout_at(deadline, async {
        loop {
            tokio::select! {
                biased;
                result = &mut reply => return result.ok(),
                progress = disk.wait_next() => if !progress { return reply.await.ok(); },
            }
        }
    })
    .await
    .ok()
    .flatten()
}
