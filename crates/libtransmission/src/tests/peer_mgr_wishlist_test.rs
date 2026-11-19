use crate::*;
//@ rewritten-from: tests/libtransmission/peer-mgr-wishlist-test.cc
// This file Copyright (C) 2021-2022 Mnemosyne LLC.
// It may be used under GPLv2 (SPDX: GPL-2.0-only), GPLv3 (SPDX: GPL-3.0-only),
// or any future license endorsed by Mnemosyne LLC.
// License text can be found in the licenses/ folder.
//
// RW-14: the wishlist no longer observes anything. The tests call its `on_*` methods where the
// upstream tests emitted an observable, and hand it the mock mediator per call. The fixture
// helpers are `make_mediator`, `set_spans`, `get_spans` and `run_n`; every test keeps its name,
// inputs and EXPECT_*/ASSERT_* checks.
use super::test_fixtures::*;
use crate::bitfield::*;
use crate::crypto_utils::*;
use crate::peer_common::*;
use crate::peer_mgr_wishlist::*;
use crate::shim::gtest::*;
use crate::transmission::*;
use std::cell::{Cell, RefCell};
use std::collections::{BTreeMap, BTreeSet};

// [deviation: peer_mgr_wishlist_test.102]
/// The `mutable` members of the upstream MockMediator are interior-mutable, so the tests change them through `&`.
pub(crate) struct PeerMgrWishlistTest__MockMediator {
    pub active_request_count_: RefCell<BTreeMap<tr_block_index_t, u8>>,
    pub block_span_: RefCell<BTreeMap<tr_piece_index_t, tr_block_span_t>>,
    pub piece_priority_: RefCell<BTreeMap<tr_piece_index_t, tr_priority_t>>,
    pub piece_replication_: RefCell<BTreeMap<tr_piece_index_t, usize>>,
    pub client_has_block_: RefCell<BTreeSet<tr_block_index_t>>,
    pub client_has_piece_: RefCell<BTreeSet<tr_piece_index_t>>,
    pub client_wants_piece_: RefCell<BTreeSet<tr_piece_index_t>>,
    pub is_sequential_download_: Cell<bool>,
    pub sequential_download_from_piece_: Cell<tr_piece_index_t>,
}

impl PeerMgrWishlistTest__MockMediator {
    pub fn new() -> Self {
        Self {
            active_request_count_: RefCell::new(BTreeMap::new()),
            block_span_: RefCell::new(BTreeMap::new()),
            piece_priority_: RefCell::new(BTreeMap::new()),
            piece_replication_: RefCell::new(BTreeMap::new()),
            client_has_block_: RefCell::new(BTreeSet::new()),
            client_has_piece_: RefCell::new(BTreeSet::new()),
            client_wants_piece_: RefCell::new(BTreeSet::new()),
            is_sequential_download_: Cell::new(false),
            sequential_download_from_piece_: Cell::new(0),
        }
    }
}

impl Wishlist__Mediator for PeerMgrWishlistTest__MockMediator {
    fn client_has_block(&self, block: tr_block_index_t) -> bool {
        self.client_has_block_.borrow().contains(&block)
    }
    fn client_has_piece(&self, piece: tr_piece_index_t) -> bool {
        self.client_has_piece_.borrow().contains(&piece)
    }
    fn client_wants_piece(&self, piece: tr_piece_index_t) -> bool {
        self.client_wants_piece_.borrow().contains(&piece)
    }
    fn is_sequential_download(&self) -> bool {
        self.is_sequential_download_.get()
    }
    fn sequential_download_from_piece(&self) -> tr_piece_index_t {
        self.sequential_download_from_piece_.get()
    }
    fn count_piece_replication(&self, piece: tr_piece_index_t) -> usize {
        *self.piece_replication_.borrow_mut().entry(piece).or_default()
    }
    fn block_span(&self, piece: tr_piece_index_t) -> tr_block_span_t {
        *self.block_span_.borrow_mut().entry(piece).or_insert_with(tr_block_span_t::new)
    }
    fn piece_count(&self) -> tr_piece_index_t {
        self.block_span_.borrow().len() as tr_piece_index_t
    }
    fn priority(&self, piece: tr_piece_index_t) -> tr_priority_t {
        *self.piece_priority_.borrow_mut().entry(piece).or_default()
    }
}

pub fn make_mediator() -> PeerMgrWishlistTest__MockMediator {
    PeerMgrWishlistTest__MockMediator::new()
}

/// Piece `i` covers blocks `spans[i].0 .. spans[i].1`.
pub fn set_spans(med: &PeerMgrWishlistTest__MockMediator, spans: &[(tr_block_index_t, tr_block_index_t)]) {
    for (piece, &(begin, end)) in spans.iter().enumerate() {
        med.block_span_.borrow_mut().insert(piece as tr_piece_index_t, tr_block_span_t { begin, end });
    }
}

/// The blocks a fresh wishlist over `med` asks for from a peer that has every piece.
pub fn get_spans(med: &PeerMgrWishlistTest__MockMediator, n_wanted: usize) -> Vec<tr_block_span_t> {
    Wishlist::new(med).next(med, n_wanted, &mut PeerMgrWishlistTest::PeerHasAllPieces)
}

// Upstream repeats each check 1000 times because the piece salt is random. Under Miri 1000 repeats
// of the whole setup take hours (three of these tests passed 3000 s), so Miri repeats 3 times; the
// checks are the same.
#[cfg(miri)]
const NUM_RUNS: i32 = 3;
#[cfg(not(miri))]
const NUM_RUNS: i32 = 1000;

pub fn run_n(mut f: impl FnMut()) {
    for _ in 0..NUM_RUNS {
        f();
    }
}

impl PeerMgrWishlistTest {
    // [deviation: peer_mgr_wishlist_test.703]
    pub(crate) fn PeerHasAllPieces(_: tr_piece_index_t) -> bool {
        true
    }
}

#[repr(C)]
pub struct PeerMgrWishlistTest {
    pub base: TransmissionTest,
}

impl Fixture for PeerMgrWishlistTest {
    fn __new() -> Self {
        PeerMgrWishlistTest { base: TransmissionTest::__new() }
    }
    fn SetUpTestSuite() { TransmissionTest::SetUpTestSuite() }
    fn SetUp(&mut self) { self.base.SetUp() }
    fn TearDown(&mut self) { self.base.TearDown() }
}

