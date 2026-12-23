//! Recover the original write set when the blocking task exits without a reply.
use super::{DiskWorker, TorrentId, WireDiskDone, WireDiskItem};

type WireReply = (Vec<WireDiskItem>, DiskWorker);
type PendingWrites = Vec<(TorrentId, Vec<(u32, bytes::Bytes)>)>;

impl WireDiskDone {
    pub(in crate::session::actor) async fn receive(
        rx: tokio::sync::oneshot::Receiver<WireReply>,
        pending: PendingWrites,
        open_at_checkout: u64,
    ) -> Self {
        match rx.await {
            Ok((results, worker)) => Self {
                results,
                worker,
                open_at_checkout,
            },
            Err(_) => Self::lost(pending, open_at_checkout),
        }
    }

    pub(super) fn lost(pending: PendingWrites, open_at_checkout: u64) -> Self {
        let results = pending
            .into_iter()
            .map(|(id, writes)| WireDiskItem {
                id,
                writes,
                pieces: Err(
                    std::io::Error::other("disk worker lost before write completion").into(),
                ),
                moved_to: None,
                file_stamps: Vec::new(),
            })
            .collect();
        Self {
            results,
            worker: DiskWorker::new(),
            open_at_checkout,
        }
    }
}
