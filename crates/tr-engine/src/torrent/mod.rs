pub mod lifecycle;
pub mod queue;
pub mod state;
pub mod verify;

#[cfg(test)]
mod torrent_core_tests;

use tr_codec::InfoHash;
use tr_codec::bitfield::Bitfield;
use tr_codec::geometry::{BlockInfo, FilePieceMap};
use tr_codec::metainfo::TorrentMetainfo;

use crate::bandwidth::TorrentKey;
use crate::disk::MoveJournal;
use crate::error::TorrentError;

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct TorrentId(pub u64);

impl From<TorrentId> for TorrentKey {
    fn from(id: TorrentId) -> Self {
        Self(id.0)
    }
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub enum TorrentState {
    #[default]
    Stopped,
    Queued,
    Verifying,
    Running,
    Relocating(MoveJournal),
}

/// Reactor-owned torrent state. File layout and bitfields are sized from metainfo.
#[derive(Debug)]
pub struct Torrent {
    pub id: TorrentId,
    pub info_hash: InfoHash,
    pub metainfo: Option<TorrentMetainfo>,
    pub state: TorrentState,
    pub blocks: BlockInfo,
    pub file_pieces: Option<FilePieceMap>,
    pub completed_blocks: Bitfield,
    pub checked_pieces: Bitfield,
    pub verify_generation: u64,
    pub dirty: bool,
}

impl Torrent {
    pub fn from_magnet(id: TorrentId, info_hash: InfoHash) -> Self {
        Self {
            id,
            info_hash,
            metainfo: None,
            state: TorrentState::Stopped,
            blocks: BlockInfo::default(),
            file_pieces: None,
            completed_blocks: Bitfield::default(),
            checked_pieces: Bitfield::default(),
            verify_generation: 0,
            dirty: true,
        }
    }

    pub fn from_metainfo(id: TorrentId, metainfo: TorrentMetainfo) -> Result<Self, TorrentError> {
        let info_hash = metainfo
            .info_hash
            .ok_or_else(|| TorrentError::InvalidMetadata("missing v1 info hash".into()))?;
        let mut torrent = Self::from_magnet(id, info_hash);
        torrent.apply_metainfo(metainfo)?;
        Ok(torrent)
    }

    /// Install verified metadata while preserving the torrent's identity and activity.
    pub fn apply_metainfo(&mut self, metainfo: TorrentMetainfo) -> Result<(), TorrentError> {
        if metainfo.info_hash != Some(self.info_hash) {
            return Err(TorrentError::InvalidMetadata("info hash mismatch".into()));
        }
        let invalid =
            |error: tr_codec::CodecError| TorrentError::InvalidMetadata(error.to_string());
        let blocks = BlockInfo::new(metainfo.total_size, metainfo.piece_size).map_err(invalid)?;
        let lengths: Vec<_> = metainfo.files.iter().map(|file| file.length).collect();
        let pieces = FilePieceMap::from_file_sizes(&blocks, &lengths).map_err(invalid)?;
        self.blocks = blocks;
        self.file_pieces = Some(pieces);
        self.completed_blocks = Bitfield::new(blocks.block_count() as usize);
        self.checked_pieces = Bitfield::new(blocks.piece_count() as usize);
        self.metainfo = Some(metainfo);
        self.dirty = true;
        Ok(())
    }

    pub fn has_metadata(&self) -> bool {
        self.metainfo.is_some()
    }
}