TEST_F!(PeerMgrWishlistTest, doesNotRequestPiecesThatAreNotWanted, |_this| {
    let mediator = make_mediator();
    set_spans(&mediator, &[(0, 100), (100, 200), (200, 250)]);
    mediator.piece_replication_.borrow_mut().insert(0, 1);
    mediator.piece_replication_.borrow_mut().insert(1, 1);
    mediator.piece_replication_.borrow_mut().insert(2, 1);
    mediator.client_wants_piece_.borrow_mut().insert(0);
    let spans = get_spans(&mediator, 1000);
    ASSERT_EQ!(1, spans.len());
    EXPECT_EQ!(mediator.block_span_.borrow()[&0].begin, spans[0].begin);
    EXPECT_EQ!(mediator.block_span_.borrow()[&0].end, spans[0].end);
});
TEST_F!(PeerMgrWishlistTest, doesNotRequestPiecesThatClientHas, |_this| {
    let mediator = make_mediator();
    set_spans(&mediator, &[(0, 100), (100, 200), (200, 250)]);
    mediator.client_has_piece_.borrow_mut().insert(0);
    mediator.client_has_piece_.borrow_mut().insert(1);
    mediator.piece_replication_.borrow_mut().insert(0, 1);
    mediator.piece_replication_.borrow_mut().insert(1, 1);
    mediator.piece_replication_.borrow_mut().insert(2, 1);
    mediator.client_wants_piece_.borrow_mut().insert(0);
    mediator.client_wants_piece_.borrow_mut().insert(1);
    mediator.client_wants_piece_.borrow_mut().insert(2);
    let spans = get_spans(&mediator, 1000);
    ASSERT_EQ!(1, spans.len());
    EXPECT_EQ!(mediator.block_span_.borrow()[&2].begin, spans[0].begin);
    EXPECT_EQ!(mediator.block_span_.borrow()[&2].end, spans[0].end);
});
TEST_F!(PeerMgrWishlistTest, onlyRequestBlocksThePeerHas, |_this| {
    let mediator = make_mediator();
    set_spans(&mediator, &[(0, 100), (100, 200), (200, 250)]);
    mediator.piece_replication_.borrow_mut().insert(0, 0);
    mediator.piece_replication_.borrow_mut().insert(1, 1);
    mediator.piece_replication_.borrow_mut().insert(2, 0);
    mediator.client_wants_piece_.borrow_mut().insert(0);
    mediator.client_wants_piece_.borrow_mut().insert(1);
    mediator.client_wants_piece_.borrow_mut().insert(2);
    // [deviation: peer_mgr_wishlist_test.704]
    fn IsPieceOne(p: tr_piece_index_t) -> bool {
        return p == 1;
    }
    let spans = Wishlist::new(&mediator).next(&mediator, 250, &mut IsPieceOne);
    let mut requested = tr_bitfield::new(250);
    for span in spans.iter() {
        let tr_block_span_t { begin, end } = *span;
        requested.set_span(begin as usize, end as usize, true);
    }
    EXPECT_EQ!(100, requested.count());
    EXPECT_EQ!(0, requested.count__2(0, 100));
    EXPECT_EQ!(100, requested.count__2(100, 200));
    EXPECT_EQ!(0, requested.count__2(200, 250));
});
TEST_F!(PeerMgrWishlistTest, doesNotRequestSameBlockTwice, |_this| {
    let mediator = make_mediator();
    set_spans(&mediator, &[(0, 100), (100, 200), (200, 250)]);
    mediator.piece_replication_.borrow_mut().insert(0, 1);
    mediator.piece_replication_.borrow_mut().insert(1, 1);
    mediator.piece_replication_.borrow_mut().insert(2, 1);
    mediator.client_wants_piece_.borrow_mut().insert(0);
    mediator.client_wants_piece_.borrow_mut().insert(1);
    mediator.client_wants_piece_.borrow_mut().insert(2);
    let mut wishlist = Wishlist::new(&mediator);
    wishlist.on_sent_request(tr_block_span_t { begin: 0, end: 10 });
    let spans = wishlist.next(&mediator, 250, &mut PeerMgrWishlistTest::PeerHasAllPieces);
    let mut requested = tr_bitfield::new(250);
    for span in spans.iter() {
        let tr_block_span_t { begin, end } = *span;
        requested.set_span(begin as usize, end as usize, true);
    }
    EXPECT_EQ!(240, requested.count());
    EXPECT_EQ!(0, requested.count__2(0, 10));
    EXPECT_EQ!(240, requested.count__2(10, 250));
});
TEST_F!(PeerMgrWishlistTest, sequentialDownload, |_this| {
    let spans_after_setup = |n_wanted: usize| {
        let mediator = make_mediator();
        set_spans(&mediator, &[(0, 100), (100, 200), (200, 250)]);
        mediator.piece_replication_.borrow_mut().insert(0, 1);
        mediator.piece_replication_.borrow_mut().insert(1, 1);
        mediator.piece_replication_.borrow_mut().insert(2, 1);
        mediator.client_wants_piece_.borrow_mut().insert(0);
        mediator.client_wants_piece_.borrow_mut().insert(1);
        mediator.client_wants_piece_.borrow_mut().insert(2);
        mediator.is_sequential_download_.set(true);
        return get_spans(&mediator, n_wanted);
    };
    run_n(|| {
        let mut requested = tr_bitfield::new(250);
        let spans = spans_after_setup(100);
        for span in spans.iter() {
            let tr_block_span_t { begin, end } = *span;
            requested.set_span(begin as usize, end as usize, true);
        }
        EXPECT_EQ!(100, requested.count());
        EXPECT_EQ!(50, requested.count__2(0, 100));
        EXPECT_EQ!(0, requested.count__2(100, 200));
        EXPECT_EQ!(50, requested.count__2(200, 250));
    });
    run_n(|| {
        let mut requested = tr_bitfield::new(250);
        let spans = spans_after_setup(200);
        for span in spans.iter() {
            let tr_block_span_t { begin, end } = *span;
            requested.set_span(begin as usize, end as usize, true);
        }
        EXPECT_EQ!(200, requested.count());
        EXPECT_EQ!(100, requested.count__2(0, 100));
        EXPECT_EQ!(50, requested.count__2(100, 200));
        EXPECT_EQ!(50, requested.count__2(200, 250));
    });
});
TEST_F!(PeerMgrWishlistTest, sequentialDownloadFromPiece, |_this| {
    let spans_after_setup = |n_wanted: usize| {
        let mediator = make_mediator();
        set_spans(&mediator, &[(0, 100), (100, 200), (200, 300), (300, 400)]);
        mediator.piece_replication_.borrow_mut().insert(0, 1);
        mediator.piece_replication_.borrow_mut().insert(1, 1);
        mediator.piece_replication_.borrow_mut().insert(2, 1);
        mediator.piece_replication_.borrow_mut().insert(3, 1);
        { let mut i: tr_piece_index_t = 0; while i < mediator.piece_count() {
            mediator.client_wants_piece_.borrow_mut().insert(i);
            i = i.wrapping_add(1);
        } }
        mediator.is_sequential_download_.set(true);
        mediator.sequential_download_from_piece_.set(2);
        return get_spans(&mediator, n_wanted);
    };
    run_n(|| {
        let mut requested = tr_bitfield::new(400);
        let spans = spans_after_setup(300);
        for span in spans.iter() {
            let tr_block_span_t { begin, end } = *span;
            requested.set_span(begin as usize, end as usize, true);
        }
        EXPECT_EQ!(300, requested.count());
        EXPECT_EQ!(100, requested.count__2(0, 100));
        EXPECT_EQ!(0, requested.count__2(100, 200));
        EXPECT_EQ!(100, requested.count__2(200, 300));
        EXPECT_EQ!(100, requested.count__2(300, 400));
    });
});
TEST_F!(PeerMgrWishlistTest, doesNotRequestTooManyBlocks, |_this| {
    let mediator = make_mediator();
    set_spans(&mediator, &[(0, 100), (100, 200), (200, 250)]);
    mediator.piece_replication_.borrow_mut().insert(0, 1);
    mediator.piece_replication_.borrow_mut().insert(1, 1);
    mediator.piece_replication_.borrow_mut().insert(2, 1);
        { let mut i: tr_piece_index_t = 0; while i < mediator.piece_count() {
            mediator.client_wants_piece_.borrow_mut().insert(i);
            i = i.wrapping_add(1);
        } }
    const NumWanted: usize = 10;
    let spans = get_spans(&mediator, NumWanted);
    let mut n_got: usize = 0;
        for span in spans.iter() {
            let tr_block_span_t { begin, end } = *span;
            n_got = n_got.wrapping_add(end.wrapping_sub(begin) as usize);
        }
    EXPECT_EQ!(NumWanted, n_got);
});

TEST_F!(PeerMgrWishlistTest, prefersHighPriorityPieces, |_this| {
    let spans_after_setup = |n_wanted: usize| {
        let mediator = make_mediator();
        set_spans(&mediator, &[(0, 100), (100, 200), (200, 300)]);
        mediator.piece_replication_.borrow_mut().insert(0, 1);
        mediator.piece_replication_.borrow_mut().insert(1, 1);
        mediator.piece_replication_.borrow_mut().insert(2, 1);
            { let mut i: tr_piece_index_t = 0; while i < mediator.piece_count() {
                mediator.client_wants_piece_.borrow_mut().insert(i);
                i = i.wrapping_add(1);
            } }
        mediator.piece_priority_.borrow_mut().insert(1, TR_PRI_HIGH);
        return get_spans(&mediator, n_wanted);
    };
    run_n(|| {
        let spans = spans_after_setup(10);
        let mut requested = tr_bitfield::new(300);
        for span in spans.iter() {
            let tr_block_span_t { begin, end } = *span;
            requested.set_span(begin as usize, end as usize, true);
        }
        EXPECT_EQ!(10, requested.count());
        EXPECT_EQ!(0, requested.count__2(0, 100));
        EXPECT_EQ!(10, requested.count__2(100, 200));
        EXPECT_EQ!(0, requested.count__2(200, 300));
    });
});

TEST_F!(PeerMgrWishlistTest, prefersNearlyCompletePieces, |_this| {
    let spans_after_setup = |n_wanted: usize| {
        let mediator = make_mediator();
        set_spans(&mediator, &[(0, 100), (100, 200), (200, 300)]);
        mediator.piece_replication_.borrow_mut().insert(0, 1);
        mediator.piece_replication_.borrow_mut().insert(1, 1);
        mediator.piece_replication_.borrow_mut().insert(2, 1);
            { let mut i: tr_piece_index_t = 0; while i < mediator.piece_count() {
                mediator.client_wants_piece_.borrow_mut().insert(i);
                i = i.wrapping_add(1);
            } }
        const MissingBlockCount: [u32; 3] = [10, 20, 100];
        const _: () = assert!(MissingBlockCount.len() == 3);
            { let mut piece: tr_piece_index_t = 0; while piece < 3 {
                let tr_block_span_t { begin, end } = mediator.block_span_.borrow()[&piece];
                let have_end = end.wrapping_sub(MissingBlockCount[piece as usize]);
                { let mut i: tr_piece_index_t = begin; while i < have_end {
                    mediator.client_has_block_.borrow_mut().insert(i);
                    i = i.wrapping_add(1);
                } }
                piece = piece.wrapping_add(1);
            } }
        return get_spans(&mediator, n_wanted);
    };
    run_n(|| {
        let spans = spans_after_setup(10);
        let mut requested = tr_bitfield::new(300);
        for span in spans.iter() {
            let tr_block_span_t { begin, end } = *span;
            requested.set_span(begin as usize, end as usize, true);
        }
        EXPECT_EQ!(10, requested.count());
        EXPECT_EQ!(10, requested.count__2(0, 100));
        EXPECT_EQ!(0, requested.count__2(100, 300));
    });
    run_n(|| {
        let spans = spans_after_setup(20);
        let mut requested = tr_bitfield::new(300);
        for span in spans.iter() {
            let tr_block_span_t { begin, end } = *span;
            requested.set_span(begin as usize, end as usize, true);
        }
        EXPECT_EQ!(20, requested.count());
        EXPECT_EQ!(10, requested.count__2(0, 100));
        EXPECT_EQ!(10, requested.count__2(100, 200));
        EXPECT_EQ!(0, requested.count__2(200, 300));
    });
});

TEST_F!(PeerMgrWishlistTest, prefersRarerPieces, |_this| {
    let spans_after_setup = |n_wanted: usize| {
        let mediator = make_mediator();
        set_spans(&mediator, &[(0, 100), (100, 200), (200, 300)]);
            { let mut i: tr_piece_index_t = 0; while i < mediator.piece_count() {
                mediator.client_wants_piece_.borrow_mut().insert(i);
                i = i.wrapping_add(1);
            } }
        mediator.piece_replication_.borrow_mut().insert(0, 1);
        mediator.piece_replication_.borrow_mut().insert(1, 3);
        mediator.piece_replication_.borrow_mut().insert(2, 2);
        return get_spans(&mediator, n_wanted);
    };
    run_n(|| {
        let spans = spans_after_setup(100);
        let mut requested = tr_bitfield::new(300);
        for span in spans.iter() {
            let tr_block_span_t { begin, end } = *span;
            requested.set_span(begin as usize, end as usize, true);
        }
        EXPECT_EQ!(100, requested.count());
        EXPECT_EQ!(100, requested.count__2(0, 100));
        EXPECT_EQ!(0, requested.count__2(100, 300));
    });
    run_n(|| {
        let spans = spans_after_setup(150);
        let mut requested = tr_bitfield::new(300);
        for span in spans.iter() {
            let tr_block_span_t { begin, end } = *span;
            requested.set_span(begin as usize, end as usize, true);
        }
        EXPECT_EQ!(150, requested.count());
        EXPECT_EQ!(100, requested.count__2(0, 100));
        EXPECT_EQ!(0, requested.count__2(100, 200));
        EXPECT_EQ!(50, requested.count__2(200, 300));
    });
});

