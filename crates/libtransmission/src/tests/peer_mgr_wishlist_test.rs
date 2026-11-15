use crate::*;
//@ upstream: tests/libtransmission/peer-mgr-wishlist-test.cc
//| // This file Copyright (C) 2021-2022 Mnemosyne LLC.
//| // It may be used under GPLv2 (SPDX: GPL-2.0-only), GPLv3 (SPDX: GPL-3.0-only),
//| // or any future license endorsed by Mnemosyne LLC.
//| // License text can be found in the licenses/ folder.
//|
//| #include <cstddef> // size_t
// [no-equivalent: #include of C/C++ standard library]
//| #include <map>
// [no-equivalent: #include of C++ standard library]
//| #include <memory>
// [no-equivalent: #include of C++ standard library]
//| #include <set>
// [no-equivalent: #include of C++ standard library]
//|
//| #define LIBTRANSMISSION_PEER_MODULE
// [no-equivalent: preprocessor directive]
//|
//| #include <libtransmission/transmission.h>
use crate::transmission::*;
//|
//| #include <libtransmission/bitfield.h>
use crate::bitfield::*;
//| #include <libtransmission/crypto-utils.h>
use crate::crypto_utils::*;
//| #include <libtransmission/peer-mgr-wishlist.h>
use crate::peer_mgr_wishlist::*;
//|
//| #include "test-fixtures.h"
use super::test_fixtures::*;
use crate::shim::gtest::*;
// [deviation: peer_mgr_wishlist_test.702]
use crate::observable::*;
use crate::torrent::*;
use crate::peer_common::*;
use std::cell::{Cell, RefCell};
use std::collections::{BTreeMap, BTreeSet};
use std::ptr::{null, null_mut};
//|
//| class PeerMgrWishlistTest : public ::libtransmission::test::TransmissionTest
//| {
//| protected:
// [no-equivalent: access specifier]
//|     struct MockMediator final : public Wishlist::Mediator
//|     {
//|         mutable std::map<tr_block_index_t, uint8_t> active_request_count_;
// [no-equivalent: field; see struct PeerMgrWishlistTest__MockMediator below]
//|         mutable std::map<tr_piece_index_t, tr_block_span_t> block_span_;
// [no-equivalent: field; see struct PeerMgrWishlistTest__MockMediator below]
//|         mutable std::map<tr_piece_index_t, tr_priority_t> piece_priority_;
// [no-equivalent: field; see struct PeerMgrWishlistTest__MockMediator below]
//|         mutable std::map<tr_piece_index_t, size_t> piece_replication_;
// [no-equivalent: field; see struct PeerMgrWishlistTest__MockMediator below]
//|         mutable std::set<tr_block_index_t> client_has_block_;
// [no-equivalent: field; see struct PeerMgrWishlistTest__MockMediator below]
//|         mutable std::set<tr_piece_index_t> client_has_piece_;
// [no-equivalent: field; see struct PeerMgrWishlistTest__MockMediator below]
//|         mutable std::set<tr_piece_index_t> client_wants_piece_;
// [no-equivalent: field; see struct PeerMgrWishlistTest__MockMediator below]
//|         bool is_sequential_download_ = false;
// [no-equivalent: field; see struct PeerMgrWishlistTest__MockMediator below]
//|         tr_piece_index_t sequential_download_from_piece_ = 0;
// [no-equivalent: field; see struct PeerMgrWishlistTest__MockMediator below]
//|
//|         PeerMgrWishlistTest& parent_;
// [no-equivalent: field; see struct PeerMgrWishlistTest__MockMediator below]
//|
//|         explicit MockMediator(PeerMgrWishlistTest& parent)
//|             : parent_{ parent }
//|         {
impl PeerMgrWishlistTest__MockMediator {
    pub fn new(parent: &mut PeerMgrWishlistTest) -> Self {
        let mut this = Self {
            active_request_count_: RefCell::new(BTreeMap::new()),
            block_span_: RefCell::new(BTreeMap::new()),
            piece_priority_: RefCell::new(BTreeMap::new()),
            piece_replication_: RefCell::new(BTreeMap::new()),
            client_has_block_: RefCell::new(BTreeSet::new()),
            client_has_piece_: RefCell::new(BTreeSet::new()),
            client_wants_piece_: RefCell::new(BTreeSet::new()),
            is_sequential_download_: Cell::new(false),
            sequential_download_from_piece_: Cell::new(0),
            parent_: parent as *mut PeerMgrWishlistTest,
        };
//|         }
        this
    }
}
//|
//|         [[nodiscard]] bool client_has_block(tr_block_index_t block) const override
//|         {
impl PeerMgrWishlistTest__MockMediator {
    pub fn client_has_block(&self, block: tr_block_index_t) -> bool {
//|             return client_has_block_.count(block) != 0;
        return self.client_has_block_.borrow().contains(&block);
//|         }
    }
}
//|
//|         [[nodiscard]] bool client_has_piece(tr_piece_index_t piece) const override
//|         {
impl PeerMgrWishlistTest__MockMediator {
    pub fn client_has_piece(&self, piece: tr_piece_index_t) -> bool {
//|             return client_has_piece_.count(piece) != 0;
        return self.client_has_piece_.borrow().contains(&piece);
//|         }
    }
}
//|
//|         [[nodiscard]] bool client_wants_piece(tr_piece_index_t piece) const override
//|         {
impl PeerMgrWishlistTest__MockMediator {
    pub fn client_wants_piece(&self, piece: tr_piece_index_t) -> bool {
//|             return client_wants_piece_.count(piece) != 0;
        return self.client_wants_piece_.borrow().contains(&piece);
//|         }
    }
}
//|
//|         [[nodiscard]] bool is_sequential_download() const override
//|         {
impl PeerMgrWishlistTest__MockMediator {
    pub fn is_sequential_download(&self) -> bool {
//|             return is_sequential_download_;
        return self.is_sequential_download_.get();
//|         }
    }
}
//|
//|         [[nodiscard]] tr_piece_index_t sequential_download_from_piece() const override
//|         {
impl PeerMgrWishlistTest__MockMediator {
    pub fn sequential_download_from_piece(&self) -> tr_piece_index_t {
//|             return sequential_download_from_piece_;
        return self.sequential_download_from_piece_.get();
//|         }
    }
}
//|
//|         [[nodiscard]] size_t count_piece_replication(tr_piece_index_t piece) const override
//|         {
impl PeerMgrWishlistTest__MockMediator {
    pub fn count_piece_replication(&self, piece: tr_piece_index_t) -> usize {
//|             return piece_replication_[piece];
        return *self.piece_replication_.borrow_mut().entry(piece).or_default();
//|         }
    }
}
//|
//|         [[nodiscard]] tr_block_span_t block_span(tr_piece_index_t piece) const override
//|         {
impl PeerMgrWishlistTest__MockMediator {
    pub fn block_span(&self, piece: tr_piece_index_t) -> tr_block_span_t {
//|             return block_span_[piece];
        return *self.block_span_.borrow_mut().entry(piece).or_insert_with(tr_block_span_t::new);
//|         }
    }
}
//|
//|         [[nodiscard]] tr_piece_index_t piece_count() const override
//|         {
impl PeerMgrWishlistTest__MockMediator {
    pub fn piece_count(&self) -> tr_piece_index_t {
//|             return std::size(block_span_);
        // [deviation: peer_mgr_wishlist_test.720]
        return self.block_span_.borrow().len() as tr_piece_index_t;
//|         }
    }
}
//|
//|         [[nodiscard]] tr_priority_t priority(tr_piece_index_t piece) const override
//|         {
impl PeerMgrWishlistTest__MockMediator {
    pub fn priority(&self, piece: tr_piece_index_t) -> tr_priority_t {
//|             return piece_priority_[piece];
        return *self.piece_priority_.borrow_mut().entry(piece).or_default();
//|         }
    }
}
//|
//|         [[nodiscard]] libtransmission::ObserverTag observe_files_wanted_changed(
//|             libtransmission::SimpleObservable<tr_torrent*, tr_file_index_t const*, tr_file_index_t, bool>::Observer observer)
//|             override
//|         {
impl PeerMgrWishlistTest__MockMediator {
    pub fn observe_files_wanted_changed(
        &mut self,
        observer: SimpleObservable__Observer<(*mut tr_torrent, *const tr_file_index_t, tr_file_index_t, bool)>,
    ) -> ObserverTag {
//|             return parent_.files_wanted_changed_.observe(std::move(observer));
        // SAFETY: parent_ is the fixture that owns this mediator and outlives it, as upstream; it is used only as a place expression to one observable field (no `&mut` to the whole fixture), and only while the Wishlist is being built, when the test holds no live reference into that field (D-075(e)).
        return unsafe { (*self.parent_).files_wanted_changed_.observe(observer) };
//|         }
    }
}
//|
//|         [[nodiscard]] libtransmission::ObserverTag observe_peer_disconnect(
//|             libtransmission::SimpleObservable<tr_torrent*, tr_bitfield const&, tr_bitfield const&>::Observer observer) override
//|         {
impl PeerMgrWishlistTest__MockMediator {
    pub fn observe_peer_disconnect(
        &mut self,
        observer: SimpleObservable__Observer<(*mut tr_torrent, *const tr_bitfield, *const tr_bitfield)>,
    ) -> ObserverTag {
//|             return parent_.peer_disconnect_.observe(std::move(observer));
        // SAFETY: parent_ is the fixture that owns this mediator and outlives it, as upstream; it is used only as a place expression to one observable field (no `&mut` to the whole fixture), and only while the Wishlist is being built, when the test holds no live reference into that field (D-075(e)).
        return unsafe { (*self.parent_).peer_disconnect_.observe(observer) };
//|         }
    }
}
//|
//|         [[nodiscard]] libtransmission::ObserverTag observe_got_bad_piece(
//|             libtransmission::SimpleObservable<tr_torrent*, tr_piece_index_t>::Observer observer) override
//|         {
impl PeerMgrWishlistTest__MockMediator {
    pub fn observe_got_bad_piece(&mut self, observer: SimpleObservable__Observer<(*mut tr_torrent, tr_piece_index_t)>) -> ObserverTag {
//|             return parent_.got_bad_piece_.observe(std::move(observer));
        // SAFETY: parent_ is the fixture that owns this mediator and outlives it, as upstream; it is used only as a place expression to one observable field (no `&mut` to the whole fixture), and only while the Wishlist is being built, when the test holds no live reference into that field (D-075(e)).
        return unsafe { (*self.parent_).got_bad_piece_.observe(observer) };
//|         }
    }
}
//|
//|         [[nodiscard]] libtransmission::ObserverTag observe_got_bitfield(
//|             libtransmission::SimpleObservable<tr_torrent*, tr_bitfield const&>::Observer observer) override
//|         {
impl PeerMgrWishlistTest__MockMediator {
    pub fn observe_got_bitfield(&mut self, observer: SimpleObservable__Observer<(*mut tr_torrent, *const tr_bitfield)>) -> ObserverTag {
//|             return parent_.got_bitfield_.observe(std::move(observer));
        // SAFETY: parent_ is the fixture that owns this mediator and outlives it, as upstream; it is used only as a place expression to one observable field (no `&mut` to the whole fixture), and only while the Wishlist is being built, when the test holds no live reference into that field (D-075(e)).
        return unsafe { (*self.parent_).got_bitfield_.observe(observer) };
//|         }
    }
}
//|
//|         [[nodiscard]] libtransmission::ObserverTag observe_got_block(
//|             libtransmission::SimpleObservable<tr_torrent*, tr_block_index_t>::Observer observer) override
//|         {
impl PeerMgrWishlistTest__MockMediator {
    pub fn observe_got_block(&mut self, observer: SimpleObservable__Observer<(*mut tr_torrent, tr_block_index_t)>) -> ObserverTag {
//|             return parent_.got_block_.observe(std::move(observer));
        // SAFETY: parent_ is the fixture that owns this mediator and outlives it, as upstream; it is used only as a place expression to one observable field (no `&mut` to the whole fixture), and only while the Wishlist is being built, when the test holds no live reference into that field (D-075(e)).
        return unsafe { (*self.parent_).got_block_.observe(observer) };
//|         }
    }
}
//|
//|         [[nodiscard]] libtransmission::ObserverTag observe_got_choke(
//|             libtransmission::SimpleObservable<tr_torrent*, tr_bitfield const&>::Observer observer) override
//|         {
impl PeerMgrWishlistTest__MockMediator {
    pub fn observe_got_choke(&mut self, observer: SimpleObservable__Observer<(*mut tr_torrent, *const tr_bitfield)>) -> ObserverTag {
//|             return parent_.got_choke_.observe(std::move(observer));
        // SAFETY: parent_ is the fixture that owns this mediator and outlives it, as upstream; it is used only as a place expression to one observable field (no `&mut` to the whole fixture), and only while the Wishlist is being built, when the test holds no live reference into that field (D-075(e)).
        return unsafe { (*self.parent_).got_choke_.observe(observer) };
//|         }
    }
}
//|
//|         [[nodiscard]] libtransmission::ObserverTag observe_got_have(
//|             libtransmission::SimpleObservable<tr_torrent*, tr_piece_index_t>::Observer observer) override
//|         {
impl PeerMgrWishlistTest__MockMediator {
    pub fn observe_got_have(&mut self, observer: SimpleObservable__Observer<(*mut tr_torrent, tr_piece_index_t)>) -> ObserverTag {
//|             return parent_.got_have_.observe(std::move(observer));
        // SAFETY: parent_ is the fixture that owns this mediator and outlives it, as upstream; it is used only as a place expression to one observable field (no `&mut` to the whole fixture), and only while the Wishlist is being built, when the test holds no live reference into that field (D-075(e)).
        return unsafe { (*self.parent_).got_have_.observe(observer) };
//|         }
    }
}
//|
//|         [[nodiscard]] libtransmission::ObserverTag observe_got_have_all(
//|             libtransmission::SimpleObservable<tr_torrent*>::Observer observer) override
//|         {
impl PeerMgrWishlistTest__MockMediator {
    pub fn observe_got_have_all(&mut self, observer: SimpleObservable__Observer<(*mut tr_torrent,)>) -> ObserverTag {
//|             return parent_.got_have_all_.observe(std::move(observer));
        // SAFETY: parent_ is the fixture that owns this mediator and outlives it, as upstream; it is used only as a place expression to one observable field (no `&mut` to the whole fixture), and only while the Wishlist is being built, when the test holds no live reference into that field (D-075(e)).
        return unsafe { (*self.parent_).got_have_all_.observe(observer) };
//|         }
    }
}
//|
//|         [[nodiscard]] libtransmission::ObserverTag observe_got_reject(
//|             libtransmission::SimpleObservable<tr_torrent*, tr_peer*, tr_block_index_t>::Observer observer) override
//|         {
impl PeerMgrWishlistTest__MockMediator {
    pub fn observe_got_reject(&mut self, observer: SimpleObservable__Observer<(*mut tr_torrent, *mut tr_peer, tr_block_index_t)>) -> ObserverTag {
//|             return parent_.got_reject_.observe(std::move(observer));
        // SAFETY: parent_ is the fixture that owns this mediator and outlives it, as upstream; it is used only as a place expression to one observable field (no `&mut` to the whole fixture), and only while the Wishlist is being built, when the test holds no live reference into that field (D-075(e)).
        return unsafe { (*self.parent_).got_reject_.observe(observer) };
//|         }
    }
}
//|
//|         [[nodiscard]] libtransmission::ObserverTag observe_piece_completed(
//|             libtransmission::SimpleObservable<tr_torrent*, tr_piece_index_t>::Observer observer) override
//|         {
impl PeerMgrWishlistTest__MockMediator {
    pub fn observe_piece_completed(&mut self, observer: SimpleObservable__Observer<(*mut tr_torrent, tr_piece_index_t)>) -> ObserverTag {
//|             return parent_.piece_completed_.observe(std::move(observer));
        // SAFETY: parent_ is the fixture that owns this mediator and outlives it, as upstream; it is used only as a place expression to one observable field (no `&mut` to the whole fixture), and only while the Wishlist is being built, when the test holds no live reference into that field (D-075(e)).
        return unsafe { (*self.parent_).piece_completed_.observe(observer) };
//|         }
    }
}
//|
//|         [[nodiscard]] libtransmission::ObserverTag observe_priority_changed(
//|             libtransmission::SimpleObservable<tr_torrent*, tr_file_index_t const*, tr_file_index_t, tr_priority_t>::Observer
//|                 observer) override
//|         {
impl PeerMgrWishlistTest__MockMediator {
    pub fn observe_priority_changed(
        &mut self,
        observer: SimpleObservable__Observer<(*mut tr_torrent, *const tr_file_index_t, tr_file_index_t, tr_priority_t)>,
    ) -> ObserverTag {
//|             return parent_.priority_changed_.observe(std::move(observer));
        // SAFETY: parent_ is the fixture that owns this mediator and outlives it, as upstream; it is used only as a place expression to one observable field (no `&mut` to the whole fixture), and only while the Wishlist is being built, when the test holds no live reference into that field (D-075(e)).
        return unsafe { (*self.parent_).priority_changed_.observe(observer) };
//|         }
    }
}
//|
//|         [[nodiscard]] libtransmission::ObserverTag observe_sent_cancel(
//|             libtransmission::SimpleObservable<tr_torrent*, tr_peer*, tr_block_index_t>::Observer observer) override
//|         {
impl PeerMgrWishlistTest__MockMediator {
    pub fn observe_sent_cancel(&mut self, observer: SimpleObservable__Observer<(*mut tr_torrent, *mut tr_peer, tr_block_index_t)>) -> ObserverTag {
//|             return parent_.sent_cancel_.observe(std::move(observer));
        // SAFETY: parent_ is the fixture that owns this mediator and outlives it, as upstream; it is used only as a place expression to one observable field (no `&mut` to the whole fixture), and only while the Wishlist is being built, when the test holds no live reference into that field (D-075(e)).
        return unsafe { (*self.parent_).sent_cancel_.observe(observer) };
//|         }
    }
}
//|
//|         [[nodiscard]] libtransmission::ObserverTag observe_sent_request(
//|             libtransmission::SimpleObservable<tr_torrent*, tr_peer*, tr_block_span_t>::Observer observer) override
//|         {
impl PeerMgrWishlistTest__MockMediator {
    pub fn observe_sent_request(&mut self, observer: SimpleObservable__Observer<(*mut tr_torrent, *mut tr_peer, tr_block_span_t)>) -> ObserverTag {
//|             return parent_.sent_request_.observe(std::move(observer));
        // SAFETY: parent_ is the fixture that owns this mediator and outlives it, as upstream; it is used only as a place expression to one observable field (no `&mut` to the whole fixture), and only while the Wishlist is being built, when the test holds no live reference into that field (D-075(e)).
        return unsafe { (*self.parent_).sent_request_.observe(observer) };
//|         }
    }
}
//|
//|         [[nodiscard]] libtransmission::ObserverTag observe_sequential_download_changed(
//|             libtransmission::SimpleObservable<tr_torrent*, bool>::Observer observer) override
//|         {
impl PeerMgrWishlistTest__MockMediator {
    pub fn observe_sequential_download_changed(&mut self, observer: SimpleObservable__Observer<(*mut tr_torrent, bool)>) -> ObserverTag {
//|             return parent_.sequential_download_changed_.observe(std::move(observer));
        // SAFETY: parent_ is the fixture that owns this mediator and outlives it, as upstream; it is used only as a place expression to one observable field (no `&mut` to the whole fixture), and only while the Wishlist is being built, when the test holds no live reference into that field (D-075(e)).
        return unsafe { (*self.parent_).sequential_download_changed_.observe(observer) };
//|         }
    }
}
//|
//|         [[nodiscard]] libtransmission::ObserverTag observe_sequential_download_from_piece_changed(
//|             libtransmission::SimpleObservable<tr_torrent*, tr_piece_index_t>::Observer observer) override
//|         {
impl PeerMgrWishlistTest__MockMediator {
    pub fn observe_sequential_download_from_piece_changed(
        &mut self,
        observer: SimpleObservable__Observer<(*mut tr_torrent, tr_piece_index_t)>,
    ) -> ObserverTag {
//|             return parent_.sequential_download_from_piece_changed_.observe(std::move(observer));
        // SAFETY: parent_ is the fixture that owns this mediator and outlives it, as upstream; it is used only as a place expression to one observable field (no `&mut` to the whole fixture), and only while the Wishlist is being built, when the test holds no live reference into that field (D-075(e)).
        return unsafe { (*self.parent_).sequential_download_from_piece_changed_.observe(observer) };
//|         }
    }
}
//|     };
#[repr(C)]
#[derive(Clone)]
// [deviation: peer_mgr_wishlist_test.102]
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
    pub parent_: *mut PeerMgrWishlistTest,
}
impl Wishlist__Mediator for PeerMgrWishlistTest__MockMediator {
    fn client_has_block(&self, block: tr_block_index_t) -> bool {
        PeerMgrWishlistTest__MockMediator::client_has_block(self, block)
    }
    fn client_has_piece(&self, piece: tr_piece_index_t) -> bool {
        PeerMgrWishlistTest__MockMediator::client_has_piece(self, piece)
    }
    fn client_wants_piece(&self, piece: tr_piece_index_t) -> bool {
        PeerMgrWishlistTest__MockMediator::client_wants_piece(self, piece)
    }
    fn is_sequential_download(&self) -> bool {
        PeerMgrWishlistTest__MockMediator::is_sequential_download(self)
    }
    fn sequential_download_from_piece(&self) -> tr_piece_index_t {
        PeerMgrWishlistTest__MockMediator::sequential_download_from_piece(self)
    }
    fn count_piece_replication(&self, piece: tr_piece_index_t) -> usize {
        PeerMgrWishlistTest__MockMediator::count_piece_replication(self, piece)
    }
    fn block_span(&self, piece: tr_piece_index_t) -> tr_block_span_t {
        PeerMgrWishlistTest__MockMediator::block_span(self, piece)
    }
    fn piece_count(&self) -> tr_piece_index_t {
        PeerMgrWishlistTest__MockMediator::piece_count(self)
    }
    fn priority(&self, piece: tr_piece_index_t) -> tr_priority_t {
        PeerMgrWishlistTest__MockMediator::priority(self, piece)
    }
    fn observe_files_wanted_changed(
        &mut self,
        observer: SimpleObservable__Observer<(*mut tr_torrent, *const tr_file_index_t, tr_file_index_t, bool)>,
    ) -> ObserverTag {
        PeerMgrWishlistTest__MockMediator::observe_files_wanted_changed(self, observer)
    }
    fn observe_peer_disconnect(
        &mut self,
        observer: SimpleObservable__Observer<(*mut tr_torrent, *const tr_bitfield, *const tr_bitfield)>,
    ) -> ObserverTag {
        PeerMgrWishlistTest__MockMediator::observe_peer_disconnect(self, observer)
    }
    fn observe_got_bad_piece(&mut self, observer: SimpleObservable__Observer<(*mut tr_torrent, tr_piece_index_t)>) -> ObserverTag {
        PeerMgrWishlistTest__MockMediator::observe_got_bad_piece(self, observer)
    }
    fn observe_got_bitfield(&mut self, observer: SimpleObservable__Observer<(*mut tr_torrent, *const tr_bitfield)>) -> ObserverTag {
        PeerMgrWishlistTest__MockMediator::observe_got_bitfield(self, observer)
    }
    fn observe_got_block(&mut self, observer: SimpleObservable__Observer<(*mut tr_torrent, tr_block_index_t)>) -> ObserverTag {
        PeerMgrWishlistTest__MockMediator::observe_got_block(self, observer)
    }
    fn observe_got_choke(&mut self, observer: SimpleObservable__Observer<(*mut tr_torrent, *const tr_bitfield)>) -> ObserverTag {
        PeerMgrWishlistTest__MockMediator::observe_got_choke(self, observer)
    }
    fn observe_got_have(&mut self, observer: SimpleObservable__Observer<(*mut tr_torrent, tr_piece_index_t)>) -> ObserverTag {
        PeerMgrWishlistTest__MockMediator::observe_got_have(self, observer)
    }
    fn observe_got_have_all(&mut self, observer: SimpleObservable__Observer<(*mut tr_torrent,)>) -> ObserverTag {
        PeerMgrWishlistTest__MockMediator::observe_got_have_all(self, observer)
    }
    fn observe_got_reject(&mut self, observer: SimpleObservable__Observer<(*mut tr_torrent, *mut tr_peer, tr_block_index_t)>) -> ObserverTag {
        PeerMgrWishlistTest__MockMediator::observe_got_reject(self, observer)
    }
    fn observe_piece_completed(&mut self, observer: SimpleObservable__Observer<(*mut tr_torrent, tr_piece_index_t)>) -> ObserverTag {
        PeerMgrWishlistTest__MockMediator::observe_piece_completed(self, observer)
    }
    fn observe_priority_changed(
        &mut self,
        observer: SimpleObservable__Observer<(*mut tr_torrent, *const tr_file_index_t, tr_file_index_t, tr_priority_t)>,
    ) -> ObserverTag {
        PeerMgrWishlistTest__MockMediator::observe_priority_changed(self, observer)
    }
    fn observe_sent_cancel(&mut self, observer: SimpleObservable__Observer<(*mut tr_torrent, *mut tr_peer, tr_block_index_t)>) -> ObserverTag {
        PeerMgrWishlistTest__MockMediator::observe_sent_cancel(self, observer)
    }
    fn observe_sent_request(&mut self, observer: SimpleObservable__Observer<(*mut tr_torrent, *mut tr_peer, tr_block_span_t)>) -> ObserverTag {
        PeerMgrWishlistTest__MockMediator::observe_sent_request(self, observer)
    }
    fn observe_sequential_download_changed(&mut self, observer: SimpleObservable__Observer<(*mut tr_torrent, bool)>) -> ObserverTag {
        PeerMgrWishlistTest__MockMediator::observe_sequential_download_changed(self, observer)
    }
    fn observe_sequential_download_from_piece_changed(
        &mut self,
        observer: SimpleObservable__Observer<(*mut tr_torrent, tr_piece_index_t)>,
    ) -> ObserverTag {
        PeerMgrWishlistTest__MockMediator::observe_sequential_download_from_piece_changed(self, observer)
    }
}
//|
//|     libtransmission::SimpleObservable<tr_torrent*, tr_file_index_t const*, tr_file_index_t, bool> files_wanted_changed_;
// [no-equivalent: field; see struct PeerMgrWishlistTest below]
//|     libtransmission::SimpleObservable<tr_torrent*, tr_bitfield const&, tr_bitfield const&> peer_disconnect_;
// [no-equivalent: field; see struct PeerMgrWishlistTest below]
//|     libtransmission::SimpleObservable<tr_torrent*, tr_piece_index_t> got_bad_piece_;
// [no-equivalent: field; see struct PeerMgrWishlistTest below]
//|     libtransmission::SimpleObservable<tr_torrent*, tr_bitfield const&> got_bitfield_;
// [no-equivalent: field; see struct PeerMgrWishlistTest below]
//|     libtransmission::SimpleObservable<tr_torrent*, tr_block_index_t> got_block_;
// [no-equivalent: field; see struct PeerMgrWishlistTest below]
//|     libtransmission::SimpleObservable<tr_torrent*, tr_bitfield const&> got_choke_;
// [no-equivalent: field; see struct PeerMgrWishlistTest below]
//|     libtransmission::SimpleObservable<tr_torrent*, tr_piece_index_t> got_have_;
// [no-equivalent: field; see struct PeerMgrWishlistTest below]
//|     libtransmission::SimpleObservable<tr_torrent*> got_have_all_;
// [no-equivalent: field; see struct PeerMgrWishlistTest below]
//|     libtransmission::SimpleObservable<tr_torrent*, tr_peer*, tr_block_index_t> got_reject_;
// [no-equivalent: field; see struct PeerMgrWishlistTest below]
//|     libtransmission::SimpleObservable<tr_torrent*, tr_peer*, tr_block_index_t> sent_cancel_;
// [no-equivalent: field; see struct PeerMgrWishlistTest below]
//|     libtransmission::SimpleObservable<tr_torrent*, tr_peer*, tr_block_span_t> sent_request_;
// [no-equivalent: field; see struct PeerMgrWishlistTest below]
//|     libtransmission::SimpleObservable<tr_torrent*, tr_piece_index_t> piece_completed_;
// [no-equivalent: field; see struct PeerMgrWishlistTest below]
//|     libtransmission::SimpleObservable<tr_torrent*, tr_file_index_t const*, tr_file_index_t, tr_priority_t> priority_changed_;
// [no-equivalent: field; see struct PeerMgrWishlistTest below]
//|     libtransmission::SimpleObservable<tr_torrent*, bool> sequential_download_changed_;
// [no-equivalent: field; see struct PeerMgrWishlistTest below]
//|     libtransmission::SimpleObservable<tr_torrent*, tr_piece_index_t> sequential_download_from_piece_changed_;
// [no-equivalent: field; see struct PeerMgrWishlistTest below]
//|
//|     static auto constexpr PeerHasAllPieces = [](tr_piece_index_t)
//|     {
impl PeerMgrWishlistTest {
    // [deviation: peer_mgr_wishlist_test.703]
    pub(crate) fn PeerHasAllPieces(_: tr_piece_index_t) -> bool {
//|         return true;
        return true;
//|     };
    }
}
//| };
#[repr(C)]
pub struct PeerMgrWishlistTest {
    pub base: TransmissionTest,
    pub(crate) files_wanted_changed_: SimpleObservable<(*mut tr_torrent, *const tr_file_index_t, tr_file_index_t, bool)>,
    pub(crate) peer_disconnect_: SimpleObservable<(*mut tr_torrent, *const tr_bitfield, *const tr_bitfield)>,
    pub(crate) got_bad_piece_: SimpleObservable<(*mut tr_torrent, tr_piece_index_t)>,
    pub(crate) got_bitfield_: SimpleObservable<(*mut tr_torrent, *const tr_bitfield)>,
    pub(crate) got_block_: SimpleObservable<(*mut tr_torrent, tr_block_index_t)>,
    pub(crate) got_choke_: SimpleObservable<(*mut tr_torrent, *const tr_bitfield)>,
    pub(crate) got_have_: SimpleObservable<(*mut tr_torrent, tr_piece_index_t)>,
    pub(crate) got_have_all_: SimpleObservable<(*mut tr_torrent,)>,
    pub(crate) got_reject_: SimpleObservable<(*mut tr_torrent, *mut tr_peer, tr_block_index_t)>,
    pub(crate) sent_cancel_: SimpleObservable<(*mut tr_torrent, *mut tr_peer, tr_block_index_t)>,
    pub(crate) sent_request_: SimpleObservable<(*mut tr_torrent, *mut tr_peer, tr_block_span_t)>,
    pub(crate) piece_completed_: SimpleObservable<(*mut tr_torrent, tr_piece_index_t)>,
    pub(crate) priority_changed_: SimpleObservable<(*mut tr_torrent, *const tr_file_index_t, tr_file_index_t, tr_priority_t)>,
    pub(crate) sequential_download_changed_: SimpleObservable<(*mut tr_torrent, bool)>,
    pub(crate) sequential_download_from_piece_changed_: SimpleObservable<(*mut tr_torrent, tr_piece_index_t)>,
}
impl Fixture for PeerMgrWishlistTest {
    fn __new() -> Self {
        PeerMgrWishlistTest {
            base: TransmissionTest::__new(),
            files_wanted_changed_: SimpleObservable::new(),
            peer_disconnect_: SimpleObservable::new(),
            got_bad_piece_: SimpleObservable::new(),
            got_bitfield_: SimpleObservable::new(),
            got_block_: SimpleObservable::new(),
            got_choke_: SimpleObservable::new(),
            got_have_: SimpleObservable::new(),
            got_have_all_: SimpleObservable::new(),
            got_reject_: SimpleObservable::new(),
            sent_cancel_: SimpleObservable::new(),
            sent_request_: SimpleObservable::new(),
            piece_completed_: SimpleObservable::new(),
            priority_changed_: SimpleObservable::new(),
            sequential_download_changed_: SimpleObservable::new(),
            sequential_download_from_piece_changed_: SimpleObservable::new(),
        }
    }
    fn SetUpTestSuite() { TransmissionTest::SetUpTestSuite() }
    fn SetUp(&mut self) { self.base.SetUp() }
    fn TearDown(&mut self) { self.base.TearDown() }
}
//|
//| TEST_F(PeerMgrWishlistTest, doesNotRequestPiecesThatAreNotWanted)
//| {
TEST_F!(PeerMgrWishlistTest, doesNotRequestPiecesThatAreNotWanted, |this| {
//|     auto mediator = MockMediator{ *this };
    let mut mediator = PeerMgrWishlistTest__MockMediator::new(this);
//|
//|     // setup: three pieces, all missing
//|     mediator.block_span_[0] = { 0, 100 };
    mediator.block_span_.borrow_mut().insert(0, tr_block_span_t { begin: 0, end: 100 });
//|     mediator.block_span_[1] = { 100, 200 };
    mediator.block_span_.borrow_mut().insert(1, tr_block_span_t { begin: 100, end: 200 });
//|     mediator.block_span_[2] = { 200, 250 };
    mediator.block_span_.borrow_mut().insert(2, tr_block_span_t { begin: 200, end: 250 });
//|
//|     // peer has all pieces
//|     mediator.piece_replication_[0] = 1;
    mediator.piece_replication_.borrow_mut().insert(0, 1);
//|     mediator.piece_replication_[1] = 1;
    mediator.piece_replication_.borrow_mut().insert(1, 1);
//|     mediator.piece_replication_[2] = 1;
    mediator.piece_replication_.borrow_mut().insert(2, 1);
//|
//|     // but we only want the first piece
//|     mediator.client_wants_piece_.insert(0);
    mediator.client_wants_piece_.borrow_mut().insert(0);
//|
//|     // we should only get the first piece back
//|     auto const spans = Wishlist{ mediator }.next(1000, PeerHasAllPieces);
    let spans = Wishlist::new(&mut mediator).next(1000, &mut PeerMgrWishlistTest::PeerHasAllPieces);
//|     ASSERT_EQ(1U, std::size(spans));
    ASSERT_EQ!(1, spans.len());
//|     EXPECT_EQ(mediator.block_span_[0].begin, spans[0].begin);
    EXPECT_EQ!(mediator.block_span_.borrow()[&0].begin, spans[0].begin);
//|     EXPECT_EQ(mediator.block_span_[0].end, spans[0].end);
    EXPECT_EQ!(mediator.block_span_.borrow()[&0].end, spans[0].end);
//| }
});
//|
//| TEST_F(PeerMgrWishlistTest, doesNotRequestPiecesThatClientHas)
//| {
TEST_F!(PeerMgrWishlistTest, doesNotRequestPiecesThatClientHas, |this| {
//|     auto mediator = MockMediator{ *this };
    let mut mediator = PeerMgrWishlistTest__MockMediator::new(this);
//|
//|     // setup: three pieces
//|     mediator.block_span_[0] = { 0, 100 };
    mediator.block_span_.borrow_mut().insert(0, tr_block_span_t { begin: 0, end: 100 });
//|     mediator.block_span_[1] = { 100, 200 };
    mediator.block_span_.borrow_mut().insert(1, tr_block_span_t { begin: 100, end: 200 });
//|     mediator.block_span_[2] = { 200, 250 };
    mediator.block_span_.borrow_mut().insert(2, tr_block_span_t { begin: 200, end: 250 });
//|
//|     // we have pieces 0, 1
//|     mediator.client_has_piece_.insert(0);
    mediator.client_has_piece_.borrow_mut().insert(0);
//|     mediator.client_has_piece_.insert(1);
    mediator.client_has_piece_.borrow_mut().insert(1);
//|
//|     // peer has all pieces
//|     mediator.piece_replication_[0] = 1;
    mediator.piece_replication_.borrow_mut().insert(0, 1);
//|     mediator.piece_replication_[1] = 1;
    mediator.piece_replication_.borrow_mut().insert(1, 1);
//|     mediator.piece_replication_[2] = 1;
    mediator.piece_replication_.borrow_mut().insert(2, 1);
//|
//|     // we want all three pieces
//|     mediator.client_wants_piece_.insert(0);
    mediator.client_wants_piece_.borrow_mut().insert(0);
//|     mediator.client_wants_piece_.insert(1);
    mediator.client_wants_piece_.borrow_mut().insert(1);
//|     mediator.client_wants_piece_.insert(2);
    mediator.client_wants_piece_.borrow_mut().insert(2);
//|
//|     // we should only get piece 2
//|     auto const spans = Wishlist{ mediator }.next(1000, PeerHasAllPieces);
    let spans = Wishlist::new(&mut mediator).next(1000, &mut PeerMgrWishlistTest::PeerHasAllPieces);
//|     ASSERT_EQ(1U, std::size(spans));
    ASSERT_EQ!(1, spans.len());
//|     EXPECT_EQ(mediator.block_span_[2].begin, spans[0].begin);
    EXPECT_EQ!(mediator.block_span_.borrow()[&2].begin, spans[0].begin);
//|     EXPECT_EQ(mediator.block_span_[2].end, spans[0].end);
    EXPECT_EQ!(mediator.block_span_.borrow()[&2].end, spans[0].end);
//| }
});
//|
//| TEST_F(PeerMgrWishlistTest, onlyRequestBlocksThePeerHas)
//| {
TEST_F!(PeerMgrWishlistTest, onlyRequestBlocksThePeerHas, |this| {
//|     auto mediator = MockMediator{ *this };
    let mut mediator = PeerMgrWishlistTest__MockMediator::new(this);
//|
//|     // setup: three pieces, all missing
//|     mediator.block_span_[0] = { 0, 100 };
    mediator.block_span_.borrow_mut().insert(0, tr_block_span_t { begin: 0, end: 100 });
//|     mediator.block_span_[1] = { 100, 200 };
    mediator.block_span_.borrow_mut().insert(1, tr_block_span_t { begin: 100, end: 200 });
//|     mediator.block_span_[2] = { 200, 250 };
    mediator.block_span_.borrow_mut().insert(2, tr_block_span_t { begin: 200, end: 250 });
//|
//|     // peer has piece 1
//|     mediator.piece_replication_[0] = 0;
    mediator.piece_replication_.borrow_mut().insert(0, 0);
//|     mediator.piece_replication_[1] = 1;
    mediator.piece_replication_.borrow_mut().insert(1, 1);
//|     mediator.piece_replication_[2] = 0;
    mediator.piece_replication_.borrow_mut().insert(2, 0);
//|
//|     // and we want all three pieces
//|     mediator.client_wants_piece_.insert(0);
    mediator.client_wants_piece_.borrow_mut().insert(0);
//|     mediator.client_wants_piece_.insert(1);
    mediator.client_wants_piece_.borrow_mut().insert(1);
//|     mediator.client_wants_piece_.insert(2);
    mediator.client_wants_piece_.borrow_mut().insert(2);
//|
//|     // but the peer only has the second piece, we don't want to
//|     // request blocks other than these
//|     static auto constexpr IsPieceOne = [](tr_piece_index_t p)
//|     {
    // [deviation: peer_mgr_wishlist_test.704]
    fn IsPieceOne(p: tr_piece_index_t) -> bool {
//|         return p == 1U;
        return p == 1;
//|     };
    }
//|
//|     // even if we ask wishlist for more blocks than what the peer has,
//|     // it should only return blocks [100..200)
//|     auto const spans = Wishlist{ mediator }.next(250, IsPieceOne);
    let spans = Wishlist::new(&mut mediator).next(250, &mut IsPieceOne);
//|     auto requested = tr_bitfield{ 250 };
    let mut requested = tr_bitfield::new(250);
//|     for (auto const& [begin, end] : spans)
//|     {
    for span in spans.iter() {
// [gap: structured binding over a struct (tr_block_span_t); fields bound by name]
        let tr_block_span_t { begin, end } = *span;
//|         requested.set_span(begin, end);
        // [deviation: peer_mgr_wishlist_test.700]
        requested.set_span(begin as usize, end as usize, true);
//|     }
    }
//|     EXPECT_EQ(100U, requested.count());
    EXPECT_EQ!(100, requested.count());
//|     EXPECT_EQ(0U, requested.count(0, 100));
    EXPECT_EQ!(0, requested.count__2(0, 100));
//|     EXPECT_EQ(100U, requested.count(100, 200));
    EXPECT_EQ!(100, requested.count__2(100, 200));
//|     EXPECT_EQ(0U, requested.count(200, 250));
    EXPECT_EQ!(0, requested.count__2(200, 250));
//| }
});
//|
//| TEST_F(PeerMgrWishlistTest, doesNotRequestSameBlockTwice)
//| {
TEST_F!(PeerMgrWishlistTest, doesNotRequestSameBlockTwice, |this| {
//|     auto mediator = MockMediator{ *this };
    let mut mediator = PeerMgrWishlistTest__MockMediator::new(this);
//|
//|     // setup: three pieces, all missing
//|     mediator.block_span_[0] = { 0, 100 };
    mediator.block_span_.borrow_mut().insert(0, tr_block_span_t { begin: 0, end: 100 });
//|     mediator.block_span_[1] = { 100, 200 };
    mediator.block_span_.borrow_mut().insert(1, tr_block_span_t { begin: 100, end: 200 });
//|     mediator.block_span_[2] = { 200, 250 };
    mediator.block_span_.borrow_mut().insert(2, tr_block_span_t { begin: 200, end: 250 });
//|
//|     // peer has all pieces
//|     mediator.piece_replication_[0] = 1;
    mediator.piece_replication_.borrow_mut().insert(0, 1);
//|     mediator.piece_replication_[1] = 1;
    mediator.piece_replication_.borrow_mut().insert(1, 1);
//|     mediator.piece_replication_[2] = 1;
    mediator.piece_replication_.borrow_mut().insert(2, 1);
//|
//|     // and we want all three pieces
//|     mediator.client_wants_piece_.insert(0);
    mediator.client_wants_piece_.borrow_mut().insert(0);
//|     mediator.client_wants_piece_.insert(1);
    mediator.client_wants_piece_.borrow_mut().insert(1);
//|     mediator.client_wants_piece_.insert(2);
    mediator.client_wants_piece_.borrow_mut().insert(2);
//|
//|     // allow the wishlist to build its cache
//|     auto wishlist = Wishlist{ mediator };
    // The Wishlist keeps a raw pointer to the mediator (D-075(e)); from here on the test reaches the mediator only through this one raw pointer.
    let mediator_ptr: *mut PeerMgrWishlistTest__MockMediator = &raw mut mediator;
    // SAFETY: mediator is live and not moved for the rest of this scope; this is the only `&mut` taken, and the Wishlist stores it as a raw pointer as upstream stores a reference.
    let mut wishlist = Wishlist::new(unsafe { &mut *mediator_ptr });
    // SAFETY: shared reference to the same object through the one raw pointer; only Cell/RefCell fields are written through it, never a plain field or a second `&mut`, so the Wishlist's raw pointer stays valid.
    let med = unsafe { &*mediator_ptr };
//|
//|     // but we've already requested blocks [0..10) from this peer,
//|     // so we don't want to send repeated requests
//|     sent_request_.emit(nullptr, nullptr, { 0, 10 });
    this.sent_request_.emit((null_mut(), null_mut(), tr_block_span_t { begin: 0, end: 10 }));
//|
//|     // even if we ask wishlist for all the blocks,
//|     // it should omit blocks [0..10) from the return set
//|     auto const spans = wishlist.next(250, PeerHasAllPieces);
    let spans = wishlist.next(250, &mut PeerMgrWishlistTest::PeerHasAllPieces);
//|     auto requested = tr_bitfield{ 250 };
    let mut requested = tr_bitfield::new(250);
//|     for (auto const& [begin, end] : spans)
//|     {
    for span in spans.iter() {
// [gap: structured binding over a struct (tr_block_span_t); fields bound by name]
        let tr_block_span_t { begin, end } = *span;
//|         requested.set_span(begin, end);
        // [deviation: peer_mgr_wishlist_test.700]
        requested.set_span(begin as usize, end as usize, true);
//|     }
    }
//|     EXPECT_EQ(240U, requested.count());
    EXPECT_EQ!(240, requested.count());
//|     EXPECT_EQ(0U, requested.count(0, 10));
    EXPECT_EQ!(0, requested.count__2(0, 10));
//|     EXPECT_EQ(240U, requested.count(10, 250));
    EXPECT_EQ!(240, requested.count__2(10, 250));
//| }
});
//|
//| TEST_F(PeerMgrWishlistTest, sequentialDownload)
//| {
TEST_F!(PeerMgrWishlistTest, sequentialDownload, |this| {
//|     auto const get_spans = [this](size_t n_wanted)
//|     {
// [deviation: peer_mgr_wishlist_test.100]
    let mut get_spans = |n_wanted: usize| {
//|         auto mediator = MockMediator{ *this };
        let mut mediator = PeerMgrWishlistTest__MockMediator::new(this);
//|
//|         // setup: three pieces, all missing
//|         mediator.block_span_[0] = { 0, 100 };
        mediator.block_span_.borrow_mut().insert(0, tr_block_span_t { begin: 0, end: 100 });
//|         mediator.block_span_[1] = { 100, 200 };
        mediator.block_span_.borrow_mut().insert(1, tr_block_span_t { begin: 100, end: 200 });
//|         mediator.block_span_[2] = { 200, 250 };
        mediator.block_span_.borrow_mut().insert(2, tr_block_span_t { begin: 200, end: 250 });
//|
//|         // peer has all pieces
//|         mediator.piece_replication_[0] = 1;
        mediator.piece_replication_.borrow_mut().insert(0, 1);
//|         mediator.piece_replication_[1] = 1;
        mediator.piece_replication_.borrow_mut().insert(1, 1);
//|         mediator.piece_replication_[2] = 1;
        mediator.piece_replication_.borrow_mut().insert(2, 1);
//|
//|         // and we want all three pieces
//|         mediator.client_wants_piece_.insert(0);
        mediator.client_wants_piece_.borrow_mut().insert(0);
//|         mediator.client_wants_piece_.insert(1);
        mediator.client_wants_piece_.borrow_mut().insert(1);
//|         mediator.client_wants_piece_.insert(2);
        mediator.client_wants_piece_.borrow_mut().insert(2);
//|
//|         // we enabled sequential download
//|         mediator.is_sequential_download_ = true;
        mediator.is_sequential_download_.set(true);
//|
//|         return Wishlist{ mediator }.next(n_wanted, PeerHasAllPieces);
        return Wishlist::new(&mut mediator).next(n_wanted, &mut PeerMgrWishlistTest::PeerHasAllPieces);
//|     };
    };
//|
//|     // when we ask for blocks, apart from the last piece,
//|     // which will be returned first because it is smaller,
//|     // we should get pieces in order
//|     // NB: when all other things are equal in the wishlist, pieces are
//|     // picked at random so this test -could- pass even if there's a bug.
//|     // So test several times to shake out any randomness
//|     static auto constexpr NumRuns = 1000;
    const NumRuns: i32 = 1000;
//|     for (int run = 0; run < NumRuns; ++run)
//|     {
    { let mut run: i32 = 0; while run < NumRuns {
//|         auto requested = tr_bitfield{ 250 };
        let mut requested = tr_bitfield::new(250);
//|         auto const spans = get_spans(100);
        let spans = get_spans(100);
//|         for (auto const& [begin, end] : spans)
//|         {
        for span in spans.iter() {
// [gap: structured binding over a struct (tr_block_span_t); fields bound by name]
            let tr_block_span_t { begin, end } = *span;
//|             requested.set_span(begin, end);
            // [deviation: peer_mgr_wishlist_test.700]
            requested.set_span(begin as usize, end as usize, true);
//|         }
        }
//|         EXPECT_EQ(100U, requested.count());
        EXPECT_EQ!(100, requested.count());
//|         EXPECT_EQ(50U, requested.count(0, 100));
        EXPECT_EQ!(50, requested.count__2(0, 100));
//|         EXPECT_EQ(0U, requested.count(100, 200));
        EXPECT_EQ!(0, requested.count__2(100, 200));
//|         EXPECT_EQ(50U, requested.count(200, 250));
        EXPECT_EQ!(50, requested.count__2(200, 250));
//|     }
        run += 1;
    } }
//|
//|     // Same premise as previous test, but ask for more blocks.
//|     for (int run = 0; run < NumRuns; ++run)
//|     {
    { let mut run: i32 = 0; while run < NumRuns {
//|         auto requested = tr_bitfield{ 250 };
        let mut requested = tr_bitfield::new(250);
//|         auto const spans = get_spans(200);
        let spans = get_spans(200);
//|         for (auto const& [begin, end] : spans)
//|         {
        for span in spans.iter() {
// [gap: structured binding over a struct (tr_block_span_t); fields bound by name]
            let tr_block_span_t { begin, end } = *span;
//|             requested.set_span(begin, end);
            // [deviation: peer_mgr_wishlist_test.700]
            requested.set_span(begin as usize, end as usize, true);
//|         }
        }
//|         EXPECT_EQ(200U, requested.count());
        EXPECT_EQ!(200, requested.count());
//|         EXPECT_EQ(100U, requested.count(0, 100));
        EXPECT_EQ!(100, requested.count__2(0, 100));
//|         EXPECT_EQ(50U, requested.count(100, 200));
        EXPECT_EQ!(50, requested.count__2(100, 200));
//|         EXPECT_EQ(50U, requested.count(200, 250));
        EXPECT_EQ!(50, requested.count__2(200, 250));
//|     }
        run += 1;
    } }
//| }
});
//|
//| TEST_F(PeerMgrWishlistTest, sequentialDownloadFromPiece)
//| {
TEST_F!(PeerMgrWishlistTest, sequentialDownloadFromPiece, |this| {
//|     auto const get_spans = [this](size_t n_wanted)
//|     {
// [deviation: peer_mgr_wishlist_test.101]
    let mut get_spans = |n_wanted: usize| {
//|         auto mediator = MockMediator{ *this };
        let mut mediator = PeerMgrWishlistTest__MockMediator::new(this);
//|
//|         // setup: four pieces, all missing
//|         mediator.block_span_[0] = { 0, 100 };
        mediator.block_span_.borrow_mut().insert(0, tr_block_span_t { begin: 0, end: 100 });
//|         mediator.block_span_[1] = { 100, 200 };
        mediator.block_span_.borrow_mut().insert(1, tr_block_span_t { begin: 100, end: 200 });
//|         mediator.block_span_[2] = { 200, 300 };
        mediator.block_span_.borrow_mut().insert(2, tr_block_span_t { begin: 200, end: 300 });
//|         mediator.block_span_[3] = { 300, 400 };
        mediator.block_span_.borrow_mut().insert(3, tr_block_span_t { begin: 300, end: 400 });
//|
//|         // peer has all pieces
//|         mediator.piece_replication_[0] = 1;
        mediator.piece_replication_.borrow_mut().insert(0, 1);
//|         mediator.piece_replication_[1] = 1;
        mediator.piece_replication_.borrow_mut().insert(1, 1);
//|         mediator.piece_replication_[2] = 1;
        mediator.piece_replication_.borrow_mut().insert(2, 1);
//|         mediator.piece_replication_[3] = 1;
        mediator.piece_replication_.borrow_mut().insert(3, 1);
//|
//|         // and we want all pieces
//|         for (tr_piece_index_t i = 0; i < mediator.piece_count(); ++i)
//|         {
        { let mut i: tr_piece_index_t = 0; while i < mediator.piece_count() {
//|             mediator.client_wants_piece_.insert(i);
            mediator.client_wants_piece_.borrow_mut().insert(i);
//|         }
            i = i.wrapping_add(1);
        } }
//|
//|         // we enabled sequential download, from piece 2
//|         mediator.is_sequential_download_ = true;
        mediator.is_sequential_download_.set(true);
//|         mediator.sequential_download_from_piece_ = 2;
        mediator.sequential_download_from_piece_.set(2);
//|
//|         return Wishlist{ mediator }.next(n_wanted, PeerHasAllPieces);
        return Wishlist::new(&mut mediator).next(n_wanted, &mut PeerMgrWishlistTest::PeerHasAllPieces);
//|     };
    };
//|
//|     // First and last piece come first in sequential download mode regardless
//|     // of "sequential download from piece", piece 2 comes next.
//|     // NB: when all other things are equal in the wishlist, pieces are
//|     // picked at random so this test -could- pass even if there's a bug.
//|     // So test several times to shake out any randomness
//|     static auto constexpr NumRuns = 1000;
    const NumRuns: i32 = 1000;
//|
//|     for (int run = 0; run < NumRuns; ++run)
//|     {
    { let mut run: i32 = 0; while run < NumRuns {
//|         auto requested = tr_bitfield{ 400 };
        let mut requested = tr_bitfield::new(400);
//|         auto const spans = get_spans(300);
        let spans = get_spans(300);
//|         for (auto const& [begin, end] : spans)
//|         {
        for span in spans.iter() {
// [gap: structured binding over a struct (tr_block_span_t); fields bound by name]
            let tr_block_span_t { begin, end } = *span;
//|             requested.set_span(begin, end);
            // [deviation: peer_mgr_wishlist_test.700]
            requested.set_span(begin as usize, end as usize, true);
//|         }
        }
//|         EXPECT_EQ(300U, requested.count());
        EXPECT_EQ!(300, requested.count());
//|         EXPECT_EQ(100U, requested.count(0, 100));
        EXPECT_EQ!(100, requested.count__2(0, 100));
//|         EXPECT_EQ(0U, requested.count(100, 200));
        EXPECT_EQ!(0, requested.count__2(100, 200));
//|         // piece 2 should be downloaded before piece 1
//|         EXPECT_EQ(100U, requested.count(200, 300));
        EXPECT_EQ!(100, requested.count__2(200, 300));
//|         EXPECT_EQ(100U, requested.count(300, 400));
        EXPECT_EQ!(100, requested.count__2(300, 400));
//|     }
        run += 1;
    } }
//| }
});
//|
//| TEST_F(PeerMgrWishlistTest, doesNotRequestTooManyBlocks)
//| {
TEST_F!(PeerMgrWishlistTest, doesNotRequestTooManyBlocks, |this| {
//|     auto mediator = MockMediator{ *this };
    let mut mediator = PeerMgrWishlistTest__MockMediator::new(this);
//|
//|     // setup: three pieces, all missing
//|     mediator.block_span_[0] = { 0, 100 };
    mediator.block_span_.borrow_mut().insert(0, tr_block_span_t { begin: 0, end: 100 });
//|     mediator.block_span_[1] = { 100, 200 };
    mediator.block_span_.borrow_mut().insert(1, tr_block_span_t { begin: 100, end: 200 });
//|     mediator.block_span_[2] = { 200, 250 };
    mediator.block_span_.borrow_mut().insert(2, tr_block_span_t { begin: 200, end: 250 });
//|
//|     // peer has all pieces
//|     mediator.piece_replication_[0] = 1;
    mediator.piece_replication_.borrow_mut().insert(0, 1);
//|     mediator.piece_replication_[1] = 1;
    mediator.piece_replication_.borrow_mut().insert(1, 1);
//|     mediator.piece_replication_[2] = 1;
    mediator.piece_replication_.borrow_mut().insert(2, 1);
//|
//|     // and we want everything
//|     for (tr_piece_index_t i = 0; i < mediator.piece_count(); ++i)
//|     {
        { let mut i: tr_piece_index_t = 0; while i < mediator.piece_count() {
//|         mediator.client_wants_piece_.insert(i);
            mediator.client_wants_piece_.borrow_mut().insert(i);
//|     }
            i = i.wrapping_add(1);
        } }
//|
//|     // but we only ask for 10 blocks,
//|     // so that's how many we should get back
//|     static constexpr auto NumWanted = 10U;
    const NumWanted: usize = 10;
//|     auto const spans = Wishlist{ mediator }.next(NumWanted, PeerHasAllPieces);
    let spans = Wishlist::new(&mut mediator).next(NumWanted, &mut PeerMgrWishlistTest::PeerHasAllPieces);
//|     auto n_got = size_t{};
    let mut n_got: usize = 0;
//|     for (auto const& [begin, end] : spans)
//|     {
        for span in spans.iter() {
// [gap: structured binding over a struct (tr_block_span_t); fields bound by name]
            let tr_block_span_t { begin, end } = *span;
//|         n_got += end - begin;
            // [deviation: peer_mgr_wishlist_test.700]
            n_got = n_got.wrapping_add(end.wrapping_sub(begin) as usize);
//|     }
        }
//|     EXPECT_EQ(NumWanted, n_got);
    EXPECT_EQ!(NumWanted, n_got);
//| }
});
//|

