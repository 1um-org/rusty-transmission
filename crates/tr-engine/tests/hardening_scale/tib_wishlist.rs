use std::collections::BTreeSet;
use std::time::{Duration, Instant};

use tr_codec::geometry::{BlockInfo, Span};
use tr_engine::peer::wishlist::{MAX_REQUEST_WINDOW, Wishlist, WishlistMediator};

use super::common::{PIECE, TEN_TIB, TestResult};

const WINDOW: u32 = 64;

/// 10 TiB swarm view where the client wants only the last `WINDOW` pieces.
struct TenTib {
    blocks: BlockInfo,
    first_wanted: u32,
}

impl TenTib {
    fn new() -> Result<Self, Box<dyn std::error::Error>> {
        let blocks = BlockInfo::new(TEN_TIB, PIECE)?;
        let first_wanted = blocks.piece_count() - WINDOW;
        Ok(Self {
            blocks,
            first_wanted,
        })
    }
}

impl WishlistMediator for TenTib {
    fn client_has_block(&self, _block: u32) -> bool {
        false
    }
    fn client_has_piece(&self, _piece: u32) -> bool {
        false
    }
    fn client_wants_piece(&self, piece: u32) -> bool {
        piece >= self.first_wanted
    }
    fn is_sequential_download(&self) -> bool {
        false
    }
    fn sequential_download_from_piece(&self) -> u32 {
        0
    }
    fn count_piece_replication(&self, _piece: u32) -> usize {
        1
    }
    fn block_span(&self, piece: u32) -> Span<u32> {
        self.blocks.block_span_for_piece(piece)
    }
    fn piece_count(&self) -> u32 {
        self.blocks.piece_count()
    }
    fn priority(&self, _piece: u32) -> i8 {
        0
    }
}

fn blocks_of(spans: &[Span<u32>]) -> BTreeSet<u32> {
    spans.iter().flat_map(|s| s.begin..s.end).collect()
}

#[test]
fn wishlist_plans_requests_at_high_block_indices() -> TestResult {
    let med = TenTib::new()?;
    assert!(med.piece_count() > 655_000);
    let start = Instant::now();
    let mut wishlist = Wishlist::new(&med, 42);
    assert!(
        start.elapsed() < Duration::from_secs(10),
        "{:?}",
        start.elapsed()
    );
    assert_eq!(wishlist.candidates().len(), WINDOW as usize);

    let first_block = med.block_span(med.first_wanted).begin;
    let total_blocks = med.blocks.block_count();
    assert!(first_block > 600_000_000);

    let mut requested = BTreeSet::new();
    for _ in 0..8 {
        let spans = wishlist.next(MAX_REQUEST_WINDOW, |_| true);
        let blocks = blocks_of(&spans);
        assert_eq!(blocks.len(), MAX_REQUEST_WINDOW);
        assert!(blocks.iter().all(|&b| b >= first_block && b < total_blocks));
        assert!(
            blocks.is_disjoint(&requested),
            "re-planned requested blocks"
        );
        for span in &spans {
            wishlist.on_sent_request(*span);
        }
        requested.extend(blocks);
    }
    // Request window never exceeds the cap regardless of how many blocks are wanted.
    assert!(blocks_of(&wishlist.next(usize::MAX, |_| true)).len() <= MAX_REQUEST_WINDOW);
    // A peer with none of the wanted pieces gets nothing.
    assert!(wishlist.next(MAX_REQUEST_WINDOW, |_| false).is_empty());
    // Receiving a block removes it from consideration.
    if let Some(&block) = requested.iter().next() {
        wishlist.on_got_block(block);
        assert!(
            wishlist
                .candidates()
                .iter()
                .all(|c| !c.requested.contains(&block) && !c.unrequested.contains(&block))
        );
    }
    Ok(())
}

#[test]
fn final_short_piece_has_short_final_block() -> TestResult {
    let med = TenTib::new()?;
    let last_piece = med.piece_count() - 1;
    let span = med.block_span(last_piece);
    assert_eq!(span.end, med.blocks.block_count());
    assert_eq!(med.blocks.block_size_at(span.end - 1), 16_384 - 100);
    Ok(())
}