TEST_F!(PeerMgrWishlistTest, peerDisconnectDecrementsReplication, |_this| {
    let spans_after_setup = |n_wanted: usize| {
        let mediator = make_mediator();
        set_spans(&mediator, &[(0, 100), (100, 200), (200, 300)]);
            { let mut i: tr_piece_index_t = 0; while i < mediator.piece_count() {
                mediator.client_wants_piece_.borrow_mut().insert(i);
                i = i.wrapping_add(1);
            } }
        mediator.piece_replication_.borrow_mut().insert(0, 2);
        mediator.piece_replication_.borrow_mut().insert(1, 2);
        mediator.piece_replication_.borrow_mut().insert(2, 2);
        let mut wishlist = Wishlist::new(&mediator);
        let mut have = tr_bitfield::new(3);
        have.set(0, true);
        wishlist.on_peer_disconnect(&have, &tr_bitfield::new(300));
        return wishlist.next(&mediator, n_wanted, &mut PeerMgrWishlistTest::PeerHasAllPieces);
    };
    run_n(|| {
        let spans = spans_after_setup(100);
        let mut requested = tr_bitfield::new(300);
        for span in spans.iter() {
            let tr_block_span_t { begin, end } = *span;
            requested.set_span(begin as usize, end as usize, true);
        }
        EXPECT_EQ!(100, requested.count());
        EXPECT_EQ!(100, requested.count__2(0, 100));
        EXPECT_EQ!(0, requested.count__2(100, 300));
    });
    run_n(|| {
        let spans = spans_after_setup(150);
        let mut requested = tr_bitfield::new(300);
        for span in spans.iter() {
            let tr_block_span_t { begin, end } = *span;
            requested.set_span(begin as usize, end as usize, true);
        }
        EXPECT_EQ!(150, requested.count());
        EXPECT_EQ!(100, requested.count__2(0, 100));
        EXPECT_EQ!(50, requested.count__2(100, 300));
    });
});

TEST_F!(PeerMgrWishlistTest, gotBadPieceResetsPiece, |_this| {
    let spans_after_setup = |n_wanted: usize| {
        let mediator = make_mediator();
        set_spans(&mediator, &[(0, 100), (100, 200), (200, 300)]);
            { let mut i: tr_piece_index_t = 0; while i < mediator.piece_count() {
                mediator.client_wants_piece_.borrow_mut().insert(i);
                i = i.wrapping_add(1);
            } }
        mediator.piece_replication_.borrow_mut().insert(0, 2);
        mediator.piece_replication_.borrow_mut().insert(1, 2);
        mediator.piece_replication_.borrow_mut().insert(2, 2);
        let mut wishlist = Wishlist::new(&mediator);
        wishlist.on_sent_request(tr_block_span_t { begin: 0, end: 50 });
        wishlist.on_sent_request(tr_block_span_t { begin: 100, end: 150 });
        wishlist.on_sent_request(tr_block_span_t { begin: 200, end: 250 });
        let random_piece = tr_rand_int(3u32);
        wishlist.on_sent_request(tr_block_span_t { begin: random_piece.wrapping_mul(100).wrapping_add(50), end: random_piece.wrapping_add(1).wrapping_mul(100) });
        wishlist.on_got_bad_piece(&mediator, random_piece);
        return (wishlist.next(&mediator, n_wanted, &mut PeerMgrWishlistTest::PeerHasAllPieces), random_piece);
    };
    run_n(|| {
        let (spans, bad_piece) = spans_after_setup(101);
        let mut requested = tr_bitfield::new(300);
        for span in spans.iter() {
            let tr_block_span_t { begin, end } = *span;
            requested.set_span(begin as usize, end as usize, true);
        }
        EXPECT_EQ!(101, requested.count());
        EXPECT_EQ!(1, requested.count__2((bad_piece as usize).wrapping_mul(100), (bad_piece.wrapping_add(1) as usize).wrapping_mul(100)));
    });
});

TEST_F!(PeerMgrWishlistTest, gotBitfieldIncrementsReplication, |_this| {
    let spans_after_setup = |n_wanted: usize| {
        let mediator = make_mediator();
        set_spans(&mediator, &[(0, 100), (100, 200), (200, 300)]);
            { let mut i: tr_piece_index_t = 0; while i < mediator.piece_count() {
                mediator.client_wants_piece_.borrow_mut().insert(i);
                i = i.wrapping_add(1);
            } }
        mediator.piece_replication_.borrow_mut().insert(0, 2);
        mediator.piece_replication_.borrow_mut().insert(1, 2);
        mediator.piece_replication_.borrow_mut().insert(2, 2);
        let mut wishlist = Wishlist::new(&mediator);
        let mut have = tr_bitfield::new(3);
        have.set_span(0, 2, true);
        wishlist.on_got_bitfield(&have);
        return wishlist.next(&mediator, n_wanted, &mut PeerMgrWishlistTest::PeerHasAllPieces);
    };
    run_n(|| {
        let spans = spans_after_setup(100);
        let mut requested = tr_bitfield::new(300);
        for span in spans.iter() {
            requested.set_span(span.begin as usize, span.end as usize, true);
        }
        EXPECT_EQ!(100, requested.count());
        EXPECT_EQ!(0, requested.count__2(0, 200));
        EXPECT_EQ!(100, requested.count__2(200, 300));
    });
    run_n(|| {
        let spans = spans_after_setup(150);
        let mut requested = tr_bitfield::new(300);
        for span in spans.iter() {
            requested.set_span(span.begin as usize, span.end as usize, true);
        }
        EXPECT_EQ!(150, requested.count());
        EXPECT_EQ!(50, requested.count__2(0, 200));
        EXPECT_EQ!(100, requested.count__2(200, 300));
    });
});
TEST_F!(PeerMgrWishlistTest, sentRequestsResortsPiece, |_this| {
    let spans_after_setup = |n_wanted: usize| {
        let mediator = make_mediator();
        set_spans(&mediator, &[(0, 100), (100, 200), (200, 300)]);
        mediator.piece_replication_.borrow_mut().insert(0, 1);
        mediator.piece_replication_.borrow_mut().insert(1, 1);
        mediator.piece_replication_.borrow_mut().insert(2, 1);
        { let mut i: tr_piece_index_t = 0; while i < mediator.piece_count() {
            mediator.client_wants_piece_.borrow_mut().insert(i);
            i = i.wrapping_add(1);
        } }
        let mut wishlist = Wishlist::new(&mediator);
        wishlist.on_sent_request(tr_block_span_t { begin: 0, end: 1 });
        return wishlist.next(&mediator, n_wanted, &mut PeerMgrWishlistTest::PeerHasAllPieces);
    };
    run_n(|| {
        let spans = spans_after_setup(100);
        let mut requested = tr_bitfield::new(300);
        for span in spans.iter() {
            let tr_block_span_t { begin, end } = *span;
            requested.set_span(begin as usize, end as usize, true);
        }
        EXPECT_EQ!(100, requested.count());
        EXPECT_EQ!(99, requested.count__2(0, 100));
        EXPECT_EQ!(1, requested.count__2(100, 300));
    });
    run_n(|| {
        let spans = spans_after_setup(150);
        let mut requested = tr_bitfield::new(300);
        for span in spans.iter() {
            let tr_block_span_t { begin, end } = *span;
            requested.set_span(begin as usize, end as usize, true);
        }
        EXPECT_EQ!(150, requested.count());
        EXPECT_EQ!(99, requested.count__2(0, 100));
        EXPECT_EQ!(51, requested.count__2(100, 300));
    });
});

TEST_F!(PeerMgrWishlistTest, gotBlockResortsPiece, |_this| {
    let spans_after_setup = |n_wanted: usize| {
        let mediator = make_mediator();
        set_spans(&mediator, &[(0, 100), (100, 200), (200, 300)]);
        mediator.piece_replication_.borrow_mut().insert(0, 1);
        mediator.piece_replication_.borrow_mut().insert(1, 1);
        mediator.piece_replication_.borrow_mut().insert(2, 1);
        { let mut i: tr_piece_index_t = 0; while i < mediator.piece_count() {
            mediator.client_wants_piece_.borrow_mut().insert(i);
            i = i.wrapping_add(1);
        } }
        let mut wishlist = Wishlist::new(&mediator);
        wishlist.on_got_block(0);
        return wishlist.next(&mediator, n_wanted, &mut PeerMgrWishlistTest::PeerHasAllPieces);
    };
    run_n(|| {
        let spans = spans_after_setup(100);
        let mut requested = tr_bitfield::new(300);
        for span in spans.iter() {
            let tr_block_span_t { begin, end } = *span;
            requested.set_span(begin as usize, end as usize, true);
        }
        EXPECT_EQ!(100, requested.count());
        EXPECT_EQ!(99, requested.count__2(0, 100));
        EXPECT_EQ!(1, requested.count__2(100, 300));
    });
    run_n(|| {
        let spans = spans_after_setup(150);
        let mut requested = tr_bitfield::new(300);
        for span in spans.iter() {
            let tr_block_span_t { begin, end } = *span;
            requested.set_span(begin as usize, end as usize, true);
        }
        EXPECT_EQ!(150, requested.count());
        EXPECT_EQ!(99, requested.count__2(0, 100));
        EXPECT_EQ!(51, requested.count__2(100, 300));
    });
});