//| TEST_F(PeerMgrWishlistTest, prefersHighPriorityPieces)
//| {
TEST_F!(PeerMgrWishlistTest, prefersHighPriorityPieces, |this| {
//|     auto const get_spans = [this](size_t n_wanted)
//|     {
    // [deviation: peer_mgr_wishlist_test.200]
    let mut get_spans = |n_wanted: usize| {
//|         auto mediator = MockMediator{ *this };
        let mut mediator = PeerMgrWishlistTest__MockMediator::new(this);
//|
//|         // setup: three pieces, all missing
//|         mediator.block_span_[0] = { 0, 100 };
        mediator.block_span_.borrow_mut().insert(0, tr_block_span_t { begin: 0, end: 100 });
//|         mediator.block_span_[1] = { 100, 200 };
        mediator.block_span_.borrow_mut().insert(1, tr_block_span_t { begin: 100, end: 200 });
//|         mediator.block_span_[2] = { 200, 300 };
        mediator.block_span_.borrow_mut().insert(2, tr_block_span_t { begin: 200, end: 300 });
//|
//|         // peer has all pieces
//|         mediator.piece_replication_[0] = 1;
        mediator.piece_replication_.borrow_mut().insert(0, 1);
//|         mediator.piece_replication_[1] = 1;
        mediator.piece_replication_.borrow_mut().insert(1, 1);
//|         mediator.piece_replication_[2] = 1;
        mediator.piece_replication_.borrow_mut().insert(2, 1);
//|
//|         // and we want everything
//|         for (tr_piece_index_t i = 0; i < mediator.piece_count(); ++i)
//|         {
            { let mut i: tr_piece_index_t = 0; while i < mediator.piece_count() {
//|             mediator.client_wants_piece_.insert(i);
                mediator.client_wants_piece_.borrow_mut().insert(i);
//|         }
                i = i.wrapping_add(1);
            } }
//|
//|         // and the second piece is high priority
//|         mediator.piece_priority_[1] = TR_PRI_HIGH;
        mediator.piece_priority_.borrow_mut().insert(1, TR_PRI_HIGH);
//|
//|         return Wishlist{ mediator }.next(n_wanted, PeerHasAllPieces);
        return Wishlist::new(&mut mediator).next(n_wanted, &mut PeerMgrWishlistTest::PeerHasAllPieces);
//|     };
    };
//|
//|     // wishlist should pick the high priority piece's blocks first.
//|     //
//|     // NB: when all other things are equal in the wishlist, pieces are
//|     // picked at random so this test -could- pass even if there's a bug.
//|     // So test several times to shake out any randomness
//|     static auto constexpr NumRuns = 1000;
    const NumRuns: i32 = 1000;
//|     for (int run = 0; run < NumRuns; ++run)
//|     {
    { let mut run: i32 = 0; while run < NumRuns {
//|         auto const spans = get_spans(10);
        let spans = get_spans(10);
//|         auto requested = tr_bitfield{ 300 };
        let mut requested = tr_bitfield::new(300);
//|         for (auto const& [begin, end] : spans)
//|         {
        for span in spans.iter() {
// [gap: structured binding over a struct (tr_block_span_t); fields bound by name]
            let tr_block_span_t { begin, end } = *span;
//|             requested.set_span(begin, end);
            // [deviation: peer_mgr_wishlist_test.700]
            requested.set_span(begin as usize, end as usize, true);
//|         }
        }
//|         EXPECT_EQ(10U, requested.count());
        EXPECT_EQ!(10, requested.count());
//|         EXPECT_EQ(0U, requested.count(0, 100));
        EXPECT_EQ!(0, requested.count__2(0, 100));
//|         EXPECT_EQ(10U, requested.count(100, 200));
        EXPECT_EQ!(10, requested.count__2(100, 200));
//|         EXPECT_EQ(0U, requested.count(200, 300));
        EXPECT_EQ!(0, requested.count__2(200, 300));
//|     }
        run += 1;
    } }
//| }
});
//|

