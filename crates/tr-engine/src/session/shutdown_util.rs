//! Helpers for the close barrier.

use std::cmp::Reverse;
use std::collections::{BTreeMap, BTreeSet};
use std::path::PathBuf;
use std::time::Duration;

use tokio::sync::oneshot;
use tokio::time::{Instant, timeout_at};
use tr_codec::InfoHash;

use super::SharedLayout;
use crate::disk::cache::BlockCache;
use crate::error::EngineError;
use crate::session::init::StartupState;
use crate::session::on_io::ReadyLayout;
use crate::spawner::DiskPool;
use crate::torrent::TorrentId;
use crate::torrent::state::Activity;

/// When to stop waiting for running jobs, so the final save still has time before `deadline`.
pub(crate) fn settle_limit(deadline: Instant) -> Instant {
    let left = deadline.saturating_duration_since(Instant::now());
    deadline - (left / 4).min(Duration::from_secs(2))
}

/// Layouts the final flush needs. An `unsettled` torrent is left out: its folder may hang.
pub(in crate::session) fn shared_layouts(
    ready: BTreeMap<TorrentId, ReadyLayout>,
    cache: &BlockCache,
    unsettled: &BTreeSet<TorrentId>,
) -> (Vec<PathBuf>, BTreeMap<TorrentId, SharedLayout>) {
    let (mut roots, mut index, mut layouts) = (Vec::new(), BTreeMap::new(), BTreeMap::new());
    for (id, r) in ready {
        if unsettled.contains(&id) || !cache.has_torrent_blocks(id.0) {
            continue;
        }
        let root = *index.entry(r.root_path.clone()).or_insert_with(|| {
            roots.push(r.root_path);
            roots.len() - 1
        });
        let layout = SharedLayout {
            root,
            file_pieces: r.file_pieces,
            paths: r.paths,
            preallocation: r.preallocation,
        };
        layouts.insert(id, layout);
    }
    (roots, layouts)
}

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