TEST_F!(PeerMgrWishlistTest, gotHaveIncrementsReplication, |_this| {
    let spans_after_setup = |n_wanted: usize| {
        let mediator = make_mediator();
        set_spans(&mediator, &[(0, 100), (100, 200), (200, 300)]);
        { let mut i: tr_piece_index_t = 0; while i < mediator.piece_count() {
            mediator.client_wants_piece_.borrow_mut().insert(i);
            i = i.wrapping_add(1);
        } }
        mediator.piece_replication_.borrow_mut().insert(0, 2);
        mediator.piece_replication_.borrow_mut().insert(1, 2);
        mediator.piece_replication_.borrow_mut().insert(2, 2);
        let mut wishlist = Wishlist::new(&mediator);
        wishlist.on_got_have(0);
        return wishlist.next(&mediator, n_wanted, &mut PeerMgrWishlistTest::PeerHasAllPieces);
    };
    run_n(|| {
        let spans = spans_after_setup(200);
        let mut requested = tr_bitfield::new(300);
        for span in spans.iter() {
            let tr_block_span_t { begin, end } = *span;
            requested.set_span(begin as usize, end as usize, true);
        }
        EXPECT_EQ!(200, requested.count());
        EXPECT_EQ!(0, requested.count__2(0, 100));
        EXPECT_EQ!(200, requested.count__2(100, 300));
    });
    run_n(|| {
        let spans = spans_after_setup(250);
        let mut requested = tr_bitfield::new(300);
        for span in spans.iter() {
            let tr_block_span_t { begin, end } = *span;
            requested.set_span(begin as usize, end as usize, true);
        }
        EXPECT_EQ!(250, requested.count());
        EXPECT_EQ!(50, requested.count__2(0, 100));
        EXPECT_EQ!(200, requested.count__2(100, 300));
    });
});

TEST_F!(PeerMgrWishlistTest, gotChokeResetsRequestedBlocks, |_this| {
    let spans_after_setup = |n_wanted: usize| {
        let mediator = make_mediator();
        set_spans(&mediator, &[(0, 100), (100, 200), (200, 300)]);
        mediator.piece_replication_.borrow_mut().insert(0, 2);
        mediator.piece_replication_.borrow_mut().insert(1, 2);
        mediator.piece_replication_.borrow_mut().insert(2, 2);
        { let mut i: tr_piece_index_t = 0; while i < mediator.piece_count() {
            mediator.client_wants_piece_.borrow_mut().insert(i);
            i = i.wrapping_add(1);
        } }
        let mut wishlist = Wishlist::new(&mediator);
        wishlist.on_sent_request(tr_block_span_t { begin: 0, end: 250 });
        let mut requested = tr_bitfield::new(300);
        requested.set_span(0, 10, true);
        wishlist.on_got_choke(&requested);
        return wishlist.next(&mediator, n_wanted, &mut PeerMgrWishlistTest::PeerHasAllPieces);
    };
    run_n(|| {
        let spans = spans_after_setup(300);
        let mut requested = tr_bitfield::new(300);
        for span in spans.iter() {
            let tr_block_span_t { begin, end } = *span;
            requested.set_span(begin as usize, end as usize, true);
        }
        EXPECT_EQ!(60, requested.count());
        EXPECT_EQ!(10, requested.count__2(0, 10));
        EXPECT_EQ!(0, requested.count__2(10, 250));
        EXPECT_EQ!(50, requested.count__2(250, 300));
    });
});

TEST_F!(PeerMgrWishlistTest, gotHaveAllDoesNotAffectOrder, |_this| {
    let spans_after_setup = |n_wanted: usize| {
        let mediator = make_mediator();
        set_spans(&mediator, &[(0, 100), (100, 200), (200, 300)]);
        { let mut i: tr_piece_index_t = 0; while i < mediator.piece_count() {
            mediator.client_wants_piece_.borrow_mut().insert(i);
            i = i.wrapping_add(1);
        } }
        mediator.piece_replication_.borrow_mut().insert(0, 1);
        mediator.piece_replication_.borrow_mut().insert(1, 2);
        mediator.piece_replication_.borrow_mut().insert(2, 3);
        let mut wishlist = Wishlist::new(&mediator);
        wishlist.on_got_have_all();
        return wishlist.next(&mediator, n_wanted, &mut PeerMgrWishlistTest::PeerHasAllPieces);
    };
    run_n(|| {
        let spans = spans_after_setup(150);
        let mut requested = tr_bitfield::new(300);
        for span in spans.iter() {
            let tr_block_span_t { begin, end } = *span;
            requested.set_span(begin as usize, end as usize, true);
        }
        EXPECT_EQ!(150, requested.count());
        EXPECT_EQ!(100, requested.count__2(0, 100));
        EXPECT_EQ!(50, requested.count__2(100, 200));
        EXPECT_EQ!(0, requested.count__2(200, 300));
    });
    run_n(|| {
        let spans = spans_after_setup(250);
        let mut requested = tr_bitfield::new(300);
        for span in spans.iter() {
            let tr_block_span_t { begin, end } = *span;
            requested.set_span(begin as usize, end as usize, true);
        }
        EXPECT_EQ!(250, requested.count());
        EXPECT_EQ!(200, requested.count__2(0, 200));
        EXPECT_EQ!(50, requested.count__2(200, 300));
    });
});

TEST_F!(PeerMgrWishlistTest, gotRejectResetsBlock, |_this| {
    let spans_after_setup = |n_wanted: usize| {
        let mediator = make_mediator();
        set_spans(&mediator, &[(0, 100), (100, 200), (200, 300)]);
        mediator.piece_replication_.borrow_mut().insert(0, 2);
        mediator.piece_replication_.borrow_mut().insert(1, 2);
        mediator.piece_replication_.borrow_mut().insert(2, 2);
        { let mut i: tr_piece_index_t = 0; while i < mediator.piece_count() {
            mediator.client_wants_piece_.borrow_mut().insert(i);
            i = i.wrapping_add(1);
        } }
        let mut wishlist = Wishlist::new(&mediator);
        wishlist.on_sent_request(tr_block_span_t { begin: 0, end: 250 });
        let mut rejected_bitfield = tr_bitfield::new(300);
        { let mut i: tr_block_index_t = 0; let n: tr_block_index_t = tr_rand_int(250); while i <= n {
            let block: tr_block_index_t = tr_rand_int(250);
            rejected_bitfield.set(block as usize, true);
            wishlist.on_got_reject(block);
            i = i.wrapping_add(1);
        } }
        return (wishlist.next(&mediator, n_wanted, &mut PeerMgrWishlistTest::PeerHasAllPieces), rejected_bitfield);
    };
    run_n(|| {
        let (spans, expected) = spans_after_setup(300);
        let mut requested = tr_bitfield::new(300);
        for span in spans.iter() {
            let tr_block_span_t { begin, end } = *span;
            requested.set_span(begin as usize, end as usize, true);
        }
        EXPECT_EQ!(50 + expected.count(), requested.count());
        EXPECT_EQ!(50, requested.count__2(250, 300));
        { let mut i: tr_block_index_t = 0; while i < 250 {
            EXPECT_EQ!(expected.test(i as usize), requested.test(i as usize));
            i = i.wrapping_add(1);
        } }
    });
});

