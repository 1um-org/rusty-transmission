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
//| // This file Copyright (C) 2021-2022 Mnemosyne LLC.
//| // It may be used under GPLv2 (SPDX: GPL-2.0-only), GPLv3 (SPDX: GPL-3.0-only),
//| // or any future license endorsed by Mnemosyne LLC.
//| // License text can be found in the licenses/ folder.
//|
//| #include <cstddef> // size_t
//| #include <map>
//| #include <memory>
//| #include <set>
//|
//| #define LIBTRANSMISSION_PEER_MODULE
//|
//| #include <libtransmission/transmission.h>
//|
//| #include <libtransmission/bitfield.h>
//| #include <libtransmission/crypto-utils.h>
//| #include <libtransmission/peer-mgr-wishlist.h>
//|
//| #include "test-fixtures.h"
//|
use super::test_fixtures::*;
use crate::bitfield::*;
use crate::crypto_utils::*;
use crate::peer_common::*;
use crate::peer_mgr_wishlist::*;
use crate::shim::gtest::*;
use crate::transmission::*;
use std::cell::{Cell, RefCell};
use std::collections::{BTreeMap, BTreeSet};

//| class PeerMgrWishlistTest : public ::libtransmission::test::TransmissionTest
//| {
//| protected:
//|     struct MockMediator final : public Wishlist::Mediator
//|     {
//|         mutable std::map<tr_block_index_t, uint8_t> active_request_count_;
//|         mutable std::map<tr_piece_index_t, tr_block_span_t> block_span_;
//|         mutable std::map<tr_piece_index_t, tr_priority_t> piece_priority_;
//|         mutable std::map<tr_piece_index_t, size_t> piece_replication_;
//|         mutable std::set<tr_block_index_t> client_has_block_;
//|         mutable std::set<tr_piece_index_t> client_has_piece_;
//|         mutable std::set<tr_piece_index_t> client_wants_piece_;
//|         bool is_sequential_download_ = false;
//|         tr_piece_index_t sequential_download_from_piece_ = 0;
//|
//|         PeerMgrWishlistTest& parent_;
//|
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

//|         explicit MockMediator(PeerMgrWishlistTest& parent)
//|             : parent_{ parent }
//|         {
//|         }
//|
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

//|         [[nodiscard]] bool client_has_block(tr_block_index_t block) const override
//|         {
//|             return client_has_block_.count(block) != 0;
//|         }
//|
//|         [[nodiscard]] bool client_has_piece(tr_piece_index_t piece) const override
//|         {
//|             return client_has_piece_.count(piece) != 0;
//|         }
//|
//|         [[nodiscard]] bool client_wants_piece(tr_piece_index_t piece) const override
//|         {
//|             return client_wants_piece_.count(piece) != 0;
//|         }
//|
//|         [[nodiscard]] bool is_sequential_download() const override
//|         {
//|             return is_sequential_download_;
//|         }
//|
//|         [[nodiscard]] tr_piece_index_t sequential_download_from_piece() const override
//|         {
//|             return sequential_download_from_piece_;
//|         }
//|
//|         [[nodiscard]] size_t count_piece_replication(tr_piece_index_t piece) const override
//|         {
//|             return piece_replication_[piece];
//|         }
//|
//|         [[nodiscard]] tr_block_span_t block_span(tr_piece_index_t piece) const override
//|         {
//|             return block_span_[piece];
//|         }
//|
//|         [[nodiscard]] tr_piece_index_t piece_count() const override
//|         {
//|             return std::size(block_span_);
//|         }
//|
//|         [[nodiscard]] tr_priority_t priority(tr_piece_index_t piece) const override
//|         {
//|             return piece_priority_[piece];
//|         }
//|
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

// (RW-14: the observe_* forwarders and the observable members below were deleted; the tests call the wishlist's on_* methods instead)
//|         [[nodiscard]] libtransmission::ObserverTag observe_files_wanted_changed(
//|             libtransmission::SimpleObservable<tr_torrent*, tr_file_index_t const*, tr_file_index_t, bool>::Observer observer)
//|             override
//|         {
//|             return parent_.files_wanted_changed_.observe(std::move(observer));
//|         }
//|
//|         [[nodiscard]] libtransmission::ObserverTag observe_peer_disconnect(
//|             libtransmission::SimpleObservable<tr_torrent*, tr_bitfield const&, tr_bitfield const&>::Observer observer) override
//|         {
//|             return parent_.peer_disconnect_.observe(std::move(observer));
//|         }
//|
//|         [[nodiscard]] libtransmission::ObserverTag observe_got_bad_piece(
//|             libtransmission::SimpleObservable<tr_torrent*, tr_piece_index_t>::Observer observer) override
//|         {
//|             return parent_.got_bad_piece_.observe(std::move(observer));
//|         }
//|
//|         [[nodiscard]] libtransmission::ObserverTag observe_got_bitfield(
//|             libtransmission::SimpleObservable<tr_torrent*, tr_bitfield const&>::Observer observer) override
//|         {
//|             return parent_.got_bitfield_.observe(std::move(observer));
//|         }
//|
//|         [[nodiscard]] libtransmission::ObserverTag observe_got_block(
//|             libtransmission::SimpleObservable<tr_torrent*, tr_block_index_t>::Observer observer) override
//|         {
//|             return parent_.got_block_.observe(std::move(observer));
//|         }
//|
//|         [[nodiscard]] libtransmission::ObserverTag observe_got_choke(
//|             libtransmission::SimpleObservable<tr_torrent*, tr_bitfield const&>::Observer observer) override
//|         {
//|             return parent_.got_choke_.observe(std::move(observer));
//|         }
//|
//|         [[nodiscard]] libtransmission::ObserverTag observe_got_have(
//|             libtransmission::SimpleObservable<tr_torrent*, tr_piece_index_t>::Observer observer) override
//|         {
//|             return parent_.got_have_.observe(std::move(observer));
//|         }
//|
//|         [[nodiscard]] libtransmission::ObserverTag observe_got_have_all(
//|             libtransmission::SimpleObservable<tr_torrent*>::Observer observer) override
//|         {
//|             return parent_.got_have_all_.observe(std::move(observer));
//|         }
//|
//|         [[nodiscard]] libtransmission::ObserverTag observe_got_reject(
//|             libtransmission::SimpleObservable<tr_torrent*, tr_peer*, tr_block_index_t>::Observer observer) override
//|         {
//|             return parent_.got_reject_.observe(std::move(observer));
//|         }
//|
//|         [[nodiscard]] libtransmission::ObserverTag observe_piece_completed(
//|             libtransmission::SimpleObservable<tr_torrent*, tr_piece_index_t>::Observer observer) override
//|         {
//|             return parent_.piece_completed_.observe(std::move(observer));
//|         }
//|
//|         [[nodiscard]] libtransmission::ObserverTag observe_priority_changed(
//|             libtransmission::SimpleObservable<tr_torrent*, tr_file_index_t const*, tr_file_index_t, tr_priority_t>::Observer
//|                 observer) override
//|         {
//|             return parent_.priority_changed_.observe(std::move(observer));
//|         }
//|
//|         [[nodiscard]] libtransmission::ObserverTag observe_sent_cancel(
//|             libtransmission::SimpleObservable<tr_torrent*, tr_peer*, tr_block_index_t>::Observer observer) override
//|         {
//|             return parent_.sent_cancel_.observe(std::move(observer));
//|         }
//|
//|         [[nodiscard]] libtransmission::ObserverTag observe_sent_request(
//|             libtransmission::SimpleObservable<tr_torrent*, tr_peer*, tr_block_span_t>::Observer observer) override
//|         {
//|             return parent_.sent_request_.observe(std::move(observer));
//|         }
//|
//|         [[nodiscard]] libtransmission::ObserverTag observe_sequential_download_changed(
//|             libtransmission::SimpleObservable<tr_torrent*, bool>::Observer observer) override
//|         {
//|             return parent_.sequential_download_changed_.observe(std::move(observer));
//|         }
//|
//|         [[nodiscard]] libtransmission::ObserverTag observe_sequential_download_from_piece_changed(
//|             libtransmission::SimpleObservable<tr_torrent*, tr_piece_index_t>::Observer observer) override
//|         {
//|             return parent_.sequential_download_from_piece_changed_.observe(std::move(observer));
//|         }
//|     };
//|
//|     libtransmission::SimpleObservable<tr_torrent*, tr_file_index_t const*, tr_file_index_t, bool> files_wanted_changed_;
//|     libtransmission::SimpleObservable<tr_torrent*, tr_bitfield const&, tr_bitfield const&> peer_disconnect_;
//|     libtransmission::SimpleObservable<tr_torrent*, tr_piece_index_t> got_bad_piece_;
//|     libtransmission::SimpleObservable<tr_torrent*, tr_bitfield const&> got_bitfield_;
//|     libtransmission::SimpleObservable<tr_torrent*, tr_block_index_t> got_block_;
//|     libtransmission::SimpleObservable<tr_torrent*, tr_bitfield const&> got_choke_;
//|     libtransmission::SimpleObservable<tr_torrent*, tr_piece_index_t> got_have_;
//|     libtransmission::SimpleObservable<tr_torrent*> got_have_all_;
//|     libtransmission::SimpleObservable<tr_torrent*, tr_peer*, tr_block_index_t> got_reject_;
//|     libtransmission::SimpleObservable<tr_torrent*, tr_peer*, tr_block_index_t> sent_cancel_;
//|     libtransmission::SimpleObservable<tr_torrent*, tr_peer*, tr_block_span_t> sent_request_;
//|     libtransmission::SimpleObservable<tr_torrent*, tr_piece_index_t> piece_completed_;
//|     libtransmission::SimpleObservable<tr_torrent*, tr_file_index_t const*, tr_file_index_t, tr_priority_t> priority_changed_;
//|     libtransmission::SimpleObservable<tr_torrent*, bool> sequential_download_changed_;
//|     libtransmission::SimpleObservable<tr_torrent*, tr_piece_index_t> sequential_download_from_piece_changed_;
//|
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
// [deviation: peer_mgr_wishlist_test.722]
#[cfg(miri)]
const NUM_RUNS: i32 = 3;
#[cfg(not(miri))]
const NUM_RUNS: i32 = 1000;

pub fn run_n(mut f: impl FnMut()) {
    for _ in 0..NUM_RUNS {
        f();
    }
}

//|     static auto constexpr PeerHasAllPieces = [](tr_piece_index_t)
//|     {
//|         return true;
//|     };
//| };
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

