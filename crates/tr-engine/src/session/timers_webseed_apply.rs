//! Applies a finished webseed batch to the torrent and swarm accounting.

use super::WebseedState;
use crate::error::EngineError;
use crate::peer::mgr::PeerManager;
use crate::peer::wire::WireOptions;
use crate::session::init::StartupState;
use crate::session::mediators::{WebseedTask, decode_webseed_batch};
use crate::session::on_io::on_block_received;
use crate::session::on_peer::{PeerBook, PeerControl};
use crate::torrent::{TorrentId, TorrentState};

#[path = "piece_blame.rs"]
mod piece_blame;
pub(in crate::session) use piece_blame::{
    PieceBlame, PieceSource, block_hashes_counted, corrupt_source, record_block, sole,
};
#[cfg(test)]
pub(in crate::session) use piece_blame::block_hashes;

pub(in crate::session) fn apply_webseed_blocks(
    task: WebseedTask,
    result: Result<Vec<u8>, EngineError>,
    webseeds: &mut WebseedState,
    blame: &mut PieceBlame,
    book: &mut PeerBook,
    net: (&mut PeerManager, &mut StartupState, bool),
    timing: (WireOptions, i64),
) -> Option<(TorrentId, Vec<u32>)> {
    let (manager, state, has_layout) = net;
    let (options, now_ms) = timing;
    let source = webseeds.task_source(task.task_id);
    webseeds.finish_reserved_task_with_error(
        &task,
        result.as_ref().err(),
        Some(task.transferred),
        &mut state.bandwidth,
        now_ms,
        std::time::Instant::now(),
    );
    let blocks = decode_webseed_batch(&result.ok()?).ok()?;
    let entry = state.torrents.torrents.get_mut(&task.torrent)?;
    if entry.torrent.state != TorrentState::Running || entry.flags.is_deleting || !has_layout {
        return None;
    }
    let (mut pieces, mut cancel) = (Vec::new(), Vec::new());
    let before = entry.resume.downloaded.unwrap_or_default();
    for (idx, data) in blocks {
        if entry.torrent.completed_blocks.test(idx as usize) {
            continue;
        }
        if state
            .cache
            .insert_block(&mut state.blocks, task.torrent.0, idx, data)
            .is_err()
        {
            break;
        }
        if let Ok(ready) = on_block_received(entry, idx) {
            record_block(blame, &entry.torrent, idx, source);
            pieces.extend(ready);
            cancel.push(idx);
        }
    }
    let delta = entry.resume.downloaded.unwrap_or(0).saturating_sub(before);
    let now_u64 = now_ms.max(0) as u64;
    if delta > 0 {
        let now_unix = task.now_unix.unwrap_or(now_ms / 1000);
        entry.resume.activity_date = Some(now_unix);
        entry.flags.touch_activity_mono(now_u64);
        entry.torrent.mark_changed(now_unix);
        state.stats.add_downloaded(delta);
        manager.telemetry_mut().note_downloaded(delta);
        let key = crate::bandwidth::TorrentKey(task.torrent.0);
        state.bandwidth.record_webseed_piece(key, delta, now_ms);
    }
    let mut control = PeerControl {
        manager,
        bandwidth: &mut state.bandwidth,
        pool: &mut state.blocks,
    };
    for idx in cancel {
        let _ = book.cancel_download_block(&mut control, task.torrent, idx, options, now_u64);
    }
    Some((task.torrent, pieces))
}
