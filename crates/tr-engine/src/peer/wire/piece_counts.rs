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
    pub fn observe(&mut self, len: usize, result: &Result<PieceStatus, EngineError>) {
        let n = len as u64;
        let slot = match result {
            Ok(PieceStatus::Unrequested) => &mut self.dup_block_bytes,
            Ok(_) => &mut self.block_bytes,
            Err(_) => return,
        };
        *slot = slot.saturating_add(n);
    }

    pub fn take(&mut self) -> Self {
        std::mem::take(self)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn counts_duplicates_and_accepted_blocks() {
        let mut c = PieceCounts::default();
        c.observe(10, &Ok(PieceStatus::Unrequested));
        c.observe(20, &Ok(PieceStatus::Buffered));
        c.observe(30, &Ok(PieceStatus::Written(1)));
        c.observe(40, &Err(EngineError::PrivacyBlocked(String::new())));
        let taken = c.take();
        assert_eq!((taken.dup_block_bytes, taken.block_bytes), (10, 50));
        assert!(c == PieceCounts::default());
    }
}