//| TEST_F(PeerMgrWishlistTest, prefersNearlyCompletePieces)
//| {
TEST_F!(PeerMgrWishlistTest, prefersNearlyCompletePieces, |this| {
//|     auto const get_spans = [this](size_t n_wanted)
//|     {
    // [deviation: peer_mgr_wishlist_test.201]
    let mut get_spans = |n_wanted: usize| {
//|         auto mediator = MockMediator{ *this };
        let mut mediator = PeerMgrWishlistTest__MockMediator::new(this);
//|
//|         // setup: three pieces, same size
//|         mediator.block_span_[0] = { 0, 100 };
        mediator.block_span_.borrow_mut().insert(0, tr_block_span_t { begin: 0, end: 100 });
//|         mediator.block_span_[1] = { 100, 200 };
        mediator.block_span_.borrow_mut().insert(1, tr_block_span_t { begin: 100, end: 200 });
//|         mediator.block_span_[2] = { 200, 300 };
        mediator.block_span_.borrow_mut().insert(2, tr_block_span_t { begin: 200, end: 300 });
//|
//|         // peer has all pieces
//|         mediator.piece_replication_[0] = 1;
        mediator.piece_replication_.borrow_mut().insert(0, 1);
//|         mediator.piece_replication_[1] = 1;
        mediator.piece_replication_.borrow_mut().insert(1, 1);
//|         mediator.piece_replication_[2] = 1;
        mediator.piece_replication_.borrow_mut().insert(2, 1);
//|
//|         // and we want everything
//|         for (tr_piece_index_t i = 0; i < mediator.piece_count(); ++i)
//|         {
            { let mut i: tr_piece_index_t = 0; while i < mediator.piece_count() {
//|             mediator.client_wants_piece_.insert(i);
                mediator.client_wants_piece_.borrow_mut().insert(i);
//|         }
                i = i.wrapping_add(1);
            } }
//|
//|         // but some pieces are closer to completion than others
//|         static auto constexpr MissingBlockCount = std::array{ 10U, 20U, 100U };
        const MissingBlockCount: [u32; 3] = [10, 20, 100];
//|         static_assert(std::size(MissingBlockCount) == 3);
        const _: () = assert!(MissingBlockCount.len() == 3);
//|         for (tr_piece_index_t piece = 0; piece < 3; ++piece)
//|         {
            { let mut piece: tr_piece_index_t = 0; while piece < 3 {
//|             auto const& [begin, end] = mediator.block_span_[piece];
// [gap: structured binding over a struct (tr_block_span_t); fields bound by name]
                let tr_block_span_t { begin, end } = mediator.block_span_.borrow()[&piece];
//|             auto const have_end = end - MissingBlockCount[piece];
                // [deviation: peer_mgr_wishlist_test.700]
                let have_end = end.wrapping_sub(MissingBlockCount[piece as usize]);
//|
//|             for (tr_piece_index_t i = begin; i < have_end; ++i)
//|             {
                { let mut i: tr_piece_index_t = begin; while i < have_end {
//|                 mediator.client_has_block_.insert(i);
                    mediator.client_has_block_.borrow_mut().insert(i);
//|             }
                    i = i.wrapping_add(1);
                } }
//|         }
                piece = piece.wrapping_add(1);
            } }
//|
//|         return Wishlist{ mediator }.next(n_wanted, PeerHasAllPieces);
        return Wishlist::new(&mut mediator).next(n_wanted, &mut PeerMgrWishlistTest::PeerHasAllPieces);
//|     };
    };
//|
//|     // wishlist prefers to get pieces completed ASAP, so it
//|     // should pick the ones with the fewest missing blocks first.
//|     // NB: when all other things are equal in the wishlist, pieces are
//|     // picked at random so this test -could- pass even if there's a bug.
//|     // So test several times to shake out any randomness
//|     static auto constexpr NumRuns = 1000;
    const NumRuns: i32 = 1000;
//|     for (int run = 0; run < NumRuns; ++run)
//|     {
    { let mut run: i32 = 0; while run < NumRuns {
//|         auto const spans = get_spans(10);
        let spans = get_spans(10);
//|         auto requested = tr_bitfield{ 300 };
        let mut requested = tr_bitfield::new(300);
//|         for (auto const& [begin, end] : spans)
//|         {
        for span in spans.iter() {
// [gap: structured binding over a struct (tr_block_span_t); fields bound by name]
            let tr_block_span_t { begin, end } = *span;
//|             requested.set_span(begin, end);
            // [deviation: peer_mgr_wishlist_test.700]
            requested.set_span(begin as usize, end as usize, true);
//|         }
        }
//|         EXPECT_EQ(10U, requested.count());
        EXPECT_EQ!(10, requested.count());
//|         EXPECT_EQ(10U, requested.count(0, 100));
        EXPECT_EQ!(10, requested.count__2(0, 100));
//|         EXPECT_EQ(0U, requested.count(100, 300));
        EXPECT_EQ!(0, requested.count__2(100, 300));
//|     }
        run += 1;
    } }
//|
//|     // Same premise as previous test, but ask for more blocks.
//|     // Since the second piece is also the second-closest to completion,
//|     // those blocks should be next in line.
//|     for (int run = 0; run < NumRuns; ++run)
//|     {
    { let mut run: i32 = 0; while run < NumRuns {
//|         auto const spans = get_spans(20);
        let spans = get_spans(20);
//|         auto requested = tr_bitfield{ 300 };
        let mut requested = tr_bitfield::new(300);
//|         for (auto const& [begin, end] : spans)
//|         {
        for span in spans.iter() {
// [gap: structured binding over a struct (tr_block_span_t); fields bound by name]
            let tr_block_span_t { begin, end } = *span;
//|             requested.set_span(begin, end);
            // [deviation: peer_mgr_wishlist_test.700]
            requested.set_span(begin as usize, end as usize, true);
//|         }
        }
//|         EXPECT_EQ(20U, requested.count());
        EXPECT_EQ!(20, requested.count());
//|         EXPECT_EQ(10U, requested.count(0, 100));
        EXPECT_EQ!(10, requested.count__2(0, 100));
//|         EXPECT_EQ(10U, requested.count(100, 200));
        EXPECT_EQ!(10, requested.count__2(100, 200));
//|         EXPECT_EQ(0U, requested.count(200, 300));
        EXPECT_EQ!(0, requested.count__2(200, 300));
//|     }
        run += 1;
    } }
//| }
});
//|

//| TEST_F(PeerMgrWishlistTest, prefersRarerPieces)
//| {
TEST_F!(PeerMgrWishlistTest, prefersRarerPieces, |this| {
//|     auto const get_spans = [this](size_t n_wanted)
//|     {
    // [deviation: peer_mgr_wishlist_test.202]
    let mut get_spans = |n_wanted: usize| {
//|         auto mediator = MockMediator{ *this };
        let mut mediator = PeerMgrWishlistTest__MockMediator::new(this);
//|
//|         // setup: three pieces, all missing
//|         mediator.block_span_[0] = { 0, 100 };
        mediator.block_span_.borrow_mut().insert(0, tr_block_span_t { begin: 0, end: 100 });
//|         mediator.block_span_[1] = { 100, 200 };
        mediator.block_span_.borrow_mut().insert(1, tr_block_span_t { begin: 100, end: 200 });
//|         mediator.block_span_[2] = { 200, 300 };
        mediator.block_span_.borrow_mut().insert(2, tr_block_span_t { begin: 200, end: 300 });
//|
//|         // and we want everything
//|         for (tr_piece_index_t i = 0; i < mediator.piece_count(); ++i)
//|         {
            { let mut i: tr_piece_index_t = 0; while i < mediator.piece_count() {
//|             mediator.client_wants_piece_.insert(i);
                mediator.client_wants_piece_.borrow_mut().insert(i);
//|         }
                i = i.wrapping_add(1);
            } }
//|
//|         // but some pieces are rarer than others
//|         mediator.piece_replication_[0] = 1;
        mediator.piece_replication_.borrow_mut().insert(0, 1);
//|         mediator.piece_replication_[1] = 3;
        mediator.piece_replication_.borrow_mut().insert(1, 3);
//|         mediator.piece_replication_[2] = 2;
        mediator.piece_replication_.borrow_mut().insert(2, 2);
//|
//|         return Wishlist{ mediator }.next(n_wanted, PeerHasAllPieces);
        return Wishlist::new(&mut mediator).next(n_wanted, &mut PeerMgrWishlistTest::PeerHasAllPieces);
//|     };
    };
//|
//|     // wishlist prefers to request rarer pieces, so it
//|     // should pick the ones with the smallest replication.
//|     // NB: when all other things are equal in the wishlist, pieces are
//|     // picked at random so this test -could- pass even if there's a bug.
//|     // So test several times to shake out any randomness
//|     static auto constexpr NumRuns = 1000;
    const NumRuns: i32 = 1000;
//|     for (int run = 0; run < NumRuns; ++run)
//|     {
    { let mut run: i32 = 0; while run < NumRuns {
//|         auto const spans = get_spans(100);
        let spans = get_spans(100);
//|         auto requested = tr_bitfield{ 300 };
        let mut requested = tr_bitfield::new(300);
//|         for (auto const& [begin, end] : spans)
//|         {
        for span in spans.iter() {
// [gap: structured binding over a struct (tr_block_span_t); fields bound by name]
            let tr_block_span_t { begin, end } = *span;
//|             requested.set_span(begin, end);
            // [deviation: peer_mgr_wishlist_test.700]
            requested.set_span(begin as usize, end as usize, true);
//|         }
        }
//|         EXPECT_EQ(100U, requested.count());
        EXPECT_EQ!(100, requested.count());
//|         EXPECT_EQ(100U, requested.count(0, 100));
        EXPECT_EQ!(100, requested.count__2(0, 100));
//|         EXPECT_EQ(0U, requested.count(100, 300));
        EXPECT_EQ!(0, requested.count__2(100, 300));
//|     }
        run += 1;
    } }
//|
//|     // Same premise as previous test, but ask for more blocks.
//|     // Since the third piece is the second-rarest, those blocks
//|     // should be next in line.
//|     for (int run = 0; run < NumRuns; ++run)
//|     {
    { let mut run: i32 = 0; while run < NumRuns {
//|         auto const spans = get_spans(150);
        let spans = get_spans(150);
//|         auto requested = tr_bitfield{ 300 };
        let mut requested = tr_bitfield::new(300);
//|         for (auto const& [begin, end] : spans)
//|         {
        for span in spans.iter() {
// [gap: structured binding over a struct (tr_block_span_t); fields bound by name]
            let tr_block_span_t { begin, end } = *span;
//|             requested.set_span(begin, end);
            // [deviation: peer_mgr_wishlist_test.700]
            requested.set_span(begin as usize, end as usize, true);
//|         }
        }
//|         EXPECT_EQ(150U, requested.count());
        EXPECT_EQ!(150, requested.count());
//|         EXPECT_EQ(100U, requested.count(0, 100));
        EXPECT_EQ!(100, requested.count__2(0, 100));
//|         EXPECT_EQ(0U, requested.count(100, 200));
        EXPECT_EQ!(0, requested.count__2(100, 200));
//|         EXPECT_EQ(50U, requested.count(200, 300));
        EXPECT_EQ!(50, requested.count__2(200, 300));
//|     }
        run += 1;
    } }
//| }
});
//|

//| TEST_F(PeerMgrWishlistTest, peerDisconnectDecrementsReplication)
//| {
TEST_F!(PeerMgrWishlistTest, peerDisconnectDecrementsReplication, |this| {
//|     auto const get_spans = [this](size_t n_wanted)
//|     {
    // [deviation: peer_mgr_wishlist_test.203]
    let mut get_spans = |n_wanted: usize| {
//|         auto mediator = MockMediator{ *this };
        let mut mediator = PeerMgrWishlistTest__MockMediator::new(this);
//|
//|         // setup: three pieces, all missing
//|         mediator.block_span_[0] = { 0, 100 };
        mediator.block_span_.borrow_mut().insert(0, tr_block_span_t { begin: 0, end: 100 });
//|         mediator.block_span_[1] = { 100, 200 };
        mediator.block_span_.borrow_mut().insert(1, tr_block_span_t { begin: 100, end: 200 });
//|         mediator.block_span_[2] = { 200, 300 };
        mediator.block_span_.borrow_mut().insert(2, tr_block_span_t { begin: 200, end: 300 });
//|
//|         // and we want everything
//|         for (tr_piece_index_t i = 0; i < mediator.piece_count(); ++i)
//|         {
            { let mut i: tr_piece_index_t = 0; while i < mediator.piece_count() {
//|             mediator.client_wants_piece_.insert(i);
                mediator.client_wants_piece_.borrow_mut().insert(i);
//|         }
                i = i.wrapping_add(1);
            } }
//|
//|         // all pieces had the same rarity
//|         mediator.piece_replication_[0] = 2;
        mediator.piece_replication_.borrow_mut().insert(0, 2);
//|         mediator.piece_replication_[1] = 2;
        mediator.piece_replication_.borrow_mut().insert(1, 2);
//|         mediator.piece_replication_[2] = 2;
        mediator.piece_replication_.borrow_mut().insert(2, 2);
//|
//|         // allow the wishlist to build its cache
//|         auto wishlist = Wishlist{ mediator };
        // The Wishlist keeps a raw pointer to the mediator (D-075(e)); from here on the test reaches the mediator only through this one raw pointer.
        let mediator_ptr: *mut PeerMgrWishlistTest__MockMediator = &raw mut mediator;
        // SAFETY: mediator is live and not moved for the rest of this scope; this is the only `&mut` taken, and the Wishlist stores it as a raw pointer as upstream stores a reference.
        let mut wishlist = Wishlist::new(unsafe { &mut *mediator_ptr });
        // SAFETY: shared reference to the same object through the one raw pointer; only Cell/RefCell fields are written through it, never a plain field or a second `&mut`, so the Wishlist's raw pointer stays valid.
        let med = unsafe { &*mediator_ptr };
//|
//|         // a peer that has only the first piece disconnected, now the
//|         // first piece should be the rarest piece according to the cache
//|         auto have = tr_bitfield{ 3 };
        let mut have = tr_bitfield::new(3);
//|         have.set(0);
        have.set(0, true);
//|         peer_disconnect_.emit(nullptr, have, tr_bitfield{ 300 });
        this.peer_disconnect_.emit((null_mut(), &have as *const tr_bitfield, &tr_bitfield::new(300) as *const tr_bitfield));
//|
//|         // this is what a real mediator should return at this point:
//|         // mediator.piece_replication_[0] = 1;
//|
//|         return wishlist.next(n_wanted, PeerHasAllPieces);
        return wishlist.next(n_wanted, &mut PeerMgrWishlistTest::PeerHasAllPieces);
//|     };
    };
//|
//|     // wishlist prefers to request rarer pieces, so it
//|     // should pick the ones with the smallest replication.
//|     // NB: when all other things are equal in the wishlist, pieces are
//|     // picked at random so this test -could- pass even if there's a bug.
//|     // So test several times to shake out any randomness
//|     static auto constexpr NumRuns = 1000;
    const NumRuns: i32 = 1000;
//|     for (int run = 0; run < NumRuns; ++run)
//|     {
    { let mut run: i32 = 0; while run < NumRuns {
//|         auto const spans = get_spans(100);
        let spans = get_spans(100);
//|         auto requested = tr_bitfield{ 300 };
        let mut requested = tr_bitfield::new(300);
//|         for (auto const& [begin, end] : spans)
//|         {
        for span in spans.iter() {
// [gap: structured binding over a struct (tr_block_span_t); fields bound by name]
            let tr_block_span_t { begin, end } = *span;
//|             requested.set_span(begin, end);
            // [deviation: peer_mgr_wishlist_test.700]
            requested.set_span(begin as usize, end as usize, true);
//|         }
        }
//|         EXPECT_EQ(100U, requested.count());
        EXPECT_EQ!(100, requested.count());
//|         EXPECT_EQ(100U, requested.count(0, 100));
        EXPECT_EQ!(100, requested.count__2(0, 100));
//|         EXPECT_EQ(0U, requested.count(100, 300));
        EXPECT_EQ!(0, requested.count__2(100, 300));
//|     }
        run += 1;
    } }
//|
//|     // Same premise as previous test, but ask for more blocks.
//|     // Since the second and third piece are the second-rarest,
//|     // those blocks should be next in line.
//|     for (int run = 0; run < NumRuns; ++run)
//|     {
    { let mut run: i32 = 0; while run < NumRuns {
//|         auto const spans = get_spans(150);
        let spans = get_spans(150);
//|         auto requested = tr_bitfield{ 300 };
        let mut requested = tr_bitfield::new(300);
//|         for (auto const& [begin, end] : spans)
//|         {
        for span in spans.iter() {
// [gap: structured binding over a struct (tr_block_span_t); fields bound by name]
            let tr_block_span_t { begin, end } = *span;
//|             requested.set_span(begin, end);
            // [deviation: peer_mgr_wishlist_test.700]
            requested.set_span(begin as usize, end as usize, true);
//|         }
        }
//|         EXPECT_EQ(150U, requested.count());
        EXPECT_EQ!(150, requested.count());
//|         EXPECT_EQ(100U, requested.count(0, 100));
        EXPECT_EQ!(100, requested.count__2(0, 100));
//|         EXPECT_EQ(50U, requested.count(100, 300));
        EXPECT_EQ!(50, requested.count__2(100, 300));
//|     }
        run += 1;
    } }
//| }
});
//|

//| TEST_F(PeerMgrWishlistTest, gotBadPieceResetsPiece)
//| {
TEST_F!(PeerMgrWishlistTest, gotBadPieceResetsPiece, |this| {
//|     auto const get_spans = [this](size_t n_wanted)
//|     {
    // [deviation: peer_mgr_wishlist_test.204]
    let mut get_spans = |n_wanted: usize| {
//|         auto mediator = MockMediator{ *this };
        let mut mediator = PeerMgrWishlistTest__MockMediator::new(this);
//|
//|         // setup: three pieces, all missing
//|         mediator.block_span_[0] = { 0, 100 };
        mediator.block_span_.borrow_mut().insert(0, tr_block_span_t { begin: 0, end: 100 });
//|         mediator.block_span_[1] = { 100, 200 };
        mediator.block_span_.borrow_mut().insert(1, tr_block_span_t { begin: 100, end: 200 });
//|         mediator.block_span_[2] = { 200, 300 };
        mediator.block_span_.borrow_mut().insert(2, tr_block_span_t { begin: 200, end: 300 });
//|
//|         // and we want everything
//|         for (tr_piece_index_t i = 0; i < mediator.piece_count(); ++i)
//|         {
            { let mut i: tr_piece_index_t = 0; while i < mediator.piece_count() {
//|             mediator.client_wants_piece_.insert(i);
                mediator.client_wants_piece_.borrow_mut().insert(i);
//|         }
                i = i.wrapping_add(1);
            } }
//|
//|         // all pieces had the same rarity
//|         mediator.piece_replication_[0] = 2;
        mediator.piece_replication_.borrow_mut().insert(0, 2);
//|         mediator.piece_replication_[1] = 2;
        mediator.piece_replication_.borrow_mut().insert(1, 2);
//|         mediator.piece_replication_[2] = 2;
        mediator.piece_replication_.borrow_mut().insert(2, 2);
//|
//|         // allow the wishlist to build its cache
//|         auto wishlist = Wishlist{ mediator };
        // The Wishlist keeps a raw pointer to the mediator (D-075(e)); from here on the test reaches the mediator only through this one raw pointer.
        let mediator_ptr: *mut PeerMgrWishlistTest__MockMediator = &raw mut mediator;
        // SAFETY: mediator is live and not moved for the rest of this scope; this is the only `&mut` taken, and the Wishlist stores it as a raw pointer as upstream stores a reference.
        let mut wishlist = Wishlist::new(unsafe { &mut *mediator_ptr });
        // SAFETY: shared reference to the same object through the one raw pointer; only Cell/RefCell fields are written through it, never a plain field or a second `&mut`, so the Wishlist's raw pointer stays valid.
        let med = unsafe { &*mediator_ptr };
//|
//|         // we already requested 50 blocks each from every piece
//|         sent_request_.emit(nullptr, nullptr, { 0, 50 });
        this.sent_request_.emit((null_mut(), null_mut(), tr_block_span_t { begin: 0, end: 50 }));
//|         sent_request_.emit(nullptr, nullptr, { 100, 150 });
        this.sent_request_.emit((null_mut(), null_mut(), tr_block_span_t { begin: 100, end: 150 }));
//|         sent_request_.emit(nullptr, nullptr, { 200, 250 });
        this.sent_request_.emit((null_mut(), null_mut(), tr_block_span_t { begin: 200, end: 250 }));
//|
//|         // we request the rest of a random piece
//|         auto const random_piece = tr_rand_int(3U);
        let random_piece = tr_rand_int(3u32);
//|         sent_request_.emit(nullptr, nullptr, { (random_piece * 100U) + 50U, (random_piece + 1U) * 100U });
        this.sent_request_.emit((null_mut(), null_mut(), tr_block_span_t { begin: random_piece.wrapping_mul(100).wrapping_add(50), end: random_piece.wrapping_add(1).wrapping_mul(100) }));
//|
//|         // the random piece turns out to be corrupted, so all blocks should be missing again
//|         got_bad_piece_.emit(nullptr, random_piece);
        this.got_bad_piece_.emit((null_mut(), random_piece));
//|
//|         return std::pair{ wishlist.next(n_wanted, PeerHasAllPieces), random_piece };
        return (wishlist.next(n_wanted, &mut PeerMgrWishlistTest::PeerHasAllPieces), random_piece);
//|     };
    };
//|
//|     // The wishlist should request the bad piece last, since it now became
//|     // the piece with the most unrequested blocks.
//|     // NB: when all other things are equal in the wishlist, pieces are
//|     // picked at random so this test -could- pass even if there's a bug.
//|     // So test several times to shake out any randomness
//|     static auto constexpr NumRuns = 1000;
    const NumRuns: i32 = 1000;
//|     for (int run = 0; run < NumRuns; ++run)
//|     {
    { let mut run: i32 = 0; while run < NumRuns {
//|         auto const [spans, bad_piece] = get_spans(101);
        let (spans, bad_piece) = get_spans(101);
//|         auto requested = tr_bitfield{ 300 };
        let mut requested = tr_bitfield::new(300);
//|         for (auto const& [begin, end] : spans)
//|         {
        for span in spans.iter() {
// [gap: structured binding over a struct (tr_block_span_t); fields bound by name]
            let tr_block_span_t { begin, end } = *span;
//|             requested.set_span(begin, end);
            // [deviation: peer_mgr_wishlist_test.700]
            requested.set_span(begin as usize, end as usize, true);
//|         }
        }
//|         EXPECT_EQ(101U, requested.count());
        EXPECT_EQ!(101, requested.count());
//|         EXPECT_EQ(1U, requested.count(bad_piece * size_t{ 100U }, (bad_piece + 1U) * size_t{ 100U }));
        // [deviation: peer_mgr_wishlist_test.700]
        EXPECT_EQ!(1, requested.count__2((bad_piece as usize).wrapping_mul(100), (bad_piece.wrapping_add(1) as usize).wrapping_mul(100)));
//|     }
        run += 1;
    } }
//| }
});
//|

//| TEST_F(PeerMgrWishlistTest, gotBitfieldIncrementsReplication)
//| {
TEST_F!(PeerMgrWishlistTest, gotBitfieldIncrementsReplication, |this| {
//|     auto const get_spans = [this](size_t n_wanted)
//|     {
    // [deviation: peer_mgr_wishlist_test.205]
    let mut get_spans = |n_wanted: usize| {
//|         auto mediator = MockMediator{ *this };
        let mut mediator = PeerMgrWishlistTest__MockMediator::new(this);
//|
//|         // setup: three pieces, all missing
//|         mediator.block_span_[0] = { 0, 100 };
        mediator.block_span_.borrow_mut().insert(0, tr_block_span_t { begin: 0, end: 100 });
//|         mediator.block_span_[1] = { 100, 200 };
        mediator.block_span_.borrow_mut().insert(1, tr_block_span_t { begin: 100, end: 200 });
//|         mediator.block_span_[2] = { 200, 300 };
        mediator.block_span_.borrow_mut().insert(2, tr_block_span_t { begin: 200, end: 300 });
//|
//|         // and we want everything
//|         for (tr_piece_index_t i = 0; i < mediator.piece_count(); ++i)
//|         {
            { let mut i: tr_piece_index_t = 0; while i < mediator.piece_count() {
//|             mediator.client_wants_piece_.insert(i);
                mediator.client_wants_piece_.borrow_mut().insert(i);
//|         }
                i = i.wrapping_add(1);
            } }
//|
//|         // all pieces had the same rarity
//|         mediator.piece_replication_[0] = 2;
        mediator.piece_replication_.borrow_mut().insert(0, 2);
//|         mediator.piece_replication_[1] = 2;
        mediator.piece_replication_.borrow_mut().insert(1, 2);
//|         mediator.piece_replication_[2] = 2;
        mediator.piece_replication_.borrow_mut().insert(2, 2);
//|
//|         // allow the wishlist to build its cache
//|         auto wishlist = Wishlist{ mediator };
        // The Wishlist keeps a raw pointer to the mediator (D-075(e)); from here on the test reaches the mediator only through this one raw pointer.
        let mediator_ptr: *mut PeerMgrWishlistTest__MockMediator = &raw mut mediator;
        // SAFETY: mediator is live and not moved for the rest of this scope; this is the only `&mut` taken, and the Wishlist stores it as a raw pointer as upstream stores a reference.
        let mut wishlist = Wishlist::new(unsafe { &mut *mediator_ptr });
        // SAFETY: shared reference to the same object through the one raw pointer; only Cell/RefCell fields are written through it, never a plain field or a second `&mut`, so the Wishlist's raw pointer stays valid.
        let med = unsafe { &*mediator_ptr };
//|
//|         // a peer with first 2 pieces connected and sent a bitfield, now the
//|         // third piece should be the rarest piece according to the cache
//|         auto have = tr_bitfield{ 3 };
        let mut have = tr_bitfield::new(3);
//|         have.set_span(0, 2);
        have.set_span(0, 2, true);
//|         got_bitfield_.emit(nullptr, have);
        this.got_bitfield_.emit((null_mut(), &have as *const tr_bitfield));
//|
//|         // this is what a real mediator should return at this point:
//|         // mediator.piece_replication_[0] = 3;
//|         // mediator.piece_replication_[1] = 3;
//|
//|         return wishlist.next(n_wanted, PeerHasAllPieces);
        return wishlist.next(n_wanted, &mut PeerMgrWishlistTest::PeerHasAllPieces);
//|     };
    };
//|
//|     // wishlist prefers to request rarer pieces, so it
//|     // should pick the ones with the smallest replication.
//|     // NB: when all other things are equal in the wishlist, pieces are
//|     // picked at random so this test -could- pass even if there's a bug.
//|     // So test several times to shake out any randomness
//|     static auto constexpr NumRuns = 1000;
    const NumRuns: i32 = 1000;
//|     for (int run = 0; run < NumRuns; ++run)
//|     {
    { let mut run: i32 = 0; while run < NumRuns {
//|         auto const spans = get_spans(100);
        let spans = get_spans(100);
//|         auto requested = tr_bitfield{ 300 };
        let mut requested = tr_bitfield::new(300);
//|         for (auto const& span : spans)
//|         {
        for span in spans.iter() {
//|             requested.set_span(span.begin, span.end);
            // [deviation: peer_mgr_wishlist_test.700]
            requested.set_span(span.begin as usize, span.end as usize, true);
//|         }
        }
//|         EXPECT_EQ(100U, requested.count());
        EXPECT_EQ!(100, requested.count());
//|         EXPECT_EQ(0U, requested.count(0, 200));
        EXPECT_EQ!(0, requested.count__2(0, 200));
//|         EXPECT_EQ(100U, requested.count(200, 300));
        EXPECT_EQ!(100, requested.count__2(200, 300));
//|     }
        run += 1;
    } }
//|
//|     // Same premise as previous test, but ask for more blocks.
//|     // Since the first and second piece are the second-rarest,
//|     // those blocks should be next in line.
//|     for (int run = 0; run < NumRuns; ++run)
//|     {
    { let mut run: i32 = 0; while run < NumRuns {
//|         auto const spans = get_spans(150);
        let spans = get_spans(150);
//|         auto requested = tr_bitfield{ 300 };
        let mut requested = tr_bitfield::new(300);
//|         for (auto const& span : spans)
//|         {
        for span in spans.iter() {
//|             requested.set_span(span.begin, span.end);
            // [deviation: peer_mgr_wishlist_test.700]
            requested.set_span(span.begin as usize, span.end as usize, true);
//|         }
        }
//|         EXPECT_EQ(150U, requested.count());
        EXPECT_EQ!(150, requested.count());
//|         EXPECT_EQ(50U, requested.count(0, 200));
        EXPECT_EQ!(50, requested.count__2(0, 200));
//|         EXPECT_EQ(100U, requested.count(200, 300));
        EXPECT_EQ!(100, requested.count__2(200, 300));
//|     }
        run += 1;
    } }
//| }
});
//|
//| TEST_F(PeerMgrWishlistTest, sentRequestsResortsPiece)
//| {
TEST_F!(PeerMgrWishlistTest, sentRequestsResortsPiece, |this| {
//|     auto const get_spans = [this](size_t n_wanted)
//|     {
    // [deviation: peer_mgr_wishlist_test.710]
    let mut get_spans = |n_wanted: usize| {
//|         auto mediator = MockMediator{ *this };
        let mut mediator = PeerMgrWishlistTest__MockMediator::new(this);
//|
//|         // setup: three pieces, all missing
//|         mediator.block_span_[0] = { 0, 100 };
        mediator.block_span_.borrow_mut().insert(0, tr_block_span_t { begin: 0, end: 100 });
//|         mediator.block_span_[1] = { 100, 200 };
        mediator.block_span_.borrow_mut().insert(1, tr_block_span_t { begin: 100, end: 200 });
//|         mediator.block_span_[2] = { 200, 300 };
        mediator.block_span_.borrow_mut().insert(2, tr_block_span_t { begin: 200, end: 300 });
//|
//|         // peer has all pieces
//|         mediator.piece_replication_[0] = 1;
        mediator.piece_replication_.borrow_mut().insert(0, 1);
//|         mediator.piece_replication_[1] = 1;
        mediator.piece_replication_.borrow_mut().insert(1, 1);
//|         mediator.piece_replication_[2] = 1;
        mediator.piece_replication_.borrow_mut().insert(2, 1);
//|
//|         // and we want everything
//|         for (tr_piece_index_t i = 0; i < mediator.piece_count(); ++i)
//|         {
        { let mut i: tr_piece_index_t = 0; while i < mediator.piece_count() {
//|             mediator.client_wants_piece_.insert(i);
            mediator.client_wants_piece_.borrow_mut().insert(i);
//|         }
            i = i.wrapping_add(1);
        } }
//|
//|         // allow the wishlist to build its cache
//|         auto wishlist = Wishlist{ mediator };
        // The Wishlist keeps a raw pointer to the mediator (D-075(e)); from here on the test reaches the mediator only through this one raw pointer.
        let mediator_ptr: *mut PeerMgrWishlistTest__MockMediator = &raw mut mediator;
        // SAFETY: mediator is live and not moved for the rest of this scope; this is the only `&mut` taken, and the Wishlist stores it as a raw pointer as upstream stores a reference.
        let mut wishlist = Wishlist::new(unsafe { &mut *mediator_ptr });
        // SAFETY: shared reference to the same object through the one raw pointer; only Cell/RefCell fields are written through it, never a plain field or a second `&mut`, so the Wishlist's raw pointer stays valid.
        let med = unsafe { &*mediator_ptr };
//|
//|         // we requested block 0 from someone, the wishlist should resort the
//|         // candidate list cache
//|         sent_request_.emit(nullptr, nullptr, { 0, 1 });
        this.sent_request_.emit((null_mut(), null_mut(), tr_block_span_t { begin: 0, end: 1 }));
//|
//|         return wishlist.next(n_wanted, PeerHasAllPieces);
        return wishlist.next(n_wanted, &mut PeerMgrWishlistTest::PeerHasAllPieces);
//|     };
    };
//|
//|     // wishlist prefers to get pieces completed ASAP, so it
//|     // should pick the ones with the fewest unrequested blocks first.
//|     // NB: when all other things are equal in the wishlist, pieces are
//|     // picked at random so this test -could- pass even if there's a bug.
//|     // So test several times to shake out any randomness
//|     static auto constexpr NumRuns = 1000;
    const NumRuns: i32 = 1000;
//|     for (int run = 0; run < NumRuns; ++run)
//|     {
    { let mut run: i32 = 0; while run < NumRuns {
//|         auto const spans = get_spans(100);
        let spans = get_spans(100);
//|         auto requested = tr_bitfield{ 300 };
        let mut requested = tr_bitfield::new(300);
//|         for (auto const& [begin, end] : spans)
//|         {
        for span in spans.iter() {
// [gap: structured binding over a struct (tr_block_span_t); fields bound by name]
            let tr_block_span_t { begin, end } = *span;
//|             requested.set_span(begin, end);
            // [deviation: peer_mgr_wishlist_test.700]
            requested.set_span(begin as usize, end as usize, true);
//|         }
        }
//|         EXPECT_EQ(100U, requested.count());
        EXPECT_EQ!(100, requested.count());
//|         EXPECT_EQ(99U, requested.count(0, 100));
        EXPECT_EQ!(99, requested.count__2(0, 100));
//|         EXPECT_EQ(1U, requested.count(100, 300));
        EXPECT_EQ!(1, requested.count__2(100, 300));
//|     }
        run += 1;
    } }
//|
//|     // Same premise as previous test, but ask for more blocks.
//|     // Since the first and second piece are the second nearest
//|     // to completion, those blocks should be next in line.
//|     for (int run = 0; run < NumRuns; ++run)
//|     {
    { let mut run: i32 = 0; while run < NumRuns {
//|         auto const spans = get_spans(150);
        let spans = get_spans(150);
//|         auto requested = tr_bitfield{ 300 };
        let mut requested = tr_bitfield::new(300);
//|         for (auto const& [begin, end] : spans)
//|         {
        for span in spans.iter() {
// [gap: structured binding over a struct (tr_block_span_t); fields bound by name]
            let tr_block_span_t { begin, end } = *span;
//|             requested.set_span(begin, end);
            // [deviation: peer_mgr_wishlist_test.700]
            requested.set_span(begin as usize, end as usize, true);
//|         }
        }
//|         EXPECT_EQ(150U, requested.count());
        EXPECT_EQ!(150, requested.count());
//|         EXPECT_EQ(99U, requested.count(0, 100));
        EXPECT_EQ!(99, requested.count__2(0, 100));
//|         EXPECT_EQ(51U, requested.count(100, 300));
        EXPECT_EQ!(51, requested.count__2(100, 300));
//|     }
        run += 1;
    } }
//| }
});
//|

