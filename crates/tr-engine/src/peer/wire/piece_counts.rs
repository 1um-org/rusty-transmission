//! Per-connection block counters drained into swarm telemetry.

use crate::error::EngineError;
use crate::peer::wire::piece_io::PieceStatus;

/// Bytes received in requested blocks vs. unrequested (duplicate/late) blocks.
#[derive(Clone, Copy, Default, PartialEq, Eq)]
pub struct PieceCounts {
    pub dup_block_bytes: u64,
    pub block_bytes: u64,
}

impl PieceCounts {
    /// Stack-only delta for one received block.
    pub fn of(len: usize, result: &Result<PieceStatus, EngineError>) -> Self {
        let n = len as u64;
        match result {
            Ok(PieceStatus::Unrequested) => Self {
                dup_block_bytes: n,
                block_bytes: 0,
            },
            Ok(_) => Self {
                dup_block_bytes: 0,
                block_bytes: n,
            },
            Err(_) => Self::default(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn counts_duplicates_and_accepted_blocks() {
        let dup = PieceCounts::of(10, &Ok(PieceStatus::Unrequested));
        let buffered = PieceCounts::of(20, &Ok(PieceStatus::Buffered));
        let written = PieceCounts::of(30, &Ok(PieceStatus::Written(1)));
        let err = PieceCounts::of(40, &Err(EngineError::PrivacyBlocked(String::new())));
        assert_eq!((dup.dup_block_bytes, dup.block_bytes), (10, 0));
        assert_eq!(buffered.block_bytes + written.block_bytes, 50);
        assert!(err == PieceCounts::default());
    }

    #[test]
    fn piece_io_carries_no_counter_storage() {
        use crate::peer::wire::piece_io::PieceIo;
        use std::collections::BTreeMap;
        use std::mem::size_of;
        let bound = size_of::<tr_codec::geometry::BlockInfo>() + 2 * size_of::<BTreeMap<u8, u8>>();
        assert!(size_of::<PieceIo>() <= bound);
    }
}
