//! Request picking over pieces that share a block.

use super::*;

#[test]
fn straddling_blocks_are_requested_once() -> Result<(), tr_codec::CodecError> {
    // 24 KiB pieces: block 1 spans pieces 0 and 1.
    let blocks = BlockInfo::new(4 * 24_576, 24_576)?;
    let (completed, mut avail) = (Bitfield::new(6), Bitfield::new(4));
    avail.set_has_all();
    let own = PieceIo::new(blocks);
    let src = PickSource {
        blocks,
        completed: &completed,
        avail: &avail,
        own_pieces: &own,
    };
    for (copies, endgame) in [(0, false), (1, true)] {
        let (_, picked) = pick_requests(&[0, 1, 2, 3], 64, endgame, &src, |_| (copies, 0));
        let unique: BTreeSet<_> = picked.iter().map(|r| (r.piece, r.offset)).collect();
        assert_eq!(unique.len(), picked.len());
        let bytes: u64 = picked.iter().map(|r| u64::from(r.length)).sum();
        assert_eq!(bytes, 4 * 24_576);
    }
    Ok(())
}