//|
//| TEST_F(PeerMgrWishlistTest, doesNotRequestPiecesThatAreNotWanted)
//| {
//|     auto mediator = MockMediator{ *this };
//|
//|     // setup: three pieces, all missing
//|     mediator.block_span_[0] = { 0, 100 };
//|     mediator.block_span_[1] = { 100, 200 };
//|     mediator.block_span_[2] = { 200, 250 };
//|
//|     // peer has all pieces
//|     mediator.piece_replication_[0] = 1;
//|     mediator.piece_replication_[1] = 1;
//|     mediator.piece_replication_[2] = 1;
//|
//|     // but we only want the first piece
//|     mediator.client_wants_piece_.insert(0);
//|
//|     // we should only get the first piece back
//|     auto const spans = Wishlist{ mediator }.next(1000, PeerHasAllPieces);
//|     ASSERT_EQ(1U, std::size(spans));
//|     EXPECT_EQ(mediator.block_span_[0].begin, spans[0].begin);
//|     EXPECT_EQ(mediator.block_span_[0].end, spans[0].end);
//| }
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
//|
//| TEST_F(PeerMgrWishlistTest, doesNotRequestPiecesThatClientHas)
//| {
//|     auto mediator = MockMediator{ *this };
//|
//|     // setup: three pieces
//|     mediator.block_span_[0] = { 0, 100 };
//|     mediator.block_span_[1] = { 100, 200 };
//|     mediator.block_span_[2] = { 200, 250 };
//|
//|     // we have pieces 0, 1
//|     mediator.client_has_piece_.insert(0);
//|     mediator.client_has_piece_.insert(1);
//|
//|     // peer has all pieces
//|     mediator.piece_replication_[0] = 1;
//|     mediator.piece_replication_[1] = 1;
//|     mediator.piece_replication_[2] = 1;
//|
//|     // we want all three pieces
//|     mediator.client_wants_piece_.insert(0);
//|     mediator.client_wants_piece_.insert(1);
//|     mediator.client_wants_piece_.insert(2);
//|
//|     // we should only get piece 2
//|     auto const spans = Wishlist{ mediator }.next(1000, PeerHasAllPieces);
//|     ASSERT_EQ(1U, std::size(spans));
//|     EXPECT_EQ(mediator.block_span_[2].begin, spans[0].begin);
//|     EXPECT_EQ(mediator.block_span_[2].end, spans[0].end);
//| }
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
//|
//| TEST_F(PeerMgrWishlistTest, onlyRequestBlocksThePeerHas)
//| {
//|     auto mediator = MockMediator{ *this };
//|
//|     // setup: three pieces, all missing
//|     mediator.block_span_[0] = { 0, 100 };
//|     mediator.block_span_[1] = { 100, 200 };
//|     mediator.block_span_[2] = { 200, 250 };
//|
//|     // peer has piece 1
//|     mediator.piece_replication_[0] = 0;
//|     mediator.piece_replication_[1] = 1;
//|     mediator.piece_replication_[2] = 0;
//|
//|     // and we want all three pieces
//|     mediator.client_wants_piece_.insert(0);
//|     mediator.client_wants_piece_.insert(1);
//|     mediator.client_wants_piece_.insert(2);
//|
//|     // but the peer only has the second piece, we don't want to
//|     // request blocks other than these
//|     static auto constexpr IsPieceOne = [](tr_piece_index_t p)
//|     {
//|         return p == 1U;
//|     };
//|
//|     // even if we ask wishlist for more blocks than what the peer has,
//|     // it should only return blocks [100..200)
//|     auto const spans = Wishlist{ mediator }.next(250, IsPieceOne);
//|     auto requested = tr_bitfield{ 250 };
//|     for (auto const& [begin, end] : spans)
//|     {
//|         requested.set_span(begin, end);
//|     }
//|     EXPECT_EQ(100U, requested.count());
//|     EXPECT_EQ(0U, requested.count(0, 100));
//|     EXPECT_EQ(100U, requested.count(100, 200));
//|     EXPECT_EQ(0U, requested.count(200, 250));
//| }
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
//|
//| TEST_F(PeerMgrWishlistTest, doesNotRequestSameBlockTwice)
//| {
//|     auto mediator = MockMediator{ *this };
//|
//|     // setup: three pieces, all missing
//|     mediator.block_span_[0] = { 0, 100 };
//|     mediator.block_span_[1] = { 100, 200 };
//|     mediator.block_span_[2] = { 200, 250 };
//|
//|     // peer has all pieces
//|     mediator.piece_replication_[0] = 1;
//|     mediator.piece_replication_[1] = 1;
//|     mediator.piece_replication_[2] = 1;
//|
//|     // and we want all three pieces
//|     mediator.client_wants_piece_.insert(0);
//|     mediator.client_wants_piece_.insert(1);
//|     mediator.client_wants_piece_.insert(2);
//|
//|     // allow the wishlist to build its cache
//|     auto wishlist = Wishlist{ mediator };
//|
//|     // but we've already requested blocks [0..10) from this peer,
//|     // so we don't want to send repeated requests
//|     sent_request_.emit(nullptr, nullptr, { 0, 10 });
//|
//|     // even if we ask wishlist for all the blocks,
//|     // it should omit blocks [0..10) from the return set
//|     auto const spans = wishlist.next(250, PeerHasAllPieces);
//|     auto requested = tr_bitfield{ 250 };
//|     for (auto const& [begin, end] : spans)
//|     {
//|         requested.set_span(begin, end);
//|     }
//|     EXPECT_EQ(240U, requested.count());
//|     EXPECT_EQ(0U, requested.count(0, 10));
//|     EXPECT_EQ(240U, requested.count(10, 250));
//| }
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
//|
//| TEST_F(PeerMgrWishlistTest, sequentialDownload)
//| {
//|     auto const get_spans = [this](size_t n_wanted)
//|     {
//|         auto mediator = MockMediator{ *this };
//|
//|         // setup: three pieces, all missing
//|         mediator.block_span_[0] = { 0, 100 };
//|         mediator.block_span_[1] = { 100, 200 };
//|         mediator.block_span_[2] = { 200, 250 };
//|
//|         // peer has all pieces
//|         mediator.piece_replication_[0] = 1;
//|         mediator.piece_replication_[1] = 1;
//|         mediator.piece_replication_[2] = 1;
//|
//|         // and we want all three pieces
//|         mediator.client_wants_piece_.insert(0);
//|         mediator.client_wants_piece_.insert(1);
//|         mediator.client_wants_piece_.insert(2);
//|
//|         // we enabled sequential download
//|         mediator.is_sequential_download_ = true;
//|
//|         return Wishlist{ mediator }.next(n_wanted, PeerHasAllPieces);
//|     };
//|
//|     // when we ask for blocks, apart from the last piece,
//|     // which will be returned first because it is smaller,
//|     // we should get pieces in order
//|     // NB: when all other things are equal in the wishlist, pieces are
//|     // picked at random so this test -could- pass even if there's a bug.
//|     // So test several times to shake out any randomness
//|     static auto constexpr NumRuns = 1000;
//|     for (int run = 0; run < NumRuns; ++run)
//|     {
//|         auto requested = tr_bitfield{ 250 };
//|         auto const spans = get_spans(100);
//|         for (auto const& [begin, end] : spans)
//|         {
//|             requested.set_span(begin, end);
//|         }
//|         EXPECT_EQ(100U, requested.count());
//|         EXPECT_EQ(50U, requested.count(0, 100));
//|         EXPECT_EQ(0U, requested.count(100, 200));
//|         EXPECT_EQ(50U, requested.count(200, 250));
//|     }
//|
//|     // Same premise as previous test, but ask for more blocks.
//|     for (int run = 0; run < NumRuns; ++run)
//|     {
//|         auto requested = tr_bitfield{ 250 };
//|         auto const spans = get_spans(200);
//|         for (auto const& [begin, end] : spans)
//|         {
//|             requested.set_span(begin, end);
//|         }
//|         EXPECT_EQ(200U, requested.count());
//|         EXPECT_EQ(100U, requested.count(0, 100));
//|         EXPECT_EQ(50U, requested.count(100, 200));
//|         EXPECT_EQ(50U, requested.count(200, 250));
//|     }
//| }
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
//|
//| TEST_F(PeerMgrWishlistTest, sequentialDownloadFromPiece)
//| {
//|     auto const get_spans = [this](size_t n_wanted)
//|     {
//|         auto mediator = MockMediator{ *this };
//|
//|         // setup: four pieces, all missing
//|         mediator.block_span_[0] = { 0, 100 };
//|         mediator.block_span_[1] = { 100, 200 };
//|         mediator.block_span_[2] = { 200, 300 };
//|         mediator.block_span_[3] = { 300, 400 };
//|
//|         // peer has all pieces
//|         mediator.piece_replication_[0] = 1;
//|         mediator.piece_replication_[1] = 1;
//|         mediator.piece_replication_[2] = 1;
//|         mediator.piece_replication_[3] = 1;
//|
//|         // and we want all pieces
//|         for (tr_piece_index_t i = 0; i < mediator.piece_count(); ++i)
//|         {
//|             mediator.client_wants_piece_.insert(i);
//|         }
//|
//|         // we enabled sequential download, from piece 2
//|         mediator.is_sequential_download_ = true;
//|         mediator.sequential_download_from_piece_ = 2;
//|
//|         return Wishlist{ mediator }.next(n_wanted, PeerHasAllPieces);
//|     };
//|
//|     // First and last piece come first in sequential download mode regardless
//|     // of "sequential download from piece", piece 2 comes next.
//|     // NB: when all other things are equal in the wishlist, pieces are
//|     // picked at random so this test -could- pass even if there's a bug.
//|     // So test several times to shake out any randomness
//|     static auto constexpr NumRuns = 1000;
//|
//|     for (int run = 0; run < NumRuns; ++run)
//|     {
//|         auto requested = tr_bitfield{ 400 };
//|         auto const spans = get_spans(300);
//|         for (auto const& [begin, end] : spans)
//|         {
//|             requested.set_span(begin, end);
//|         }
//|         EXPECT_EQ(300U, requested.count());
//|         EXPECT_EQ(100U, requested.count(0, 100));
//|         EXPECT_EQ(0U, requested.count(100, 200));
//|         // piece 2 should be downloaded before piece 1
//|         EXPECT_EQ(100U, requested.count(200, 300));
//|         EXPECT_EQ(100U, requested.count(300, 400));
//|     }
//| }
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
//|
//| TEST_F(PeerMgrWishlistTest, doesNotRequestTooManyBlocks)
//| {
//|     auto mediator = MockMediator{ *this };
//|
//|     // setup: three pieces, all missing
//|     mediator.block_span_[0] = { 0, 100 };
//|     mediator.block_span_[1] = { 100, 200 };
//|     mediator.block_span_[2] = { 200, 250 };
//|
//|     // peer has all pieces
//|     mediator.piece_replication_[0] = 1;
//|     mediator.piece_replication_[1] = 1;
//|     mediator.piece_replication_[2] = 1;
//|
//|     // and we want everything
//|     for (tr_piece_index_t i = 0; i < mediator.piece_count(); ++i)
//|     {
//|         mediator.client_wants_piece_.insert(i);
//|     }
//|
//|     // but we only ask for 10 blocks,
//|     // so that's how many we should get back
//|     static constexpr auto NumWanted = 10U;
//|     auto const spans = Wishlist{ mediator }.next(NumWanted, PeerHasAllPieces);
//|     auto n_got = size_t{};
//|     for (auto const& [begin, end] : spans)
//|     {
//|         n_got += end - begin;
//|     }
//|     EXPECT_EQ(NumWanted, n_got);
//| }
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

//|
//| TEST_F(PeerMgrWishlistTest, prefersHighPriorityPieces)
//| {
//|     auto const get_spans = [this](size_t n_wanted)
//|     {
//|         auto mediator = MockMediator{ *this };
//|
//|         // setup: three pieces, all missing
//|         mediator.block_span_[0] = { 0, 100 };
//|         mediator.block_span_[1] = { 100, 200 };
//|         mediator.block_span_[2] = { 200, 300 };
//|
//|         // peer has all pieces
//|         mediator.piece_replication_[0] = 1;
//|         mediator.piece_replication_[1] = 1;
//|         mediator.piece_replication_[2] = 1;
//|
//|         // and we want everything
//|         for (tr_piece_index_t i = 0; i < mediator.piece_count(); ++i)
//|         {
//|             mediator.client_wants_piece_.insert(i);
//|         }
//|
//|         // and the second piece is high priority
//|         mediator.piece_priority_[1] = TR_PRI_HIGH;
//|
//|         return Wishlist{ mediator }.next(n_wanted, PeerHasAllPieces);
//|     };
//|
//|     // wishlist should pick the high priority piece's blocks first.
//|     //
//|     // NB: when all other things are equal in the wishlist, pieces are
//|     // picked at random so this test -could- pass even if there's a bug.
//|     // So test several times to shake out any randomness
//|     static auto constexpr NumRuns = 1000;
//|     for (int run = 0; run < NumRuns; ++run)
//|     {
//|         auto const spans = get_spans(10);
//|         auto requested = tr_bitfield{ 300 };
//|         for (auto const& [begin, end] : spans)
//|         {
//|             requested.set_span(begin, end);
//|         }
//|         EXPECT_EQ(10U, requested.count());
//|         EXPECT_EQ(0U, requested.count(0, 100));
//|         EXPECT_EQ(10U, requested.count(100, 200));
//|         EXPECT_EQ(0U, requested.count(200, 300));
//|     }
//| }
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

//|
//| TEST_F(PeerMgrWishlistTest, prefersNearlyCompletePieces)
//| {
//|     auto const get_spans = [this](size_t n_wanted)
//|     {
//|         auto mediator = MockMediator{ *this };
//|
//|         // setup: three pieces, same size
//|         mediator.block_span_[0] = { 0, 100 };
//|         mediator.block_span_[1] = { 100, 200 };
//|         mediator.block_span_[2] = { 200, 300 };
//|
//|         // peer has all pieces
//|         mediator.piece_replication_[0] = 1;
//|         mediator.piece_replication_[1] = 1;
//|         mediator.piece_replication_[2] = 1;
//|
//|         // and we want everything
//|         for (tr_piece_index_t i = 0; i < mediator.piece_count(); ++i)
//|         {
//|             mediator.client_wants_piece_.insert(i);
//|         }
//|
//|         // but some pieces are closer to completion than others
//|         static auto constexpr MissingBlockCount = std::array{ 10U, 20U, 100U };
//|         static_assert(std::size(MissingBlockCount) == 3);
//|         for (tr_piece_index_t piece = 0; piece < 3; ++piece)
//|         {
//|             auto const& [begin, end] = mediator.block_span_[piece];
//|             auto const have_end = end - MissingBlockCount[piece];
//|
//|             for (tr_piece_index_t i = begin; i < have_end; ++i)
//|             {
//|                 mediator.client_has_block_.insert(i);
//|             }
//|         }
//|
//|         return Wishlist{ mediator }.next(n_wanted, PeerHasAllPieces);
//|     };
//|
//|     // wishlist prefers to get pieces completed ASAP, so it
//|     // should pick the ones with the fewest missing blocks first.
//|     // NB: when all other things are equal in the wishlist, pieces are
//|     // picked at random so this test -could- pass even if there's a bug.
//|     // So test several times to shake out any randomness
//|     static auto constexpr NumRuns = 1000;
//|     for (int run = 0; run < NumRuns; ++run)
//|     {
//|         auto const spans = get_spans(10);
//|         auto requested = tr_bitfield{ 300 };
//|         for (auto const& [begin, end] : spans)
//|         {
//|             requested.set_span(begin, end);
//|         }
//|         EXPECT_EQ(10U, requested.count());
//|         EXPECT_EQ(10U, requested.count(0, 100));
//|         EXPECT_EQ(0U, requested.count(100, 300));
//|     }
//|
//|     // Same premise as previous test, but ask for more blocks.
//|     // Since the second piece is also the second-closest to completion,
//|     // those blocks should be next in line.
//|     for (int run = 0; run < NumRuns; ++run)
//|     {
//|         auto const spans = get_spans(20);
//|         auto requested = tr_bitfield{ 300 };
//|         for (auto const& [begin, end] : spans)
//|         {
//|             requested.set_span(begin, end);
//|         }
//|         EXPECT_EQ(20U, requested.count());
//|         EXPECT_EQ(10U, requested.count(0, 100));
//|         EXPECT_EQ(10U, requested.count(100, 200));
//|         EXPECT_EQ(0U, requested.count(200, 300));
//|     }
//| }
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