TEST_F!(PeerMgrWishlistTest, gotRejectResortsPiece, |_this| {
    let spans_after_setup = |n_wanted: usize| {
        let mediator = make_mediator();
        set_spans(&mediator, &[(0, 100), (100, 200)]);
        mediator.piece_replication_.borrow_mut().insert(0, 2);
        mediator.piece_replication_.borrow_mut().insert(1, 2);
        mediator.client_wants_piece_.borrow_mut().insert(0);
        mediator.client_wants_piece_.borrow_mut().insert(1);
        // [deviation: peer_mgr_wishlist_test.300]
        let random_piece: tr_piece_index_t = tr_rand_int(2);
        // [deviation: peer_mgr_wishlist_test.300]
        let reject_block: tr_block_index_t = mediator.block_span_.borrow()[&random_piece].begin;
        let mut wishlist = Wishlist::new(&mediator);
        wishlist.on_sent_request(tr_block_span_t { begin: 0, end: 50 });
        wishlist.on_sent_request(tr_block_span_t { begin: 100, end: 150 });
        wishlist.on_got_reject(reject_block);
        return (wishlist.next(&mediator, n_wanted, &mut PeerMgrWishlistTest::PeerHasAllPieces), 1 - random_piece);
    };
    run_n(|| {
        let (spans, expected_piece) = spans_after_setup(1);
        let mut requested = tr_bitfield::new(200);
        for span in spans.iter() {
            let tr_block_span_t { begin, end } = *span;
            requested.set_span(begin as usize, end as usize, true);
        }
        EXPECT_EQ!(1, requested.count());
        EXPECT_TRUE!(requested.test(((expected_piece as usize) * 100) + 50));
    });
});
TEST_F!(PeerMgrWishlistTest, sentCancelResetsBlocks, |_this| {
    let spans_after_setup = |n_wanted: usize| {
        let mediator = make_mediator();
        set_spans(&mediator, &[(0, 100), (100, 200), (200, 300)]);
        mediator.piece_replication_.borrow_mut().insert(0, 2);
        mediator.piece_replication_.borrow_mut().insert(1, 2);
        mediator.piece_replication_.borrow_mut().insert(2, 2);
        { let mut i: tr_piece_index_t = 0; while i < mediator.piece_count() {
            mediator.client_wants_piece_.borrow_mut().insert(i);
            i = i.wrapping_add(1);
        } }
        let mut wishlist = Wishlist::new(&mediator);
        wishlist.on_sent_request(tr_block_span_t { begin: 0, end: 250 });
        let mut cancelled_bitfield = tr_bitfield::new(300);
        { let mut i: tr_block_index_t = 0; let n: tr_block_index_t = tr_rand_int(250); while i <= n {
            let block: tr_block_index_t = tr_rand_int(250);
            cancelled_bitfield.set(block as usize, true);
            wishlist.on_sent_cancel(block);
            i = i.wrapping_add(1);
        } }
        return (wishlist.next(&mediator, n_wanted, &mut PeerMgrWishlistTest::PeerHasAllPieces), cancelled_bitfield);
    };
    run_n(|| {
        let (spans, expected) = spans_after_setup(300);
        let mut requested = tr_bitfield::new(300);
        for span in spans.iter() {
            let tr_block_span_t { begin, end } = *span;
            requested.set_span(begin as usize, end as usize, true);
        }
        EXPECT_EQ!(50 + expected.count(), requested.count());
        EXPECT_EQ!(50, requested.count__2(250, 300));
        { let mut i: tr_block_index_t = 0; while i < 250 {
            EXPECT_EQ!(expected.test(i as usize), requested.test(i as usize));
            i = i.wrapping_add(1);
        } }
    });
});
TEST_F!(PeerMgrWishlistTest, doesNotRequestBlockAfterBlockCompleted, |_this| {
    let spans_after_setup = |n_wanted: usize| {
        let mediator = make_mediator();
        set_spans(&mediator, &[(0, 100), (100, 200), (200, 300)]);
        mediator.piece_replication_.borrow_mut().insert(0, 2);
        mediator.piece_replication_.borrow_mut().insert(1, 2);
        mediator.piece_replication_.borrow_mut().insert(2, 2);
        { let mut i: tr_piece_index_t = 0; while i < mediator.piece_count() {
            mediator.client_wants_piece_.borrow_mut().insert(i);
            i = i.wrapping_add(1);
        } }
        let mut wishlist = Wishlist::new(&mediator);
        wishlist.on_sent_request(tr_block_span_t { begin: 0, end: 120 });
        return wishlist.next(&mediator, n_wanted, &mut PeerMgrWishlistTest::PeerHasAllPieces);
    };
    run_n(|| {
        let spans = spans_after_setup(300);
        let mut requested = tr_bitfield::new(300);
        for span in spans.iter() {
            let tr_block_span_t { begin, end } = *span;
            requested.set_span(begin as usize, end as usize, true);
        }
        EXPECT_EQ!(180, requested.count());
        EXPECT_EQ!(0, requested.count__2(0, 120));
        EXPECT_EQ!(180, requested.count__2(120, 300));
    });
});
TEST_F!(PeerMgrWishlistTest, doesNotRequestPieceAfterPieceCompleted, |_this| {
    let mediator = make_mediator();
    set_spans(&mediator, &[(0, 100), (100, 200), (200, 300)]);
    mediator.piece_replication_.borrow_mut().insert(0, 1);
    mediator.piece_replication_.borrow_mut().insert(1, 1);
    mediator.piece_replication_.borrow_mut().insert(2, 1);
    { let mut i: tr_piece_index_t = 0; while i < mediator.piece_count() {
        mediator.client_wants_piece_.borrow_mut().insert(i);
        i = i.wrapping_add(1);
    } }
    let mut wishlist = Wishlist::new(&mediator);
    wishlist.on_sent_request(mediator.block_span_.borrow()[&0]);
    { let tr_block_span_t { begin: mut block, end } = mediator.block_span_.borrow()[&0]; while block < end {
        mediator.client_has_block_.borrow_mut().insert(block);
        wishlist.on_got_block(block);
        block = block.wrapping_add(1);
    } }
    mediator.client_has_piece_.borrow_mut().insert(0);
    wishlist.on_piece_completed(0);
    let spans = wishlist.next(&mediator, 10, &mut PeerMgrWishlistTest::PeerHasAllPieces);
    let mut requested = tr_bitfield::new(300);
    for span in spans.iter() {
        let tr_block_span_t { begin, end } = *span;
        requested.set_span(begin as usize, end as usize, true);
    }
    EXPECT_EQ!(10, requested.count());
    EXPECT_EQ!(0, requested.count__2(0, 100));
    EXPECT_EQ!(10, requested.count__2(100, 300));
});
TEST_F!(PeerMgrWishlistTest, settingPriorityResortsCandidates, |_this| {
    let spans_after_setup = |n_wanted: usize| {
        let mediator = make_mediator();
        set_spans(&mediator, &[(0, 100), (100, 200), (200, 300)]);
        mediator.piece_replication_.borrow_mut().insert(0, 1);
        mediator.piece_replication_.borrow_mut().insert(1, 1);
        mediator.piece_replication_.borrow_mut().insert(2, 1);
        { let mut i: tr_piece_index_t = 0; while i < mediator.piece_count() {
            mediator.client_wants_piece_.borrow_mut().insert(i);
            i = i.wrapping_add(1);
        } }
        let mut wishlist = Wishlist::new(&mediator);
        mediator.piece_priority_.borrow_mut().insert(1, TR_PRI_HIGH);
        wishlist.on_priority_changed(&mediator);
        return wishlist.next(&mediator, n_wanted, &mut PeerMgrWishlistTest::PeerHasAllPieces);
    };
    run_n(|| {
        let spans = spans_after_setup(10);
        let mut requested = tr_bitfield::new(300);
        for span in spans.iter() {
            let tr_block_span_t { begin, end } = *span;
            requested.set_span(begin as usize, end as usize, true);
        }
        EXPECT_EQ!(10, requested.count());
        EXPECT_EQ!(0, requested.count__2(0, 100));
        EXPECT_EQ!(10, requested.count__2(100, 200));
        EXPECT_EQ!(0, requested.count__2(200, 300));
    });
});
TEST_F!(PeerMgrWishlistTest, settingSequentialDownloadResortsCandidates, |_this| {
    let spans_after_setup = |n_wanted: usize| {
        let mediator = make_mediator();
        set_spans(&mediator, &[(0, 100), (100, 200), (200, 300)]);
        mediator.piece_replication_.borrow_mut().insert(0, 1);
        mediator.piece_replication_.borrow_mut().insert(1, 1);
        mediator.piece_replication_.borrow_mut().insert(2, 1);
        { let mut i: tr_piece_index_t = 0; while i < mediator.piece_count() {
            mediator.client_wants_piece_.borrow_mut().insert(i);
            i = i.wrapping_add(1);
        } }
        let mut wishlist = Wishlist::new(&mediator);
        mediator.is_sequential_download_.set(true);
        wishlist.on_sequential_download_changed(&mediator);
        return wishlist.next(&mediator, n_wanted, &mut PeerMgrWishlistTest::PeerHasAllPieces);
    };
    run_n(|| {
        let mut requested = tr_bitfield::new(300);
        let mut spans = spans_after_setup(150);
        for span in spans.iter() {
            let tr_block_span_t { begin, end } = *span;
            requested.set_span(begin as usize, end as usize, true);
        }
        EXPECT_EQ!(150, requested.count());
        EXPECT_EQ!(100, requested.count__2(0, 100));
        EXPECT_EQ!(0, requested.count__2(100, 200));
        EXPECT_EQ!(50, requested.count__2(200, 300));
    });
    run_n(|| {
        let mut requested = tr_bitfield::new(300);
        let mut spans = spans_after_setup(250);
        for span in spans.iter() {
            requested.set_span(span.begin as usize, span.end as usize, true);
        }
        EXPECT_EQ!(250, requested.count());
        EXPECT_EQ!(100, requested.count__2(0, 100));
        EXPECT_EQ!(50, requested.count__2(100, 200));
        EXPECT_EQ!(100, requested.count__2(200, 300));
    });
});
TEST_F!(PeerMgrWishlistTest, sequentialDownloadFromPieceResortsCandidates, |_this| {
    let spans_after_setup = |n_wanted: usize| {
        let mediator = make_mediator();
        set_spans(&mediator, &[(0, 100), (100, 200), (200, 300), (300, 400)]);
        mediator.piece_replication_.borrow_mut().insert(0, 1);
        mediator.piece_replication_.borrow_mut().insert(1, 1);
        mediator.piece_replication_.borrow_mut().insert(2, 1);
        mediator.piece_replication_.borrow_mut().insert(3, 1);
        { let mut i: tr_piece_index_t = 0; while i < mediator.piece_count() {
            mediator.client_wants_piece_.borrow_mut().insert(i);
            i = i.wrapping_add(1);
        } }
        let mut wishlist = Wishlist::new(&mediator);
        mediator.is_sequential_download_.set(true);
        wishlist.on_sequential_download_changed(&mediator);
        mediator.sequential_download_from_piece_.set(2);
        wishlist.on_sequential_download_from_piece_changed(&mediator);
        return wishlist.next(&mediator, n_wanted, &mut PeerMgrWishlistTest::PeerHasAllPieces);
    };
    run_n(|| {
        let mut requested = tr_bitfield::new(400);
        let spans = spans_after_setup(300);
        for span in spans.iter() {
            let tr_block_span_t { begin, end } = *span;
            requested.set_span(begin as usize, end as usize, true);
        }
        EXPECT_EQ!(300, requested.count());
        EXPECT_EQ!(100, requested.count__2(0, 100));
        EXPECT_EQ!(0, requested.count__2(100, 200));
        EXPECT_EQ!(100, requested.count__2(200, 300));
        EXPECT_EQ!(100, requested.count__2(300, 400));
    });
});
TEST_F!(PeerMgrWishlistTest, setFileWantedUpdatesCandidateListAdd, |_this| {
    let spans_after_setup = |n_wanted: usize| {
        let mediator = make_mediator();
        set_spans(&mediator, &[(0, 100), (100, 200), (200, 300), (300, 400)]);
        mediator.piece_replication_.borrow_mut().insert(0, 1);
        mediator.piece_replication_.borrow_mut().insert(1, 1);
        mediator.piece_replication_.borrow_mut().insert(2, 1);
        mediator.piece_replication_.borrow_mut().insert(3, 1);
        mediator.client_wants_piece_.borrow_mut().insert(0);
        mediator.client_wants_piece_.borrow_mut().insert(1);
        let mut wishlist = Wishlist::new(&mediator);
        mediator.client_wants_piece_.borrow_mut().insert(2);
        mediator.client_wants_piece_.borrow_mut().insert(3);
        wishlist.on_files_wanted_changed(&mediator);
        return wishlist.next(&mediator, n_wanted, &mut PeerMgrWishlistTest::PeerHasAllPieces);
    };
    run_n(|| {
        let mut requested = tr_bitfield::new(400);
        let spans = spans_after_setup(400);
        for span in spans.iter() {
            let tr_block_span_t { begin, end } = *span;
            requested.set_span(begin as usize, end as usize, true);
        }
        EXPECT_EQ!(400, requested.count());
        EXPECT_NE!(0, requested.count__2(0, 100));
        EXPECT_NE!(0, requested.count__2(100, 200));
        EXPECT_NE!(0, requested.count__2(200, 300));
        EXPECT_NE!(0, requested.count__2(300, 400));
    });
});
TEST_F!(PeerMgrWishlistTest, setFileWantedUpdatesCandidateListAddHad, |_this| {
    let spans_after_setup = |n_wanted: usize| {
        let mediator = make_mediator();
        set_spans(&mediator, &[(0, 100), (100, 200), (200, 300), (300, 400)]);
        mediator.client_has_piece_.borrow_mut().insert(2);
        mediator.client_has_piece_.borrow_mut().insert(3);
        mediator.piece_replication_.borrow_mut().insert(0, 1);
        mediator.piece_replication_.borrow_mut().insert(1, 1);
        mediator.piece_replication_.borrow_mut().insert(2, 1);
        mediator.piece_replication_.borrow_mut().insert(3, 1);
        mediator.client_wants_piece_.borrow_mut().insert(0);
        mediator.client_wants_piece_.borrow_mut().insert(1);
        let mut wishlist = Wishlist::new(&mediator);
        mediator.client_wants_piece_.borrow_mut().insert(2);
        mediator.client_wants_piece_.borrow_mut().insert(3);
        wishlist.on_files_wanted_changed(&mediator);
        return wishlist.next(&mediator, n_wanted, &mut PeerMgrWishlistTest::PeerHasAllPieces);
    };
    run_n(|| {
        let mut requested = tr_bitfield::new(400);
        let spans = spans_after_setup(350);
        for span in spans.iter() {
            let tr_block_span_t { begin, end } = *span;
            requested.set_span(begin as usize, end as usize, true);
        }
        EXPECT_EQ!(200, requested.count());
        EXPECT_NE!(0, requested.count__2(0, 100));
        EXPECT_NE!(0, requested.count__2(100, 200));
        EXPECT_EQ!(0, requested.count__2(200, 300));
        EXPECT_EQ!(0, requested.count__2(300, 400));
    });
});
TEST_F!(PeerMgrWishlistTest, setFileWantedUpdatesCandidateListRemove, |_this| {
    let spans_after_setup = |n_wanted: usize| {
        let mediator = make_mediator();
        set_spans(&mediator, &[(0, 100), (100, 200), (200, 300), (300, 400)]);
        mediator.piece_replication_.borrow_mut().insert(0, 1);
        mediator.piece_replication_.borrow_mut().insert(1, 1);
        mediator.piece_replication_.borrow_mut().insert(2, 1);
        mediator.piece_replication_.borrow_mut().insert(3, 1);
        mediator.client_wants_piece_.borrow_mut().insert(0);
        mediator.client_wants_piece_.borrow_mut().insert(1);
        mediator.client_wants_piece_.borrow_mut().insert(2);
        mediator.client_wants_piece_.borrow_mut().insert(3);
        let mut wishlist = Wishlist::new(&mediator);
        mediator.client_wants_piece_.borrow_mut().remove(&2);
        mediator.client_wants_piece_.borrow_mut().remove(&3);
        wishlist.on_files_wanted_changed(&mediator);
        return wishlist.next(&mediator, n_wanted, &mut PeerMgrWishlistTest::PeerHasAllPieces);
    };
    run_n(|| {
        let mut requested = tr_bitfield::new(400);
        let spans = spans_after_setup(400);
        for span in spans.iter() {
            let tr_block_span_t { begin, end } = *span;
            requested.set_span(begin as usize, end as usize, true);
        }
        EXPECT_EQ!(200, requested.count());
        EXPECT_NE!(0, requested.count__2(0, 100));
        EXPECT_NE!(0, requested.count__2(100, 200));
        EXPECT_EQ!(0, requested.count__2(200, 300));
        EXPECT_EQ!(0, requested.count__2(300, 400));
    });
});