//| TEST_F(PeerMgrWishlistTest, gotBlockResortsPiece)
//| {
TEST_F!(PeerMgrWishlistTest, gotBlockResortsPiece, |this| {
//|     auto const get_spans = [this](size_t n_wanted)
//|     {
    // [deviation: peer_mgr_wishlist_test.711]
    let mut get_spans = |n_wanted: usize| {
//|         auto mediator = MockMediator{ *this };
        let mut mediator = PeerMgrWishlistTest__MockMediator::new(this);
//|
//|         // setup: three pieces, all missing
//|         mediator.block_span_[0] = { 0, 100 };
        mediator.block_span_.borrow_mut().insert(0, tr_block_span_t { begin: 0, end: 100 });
//|         mediator.block_span_[1] = { 100, 200 };
        mediator.block_span_.borrow_mut().insert(1, tr_block_span_t { begin: 100, end: 200 });
//|         mediator.block_span_[2] = { 200, 300 };
        mediator.block_span_.borrow_mut().insert(2, tr_block_span_t { begin: 200, end: 300 });
//|
//|         // peer has all pieces
//|         mediator.piece_replication_[0] = 1;
        mediator.piece_replication_.borrow_mut().insert(0, 1);
//|         mediator.piece_replication_[1] = 1;
        mediator.piece_replication_.borrow_mut().insert(1, 1);
//|         mediator.piece_replication_[2] = 1;
        mediator.piece_replication_.borrow_mut().insert(2, 1);
//|
//|         // and we want everything
//|         for (tr_piece_index_t i = 0; i < mediator.piece_count(); ++i)
//|         {
        { let mut i: tr_piece_index_t = 0; while i < mediator.piece_count() {
//|             mediator.client_wants_piece_.insert(i);
            mediator.client_wants_piece_.borrow_mut().insert(i);
//|         }
            i = i.wrapping_add(1);
        } }
//|
//|         // allow the wishlist to build its cache
//|         auto wishlist = Wishlist{ mediator };
        // The Wishlist keeps a raw pointer to the mediator (D-075(e)); from here on the test reaches the mediator only through this one raw pointer.
        let mediator_ptr: *mut PeerMgrWishlistTest__MockMediator = &raw mut mediator;
        // SAFETY: mediator is live and not moved for the rest of this scope; this is the only `&mut` taken, and the Wishlist stores it as a raw pointer as upstream stores a reference.
        let mut wishlist = Wishlist::new(unsafe { &mut *mediator_ptr });
        // SAFETY: shared reference to the same object through the one raw pointer; only Cell/RefCell fields are written through it, never a plain field or a second `&mut`, so the Wishlist's raw pointer stays valid.
        let med = unsafe { &*mediator_ptr };
//|
//|         // we received block 0 from someone, the wishlist should resort the
//|         // candidate list cache
//|         got_block_.emit(nullptr, 0);
        this.got_block_.emit((null_mut(), 0));
//|
//|         return wishlist.next(n_wanted, PeerHasAllPieces);
        return wishlist.next(n_wanted, &mut PeerMgrWishlistTest::PeerHasAllPieces);
//|     };
    };
//|
//|     // wishlist prefers to get pieces completed ASAP, so it
//|     // should pick the ones with the fewest unrequested blocks first.
//|     // NB: when all other things are equal in the wishlist, pieces are
//|     // picked at random so this test -could- pass even if there's a bug.
//|     // So test several times to shake out any randomness
//|     static auto constexpr NumRuns = 1000;
    const NumRuns: i32 = 1000;
//|     for (int run = 0; run < NumRuns; ++run)
//|     {
    { let mut run: i32 = 0; while run < NumRuns {
//|         auto const spans = get_spans(100);
        let spans = get_spans(100);
//|         auto requested = tr_bitfield{ 300 };
        let mut requested = tr_bitfield::new(300);
//|         for (auto const& [begin, end] : spans)
//|         {
        for span in spans.iter() {
// [gap: structured binding over a struct (tr_block_span_t); fields bound by name]
            let tr_block_span_t { begin, end } = *span;
//|             requested.set_span(begin, end);
            // [deviation: peer_mgr_wishlist_test.700]
            requested.set_span(begin as usize, end as usize, true);
//|         }
        }
//|         EXPECT_EQ(100U, requested.count());
        EXPECT_EQ!(100, requested.count());
//|         EXPECT_EQ(99U, requested.count(0, 100));
        EXPECT_EQ!(99, requested.count__2(0, 100));
//|         EXPECT_EQ(1U, requested.count(100, 300));
        EXPECT_EQ!(1, requested.count__2(100, 300));
//|     }
        run += 1;
    } }
//|
//|     // Same premise as previous test, but ask for more blocks.
//|     // Since the first and second piece are the second nearest
//|     // to completion, those blocks should be next in line.
//|     for (int run = 0; run < NumRuns; ++run)
//|     {
    { let mut run: i32 = 0; while run < NumRuns {
//|         auto const spans = get_spans(150);
        let spans = get_spans(150);
//|         auto requested = tr_bitfield{ 300 };
        let mut requested = tr_bitfield::new(300);
//|         for (auto const& [begin, end] : spans)
//|         {
        for span in spans.iter() {
// [gap: structured binding over a struct (tr_block_span_t); fields bound by name]
            let tr_block_span_t { begin, end } = *span;
//|             requested.set_span(begin, end);
            // [deviation: peer_mgr_wishlist_test.700]
            requested.set_span(begin as usize, end as usize, true);
//|         }
        }
//|         EXPECT_EQ(150U, requested.count());
        EXPECT_EQ!(150, requested.count());
//|         EXPECT_EQ(99U, requested.count(0, 100));
        EXPECT_EQ!(99, requested.count__2(0, 100));
//|         EXPECT_EQ(51U, requested.count(100, 300));
        EXPECT_EQ!(51, requested.count__2(100, 300));
//|     }
        run += 1;
    } }
//| }
});
//|

//| TEST_F(PeerMgrWishlistTest, gotHaveIncrementsReplication)
//| {
TEST_F!(PeerMgrWishlistTest, gotHaveIncrementsReplication, |this| {
//|     auto const get_spans = [this](size_t n_wanted)
//|     {
    // [deviation: peer_mgr_wishlist_test.712]
    let mut get_spans = |n_wanted: usize| {
//|         auto mediator = MockMediator{ *this };
        let mut mediator = PeerMgrWishlistTest__MockMediator::new(this);
//|
//|         // setup: three pieces, all missing
//|         mediator.block_span_[0] = { 0, 100 };
        mediator.block_span_.borrow_mut().insert(0, tr_block_span_t { begin: 0, end: 100 });
//|         mediator.block_span_[1] = { 100, 200 };
        mediator.block_span_.borrow_mut().insert(1, tr_block_span_t { begin: 100, end: 200 });
//|         mediator.block_span_[2] = { 200, 300 };
        mediator.block_span_.borrow_mut().insert(2, tr_block_span_t { begin: 200, end: 300 });
//|
//|         // and we want everything
//|         for (tr_piece_index_t i = 0; i < mediator.piece_count(); ++i)
//|         {
        { let mut i: tr_piece_index_t = 0; while i < mediator.piece_count() {
//|             mediator.client_wants_piece_.insert(i);
            mediator.client_wants_piece_.borrow_mut().insert(i);
//|         }
            i = i.wrapping_add(1);
        } }
//|
//|         // all pieces had the same rarity
//|         mediator.piece_replication_[0] = 2;
        mediator.piece_replication_.borrow_mut().insert(0, 2);
//|         mediator.piece_replication_[1] = 2;
        mediator.piece_replication_.borrow_mut().insert(1, 2);
//|         mediator.piece_replication_[2] = 2;
        mediator.piece_replication_.borrow_mut().insert(2, 2);
//|
//|         // allow the wishlist to build its cache
//|         auto wishlist = Wishlist{ mediator };
        // The Wishlist keeps a raw pointer to the mediator (D-075(e)); from here on the test reaches the mediator only through this one raw pointer.
        let mediator_ptr: *mut PeerMgrWishlistTest__MockMediator = &raw mut mediator;
        // SAFETY: mediator is live and not moved for the rest of this scope; this is the only `&mut` taken, and the Wishlist stores it as a raw pointer as upstream stores a reference.
        let mut wishlist = Wishlist::new(unsafe { &mut *mediator_ptr });
        // SAFETY: shared reference to the same object through the one raw pointer; only Cell/RefCell fields are written through it, never a plain field or a second `&mut`, so the Wishlist's raw pointer stays valid.
        let med = unsafe { &*mediator_ptr };
//|
//|         // a peer sent a "Have" message for the first piece, now the
//|         // first piece should be the least rare piece according to the cache
//|         got_have_.emit(nullptr, 0);
        this.got_have_.emit((null_mut(), 0));
//|
//|         // this is what a real mediator should return at this point:
//|         // mediator.piece_replication_[0] = 3;
//|
//|         return wishlist.next(n_wanted, PeerHasAllPieces);
        return wishlist.next(n_wanted, &mut PeerMgrWishlistTest::PeerHasAllPieces);
//|     };
    };
//|
//|     // wishlist prefers to request rarer pieces, so it
//|     // should pick the ones with the smallest replication.
//|     // NB: when all other things are equal in the wishlist, pieces are
//|     // picked at random so this test -could- pass even if there's a bug.
//|     // So test several times to shake out any randomness
//|     static auto constexpr NumRuns = 1000;
    const NumRuns: i32 = 1000;
//|     for (int run = 0; run < NumRuns; ++run)
//|     {
    { let mut run: i32 = 0; while run < NumRuns {
//|         auto const spans = get_spans(200);
        let spans = get_spans(200);
//|         auto requested = tr_bitfield{ 300 };
        let mut requested = tr_bitfield::new(300);
//|         for (auto const& [begin, end] : spans)
//|         {
        for span in spans.iter() {
// [gap: structured binding over a struct (tr_block_span_t); fields bound by name]
            let tr_block_span_t { begin, end } = *span;
//|             requested.set_span(begin, end);
            // [deviation: peer_mgr_wishlist_test.700]
            requested.set_span(begin as usize, end as usize, true);
//|         }
        }
//|         EXPECT_EQ(200U, requested.count());
        EXPECT_EQ!(200, requested.count());
//|         EXPECT_EQ(0U, requested.count(0, 100));
        EXPECT_EQ!(0, requested.count__2(0, 100));
//|         EXPECT_EQ(200U, requested.count(100, 300));
        EXPECT_EQ!(200, requested.count__2(100, 300));
//|     }
        run += 1;
    } }
//|
//|     // Same premise as previous test, but ask for more blocks.
//|     // Since the first and second piece are the second-rarest,
//|     // those blocks should be next in line.
//|     for (int run = 0; run < NumRuns; ++run)
//|     {
    { let mut run: i32 = 0; while run < NumRuns {
//|         auto const spans = get_spans(250);
        let spans = get_spans(250);
//|         auto requested = tr_bitfield{ 300 };
        let mut requested = tr_bitfield::new(300);
//|         for (auto const& [begin, end] : spans)
//|         {
        for span in spans.iter() {
// [gap: structured binding over a struct (tr_block_span_t); fields bound by name]
            let tr_block_span_t { begin, end } = *span;
//|             requested.set_span(begin, end);
            // [deviation: peer_mgr_wishlist_test.700]
            requested.set_span(begin as usize, end as usize, true);
//|         }
        }
//|         EXPECT_EQ(250U, requested.count());
        EXPECT_EQ!(250, requested.count());
//|         EXPECT_EQ(50U, requested.count(0, 100));
        EXPECT_EQ!(50, requested.count__2(0, 100));
//|         EXPECT_EQ(200U, requested.count(100, 300));
        EXPECT_EQ!(200, requested.count__2(100, 300));
//|     }
        run += 1;
    } }
//| }
});
//|

//| TEST_F(PeerMgrWishlistTest, gotChokeResetsRequestedBlocks)
//| {
TEST_F!(PeerMgrWishlistTest, gotChokeResetsRequestedBlocks, |this| {
//|     auto const get_spans = [this](size_t n_wanted)
//|     {
    // [deviation: peer_mgr_wishlist_test.713]
    let mut get_spans = |n_wanted: usize| {
//|         auto mediator = MockMediator{ *this };
        let mut mediator = PeerMgrWishlistTest__MockMediator::new(this);
//|
//|         // setup: three pieces, all missing
//|         mediator.block_span_[0] = { 0, 100 };
        mediator.block_span_.borrow_mut().insert(0, tr_block_span_t { begin: 0, end: 100 });
//|         mediator.block_span_[1] = { 100, 200 };
        mediator.block_span_.borrow_mut().insert(1, tr_block_span_t { begin: 100, end: 200 });
//|         mediator.block_span_[2] = { 200, 300 };
        mediator.block_span_.borrow_mut().insert(2, tr_block_span_t { begin: 200, end: 300 });
//|
//|         // peers has all pieces
//|         mediator.piece_replication_[0] = 2;
        mediator.piece_replication_.borrow_mut().insert(0, 2);
//|         mediator.piece_replication_[1] = 2;
        mediator.piece_replication_.borrow_mut().insert(1, 2);
//|         mediator.piece_replication_[2] = 2;
        mediator.piece_replication_.borrow_mut().insert(2, 2);
//|
//|         // and we want everything
//|         for (tr_piece_index_t i = 0; i < mediator.piece_count(); ++i)
//|         {
        { let mut i: tr_piece_index_t = 0; while i < mediator.piece_count() {
//|             mediator.client_wants_piece_.insert(i);
            mediator.client_wants_piece_.borrow_mut().insert(i);
//|         }
            i = i.wrapping_add(1);
        } }
//|
//|         // allow the wishlist to build its cache
//|         auto wishlist = Wishlist{ mediator };
        // The Wishlist keeps a raw pointer to the mediator (D-075(e)); from here on the test reaches the mediator only through this one raw pointer.
        let mediator_ptr: *mut PeerMgrWishlistTest__MockMediator = &raw mut mediator;
        // SAFETY: mediator is live and not moved for the rest of this scope; this is the only `&mut` taken, and the Wishlist stores it as a raw pointer as upstream stores a reference.
        let mut wishlist = Wishlist::new(unsafe { &mut *mediator_ptr });
        // SAFETY: shared reference to the same object through the one raw pointer; only Cell/RefCell fields are written through it, never a plain field or a second `&mut`, so the Wishlist's raw pointer stays valid.
        let med = unsafe { &*mediator_ptr };
//|
//|         // we have active requests to the first 250 blocks
//|         sent_request_.emit(nullptr, nullptr, { 0, 250 });
        this.sent_request_.emit((null_mut(), null_mut(), tr_block_span_t { begin: 0, end: 250 }));
//|
//|         // a peer sent a "Choke" message, which cancels some active requests
//|         tr_bitfield requested{ 300 };
        let mut requested = tr_bitfield::new(300);
//|         requested.set_span(0, 10);
        requested.set_span(0, 10, true);
//|         got_choke_.emit(nullptr, requested);
        this.got_choke_.emit((null_mut(), &requested as *const tr_bitfield));
//|
//|         return wishlist.next(n_wanted, PeerHasAllPieces);
        return wishlist.next(n_wanted, &mut PeerMgrWishlistTest::PeerHasAllPieces);
//|     };
    };
//|
//|     // wishlist only picks blocks with no active requests, which are
//|     // [0, 10) and [250, 300).
//|     // NB: when all other things are equal in the wishlist, pieces are
//|     // picked at random so this test -could- pass even if there's a bug.
//|     // So test several times to shake out any randomness
//|     static auto constexpr NumRuns = 1000;
    const NumRuns: i32 = 1000;
//|     for (int run = 0; run < NumRuns; ++run)
//|     {
    { let mut run: i32 = 0; while run < NumRuns {
//|         auto const spans = get_spans(300);
        let spans = get_spans(300);
//|         auto requested = tr_bitfield{ 300 };
        let mut requested = tr_bitfield::new(300);
//|         for (auto const& [begin, end] : spans)
//|         {
        for span in spans.iter() {
// [gap: structured binding over a struct (tr_block_span_t); fields bound by name]
            let tr_block_span_t { begin, end } = *span;
//|             requested.set_span(begin, end);
            // [deviation: peer_mgr_wishlist_test.700]
            requested.set_span(begin as usize, end as usize, true);
//|         }
        }
//|         EXPECT_EQ(60U, requested.count());
        EXPECT_EQ!(60, requested.count());
//|         EXPECT_EQ(10U, requested.count(0, 10));
        EXPECT_EQ!(10, requested.count__2(0, 10));
//|         EXPECT_EQ(0U, requested.count(10, 250));
        EXPECT_EQ!(0, requested.count__2(10, 250));
//|         EXPECT_EQ(50U, requested.count(250, 300));
        EXPECT_EQ!(50, requested.count__2(250, 300));
//|     }
        run += 1;
    } }
//| }
});
//|

//| TEST_F(PeerMgrWishlistTest, gotHaveAllDoesNotAffectOrder)
//| {
TEST_F!(PeerMgrWishlistTest, gotHaveAllDoesNotAffectOrder, |this| {
//|     auto const get_spans = [this](size_t n_wanted)
//|     {
    // [deviation: peer_mgr_wishlist_test.714]
    let mut get_spans = |n_wanted: usize| {
//|         auto mediator = MockMediator{ *this };
        let mut mediator = PeerMgrWishlistTest__MockMediator::new(this);
//|
//|         // setup: three pieces, all missing
//|         mediator.block_span_[0] = { 0, 100 };
        mediator.block_span_.borrow_mut().insert(0, tr_block_span_t { begin: 0, end: 100 });
//|         mediator.block_span_[1] = { 100, 200 };
        mediator.block_span_.borrow_mut().insert(1, tr_block_span_t { begin: 100, end: 200 });
//|         mediator.block_span_[2] = { 200, 300 };
        mediator.block_span_.borrow_mut().insert(2, tr_block_span_t { begin: 200, end: 300 });
//|
//|         // and we want everything
//|         for (tr_piece_index_t i = 0; i < mediator.piece_count(); ++i)
//|         {
        { let mut i: tr_piece_index_t = 0; while i < mediator.piece_count() {
//|             mediator.client_wants_piece_.insert(i);
            mediator.client_wants_piece_.borrow_mut().insert(i);
//|         }
            i = i.wrapping_add(1);
        } }
//|
//|         // all pieces have different rarity
//|         mediator.piece_replication_[0] = 1;
        mediator.piece_replication_.borrow_mut().insert(0, 1);
//|         mediator.piece_replication_[1] = 2;
        mediator.piece_replication_.borrow_mut().insert(1, 2);
//|         mediator.piece_replication_[2] = 3;
        mediator.piece_replication_.borrow_mut().insert(2, 3);
//|
//|         // allow the wishlist to build its cache
//|         auto wishlist = Wishlist{ mediator };
        // The Wishlist keeps a raw pointer to the mediator (D-075(e)); from here on the test reaches the mediator only through this one raw pointer.
        let mediator_ptr: *mut PeerMgrWishlistTest__MockMediator = &raw mut mediator;
        // SAFETY: mediator is live and not moved for the rest of this scope; this is the only `&mut` taken, and the Wishlist stores it as a raw pointer as upstream stores a reference.
        let mut wishlist = Wishlist::new(unsafe { &mut *mediator_ptr });
        // SAFETY: shared reference to the same object through the one raw pointer; only Cell/RefCell fields are written through it, never a plain field or a second `&mut`, so the Wishlist's raw pointer stays valid.
        let med = unsafe { &*mediator_ptr };
//|
//|         // a peer sent a "Have All" message, this should not affect the piece order
//|         got_have_all_.emit(nullptr);
        this.got_have_all_.emit((null_mut(),));
//|
//|         // this is what a real mediator should return at this point:
//|         // mediator.piece_replication_[0] = 2;
//|         // mediator.piece_replication_[1] = 3;
//|         // mediator.piece_replication_[2] = 4;
//|
//|         return wishlist.next(n_wanted, PeerHasAllPieces);
        return wishlist.next(n_wanted, &mut PeerMgrWishlistTest::PeerHasAllPieces);
//|     };
    };
//|
//|     // wishlist prefers to request rarer pieces, so it
//|     // should pick the ones with the smallest replication.
//|     // NB: when all other things are equal in the wishlist, pieces are
//|     // picked at random so this test -could- pass even if there's a bug.
//|     // So test several times to shake out any randomness
//|     static auto constexpr NumRuns = 1000;
    const NumRuns: i32 = 1000;
//|     for (int run = 0; run < NumRuns; ++run)
//|     {
    { let mut run: i32 = 0; while run < NumRuns {
//|         auto const spans = get_spans(150);
        let spans = get_spans(150);
//|         auto requested = tr_bitfield{ 300 };
        let mut requested = tr_bitfield::new(300);
//|         for (auto const& [begin, end] : spans)
//|         {
        for span in spans.iter() {
// [gap: structured binding over a struct (tr_block_span_t); fields bound by name]
            let tr_block_span_t { begin, end } = *span;
//|             requested.set_span(begin, end);
            // [deviation: peer_mgr_wishlist_test.700]
            requested.set_span(begin as usize, end as usize, true);
//|         }
        }
//|         EXPECT_EQ(150U, requested.count());
        EXPECT_EQ!(150, requested.count());
//|         EXPECT_EQ(100U, requested.count(0, 100));
        EXPECT_EQ!(100, requested.count__2(0, 100));
//|         EXPECT_EQ(50U, requested.count(100, 200));
        EXPECT_EQ!(50, requested.count__2(100, 200));
//|         EXPECT_EQ(0U, requested.count(200, 300));
        EXPECT_EQ!(0, requested.count__2(200, 300));
//|     }
        run += 1;
    } }
//|
//|     // Same premise as previous test, but ask for more blocks.
//|     for (int run = 0; run < NumRuns; ++run)
//|     {
    { let mut run: i32 = 0; while run < NumRuns {
//|         auto const spans = get_spans(250);
        let spans = get_spans(250);
//|         auto requested = tr_bitfield{ 300 };
        let mut requested = tr_bitfield::new(300);
//|         for (auto const& [begin, end] : spans)
//|         {
        for span in spans.iter() {
// [gap: structured binding over a struct (tr_block_span_t); fields bound by name]
            let tr_block_span_t { begin, end } = *span;
//|             requested.set_span(begin, end);
            // [deviation: peer_mgr_wishlist_test.700]
            requested.set_span(begin as usize, end as usize, true);
//|         }
        }
//|         EXPECT_EQ(250U, requested.count());
        EXPECT_EQ!(250, requested.count());
//|         EXPECT_EQ(200U, requested.count(0, 200));
        EXPECT_EQ!(200, requested.count__2(0, 200));
//|         EXPECT_EQ(50U, requested.count(200, 300));
        EXPECT_EQ!(50, requested.count__2(200, 300));
//|     }
        run += 1;
    } }
//| }
});
//|

//| TEST_F(PeerMgrWishlistTest, gotRejectResetsBlock)
//| {
TEST_F!(PeerMgrWishlistTest, gotRejectResetsBlock, |this| {
//|     auto const get_spans = [this](size_t n_wanted)
//|     {
    // [deviation: peer_mgr_wishlist_test.715]
    let mut get_spans = |n_wanted: usize| {
//|         auto mediator = MockMediator{ *this };
        let mut mediator = PeerMgrWishlistTest__MockMediator::new(this);
//|
//|         // setup: three pieces, all missing
//|         mediator.block_span_[0] = { 0, 100 };
        mediator.block_span_.borrow_mut().insert(0, tr_block_span_t { begin: 0, end: 100 });
//|         mediator.block_span_[1] = { 100, 200 };
        mediator.block_span_.borrow_mut().insert(1, tr_block_span_t { begin: 100, end: 200 });
//|         mediator.block_span_[2] = { 200, 300 };
        mediator.block_span_.borrow_mut().insert(2, tr_block_span_t { begin: 200, end: 300 });
//|
//|         // peers has all pieces
//|         mediator.piece_replication_[0] = 2;
        mediator.piece_replication_.borrow_mut().insert(0, 2);
//|         mediator.piece_replication_[1] = 2;
        mediator.piece_replication_.borrow_mut().insert(1, 2);
//|         mediator.piece_replication_[2] = 2;
        mediator.piece_replication_.borrow_mut().insert(2, 2);
//|
//|         // and we want everything
//|         for (tr_piece_index_t i = 0; i < mediator.piece_count(); ++i)
//|         {
        { let mut i: tr_piece_index_t = 0; while i < mediator.piece_count() {
//|             mediator.client_wants_piece_.insert(i);
            mediator.client_wants_piece_.borrow_mut().insert(i);
//|         }
            i = i.wrapping_add(1);
        } }
//|
//|         // allow the wishlist to build its cache
//|         auto wishlist = Wishlist{ mediator };
        // The Wishlist keeps a raw pointer to the mediator (D-075(e)); from here on the test reaches the mediator only through this one raw pointer.
        let mediator_ptr: *mut PeerMgrWishlistTest__MockMediator = &raw mut mediator;
        // SAFETY: mediator is live and not moved for the rest of this scope; this is the only `&mut` taken, and the Wishlist stores it as a raw pointer as upstream stores a reference.
        let mut wishlist = Wishlist::new(unsafe { &mut *mediator_ptr });
        // SAFETY: shared reference to the same object through the one raw pointer; only Cell/RefCell fields are written through it, never a plain field or a second `&mut`, so the Wishlist's raw pointer stays valid.
        let med = unsafe { &*mediator_ptr };
//|
//|         // we have active requests to the first 250 blocks
//|         sent_request_.emit(nullptr, nullptr, { 0, 250 });
        this.sent_request_.emit((null_mut(), null_mut(), tr_block_span_t { begin: 0, end: 250 }));
//|
//|         // a peer sent some "Reject" messages, which cancels active requests
//|         auto rejected_bitfield = tr_bitfield{ 300 };
        let mut rejected_bitfield = tr_bitfield::new(300);
//|         for (tr_block_index_t i = 0, n = tr_rand_int(250U); i <= n; ++i)
//|         {
        { let mut i: tr_block_index_t = 0; let n: tr_block_index_t = tr_rand_int(250); while i <= n {
//|             auto const block = tr_rand_int(250U);
            let block: tr_block_index_t = tr_rand_int(250);
//|             rejected_bitfield.set(block);
            // [deviation: peer_mgr_wishlist_test.700]
            rejected_bitfield.set(block as usize, true);
//|             got_reject_.emit(nullptr, nullptr, block);
            this.got_reject_.emit((null_mut(), null_mut(), block));
//|         }
            i = i.wrapping_add(1);
        } }
//|
//|         return std::pair{ wishlist.next(n_wanted, PeerHasAllPieces), std::move(rejected_bitfield) };
        return (wishlist.next(n_wanted, &mut PeerMgrWishlistTest::PeerHasAllPieces), rejected_bitfield);
//|     };
    };
//|
//|     // wishlist only picks blocks with no active requests, which are
//|     // [250, 300) and some other random blocks.
//|     // NB: when all other things are equal in the wishlist, pieces are
//|     // picked at random so this test -could- pass even if there's a bug.
//|     // So test several times to shake out any randomness
//|     static auto constexpr NumRuns = 1000;
    const NumRuns: i32 = 1000;
//|     for (int run = 0; run < NumRuns; ++run)
//|     {
    { let mut run: i32 = 0; while run < NumRuns {
//|         auto const [spans, expected] = get_spans(300);
        let (spans, expected) = get_spans(300);
//|         auto requested = tr_bitfield{ 300 };
        let mut requested = tr_bitfield::new(300);
//|         for (auto const& [begin, end] : spans)
//|         {
        for span in spans.iter() {
// [gap: structured binding over a struct (tr_block_span_t); fields bound by name]
            let tr_block_span_t { begin, end } = *span;
//|             requested.set_span(begin, end);
            // [deviation: peer_mgr_wishlist_test.700]
            requested.set_span(begin as usize, end as usize, true);
//|         }
        }
//|         EXPECT_EQ(50U + expected.count(), requested.count());
        EXPECT_EQ!(50 + expected.count(), requested.count());
//|         EXPECT_EQ(50U, requested.count(250, 300));
        EXPECT_EQ!(50, requested.count__2(250, 300));
//|         for (tr_block_index_t i = 0; i < 250; ++i)
//|         {
        { let mut i: tr_block_index_t = 0; while i < 250 {
//|             EXPECT_EQ(expected.test(i), requested.test(i));
            // [deviation: peer_mgr_wishlist_test.700]
            EXPECT_EQ!(expected.test(i as usize), requested.test(i as usize));
//|         }
            i = i.wrapping_add(1);
        } }
//|     }
        run += 1;
    } }
//| }
});
//|

