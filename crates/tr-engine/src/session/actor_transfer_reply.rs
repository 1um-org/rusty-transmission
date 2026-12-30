//! Recover unfinished jobs if a reply is dropped, including on unwind in tests.
//! Release builds abort the process on panic.

use std::io;
use std::sync::mpsc;

use super::{DiskWorker, TorrentId, WireDiskDone, WireDiskItem};
use crate::spawner::PoolFull;

type PendingWrites = Vec<(TorrentId, Vec<(u32, bytes::Bytes)>, Vec<u32>)>;

impl WireDiskDone {
    pub(in crate::session::actor) async fn receive(
        reply: Result<tokio::sync::oneshot::Receiver<DiskWorker>, PoolFull>,
        finished: mpsc::Receiver<WireDiskItem>,
        pending: PendingWrites,
        open_at_checkout: u64,
    ) -> Self {
        let (worker, rejected) = match reply {
            Ok(rx) => (rx.await.ok(), None),
            Err(err) => (None, Some(err)),
        };
        // One sender publishes in batch order, even when a torrent occurs twice.
        let mut items = finished.try_iter();
        let results = pending
            .into_iter()
            .map(|(id, writes, checks)| {
                let item = items.next().unwrap_or_else(|| WireDiskItem {
                    id,
                    writes,
                    pieces: Err(match rejected {
                        Some(err) => io::Error::new(io::ErrorKind::WouldBlock, err),
                        None => io::Error::other("disk worker lost before write completion"),
                    }
                    .into()),
                    piece_hash_read_bytes: 0,
                    moved_to: None,
                    file_stamps: Vec::new(),
                });
                (item, checks)
            })
            .collect();
        Self {
            results,
            worker: worker.unwrap_or_else(DiskWorker::new),
            open_at_checkout,
        }
    }
}

#[cfg(test)]
#[path = "actor_transfer_reply_tests.rs"]
mod tests;