TEST_F!(PeerMgrWishlistTest, unalignedTorrent, |_this| {
    let spans_after_setup = |n_wanted: usize| {
        let mediator = make_mediator();
        set_spans(&mediator, &[(0, 34), (33, 67), (66, 100), (100, 134)]);
        mediator.piece_replication_.borrow_mut().insert(0, 1);
        mediator.piece_replication_.borrow_mut().insert(1, 1);
        mediator.piece_replication_.borrow_mut().insert(2, 1);
        mediator.piece_replication_.borrow_mut().insert(3, 1);
        mediator.client_wants_piece_.borrow_mut().insert(0);
        mediator.client_wants_piece_.borrow_mut().insert(1);
        mediator.client_wants_piece_.borrow_mut().insert(2);
        mediator.client_wants_piece_.borrow_mut().insert(3);
        let mut wishlist = Wishlist::new(&mediator);
        return wishlist.next(&mediator, n_wanted, &mut PeerMgrWishlistTest::PeerHasAllPieces);
    };
    run_n(|| {
        let mut requested = tr_bitfield::new(134);
        let spans = spans_after_setup(134);
        EXPECT_EQ!(spans.len(), 1);
        for span in spans.iter() {
            let tr_block_span_t { begin, end } = *span;
            requested.set_span(begin as usize, end as usize, true);
        }
        EXPECT_TRUE!(requested.has_all());
    });
});

TEST_F!(PeerMgrWishlistTest, unalignedTorrentPartiallyCompletedPiece, |_this| {
    let spans_after_setup = |n_wanted: usize| {
        let mediator = make_mediator();
        set_spans(&mediator, &[(0, 34), (33, 67), (66, 100), (100, 134)]);
        { let mut block: tr_block_index_t = 33; while block < 43 {
            mediator.client_has_block_.borrow_mut().insert(block);
            block = block.wrapping_add(1);
        } }
        { let mut block: tr_block_index_t = 57; while block < 67 {
            mediator.client_has_block_.borrow_mut().insert(block);
            block = block.wrapping_add(1);
        } }
        mediator.piece_replication_.borrow_mut().insert(0, 1);
        mediator.piece_replication_.borrow_mut().insert(1, 1);
        mediator.piece_replication_.borrow_mut().insert(2, 1);
        mediator.piece_replication_.borrow_mut().insert(3, 1);
        mediator.client_wants_piece_.borrow_mut().insert(0);
        mediator.client_wants_piece_.borrow_mut().insert(1);
        mediator.client_wants_piece_.borrow_mut().insert(2);
        mediator.client_wants_piece_.borrow_mut().insert(3);
        let mut wishlist = Wishlist::new(&mediator);
        return wishlist.next(&mediator, n_wanted, &mut PeerMgrWishlistTest::PeerHasAllPieces);
    };
    run_n(|| {
        let mut requested = tr_bitfield::new(134);
        let spans = spans_after_setup(134);
        EXPECT_EQ!(spans.len(), 3);
        for span in spans.iter() {
            let tr_block_span_t { begin, end } = *span;
            requested.set_span(begin as usize, end as usize, true);
        }
        EXPECT_EQ!(114, requested.count());
        EXPECT_EQ!(33, requested.count__2(0, 34));
        EXPECT_FALSE!(requested.test(33));
        EXPECT_EQ!(14, requested.count__2(34, 67));
        EXPECT_EQ!(14, requested.count__2(43, 57));
        EXPECT_EQ!(33, requested.count__2(67, 100));
        EXPECT_FALSE!(requested.test(66));
        EXPECT_EQ!(34, requested.count__2(100, 134));
    });
});

TEST_F!(PeerMgrWishlistTest, unalignedTorrentPartiallyCompleted, |_this| {
    let spans_after_setup = |n_wanted: usize| {
        let mediator = make_mediator();
        set_spans(&mediator, &[(0, 34), (33, 67), (66, 100), (100, 134)]);
        mediator.client_has_piece_.borrow_mut().insert(0);
        mediator.client_has_piece_.borrow_mut().insert(2);
        mediator.client_has_piece_.borrow_mut().insert(3);
        mediator.piece_replication_.borrow_mut().insert(0, 1);
        mediator.piece_replication_.borrow_mut().insert(1, 1);
        mediator.piece_replication_.borrow_mut().insert(2, 1);
        mediator.piece_replication_.borrow_mut().insert(3, 1);
        mediator.client_wants_piece_.borrow_mut().insert(0);
        mediator.client_wants_piece_.borrow_mut().insert(1);
        mediator.client_wants_piece_.borrow_mut().insert(2);
        mediator.client_wants_piece_.borrow_mut().insert(3);
        let mut wishlist = Wishlist::new(&mediator);
        return wishlist.next(&mediator, n_wanted, &mut PeerMgrWishlistTest::PeerHasAllPieces);
    };
    run_n(|| {
        let mut requested = tr_bitfield::new(134);
        let spans = spans_after_setup(134);
        EXPECT_EQ!(spans.len(), 1);
        for span in spans.iter() {
            let tr_block_span_t { begin, end } = *span;
            requested.set_span(begin as usize, end as usize, true);
        }
        EXPECT_EQ!(34, requested.count());
        EXPECT_EQ!(34, requested.count__2(33, 67));
    });
});

