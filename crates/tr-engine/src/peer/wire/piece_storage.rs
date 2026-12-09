//! Storage access handed to `PieceIo` for serving upload reads.

use bytes::Bytes;
use tr_codec::geometry::BlockInfo;

use crate::disk::cache::{BlockCache, BlockPool, BlockStorage};
use crate::error::EngineError;
use crate::torrent::TorrentId;

use crate::peer::wire::BlockRequest;
use crate::peer::wire::piece_geom::{invalid, request_location};

/// One reactor's shared block budget, cache and access to the torrent's files.
pub struct PieceStorage<'a> {
    pub torrent: TorrentId,
    pub cache: &'a mut BlockCache,
    pub pool: &'a mut BlockPool,
    pub files: &'a mut dyn BlockStorage,
}

impl PieceStorage<'_> {
    /// Preserve the pool allocation until the caller reclaims it or transfers it to upload credit.
    pub fn read_request(
        &mut self,
        geometry: BlockInfo,
        request: BlockRequest,
    ) -> Result<Bytes, EngineError> {
        let location = request_location(geometry, request)?;
        let mut output = self.pool.allocate(request.length as usize)?;
        let mut read = |files: &mut dyn BlockStorage, output: &mut [u8]| {
            let mut absolute = location.byte;
            let mut remaining = output;
            while !remaining.is_empty() {
                let loc = geometry.byte_loc(absolute);
                let count = remaining
                    .len()
                    .min((geometry.block_size_at(loc.block) - loc.block_offset) as usize);
                let (chunk, rest) = remaining.split_at_mut_checked(count).ok_or_else(invalid)?;
                if chunk.is_empty() {
                    return Err(invalid().into());
                }
                self.cache
                    .read_block(self.torrent.0, loc.block, loc.block_offset, chunk, files)?;
                absolute += count as u64;
                remaining = rest;
            }
            Ok(())
        };
        if let Err(error) = read(self.files, &mut output) {
            self.pool.reclaim(output.freeze());
            return Err(error);
        }
        Ok(output.freeze())
    }
}