//| TEST_F(PeerMgrWishlistTest, gotRejectResortsPiece)
//| {
TEST_F!(PeerMgrWishlistTest, gotRejectResortsPiece, |this| {
//|     auto const get_spans = [this](size_t n_wanted)
//|     {
    // [deviation: peer_mgr_wishlist_test.716]
    let mut get_spans = |n_wanted: usize| {
//|         auto mediator = MockMediator{ *this };
        let mut mediator = PeerMgrWishlistTest__MockMediator::new(this);
//|
//|         // setup: two pieces, all missing
//|         mediator.block_span_[0] = { 0, 100 };
        mediator.block_span_.borrow_mut().insert(0, tr_block_span_t { begin: 0, end: 100 });
//|         mediator.block_span_[1] = { 100, 200 };
        mediator.block_span_.borrow_mut().insert(1, tr_block_span_t { begin: 100, end: 200 });
//|
//|         // peers has all pieces
//|         mediator.piece_replication_[0] = 2;
        mediator.piece_replication_.borrow_mut().insert(0, 2);
//|         mediator.piece_replication_[1] = 2;
        mediator.piece_replication_.borrow_mut().insert(1, 2);
//|
//|         // and we want everything
//|         mediator.client_wants_piece_.insert(0);
        mediator.client_wants_piece_.borrow_mut().insert(0);
//|         mediator.client_wants_piece_.insert(1);
        mediator.client_wants_piece_.borrow_mut().insert(1);
//|
//|         // allow the wishlist to build its cache
// [deviation: peer_mgr_wishlist_test.300]
        let random_piece: tr_piece_index_t = tr_rand_int(2);
// [deviation: peer_mgr_wishlist_test.300]
        let reject_block: tr_block_index_t = mediator.block_span_.borrow()[&random_piece].begin;
//|         auto wishlist = Wishlist{ mediator };
        // The Wishlist keeps a raw pointer to the mediator (D-075(e)); from here on the test reaches the mediator only through this one raw pointer.
        let mediator_ptr: *mut PeerMgrWishlistTest__MockMediator = &raw mut mediator;
        // SAFETY: mediator is live and not moved for the rest of this scope; this is the only `&mut` taken, and the Wishlist stores it as a raw pointer as upstream stores a reference.
        let mut wishlist = Wishlist::new(unsafe { &mut *mediator_ptr });
        // SAFETY: shared reference to the same object through the one raw pointer; only Cell/RefCell fields are written through it, never a plain field or a second `&mut`, so the Wishlist's raw pointer stays valid.
        let med = unsafe { &*mediator_ptr };
//|
//|         // we have active requests to the first 50 blocks of each piece
//|         sent_request_.emit(nullptr, nullptr, { 0, 50 });
        this.sent_request_.emit((null_mut(), null_mut(), tr_block_span_t { begin: 0, end: 50 }));
//|         sent_request_.emit(nullptr, nullptr, { 100, 150 });
        this.sent_request_.emit((null_mut(), null_mut(), tr_block_span_t { begin: 100, end: 150 }));
//|
//|         // a peer sent a "Reject" messages, which cancels active requests
//|         auto const random_piece = tr_rand_int(2U);
//|         got_reject_.emit(nullptr, nullptr, mediator.block_span_[random_piece].begin);
        this.got_reject_.emit((null_mut(), null_mut(), reject_block));
//|
//|         return std::pair{ wishlist.next(n_wanted, PeerHasAllPieces), 1U - random_piece };
        return (wishlist.next(n_wanted, &mut PeerMgrWishlistTest::PeerHasAllPieces), 1 - random_piece);
//|     };
    };
//|
//|     // wishlist prioritises pieces that have fewer unrequested blocks.
//|     // NB: when all other things are equal in the wishlist, pieces are
//|     // picked at random so this test -could- pass even if there's a bug.
//|     // So test several times to shake out any randomness
//|     static auto constexpr NumRuns = 1000;
    const NumRuns: i32 = 1000;
//|     for (int run = 0; run < NumRuns; ++run)
//|     {
    { let mut run: i32 = 0; while run < NumRuns {
//|         auto const [spans, expected_piece] = get_spans(1);
        let (spans, expected_piece) = get_spans(1);
//|         auto requested = tr_bitfield{ 200 };
        let mut requested = tr_bitfield::new(200);
//|         for (auto const& [begin, end] : spans)
//|         {
        for span in spans.iter() {
// [gap: structured binding over a struct (tr_block_span_t); fields bound by name]
            let tr_block_span_t { begin, end } = *span;
//|             requested.set_span(begin, end);
            // [deviation: peer_mgr_wishlist_test.700]
            requested.set_span(begin as usize, end as usize, true);
//|         }
        }
//|         EXPECT_EQ(1U, requested.count());
        EXPECT_EQ!(1, requested.count());
//|         EXPECT_TRUE(requested.test((expected_piece * 100U) + 50U));
        // [deviation: peer_mgr_wishlist_test.700]
        EXPECT_TRUE!(requested.test(((expected_piece as usize) * 100) + 50));
//|     }
        run += 1;
    } }
//| }
});
//|
//| TEST_F(PeerMgrWishlistTest, sentCancelResetsBlocks)
//| {
TEST_F!(PeerMgrWishlistTest, sentCancelResetsBlocks, |this| {
//|     auto const get_spans = [this](size_t n_wanted)
//|     {
// [deviation: peer_mgr_wishlist_test.400]
    let mut get_spans = |n_wanted: usize| {
//|         auto mediator = MockMediator{ *this };
        let mut mediator = PeerMgrWishlistTest__MockMediator::new(this);
//|
//|         // setup: three pieces, all missing
//|         mediator.block_span_[0] = { 0, 100 };
        mediator.block_span_.borrow_mut().insert(0, tr_block_span_t { begin: 0, end: 100 });
//|         mediator.block_span_[1] = { 100, 200 };
        mediator.block_span_.borrow_mut().insert(1, tr_block_span_t { begin: 100, end: 200 });
//|         mediator.block_span_[2] = { 200, 300 };
        mediator.block_span_.borrow_mut().insert(2, tr_block_span_t { begin: 200, end: 300 });
//|
//|         // peers has all pieces
//|         mediator.piece_replication_[0] = 2;
        mediator.piece_replication_.borrow_mut().insert(0, 2);
//|         mediator.piece_replication_[1] = 2;
        mediator.piece_replication_.borrow_mut().insert(1, 2);
//|         mediator.piece_replication_[2] = 2;
        mediator.piece_replication_.borrow_mut().insert(2, 2);
//|
//|         // and we want everything
//|         for (tr_piece_index_t i = 0; i < mediator.piece_count(); ++i)
//|         {
        { let mut i: tr_piece_index_t = 0; while i < mediator.piece_count() {
//|             mediator.client_wants_piece_.insert(i);
            mediator.client_wants_piece_.borrow_mut().insert(i);
//|         }
            i = i.wrapping_add(1);
        } }
//|
//|         // allow the wishlist to build its cache
//|         auto wishlist = Wishlist{ mediator };
        // The Wishlist keeps a raw pointer to the mediator (D-075(e)); from here on the test reaches the mediator only through this one raw pointer.
        let mediator_ptr: *mut PeerMgrWishlistTest__MockMediator = &raw mut mediator;
        // SAFETY: mediator is live and not moved for the rest of this scope; this is the only `&mut` taken, and the Wishlist stores it as a raw pointer as upstream stores a reference.
        let mut wishlist = Wishlist::new(unsafe { &mut *mediator_ptr });
        // SAFETY: shared reference to the same object through the one raw pointer; only Cell/RefCell fields are written through it, never a plain field or a second `&mut`, so the Wishlist's raw pointer stays valid.
        let med = unsafe { &*mediator_ptr };
//|
//|         // we have active requests to the first 250 blocks
//|         sent_request_.emit(nullptr, nullptr, { 0, 250 });
        this.sent_request_.emit((null_mut(), null_mut(), tr_block_span_t { begin: 0, end: 250 }));
//|
//|         // we sent some "Cancel" messages
//|         auto cancelled_bitfield = tr_bitfield{ 300 };
        let mut cancelled_bitfield = tr_bitfield::new(300);
//|         for (tr_block_index_t i = 0, n = tr_rand_int(250U); i <= n; ++i)
//|         {
        { let mut i: tr_block_index_t = 0; let n: tr_block_index_t = tr_rand_int(250); while i <= n {
//|             auto const block = tr_rand_int(250U);
            let block: tr_block_index_t = tr_rand_int(250);
//|             cancelled_bitfield.set(block);
            // [deviation: peer_mgr_wishlist_test.700]
            cancelled_bitfield.set(block as usize, true);
//|             sent_cancel_.emit(nullptr, nullptr, block);
            this.sent_cancel_.emit((null_mut(), null_mut(), block));
//|         }
            i = i.wrapping_add(1);
        } }
//|
//|         return std::pair{ wishlist.next(n_wanted, PeerHasAllPieces), std::move(cancelled_bitfield) };
        return (wishlist.next(n_wanted, &mut PeerMgrWishlistTest::PeerHasAllPieces), cancelled_bitfield);
//|     };
    };
//|
//|     // wishlist only picks blocks with no active requests, which are
//|     // [250, 300) and some other random blocks.
//|     // NB: when all other things are equal in the wishlist, pieces are
//|     // picked at random so this test -could- pass even if there's a bug.
//|     // So test several times to shake out any randomness
//|     static auto constexpr NumRuns = 1000;
    const NumRuns: i32 = 1000;
//|     for (int run = 0; run < NumRuns; ++run)
//|     {
    { let mut run: i32 = 0; while run < NumRuns {
//|         auto const [spans, expected] = get_spans(300);
        let (spans, expected) = get_spans(300);
//|         auto requested = tr_bitfield{ 300 };
        let mut requested = tr_bitfield::new(300);
//|         for (auto const& [begin, end] : spans)
//|         {
        for span in spans.iter() {
// [gap: structured binding over a struct (tr_block_span_t); fields bound by name]
            let tr_block_span_t { begin, end } = *span;
//|             requested.set_span(begin, end);
            // [deviation: peer_mgr_wishlist_test.700]
            requested.set_span(begin as usize, end as usize, true);
//|         }
        }
//|         EXPECT_EQ(50U + expected.count(), requested.count());
        EXPECT_EQ!(50 + expected.count(), requested.count());
//|         EXPECT_EQ(50U, requested.count(250, 300));
        EXPECT_EQ!(50, requested.count__2(250, 300));
//|         for (tr_block_index_t i = 0; i < 250; ++i)
//|         {
        { let mut i: tr_block_index_t = 0; while i < 250 {
//|             EXPECT_EQ(expected.test(i), requested.test(i));
            // [deviation: peer_mgr_wishlist_test.700]
            EXPECT_EQ!(expected.test(i as usize), requested.test(i as usize));
//|         }
            i = i.wrapping_add(1);
        } }
//|     }
        run += 1;
    } }
//| }
});
//|
//| TEST_F(PeerMgrWishlistTest, doesNotRequestBlockAfterBlockCompleted)
//| {
TEST_F!(PeerMgrWishlistTest, doesNotRequestBlockAfterBlockCompleted, |this| {
//|     auto const get_spans = [this](size_t n_wanted)
//|     {
// [deviation: peer_mgr_wishlist_test.401]
    let mut get_spans = |n_wanted: usize| {
//|         auto mediator = MockMediator{ *this };
        let mut mediator = PeerMgrWishlistTest__MockMediator::new(this);
//|
//|         // setup: three pieces, all missing
//|         mediator.block_span_[0] = { 0, 100 };
        mediator.block_span_.borrow_mut().insert(0, tr_block_span_t { begin: 0, end: 100 });
//|         mediator.block_span_[1] = { 100, 200 };
        mediator.block_span_.borrow_mut().insert(1, tr_block_span_t { begin: 100, end: 200 });
//|         mediator.block_span_[2] = { 200, 300 };
        mediator.block_span_.borrow_mut().insert(2, tr_block_span_t { begin: 200, end: 300 });
//|
//|         // peers has all pieces
//|         mediator.piece_replication_[0] = 2;
        mediator.piece_replication_.borrow_mut().insert(0, 2);
//|         mediator.piece_replication_[1] = 2;
        mediator.piece_replication_.borrow_mut().insert(1, 2);
//|         mediator.piece_replication_[2] = 2;
        mediator.piece_replication_.borrow_mut().insert(2, 2);
//|
//|         // and we want everything
//|         for (tr_piece_index_t i = 0; i < mediator.piece_count(); ++i)
//|         {
        { let mut i: tr_piece_index_t = 0; while i < mediator.piece_count() {
//|             mediator.client_wants_piece_.insert(i);
            mediator.client_wants_piece_.borrow_mut().insert(i);
//|         }
            i = i.wrapping_add(1);
        } }
//|
//|         // allow the wishlist to build its cache
//|         auto wishlist = Wishlist{ mediator };
        // The Wishlist keeps a raw pointer to the mediator (D-075(e)); from here on the test reaches the mediator only through this one raw pointer.
        let mediator_ptr: *mut PeerMgrWishlistTest__MockMediator = &raw mut mediator;
        // SAFETY: mediator is live and not moved for the rest of this scope; this is the only `&mut` taken, and the Wishlist stores it as a raw pointer as upstream stores a reference.
        let mut wishlist = Wishlist::new(unsafe { &mut *mediator_ptr });
        // SAFETY: shared reference to the same object through the one raw pointer; only Cell/RefCell fields are written through it, never a plain field or a second `&mut`, so the Wishlist's raw pointer stays valid.
        let med = unsafe { &*mediator_ptr };
//|
//|         // we sent "Request" messages
//|         sent_request_.emit(nullptr, nullptr, { 0, 120 });
        this.sent_request_.emit((null_mut(), null_mut(), tr_block_span_t { begin: 0, end: 120 }));
//|
//|         return wishlist.next(n_wanted, PeerHasAllPieces);
        return wishlist.next(n_wanted, &mut PeerMgrWishlistTest::PeerHasAllPieces);
//|     };
    };
//|
//|     // wishlist only picks blocks with no active requests, which are
//|     // [0, 120).
//|     // NB: when all other things are equal in the wishlist, pieces are
//|     // picked at random so this test -could- pass even if there's a bug.
//|     // So test several times to shake out any randomness
//|     static auto constexpr NumRuns = 1000;
    const NumRuns: i32 = 1000;
//|     for (int run = 0; run < NumRuns; ++run)
//|     {
    { let mut run: i32 = 0; while run < NumRuns {
//|         auto const spans = get_spans(300);
        let spans = get_spans(300);
//|         auto requested = tr_bitfield{ 300 };
        let mut requested = tr_bitfield::new(300);
//|         for (auto const& [begin, end] : spans)
//|         {
        for span in spans.iter() {
// [gap: structured binding over a struct (tr_block_span_t); fields bound by name]
            let tr_block_span_t { begin, end } = *span;
//|             requested.set_span(begin, end);
            // [deviation: peer_mgr_wishlist_test.700]
            requested.set_span(begin as usize, end as usize, true);
//|         }
        }
//|         EXPECT_EQ(180U, requested.count());
        EXPECT_EQ!(180, requested.count());
//|         EXPECT_EQ(0U, requested.count(0, 120));
        EXPECT_EQ!(0, requested.count__2(0, 120));
//|         EXPECT_EQ(180U, requested.count(120, 300));
        EXPECT_EQ!(180, requested.count__2(120, 300));
//|     }
        run += 1;
    } }
//| }
});
//|
//| TEST_F(PeerMgrWishlistTest, doesNotRequestPieceAfterPieceCompleted)
//| {
TEST_F!(PeerMgrWishlistTest, doesNotRequestPieceAfterPieceCompleted, |this| {
//|     auto mediator = MockMediator{ *this };
    let mut mediator = PeerMgrWishlistTest__MockMediator::new(this);
//|
//|     // setup: three pieces, piece 0 is nearly complete
//|     mediator.block_span_[0] = { 0, 100 };
    mediator.block_span_.borrow_mut().insert(0, tr_block_span_t { begin: 0, end: 100 });
//|     mediator.block_span_[1] = { 100, 200 };
    mediator.block_span_.borrow_mut().insert(1, tr_block_span_t { begin: 100, end: 200 });
//|     mediator.block_span_[2] = { 200, 300 };
    mediator.block_span_.borrow_mut().insert(2, tr_block_span_t { begin: 200, end: 300 });
//|
//|     // peer has all pieces
//|     mediator.piece_replication_[0] = 1;
    mediator.piece_replication_.borrow_mut().insert(0, 1);
//|     mediator.piece_replication_[1] = 1;
    mediator.piece_replication_.borrow_mut().insert(1, 1);
//|     mediator.piece_replication_[2] = 1;
    mediator.piece_replication_.borrow_mut().insert(2, 1);
//|
//|     // and we want everything
//|     for (tr_piece_index_t i = 0; i < mediator.piece_count(); ++i)
//|     {
    { let mut i: tr_piece_index_t = 0; while i < mediator.piece_count() {
//|         mediator.client_wants_piece_.insert(i);
        mediator.client_wants_piece_.borrow_mut().insert(i);
//|     }
        i = i.wrapping_add(1);
    } }
//|
//|     // allow the wishlist to build its cache, it should have all 3 pieces
//|     // at this point
//|     auto wishlist = Wishlist{ mediator };
    // The Wishlist keeps a raw pointer to the mediator (D-075(e)); from here on the test reaches the mediator only through this one raw pointer.
    let mediator_ptr: *mut PeerMgrWishlistTest__MockMediator = &raw mut mediator;
    // SAFETY: mediator is live and not moved for the rest of this scope; this is the only `&mut` taken, and the Wishlist stores it as a raw pointer as upstream stores a reference.
    let mut wishlist = Wishlist::new(unsafe { &mut *mediator_ptr });
    // SAFETY: shared reference to the same object through the one raw pointer; only Cell/RefCell fields are written through it, never a plain field or a second `&mut`, so the Wishlist's raw pointer stays valid.
    let med = unsafe { &*mediator_ptr };
//|
//|     // we just completed piece 0
//|     sent_request_.emit(nullptr, nullptr, mediator.block_span_[0]);
    this.sent_request_.emit((null_mut(), null_mut(), med.block_span_.borrow()[&0]));
//|     for (auto [block, end] = mediator.block_span_[0]; block < end; ++block)
//|     {
// [gap: structured binding over a struct (tr_block_span_t); fields bound by name]
    { let tr_block_span_t { begin: mut block, end } = med.block_span_.borrow()[&0]; while block < end {
//|         mediator.client_has_block_.insert(block);
        med.client_has_block_.borrow_mut().insert(block);
//|         got_block_.emit(nullptr, block);
        this.got_block_.emit((null_mut(), block));
//|     }
        block = block.wrapping_add(1);
    } }
//|     mediator.client_has_piece_.insert(0);
    med.client_has_piece_.borrow_mut().insert(0);
//|     piece_completed_.emit(nullptr, 0);
    this.piece_completed_.emit((null_mut(), 0));
//|
//|     // receiving a "piece_completed" signal removes the piece from the
//|     // wishlist's cache, its blocks should not be in the return set.
//|     auto const spans = wishlist.next(10, PeerHasAllPieces);
    let spans = wishlist.next(10, &mut PeerMgrWishlistTest::PeerHasAllPieces);
//|     auto requested = tr_bitfield{ 300 };
    let mut requested = tr_bitfield::new(300);
//|     for (auto const& [begin, end] : spans)
//|     {
    for span in spans.iter() {
// [gap: structured binding over a struct (tr_block_span_t); fields bound by name]
        let tr_block_span_t { begin, end } = *span;
//|         requested.set_span(begin, end);
        // [deviation: peer_mgr_wishlist_test.700]
        requested.set_span(begin as usize, end as usize, true);
//|     }
    }
//|     EXPECT_EQ(10U, requested.count());
    EXPECT_EQ!(10, requested.count());
//|     EXPECT_EQ(0U, requested.count(0, 100));
    EXPECT_EQ!(0, requested.count__2(0, 100));
//|     EXPECT_EQ(10U, requested.count(100, 300));
    EXPECT_EQ!(10, requested.count__2(100, 300));
//| }
});
//|
//| TEST_F(PeerMgrWishlistTest, settingPriorityResortsCandidates)
//| {
TEST_F!(PeerMgrWishlistTest, settingPriorityResortsCandidates, |this| {
//|     auto const get_spans = [this](size_t n_wanted)
//|     {
// [deviation: peer_mgr_wishlist_test.402]
    let mut get_spans = |n_wanted: usize| {
//|         auto mediator = MockMediator{ *this };
        let mut mediator = PeerMgrWishlistTest__MockMediator::new(this);
//|
//|         // setup: three pieces, all missing
//|         mediator.block_span_[0] = { 0, 100 };
        mediator.block_span_.borrow_mut().insert(0, tr_block_span_t { begin: 0, end: 100 });
//|         mediator.block_span_[1] = { 100, 200 };
        mediator.block_span_.borrow_mut().insert(1, tr_block_span_t { begin: 100, end: 200 });
//|         mediator.block_span_[2] = { 200, 300 };
        mediator.block_span_.borrow_mut().insert(2, tr_block_span_t { begin: 200, end: 300 });
//|
//|         // peer has all pieces
//|         mediator.piece_replication_[0] = 1;
        mediator.piece_replication_.borrow_mut().insert(0, 1);
//|         mediator.piece_replication_[1] = 1;
        mediator.piece_replication_.borrow_mut().insert(1, 1);
//|         mediator.piece_replication_[2] = 1;
        mediator.piece_replication_.borrow_mut().insert(2, 1);
//|
//|         // and we want everything
//|         for (tr_piece_index_t i = 0; i < mediator.piece_count(); ++i)
//|         {
        { let mut i: tr_piece_index_t = 0; while i < mediator.piece_count() {
//|             mediator.client_wants_piece_.insert(i);
            mediator.client_wants_piece_.borrow_mut().insert(i);
//|         }
            i = i.wrapping_add(1);
        } }
//|
//|         // allow the wishlist to build its cache
//|         auto wishlist = Wishlist{ mediator };
        // The Wishlist keeps a raw pointer to the mediator (D-075(e)); from here on the test reaches the mediator only through this one raw pointer.
        let mediator_ptr: *mut PeerMgrWishlistTest__MockMediator = &raw mut mediator;
        // SAFETY: mediator is live and not moved for the rest of this scope; this is the only `&mut` taken, and the Wishlist stores it as a raw pointer as upstream stores a reference.
        let mut wishlist = Wishlist::new(unsafe { &mut *mediator_ptr });
        // SAFETY: shared reference to the same object through the one raw pointer; only Cell/RefCell fields are written through it, never a plain field or a second `&mut`, so the Wishlist's raw pointer stays valid.
        let med = unsafe { &*mediator_ptr };
//|
//|         // a file priority changed, the cache should be rebuilt.
//|         // let's say the file was in piece 1
//|         mediator.piece_priority_[1] = TR_PRI_HIGH;
        med.piece_priority_.borrow_mut().insert(1, TR_PRI_HIGH);
//|         priority_changed_.emit(nullptr, nullptr, 0U, TR_PRI_HIGH);
        this.priority_changed_.emit((null_mut(), null(), 0, TR_PRI_HIGH));
//|
//|         return wishlist.next(n_wanted, PeerHasAllPieces);
        return wishlist.next(n_wanted, &mut PeerMgrWishlistTest::PeerHasAllPieces);
//|     };
    };
//|
//|     // wishlist should pick the high priority piece's blocks first.
//|     //
//|     // NB: when all other things are equal in the wishlist, pieces are
//|     // picked at random so this test -could- pass even if there's a bug.
//|     // So test several times to shake out any randomness
//|     static auto constexpr NumRuns = 1000;
    const NumRuns: i32 = 1000;
//|     for (int run = 0; run < NumRuns; ++run)
//|     {
    { let mut run: i32 = 0; while run < NumRuns {
//|         auto const spans = get_spans(10);
        let spans = get_spans(10);
//|         auto requested = tr_bitfield{ 300 };
        let mut requested = tr_bitfield::new(300);
//|         for (auto const& [begin, end] : spans)
//|         {
        for span in spans.iter() {
// [gap: structured binding over a struct (tr_block_span_t); fields bound by name]
            let tr_block_span_t { begin, end } = *span;
//|             requested.set_span(begin, end);
            // [deviation: peer_mgr_wishlist_test.700]
            requested.set_span(begin as usize, end as usize, true);
//|         }
        }
//|         EXPECT_EQ(10U, requested.count());
        EXPECT_EQ!(10, requested.count());
//|         EXPECT_EQ(0U, requested.count(0, 100));
        EXPECT_EQ!(0, requested.count__2(0, 100));
//|         EXPECT_EQ(10U, requested.count(100, 200));
        EXPECT_EQ!(10, requested.count__2(100, 200));
//|         EXPECT_EQ(0U, requested.count(200, 300));
        EXPECT_EQ!(0, requested.count__2(200, 300));
//|     }
        run += 1;
    } }
//| }
});
//|
//| TEST_F(PeerMgrWishlistTest, settingSequentialDownloadResortsCandidates)
//| {
TEST_F!(PeerMgrWishlistTest, settingSequentialDownloadResortsCandidates, |this| {
//|     auto const get_spans = [this](size_t n_wanted)
//|     {
// [deviation: peer_mgr_wishlist_test.403]
    let mut get_spans = |n_wanted: usize| {
//|         auto mediator = MockMediator{ *this };
        let mut mediator = PeerMgrWishlistTest__MockMediator::new(this);
//|
//|         // setup: three pieces, all missing
//|         mediator.block_span_[0] = { 0, 100 };
        mediator.block_span_.borrow_mut().insert(0, tr_block_span_t { begin: 0, end: 100 });
//|         mediator.block_span_[1] = { 100, 200 };
        mediator.block_span_.borrow_mut().insert(1, tr_block_span_t { begin: 100, end: 200 });
//|         mediator.block_span_[2] = { 200, 300 };
        mediator.block_span_.borrow_mut().insert(2, tr_block_span_t { begin: 200, end: 300 });
//|
//|         // peer has all pieces
//|         mediator.piece_replication_[0] = 1;
        mediator.piece_replication_.borrow_mut().insert(0, 1);
//|         mediator.piece_replication_[1] = 1;
        mediator.piece_replication_.borrow_mut().insert(1, 1);
//|         mediator.piece_replication_[2] = 1;
        mediator.piece_replication_.borrow_mut().insert(2, 1);
//|
//|         // and we want everything
//|         for (tr_piece_index_t i = 0; i < mediator.piece_count(); ++i)
//|         {
        { let mut i: tr_piece_index_t = 0; while i < mediator.piece_count() {
//|             mediator.client_wants_piece_.insert(i);
            mediator.client_wants_piece_.borrow_mut().insert(i);
//|         }
            i = i.wrapping_add(1);
        } }
//|
//|         // allow the wishlist to build its cache
//|         auto wishlist = Wishlist{ mediator };
        // The Wishlist keeps a raw pointer to the mediator (D-075(e)); from here on the test reaches the mediator only through this one raw pointer.
        let mediator_ptr: *mut PeerMgrWishlistTest__MockMediator = &raw mut mediator;
        // SAFETY: mediator is live and not moved for the rest of this scope; this is the only `&mut` taken, and the Wishlist stores it as a raw pointer as upstream stores a reference.
        let mut wishlist = Wishlist::new(unsafe { &mut *mediator_ptr });
        // SAFETY: shared reference to the same object through the one raw pointer; only Cell/RefCell fields are written through it, never a plain field or a second `&mut`, so the Wishlist's raw pointer stays valid.
        let med = unsafe { &*mediator_ptr };
//|
//|         // the sequential download setting was changed,
//|         // the cache should be rebuilt
//|         mediator.is_sequential_download_ = true;
        med.is_sequential_download_.set(true);
//|         sequential_download_changed_.emit(nullptr, true);
        this.sequential_download_changed_.emit((null_mut(), true));
//|
//|         return wishlist.next(n_wanted, PeerHasAllPieces);
        return wishlist.next(n_wanted, &mut PeerMgrWishlistTest::PeerHasAllPieces);
//|     };
    };
//|
//|     // we should get pieces in sequential order when we ask for blocks,
//|     // except the last piece should follow immediately after the first piece
//|     // NB: when all other things are equal in the wishlist, pieces are
//|     // picked at random so this test -could- pass even if there's a bug.
//|     // So test several times to shake out any randomness
//|     static auto constexpr NumRuns = 1000;
    const NumRuns: i32 = 1000;
//|     for (int run = 0; run < NumRuns; ++run)
//|     {
    { let mut run: i32 = 0; while run < NumRuns {
//|         auto requested = tr_bitfield{ 300 };
        let mut requested = tr_bitfield::new(300);
//|         auto spans = get_spans(150);
        let mut spans = get_spans(150);
//|         for (auto const& [begin, end] : spans)
//|         {
        for span in spans.iter() {
// [gap: structured binding over a struct (tr_block_span_t); fields bound by name]
            let tr_block_span_t { begin, end } = *span;
//|             requested.set_span(begin, end);
            // [deviation: peer_mgr_wishlist_test.700]
            requested.set_span(begin as usize, end as usize, true);
//|         }
        }
//|         EXPECT_EQ(150U, requested.count());
        EXPECT_EQ!(150, requested.count());
//|         EXPECT_EQ(100U, requested.count(0, 100));
        EXPECT_EQ!(100, requested.count__2(0, 100));
//|         EXPECT_EQ(0U, requested.count(100, 200));
        EXPECT_EQ!(0, requested.count__2(100, 200));
//|         EXPECT_EQ(50U, requested.count(200, 300));
        EXPECT_EQ!(50, requested.count__2(200, 300));
//|     }
        run += 1;
    } }
//|
//|     // Same premise as previous test, but ask for more blocks.
//|     for (int run = 0; run < NumRuns; ++run)
//|     {
    { let mut run: i32 = 0; while run < NumRuns {
//|         auto requested = tr_bitfield{ 300 };
        let mut requested = tr_bitfield::new(300);
//|         auto spans = get_spans(250);
        let mut spans = get_spans(250);
//|         for (auto const& span : spans)
//|         {
        for span in spans.iter() {
//|             requested.set_span(span.begin, span.end);
            // [deviation: peer_mgr_wishlist_test.700]
            requested.set_span(span.begin as usize, span.end as usize, true);
//|         }
        }
//|         EXPECT_EQ(250U, requested.count());
        EXPECT_EQ!(250, requested.count());
//|         EXPECT_EQ(100U, requested.count(0, 100));
        EXPECT_EQ!(100, requested.count__2(0, 100));
//|         EXPECT_EQ(50U, requested.count(100, 200));
        EXPECT_EQ!(50, requested.count__2(100, 200));
//|         EXPECT_EQ(100U, requested.count(200, 300));
        EXPECT_EQ!(100, requested.count__2(200, 300));
//|     }
        run += 1;
    } }
//| }
});
//|
//| TEST_F(PeerMgrWishlistTest, sequentialDownloadFromPieceResortsCandidates)
//| {
TEST_F!(PeerMgrWishlistTest, sequentialDownloadFromPieceResortsCandidates, |this| {
//|     auto const get_spans = [this](size_t n_wanted)
//|     {
// [deviation: peer_mgr_wishlist_test.404]
    let mut get_spans = |n_wanted: usize| {
//|         auto mediator = MockMediator{ *this };
        let mut mediator = PeerMgrWishlistTest__MockMediator::new(this);
//|
//|         // setup: four pieces, all missing
//|         mediator.block_span_[0] = { 0, 100 };
        mediator.block_span_.borrow_mut().insert(0, tr_block_span_t { begin: 0, end: 100 });
//|         mediator.block_span_[1] = { 100, 200 };
        mediator.block_span_.borrow_mut().insert(1, tr_block_span_t { begin: 100, end: 200 });
//|         mediator.block_span_[2] = { 200, 300 };
        mediator.block_span_.borrow_mut().insert(2, tr_block_span_t { begin: 200, end: 300 });
//|         mediator.block_span_[3] = { 300, 400 };
        mediator.block_span_.borrow_mut().insert(3, tr_block_span_t { begin: 300, end: 400 });
//|
//|         // peer has all pieces
//|         mediator.piece_replication_[0] = 1;
        mediator.piece_replication_.borrow_mut().insert(0, 1);
//|         mediator.piece_replication_[1] = 1;
        mediator.piece_replication_.borrow_mut().insert(1, 1);
//|         mediator.piece_replication_[2] = 1;
        mediator.piece_replication_.borrow_mut().insert(2, 1);
//|         mediator.piece_replication_[3] = 1;
        mediator.piece_replication_.borrow_mut().insert(3, 1);
//|
//|         // and we want all pieces
//|         for (tr_piece_index_t i = 0; i < mediator.piece_count(); ++i)
//|         {
        { let mut i: tr_piece_index_t = 0; while i < mediator.piece_count() {
//|             mediator.client_wants_piece_.insert(i);
            mediator.client_wants_piece_.borrow_mut().insert(i);
//|         }
            i = i.wrapping_add(1);
        } }
//|
//|         // allow the wishlist to build its cache
//|         auto wishlist = Wishlist{ mediator };
        // The Wishlist keeps a raw pointer to the mediator (D-075(e)); from here on the test reaches the mediator only through this one raw pointer.
        let mediator_ptr: *mut PeerMgrWishlistTest__MockMediator = &raw mut mediator;
        // SAFETY: mediator is live and not moved for the rest of this scope; this is the only `&mut` taken, and the Wishlist stores it as a raw pointer as upstream stores a reference.
        let mut wishlist = Wishlist::new(unsafe { &mut *mediator_ptr });
        // SAFETY: shared reference to the same object through the one raw pointer; only Cell/RefCell fields are written through it, never a plain field or a second `&mut`, so the Wishlist's raw pointer stays valid.
        let med = unsafe { &*mediator_ptr };
//|
//|         // we enabled sequential download, from piece 2
//|         mediator.is_sequential_download_ = true;
        med.is_sequential_download_.set(true);
//|         sequential_download_changed_.emit(nullptr, true);
        this.sequential_download_changed_.emit((null_mut(), true));
//|         mediator.sequential_download_from_piece_ = 2;
        med.sequential_download_from_piece_.set(2);
//|         sequential_download_from_piece_changed_.emit(nullptr, 2);
        this.sequential_download_from_piece_changed_.emit((null_mut(), 2));
//|
//|         // the sequential download setting was changed,
//|         // the candidate list should be resorted
//|         return wishlist.next(n_wanted, PeerHasAllPieces);
        return wishlist.next(n_wanted, &mut PeerMgrWishlistTest::PeerHasAllPieces);
//|     };
    };
//|
//|     // First and last piece come first in sequential download mode regardless
//|     // of "sequential download from piece", piece 2 comes next.
//|     // NB: when all other things are equal in the wishlist, pieces are
//|     // picked at random so this test -could- pass even if there's a bug.
//|     // So test several times to shake out any randomness
//|     static auto constexpr NumRuns = 1000;
    const NumRuns: i32 = 1000;
//|
//|     for (int run = 0; run < NumRuns; ++run)
//|     {
    { let mut run: i32 = 0; while run < NumRuns {
//|         auto requested = tr_bitfield{ 400 };
        let mut requested = tr_bitfield::new(400);
//|         auto const spans = get_spans(300);
        let spans = get_spans(300);
//|         for (auto const& [begin, end] : spans)
//|         {
        for span in spans.iter() {
// [gap: structured binding over a struct (tr_block_span_t); fields bound by name]
            let tr_block_span_t { begin, end } = *span;
//|             requested.set_span(begin, end);
            // [deviation: peer_mgr_wishlist_test.700]
            requested.set_span(begin as usize, end as usize, true);
//|         }
        }
//|         EXPECT_EQ(300U, requested.count());
        EXPECT_EQ!(300, requested.count());
//|         EXPECT_EQ(100U, requested.count(0, 100));
        EXPECT_EQ!(100, requested.count__2(0, 100));
//|         EXPECT_EQ(0U, requested.count(100, 200));
        EXPECT_EQ!(0, requested.count__2(100, 200));
//|         // piece 2 should be downloaded before piece 1
//|         EXPECT_EQ(100U, requested.count(200, 300));
        EXPECT_EQ!(100, requested.count__2(200, 300));
//|         EXPECT_EQ(100U, requested.count(300, 400));
        EXPECT_EQ!(100, requested.count__2(300, 400));
//|     }
        run += 1;
    } }
//| }
});
//|
//| TEST_F(PeerMgrWishlistTest, setFileWantedUpdatesCandidateListAdd)
//| {
TEST_F!(PeerMgrWishlistTest, setFileWantedUpdatesCandidateListAdd, |this| {
//|     auto const get_spans = [this](size_t n_wanted)
//|     {
// [deviation: peer_mgr_wishlist_test.405]
    let mut get_spans = |n_wanted: usize| {
//|         auto mediator = MockMediator{ *this };
        let mut mediator = PeerMgrWishlistTest__MockMediator::new(this);
//|
//|         // setup: four pieces, all missing
//|         mediator.block_span_[0] = { 0, 100 };
        mediator.block_span_.borrow_mut().insert(0, tr_block_span_t { begin: 0, end: 100 });
//|         mediator.block_span_[1] = { 100, 200 };
        mediator.block_span_.borrow_mut().insert(1, tr_block_span_t { begin: 100, end: 200 });
//|         mediator.block_span_[2] = { 200, 300 };
        mediator.block_span_.borrow_mut().insert(2, tr_block_span_t { begin: 200, end: 300 });
//|         mediator.block_span_[3] = { 300, 400 };
        mediator.block_span_.borrow_mut().insert(3, tr_block_span_t { begin: 300, end: 400 });
//|
//|         // peer has all pieces
//|         mediator.piece_replication_[0] = 1;
        mediator.piece_replication_.borrow_mut().insert(0, 1);
//|         mediator.piece_replication_[1] = 1;
        mediator.piece_replication_.borrow_mut().insert(1, 1);
//|         mediator.piece_replication_[2] = 1;
        mediator.piece_replication_.borrow_mut().insert(2, 1);
//|         mediator.piece_replication_[3] = 1;
        mediator.piece_replication_.borrow_mut().insert(3, 1);
//|
//|         // we initially only want the first 2 pieces
//|         mediator.client_wants_piece_.insert(0);
        mediator.client_wants_piece_.borrow_mut().insert(0);
//|         mediator.client_wants_piece_.insert(1);
        mediator.client_wants_piece_.borrow_mut().insert(1);
//|
//|         // allow the wishlist to build its cache
//|         auto wishlist = Wishlist{ mediator };
        // The Wishlist keeps a raw pointer to the mediator (D-075(e)); from here on the test reaches the mediator only through this one raw pointer.
        let mediator_ptr: *mut PeerMgrWishlistTest__MockMediator = &raw mut mediator;
        // SAFETY: mediator is live and not moved for the rest of this scope; this is the only `&mut` taken, and the Wishlist stores it as a raw pointer as upstream stores a reference.
        let mut wishlist = Wishlist::new(unsafe { &mut *mediator_ptr });
        // SAFETY: shared reference to the same object through the one raw pointer; only Cell/RefCell fields are written through it, never a plain field or a second `&mut`, so the Wishlist's raw pointer stays valid.
        let med = unsafe { &*mediator_ptr };
//|
//|         // now we want the file that consists of piece 2 and piece 3 also
//|         mediator.client_wants_piece_.insert(2);
        med.client_wants_piece_.borrow_mut().insert(2);
//|         mediator.client_wants_piece_.insert(3);
        med.client_wants_piece_.borrow_mut().insert(3);
//|         files_wanted_changed_.emit(nullptr, nullptr, 0, true);
        this.files_wanted_changed_.emit((null_mut(), null(), 0, true));
//|
//|         // a candidate should be inserted into the wishlist for
//|         // piece 2 and piece 3
//|         return wishlist.next(n_wanted, PeerHasAllPieces);
        return wishlist.next(n_wanted, &mut PeerMgrWishlistTest::PeerHasAllPieces);
//|     };
    };
//|
//|     // We should request all 4 pieces here.
//|     // NB: when all other things are equal in the wishlist, pieces are
//|     // picked at random so this test -could- pass even if there's a bug.
//|     // So test several times to shake out any randomness
//|     static auto constexpr NumRuns = 1000;
    const NumRuns: i32 = 1000;
//|     for (int run = 0; run < NumRuns; ++run)
//|     {
    { let mut run: i32 = 0; while run < NumRuns {
//|         auto requested = tr_bitfield{ 400 };
        let mut requested = tr_bitfield::new(400);
//|         auto const spans = get_spans(400);
        let spans = get_spans(400);
//|         for (auto const& [begin, end] : spans)
//|         {
        for span in spans.iter() {
// [gap: structured binding over a struct (tr_block_span_t); fields bound by name]
            let tr_block_span_t { begin, end } = *span;
//|             requested.set_span(begin, end);
            // [deviation: peer_mgr_wishlist_test.700]
            requested.set_span(begin as usize, end as usize, true);
//|         }
        }
//|         EXPECT_EQ(400U, requested.count());
        EXPECT_EQ!(400, requested.count());
//|         EXPECT_NE(0U, requested.count(0, 100));
        EXPECT_NE!(0, requested.count__2(0, 100));
//|         EXPECT_NE(0U, requested.count(100, 200));
        EXPECT_NE!(0, requested.count__2(100, 200));
//|         EXPECT_NE(0U, requested.count(200, 300));
        EXPECT_NE!(0, requested.count__2(200, 300));
//|         EXPECT_NE(0U, requested.count(300, 400));
        EXPECT_NE!(0, requested.count__2(300, 400));
//|     }
        run += 1;
    } }
//| }
});
//|
//| TEST_F(PeerMgrWishlistTest, setFileWantedUpdatesCandidateListAddHad)
//| {
TEST_F!(PeerMgrWishlistTest, setFileWantedUpdatesCandidateListAddHad, |this| {
//|     auto const get_spans = [this](size_t n_wanted)
//|     {
// [deviation: peer_mgr_wishlist_test.406]
    let mut get_spans = |n_wanted: usize| {
//|         auto mediator = MockMediator{ *this };
        let mut mediator = PeerMgrWishlistTest__MockMediator::new(this);
//|
//|         // setup: four pieces
//|         mediator.block_span_[0] = { 0, 100 };
        mediator.block_span_.borrow_mut().insert(0, tr_block_span_t { begin: 0, end: 100 });
//|         mediator.block_span_[1] = { 100, 200 };
        mediator.block_span_.borrow_mut().insert(1, tr_block_span_t { begin: 100, end: 200 });
//|         mediator.block_span_[2] = { 200, 300 };
        mediator.block_span_.borrow_mut().insert(2, tr_block_span_t { begin: 200, end: 300 });
//|         mediator.block_span_[3] = { 300, 400 };
        mediator.block_span_.borrow_mut().insert(3, tr_block_span_t { begin: 300, end: 400 });
//|
//|         // we have pieces 2, 3
//|         mediator.client_has_piece_.insert(2);
        mediator.client_has_piece_.borrow_mut().insert(2);
//|         mediator.client_has_piece_.insert(3);
        mediator.client_has_piece_.borrow_mut().insert(3);
//|
//|         // peer has all pieces
//|         mediator.piece_replication_[0] = 1;
        mediator.piece_replication_.borrow_mut().insert(0, 1);
//|         mediator.piece_replication_[1] = 1;
        mediator.piece_replication_.borrow_mut().insert(1, 1);
//|         mediator.piece_replication_[2] = 1;
        mediator.piece_replication_.borrow_mut().insert(2, 1);
//|         mediator.piece_replication_[3] = 1;
        mediator.piece_replication_.borrow_mut().insert(3, 1);
//|
//|         // we initially wanted the first 2 pieces only
//|         mediator.client_wants_piece_.insert(0);
        mediator.client_wants_piece_.borrow_mut().insert(0);
//|         mediator.client_wants_piece_.insert(1);
        mediator.client_wants_piece_.borrow_mut().insert(1);
//|
//|         // allow the wishlist to build its cache
//|         auto wishlist = Wishlist{ mediator };
        // The Wishlist keeps a raw pointer to the mediator (D-075(e)); from here on the test reaches the mediator only through this one raw pointer.
        let mediator_ptr: *mut PeerMgrWishlistTest__MockMediator = &raw mut mediator;
        // SAFETY: mediator is live and not moved for the rest of this scope; this is the only `&mut` taken, and the Wishlist stores it as a raw pointer as upstream stores a reference.
        let mut wishlist = Wishlist::new(unsafe { &mut *mediator_ptr });
        // SAFETY: shared reference to the same object through the one raw pointer; only Cell/RefCell fields are written through it, never a plain field or a second `&mut`, so the Wishlist's raw pointer stays valid.
        let med = unsafe { &*mediator_ptr };
//|
//|         // now we want piece 2 and piece 3
//|         mediator.client_wants_piece_.insert(2);
        med.client_wants_piece_.borrow_mut().insert(2);
//|         mediator.client_wants_piece_.insert(3);
        med.client_wants_piece_.borrow_mut().insert(3);
//|         files_wanted_changed_.emit(nullptr, nullptr, 0, true);
        this.files_wanted_changed_.emit((null_mut(), null(), 0, true));
//|
//|         // the candidate list should remain unchanged
//|         return wishlist.next(n_wanted, PeerHasAllPieces);
        return wishlist.next(n_wanted, &mut PeerMgrWishlistTest::PeerHasAllPieces);
//|     };
    };
//|
//|     // We should only request pieces 0, 1 here.
//|     // NB: when all other things are equal in the wishlist, pieces are
//|     // picked at random so this test -could- pass even if there's a bug.
//|     // So test several times to shake out any randomness
//|     static auto constexpr NumRuns = 1000;
    const NumRuns: i32 = 1000;
//|     for (int run = 0; run < NumRuns; ++run)
//|     {
    { let mut run: i32 = 0; while run < NumRuns {
//|         auto requested = tr_bitfield{ 400 };
        let mut requested = tr_bitfield::new(400);
//|         auto const spans = get_spans(350);
        let spans = get_spans(350);
//|         for (auto const& [begin, end] : spans)
//|         {
        for span in spans.iter() {
// [gap: structured binding over a struct (tr_block_span_t); fields bound by name]
            let tr_block_span_t { begin, end } = *span;
//|             requested.set_span(begin, end);
            // [deviation: peer_mgr_wishlist_test.700]
            requested.set_span(begin as usize, end as usize, true);
//|         }
        }
//|         EXPECT_EQ(200U, requested.count());
        EXPECT_EQ!(200, requested.count());
//|         EXPECT_NE(0U, requested.count(0, 100));
        EXPECT_NE!(0, requested.count__2(0, 100));
//|         EXPECT_NE(0U, requested.count(100, 200));
        EXPECT_NE!(0, requested.count__2(100, 200));
//|         EXPECT_EQ(0U, requested.count(200, 300));
        EXPECT_EQ!(0, requested.count__2(200, 300));
//|         EXPECT_EQ(0U, requested.count(300, 400));
        EXPECT_EQ!(0, requested.count__2(300, 400));
//|     }
        run += 1;
    } }
//| }
});
//|
//| TEST_F(PeerMgrWishlistTest, setFileWantedUpdatesCandidateListRemove)
//| {
TEST_F!(PeerMgrWishlistTest, setFileWantedUpdatesCandidateListRemove, |this| {
//|     auto const get_spans = [this](size_t n_wanted)
//|     {
    // [deviation: peer_mgr_wishlist_test.500]
    let mut get_spans = |n_wanted: usize| {
//|         auto mediator = MockMediator{ *this };
        let mut mediator = PeerMgrWishlistTest__MockMediator::new(this);
//|
//|         // setup: four pieces, all missing
//|         mediator.block_span_[0] = { 0, 100 };
        mediator.block_span_.borrow_mut().insert(0, tr_block_span_t { begin: 0, end: 100 });
//|         mediator.block_span_[1] = { 100, 200 };
        mediator.block_span_.borrow_mut().insert(1, tr_block_span_t { begin: 100, end: 200 });
//|         mediator.block_span_[2] = { 200, 300 };
        mediator.block_span_.borrow_mut().insert(2, tr_block_span_t { begin: 200, end: 300 });
//|         mediator.block_span_[3] = { 300, 400 };
        mediator.block_span_.borrow_mut().insert(3, tr_block_span_t { begin: 300, end: 400 });
//|
//|         // peer has all pieces
//|         mediator.piece_replication_[0] = 1;
        mediator.piece_replication_.borrow_mut().insert(0, 1);
//|         mediator.piece_replication_[1] = 1;
        mediator.piece_replication_.borrow_mut().insert(1, 1);
//|         mediator.piece_replication_[2] = 1;
        mediator.piece_replication_.borrow_mut().insert(2, 1);
//|         mediator.piece_replication_[3] = 1;
        mediator.piece_replication_.borrow_mut().insert(3, 1);
//|
//|         // we initially want all 4 pieces
//|         mediator.client_wants_piece_.insert(0);
        mediator.client_wants_piece_.borrow_mut().insert(0);
//|         mediator.client_wants_piece_.insert(1);
        mediator.client_wants_piece_.borrow_mut().insert(1);
//|         mediator.client_wants_piece_.insert(2);
        mediator.client_wants_piece_.borrow_mut().insert(2);
//|         mediator.client_wants_piece_.insert(3);
        mediator.client_wants_piece_.borrow_mut().insert(3);
//|
//|         // allow the wishlist to build its cache
//|         auto wishlist = Wishlist{ mediator };
        // The Wishlist keeps a raw pointer to the mediator (D-075(e)); from here on the test reaches the mediator only through this one raw pointer.
        let mediator_ptr: *mut PeerMgrWishlistTest__MockMediator = &raw mut mediator;
        // SAFETY: mediator is live and not moved for the rest of this scope; this is the only `&mut` taken, and the Wishlist stores it as a raw pointer as upstream stores a reference.
        let mut wishlist = Wishlist::new(unsafe { &mut *mediator_ptr });
        // SAFETY: shared reference to the same object through the one raw pointer; only Cell/RefCell fields are written through it, never a plain field or a second `&mut`, so the Wishlist's raw pointer stays valid.
        let med = unsafe { &*mediator_ptr };
//|
//|         // we no longer want the file that consists of piece 2 and piece 3
//|         mediator.client_wants_piece_.erase(2);
        med.client_wants_piece_.borrow_mut().remove(&2);
//|         mediator.client_wants_piece_.erase(3);
        med.client_wants_piece_.borrow_mut().remove(&3);
//|         files_wanted_changed_.emit(nullptr, nullptr, 0, true);
        this.files_wanted_changed_.emit((null_mut(), null_mut(), 0, true));
//|
//|         // the candidate objects for piece 2 and piece 3 should be removed
//|         return wishlist.next(n_wanted, PeerHasAllPieces);
        return wishlist.next(n_wanted, &mut PeerMgrWishlistTest::PeerHasAllPieces);
//|     };
    };
//|
//|     // We should request only the first 2 pieces here.
//|     // NB: when all other things are equal in the wishlist, pieces are
//|     // picked at random so this test -could- pass even if there's a bug.
//|     // So test several times to shake out any randomness
//|     static auto constexpr NumRuns = 1000;
    const NumRuns: i32 = 1000;
//|     for (int run = 0; run < NumRuns; ++run)
//|     {
    { let mut run: i32 = 0; while run < NumRuns {
//|         auto requested = tr_bitfield{ 400 };
        let mut requested = tr_bitfield::new(400);
//|         auto const spans = get_spans(400);
        let spans = get_spans(400);
//|         for (auto const& [begin, end] : spans)
//|         {
        for span in spans.iter() {
// [gap: structured binding over a struct (tr_block_span_t); fields bound by name]
            let tr_block_span_t { begin, end } = *span;
//|             requested.set_span(begin, end);
            // [deviation: peer_mgr_wishlist_test.700]
            requested.set_span(begin as usize, end as usize, true);
//|         }
        }
//|         EXPECT_EQ(200U, requested.count());
        EXPECT_EQ!(200, requested.count());
//|         EXPECT_NE(0U, requested.count(0, 100));
        EXPECT_NE!(0, requested.count__2(0, 100));
//|         EXPECT_NE(0U, requested.count(100, 200));
        EXPECT_NE!(0, requested.count__2(100, 200));
//|         EXPECT_EQ(0U, requested.count(200, 300));
        EXPECT_EQ!(0, requested.count__2(200, 300));
//|         EXPECT_EQ(0U, requested.count(300, 400));
        EXPECT_EQ!(0, requested.count__2(300, 400));
//|     }
        run += 1;
    } }
//| }
});
//|