//|
//| TEST_F(PeerMgrWishlistTest, prefersRarerPieces)
//| {
//|     auto const get_spans = [this](size_t n_wanted)
//|     {
//|         auto mediator = MockMediator{ *this };
//|
//|         // setup: three pieces, all missing
//|         mediator.block_span_[0] = { 0, 100 };
//|         mediator.block_span_[1] = { 100, 200 };
//|         mediator.block_span_[2] = { 200, 300 };
//|
//|         // and we want everything
//|         for (tr_piece_index_t i = 0; i < mediator.piece_count(); ++i)
//|         {
//|             mediator.client_wants_piece_.insert(i);
//|         }
//|
//|         // but some pieces are rarer than others
//|         mediator.piece_replication_[0] = 1;
//|         mediator.piece_replication_[1] = 3;
//|         mediator.piece_replication_[2] = 2;
//|
//|         return Wishlist{ mediator }.next(n_wanted, PeerHasAllPieces);
//|     };
//|
//|     // wishlist prefers to request rarer pieces, so it
//|     // should pick the ones with the smallest replication.
//|     // NB: when all other things are equal in the wishlist, pieces are
//|     // picked at random so this test -could- pass even if there's a bug.
//|     // So test several times to shake out any randomness
//|     static auto constexpr NumRuns = 1000;
//|     for (int run = 0; run < NumRuns; ++run)
//|     {
//|         auto const spans = get_spans(100);
//|         auto requested = tr_bitfield{ 300 };
//|         for (auto const& [begin, end] : spans)
//|         {
//|             requested.set_span(begin, end);
//|         }
//|         EXPECT_EQ(100U, requested.count());
//|         EXPECT_EQ(100U, requested.count(0, 100));
//|         EXPECT_EQ(0U, requested.count(100, 300));
//|     }
//|
//|     // Same premise as previous test, but ask for more blocks.
//|     // Since the third piece is the second-rarest, those blocks
//|     // should be next in line.
//|     for (int run = 0; run < NumRuns; ++run)
//|     {
//|         auto const spans = get_spans(150);
//|         auto requested = tr_bitfield{ 300 };
//|         for (auto const& [begin, end] : spans)
//|         {
//|             requested.set_span(begin, end);
//|         }
//|         EXPECT_EQ(150U, requested.count());
//|         EXPECT_EQ(100U, requested.count(0, 100));
//|         EXPECT_EQ(0U, requested.count(100, 200));
//|         EXPECT_EQ(50U, requested.count(200, 300));
//|     }
//| }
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

//|
//| TEST_F(PeerMgrWishlistTest, peerDisconnectDecrementsReplication)
//| {
//|     auto const get_spans = [this](size_t n_wanted)
//|     {
//|         auto mediator = MockMediator{ *this };
//|
//|         // setup: three pieces, all missing
//|         mediator.block_span_[0] = { 0, 100 };
//|         mediator.block_span_[1] = { 100, 200 };
//|         mediator.block_span_[2] = { 200, 300 };
//|
//|         // and we want everything
//|         for (tr_piece_index_t i = 0; i < mediator.piece_count(); ++i)
//|         {
//|             mediator.client_wants_piece_.insert(i);
//|         }
//|
//|         // all pieces had the same rarity
//|         mediator.piece_replication_[0] = 2;
//|         mediator.piece_replication_[1] = 2;
//|         mediator.piece_replication_[2] = 2;
//|
//|         // allow the wishlist to build its cache
//|         auto wishlist = Wishlist{ mediator };
//|
//|         // a peer that has only the first piece disconnected, now the
//|         // first piece should be the rarest piece according to the cache
//|         auto have = tr_bitfield{ 3 };
//|         have.set(0);
//|         peer_disconnect_.emit(nullptr, have, tr_bitfield{ 300 });
//|
//|         // this is what a real mediator should return at this point:
//|         // mediator.piece_replication_[0] = 1;
//|
//|         return wishlist.next(n_wanted, PeerHasAllPieces);
//|     };
//|
//|     // wishlist prefers to request rarer pieces, so it
//|     // should pick the ones with the smallest replication.
//|     // NB: when all other things are equal in the wishlist, pieces are
//|     // picked at random so this test -could- pass even if there's a bug.
//|     // So test several times to shake out any randomness
//|     static auto constexpr NumRuns = 1000;
//|     for (int run = 0; run < NumRuns; ++run)
//|     {
//|         auto const spans = get_spans(100);
//|         auto requested = tr_bitfield{ 300 };
//|         for (auto const& [begin, end] : spans)
//|         {
//|             requested.set_span(begin, end);
//|         }
//|         EXPECT_EQ(100U, requested.count());
//|         EXPECT_EQ(100U, requested.count(0, 100));
//|         EXPECT_EQ(0U, requested.count(100, 300));
//|     }
//|
//|     // Same premise as previous test, but ask for more blocks.
//|     // Since the second and third piece are the second-rarest,
//|     // those blocks should be next in line.
//|     for (int run = 0; run < NumRuns; ++run)
//|     {
//|         auto const spans = get_spans(150);
//|         auto requested = tr_bitfield{ 300 };
//|         for (auto const& [begin, end] : spans)
//|         {
//|             requested.set_span(begin, end);
//|         }
//|         EXPECT_EQ(150U, requested.count());
//|         EXPECT_EQ(100U, requested.count(0, 100));
//|         EXPECT_EQ(50U, requested.count(100, 300));
//|     }
//| }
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

//|
//| TEST_F(PeerMgrWishlistTest, gotBadPieceResetsPiece)
//| {
//|     auto const get_spans = [this](size_t n_wanted)
//|     {
//|         auto mediator = MockMediator{ *this };
//|
//|         // setup: three pieces, all missing
//|         mediator.block_span_[0] = { 0, 100 };
//|         mediator.block_span_[1] = { 100, 200 };
//|         mediator.block_span_[2] = { 200, 300 };
//|
//|         // and we want everything
//|         for (tr_piece_index_t i = 0; i < mediator.piece_count(); ++i)
//|         {
//|             mediator.client_wants_piece_.insert(i);
//|         }
//|
//|         // all pieces had the same rarity
//|         mediator.piece_replication_[0] = 2;
//|         mediator.piece_replication_[1] = 2;
//|         mediator.piece_replication_[2] = 2;
//|
//|         // allow the wishlist to build its cache
//|         auto wishlist = Wishlist{ mediator };
//|
//|         // we already requested 50 blocks each from every piece
//|         sent_request_.emit(nullptr, nullptr, { 0, 50 });
//|         sent_request_.emit(nullptr, nullptr, { 100, 150 });
//|         sent_request_.emit(nullptr, nullptr, { 200, 250 });
//|
//|         // we request the rest of a random piece
//|         auto const random_piece = tr_rand_int(3U);
//|         sent_request_.emit(nullptr, nullptr, { (random_piece * 100U) + 50U, (random_piece + 1U) * 100U });
//|
//|         // the random piece turns out to be corrupted, so all blocks should be missing again
//|         got_bad_piece_.emit(nullptr, random_piece);
//|
//|         return std::pair{ wishlist.next(n_wanted, PeerHasAllPieces), random_piece };
//|     };
//|
//|     // The wishlist should request the bad piece last, since it now became
//|     // the piece with the most unrequested blocks.
//|     // NB: when all other things are equal in the wishlist, pieces are
//|     // picked at random so this test -could- pass even if there's a bug.
//|     // So test several times to shake out any randomness
//|     static auto constexpr NumRuns = 1000;
//|     for (int run = 0; run < NumRuns; ++run)
//|     {
//|         auto const [spans, bad_piece] = get_spans(101);
//|         auto requested = tr_bitfield{ 300 };
//|         for (auto const& [begin, end] : spans)
//|         {
//|             requested.set_span(begin, end);
//|         }
//|         EXPECT_EQ(101U, requested.count());
//|         EXPECT_EQ(1U, requested.count(bad_piece * size_t{ 100U }, (bad_piece + 1U) * size_t{ 100U }));
//|     }
//| }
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

//|
//| TEST_F(PeerMgrWishlistTest, gotBitfieldIncrementsReplication)
//| {
//|     auto const get_spans = [this](size_t n_wanted)
//|     {
//|         auto mediator = MockMediator{ *this };
//|
//|         // setup: three pieces, all missing
//|         mediator.block_span_[0] = { 0, 100 };
//|         mediator.block_span_[1] = { 100, 200 };
//|         mediator.block_span_[2] = { 200, 300 };
//|
//|         // and we want everything
//|         for (tr_piece_index_t i = 0; i < mediator.piece_count(); ++i)
//|         {
//|             mediator.client_wants_piece_.insert(i);
//|         }
//|
//|         // all pieces had the same rarity
//|         mediator.piece_replication_[0] = 2;
//|         mediator.piece_replication_[1] = 2;
//|         mediator.piece_replication_[2] = 2;
//|
//|         // allow the wishlist to build its cache
//|         auto wishlist = Wishlist{ mediator };
//|
//|         // a peer with first 2 pieces connected and sent a bitfield, now the
//|         // third piece should be the rarest piece according to the cache
//|         auto have = tr_bitfield{ 3 };
//|         have.set_span(0, 2);
//|         got_bitfield_.emit(nullptr, have);
//|
//|         // this is what a real mediator should return at this point:
//|         // mediator.piece_replication_[0] = 3;
//|         // mediator.piece_replication_[1] = 3;
//|
//|         return wishlist.next(n_wanted, PeerHasAllPieces);
//|     };
//|
//|     // wishlist prefers to request rarer pieces, so it
//|     // should pick the ones with the smallest replication.
//|     // NB: when all other things are equal in the wishlist, pieces are
//|     // picked at random so this test -could- pass even if there's a bug.
//|     // So test several times to shake out any randomness
//|     static auto constexpr NumRuns = 1000;
//|     for (int run = 0; run < NumRuns; ++run)
//|     {
//|         auto const spans = get_spans(100);
//|         auto requested = tr_bitfield{ 300 };
//|         for (auto const& span : spans)
//|         {
//|             requested.set_span(span.begin, span.end);
//|         }
//|         EXPECT_EQ(100U, requested.count());
//|         EXPECT_EQ(0U, requested.count(0, 200));
//|         EXPECT_EQ(100U, requested.count(200, 300));
//|     }
//|
//|     // Same premise as previous test, but ask for more blocks.
//|     // Since the first and second piece are the second-rarest,
//|     // those blocks should be next in line.
//|     for (int run = 0; run < NumRuns; ++run)
//|     {
//|         auto const spans = get_spans(150);
//|         auto requested = tr_bitfield{ 300 };
//|         for (auto const& span : spans)
//|         {
//|             requested.set_span(span.begin, span.end);
//|         }
//|         EXPECT_EQ(150U, requested.count());
//|         EXPECT_EQ(50U, requested.count(0, 200));
//|         EXPECT_EQ(100U, requested.count(200, 300));
//|     }
//| }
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
//|
//| TEST_F(PeerMgrWishlistTest, sentRequestsResortsPiece)
//| {
//|     auto const get_spans = [this](size_t n_wanted)
//|     {
//|         auto mediator = MockMediator{ *this };
//|
//|         // setup: three pieces, all missing
//|         mediator.block_span_[0] = { 0, 100 };
//|         mediator.block_span_[1] = { 100, 200 };
//|         mediator.block_span_[2] = { 200, 300 };
//|
//|         // peer has all pieces
//|         mediator.piece_replication_[0] = 1;
//|         mediator.piece_replication_[1] = 1;
//|         mediator.piece_replication_[2] = 1;
//|
//|         // and we want everything
//|         for (tr_piece_index_t i = 0; i < mediator.piece_count(); ++i)
//|         {
//|             mediator.client_wants_piece_.insert(i);
//|         }
//|
//|         // allow the wishlist to build its cache
//|         auto wishlist = Wishlist{ mediator };
//|
//|         // we requested block 0 from someone, the wishlist should resort the
//|         // candidate list cache
//|         sent_request_.emit(nullptr, nullptr, { 0, 1 });
//|
//|         return wishlist.next(n_wanted, PeerHasAllPieces);
//|     };
//|
//|     // wishlist prefers to get pieces completed ASAP, so it
//|     // should pick the ones with the fewest unrequested blocks first.
//|     // NB: when all other things are equal in the wishlist, pieces are
//|     // picked at random so this test -could- pass even if there's a bug.
//|     // So test several times to shake out any randomness
//|     static auto constexpr NumRuns = 1000;
//|     for (int run = 0; run < NumRuns; ++run)
//|     {
//|         auto const spans = get_spans(100);
//|         auto requested = tr_bitfield{ 300 };
//|         for (auto const& [begin, end] : spans)
//|         {
//|             requested.set_span(begin, end);
//|         }
//|         EXPECT_EQ(100U, requested.count());
//|         EXPECT_EQ(99U, requested.count(0, 100));
//|         EXPECT_EQ(1U, requested.count(100, 300));
//|     }
//|
//|     // Same premise as previous test, but ask for more blocks.
//|     // Since the first and second piece are the second nearest
//|     // to completion, those blocks should be next in line.
//|     for (int run = 0; run < NumRuns; ++run)
//|     {
//|         auto const spans = get_spans(150);
//|         auto requested = tr_bitfield{ 300 };
//|         for (auto const& [begin, end] : spans)
//|         {
//|             requested.set_span(begin, end);
//|         }
//|         EXPECT_EQ(150U, requested.count());
//|         EXPECT_EQ(99U, requested.count(0, 100));
//|         EXPECT_EQ(51U, requested.count(100, 300));
//|     }
//| }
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

