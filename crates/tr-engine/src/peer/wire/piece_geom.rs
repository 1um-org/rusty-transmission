#![forbid(unsafe_code)]

use tr_codec::CodecError;
use tr_codec::geometry::{BlockInfo, Location};

use super::BlockRequest;

pub(super) fn request_location(
    geometry: BlockInfo,
    r: BlockRequest,
) -> Result<Location, CodecError> {
    let end = r.offset.checked_add(r.length).ok_or_else(invalid)?;
    if r.length == 0 || r.length > BlockInfo::BLOCK_SIZE || end > geometry.piece_size_at(r.piece) {
        return Err(invalid());
    }
    Ok(geometry.piece_loc(r.piece, r.offset, 0))
}

pub(super) fn copy_fragment(dst: &mut [u8], offset: u32, data: &[u8]) -> Result<(), CodecError> {
    let start = offset as usize;
    let range = start..start.saturating_add(data.len());
    dst.get_mut(range)
        .ok_or_else(invalid)?
        .copy_from_slice(data);
    Ok(())
}

pub(super) fn block_requests(geometry: BlockInfo, block: u32) -> [Option<BlockRequest>; 2] {
    let (start, total) = (geometry.block_loc(block), geometry.block_size_at(block));
    let cap = geometry
        .piece_size_at(start.piece)
        .saturating_sub(start.piece_offset);
    let (first, rest) = (total.min(cap), total - total.min(cap));
    let req = |p, o, l| BlockRequest {
        piece: p,
        offset: o,
        length: l,
    };
    [
        (first != 0).then_some(req(start.piece, start.piece_offset, first)),
        (rest != 0).then_some(req(start.piece.saturating_add(1), 0, rest)),
    ]
}

pub(super) fn invalid() -> CodecError {
    CodecError::Invalid("invalid piece block range".into())
}