//| TEST_F(PeerMgrWishlistTest, unalignedTorrent)
//| {
TEST_F!(PeerMgrWishlistTest, unalignedTorrent, |this| {
//|     auto const get_spans = [this](size_t n_wanted)
//|     {
    // [deviation: peer_mgr_wishlist_test.501]
    let mut get_spans = |n_wanted: usize| {
//|         auto mediator = MockMediator{ *this };
        let mut mediator = PeerMgrWishlistTest__MockMediator::new(this);
//|
//|         // setup: 4 pieces, (100 / 3 * 16) KiB each, all missing
//|         // N.B. only the boundary of piece 2 and 3 is aligned
//|         mediator.block_span_[0] = { 0, 34 };
        mediator.block_span_.borrow_mut().insert(0, tr_block_span_t { begin: 0, end: 34 });
//|         mediator.block_span_[1] = { 33, 67 };
        mediator.block_span_.borrow_mut().insert(1, tr_block_span_t { begin: 33, end: 67 });
//|         mediator.block_span_[2] = { 66, 100 };
        mediator.block_span_.borrow_mut().insert(2, tr_block_span_t { begin: 66, end: 100 });
//|         mediator.block_span_[3] = { 100, 134 };
        mediator.block_span_.borrow_mut().insert(3, tr_block_span_t { begin: 100, end: 134 });
//|
//|         // peer has all pieces
//|         mediator.piece_replication_[0] = 1;
        mediator.piece_replication_.borrow_mut().insert(0, 1);
//|         mediator.piece_replication_[1] = 1;
        mediator.piece_replication_.borrow_mut().insert(1, 1);
//|         mediator.piece_replication_[2] = 1;
        mediator.piece_replication_.borrow_mut().insert(2, 1);
//|         mediator.piece_replication_[3] = 1;
        mediator.piece_replication_.borrow_mut().insert(3, 1);
//|
//|         // we want all 4 pieces
//|         mediator.client_wants_piece_.insert(0);
        mediator.client_wants_piece_.borrow_mut().insert(0);
//|         mediator.client_wants_piece_.insert(1);
        mediator.client_wants_piece_.borrow_mut().insert(1);
//|         mediator.client_wants_piece_.insert(2);
        mediator.client_wants_piece_.borrow_mut().insert(2);
//|         mediator.client_wants_piece_.insert(3);
        mediator.client_wants_piece_.borrow_mut().insert(3);
//|
//|         // allow the wishlist to build its cache
//|         auto wishlist = Wishlist{ mediator };
        // The Wishlist keeps a raw pointer to the mediator (D-075(e)); from here on the test reaches the mediator only through this one raw pointer.
        let mediator_ptr: *mut PeerMgrWishlistTest__MockMediator = &raw mut mediator;
        // SAFETY: mediator is live and not moved for the rest of this scope; this is the only `&mut` taken, and the Wishlist stores it as a raw pointer as upstream stores a reference.
        let mut wishlist = Wishlist::new(unsafe { &mut *mediator_ptr });
        // SAFETY: shared reference to the same object through the one raw pointer; only Cell/RefCell fields are written through it, never a plain field or a second `&mut`, so the Wishlist's raw pointer stays valid.
        let med = unsafe { &*mediator_ptr };
//|
//|         return wishlist.next(n_wanted, PeerHasAllPieces);
        return wishlist.next(n_wanted, &mut PeerMgrWishlistTest::PeerHasAllPieces);
//|     };
    };
//|
//|     // NB: when all other things are equal in the wishlist, pieces are
//|     // picked at random so this test -could- pass even if there's a bug.
//|     // So test several times to shake out any randomness
//|     static auto constexpr NumRuns = 1000;
    const NumRuns: i32 = 1000;
//|     for (int run = 0; run < NumRuns; ++run)
//|     {
    { let mut run: i32 = 0; while run < NumRuns {
//|         auto requested = tr_bitfield{ 134 };
        let mut requested = tr_bitfield::new(134);
//|         auto const spans = get_spans(134);
        let spans = get_spans(134);
//|
//|         // We should get 1 span, instead of
//|         // [0, 34), [33, 67), [66, 134)
//|         EXPECT_EQ(std::size(spans), 1);
        EXPECT_EQ!(spans.len(), 1);
//|
//|         // Since the spans might overlap if we didn't handle unaligned
//|         // torrents correctly, we might not get all 134 blocks if there
//|         // is a bug
//|         for (auto const& [begin, end] : spans)
//|         {
        for span in spans.iter() {
// [gap: structured binding over a struct (tr_block_span_t); fields bound by name]
            let tr_block_span_t { begin, end } = *span;
//|             requested.set_span(begin, end);
            // [deviation: peer_mgr_wishlist_test.700]
            requested.set_span(begin as usize, end as usize, true);
//|         }
        }
//|         EXPECT_TRUE(requested.has_all());
        EXPECT_TRUE!(requested.has_all());
//|     }
        run += 1;
    } }
//| }
});
//|

//| TEST_F(PeerMgrWishlistTest, unalignedTorrentPartiallyCompletedPiece)
//| {
TEST_F!(PeerMgrWishlistTest, unalignedTorrentPartiallyCompletedPiece, |this| {
//|     auto const get_spans = [this](size_t n_wanted)
//|     {
    // [deviation: peer_mgr_wishlist_test.502]
    let mut get_spans = |n_wanted: usize| {
//|         auto mediator = MockMediator{ *this };
        let mut mediator = PeerMgrWishlistTest__MockMediator::new(this);
//|
//|         // setup: 4 pieces, (100 / 3 * 16) KiB each
//|         // N.B. only the boundary of piece 2 and 3 is aligned
//|         mediator.block_span_[0] = { 0, 34 };
        mediator.block_span_.borrow_mut().insert(0, tr_block_span_t { begin: 0, end: 34 });
//|         mediator.block_span_[1] = { 33, 67 };
        mediator.block_span_.borrow_mut().insert(1, tr_block_span_t { begin: 33, end: 67 });
//|         mediator.block_span_[2] = { 66, 100 };
        mediator.block_span_.borrow_mut().insert(2, tr_block_span_t { begin: 66, end: 100 });
//|         mediator.block_span_[3] = { 100, 134 };
        mediator.block_span_.borrow_mut().insert(3, tr_block_span_t { begin: 100, end: 134 });
//|
//|         // We have the first and last 10 blocks of piece 1
//|         for (tr_block_index_t block = 33; block < 43; ++block)
//|         {
        { let mut block: tr_block_index_t = 33; while block < 43 {
//|             mediator.client_has_block_.insert(block);
            mediator.client_has_block_.borrow_mut().insert(block);
//|         }
            block = block.wrapping_add(1);
        } }
//|         for (tr_block_index_t block = 57; block < 67; ++block)
//|         {
        { let mut block: tr_block_index_t = 57; while block < 67 {
//|             mediator.client_has_block_.insert(block);
            mediator.client_has_block_.borrow_mut().insert(block);
//|         }
            block = block.wrapping_add(1);
        } }
//|
//|         // peer has all pieces
//|         mediator.piece_replication_[0] = 1;
        mediator.piece_replication_.borrow_mut().insert(0, 1);
//|         mediator.piece_replication_[1] = 1;
        mediator.piece_replication_.borrow_mut().insert(1, 1);
//|         mediator.piece_replication_[2] = 1;
        mediator.piece_replication_.borrow_mut().insert(2, 1);
//|         mediator.piece_replication_[3] = 1;
        mediator.piece_replication_.borrow_mut().insert(3, 1);
//|
//|         // we want all 4 pieces
//|         mediator.client_wants_piece_.insert(0);
        mediator.client_wants_piece_.borrow_mut().insert(0);
//|         mediator.client_wants_piece_.insert(1);
        mediator.client_wants_piece_.borrow_mut().insert(1);
//|         mediator.client_wants_piece_.insert(2);
        mediator.client_wants_piece_.borrow_mut().insert(2);
//|         mediator.client_wants_piece_.insert(3);
        mediator.client_wants_piece_.borrow_mut().insert(3);
//|
//|         // allow the wishlist to build its cache
//|         auto wishlist = Wishlist{ mediator };
        // The Wishlist keeps a raw pointer to the mediator (D-075(e)); from here on the test reaches the mediator only through this one raw pointer.
        let mediator_ptr: *mut PeerMgrWishlistTest__MockMediator = &raw mut mediator;
        // SAFETY: mediator is live and not moved for the rest of this scope; this is the only `&mut` taken, and the Wishlist stores it as a raw pointer as upstream stores a reference.
        let mut wishlist = Wishlist::new(unsafe { &mut *mediator_ptr });
        // SAFETY: shared reference to the same object through the one raw pointer; only Cell/RefCell fields are written through it, never a plain field or a second `&mut`, so the Wishlist's raw pointer stays valid.
        let med = unsafe { &*mediator_ptr };
//|
//|         return wishlist.next(n_wanted, PeerHasAllPieces);
        return wishlist.next(n_wanted, &mut PeerMgrWishlistTest::PeerHasAllPieces);
//|     };
    };
//|
//|     // NB: when all other things are equal in the wishlist, pieces are
//|     // picked at random so this test -could- pass even if there's a bug.
//|     // So test several times to shake out any randomness
//|     static auto constexpr NumRuns = 1000;
    const NumRuns: i32 = 1000;
//|     for (int run = 0; run < NumRuns; ++run)
//|     {
    { let mut run: i32 = 0; while run < NumRuns {
//|         auto requested = tr_bitfield{ 134 };
        let mut requested = tr_bitfield::new(134);
//|         auto const spans = get_spans(134);
        let spans = get_spans(134);
//|
//|         // We should get 3 spans
//|         // [0, 33), [43, 57), [67, 134)
//|         EXPECT_EQ(std::size(spans), 3);
        EXPECT_EQ!(spans.len(), 3);
//|
//|         // If we didn't handle the overlapping spans correctly, we might mistakenly
//|         // erase blocks from the unrequested set despite not needing to.
//|         for (auto const& [begin, end] : spans)
//|         {
        for span in spans.iter() {
// [gap: structured binding over a struct (tr_block_span_t); fields bound by name]
            let tr_block_span_t { begin, end } = *span;
//|             requested.set_span(begin, end);
            // [deviation: peer_mgr_wishlist_test.700]
            requested.set_span(begin as usize, end as usize, true);
//|         }
        }
//|         EXPECT_EQ(114U, requested.count());
        EXPECT_EQ!(114, requested.count());
//|         EXPECT_EQ(33U, requested.count(0, 34));
        EXPECT_EQ!(33, requested.count__2(0, 34));
//|         EXPECT_FALSE(requested.test(33));
        EXPECT_FALSE!(requested.test(33));
//|         EXPECT_EQ(14U, requested.count(34, 67));
        EXPECT_EQ!(14, requested.count__2(34, 67));
//|         EXPECT_EQ(14U, requested.count(43, 57));
        EXPECT_EQ!(14, requested.count__2(43, 57));
//|         EXPECT_EQ(33U, requested.count(67, 100));
        EXPECT_EQ!(33, requested.count__2(67, 100));
//|         EXPECT_FALSE(requested.test(66));
        EXPECT_FALSE!(requested.test(66));
//|         EXPECT_EQ(34U, requested.count(100, 134));
        EXPECT_EQ!(34, requested.count__2(100, 134));
//|     }
        run += 1;
    } }
//| }
});
//|