//|
//| TEST_F(PeerMgrWishlistTest, gotBlockResortsPiece)
//| {
//|     auto const get_spans = [this](size_t n_wanted)
//|     {
//|         auto mediator = MockMediator{ *this };
//|
//|         // setup: three pieces, all missing
//|         mediator.block_span_[0] = { 0, 100 };
//|         mediator.block_span_[1] = { 100, 200 };
//|         mediator.block_span_[2] = { 200, 300 };
//|
//|         // peer has all pieces
//|         mediator.piece_replication_[0] = 1;
//|         mediator.piece_replication_[1] = 1;
//|         mediator.piece_replication_[2] = 1;
//|
//|         // and we want everything
//|         for (tr_piece_index_t i = 0; i < mediator.piece_count(); ++i)
//|         {
//|             mediator.client_wants_piece_.insert(i);
//|         }
//|
//|         // allow the wishlist to build its cache
//|         auto wishlist = Wishlist{ mediator };
//|
//|         // we received block 0 from someone, the wishlist should resort the
//|         // candidate list cache
//|         got_block_.emit(nullptr, 0);
//|
//|         return wishlist.next(n_wanted, PeerHasAllPieces);
//|     };
//|
//|     // wishlist prefers to get pieces completed ASAP, so it
//|     // should pick the ones with the fewest unrequested blocks first.
//|     // NB: when all other things are equal in the wishlist, pieces are
//|     // picked at random so this test -could- pass even if there's a bug.
//|     // So test several times to shake out any randomness
//|     static auto constexpr NumRuns = 1000;
//|     for (int run = 0; run < NumRuns; ++run)
//|     {
//|         auto const spans = get_spans(100);
//|         auto requested = tr_bitfield{ 300 };
//|         for (auto const& [begin, end] : spans)
//|         {
//|             requested.set_span(begin, end);
//|         }
//|         EXPECT_EQ(100U, requested.count());
//|         EXPECT_EQ(99U, requested.count(0, 100));
//|         EXPECT_EQ(1U, requested.count(100, 300));
//|     }
//|
//|     // Same premise as previous test, but ask for more blocks.
//|     // Since the first and second piece are the second nearest
//|     // to completion, those blocks should be next in line.
//|     for (int run = 0; run < NumRuns; ++run)
//|     {
//|         auto const spans = get_spans(150);
//|         auto requested = tr_bitfield{ 300 };
//|         for (auto const& [begin, end] : spans)
//|         {
//|             requested.set_span(begin, end);
//|         }
//|         EXPECT_EQ(150U, requested.count());
//|         EXPECT_EQ(99U, requested.count(0, 100));
//|         EXPECT_EQ(51U, requested.count(100, 300));
//|     }
//| }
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

//|
//| TEST_F(PeerMgrWishlistTest, gotHaveIncrementsReplication)
//| {
//|     auto const get_spans = [this](size_t n_wanted)
//|     {
//|         auto mediator = MockMediator{ *this };
//|
//|         // setup: three pieces, all missing
//|         mediator.block_span_[0] = { 0, 100 };
//|         mediator.block_span_[1] = { 100, 200 };
//|         mediator.block_span_[2] = { 200, 300 };
//|
//|         // and we want everything
//|         for (tr_piece_index_t i = 0; i < mediator.piece_count(); ++i)
//|         {
//|             mediator.client_wants_piece_.insert(i);
//|         }
//|
//|         // all pieces had the same rarity
//|         mediator.piece_replication_[0] = 2;
//|         mediator.piece_replication_[1] = 2;
//|         mediator.piece_replication_[2] = 2;
//|
//|         // allow the wishlist to build its cache
//|         auto wishlist = Wishlist{ mediator };
//|
//|         // a peer sent a "Have" message for the first piece, now the
//|         // first piece should be the least rare piece according to the cache
//|         got_have_.emit(nullptr, 0);
//|
//|         // this is what a real mediator should return at this point:
//|         // mediator.piece_replication_[0] = 3;
//|
//|         return wishlist.next(n_wanted, PeerHasAllPieces);
//|     };
//|
//|     // wishlist prefers to request rarer pieces, so it
//|     // should pick the ones with the smallest replication.
//|     // NB: when all other things are equal in the wishlist, pieces are
//|     // picked at random so this test -could- pass even if there's a bug.
//|     // So test several times to shake out any randomness
//|     static auto constexpr NumRuns = 1000;
//|     for (int run = 0; run < NumRuns; ++run)
//|     {
//|         auto const spans = get_spans(200);
//|         auto requested = tr_bitfield{ 300 };
//|         for (auto const& [begin, end] : spans)
//|         {
//|             requested.set_span(begin, end);
//|         }
//|         EXPECT_EQ(200U, requested.count());
//|         EXPECT_EQ(0U, requested.count(0, 100));
//|         EXPECT_EQ(200U, requested.count(100, 300));
//|     }
//|
//|     // Same premise as previous test, but ask for more blocks.
//|     // Since the first and second piece are the second-rarest,
//|     // those blocks should be next in line.
//|     for (int run = 0; run < NumRuns; ++run)
//|     {
//|         auto const spans = get_spans(250);
//|         auto requested = tr_bitfield{ 300 };
//|         for (auto const& [begin, end] : spans)
//|         {
//|             requested.set_span(begin, end);
//|         }
//|         EXPECT_EQ(250U, requested.count());
//|         EXPECT_EQ(50U, requested.count(0, 100));
//|         EXPECT_EQ(200U, requested.count(100, 300));
//|     }
//| }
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

//|
//| TEST_F(PeerMgrWishlistTest, gotChokeResetsRequestedBlocks)
//| {
//|     auto const get_spans = [this](size_t n_wanted)
//|     {
//|         auto mediator = MockMediator{ *this };
//|
//|         // setup: three pieces, all missing
//|         mediator.block_span_[0] = { 0, 100 };
//|         mediator.block_span_[1] = { 100, 200 };
//|         mediator.block_span_[2] = { 200, 300 };
//|
//|         // peers has all pieces
//|         mediator.piece_replication_[0] = 2;
//|         mediator.piece_replication_[1] = 2;
//|         mediator.piece_replication_[2] = 2;
//|
//|         // and we want everything
//|         for (tr_piece_index_t i = 0; i < mediator.piece_count(); ++i)
//|         {
//|             mediator.client_wants_piece_.insert(i);
//|         }
//|
//|         // allow the wishlist to build its cache
//|         auto wishlist = Wishlist{ mediator };
//|
//|         // we have active requests to the first 250 blocks
//|         sent_request_.emit(nullptr, nullptr, { 0, 250 });
//|
//|         // a peer sent a "Choke" message, which cancels some active requests
//|         tr_bitfield requested{ 300 };
//|         requested.set_span(0, 10);
//|         got_choke_.emit(nullptr, requested);
//|
//|         return wishlist.next(n_wanted, PeerHasAllPieces);
//|     };
//|
//|     // wishlist only picks blocks with no active requests, which are
//|     // [0, 10) and [250, 300).
//|     // NB: when all other things are equal in the wishlist, pieces are
//|     // picked at random so this test -could- pass even if there's a bug.
//|     // So test several times to shake out any randomness
//|     static auto constexpr NumRuns = 1000;
//|     for (int run = 0; run < NumRuns; ++run)
//|     {
//|         auto const spans = get_spans(300);
//|         auto requested = tr_bitfield{ 300 };
//|         for (auto const& [begin, end] : spans)
//|         {
//|             requested.set_span(begin, end);
//|         }
//|         EXPECT_EQ(60U, requested.count());
//|         EXPECT_EQ(10U, requested.count(0, 10));
//|         EXPECT_EQ(0U, requested.count(10, 250));
//|         EXPECT_EQ(50U, requested.count(250, 300));
//|     }
//| }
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

//|
//| TEST_F(PeerMgrWishlistTest, gotHaveAllDoesNotAffectOrder)
//| {
//|     auto const get_spans = [this](size_t n_wanted)
//|     {
//|         auto mediator = MockMediator{ *this };
//|
//|         // setup: three pieces, all missing
//|         mediator.block_span_[0] = { 0, 100 };
//|         mediator.block_span_[1] = { 100, 200 };
//|         mediator.block_span_[2] = { 200, 300 };
//|
//|         // and we want everything
//|         for (tr_piece_index_t i = 0; i < mediator.piece_count(); ++i)
//|         {
//|             mediator.client_wants_piece_.insert(i);
//|         }
//|
//|         // all pieces have different rarity
//|         mediator.piece_replication_[0] = 1;
//|         mediator.piece_replication_[1] = 2;
//|         mediator.piece_replication_[2] = 3;
//|
//|         // allow the wishlist to build its cache
//|         auto wishlist = Wishlist{ mediator };
//|
//|         // a peer sent a "Have All" message, this should not affect the piece order
//|         got_have_all_.emit(nullptr);
//|
//|         // this is what a real mediator should return at this point:
//|         // mediator.piece_replication_[0] = 2;
//|         // mediator.piece_replication_[1] = 3;
//|         // mediator.piece_replication_[2] = 4;
//|
//|         return wishlist.next(n_wanted, PeerHasAllPieces);
//|     };
//|
//|     // wishlist prefers to request rarer pieces, so it
//|     // should pick the ones with the smallest replication.
//|     // NB: when all other things are equal in the wishlist, pieces are
//|     // picked at random so this test -could- pass even if there's a bug.
//|     // So test several times to shake out any randomness
//|     static auto constexpr NumRuns = 1000;
//|     for (int run = 0; run < NumRuns; ++run)
//|     {
//|         auto const spans = get_spans(150);
//|         auto requested = tr_bitfield{ 300 };
//|         for (auto const& [begin, end] : spans)
//|         {
//|             requested.set_span(begin, end);
//|         }
//|         EXPECT_EQ(150U, requested.count());
//|         EXPECT_EQ(100U, requested.count(0, 100));
//|         EXPECT_EQ(50U, requested.count(100, 200));
//|         EXPECT_EQ(0U, requested.count(200, 300));
//|     }
//|
//|     // Same premise as previous test, but ask for more blocks.
//|     for (int run = 0; run < NumRuns; ++run)
//|     {
//|         auto const spans = get_spans(250);
//|         auto requested = tr_bitfield{ 300 };
//|         for (auto const& [begin, end] : spans)
//|         {
//|             requested.set_span(begin, end);
//|         }
//|         EXPECT_EQ(250U, requested.count());
//|         EXPECT_EQ(200U, requested.count(0, 200));
//|         EXPECT_EQ(50U, requested.count(200, 300));
//|     }
//| }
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

//|
//| TEST_F(PeerMgrWishlistTest, gotRejectResetsBlock)
//| {
//|     auto const get_spans = [this](size_t n_wanted)
//|     {
//|         auto mediator = MockMediator{ *this };
//|
//|         // setup: three pieces, all missing
//|         mediator.block_span_[0] = { 0, 100 };
//|         mediator.block_span_[1] = { 100, 200 };
//|         mediator.block_span_[2] = { 200, 300 };
//|
//|         // peers has all pieces
//|         mediator.piece_replication_[0] = 2;
//|         mediator.piece_replication_[1] = 2;
//|         mediator.piece_replication_[2] = 2;
//|
//|         // and we want everything
//|         for (tr_piece_index_t i = 0; i < mediator.piece_count(); ++i)
//|         {
//|             mediator.client_wants_piece_.insert(i);
//|         }
//|
//|         // allow the wishlist to build its cache
//|         auto wishlist = Wishlist{ mediator };
//|
//|         // we have active requests to the first 250 blocks
//|         sent_request_.emit(nullptr, nullptr, { 0, 250 });
//|
//|         // a peer sent some "Reject" messages, which cancels active requests
//|         auto rejected_bitfield = tr_bitfield{ 300 };
//|         for (tr_block_index_t i = 0, n = tr_rand_int(250U); i <= n; ++i)
//|         {
//|             auto const block = tr_rand_int(250U);
//|             rejected_bitfield.set(block);
//|             got_reject_.emit(nullptr, nullptr, block);
//|         }
//|
//|         return std::pair{ wishlist.next(n_wanted, PeerHasAllPieces), std::move(rejected_bitfield) };
//|     };
//|
//|     // wishlist only picks blocks with no active requests, which are
//|     // [250, 300) and some other random blocks.
//|     // NB: when all other things are equal in the wishlist, pieces are
//|     // picked at random so this test -could- pass even if there's a bug.
//|     // So test several times to shake out any randomness
//|     static auto constexpr NumRuns = 1000;
//|     for (int run = 0; run < NumRuns; ++run)
//|     {
//|         auto const [spans, expected] = get_spans(300);
//|         auto requested = tr_bitfield{ 300 };
//|         for (auto const& [begin, end] : spans)
//|         {
//|             requested.set_span(begin, end);
//|         }
//|         EXPECT_EQ(50U + expected.count(), requested.count());
//|         EXPECT_EQ(50U, requested.count(250, 300));
//|         for (tr_block_index_t i = 0; i < 250; ++i)
//|         {
//|             EXPECT_EQ(expected.test(i), requested.test(i));
//|         }
//|     }
//| }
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