TEST_F!(PeerMgrWishlistTest, unalignedTorrentGotBadPiece, |_this| {
    let spans_after_setup = |n_wanted: usize| {
        let mediator = make_mediator();
        set_spans(&mediator, &[(0, 34), (33, 67), (66, 100), (100, 134)]);
        mediator.piece_replication_.borrow_mut().insert(0, 1);
        mediator.piece_replication_.borrow_mut().insert(1, 1);
        mediator.piece_replication_.borrow_mut().insert(2, 1);
        mediator.piece_replication_.borrow_mut().insert(3, 1);
        mediator.client_wants_piece_.borrow_mut().insert(0);
        mediator.client_wants_piece_.borrow_mut().insert(1);
        mediator.client_wants_piece_.borrow_mut().insert(2);
        mediator.client_wants_piece_.borrow_mut().insert(3);
        let mut wishlist = Wishlist::new(&mediator);
        wishlist.on_sent_request(tr_block_span_t { begin: 0, end: 134 });
        { let mut block: tr_block_index_t = mediator.block_span_.borrow()[&0].end.wrapping_sub(10); while block < mediator.block_span_.borrow()[&1].end.wrapping_add(10) {
            mediator.client_has_block_.borrow_mut().insert(block);
            wishlist.on_got_block(block);
            block = block.wrapping_add(1);
        } }
        { let tr_block_span_t { begin: mut block, end } = mediator.block_span_.borrow()[&1]; while block < end {
            mediator.client_has_block_.borrow_mut().remove(&block);
            block = block.wrapping_add(1);
        } }
        wishlist.on_got_bad_piece(&mediator, 1);
        return wishlist.next(&mediator, n_wanted, &mut PeerMgrWishlistTest::PeerHasAllPieces);
    };
    run_n(|| {
        let mut requested = tr_bitfield::new(134);
        let spans = spans_after_setup(134);
        EXPECT_EQ!(spans.len(), 1);
        for span in spans.iter() {
            let tr_block_span_t { begin, end } = *span;
            requested.set_span(begin as usize, end as usize, true);
        }
        EXPECT_EQ!(34, requested.count());
        EXPECT_EQ!(34, requested.count__2(33, 67));
    });
});

TEST_F!(PeerMgrWishlistTest, unalignedTorrentGotBadPieceSurroundingCompleted, |_this| {
    let spans_after_setup = |n_wanted: usize| {
        let mediator = make_mediator();
        set_spans(&mediator, &[(0, 34), (33, 67), (66, 100), (100, 134)]);
        mediator.piece_replication_.borrow_mut().insert(0, 1);
        mediator.piece_replication_.borrow_mut().insert(1, 1);
        mediator.piece_replication_.borrow_mut().insert(2, 1);
        mediator.piece_replication_.borrow_mut().insert(3, 1);
        mediator.client_wants_piece_.borrow_mut().insert(0);
        mediator.client_wants_piece_.borrow_mut().insert(1);
        mediator.client_wants_piece_.borrow_mut().insert(2);
        mediator.client_wants_piece_.borrow_mut().insert(3);
        let mut wishlist = Wishlist::new(&mediator);
        wishlist.on_sent_request(tr_block_span_t { begin: 0, end: 134 });
        { let mut block: tr_block_index_t = 0; while block < 120 {
            mediator.client_has_block_.borrow_mut().insert(block);
            wishlist.on_got_block(block);
            block = block.wrapping_add(1);
        } }
        mediator.client_has_piece_.borrow_mut().insert(0);
        wishlist.on_piece_completed(0);
        mediator.client_has_piece_.borrow_mut().insert(2);
        wishlist.on_piece_completed(2);
        { let tr_block_span_t { begin: mut block, end } = mediator.block_span_.borrow()[&1]; while block < end {
            mediator.client_has_block_.borrow_mut().remove(&block);
            block = block.wrapping_add(1);
        } }
        wishlist.on_got_bad_piece(&mediator, 1);
        return wishlist.next(&mediator, n_wanted, &mut PeerMgrWishlistTest::PeerHasAllPieces);
    };
    run_n(|| {
        let mut requested = tr_bitfield::new(134);
        let spans = spans_after_setup(134);
        EXPECT_EQ!(spans.len(), 1);
        for span in spans.iter() {
            let tr_block_span_t { begin, end } = *span;
            requested.set_span(begin as usize, end as usize, true);
        }
        EXPECT_EQ!(34, requested.count());
        EXPECT_EQ!(34, requested.count__2(33, 67));
    });
});

TEST_F!(PeerMgrWishlistTest, unalignedTorrentGot2ConsectutiveBadPieces, |_this| {
    let spans_after_setup = |n_wanted: usize| {
        let mediator = make_mediator();
        set_spans(&mediator, &[(0, 34), (33, 67), (66, 100), (100, 134)]);
        mediator.piece_replication_.borrow_mut().insert(0, 1);
        mediator.piece_replication_.borrow_mut().insert(1, 1);
        mediator.piece_replication_.borrow_mut().insert(2, 1);
        mediator.piece_replication_.borrow_mut().insert(3, 1);
        mediator.client_wants_piece_.borrow_mut().insert(0);
        mediator.client_wants_piece_.borrow_mut().insert(1);
        mediator.client_wants_piece_.borrow_mut().insert(2);
        mediator.client_wants_piece_.borrow_mut().insert(3);
        let mut wishlist = Wishlist::new(&mediator);
        wishlist.on_sent_request(tr_block_span_t { begin: 0, end: 134 });
        { let mut block: tr_block_index_t = 0; while block < 134 {
            mediator.client_has_block_.borrow_mut().insert(block);
            wishlist.on_got_block(block);
            block = block.wrapping_add(1);
        } }
        mediator.client_has_piece_.borrow_mut().insert(0);
        wishlist.on_piece_completed(0);
        mediator.client_has_piece_.borrow_mut().insert(3);
        wishlist.on_piece_completed(3);
        { let tr_block_span_t { begin: mut block, end } = mediator.block_span_.borrow()[&1]; while block < end {
            mediator.client_has_block_.borrow_mut().remove(&block);
            block = block.wrapping_add(1);
        } }
        wishlist.on_got_bad_piece(&mediator, 1);
        { let tr_block_span_t { begin: mut block, end } = mediator.block_span_.borrow()[&2]; while block < end {
            mediator.client_has_block_.borrow_mut().remove(&block);
            block = block.wrapping_add(1);
        } }
        wishlist.on_got_bad_piece(&mediator, 2);
        return wishlist.next(&mediator, n_wanted, &mut PeerMgrWishlistTest::PeerHasAllPieces);
    };
    run_n(|| {
        let mut requested = tr_bitfield::new(134);
        let spans = spans_after_setup(67);
        EXPECT_EQ!(spans.len(), 1);
        for span in spans.iter() {
            let tr_block_span_t { begin, end } = *span;
            requested.set_span(begin as usize, end as usize, true);
        }
        EXPECT_EQ!(67, requested.count());
        EXPECT_EQ!(67, requested.count__2(33, 100));
    });
});
TEST_F!(PeerMgrWishlistTest, unalignedTorrentPreviouslyCompletedPieceCorrupted, |_this| {
    let spans_after_setup = |n_wanted: usize| {
        let mediator = make_mediator();
        set_spans(&mediator, &[(0, 34), (33, 67), (66, 100), (100, 134)]);
        mediator.piece_replication_.borrow_mut().insert(0, 1);
        mediator.piece_replication_.borrow_mut().insert(1, 1);
        mediator.piece_replication_.borrow_mut().insert(2, 1);
        mediator.piece_replication_.borrow_mut().insert(3, 1);
        mediator.client_wants_piece_.borrow_mut().insert(0);
        mediator.client_wants_piece_.borrow_mut().insert(1);
        mediator.client_wants_piece_.borrow_mut().insert(2);
        mediator.client_wants_piece_.borrow_mut().insert(3);
        let mut wishlist = Wishlist::new(&mediator);
        wishlist.on_sent_request(tr_block_span_t { begin: 0, end: 134 });
        { let mut block: tr_block_index_t = 0; while block < 134 {
            mediator.client_has_block_.borrow_mut().insert(block);
            wishlist.on_got_block(block);
            block = block.wrapping_add(1);
        } }
        mediator.client_has_piece_.borrow_mut().insert(0);
        wishlist.on_piece_completed(0);
        mediator.client_has_piece_.borrow_mut().insert(3);
        wishlist.on_piece_completed(3);
        mediator.client_has_piece_.borrow_mut().insert(2);
        wishlist.on_piece_completed(2);
        { let tr_block_span_t { begin: mut block, end } = mediator.block_span_.borrow()[&1]; while block < end {
            mediator.client_has_block_.borrow_mut().remove(&block);
            block = block.wrapping_add(1);
        } }
        wishlist.on_got_bad_piece(&mediator, 1);
        mediator.client_has_block_.borrow_mut().insert(66);
        wishlist.on_got_block(66);
        { let tr_block_span_t { begin: mut block, end } = mediator.block_span_.borrow()[&2]; while block < end {
            mediator.client_has_block_.borrow_mut().remove(&block);
            block = block.wrapping_add(1);
        } }
        mediator.client_has_piece_.borrow_mut().remove(&2);
        wishlist.on_got_bad_piece(&mediator, 2);
        return wishlist.next(&mediator, n_wanted, &mut PeerMgrWishlistTest::PeerHasAllPieces);
    };
    run_n(|| {
        let mut requested = tr_bitfield::new(134);
        let spans = spans_after_setup(67);
        EXPECT_EQ!(spans.len(), 1);
        for span in spans.iter() {
            let tr_block_span_t { begin, end } = *span;
            requested.set_span(begin as usize, end as usize, true);
        }
        EXPECT_EQ!(67, requested.count());
        EXPECT_EQ!(67, requested.count__2(33, 100));
    });
});

TEST_F!(PeerMgrWishlistTest, unalignedTorrentPartiallyWanted, |_this| {
    let spans_after_setup = |n_wanted: usize| {
        let mediator = make_mediator();
        set_spans(&mediator, &[(0, 34), (33, 67), (66, 100), (100, 134)]);
        mediator.piece_replication_.borrow_mut().insert(0, 1);
        mediator.piece_replication_.borrow_mut().insert(1, 1);
        mediator.piece_replication_.borrow_mut().insert(2, 1);
        mediator.piece_replication_.borrow_mut().insert(3, 1);
        mediator.client_wants_piece_.borrow_mut().insert(0);
        mediator.client_wants_piece_.borrow_mut().insert(2);
        let mut wishlist = Wishlist::new(&mediator);
        return wishlist.next(&mediator, n_wanted, &mut PeerMgrWishlistTest::PeerHasAllPieces);
    };
    run_n(|| {
        let mut requested = tr_bitfield::new(134);
        let spans = spans_after_setup(134);
        EXPECT_EQ!(spans.len(), 2);
        for span in spans.iter() {
            let tr_block_span_t { begin, end } = *span;
            requested.set_span(begin as usize, end as usize, true);
        }
        EXPECT_EQ!(68, requested.count());
        EXPECT_EQ!(34, requested.count__2(0, 34));
        EXPECT_EQ!(34, requested.count__2(66, 100));
    });
});