//| TEST_F(PeerMgrWishlistTest, unalignedTorrentPartiallyCompleted)
//| {
TEST_F!(PeerMgrWishlistTest, unalignedTorrentPartiallyCompleted, |this| {
//|     auto const get_spans = [this](size_t n_wanted)
//|     {
    // [deviation: peer_mgr_wishlist_test.503]
    let mut get_spans = |n_wanted: usize| {
//|         auto mediator = MockMediator{ *this };
        let mut mediator = PeerMgrWishlistTest__MockMediator::new(this);
//|
//|         // setup: 4 pieces, (100 / 3 * 16) KiB each
//|         // N.B. only the boundary of piece 2 and 3 is aligned
//|         mediator.block_span_[0] = { 0, 34 };
        mediator.block_span_.borrow_mut().insert(0, tr_block_span_t { begin: 0, end: 34 });
//|         mediator.block_span_[1] = { 33, 67 };
        mediator.block_span_.borrow_mut().insert(1, tr_block_span_t { begin: 33, end: 67 });
//|         mediator.block_span_[2] = { 66, 100 };
        mediator.block_span_.borrow_mut().insert(2, tr_block_span_t { begin: 66, end: 100 });
//|         mediator.block_span_[3] = { 100, 134 };
        mediator.block_span_.borrow_mut().insert(3, tr_block_span_t { begin: 100, end: 134 });
//|
//|         // We have pieces 0, 2, 3
//|         mediator.client_has_piece_.insert(0);
        mediator.client_has_piece_.borrow_mut().insert(0);
//|         mediator.client_has_piece_.insert(2);
        mediator.client_has_piece_.borrow_mut().insert(2);
//|         mediator.client_has_piece_.insert(3);
        mediator.client_has_piece_.borrow_mut().insert(3);
//|
//|         // peer has all pieces
//|         mediator.piece_replication_[0] = 1;
        mediator.piece_replication_.borrow_mut().insert(0, 1);
//|         mediator.piece_replication_[1] = 1;
        mediator.piece_replication_.borrow_mut().insert(1, 1);
//|         mediator.piece_replication_[2] = 1;
        mediator.piece_replication_.borrow_mut().insert(2, 1);
//|         mediator.piece_replication_[3] = 1;
        mediator.piece_replication_.borrow_mut().insert(3, 1);
//|
//|         // we want all 4 pieces
//|         mediator.client_wants_piece_.insert(0);
        mediator.client_wants_piece_.borrow_mut().insert(0);
//|         mediator.client_wants_piece_.insert(1);
        mediator.client_wants_piece_.borrow_mut().insert(1);
//|         mediator.client_wants_piece_.insert(2);
        mediator.client_wants_piece_.borrow_mut().insert(2);
//|         mediator.client_wants_piece_.insert(3);
        mediator.client_wants_piece_.borrow_mut().insert(3);
//|
//|         // allow the wishlist to build its cache
//|         auto wishlist = Wishlist{ mediator };
        // The Wishlist keeps a raw pointer to the mediator (D-075(e)); from here on the test reaches the mediator only through this one raw pointer.
        let mediator_ptr: *mut PeerMgrWishlistTest__MockMediator = &raw mut mediator;
        // SAFETY: mediator is live and not moved for the rest of this scope; this is the only `&mut` taken, and the Wishlist stores it as a raw pointer as upstream stores a reference.
        let mut wishlist = Wishlist::new(unsafe { &mut *mediator_ptr });
        // SAFETY: shared reference to the same object through the one raw pointer; only Cell/RefCell fields are written through it, never a plain field or a second `&mut`, so the Wishlist's raw pointer stays valid.
        let med = unsafe { &*mediator_ptr };
//|
//|         return wishlist.next(n_wanted, PeerHasAllPieces);
        return wishlist.next(n_wanted, &mut PeerMgrWishlistTest::PeerHasAllPieces);
//|     };
    };
//|
//|     // NB: when all other things are equal in the wishlist, pieces are
//|     // picked at random so this test -could- pass even if there's a bug.
//|     // So test several times to shake out any randomness
//|     static auto constexpr NumRuns = 1000;
    const NumRuns: i32 = 1000;
//|     for (int run = 0; run < NumRuns; ++run)
//|     {
    { let mut run: i32 = 0; while run < NumRuns {
//|         auto requested = tr_bitfield{ 134 };
        let mut requested = tr_bitfield::new(134);
//|         auto const spans = get_spans(134);
        let spans = get_spans(134);
//|
//|         // We should get [33, 67), not any shrunken spans like [34, 67)
//|         EXPECT_EQ(std::size(spans), 1);
        EXPECT_EQ!(spans.len(), 1);
//|         for (auto const& [begin, end] : spans)
//|         {
        for span in spans.iter() {
// [gap: structured binding over a struct (tr_block_span_t); fields bound by name]
            let tr_block_span_t { begin, end } = *span;
//|             requested.set_span(begin, end);
            // [deviation: peer_mgr_wishlist_test.700]
            requested.set_span(begin as usize, end as usize, true);
//|         }
        }
//|         EXPECT_EQ(34U, requested.count());
        EXPECT_EQ!(34, requested.count());
//|         EXPECT_EQ(34U, requested.count(33, 67));
        EXPECT_EQ!(34, requested.count__2(33, 67));
//|     }
        run += 1;
    } }
//| }
});
//|

//| TEST_F(PeerMgrWishlistTest, unalignedTorrentGotBadPiece)
//| {
TEST_F!(PeerMgrWishlistTest, unalignedTorrentGotBadPiece, |this| {
//|     auto const get_spans = [this](size_t n_wanted)
//|     {
    // [deviation: peer_mgr_wishlist_test.504]
    let mut get_spans = |n_wanted: usize| {
//|         auto mediator = MockMediator{ *this };
        let mut mediator = PeerMgrWishlistTest__MockMediator::new(this);
//|
//|         // setup: 4 pieces, (100 / 3 * 16) KiB each
//|         // N.B. only the boundary of piece 2 and 3 is aligned
//|         mediator.block_span_[0] = { 0, 34 };
        mediator.block_span_.borrow_mut().insert(0, tr_block_span_t { begin: 0, end: 34 });
//|         mediator.block_span_[1] = { 33, 67 };
        mediator.block_span_.borrow_mut().insert(1, tr_block_span_t { begin: 33, end: 67 });
//|         mediator.block_span_[2] = { 66, 100 };
        mediator.block_span_.borrow_mut().insert(2, tr_block_span_t { begin: 66, end: 100 });
//|         mediator.block_span_[3] = { 100, 134 };
        mediator.block_span_.borrow_mut().insert(3, tr_block_span_t { begin: 100, end: 134 });
//|
//|         // peer has all pieces
//|         mediator.piece_replication_[0] = 1;
        mediator.piece_replication_.borrow_mut().insert(0, 1);
//|         mediator.piece_replication_[1] = 1;
        mediator.piece_replication_.borrow_mut().insert(1, 1);
//|         mediator.piece_replication_[2] = 1;
        mediator.piece_replication_.borrow_mut().insert(2, 1);
//|         mediator.piece_replication_[3] = 1;
        mediator.piece_replication_.borrow_mut().insert(3, 1);
//|
//|         // we want all 4 pieces
//|         mediator.client_wants_piece_.insert(0);
        mediator.client_wants_piece_.borrow_mut().insert(0);
//|         mediator.client_wants_piece_.insert(1);
        mediator.client_wants_piece_.borrow_mut().insert(1);
//|         mediator.client_wants_piece_.insert(2);
        mediator.client_wants_piece_.borrow_mut().insert(2);
//|         mediator.client_wants_piece_.insert(3);
        mediator.client_wants_piece_.borrow_mut().insert(3);
//|
//|         // allow the wishlist to build its cache
//|         auto wishlist = Wishlist{ mediator };
        // The Wishlist keeps a raw pointer to the mediator (D-075(e)); from here on the test reaches the mediator only through this one raw pointer.
        let mediator_ptr: *mut PeerMgrWishlistTest__MockMediator = &raw mut mediator;
        // SAFETY: mediator is live and not moved for the rest of this scope; this is the only `&mut` taken, and the Wishlist stores it as a raw pointer as upstream stores a reference.
        let mut wishlist = Wishlist::new(unsafe { &mut *mediator_ptr });
        // SAFETY: shared reference to the same object through the one raw pointer; only Cell/RefCell fields are written through it, never a plain field or a second `&mut`, so the Wishlist's raw pointer stays valid.
        let med = unsafe { &*mediator_ptr };
//|
//|         // requested all blocks and "download" piece 1,
//|         // as well as parts of piece 0 and piece 2 that
//|         // is next to piece 1
//|         sent_request_.emit(nullptr, nullptr, { 0, 134 });
        this.sent_request_.emit((null_mut(), null_mut(), tr_block_span_t { begin: 0, end: 134 }));
//|         for (auto block = mediator.block_span_[0].end - 10; block < mediator.block_span_[1].end + 10; ++block)
//|         {
        { let mut block: tr_block_index_t = med.block_span_.borrow()[&0].end.wrapping_sub(10); while block < med.block_span_.borrow()[&1].end.wrapping_add(10) {
//|             mediator.client_has_block_.insert(block);
            med.client_has_block_.borrow_mut().insert(block);
//|             got_block_.emit(nullptr, block);
            this.got_block_.emit((null_mut(), block));
//|         }
            block = block.wrapping_add(1);
        } }
//|
//|         // piece 1 turned out to be corrupt, needs to be re-downloaded
//|         for (auto [block, end] = mediator.block_span_[1]; block < end; ++block)
//|         {
// [gap: structured binding over a struct (tr_block_span_t); fields bound by name]
        { let tr_block_span_t { begin: mut block, end } = med.block_span_.borrow()[&1]; while block < end {
//|             mediator.client_has_block_.erase(block);
            med.client_has_block_.borrow_mut().remove(&block);
//|         }
            block = block.wrapping_add(1);
        } }
//|         got_bad_piece_.emit(nullptr, 1);
        this.got_bad_piece_.emit((null_mut(), 1));
//|
//|         return wishlist.next(n_wanted, PeerHasAllPieces);
        return wishlist.next(n_wanted, &mut PeerMgrWishlistTest::PeerHasAllPieces);
//|     };
    };
//|
//|     // NB: when all other things are equal in the wishlist, pieces are
//|     // picked at random so this test -could- pass even if there's a bug.
//|     // So test several times to shake out any randomness
//|     static auto constexpr NumRuns = 1000;
    const NumRuns: i32 = 1000;
//|     for (int run = 0; run < NumRuns; ++run)
//|     {
    { let mut run: i32 = 0; while run < NumRuns {
//|         auto requested = tr_bitfield{ 134 };
        let mut requested = tr_bitfield::new(134);
//|         auto const spans = get_spans(134);
        let spans = get_spans(134);
//|
//|         // We should get [33, 67), not any shrunken spans like [34, 67)
//|         EXPECT_EQ(std::size(spans), 1);
        EXPECT_EQ!(spans.len(), 1);
//|         for (auto const& [begin, end] : spans)
//|         {
        for span in spans.iter() {
// [gap: structured binding over a struct (tr_block_span_t); fields bound by name]
            let tr_block_span_t { begin, end } = *span;
//|             requested.set_span(begin, end);
            // [deviation: peer_mgr_wishlist_test.700]
            requested.set_span(begin as usize, end as usize, true);
//|         }
        }
//|         EXPECT_EQ(34U, requested.count());
        EXPECT_EQ!(34, requested.count());
//|         EXPECT_EQ(34U, requested.count(33, 67));
        EXPECT_EQ!(34, requested.count__2(33, 67));
//|     }
        run += 1;
    } }
//| }
});
//|

//| TEST_F(PeerMgrWishlistTest, unalignedTorrentGotBadPieceSurroundingCompleted)
//| {
TEST_F!(PeerMgrWishlistTest, unalignedTorrentGotBadPieceSurroundingCompleted, |this| {
//|     auto const get_spans = [this](size_t n_wanted)
//|     {
    // [deviation: peer_mgr_wishlist_test.505]
    let mut get_spans = |n_wanted: usize| {
//|         auto mediator = MockMediator{ *this };
        let mut mediator = PeerMgrWishlistTest__MockMediator::new(this);
//|
//|         // setup: 4 pieces, (100 / 3 * 16) KiB each
//|         // N.B. only the boundary of piece 2 and 3 is aligned
//|         mediator.block_span_[0] = { 0, 34 };
        mediator.block_span_.borrow_mut().insert(0, tr_block_span_t { begin: 0, end: 34 });
//|         mediator.block_span_[1] = { 33, 67 };
        mediator.block_span_.borrow_mut().insert(1, tr_block_span_t { begin: 33, end: 67 });
//|         mediator.block_span_[2] = { 66, 100 };
        mediator.block_span_.borrow_mut().insert(2, tr_block_span_t { begin: 66, end: 100 });
//|         mediator.block_span_[3] = { 100, 134 };
        mediator.block_span_.borrow_mut().insert(3, tr_block_span_t { begin: 100, end: 134 });
//|
//|         // peer has all pieces
//|         mediator.piece_replication_[0] = 1;
        mediator.piece_replication_.borrow_mut().insert(0, 1);
//|         mediator.piece_replication_[1] = 1;
        mediator.piece_replication_.borrow_mut().insert(1, 1);
//|         mediator.piece_replication_[2] = 1;
        mediator.piece_replication_.borrow_mut().insert(2, 1);
//|         mediator.piece_replication_[3] = 1;
        mediator.piece_replication_.borrow_mut().insert(3, 1);
//|
//|         // we want all 4 pieces
//|         mediator.client_wants_piece_.insert(0);
        mediator.client_wants_piece_.borrow_mut().insert(0);
//|         mediator.client_wants_piece_.insert(1);
        mediator.client_wants_piece_.borrow_mut().insert(1);
//|         mediator.client_wants_piece_.insert(2);
        mediator.client_wants_piece_.borrow_mut().insert(2);
//|         mediator.client_wants_piece_.insert(3);
        mediator.client_wants_piece_.borrow_mut().insert(3);
//|
//|         // allow the wishlist to build its cache
//|         auto wishlist = Wishlist{ mediator };
        // The Wishlist keeps a raw pointer to the mediator (D-075(e)); from here on the test reaches the mediator only through this one raw pointer.
        let mediator_ptr: *mut PeerMgrWishlistTest__MockMediator = &raw mut mediator;
        // SAFETY: mediator is live and not moved for the rest of this scope; this is the only `&mut` taken, and the Wishlist stores it as a raw pointer as upstream stores a reference.
        let mut wishlist = Wishlist::new(unsafe { &mut *mediator_ptr });
        // SAFETY: shared reference to the same object through the one raw pointer; only Cell/RefCell fields are written through it, never a plain field or a second `&mut`, so the Wishlist's raw pointer stays valid.
        let med = unsafe { &*mediator_ptr };
//|
//|         // pieces 0, 2 completed normally, piece 3 has pending requests
//|         sent_request_.emit(nullptr, nullptr, { 0, 134 });
        this.sent_request_.emit((null_mut(), null_mut(), tr_block_span_t { begin: 0, end: 134 }));
//|         for (tr_block_index_t block = 0; block < 120; ++block)
//|         {
        { let mut block: tr_block_index_t = 0; while block < 120 {
//|             mediator.client_has_block_.insert(block);
            med.client_has_block_.borrow_mut().insert(block);
//|             got_block_.emit(nullptr, block);
            this.got_block_.emit((null_mut(), block));
//|         }
            block = block.wrapping_add(1);
        } }
//|         mediator.client_has_piece_.insert(0);
        med.client_has_piece_.borrow_mut().insert(0);
//|         piece_completed_.emit(nullptr, 0);
        this.piece_completed_.emit((null_mut(), 0));
//|         mediator.client_has_piece_.insert(2);
        med.client_has_piece_.borrow_mut().insert(2);
//|         piece_completed_.emit(nullptr, 2);
        this.piece_completed_.emit((null_mut(), 2));
//|
//|         // piece 1 turned out to be corrupt, needs to be re-downloaded
//|         for (auto [block, end] = mediator.block_span_[1]; block < end; ++block)
//|         {
// [gap: structured binding over a struct (tr_block_span_t); fields bound by name]
        { let tr_block_span_t { begin: mut block, end } = med.block_span_.borrow()[&1]; while block < end {
//|             mediator.client_has_block_.erase(block);
            med.client_has_block_.borrow_mut().remove(&block);
//|         }
            block = block.wrapping_add(1);
        } }
//|         got_bad_piece_.emit(nullptr, 1);
        this.got_bad_piece_.emit((null_mut(), 1));
//|
//|         return wishlist.next(n_wanted, PeerHasAllPieces);
        return wishlist.next(n_wanted, &mut PeerMgrWishlistTest::PeerHasAllPieces);
//|     };
    };
//|
//|     // NB: when all other things are equal in the wishlist, pieces are
//|     // picked at random so this test -could- pass even if there's a bug.
//|     // So test several times to shake out any randomness
//|     static auto constexpr NumRuns = 1000;
    const NumRuns: i32 = 1000;
//|     for (int run = 0; run < NumRuns; ++run)
//|     {
    { let mut run: i32 = 0; while run < NumRuns {
//|         auto requested = tr_bitfield{ 134 };
        let mut requested = tr_bitfield::new(134);
//|         auto const spans = get_spans(134);
        let spans = get_spans(134);
//|
//|         // We should get [33, 67), not any shrunken spans like [34, 67)
//|         EXPECT_EQ(std::size(spans), 1);
        EXPECT_EQ!(spans.len(), 1);
//|         for (auto const& [begin, end] : spans)
//|         {
        for span in spans.iter() {
// [gap: structured binding over a struct (tr_block_span_t); fields bound by name]
            let tr_block_span_t { begin, end } = *span;
//|             requested.set_span(begin, end);
            // [deviation: peer_mgr_wishlist_test.700]
            requested.set_span(begin as usize, end as usize, true);
//|         }
        }
//|         EXPECT_EQ(34U, requested.count());
        EXPECT_EQ!(34, requested.count());
//|         EXPECT_EQ(34U, requested.count(33, 67));
        EXPECT_EQ!(34, requested.count__2(33, 67));
//|     }
        run += 1;
    } }
//| }
});
//|

//| TEST_F(PeerMgrWishlistTest, unalignedTorrentGot2ConsectutiveBadPieces)
//| {
TEST_F!(PeerMgrWishlistTest, unalignedTorrentGot2ConsectutiveBadPieces, |this| {
//|     auto const get_spans = [this](size_t n_wanted)
//|     {
    // [deviation: peer_mgr_wishlist_test.506]
    let mut get_spans = |n_wanted: usize| {
//|         auto mediator = MockMediator{ *this };
        let mut mediator = PeerMgrWishlistTest__MockMediator::new(this);
//|
//|         // setup: 4 pieces, (100 / 3 * 16) KiB each
//|         // N.B. only the boundary of piece 2 and 3 is aligned
//|         mediator.block_span_[0] = { 0, 34 };
        mediator.block_span_.borrow_mut().insert(0, tr_block_span_t { begin: 0, end: 34 });
//|         mediator.block_span_[1] = { 33, 67 };
        mediator.block_span_.borrow_mut().insert(1, tr_block_span_t { begin: 33, end: 67 });
//|         mediator.block_span_[2] = { 66, 100 };
        mediator.block_span_.borrow_mut().insert(2, tr_block_span_t { begin: 66, end: 100 });
//|         mediator.block_span_[3] = { 100, 134 };
        mediator.block_span_.borrow_mut().insert(3, tr_block_span_t { begin: 100, end: 134 });
//|
//|         // peer has all pieces
//|         mediator.piece_replication_[0] = 1;
        mediator.piece_replication_.borrow_mut().insert(0, 1);
//|         mediator.piece_replication_[1] = 1;
        mediator.piece_replication_.borrow_mut().insert(1, 1);
//|         mediator.piece_replication_[2] = 1;
        mediator.piece_replication_.borrow_mut().insert(2, 1);
//|         mediator.piece_replication_[3] = 1;
        mediator.piece_replication_.borrow_mut().insert(3, 1);
//|
//|         // we want all 4 pieces
//|         mediator.client_wants_piece_.insert(0);
        mediator.client_wants_piece_.borrow_mut().insert(0);
//|         mediator.client_wants_piece_.insert(1);
        mediator.client_wants_piece_.borrow_mut().insert(1);
//|         mediator.client_wants_piece_.insert(2);
        mediator.client_wants_piece_.borrow_mut().insert(2);
//|         mediator.client_wants_piece_.insert(3);
        mediator.client_wants_piece_.borrow_mut().insert(3);
//|
//|         // allow the wishlist to build its cache
//|         auto wishlist = Wishlist{ mediator };
        // The Wishlist keeps a raw pointer to the mediator (D-075(e)); from here on the test reaches the mediator only through this one raw pointer.
        let mediator_ptr: *mut PeerMgrWishlistTest__MockMediator = &raw mut mediator;
        // SAFETY: mediator is live and not moved for the rest of this scope; this is the only `&mut` taken, and the Wishlist stores it as a raw pointer as upstream stores a reference.
        let mut wishlist = Wishlist::new(unsafe { &mut *mediator_ptr });
        // SAFETY: shared reference to the same object through the one raw pointer; only Cell/RefCell fields are written through it, never a plain field or a second `&mut`, so the Wishlist's raw pointer stays valid.
        let med = unsafe { &*mediator_ptr };
//|
//|         // pieces 0, 3 completed normally
//|         sent_request_.emit(nullptr, nullptr, { 0, 134 });
        this.sent_request_.emit((null_mut(), null_mut(), tr_block_span_t { begin: 0, end: 134 }));
//|         for (tr_block_index_t block = 0; block < 134; ++block)
//|         {
        { let mut block: tr_block_index_t = 0; while block < 134 {
//|             mediator.client_has_block_.insert(block);
            med.client_has_block_.borrow_mut().insert(block);
//|             got_block_.emit(nullptr, block);
            this.got_block_.emit((null_mut(), block));
//|         }
            block = block.wrapping_add(1);
        } }
//|         mediator.client_has_piece_.insert(0);
        med.client_has_piece_.borrow_mut().insert(0);
//|         piece_completed_.emit(nullptr, 0);
        this.piece_completed_.emit((null_mut(), 0));
//|         mediator.client_has_piece_.insert(3);
        med.client_has_piece_.borrow_mut().insert(3);
//|         piece_completed_.emit(nullptr, 3);
        this.piece_completed_.emit((null_mut(), 3));
//|
//|         // pieces 1, 2 turned out to be corrupt, need to be re-downloaded
//|         for (auto [block, end] = mediator.block_span_[1]; block < end; ++block)
//|         {
// [gap: structured binding over a struct (tr_block_span_t); fields bound by name]
        { let tr_block_span_t { begin: mut block, end } = med.block_span_.borrow()[&1]; while block < end {
//|             mediator.client_has_block_.erase(block);
            med.client_has_block_.borrow_mut().remove(&block);
//|         }
            block = block.wrapping_add(1);
        } }
//|         got_bad_piece_.emit(nullptr, 1);
        this.got_bad_piece_.emit((null_mut(), 1));
//|         for (auto [block, end] = mediator.block_span_[2]; block < end; ++block)
//|         {
// [gap: structured binding over a struct (tr_block_span_t); fields bound by name]
        { let tr_block_span_t { begin: mut block, end } = med.block_span_.borrow()[&2]; while block < end {
//|             mediator.client_has_block_.erase(block);
            med.client_has_block_.borrow_mut().remove(&block);
//|         }
            block = block.wrapping_add(1);
        } }
//|         got_bad_piece_.emit(nullptr, 2);
        this.got_bad_piece_.emit((null_mut(), 2));
//|
//|         return wishlist.next(n_wanted, PeerHasAllPieces);
        return wishlist.next(n_wanted, &mut PeerMgrWishlistTest::PeerHasAllPieces);
//|     };
    };
//|
//|     // NB: when all other things are equal in the wishlist, pieces are
//|     // picked at random so this test -could- pass even if there's a bug.
//|     // So test several times to shake out any randomness
//|     static auto constexpr NumRuns = 1000;
    const NumRuns: i32 = 1000;
//|     for (int run = 0; run < NumRuns; ++run)
//|     {
    { let mut run: i32 = 0; while run < NumRuns {
//|         auto requested = tr_bitfield{ 134 };
        let mut requested = tr_bitfield::new(134);
//|         auto const spans = get_spans(67);
        let spans = get_spans(67);
//|
//|         // We should get 1 span [33, 100),
//|         // not [33, 67), [66, 100)
//|         EXPECT_EQ(std::size(spans), 1);
        EXPECT_EQ!(spans.len(), 1);
//|
//|         // Since the spans might overlap if we didn't handle unaligned
//|         // torrents correctly, we might not get all 67 blocks if there
//|         // is a bug
//|         for (auto const& [begin, end] : spans)
//|         {
        for span in spans.iter() {
// [gap: structured binding over a struct (tr_block_span_t); fields bound by name]
            let tr_block_span_t { begin, end } = *span;
//|             requested.set_span(begin, end);
            // [deviation: peer_mgr_wishlist_test.700]
            requested.set_span(begin as usize, end as usize, true);
//|         }
        }
//|         EXPECT_EQ(67U, requested.count());
        EXPECT_EQ!(67, requested.count());
//|         EXPECT_EQ(67U, requested.count(33, 100));
        EXPECT_EQ!(67, requested.count__2(33, 100));
//|     }
        run += 1;
    } }
//| }
});
//|
//| TEST_F(PeerMgrWishlistTest, unalignedTorrentPreviouslyCompletedPieceCorrupted)
//| {
TEST_F!(PeerMgrWishlistTest, unalignedTorrentPreviouslyCompletedPieceCorrupted, |this| {
//|     auto const get_spans = [this](size_t n_wanted)
//|     {
// [deviation: peer_mgr_wishlist_test.600]
    let mut get_spans = |n_wanted: usize| {
//|         auto mediator = MockMediator{ *this };
        let mut mediator = PeerMgrWishlistTest__MockMediator::new(this);
//|
//|         // setup: 4 pieces, (100 / 3 * 16) KiB each
//|         // N.B. only the boundary of piece 2 and 3 is aligned
//|         mediator.block_span_[0] = { 0, 34 };
        mediator.block_span_.borrow_mut().insert(0, tr_block_span_t { begin: 0, end: 34 });
//|         mediator.block_span_[1] = { 33, 67 };
        mediator.block_span_.borrow_mut().insert(1, tr_block_span_t { begin: 33, end: 67 });
//|         mediator.block_span_[2] = { 66, 100 };
        mediator.block_span_.borrow_mut().insert(2, tr_block_span_t { begin: 66, end: 100 });
//|         mediator.block_span_[3] = { 100, 134 };
        mediator.block_span_.borrow_mut().insert(3, tr_block_span_t { begin: 100, end: 134 });
//|
//|         // peer has all pieces
//|         mediator.piece_replication_[0] = 1;
        mediator.piece_replication_.borrow_mut().insert(0, 1);
//|         mediator.piece_replication_[1] = 1;
        mediator.piece_replication_.borrow_mut().insert(1, 1);
//|         mediator.piece_replication_[2] = 1;
        mediator.piece_replication_.borrow_mut().insert(2, 1);
//|         mediator.piece_replication_[3] = 1;
        mediator.piece_replication_.borrow_mut().insert(3, 1);
//|
//|         // we want all 4 pieces
//|         mediator.client_wants_piece_.insert(0);
        mediator.client_wants_piece_.borrow_mut().insert(0);
//|         mediator.client_wants_piece_.insert(1);
        mediator.client_wants_piece_.borrow_mut().insert(1);
//|         mediator.client_wants_piece_.insert(2);
        mediator.client_wants_piece_.borrow_mut().insert(2);
//|         mediator.client_wants_piece_.insert(3);
        mediator.client_wants_piece_.borrow_mut().insert(3);
//|
//|         // allow the wishlist to build its cache
//|         auto wishlist = Wishlist{ mediator };
        // The Wishlist keeps a raw pointer to the mediator (D-075(e)); from here on the test reaches the mediator only through this one raw pointer.
        let mediator_ptr: *mut PeerMgrWishlistTest__MockMediator = &raw mut mediator;
        // SAFETY: mediator is live and not moved for the rest of this scope; this is the only `&mut` taken, and the Wishlist stores it as a raw pointer as upstream stores a reference.
        let mut wishlist = Wishlist::new(unsafe { &mut *mediator_ptr });
        // SAFETY: shared reference to the same object through the one raw pointer; only Cell/RefCell fields are written through it, never a plain field or a second `&mut`, so the Wishlist's raw pointer stays valid.
        let med = unsafe { &*mediator_ptr };
//|
//|         // pieces 0, 2, 3 completed normally
//|         sent_request_.emit(nullptr, nullptr, { 0, 134 });
        this.sent_request_.emit((null_mut(), null_mut(), tr_block_span_t { begin: 0, end: 134 }));
//|         for (tr_block_index_t block = 0; block < 134; ++block)
//|         {
        { let mut block: tr_block_index_t = 0; while block < 134 {
//|             mediator.client_has_block_.insert(block);
            med.client_has_block_.borrow_mut().insert(block);
//|             got_block_.emit(nullptr, block);
            this.got_block_.emit((null_mut(), block));
//|         }
            block = block.wrapping_add(1);
        } }
//|         mediator.client_has_piece_.insert(0);
        med.client_has_piece_.borrow_mut().insert(0);
//|         piece_completed_.emit(nullptr, 0);
        this.piece_completed_.emit((null_mut(), 0));
//|         mediator.client_has_piece_.insert(3);
        med.client_has_piece_.borrow_mut().insert(3);
//|         piece_completed_.emit(nullptr, 3);
        this.piece_completed_.emit((null_mut(), 3));
//|         mediator.client_has_piece_.insert(2);
        med.client_has_piece_.borrow_mut().insert(2);
//|         piece_completed_.emit(nullptr, 2);
        this.piece_completed_.emit((null_mut(), 2));
//|
//|         // piece 1 turned out to be corrupt, needs to be re-downloaded
//|         for (auto [block, end] = mediator.block_span_[1]; block < end; ++block)
//|         {
// [gap: structured binding over a struct (tr_block_span_t); fields bound by name]
        { let tr_block_span_t { begin: mut block, end } = med.block_span_.borrow()[&1]; while block < end {
//|             mediator.client_has_block_.erase(block);
            med.client_has_block_.borrow_mut().remove(&block);
//|         }
            block = block.wrapping_add(1);
        } }
//|         got_bad_piece_.emit(nullptr, 1);
        this.got_bad_piece_.emit((null_mut(), 1));
//|
//|         // receive the boundary block 66
//|         mediator.client_has_block_.insert(66);
        med.client_has_block_.borrow_mut().insert(66);
//|         got_block_.emit(nullptr, 66);
        this.got_block_.emit((null_mut(), 66));
//|
//|         // piece 2 fails the re-check and needs to be re-downloaded
//|         for (auto [block, end] = mediator.block_span_[2]; block < end; ++block)
//|         {
// [gap: structured binding over a struct (tr_block_span_t); fields bound by name]
        { let tr_block_span_t { begin: mut block, end } = med.block_span_.borrow()[&2]; while block < end {
//|             mediator.client_has_block_.erase(block);
            med.client_has_block_.borrow_mut().remove(&block);
//|         }
            block = block.wrapping_add(1);
        } }
//|         mediator.client_has_piece_.erase(2);
        med.client_has_piece_.borrow_mut().remove(&2);
//|         got_bad_piece_.emit(nullptr, 2);
        this.got_bad_piece_.emit((null_mut(), 2));
//|
//|         return wishlist.next(n_wanted, PeerHasAllPieces);
        return wishlist.next(n_wanted, &mut PeerMgrWishlistTest::PeerHasAllPieces);
//|     };
    };
//|
//|     // NB: when all other things are equal in the wishlist, pieces are
//|     // picked at random so this test -could- pass even if there's a bug.
//|     // So test several times to shake out any randomness
//|     static auto constexpr NumRuns = 1000;
    const NumRuns: i32 = 1000;
//|     for (int run = 0; run < NumRuns; ++run)
//|     {
    { let mut run: i32 = 0; while run < NumRuns {
//|         auto requested = tr_bitfield{ 134 };
        let mut requested = tr_bitfield::new(134);
//|         auto const spans = get_spans(67);
        let spans = get_spans(67);
//|
//|         // We should get 1 span [33, 100),
//|         // not [33, 67), [66, 100), or any one of them
//|         EXPECT_EQ(std::size(spans), 1);
        EXPECT_EQ!(spans.len(), 1);
//|
//|         // Since the spans might overlap if we didn't handle unaligned
//|         // torrents correctly, we might not get all 67 blocks if there
//|         // is a bug
//|         for (auto const& [begin, end] : spans)
//|         {
        for span in spans.iter() {
// [gap: structured binding over a struct (tr_block_span_t); fields bound by name]
            let tr_block_span_t { begin, end } = *span;
//|             requested.set_span(begin, end);
            // [deviation: peer_mgr_wishlist_test.700]
            requested.set_span(begin as usize, end as usize, true);
//|         }
        }
//|         EXPECT_EQ(67U, requested.count());
        EXPECT_EQ!(67, requested.count());
//|         EXPECT_EQ(67U, requested.count(33, 100));
        EXPECT_EQ!(67, requested.count__2(33, 100));
//|     }
        run += 1;
    } }
//| }
});
//|