//|
//| TEST_F(PeerMgrWishlistTest, gotRejectResortsPiece)
//| {
//|     auto const get_spans = [this](size_t n_wanted)
//|     {
//|         auto mediator = MockMediator{ *this };
//|
//|         // setup: two pieces, all missing
//|         mediator.block_span_[0] = { 0, 100 };
//|         mediator.block_span_[1] = { 100, 200 };
//|
//|         // peers has all pieces
//|         mediator.piece_replication_[0] = 2;
//|         mediator.piece_replication_[1] = 2;
//|
//|         // and we want everything
//|         mediator.client_wants_piece_.insert(0);
//|         mediator.client_wants_piece_.insert(1);
//|
//|         // allow the wishlist to build its cache
//|         auto wishlist = Wishlist{ mediator };
//|
//|         // we have active requests to the first 50 blocks of each piece
//|         sent_request_.emit(nullptr, nullptr, { 0, 50 });
//|         sent_request_.emit(nullptr, nullptr, { 100, 150 });
//|
//|         // a peer sent a "Reject" messages, which cancels active requests
//|         auto const random_piece = tr_rand_int(2U);
//|         got_reject_.emit(nullptr, nullptr, mediator.block_span_[random_piece].begin);
//|
//|         return std::pair{ wishlist.next(n_wanted, PeerHasAllPieces), 1U - random_piece };
//|     };
//|
//|     // wishlist prioritises pieces that have fewer unrequested blocks.
//|     // NB: when all other things are equal in the wishlist, pieces are
//|     // picked at random so this test -could- pass even if there's a bug.
//|     // So test several times to shake out any randomness
//|     static auto constexpr NumRuns = 1000;
//|     for (int run = 0; run < NumRuns; ++run)
//|     {
//|         auto const [spans, expected_piece] = get_spans(1);
//|         auto requested = tr_bitfield{ 200 };
//|         for (auto const& [begin, end] : spans)
//|         {
//|             requested.set_span(begin, end);
//|         }
//|         EXPECT_EQ(1U, requested.count());
//|         EXPECT_TRUE(requested.test((expected_piece * 100U) + 50U));
//|     }
//| }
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
//|
//| TEST_F(PeerMgrWishlistTest, sentCancelResetsBlocks)
//| {
//|     auto const get_spans = [this](size_t n_wanted)
//|     {
//|         auto mediator = MockMediator{ *this };
//|
//|         // setup: three pieces, all missing
//|         mediator.block_span_[0] = { 0, 100 };
//|         mediator.block_span_[1] = { 100, 200 };
//|         mediator.block_span_[2] = { 200, 300 };
//|
//|         // peers has all pieces
//|         mediator.piece_replication_[0] = 2;
//|         mediator.piece_replication_[1] = 2;
//|         mediator.piece_replication_[2] = 2;
//|
//|         // and we want everything
//|         for (tr_piece_index_t i = 0; i < mediator.piece_count(); ++i)
//|         {
//|             mediator.client_wants_piece_.insert(i);
//|         }
//|
//|         // allow the wishlist to build its cache
//|         auto wishlist = Wishlist{ mediator };
//|
//|         // we have active requests to the first 250 blocks
//|         sent_request_.emit(nullptr, nullptr, { 0, 250 });
//|
//|         // we sent some "Cancel" messages
//|         auto cancelled_bitfield = tr_bitfield{ 300 };
//|         for (tr_block_index_t i = 0, n = tr_rand_int(250U); i <= n; ++i)
//|         {
//|             auto const block = tr_rand_int(250U);
//|             cancelled_bitfield.set(block);
//|             sent_cancel_.emit(nullptr, nullptr, block);
//|         }
//|
//|         return std::pair{ wishlist.next(n_wanted, PeerHasAllPieces), std::move(cancelled_bitfield) };
//|     };
//|
//|     // wishlist only picks blocks with no active requests, which are
//|     // [250, 300) and some other random blocks.
//|     // NB: when all other things are equal in the wishlist, pieces are
//|     // picked at random so this test -could- pass even if there's a bug.
//|     // So test several times to shake out any randomness
//|     static auto constexpr NumRuns = 1000;
//|     for (int run = 0; run < NumRuns; ++run)
//|     {
//|         auto const [spans, expected] = get_spans(300);
//|         auto requested = tr_bitfield{ 300 };
//|         for (auto const& [begin, end] : spans)
//|         {
//|             requested.set_span(begin, end);
//|         }
//|         EXPECT_EQ(50U + expected.count(), requested.count());
//|         EXPECT_EQ(50U, requested.count(250, 300));
//|         for (tr_block_index_t i = 0; i < 250; ++i)
//|         {
//|             EXPECT_EQ(expected.test(i), requested.test(i));
//|         }
//|     }
//| }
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
//|
//| TEST_F(PeerMgrWishlistTest, doesNotRequestBlockAfterBlockCompleted)
//| {
//|     auto const get_spans = [this](size_t n_wanted)
//|     {
//|         auto mediator = MockMediator{ *this };
//|
//|         // setup: three pieces, all missing
//|         mediator.block_span_[0] = { 0, 100 };
//|         mediator.block_span_[1] = { 100, 200 };
//|         mediator.block_span_[2] = { 200, 300 };
//|
//|         // peers has all pieces
//|         mediator.piece_replication_[0] = 2;
//|         mediator.piece_replication_[1] = 2;
//|         mediator.piece_replication_[2] = 2;
//|
//|         // and we want everything
//|         for (tr_piece_index_t i = 0; i < mediator.piece_count(); ++i)
//|         {
//|             mediator.client_wants_piece_.insert(i);
//|         }
//|
//|         // allow the wishlist to build its cache
//|         auto wishlist = Wishlist{ mediator };
//|
//|         // we sent "Request" messages
//|         sent_request_.emit(nullptr, nullptr, { 0, 120 });
//|
//|         return wishlist.next(n_wanted, PeerHasAllPieces);
//|     };
//|
//|     // wishlist only picks blocks with no active requests, which are
//|     // [0, 120).
//|     // NB: when all other things are equal in the wishlist, pieces are
//|     // picked at random so this test -could- pass even if there's a bug.
//|     // So test several times to shake out any randomness
//|     static auto constexpr NumRuns = 1000;
//|     for (int run = 0; run < NumRuns; ++run)
//|     {
//|         auto const spans = get_spans(300);
//|         auto requested = tr_bitfield{ 300 };
//|         for (auto const& [begin, end] : spans)
//|         {
//|             requested.set_span(begin, end);
//|         }
//|         EXPECT_EQ(180U, requested.count());
//|         EXPECT_EQ(0U, requested.count(0, 120));
//|         EXPECT_EQ(180U, requested.count(120, 300));
//|     }
//| }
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
//|
//| TEST_F(PeerMgrWishlistTest, doesNotRequestPieceAfterPieceCompleted)
//| {
//|     auto mediator = MockMediator{ *this };
//|
//|     // setup: three pieces, piece 0 is nearly complete
//|     mediator.block_span_[0] = { 0, 100 };
//|     mediator.block_span_[1] = { 100, 200 };
//|     mediator.block_span_[2] = { 200, 300 };
//|
//|     // peer has all pieces
//|     mediator.piece_replication_[0] = 1;
//|     mediator.piece_replication_[1] = 1;
//|     mediator.piece_replication_[2] = 1;
//|
//|     // and we want everything
//|     for (tr_piece_index_t i = 0; i < mediator.piece_count(); ++i)
//|     {
//|         mediator.client_wants_piece_.insert(i);
//|     }
//|
//|     // allow the wishlist to build its cache, it should have all 3 pieces
//|     // at this point
//|     auto wishlist = Wishlist{ mediator };
//|
//|     // we just completed piece 0
//|     sent_request_.emit(nullptr, nullptr, mediator.block_span_[0]);
//|     for (auto [block, end] = mediator.block_span_[0]; block < end; ++block)
//|     {
//|         mediator.client_has_block_.insert(block);
//|         got_block_.emit(nullptr, block);
//|     }
//|     mediator.client_has_piece_.insert(0);
//|     piece_completed_.emit(nullptr, 0);
//|
//|     // receiving a "piece_completed" signal removes the piece from the
//|     // wishlist's cache, its blocks should not be in the return set.
//|     auto const spans = wishlist.next(10, PeerHasAllPieces);
//|     auto requested = tr_bitfield{ 300 };
//|     for (auto const& [begin, end] : spans)
//|     {
//|         requested.set_span(begin, end);
//|     }
//|     EXPECT_EQ(10U, requested.count());
//|     EXPECT_EQ(0U, requested.count(0, 100));
//|     EXPECT_EQ(10U, requested.count(100, 300));
//| }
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
//|
//| TEST_F(PeerMgrWishlistTest, settingPriorityResortsCandidates)
//| {
//|     auto const get_spans = [this](size_t n_wanted)
//|     {
//|         auto mediator = MockMediator{ *this };
//|
//|         // setup: three pieces, all missing
//|         mediator.block_span_[0] = { 0, 100 };
//|         mediator.block_span_[1] = { 100, 200 };
//|         mediator.block_span_[2] = { 200, 300 };
//|
//|         // peer has all pieces
//|         mediator.piece_replication_[0] = 1;
//|         mediator.piece_replication_[1] = 1;
//|         mediator.piece_replication_[2] = 1;
//|
//|         // and we want everything
//|         for (tr_piece_index_t i = 0; i < mediator.piece_count(); ++i)
//|         {
//|             mediator.client_wants_piece_.insert(i);
//|         }
//|
//|         // allow the wishlist to build its cache
//|         auto wishlist = Wishlist{ mediator };
//|
//|         // a file priority changed, the cache should be rebuilt.
//|         // let's say the file was in piece 1
//|         mediator.piece_priority_[1] = TR_PRI_HIGH;
//|         priority_changed_.emit(nullptr, nullptr, 0U, TR_PRI_HIGH);
//|
//|         return wishlist.next(n_wanted, PeerHasAllPieces);
//|     };
//|
//|     // wishlist should pick the high priority piece's blocks first.
//|     //
//|     // NB: when all other things are equal in the wishlist, pieces are
//|     // picked at random so this test -could- pass even if there's a bug.
//|     // So test several times to shake out any randomness
//|     static auto constexpr NumRuns = 1000;
//|     for (int run = 0; run < NumRuns; ++run)
//|     {
//|         auto const spans = get_spans(10);
//|         auto requested = tr_bitfield{ 300 };
//|         for (auto const& [begin, end] : spans)
//|         {
//|             requested.set_span(begin, end);
//|         }
//|         EXPECT_EQ(10U, requested.count());
//|         EXPECT_EQ(0U, requested.count(0, 100));
//|         EXPECT_EQ(10U, requested.count(100, 200));
//|         EXPECT_EQ(0U, requested.count(200, 300));
//|     }
//| }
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
//|
//| TEST_F(PeerMgrWishlistTest, settingSequentialDownloadResortsCandidates)
//| {
//|     auto const get_spans = [this](size_t n_wanted)
//|     {
//|         auto mediator = MockMediator{ *this };
//|
//|         // setup: three pieces, all missing
//|         mediator.block_span_[0] = { 0, 100 };
//|         mediator.block_span_[1] = { 100, 200 };
//|         mediator.block_span_[2] = { 200, 300 };
//|
//|         // peer has all pieces
//|         mediator.piece_replication_[0] = 1;
//|         mediator.piece_replication_[1] = 1;
//|         mediator.piece_replication_[2] = 1;
//|
//|         // and we want everything
//|         for (tr_piece_index_t i = 0; i < mediator.piece_count(); ++i)
//|         {
//|             mediator.client_wants_piece_.insert(i);
//|         }
//|
//|         // allow the wishlist to build its cache
//|         auto wishlist = Wishlist{ mediator };
//|
//|         // the sequential download setting was changed,
//|         // the cache should be rebuilt
//|         mediator.is_sequential_download_ = true;
//|         sequential_download_changed_.emit(nullptr, true);
//|
//|         return wishlist.next(n_wanted, PeerHasAllPieces);
//|     };
//|
//|     // we should get pieces in sequential order when we ask for blocks,
//|     // except the last piece should follow immediately after the first piece
//|     // NB: when all other things are equal in the wishlist, pieces are
//|     // picked at random so this test -could- pass even if there's a bug.
//|     // So test several times to shake out any randomness
//|     static auto constexpr NumRuns = 1000;
//|     for (int run = 0; run < NumRuns; ++run)
//|     {
//|         auto requested = tr_bitfield{ 300 };
//|         auto spans = get_spans(150);
//|         for (auto const& [begin, end] : spans)
//|         {
//|             requested.set_span(begin, end);
//|         }
//|         EXPECT_EQ(150U, requested.count());
//|         EXPECT_EQ(100U, requested.count(0, 100));
//|         EXPECT_EQ(0U, requested.count(100, 200));
//|         EXPECT_EQ(50U, requested.count(200, 300));
//|     }
//|
//|     // Same premise as previous test, but ask for more blocks.
//|     for (int run = 0; run < NumRuns; ++run)
//|     {
//|         auto requested = tr_bitfield{ 300 };
//|         auto spans = get_spans(250);
//|         for (auto const& span : spans)
//|         {
//|             requested.set_span(span.begin, span.end);
//|         }
//|         EXPECT_EQ(250U, requested.count());
//|         EXPECT_EQ(100U, requested.count(0, 100));
//|         EXPECT_EQ(50U, requested.count(100, 200));
//|         EXPECT_EQ(100U, requested.count(200, 300));
//|     }
//| }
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
//|
//| TEST_F(PeerMgrWishlistTest, sequentialDownloadFromPieceResortsCandidates)
//| {
//|     auto const get_spans = [this](size_t n_wanted)
//|     {
//|         auto mediator = MockMediator{ *this };
//|
//|         // setup: four pieces, all missing
//|         mediator.block_span_[0] = { 0, 100 };
//|         mediator.block_span_[1] = { 100, 200 };
//|         mediator.block_span_[2] = { 200, 300 };
//|         mediator.block_span_[3] = { 300, 400 };
//|
//|         // peer has all pieces
//|         mediator.piece_replication_[0] = 1;
//|         mediator.piece_replication_[1] = 1;
//|         mediator.piece_replication_[2] = 1;
//|         mediator.piece_replication_[3] = 1;
//|
//|         // and we want all pieces
//|         for (tr_piece_index_t i = 0; i < mediator.piece_count(); ++i)
//|         {
//|             mediator.client_wants_piece_.insert(i);
//|         }
//|
//|         // allow the wishlist to build its cache
//|         auto wishlist = Wishlist{ mediator };
//|
//|         // we enabled sequential download, from piece 2
//|         mediator.is_sequential_download_ = true;
//|         sequential_download_changed_.emit(nullptr, true);
//|         mediator.sequential_download_from_piece_ = 2;
//|         sequential_download_from_piece_changed_.emit(nullptr, 2);
//|
//|         // the sequential download setting was changed,
//|         // the candidate list should be resorted
//|         return wishlist.next(n_wanted, PeerHasAllPieces);
//|     };
//|
//|     // First and last piece come first in sequential download mode regardless
//|     // of "sequential download from piece", piece 2 comes next.
//|     // NB: when all other things are equal in the wishlist, pieces are
//|     // picked at random so this test -could- pass even if there's a bug.
//|     // So test several times to shake out any randomness
//|     static auto constexpr NumRuns = 1000;
//|
//|     for (int run = 0; run < NumRuns; ++run)
//|     {
//|         auto requested = tr_bitfield{ 400 };
//|         auto const spans = get_spans(300);
//|         for (auto const& [begin, end] : spans)
//|         {
//|             requested.set_span(begin, end);
//|         }
//|         EXPECT_EQ(300U, requested.count());
//|         EXPECT_EQ(100U, requested.count(0, 100));
//|         EXPECT_EQ(0U, requested.count(100, 200));
//|         // piece 2 should be downloaded before piece 1
//|         EXPECT_EQ(100U, requested.count(200, 300));
//|         EXPECT_EQ(100U, requested.count(300, 400));
//|     }
//| }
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
//|
//| TEST_F(PeerMgrWishlistTest, setFileWantedUpdatesCandidateListAdd)
//| {
//|     auto const get_spans = [this](size_t n_wanted)
//|     {
//|         auto mediator = MockMediator{ *this };
//|
//|         // setup: four pieces, all missing
//|         mediator.block_span_[0] = { 0, 100 };
//|         mediator.block_span_[1] = { 100, 200 };
//|         mediator.block_span_[2] = { 200, 300 };
//|         mediator.block_span_[3] = { 300, 400 };
//|
//|         // peer has all pieces
//|         mediator.piece_replication_[0] = 1;
//|         mediator.piece_replication_[1] = 1;
//|         mediator.piece_replication_[2] = 1;
//|         mediator.piece_replication_[3] = 1;
//|
//|         // we initially only want the first 2 pieces
//|         mediator.client_wants_piece_.insert(0);
//|         mediator.client_wants_piece_.insert(1);
//|
//|         // allow the wishlist to build its cache
//|         auto wishlist = Wishlist{ mediator };
//|
//|         // now we want the file that consists of piece 2 and piece 3 also
//|         mediator.client_wants_piece_.insert(2);
//|         mediator.client_wants_piece_.insert(3);
//|         files_wanted_changed_.emit(nullptr, nullptr, 0, true);
//|
//|         // a candidate should be inserted into the wishlist for
//|         // piece 2 and piece 3
//|         return wishlist.next(n_wanted, PeerHasAllPieces);
//|     };
//|
//|     // We should request all 4 pieces here.
//|     // NB: when all other things are equal in the wishlist, pieces are
//|     // picked at random so this test -could- pass even if there's a bug.
//|     // So test several times to shake out any randomness
//|     static auto constexpr NumRuns = 1000;
//|     for (int run = 0; run < NumRuns; ++run)
//|     {
//|         auto requested = tr_bitfield{ 400 };
//|         auto const spans = get_spans(400);
//|         for (auto const& [begin, end] : spans)
//|         {
//|             requested.set_span(begin, end);
//|         }
//|         EXPECT_EQ(400U, requested.count());
//|         EXPECT_NE(0U, requested.count(0, 100));
//|         EXPECT_NE(0U, requested.count(100, 200));
//|         EXPECT_NE(0U, requested.count(200, 300));
//|         EXPECT_NE(0U, requested.count(300, 400));
//|     }
//| }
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
//|
//| TEST_F(PeerMgrWishlistTest, setFileWantedUpdatesCandidateListAddHad)
//| {
//|     auto const get_spans = [this](size_t n_wanted)
//|     {
//|         auto mediator = MockMediator{ *this };
//|
//|         // setup: four pieces
//|         mediator.block_span_[0] = { 0, 100 };
//|         mediator.block_span_[1] = { 100, 200 };
//|         mediator.block_span_[2] = { 200, 300 };
//|         mediator.block_span_[3] = { 300, 400 };
//|
//|         // we have pieces 2, 3
//|         mediator.client_has_piece_.insert(2);
//|         mediator.client_has_piece_.insert(3);
//|
//|         // peer has all pieces
//|         mediator.piece_replication_[0] = 1;
//|         mediator.piece_replication_[1] = 1;
//|         mediator.piece_replication_[2] = 1;
//|         mediator.piece_replication_[3] = 1;
//|
//|         // we initially wanted the first 2 pieces only
//|         mediator.client_wants_piece_.insert(0);
//|         mediator.client_wants_piece_.insert(1);
//|
//|         // allow the wishlist to build its cache
//|         auto wishlist = Wishlist{ mediator };
//|
//|         // now we want piece 2 and piece 3
//|         mediator.client_wants_piece_.insert(2);
//|         mediator.client_wants_piece_.insert(3);
//|         files_wanted_changed_.emit(nullptr, nullptr, 0, true);
//|
//|         // the candidate list should remain unchanged
//|         return wishlist.next(n_wanted, PeerHasAllPieces);
//|     };
//|
//|     // We should only request pieces 0, 1 here.
//|     // NB: when all other things are equal in the wishlist, pieces are
//|     // picked at random so this test -could- pass even if there's a bug.
//|     // So test several times to shake out any randomness
//|     static auto constexpr NumRuns = 1000;
//|     for (int run = 0; run < NumRuns; ++run)
//|     {
//|         auto requested = tr_bitfield{ 400 };
//|         auto const spans = get_spans(350);
//|         for (auto const& [begin, end] : spans)
//|         {
//|             requested.set_span(begin, end);
//|         }
//|         EXPECT_EQ(200U, requested.count());
//|         EXPECT_NE(0U, requested.count(0, 100));
//|         EXPECT_NE(0U, requested.count(100, 200));
//|         EXPECT_EQ(0U, requested.count(200, 300));
//|         EXPECT_EQ(0U, requested.count(300, 400));
//|     }
//| }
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
//|
//| TEST_F(PeerMgrWishlistTest, setFileWantedUpdatesCandidateListRemove)
//| {
//|     auto const get_spans = [this](size_t n_wanted)
//|     {
//|         auto mediator = MockMediator{ *this };
//|
//|         // setup: four pieces, all missing
//|         mediator.block_span_[0] = { 0, 100 };
//|         mediator.block_span_[1] = { 100, 200 };
//|         mediator.block_span_[2] = { 200, 300 };
//|         mediator.block_span_[3] = { 300, 400 };
//|
//|         // peer has all pieces
//|         mediator.piece_replication_[0] = 1;
//|         mediator.piece_replication_[1] = 1;
//|         mediator.piece_replication_[2] = 1;
//|         mediator.piece_replication_[3] = 1;
//|
//|         // we initially want all 4 pieces
//|         mediator.client_wants_piece_.insert(0);
//|         mediator.client_wants_piece_.insert(1);
//|         mediator.client_wants_piece_.insert(2);
//|         mediator.client_wants_piece_.insert(3);
//|
//|         // allow the wishlist to build its cache
//|         auto wishlist = Wishlist{ mediator };
//|
//|         // we no longer want the file that consists of piece 2 and piece 3
//|         mediator.client_wants_piece_.erase(2);
//|         mediator.client_wants_piece_.erase(3);
//|         files_wanted_changed_.emit(nullptr, nullptr, 0, true);
//|
//|         // the candidate objects for piece 2 and piece 3 should be removed
//|         return wishlist.next(n_wanted, PeerHasAllPieces);
//|     };
//|
//|     // We should request only the first 2 pieces here.
//|     // NB: when all other things are equal in the wishlist, pieces are
//|     // picked at random so this test -could- pass even if there's a bug.
//|     // So test several times to shake out any randomness
//|     static auto constexpr NumRuns = 1000;
//|     for (int run = 0; run < NumRuns; ++run)
//|     {
//|         auto requested = tr_bitfield{ 400 };
//|         auto const spans = get_spans(400);
//|         for (auto const& [begin, end] : spans)
//|         {
//|             requested.set_span(begin, end);
//|         }
//|         EXPECT_EQ(200U, requested.count());
//|         EXPECT_NE(0U, requested.count(0, 100));
//|         EXPECT_NE(0U, requested.count(100, 200));
//|         EXPECT_EQ(0U, requested.count(200, 300));
//|         EXPECT_EQ(0U, requested.count(300, 400));
//|     }
//| }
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