TEST_F!(PeerMgrWishlistTest, unalignedTorrentDeselectedPiece, |_this| {
    let spans_after_setup = |n_wanted: usize| {
        let mediator = make_mediator();
        set_spans(&mediator, &[(0, 34), (33, 67), (66, 100), (100, 134)]);
        mediator.piece_replication_.borrow_mut().insert(0, 1);
        mediator.piece_replication_.borrow_mut().insert(1, 1);
        mediator.piece_replication_.borrow_mut().insert(2, 1);
        mediator.piece_replication_.borrow_mut().insert(3, 1);
        mediator.client_wants_piece_.borrow_mut().insert(0);
        mediator.client_wants_piece_.borrow_mut().insert(1);
        mediator.client_wants_piece_.borrow_mut().insert(2);
        mediator.client_wants_piece_.borrow_mut().insert(3);
        let mut wishlist = Wishlist::new(&mediator);
        const Deselected: tr_file_index_t = 1;
        mediator.client_wants_piece_.borrow_mut().remove(&(Deselected as tr_piece_index_t));
        wishlist.on_files_wanted_changed(&mediator);
        return wishlist.next(&mediator, n_wanted, &mut PeerMgrWishlistTest::PeerHasAllPieces);
    };
    run_n(|| {
        let mut requested = tr_bitfield::new(134);
        let spans = spans_after_setup(134);
        EXPECT_EQ!(spans.len(), 2);
        for span in spans.iter() {
            let tr_block_span_t { begin, end } = *span;
            requested.set_span(begin as usize, end as usize, true);
        }
        EXPECT_EQ!(102, requested.count());
        EXPECT_EQ!(34, requested.count__2(0, 34));
        EXPECT_EQ!(68, requested.count__2(66, 134));
    });
});

TEST_F!(PeerMgrWishlistTest, unalignedTorrentDeselected2ConsecutivePieces, |_this| {
    let spans_after_setup = |n_wanted: usize| {
        let mediator = make_mediator();
        set_spans(&mediator, &[(0, 34), (33, 67), (66, 100), (100, 134)]);
        mediator.piece_replication_.borrow_mut().insert(0, 1);
        mediator.piece_replication_.borrow_mut().insert(1, 1);
        mediator.piece_replication_.borrow_mut().insert(2, 1);
        mediator.piece_replication_.borrow_mut().insert(3, 1);
        mediator.client_wants_piece_.borrow_mut().insert(0);
        mediator.client_wants_piece_.borrow_mut().insert(1);
        mediator.client_wants_piece_.borrow_mut().insert(2);
        mediator.client_wants_piece_.borrow_mut().insert(3);
        let mut wishlist = Wishlist::new(&mediator);
        const Deselected: [tr_file_index_t; 2] = [1, 2];
        for idx in Deselected.iter() {
            mediator.client_wants_piece_.borrow_mut().remove(&(*idx as tr_piece_index_t));
        }
        wishlist.on_files_wanted_changed(&mediator);
        return wishlist.next(&mediator, n_wanted, &mut PeerMgrWishlistTest::PeerHasAllPieces);
    };
    run_n(|| {
        let mut requested = tr_bitfield::new(134);
        let spans = spans_after_setup(134);
        EXPECT_EQ!(spans.len(), 2);
        for span in spans.iter() {
            let tr_block_span_t { begin, end } = *span;
            requested.set_span(begin as usize, end as usize, true);
        }
        EXPECT_EQ!(68, requested.count());
        EXPECT_EQ!(34, requested.count__2(0, 34));
        EXPECT_EQ!(34, requested.count__2(100, 134));
    });
});

TEST_F!(PeerMgrWishlistTest, unalignedTorrentSelectedPiece, |_this| {
    let spans_after_setup = |n_wanted: usize| {
        let mediator = make_mediator();
        set_spans(&mediator, &[(0, 34), (33, 67), (66, 100), (100, 134)]);
        mediator.piece_replication_.borrow_mut().insert(0, 1);
        mediator.piece_replication_.borrow_mut().insert(1, 1);
        mediator.piece_replication_.borrow_mut().insert(2, 1);
        mediator.piece_replication_.borrow_mut().insert(3, 1);
        mediator.client_wants_piece_.borrow_mut().insert(0);
        mediator.client_wants_piece_.borrow_mut().insert(2);
        mediator.client_wants_piece_.borrow_mut().insert(3);
        let mut wishlist = Wishlist::new(&mediator);
        const Selected: tr_file_index_t = 1;
        mediator.client_wants_piece_.borrow_mut().insert(Selected as tr_piece_index_t);
        wishlist.on_files_wanted_changed(&mediator);
        return wishlist.next(&mediator, n_wanted, &mut PeerMgrWishlistTest::PeerHasAllPieces);
    };
    run_n(|| {
        let mut requested = tr_bitfield::new(134);
        let spans = spans_after_setup(134);
        EXPECT_EQ!(spans.len(), 1);
        for span in spans.iter() {
            let tr_block_span_t { begin, end } = *span;
            requested.set_span(begin as usize, end as usize, true);
        }
        EXPECT_TRUE!(requested.has_all());
    });
});

TEST_F!(PeerMgrWishlistTest, unalignedTorrentSelected2ConsecutivePieces, |_this| {
    let spans_after_setup = |n_wanted: usize| {
        let mediator = make_mediator();
        set_spans(&mediator, &[(0, 34), (33, 67), (66, 100), (100, 134)]);
        mediator.piece_replication_.borrow_mut().insert(0, 1);
        mediator.piece_replication_.borrow_mut().insert(1, 1);
        mediator.piece_replication_.borrow_mut().insert(2, 1);
        mediator.piece_replication_.borrow_mut().insert(3, 1);
        mediator.client_wants_piece_.borrow_mut().insert(0);
        mediator.client_wants_piece_.borrow_mut().insert(3);
        let mut wishlist = Wishlist::new(&mediator);
        const Selected: [tr_file_index_t; 2] = [1, 2];
        for idx in Selected.iter() {
            mediator.client_wants_piece_.borrow_mut().insert(*idx as tr_piece_index_t);
        }
        wishlist.on_files_wanted_changed(&mediator);
        return wishlist.next(&mediator, n_wanted, &mut PeerMgrWishlistTest::PeerHasAllPieces);
    };
    run_n(|| {
        let mut requested = tr_bitfield::new(134);
        let spans = spans_after_setup(134);
        EXPECT_EQ!(spans.len(), 1);
        for span in spans.iter() {
            let tr_block_span_t { begin, end } = *span;
            requested.set_span(begin as usize, end as usize, true);
        }
        EXPECT_TRUE!(requested.has_all());
    });
});

// [deviation: peer_mgr_wishlist_test.721] regression for an empty `unrequested` set (no upstream test)
TEST_F!(PeerMgrWishlistTest, requestOverFullyRequestedPieceDoesNotUnwrapEmptySet, |_this| {
    let mediator = make_mediator();
    set_spans(&mediator, &[(0, 10)]);
    mediator.piece_replication_.borrow_mut().insert(0, 1);
    mediator.client_wants_piece_.borrow_mut().insert(0);
    let mut wishlist = Wishlist::new(&mediator);
    wishlist.on_sent_request(tr_block_span_t { begin: 0, end: 10 });
    wishlist.on_sent_request(tr_block_span_t { begin: 0, end: 1 });
    let spans = wishlist.next(&mediator, 10, &mut PeerMgrWishlistTest::PeerHasAllPieces);
    EXPECT_TRUE!(spans.is_empty());
});


// A11 BUG-02: after peer_info_pulse prunes the connectable pool, known_peer_from_count must be recomputed from the
// pruned pool (it used to keep counting the erased entries). Lock order and the i8 availability clamp need no
// single-threaded test beyond this: the clamp needs 128 live peer objects.
TEST_F!(SessionTest, a11_bug02_known_peer_from_count_after_prune, |this| {
    use crate::peer_mgr::*;
    let tor = this.zeroTorrentInit(SessionTest__ZeroTorrentState::NoFiles);
    ASSERT_TRUE!(!tor.is_null());
    // SAFETY: tor is a live torrent of the fixture session; the swarm and manager are live while it is.
    unsafe {
        (*tor).set_peer_limit(5); // not done: max peer info count is 15
        let sources = [TR_PEER_FROM_PEX, TR_PEER_FROM_DHT, TR_PEER_FROM_TRACKER];
        for i in 0..45u8 {
            let addr = format!("8.8.{}.{}:51413", 1 + i / 15, 1 + i);
            let mut pex = tr_pex::new();
            pex.socket_address = crate::net::tr_socket_address::from_string(addr.as_bytes()).unwrap();
            let n = tr_peerMgrAddPex(tor, sources[(i % 3) as usize], std::slice::from_ref(&pex));
            ASSERT_EQ!(1usize, n);
        }
        let total = |s: &tr_swarm_stats| s.known_peer_from_count.iter().map(|&c| c as usize).sum::<usize>();
        EXPECT_EQ!(45usize, total(&tr_swarmGetStats((*tor).swarm_ptr())));
        tr_peerMgr::peer_info_pulse((*this.session_).peer_mgr_.ptr_);
        let after = tr_swarmGetStats((*tor).swarm_ptr());
        EXPECT_EQ!(15usize, total(&after));
        // pruning keeps entries of every source or none: no source may still count more than it holds
        for c in after.known_peer_from_count.iter() {
            EXPECT_TRUE!(*c <= 15);
        }
    }
    tr_torrentRemove(torr_mut(tor), false, None, std::ptr::null_mut());
});
