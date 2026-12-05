use tr_codec::geometry::{BlockInfo, FilePieceMap};
use tr_codec::metainfo::TorrentFile;

use crate::error::EngineError;
use crate::peer::BlockRequest;
use crate::peer::webseed::WebseedTicket;
use crate::torrent::TorrentId;

pub struct WebseedTask {
    pub torrent: TorrentId,
    pub url_idx: usize,
    pub url: String,
    pub ticket: WebseedTicket,
    pub geometry: BlockInfo,
    pub layout: FilePieceMap,
    pub files: Vec<TorrentFile>,
    pub blocks: Vec<(u32, BlockRequest)>,
    pub transferred: u64,
}

impl WebseedTask {
    pub fn requested_bytes(&self) -> u64 {
        self.blocks.iter().fold(0u64, |total, (_, block)| {
            total.saturating_add(u64::from(block.length))
        })
    }
}

pub struct WebseedBatchError {
    pub error: EngineError,
    pub transferred: u64,
}