//|
//| TEST_F(PeerMgrWishlistTest, unalignedTorrent)
//| {
//|     auto const get_spans = [this](size_t n_wanted)
//|     {
//|         auto mediator = MockMediator{ *this };
//|
//|         // setup: 4 pieces, (100 / 3 * 16) KiB each, all missing
//|         // N.B. only the boundary of piece 2 and 3 is aligned
//|         mediator.block_span_[0] = { 0, 34 };
//|         mediator.block_span_[1] = { 33, 67 };
//|         mediator.block_span_[2] = { 66, 100 };
//|         mediator.block_span_[3] = { 100, 134 };
//|
//|         // peer has all pieces
//|         mediator.piece_replication_[0] = 1;
//|         mediator.piece_replication_[1] = 1;
//|         mediator.piece_replication_[2] = 1;
//|         mediator.piece_replication_[3] = 1;
//|
//|         // we want all 4 pieces
//|         mediator.client_wants_piece_.insert(0);
//|         mediator.client_wants_piece_.insert(1);
//|         mediator.client_wants_piece_.insert(2);
//|         mediator.client_wants_piece_.insert(3);
//|
//|         // allow the wishlist to build its cache
//|         auto wishlist = Wishlist{ mediator };
//|
//|         return wishlist.next(n_wanted, PeerHasAllPieces);
//|     };
//|
//|     // NB: when all other things are equal in the wishlist, pieces are
//|     // picked at random so this test -could- pass even if there's a bug.
//|     // So test several times to shake out any randomness
//|     static auto constexpr NumRuns = 1000;
//|     for (int run = 0; run < NumRuns; ++run)
//|     {
//|         auto requested = tr_bitfield{ 134 };
//|         auto const spans = get_spans(134);
//|
//|         // We should get 1 span, instead of
//|         // [0, 34), [33, 67), [66, 134)
//|         EXPECT_EQ(std::size(spans), 1);
//|
//|         // Since the spans might overlap if we didn't handle unaligned
//|         // torrents correctly, we might not get all 134 blocks if there
//|         // is a bug
//|         for (auto const& [begin, end] : spans)
//|         {
//|             requested.set_span(begin, end);
//|         }
//|         EXPECT_TRUE(requested.has_all());
//|     }
//| }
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

//|
//| TEST_F(PeerMgrWishlistTest, unalignedTorrentPartiallyCompletedPiece)
//| {
//|     auto const get_spans = [this](size_t n_wanted)
//|     {
//|         auto mediator = MockMediator{ *this };
//|
//|         // setup: 4 pieces, (100 / 3 * 16) KiB each
//|         // N.B. only the boundary of piece 2 and 3 is aligned
//|         mediator.block_span_[0] = { 0, 34 };
//|         mediator.block_span_[1] = { 33, 67 };
//|         mediator.block_span_[2] = { 66, 100 };
//|         mediator.block_span_[3] = { 100, 134 };
//|
//|         // We have the first and last 10 blocks of piece 1
//|         for (tr_block_index_t block = 33; block < 43; ++block)
//|         {
//|             mediator.client_has_block_.insert(block);
//|         }
//|         for (tr_block_index_t block = 57; block < 67; ++block)
//|         {
//|             mediator.client_has_block_.insert(block);
//|         }
//|
//|         // peer has all pieces
//|         mediator.piece_replication_[0] = 1;
//|         mediator.piece_replication_[1] = 1;
//|         mediator.piece_replication_[2] = 1;
//|         mediator.piece_replication_[3] = 1;
//|
//|         // we want all 4 pieces
//|         mediator.client_wants_piece_.insert(0);
//|         mediator.client_wants_piece_.insert(1);
//|         mediator.client_wants_piece_.insert(2);
//|         mediator.client_wants_piece_.insert(3);
//|
//|         // allow the wishlist to build its cache
//|         auto wishlist = Wishlist{ mediator };
//|
//|         return wishlist.next(n_wanted, PeerHasAllPieces);
//|     };
//|
//|     // NB: when all other things are equal in the wishlist, pieces are
//|     // picked at random so this test -could- pass even if there's a bug.
//|     // So test several times to shake out any randomness
//|     static auto constexpr NumRuns = 1000;
//|     for (int run = 0; run < NumRuns; ++run)
//|     {
//|         auto requested = tr_bitfield{ 134 };
//|         auto const spans = get_spans(134);
//|
//|         // We should get 3 spans
//|         // [0, 33), [43, 57), [67, 134)
//|         EXPECT_EQ(std::size(spans), 3);
//|
//|         // If we didn't handle the overlapping spans correctly, we might mistakenly
//|         // erase blocks from the unrequested set despite not needing to.
//|         for (auto const& [begin, end] : spans)
//|         {
//|             requested.set_span(begin, end);
//|         }
//|         EXPECT_EQ(114U, requested.count());
//|         EXPECT_EQ(33U, requested.count(0, 34));
//|         EXPECT_FALSE(requested.test(33));
//|         EXPECT_EQ(14U, requested.count(34, 67));
//|         EXPECT_EQ(14U, requested.count(43, 57));
//|         EXPECT_EQ(33U, requested.count(67, 100));
//|         EXPECT_FALSE(requested.test(66));
//|         EXPECT_EQ(34U, requested.count(100, 134));
//|     }
//| }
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