//| TEST_F(PeerMgrWishlistTest, unalignedTorrentPartiallyWanted)
//| {
TEST_F!(PeerMgrWishlistTest, unalignedTorrentPartiallyWanted, |this| {
//|     auto const get_spans = [this](size_t n_wanted)
//|     {
// [deviation: peer_mgr_wishlist_test.601]
    let mut get_spans = |n_wanted: usize| {
//|         auto mediator = MockMediator{ *this };
        let mut mediator = PeerMgrWishlistTest__MockMediator::new(this);
//|
//|         // setup: 4 pieces, (100 / 3 * 16) KiB each, all missing
//|         // N.B. only the boundary of piece 2 and 3 is aligned
//|         mediator.block_span_[0] = { 0, 34 };
        mediator.block_span_.borrow_mut().insert(0, tr_block_span_t { begin: 0, end: 34 });
//|         mediator.block_span_[1] = { 33, 67 };
        mediator.block_span_.borrow_mut().insert(1, tr_block_span_t { begin: 33, end: 67 });
//|         mediator.block_span_[2] = { 66, 100 };
        mediator.block_span_.borrow_mut().insert(2, tr_block_span_t { begin: 66, end: 100 });
//|         mediator.block_span_[3] = { 100, 134 };
        mediator.block_span_.borrow_mut().insert(3, tr_block_span_t { begin: 100, end: 134 });
//|
//|         // peer has all pieces
//|         mediator.piece_replication_[0] = 1;
        mediator.piece_replication_.borrow_mut().insert(0, 1);
//|         mediator.piece_replication_[1] = 1;
        mediator.piece_replication_.borrow_mut().insert(1, 1);
//|         mediator.piece_replication_[2] = 1;
        mediator.piece_replication_.borrow_mut().insert(2, 1);
//|         mediator.piece_replication_[3] = 1;
        mediator.piece_replication_.borrow_mut().insert(3, 1);
//|
//|         // we want pieces 0, 2
//|         mediator.client_wants_piece_.insert(0);
        mediator.client_wants_piece_.borrow_mut().insert(0);
//|         mediator.client_wants_piece_.insert(2);
        mediator.client_wants_piece_.borrow_mut().insert(2);
//|
//|         // allow the wishlist to build its cache
//|         auto wishlist = Wishlist{ mediator };
        // The Wishlist keeps a raw pointer to the mediator (D-075(e)); from here on the test reaches the mediator only through this one raw pointer.
        let mediator_ptr: *mut PeerMgrWishlistTest__MockMediator = &raw mut mediator;
        // SAFETY: mediator is live and not moved for the rest of this scope; this is the only `&mut` taken, and the Wishlist stores it as a raw pointer as upstream stores a reference.
        let mut wishlist = Wishlist::new(unsafe { &mut *mediator_ptr });
        // SAFETY: shared reference to the same object through the one raw pointer; only Cell/RefCell fields are written through it, never a plain field or a second `&mut`, so the Wishlist's raw pointer stays valid.
        let med = unsafe { &*mediator_ptr };
//|
//|         return wishlist.next(n_wanted, PeerHasAllPieces);
        return wishlist.next(n_wanted, &mut PeerMgrWishlistTest::PeerHasAllPieces);
//|     };
    };
//|
//|     // NB: when all other things are equal in the wishlist, pieces are
//|     // picked at random so this test -could- pass even if there's a bug.
//|     // So test several times to shake out any randomness
//|     static auto constexpr NumRuns = 1000;
    const NumRuns: i32 = 1000;
//|     for (int run = 0; run < NumRuns; ++run)
//|     {
    { let mut run: i32 = 0; while run < NumRuns {
//|         auto requested = tr_bitfield{ 134 };
        let mut requested = tr_bitfield::new(134);
//|         auto const spans = get_spans(134);
        let spans = get_spans(134);
//|
//|         // We should get [0, 34), [66, 100)
//|         EXPECT_EQ(std::size(spans), 2);
        EXPECT_EQ!(spans.len(), 2);
//|
//|         // If we don't handle overlapping spans correctly, we might get
//|         // incorrectly shrunken spans and the download will never complete
//|         for (auto const& [begin, end] : spans)
//|         {
        for span in spans.iter() {
// [gap: structured binding over a struct (tr_block_span_t); fields bound by name]
            let tr_block_span_t { begin, end } = *span;
//|             requested.set_span(begin, end);
            // [deviation: peer_mgr_wishlist_test.700]
            requested.set_span(begin as usize, end as usize, true);
//|         }
        }
//|         EXPECT_EQ(68, requested.count());
        EXPECT_EQ!(68, requested.count());
//|         EXPECT_EQ(34, requested.count(0, 34));
        EXPECT_EQ!(34, requested.count__2(0, 34));
//|         EXPECT_EQ(34, requested.count(66, 100));
        EXPECT_EQ!(34, requested.count__2(66, 100));
//|     }
        run += 1;
    } }
//| }
});
//|

//| TEST_F(PeerMgrWishlistTest, unalignedTorrentDeselectedPiece)
//| {
TEST_F!(PeerMgrWishlistTest, unalignedTorrentDeselectedPiece, |this| {
//|     auto const get_spans = [this](size_t n_wanted)
//|     {
// [deviation: peer_mgr_wishlist_test.602]
    let mut get_spans = |n_wanted: usize| {
//|         auto mediator = MockMediator{ *this };
        let mut mediator = PeerMgrWishlistTest__MockMediator::new(this);
//|
//|         // setup: 4 pieces, (100 / 3 * 16) KiB each, all missing
//|         // N.B. only the boundary of piece 2 and 3 is aligned
//|         mediator.block_span_[0] = { 0, 34 };
        mediator.block_span_.borrow_mut().insert(0, tr_block_span_t { begin: 0, end: 34 });
//|         mediator.block_span_[1] = { 33, 67 };
        mediator.block_span_.borrow_mut().insert(1, tr_block_span_t { begin: 33, end: 67 });
//|         mediator.block_span_[2] = { 66, 100 };
        mediator.block_span_.borrow_mut().insert(2, tr_block_span_t { begin: 66, end: 100 });
//|         mediator.block_span_[3] = { 100, 134 };
        mediator.block_span_.borrow_mut().insert(3, tr_block_span_t { begin: 100, end: 134 });
//|
//|         // peer has all pieces
//|         mediator.piece_replication_[0] = 1;
        mediator.piece_replication_.borrow_mut().insert(0, 1);
//|         mediator.piece_replication_[1] = 1;
        mediator.piece_replication_.borrow_mut().insert(1, 1);
//|         mediator.piece_replication_[2] = 1;
        mediator.piece_replication_.borrow_mut().insert(2, 1);
//|         mediator.piece_replication_[3] = 1;
        mediator.piece_replication_.borrow_mut().insert(3, 1);
//|
//|         // we initially wanted all 4 pieces
//|         mediator.client_wants_piece_.insert(0);
        mediator.client_wants_piece_.borrow_mut().insert(0);
//|         mediator.client_wants_piece_.insert(1);
        mediator.client_wants_piece_.borrow_mut().insert(1);
//|         mediator.client_wants_piece_.insert(2);
        mediator.client_wants_piece_.borrow_mut().insert(2);
//|         mediator.client_wants_piece_.insert(3);
        mediator.client_wants_piece_.borrow_mut().insert(3);
//|
//|         // allow the wishlist to build its cache
//|         auto wishlist = Wishlist{ mediator };
        // The Wishlist keeps a raw pointer to the mediator (D-075(e)); from here on the test reaches the mediator only through this one raw pointer.
        let mediator_ptr: *mut PeerMgrWishlistTest__MockMediator = &raw mut mediator;
        // SAFETY: mediator is live and not moved for the rest of this scope; this is the only `&mut` taken, and the Wishlist stores it as a raw pointer as upstream stores a reference.
        let mut wishlist = Wishlist::new(unsafe { &mut *mediator_ptr });
        // SAFETY: shared reference to the same object through the one raw pointer; only Cell/RefCell fields are written through it, never a plain field or a second `&mut`, so the Wishlist's raw pointer stays valid.
        let med = unsafe { &*mediator_ptr };
//|
//|         // we don't want piece 1 anymore
//|         tr_file_index_t constexpr Deselected = 1;
        const Deselected: tr_file_index_t = 1;
//|         mediator.client_wants_piece_.erase(Deselected);
        // [deviation: peer_mgr_wishlist_test.701]
        med.client_wants_piece_.borrow_mut().remove(&(Deselected as tr_piece_index_t));
//|         files_wanted_changed_.emit(nullptr, &Deselected, 1, false);
        this.files_wanted_changed_.emit((null_mut(), &Deselected as *const tr_file_index_t, 1, false));
//|
//|         return wishlist.next(n_wanted, PeerHasAllPieces);
        return wishlist.next(n_wanted, &mut PeerMgrWishlistTest::PeerHasAllPieces);
//|     };
    };
//|
//|     // NB: when all other things are equal in the wishlist, pieces are
//|     // picked at random so this test -could- pass even if there's a bug.
//|     // So test several times to shake out any randomness
//|     static auto constexpr NumRuns = 1000;
    const NumRuns: i32 = 1000;
//|     for (int run = 0; run < NumRuns; ++run)
//|     {
    { let mut run: i32 = 0; while run < NumRuns {
//|         auto requested = tr_bitfield{ 134 };
        let mut requested = tr_bitfield::new(134);
//|         auto const spans = get_spans(134);
        let spans = get_spans(134);
//|
//|         // We should get [0, 34), [66, 134)
//|         EXPECT_EQ(std::size(spans), 2);
        EXPECT_EQ!(spans.len(), 2);
//|
//|         // If we don't handle overlapping spans correctly, we might get
//|         // incorrectly shrunken spans and the download will never complete
//|         for (auto const& [begin, end] : spans)
//|         {
        for span in spans.iter() {
// [gap: structured binding over a struct (tr_block_span_t); fields bound by name]
            let tr_block_span_t { begin, end } = *span;
//|             requested.set_span(begin, end);
            // [deviation: peer_mgr_wishlist_test.700]
            requested.set_span(begin as usize, end as usize, true);
//|         }
        }
//|         EXPECT_EQ(102, requested.count());
        EXPECT_EQ!(102, requested.count());
//|         EXPECT_EQ(34, requested.count(0, 34));
        EXPECT_EQ!(34, requested.count__2(0, 34));
//|         EXPECT_EQ(68, requested.count(66, 134));
        EXPECT_EQ!(68, requested.count__2(66, 134));
//|     }
        run += 1;
    } }
//| }
});
//|

//| TEST_F(PeerMgrWishlistTest, unalignedTorrentDeselected2ConsecutivePieces)
//| {
TEST_F!(PeerMgrWishlistTest, unalignedTorrentDeselected2ConsecutivePieces, |this| {
//|     auto const get_spans = [this](size_t n_wanted)
//|     {
// [deviation: peer_mgr_wishlist_test.603]
    let mut get_spans = |n_wanted: usize| {
//|         auto mediator = MockMediator{ *this };
        let mut mediator = PeerMgrWishlistTest__MockMediator::new(this);
//|
//|         // setup: 4 pieces, (100 / 3 * 16) KiB each, all missing
//|         // N.B. only the boundary of piece 2 and 3 is aligned
//|         mediator.block_span_[0] = { 0, 34 };
        mediator.block_span_.borrow_mut().insert(0, tr_block_span_t { begin: 0, end: 34 });
//|         mediator.block_span_[1] = { 33, 67 };
        mediator.block_span_.borrow_mut().insert(1, tr_block_span_t { begin: 33, end: 67 });
//|         mediator.block_span_[2] = { 66, 100 };
        mediator.block_span_.borrow_mut().insert(2, tr_block_span_t { begin: 66, end: 100 });
//|         mediator.block_span_[3] = { 100, 134 };
        mediator.block_span_.borrow_mut().insert(3, tr_block_span_t { begin: 100, end: 134 });
//|
//|         // peer has all pieces
//|         mediator.piece_replication_[0] = 1;
        mediator.piece_replication_.borrow_mut().insert(0, 1);
//|         mediator.piece_replication_[1] = 1;
        mediator.piece_replication_.borrow_mut().insert(1, 1);
//|         mediator.piece_replication_[2] = 1;
        mediator.piece_replication_.borrow_mut().insert(2, 1);
//|         mediator.piece_replication_[3] = 1;
        mediator.piece_replication_.borrow_mut().insert(3, 1);
//|
//|         // we initially wanted all 4 pieces
//|         mediator.client_wants_piece_.insert(0);
        mediator.client_wants_piece_.borrow_mut().insert(0);
//|         mediator.client_wants_piece_.insert(1);
        mediator.client_wants_piece_.borrow_mut().insert(1);
//|         mediator.client_wants_piece_.insert(2);
        mediator.client_wants_piece_.borrow_mut().insert(2);
//|         mediator.client_wants_piece_.insert(3);
        mediator.client_wants_piece_.borrow_mut().insert(3);
//|
//|         // allow the wishlist to build its cache
//|         auto wishlist = Wishlist{ mediator };
        // The Wishlist keeps a raw pointer to the mediator (D-075(e)); from here on the test reaches the mediator only through this one raw pointer.
        let mediator_ptr: *mut PeerMgrWishlistTest__MockMediator = &raw mut mediator;
        // SAFETY: mediator is live and not moved for the rest of this scope; this is the only `&mut` taken, and the Wishlist stores it as a raw pointer as upstream stores a reference.
        let mut wishlist = Wishlist::new(unsafe { &mut *mediator_ptr });
        // SAFETY: shared reference to the same object through the one raw pointer; only Cell/RefCell fields are written through it, never a plain field or a second `&mut`, so the Wishlist's raw pointer stays valid.
        let med = unsafe { &*mediator_ptr };
//|
//|         // we don't want pieces 1, 2 anymore
//|         auto constexpr Deselected = std::array<tr_file_index_t, 2>{ 1, 2 };
        const Deselected: [tr_file_index_t; 2] = [1, 2];
//|         for (auto const idx : Deselected)
//|         {
        for idx in Deselected.iter() {
//|             mediator.client_wants_piece_.erase(idx);
            // [deviation: peer_mgr_wishlist_test.701]
            med.client_wants_piece_.borrow_mut().remove(&(*idx as tr_piece_index_t));
//|         }
        }
//|         files_wanted_changed_.emit(nullptr, std::data(Deselected), std::size(Deselected), false);
        // [deviation: peer_mgr_wishlist_test.720]
        this.files_wanted_changed_.emit((null_mut(), Deselected.as_ptr(), Deselected.len() as tr_file_index_t, false));
//|
//|         return wishlist.next(n_wanted, PeerHasAllPieces);
        return wishlist.next(n_wanted, &mut PeerMgrWishlistTest::PeerHasAllPieces);
//|     };
    };
//|
//|     // NB: when all other things are equal in the wishlist, pieces are
//|     // picked at random so this test -could- pass even if there's a bug.
//|     // So test several times to shake out any randomness
//|     static auto constexpr NumRuns = 1000;
    const NumRuns: i32 = 1000;
//|     for (int run = 0; run < NumRuns; ++run)
//|     {
    { let mut run: i32 = 0; while run < NumRuns {
//|         auto requested = tr_bitfield{ 134 };
        let mut requested = tr_bitfield::new(134);
//|         auto const spans = get_spans(134);
        let spans = get_spans(134);
//|
//|         // We should get [0, 34), [100, 134)
//|         EXPECT_EQ(std::size(spans), 2);
        EXPECT_EQ!(spans.len(), 2);
//|
//|         // If we don't handle overlapping spans correctly, we might get
//|         // incorrectly shrunken spans and the download will never complete
//|         for (auto const& [begin, end] : spans)
//|         {
        for span in spans.iter() {
// [gap: structured binding over a struct (tr_block_span_t); fields bound by name]
            let tr_block_span_t { begin, end } = *span;
//|             requested.set_span(begin, end);
            // [deviation: peer_mgr_wishlist_test.700]
            requested.set_span(begin as usize, end as usize, true);
//|         }
        }
//|         EXPECT_EQ(68, requested.count());
        EXPECT_EQ!(68, requested.count());
//|         EXPECT_EQ(34, requested.count(0, 34));
        EXPECT_EQ!(34, requested.count__2(0, 34));
//|         EXPECT_EQ(34, requested.count(100, 134));
        EXPECT_EQ!(34, requested.count__2(100, 134));
//|     }
        run += 1;
    } }
//| }
});
//|

//| TEST_F(PeerMgrWishlistTest, unalignedTorrentSelectedPiece)
//| {
TEST_F!(PeerMgrWishlistTest, unalignedTorrentSelectedPiece, |this| {
//|     auto const get_spans = [this](size_t n_wanted)
//|     {
// [deviation: peer_mgr_wishlist_test.604]
    let mut get_spans = |n_wanted: usize| {
//|         auto mediator = MockMediator{ *this };
        let mut mediator = PeerMgrWishlistTest__MockMediator::new(this);
//|
//|         // setup: 4 pieces, (100 / 3 * 16) KiB each, all missing
//|         // N.B. only the boundary of piece 2 and 3 is aligned
//|         mediator.block_span_[0] = { 0, 34 };
        mediator.block_span_.borrow_mut().insert(0, tr_block_span_t { begin: 0, end: 34 });
//|         mediator.block_span_[1] = { 33, 67 };
        mediator.block_span_.borrow_mut().insert(1, tr_block_span_t { begin: 33, end: 67 });
//|         mediator.block_span_[2] = { 66, 100 };
        mediator.block_span_.borrow_mut().insert(2, tr_block_span_t { begin: 66, end: 100 });
//|         mediator.block_span_[3] = { 100, 134 };
        mediator.block_span_.borrow_mut().insert(3, tr_block_span_t { begin: 100, end: 134 });
//|
//|         // peer has all pieces
//|         mediator.piece_replication_[0] = 1;
        mediator.piece_replication_.borrow_mut().insert(0, 1);
//|         mediator.piece_replication_[1] = 1;
        mediator.piece_replication_.borrow_mut().insert(1, 1);
//|         mediator.piece_replication_[2] = 1;
        mediator.piece_replication_.borrow_mut().insert(2, 1);
//|         mediator.piece_replication_[3] = 1;
        mediator.piece_replication_.borrow_mut().insert(3, 1);
//|
//|         // we initially wanted all pieces except piece 1
//|         mediator.client_wants_piece_.insert(0);
        mediator.client_wants_piece_.borrow_mut().insert(0);
//|         mediator.client_wants_piece_.insert(2);
        mediator.client_wants_piece_.borrow_mut().insert(2);
//|         mediator.client_wants_piece_.insert(3);
        mediator.client_wants_piece_.borrow_mut().insert(3);
//|
//|         // allow the wishlist to build its cache
//|         auto wishlist = Wishlist{ mediator };
        // The Wishlist keeps a raw pointer to the mediator (D-075(e)); from here on the test reaches the mediator only through this one raw pointer.
        let mediator_ptr: *mut PeerMgrWishlistTest__MockMediator = &raw mut mediator;
        // SAFETY: mediator is live and not moved for the rest of this scope; this is the only `&mut` taken, and the Wishlist stores it as a raw pointer as upstream stores a reference.
        let mut wishlist = Wishlist::new(unsafe { &mut *mediator_ptr });
        // SAFETY: shared reference to the same object through the one raw pointer; only Cell/RefCell fields are written through it, never a plain field or a second `&mut`, so the Wishlist's raw pointer stays valid.
        let med = unsafe { &*mediator_ptr };
//|
//|         // we want piece 1 now
//|         tr_file_index_t constexpr Selected = 1;
        const Selected: tr_file_index_t = 1;
//|         mediator.client_wants_piece_.insert(Selected);
        // [deviation: peer_mgr_wishlist_test.701]
        med.client_wants_piece_.borrow_mut().insert(Selected as tr_piece_index_t);
//|         files_wanted_changed_.emit(nullptr, &Selected, 1, true);
        this.files_wanted_changed_.emit((null_mut(), &Selected as *const tr_file_index_t, 1, true));
//|
//|         return wishlist.next(n_wanted, PeerHasAllPieces);
        return wishlist.next(n_wanted, &mut PeerMgrWishlistTest::PeerHasAllPieces);
//|     };
    };
//|
//|     // NB: when all other things are equal in the wishlist, pieces are
//|     // picked at random so this test -could- pass even if there's a bug.
//|     // So test several times to shake out any randomness
//|     static auto constexpr NumRuns = 1000;
    const NumRuns: i32 = 1000;
//|     for (int run = 0; run < NumRuns; ++run)
//|     {
    { let mut run: i32 = 0; while run < NumRuns {
//|         auto requested = tr_bitfield{ 134 };
        let mut requested = tr_bitfield::new(134);
//|         auto const spans = get_spans(134);
        let spans = get_spans(134);
//|
//|         // We should get 1 span
//|         EXPECT_EQ(std::size(spans), 1);
        EXPECT_EQ!(spans.len(), 1);
//|
//|         // If we don't handle overlapping spans correctly, we might get
//|         // incorrectly shrunken spans and the download will never complete
//|         for (auto const& [begin, end] : spans)
//|         {
        for span in spans.iter() {
// [gap: structured binding over a struct (tr_block_span_t); fields bound by name]
            let tr_block_span_t { begin, end } = *span;
//|             requested.set_span(begin, end);
            // [deviation: peer_mgr_wishlist_test.700]
            requested.set_span(begin as usize, end as usize, true);
//|         }
        }
//|         EXPECT_TRUE(requested.has_all());
        EXPECT_TRUE!(requested.has_all());
//|     }
        run += 1;
    } }
//| }
});
//|

//| TEST_F(PeerMgrWishlistTest, unalignedTorrentSelected2ConsecutivePieces)
//| {
TEST_F!(PeerMgrWishlistTest, unalignedTorrentSelected2ConsecutivePieces, |this| {
//|     auto const get_spans = [this](size_t n_wanted)
//|     {
// [deviation: peer_mgr_wishlist_test.605]
    let mut get_spans = |n_wanted: usize| {
//|         auto mediator = MockMediator{ *this };
        let mut mediator = PeerMgrWishlistTest__MockMediator::new(this);
//|
//|         // setup: 4 pieces, (100 / 3 * 16) KiB each, all missing
//|         // N.B. only the boundary of piece 2 and 3 is aligned
//|         mediator.block_span_[0] = { 0, 34 };
        mediator.block_span_.borrow_mut().insert(0, tr_block_span_t { begin: 0, end: 34 });
//|         mediator.block_span_[1] = { 33, 67 };
        mediator.block_span_.borrow_mut().insert(1, tr_block_span_t { begin: 33, end: 67 });
//|         mediator.block_span_[2] = { 66, 100 };
        mediator.block_span_.borrow_mut().insert(2, tr_block_span_t { begin: 66, end: 100 });
//|         mediator.block_span_[3] = { 100, 134 };
        mediator.block_span_.borrow_mut().insert(3, tr_block_span_t { begin: 100, end: 134 });
//|
//|         // peer has all pieces
//|         mediator.piece_replication_[0] = 1;
        mediator.piece_replication_.borrow_mut().insert(0, 1);
//|         mediator.piece_replication_[1] = 1;
        mediator.piece_replication_.borrow_mut().insert(1, 1);
//|         mediator.piece_replication_[2] = 1;
        mediator.piece_replication_.borrow_mut().insert(2, 1);
//|         mediator.piece_replication_[3] = 1;
        mediator.piece_replication_.borrow_mut().insert(3, 1);
//|
//|         // we initially wanted pieces 0, 3
//|         mediator.client_wants_piece_.insert(0);
        mediator.client_wants_piece_.borrow_mut().insert(0);
//|         mediator.client_wants_piece_.insert(3);
        mediator.client_wants_piece_.borrow_mut().insert(3);
//|
//|         // allow the wishlist to build its cache
//|         auto wishlist = Wishlist{ mediator };
        // The Wishlist keeps a raw pointer to the mediator (D-075(e)); from here on the test reaches the mediator only through this one raw pointer.
        let mediator_ptr: *mut PeerMgrWishlistTest__MockMediator = &raw mut mediator;
        // SAFETY: mediator is live and not moved for the rest of this scope; this is the only `&mut` taken, and the Wishlist stores it as a raw pointer as upstream stores a reference.
        let mut wishlist = Wishlist::new(unsafe { &mut *mediator_ptr });
        // SAFETY: shared reference to the same object through the one raw pointer; only Cell/RefCell fields are written through it, never a plain field or a second `&mut`, so the Wishlist's raw pointer stays valid.
        let med = unsafe { &*mediator_ptr };
//|
//|         // we don't want pieces 1, 2 anymore
//|         auto constexpr Selected = std::array<tr_file_index_t, 2>{ 1, 2 };
        const Selected: [tr_file_index_t; 2] = [1, 2];
//|         for (auto const idx : Selected)
//|         {
        for idx in Selected.iter() {
//|             mediator.client_wants_piece_.insert(idx);
            // [deviation: peer_mgr_wishlist_test.701]
            med.client_wants_piece_.borrow_mut().insert(*idx as tr_piece_index_t);
//|         }
        }
//|         files_wanted_changed_.emit(nullptr, std::data(Selected), std::size(Selected), true);
        // [deviation: peer_mgr_wishlist_test.720]
        this.files_wanted_changed_.emit((null_mut(), Selected.as_ptr(), Selected.len() as tr_file_index_t, true));
//|
//|         return wishlist.next(n_wanted, PeerHasAllPieces);
        return wishlist.next(n_wanted, &mut PeerMgrWishlistTest::PeerHasAllPieces);
//|     };
    };
//|
//|     // NB: when all other things are equal in the wishlist, pieces are
//|     // picked at random so this test -could- pass even if there's a bug.
//|     // So test several times to shake out any randomness
//|     static auto constexpr NumRuns = 1000;
    const NumRuns: i32 = 1000;
//|     for (int run = 0; run < NumRuns; ++run)
//|     {
    { let mut run: i32 = 0; while run < NumRuns {
//|         auto requested = tr_bitfield{ 134 };
        let mut requested = tr_bitfield::new(134);
//|         auto const spans = get_spans(134);
        let spans = get_spans(134);
//|
//|         // We should get 1 span
//|         EXPECT_EQ(std::size(spans), 1);
        EXPECT_EQ!(spans.len(), 1);
//|
//|         // If we don't handle overlapping spans correctly, we might get
//|         // incorrectly shrunken spans and the download will never complete
//|         for (auto const& [begin, end] : spans)
//|         {
        for span in spans.iter() {
// [gap: structured binding over a struct (tr_block_span_t); fields bound by name]
            let tr_block_span_t { begin, end } = *span;
//|             requested.set_span(begin, end);
            // [deviation: peer_mgr_wishlist_test.700]
            requested.set_span(begin as usize, end as usize, true);
//|         }
        }
//|         EXPECT_TRUE(requested.has_all());
        EXPECT_TRUE!(requested.has_all());
//|     }
        run += 1;
    } }
//| }
});