//|
//| TEST_F(PeerMgrWishlistTest, unalignedTorrentPartiallyCompleted)
//| {
//|     auto const get_spans = [this](size_t n_wanted)
//|     {
//|         auto mediator = MockMediator{ *this };
//|
//|         // setup: 4 pieces, (100 / 3 * 16) KiB each
//|         // N.B. only the boundary of piece 2 and 3 is aligned
//|         mediator.block_span_[0] = { 0, 34 };
//|         mediator.block_span_[1] = { 33, 67 };
//|         mediator.block_span_[2] = { 66, 100 };
//|         mediator.block_span_[3] = { 100, 134 };
//|
//|         // We have pieces 0, 2, 3
//|         mediator.client_has_piece_.insert(0);
//|         mediator.client_has_piece_.insert(2);
//|         mediator.client_has_piece_.insert(3);
//|
//|         // peer has all pieces
//|         mediator.piece_replication_[0] = 1;
//|         mediator.piece_replication_[1] = 1;
//|         mediator.piece_replication_[2] = 1;
//|         mediator.piece_replication_[3] = 1;
//|
//|         // we want all 4 pieces
//|         mediator.client_wants_piece_.insert(0);
//|         mediator.client_wants_piece_.insert(1);
//|         mediator.client_wants_piece_.insert(2);
//|         mediator.client_wants_piece_.insert(3);
//|
//|         // allow the wishlist to build its cache
//|         auto wishlist = Wishlist{ mediator };
//|
//|         return wishlist.next(n_wanted, PeerHasAllPieces);
//|     };
//|
//|     // NB: when all other things are equal in the wishlist, pieces are
//|     // picked at random so this test -could- pass even if there's a bug.
//|     // So test several times to shake out any randomness
//|     static auto constexpr NumRuns = 1000;
//|     for (int run = 0; run < NumRuns; ++run)
//|     {
//|         auto requested = tr_bitfield{ 134 };
//|         auto const spans = get_spans(134);
//|
//|         // We should get [33, 67), not any shrunken spans like [34, 67)
//|         EXPECT_EQ(std::size(spans), 1);
//|         for (auto const& [begin, end] : spans)
//|         {
//|             requested.set_span(begin, end);
//|         }
//|         EXPECT_EQ(34U, requested.count());
//|         EXPECT_EQ(34U, requested.count(33, 67));
//|     }
//| }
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

//|
//| TEST_F(PeerMgrWishlistTest, unalignedTorrentGotBadPiece)
//| {
//|     auto const get_spans = [this](size_t n_wanted)
//|     {
//|         auto mediator = MockMediator{ *this };
//|
//|         // setup: 4 pieces, (100 / 3 * 16) KiB each
//|         // N.B. only the boundary of piece 2 and 3 is aligned
//|         mediator.block_span_[0] = { 0, 34 };
//|         mediator.block_span_[1] = { 33, 67 };
//|         mediator.block_span_[2] = { 66, 100 };
//|         mediator.block_span_[3] = { 100, 134 };
//|
//|         // peer has all pieces
//|         mediator.piece_replication_[0] = 1;
//|         mediator.piece_replication_[1] = 1;
//|         mediator.piece_replication_[2] = 1;
//|         mediator.piece_replication_[3] = 1;
//|
//|         // we want all 4 pieces
//|         mediator.client_wants_piece_.insert(0);
//|         mediator.client_wants_piece_.insert(1);
//|         mediator.client_wants_piece_.insert(2);
//|         mediator.client_wants_piece_.insert(3);
//|
//|         // allow the wishlist to build its cache
//|         auto wishlist = Wishlist{ mediator };
//|
//|         // requested all blocks and "download" piece 1,
//|         // as well as parts of piece 0 and piece 2 that
//|         // is next to piece 1
//|         sent_request_.emit(nullptr, nullptr, { 0, 134 });
//|         for (auto block = mediator.block_span_[0].end - 10; block < mediator.block_span_[1].end + 10; ++block)
//|         {
//|             mediator.client_has_block_.insert(block);
//|             got_block_.emit(nullptr, block);
//|         }
//|
//|         // piece 1 turned out to be corrupt, needs to be re-downloaded
//|         for (auto [block, end] = mediator.block_span_[1]; block < end; ++block)
//|         {
//|             mediator.client_has_block_.erase(block);
//|         }
//|         got_bad_piece_.emit(nullptr, 1);
//|
//|         return wishlist.next(n_wanted, PeerHasAllPieces);
//|     };
//|
//|     // NB: when all other things are equal in the wishlist, pieces are
//|     // picked at random so this test -could- pass even if there's a bug.
//|     // So test several times to shake out any randomness
//|     static auto constexpr NumRuns = 1000;
//|     for (int run = 0; run < NumRuns; ++run)
//|     {
//|         auto requested = tr_bitfield{ 134 };
//|         auto const spans = get_spans(134);
//|
//|         // We should get [33, 67), not any shrunken spans like [34, 67)
//|         EXPECT_EQ(std::size(spans), 1);
//|         for (auto const& [begin, end] : spans)
//|         {
//|             requested.set_span(begin, end);
//|         }
//|         EXPECT_EQ(34U, requested.count());
//|         EXPECT_EQ(34U, requested.count(33, 67));
//|     }
//| }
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

//|
//| TEST_F(PeerMgrWishlistTest, unalignedTorrentGotBadPieceSurroundingCompleted)
//| {
//|     auto const get_spans = [this](size_t n_wanted)
//|     {
//|         auto mediator = MockMediator{ *this };
//|
//|         // setup: 4 pieces, (100 / 3 * 16) KiB each
//|         // N.B. only the boundary of piece 2 and 3 is aligned
//|         mediator.block_span_[0] = { 0, 34 };
//|         mediator.block_span_[1] = { 33, 67 };
//|         mediator.block_span_[2] = { 66, 100 };
//|         mediator.block_span_[3] = { 100, 134 };
//|
//|         // peer has all pieces
//|         mediator.piece_replication_[0] = 1;
//|         mediator.piece_replication_[1] = 1;
//|         mediator.piece_replication_[2] = 1;
//|         mediator.piece_replication_[3] = 1;
//|
//|         // we want all 4 pieces
//|         mediator.client_wants_piece_.insert(0);
//|         mediator.client_wants_piece_.insert(1);
//|         mediator.client_wants_piece_.insert(2);
//|         mediator.client_wants_piece_.insert(3);
//|
//|         // allow the wishlist to build its cache
//|         auto wishlist = Wishlist{ mediator };
//|
//|         // pieces 0, 2 completed normally, piece 3 has pending requests
//|         sent_request_.emit(nullptr, nullptr, { 0, 134 });
//|         for (tr_block_index_t block = 0; block < 120; ++block)
//|         {
//|             mediator.client_has_block_.insert(block);
//|             got_block_.emit(nullptr, block);
//|         }
//|         mediator.client_has_piece_.insert(0);
//|         piece_completed_.emit(nullptr, 0);
//|         mediator.client_has_piece_.insert(2);
//|         piece_completed_.emit(nullptr, 2);
//|
//|         // piece 1 turned out to be corrupt, needs to be re-downloaded
//|         for (auto [block, end] = mediator.block_span_[1]; block < end; ++block)
//|         {
//|             mediator.client_has_block_.erase(block);
//|         }
//|         got_bad_piece_.emit(nullptr, 1);
//|
//|         return wishlist.next(n_wanted, PeerHasAllPieces);
//|     };
//|
//|     // NB: when all other things are equal in the wishlist, pieces are
//|     // picked at random so this test -could- pass even if there's a bug.
//|     // So test several times to shake out any randomness
//|     static auto constexpr NumRuns = 1000;
//|     for (int run = 0; run < NumRuns; ++run)
//|     {
//|         auto requested = tr_bitfield{ 134 };
//|         auto const spans = get_spans(134);
//|
//|         // We should get [33, 67), not any shrunken spans like [34, 67)
//|         EXPECT_EQ(std::size(spans), 1);
//|         for (auto const& [begin, end] : spans)
//|         {
//|             requested.set_span(begin, end);
//|         }
//|         EXPECT_EQ(34U, requested.count());
//|         EXPECT_EQ(34U, requested.count(33, 67));
//|     }
//| }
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

//|
//| TEST_F(PeerMgrWishlistTest, unalignedTorrentGot2ConsectutiveBadPieces)
//| {
//|     auto const get_spans = [this](size_t n_wanted)
//|     {
//|         auto mediator = MockMediator{ *this };
//|
//|         // setup: 4 pieces, (100 / 3 * 16) KiB each
//|         // N.B. only the boundary of piece 2 and 3 is aligned
//|         mediator.block_span_[0] = { 0, 34 };
//|         mediator.block_span_[1] = { 33, 67 };
//|         mediator.block_span_[2] = { 66, 100 };
//|         mediator.block_span_[3] = { 100, 134 };
//|
//|         // peer has all pieces
//|         mediator.piece_replication_[0] = 1;
//|         mediator.piece_replication_[1] = 1;
//|         mediator.piece_replication_[2] = 1;
//|         mediator.piece_replication_[3] = 1;
//|
//|         // we want all 4 pieces
//|         mediator.client_wants_piece_.insert(0);
//|         mediator.client_wants_piece_.insert(1);
//|         mediator.client_wants_piece_.insert(2);
//|         mediator.client_wants_piece_.insert(3);
//|
//|         // allow the wishlist to build its cache
//|         auto wishlist = Wishlist{ mediator };
//|
//|         // pieces 0, 3 completed normally
//|         sent_request_.emit(nullptr, nullptr, { 0, 134 });
//|         for (tr_block_index_t block = 0; block < 134; ++block)
//|         {
//|             mediator.client_has_block_.insert(block);
//|             got_block_.emit(nullptr, block);
//|         }
//|         mediator.client_has_piece_.insert(0);
//|         piece_completed_.emit(nullptr, 0);
//|         mediator.client_has_piece_.insert(3);
//|         piece_completed_.emit(nullptr, 3);
//|
//|         // pieces 1, 2 turned out to be corrupt, need to be re-downloaded
//|         for (auto [block, end] = mediator.block_span_[1]; block < end; ++block)
//|         {
//|             mediator.client_has_block_.erase(block);
//|         }
//|         got_bad_piece_.emit(nullptr, 1);
//|         for (auto [block, end] = mediator.block_span_[2]; block < end; ++block)
//|         {
//|             mediator.client_has_block_.erase(block);
//|         }
//|         got_bad_piece_.emit(nullptr, 2);
//|
//|         return wishlist.next(n_wanted, PeerHasAllPieces);
//|     };
//|
//|     // NB: when all other things are equal in the wishlist, pieces are
//|     // picked at random so this test -could- pass even if there's a bug.
//|     // So test several times to shake out any randomness
//|     static auto constexpr NumRuns = 1000;
//|     for (int run = 0; run < NumRuns; ++run)
//|     {
//|         auto requested = tr_bitfield{ 134 };
//|         auto const spans = get_spans(67);
//|
//|         // We should get 1 span [33, 100),
//|         // not [33, 67), [66, 100)
//|         EXPECT_EQ(std::size(spans), 1);
//|
//|         // Since the spans might overlap if we didn't handle unaligned
//|         // torrents correctly, we might not get all 67 blocks if there
//|         // is a bug
//|         for (auto const& [begin, end] : spans)
//|         {
//|             requested.set_span(begin, end);
//|         }
//|         EXPECT_EQ(67U, requested.count());
//|         EXPECT_EQ(67U, requested.count(33, 100));
//|     }
//| }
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
//|
//| TEST_F(PeerMgrWishlistTest, unalignedTorrentPreviouslyCompletedPieceCorrupted)
//| {
//|     auto const get_spans = [this](size_t n_wanted)
//|     {
//|         auto mediator = MockMediator{ *this };
//|
//|         // setup: 4 pieces, (100 / 3 * 16) KiB each
//|         // N.B. only the boundary of piece 2 and 3 is aligned
//|         mediator.block_span_[0] = { 0, 34 };
//|         mediator.block_span_[1] = { 33, 67 };
//|         mediator.block_span_[2] = { 66, 100 };
//|         mediator.block_span_[3] = { 100, 134 };
//|
//|         // peer has all pieces
//|         mediator.piece_replication_[0] = 1;
//|         mediator.piece_replication_[1] = 1;
//|         mediator.piece_replication_[2] = 1;
//|         mediator.piece_replication_[3] = 1;
//|
//|         // we want all 4 pieces
//|         mediator.client_wants_piece_.insert(0);
//|         mediator.client_wants_piece_.insert(1);
//|         mediator.client_wants_piece_.insert(2);
//|         mediator.client_wants_piece_.insert(3);
//|
//|         // allow the wishlist to build its cache
//|         auto wishlist = Wishlist{ mediator };
//|
//|         // pieces 0, 2, 3 completed normally
//|         sent_request_.emit(nullptr, nullptr, { 0, 134 });
//|         for (tr_block_index_t block = 0; block < 134; ++block)
//|         {
//|             mediator.client_has_block_.insert(block);
//|             got_block_.emit(nullptr, block);
//|         }
//|         mediator.client_has_piece_.insert(0);
//|         piece_completed_.emit(nullptr, 0);
//|         mediator.client_has_piece_.insert(3);
//|         piece_completed_.emit(nullptr, 3);
//|         mediator.client_has_piece_.insert(2);
//|         piece_completed_.emit(nullptr, 2);
//|
//|         // piece 1 turned out to be corrupt, needs to be re-downloaded
//|         for (auto [block, end] = mediator.block_span_[1]; block < end; ++block)
//|         {
//|             mediator.client_has_block_.erase(block);
//|         }
//|         got_bad_piece_.emit(nullptr, 1);
//|
//|         // receive the boundary block 66
//|         mediator.client_has_block_.insert(66);
//|         got_block_.emit(nullptr, 66);
//|
//|         // piece 2 fails the re-check and needs to be re-downloaded
//|         for (auto [block, end] = mediator.block_span_[2]; block < end; ++block)
//|         {
//|             mediator.client_has_block_.erase(block);
//|         }
//|         mediator.client_has_piece_.erase(2);
//|         got_bad_piece_.emit(nullptr, 2);
//|
//|         return wishlist.next(n_wanted, PeerHasAllPieces);
//|     };
//|
//|     // NB: when all other things are equal in the wishlist, pieces are
//|     // picked at random so this test -could- pass even if there's a bug.
//|     // So test several times to shake out any randomness
//|     static auto constexpr NumRuns = 1000;
//|     for (int run = 0; run < NumRuns; ++run)
//|     {
//|         auto requested = tr_bitfield{ 134 };
//|         auto const spans = get_spans(67);
//|
//|         // We should get 1 span [33, 100),
//|         // not [33, 67), [66, 100), or any one of them
//|         EXPECT_EQ(std::size(spans), 1);
//|
//|         // Since the spans might overlap if we didn't handle unaligned
//|         // torrents correctly, we might not get all 67 blocks if there
//|         // is a bug
//|         for (auto const& [begin, end] : spans)
//|         {
//|             requested.set_span(begin, end);
//|         }
//|         EXPECT_EQ(67U, requested.count());
//|         EXPECT_EQ(67U, requested.count(33, 100));
//|     }
//| }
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

//|
//| TEST_F(PeerMgrWishlistTest, unalignedTorrentPartiallyWanted)
//| {
//|     auto const get_spans = [this](size_t n_wanted)
//|     {
//|         auto mediator = MockMediator{ *this };
//|
//|         // setup: 4 pieces, (100 / 3 * 16) KiB each, all missing
//|         // N.B. only the boundary of piece 2 and 3 is aligned
//|         mediator.block_span_[0] = { 0, 34 };
//|         mediator.block_span_[1] = { 33, 67 };
//|         mediator.block_span_[2] = { 66, 100 };
//|         mediator.block_span_[3] = { 100, 134 };
//|
//|         // peer has all pieces
//|         mediator.piece_replication_[0] = 1;
//|         mediator.piece_replication_[1] = 1;
//|         mediator.piece_replication_[2] = 1;
//|         mediator.piece_replication_[3] = 1;
//|
//|         // we want pieces 0, 2
//|         mediator.client_wants_piece_.insert(0);
//|         mediator.client_wants_piece_.insert(2);
//|
//|         // allow the wishlist to build its cache
//|         auto wishlist = Wishlist{ mediator };
//|
//|         return wishlist.next(n_wanted, PeerHasAllPieces);
//|     };
//|
//|     // NB: when all other things are equal in the wishlist, pieces are
//|     // picked at random so this test -could- pass even if there's a bug.
//|     // So test several times to shake out any randomness
//|     static auto constexpr NumRuns = 1000;
//|     for (int run = 0; run < NumRuns; ++run)
//|     {
//|         auto requested = tr_bitfield{ 134 };
//|         auto const spans = get_spans(134);
//|
//|         // We should get [0, 34), [66, 100)
//|         EXPECT_EQ(std::size(spans), 2);
//|
//|         // If we don't handle overlapping spans correctly, we might get
//|         // incorrectly shrunken spans and the download will never complete
//|         for (auto const& [begin, end] : spans)
//|         {
//|             requested.set_span(begin, end);
//|         }
//|         EXPECT_EQ(68, requested.count());
//|         EXPECT_EQ(34, requested.count(0, 34));
//|         EXPECT_EQ(34, requested.count(66, 100));
//|     }
//| }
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

//|
//| TEST_F(PeerMgrWishlistTest, unalignedTorrentDeselectedPiece)
//| {
//|     auto const get_spans = [this](size_t n_wanted)
//|     {
//|         auto mediator = MockMediator{ *this };
//|
//|         // setup: 4 pieces, (100 / 3 * 16) KiB each, all missing
//|         // N.B. only the boundary of piece 2 and 3 is aligned
//|         mediator.block_span_[0] = { 0, 34 };
//|         mediator.block_span_[1] = { 33, 67 };
//|         mediator.block_span_[2] = { 66, 100 };
//|         mediator.block_span_[3] = { 100, 134 };
//|
//|         // peer has all pieces
//|         mediator.piece_replication_[0] = 1;
//|         mediator.piece_replication_[1] = 1;
//|         mediator.piece_replication_[2] = 1;
//|         mediator.piece_replication_[3] = 1;
//|
//|         // we initially wanted all 4 pieces
//|         mediator.client_wants_piece_.insert(0);
//|         mediator.client_wants_piece_.insert(1);
//|         mediator.client_wants_piece_.insert(2);
//|         mediator.client_wants_piece_.insert(3);
//|
//|         // allow the wishlist to build its cache
//|         auto wishlist = Wishlist{ mediator };
//|
//|         // we don't want piece 1 anymore
//|         tr_file_index_t constexpr Deselected = 1;
//|         mediator.client_wants_piece_.erase(Deselected);
//|         files_wanted_changed_.emit(nullptr, &Deselected, 1, false);
//|
//|         return wishlist.next(n_wanted, PeerHasAllPieces);
//|     };
//|
//|     // NB: when all other things are equal in the wishlist, pieces are
//|     // picked at random so this test -could- pass even if there's a bug.
//|     // So test several times to shake out any randomness
//|     static auto constexpr NumRuns = 1000;
//|     for (int run = 0; run < NumRuns; ++run)
//|     {
//|         auto requested = tr_bitfield{ 134 };
//|         auto const spans = get_spans(134);
//|
//|         // We should get [0, 34), [66, 134)
//|         EXPECT_EQ(std::size(spans), 2);
//|
//|         // If we don't handle overlapping spans correctly, we might get
//|         // incorrectly shrunken spans and the download will never complete
//|         for (auto const& [begin, end] : spans)
//|         {
//|             requested.set_span(begin, end);
//|         }
//|         EXPECT_EQ(102, requested.count());
//|         EXPECT_EQ(34, requested.count(0, 34));
//|         EXPECT_EQ(68, requested.count(66, 134));
//|     }
//| }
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

//|
//| TEST_F(PeerMgrWishlistTest, unalignedTorrentDeselected2ConsecutivePieces)
//| {
//|     auto const get_spans = [this](size_t n_wanted)
//|     {
//|         auto mediator = MockMediator{ *this };
//|
//|         // setup: 4 pieces, (100 / 3 * 16) KiB each, all missing
//|         // N.B. only the boundary of piece 2 and 3 is aligned
//|         mediator.block_span_[0] = { 0, 34 };
//|         mediator.block_span_[1] = { 33, 67 };
//|         mediator.block_span_[2] = { 66, 100 };
//|         mediator.block_span_[3] = { 100, 134 };
//|
//|         // peer has all pieces
//|         mediator.piece_replication_[0] = 1;
//|         mediator.piece_replication_[1] = 1;
//|         mediator.piece_replication_[2] = 1;
//|         mediator.piece_replication_[3] = 1;
//|
//|         // we initially wanted all 4 pieces
//|         mediator.client_wants_piece_.insert(0);
//|         mediator.client_wants_piece_.insert(1);
//|         mediator.client_wants_piece_.insert(2);
//|         mediator.client_wants_piece_.insert(3);
//|
//|         // allow the wishlist to build its cache
//|         auto wishlist = Wishlist{ mediator };
//|
//|         // we don't want pieces 1, 2 anymore
//|         auto constexpr Deselected = std::array<tr_file_index_t, 2>{ 1, 2 };
//|         for (auto const idx : Deselected)
//|         {
//|             mediator.client_wants_piece_.erase(idx);
//|         }
//|         files_wanted_changed_.emit(nullptr, std::data(Deselected), std::size(Deselected), false);
//|
//|         return wishlist.next(n_wanted, PeerHasAllPieces);
//|     };
//|
//|     // NB: when all other things are equal in the wishlist, pieces are
//|     // picked at random so this test -could- pass even if there's a bug.
//|     // So test several times to shake out any randomness
//|     static auto constexpr NumRuns = 1000;
//|     for (int run = 0; run < NumRuns; ++run)
//|     {
//|         auto requested = tr_bitfield{ 134 };
//|         auto const spans = get_spans(134);
//|
//|         // We should get [0, 34), [100, 134)
//|         EXPECT_EQ(std::size(spans), 2);
//|
//|         // If we don't handle overlapping spans correctly, we might get
//|         // incorrectly shrunken spans and the download will never complete
//|         for (auto const& [begin, end] : spans)
//|         {
//|             requested.set_span(begin, end);
//|         }
//|         EXPECT_EQ(68, requested.count());
//|         EXPECT_EQ(34, requested.count(0, 34));
//|         EXPECT_EQ(34, requested.count(100, 134));
//|     }
//| }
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

//|
//| TEST_F(PeerMgrWishlistTest, unalignedTorrentSelectedPiece)
//| {
//|     auto const get_spans = [this](size_t n_wanted)
//|     {
//|         auto mediator = MockMediator{ *this };
//|
//|         // setup: 4 pieces, (100 / 3 * 16) KiB each, all missing
//|         // N.B. only the boundary of piece 2 and 3 is aligned
//|         mediator.block_span_[0] = { 0, 34 };
//|         mediator.block_span_[1] = { 33, 67 };
//|         mediator.block_span_[2] = { 66, 100 };
//|         mediator.block_span_[3] = { 100, 134 };
//|
//|         // peer has all pieces
//|         mediator.piece_replication_[0] = 1;
//|         mediator.piece_replication_[1] = 1;
//|         mediator.piece_replication_[2] = 1;
//|         mediator.piece_replication_[3] = 1;
//|
//|         // we initially wanted all pieces except piece 1
//|         mediator.client_wants_piece_.insert(0);
//|         mediator.client_wants_piece_.insert(2);
//|         mediator.client_wants_piece_.insert(3);
//|
//|         // allow the wishlist to build its cache
//|         auto wishlist = Wishlist{ mediator };
//|
//|         // we want piece 1 now
//|         tr_file_index_t constexpr Selected = 1;
//|         mediator.client_wants_piece_.insert(Selected);
//|         files_wanted_changed_.emit(nullptr, &Selected, 1, true);
//|
//|         return wishlist.next(n_wanted, PeerHasAllPieces);
//|     };
//|
//|     // NB: when all other things are equal in the wishlist, pieces are
//|     // picked at random so this test -could- pass even if there's a bug.
//|     // So test several times to shake out any randomness
//|     static auto constexpr NumRuns = 1000;
//|     for (int run = 0; run < NumRuns; ++run)
//|     {
//|         auto requested = tr_bitfield{ 134 };
//|         auto const spans = get_spans(134);
//|
//|         // We should get 1 span
//|         EXPECT_EQ(std::size(spans), 1);
//|
//|         // If we don't handle overlapping spans correctly, we might get
//|         // incorrectly shrunken spans and the download will never complete
//|         for (auto const& [begin, end] : spans)
//|         {
//|             requested.set_span(begin, end);
//|         }
//|         EXPECT_TRUE(requested.has_all());
//|     }
//| }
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

//|
//| TEST_F(PeerMgrWishlistTest, unalignedTorrentSelected2ConsecutivePieces)
//| {
//|     auto const get_spans = [this](size_t n_wanted)
//|     {
//|         auto mediator = MockMediator{ *this };
//|
//|         // setup: 4 pieces, (100 / 3 * 16) KiB each, all missing
//|         // N.B. only the boundary of piece 2 and 3 is aligned
//|         mediator.block_span_[0] = { 0, 34 };
//|         mediator.block_span_[1] = { 33, 67 };
//|         mediator.block_span_[2] = { 66, 100 };
//|         mediator.block_span_[3] = { 100, 134 };
//|
//|         // peer has all pieces
//|         mediator.piece_replication_[0] = 1;
//|         mediator.piece_replication_[1] = 1;
//|         mediator.piece_replication_[2] = 1;
//|         mediator.piece_replication_[3] = 1;
//|
//|         // we initially wanted pieces 0, 3
//|         mediator.client_wants_piece_.insert(0);
//|         mediator.client_wants_piece_.insert(3);
//|
//|         // allow the wishlist to build its cache
//|         auto wishlist = Wishlist{ mediator };
//|
//|         // we don't want pieces 1, 2 anymore
//|         auto constexpr Selected = std::array<tr_file_index_t, 2>{ 1, 2 };
//|         for (auto const idx : Selected)
//|         {
//|             mediator.client_wants_piece_.insert(idx);
//|         }
//|         files_wanted_changed_.emit(nullptr, std::data(Selected), std::size(Selected), true);
//|
//|         return wishlist.next(n_wanted, PeerHasAllPieces);
//|     };
//|
//|     // NB: when all other things are equal in the wishlist, pieces are
//|     // picked at random so this test -could- pass even if there's a bug.
//|     // So test several times to shake out any randomness
//|     static auto constexpr NumRuns = 1000;
//|     for (int run = 0; run < NumRuns; ++run)
//|     {
//|         auto requested = tr_bitfield{ 134 };
//|         auto const spans = get_spans(134);
//|
//|         // We should get 1 span
//|         EXPECT_EQ(std::size(spans), 1);
//|
//|         // If we don't handle overlapping spans correctly, we might get
//|         // incorrectly shrunken spans and the download will never complete
//|         for (auto const& [begin, end] : spans)
//|         {
//|             requested.set_span(begin, end);
//|         }
//|         EXPECT_TRUE(requested.has_all());
//|     }
//| }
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
            let n = tr_peerMgrAddPex(&*tor, sources[(i % 3) as usize], std::slice::from_ref(&pex));
            ASSERT_EQ!(1usize, n);
        }
        let total = |s: &tr_swarm_stats| s.known_peer_from_count.iter().map(|&c| c as usize).sum::<usize>();
        EXPECT_EQ!(45usize, total(&tr_swarmGetStats(&*(*tor).swarm_ptr())));
        (*(*this.session_).peer_mgr_.ptr_).pulse_peer_info();
        let after = tr_swarmGetStats(&*(*tor).swarm_ptr());
        EXPECT_EQ!(15usize, total(&after));
        // pruning keeps entries of every source or none: no source may still count more than it holds
        for c in after.known_peer_from_count.iter() {
            EXPECT_TRUE!(*c <= 15);
        }
    }
    // SAFETY: tor is a live torrent of the test with no reference to it live across the call (the fn's contract)
    unsafe { tr_torrentRemove(tor, false, None, std::ptr::null_mut()) };
});
