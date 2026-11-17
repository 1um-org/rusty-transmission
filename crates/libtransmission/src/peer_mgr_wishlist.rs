use crate::*;
//@ upstream: libtransmission/peer-mgr-wishlist.h
//| // This file Copyright © Mnemosyne LLC.
//| // It may be used under GPLv2 (SPDX: GPL-2.0-only), GPLv3 (SPDX: GPL-3.0-only),
//| // or any future license endorsed by Mnemosyne LLC.
//| // License text can be found in the licenses/ folder.
//|
//| #pragma once
// [no-equivalent: include guard]
//|
//| #ifndef LIBTRANSMISSION_PEER_MODULE
// [no-equivalent: include restriction]
//| #error only the libtransmission peer module should #include this header.
// [no-equivalent: include restriction]
//| #endif
// [no-equivalent: include restriction]
//|
//| #include <cstddef> // size_t
// [no-equivalent: #include of C/C++ standard library]
//| #include <functional>
// [no-equivalent: #include of C++ standard library]
//| #include <memory>
// [no-equivalent: #include of C++ standard library]
//| #include <vector>
// [no-equivalent: #include of C++ standard library]
//|
//| #include "libtransmission/transmission.h"
use crate::transmission::*;
//|
//| #include "libtransmission/observable.h"
use crate::observable::*;
//| #include "libtransmission/utils.h"
use crate::utils::*;
//|
//| class tr_bitfield;
// [no-equivalent: forward declaration]
//| struct tr_peer;
// [no-equivalent: forward declaration]
//|
//| /**
//|  * Figures out what blocks we want to request next.
//|  */
//| class Wishlist
//| {
//| public:
// [no-equivalent: access specifier]
//|     struct Mediator
//|     {
//|         [[nodiscard]] virtual bool client_has_block(tr_block_index_t block) const = 0;
// [no-equivalent: trait member; body in trait Wishlist__Mediator at class end]
//|         [[nodiscard]] virtual bool client_has_piece(tr_piece_index_t piece) const = 0;
// [no-equivalent: trait member; body in trait Wishlist__Mediator at class end]
//|         [[nodiscard]] virtual bool client_wants_piece(tr_piece_index_t piece) const = 0;
// [no-equivalent: trait member; body in trait Wishlist__Mediator at class end]
//|         [[nodiscard]] virtual bool is_sequential_download() const = 0;
// [no-equivalent: trait member; body in trait Wishlist__Mediator at class end]
//|         [[nodiscard]] virtual tr_piece_index_t sequential_download_from_piece() const = 0;
// [no-equivalent: trait member; body in trait Wishlist__Mediator at class end]
//|         [[nodiscard]] virtual size_t count_piece_replication(tr_piece_index_t piece) const = 0;
// [no-equivalent: trait member; body in trait Wishlist__Mediator at class end]
//|         [[nodiscard]] virtual tr_block_span_t block_span(tr_piece_index_t piece) const = 0;
// [no-equivalent: trait member; body in trait Wishlist__Mediator at class end]
//|         [[nodiscard]] virtual tr_piece_index_t piece_count() const = 0;
// [no-equivalent: trait member; body in trait Wishlist__Mediator at class end]
//|         [[nodiscard]] virtual tr_priority_t priority(tr_piece_index_t piece) const = 0;
// [no-equivalent: trait member; body in trait Wishlist__Mediator at class end]
//|
//|         [[nodiscard]] virtual libtransmission::ObserverTag observe_files_wanted_changed(
//|             libtransmission::SimpleObservable<tr_torrent*, tr_file_index_t const*, tr_file_index_t, bool>::Observer) = 0;
// [no-equivalent: trait member; body in trait Wishlist__Mediator at class end]
//|         [[nodiscard]] virtual libtransmission::ObserverTag observe_peer_disconnect(
//|             libtransmission::SimpleObservable<tr_torrent*, tr_bitfield const&, tr_bitfield const&>::Observer observer) = 0;
// [no-equivalent: trait member; body in trait Wishlist__Mediator at class end]
//|         [[nodiscard]] virtual libtransmission::ObserverTag observe_got_bad_piece(
//|             libtransmission::SimpleObservable<tr_torrent*, tr_piece_index_t>::Observer observer) = 0;
// [no-equivalent: trait member; body in trait Wishlist__Mediator at class end]
//|         [[nodiscard]] virtual libtransmission::ObserverTag observe_got_bitfield(
//|             libtransmission::SimpleObservable<tr_torrent*, tr_bitfield const&>::Observer observer) = 0;
// [no-equivalent: trait member; body in trait Wishlist__Mediator at class end]
//|         [[nodiscard]] virtual libtransmission::ObserverTag observe_got_block(
//|             libtransmission::SimpleObservable<tr_torrent*, tr_block_index_t>::Observer observer) = 0;
// [no-equivalent: trait member; body in trait Wishlist__Mediator at class end]
//|         [[nodiscard]] virtual libtransmission::ObserverTag observe_got_choke(
//|             libtransmission::SimpleObservable<tr_torrent*, tr_bitfield const&>::Observer observer) = 0;
// [no-equivalent: trait member; body in trait Wishlist__Mediator at class end]
//|         [[nodiscard]] virtual libtransmission::ObserverTag observe_got_have(
//|             libtransmission::SimpleObservable<tr_torrent*, tr_piece_index_t>::Observer observer) = 0;
// [no-equivalent: trait member; body in trait Wishlist__Mediator at class end]
//|         [[nodiscard]] virtual libtransmission::ObserverTag observe_got_have_all(
//|             libtransmission::SimpleObservable<tr_torrent*>::Observer observer) = 0;
// [no-equivalent: trait member; body in trait Wishlist__Mediator at class end]
//|         [[nodiscard]] virtual libtransmission::ObserverTag observe_got_reject(
//|             libtransmission::SimpleObservable<tr_torrent*, tr_peer*, tr_block_index_t>::Observer observer) = 0;
// [no-equivalent: trait member; body in trait Wishlist__Mediator at class end]
//|         [[nodiscard]] virtual libtransmission::ObserverTag observe_piece_completed(
//|             libtransmission::SimpleObservable<tr_torrent*, tr_piece_index_t>::Observer observer) = 0;
// [no-equivalent: trait member; body in trait Wishlist__Mediator at class end]
//|         [[nodiscard]] virtual libtransmission::ObserverTag observe_priority_changed(
//|             libtransmission::SimpleObservable<tr_torrent*, tr_file_index_t const*, tr_file_index_t, tr_priority_t>::Observer
//|                 observer) = 0;
// [no-equivalent: trait member; body in trait Wishlist__Mediator at class end]
//|         [[nodiscard]] virtual libtransmission::ObserverTag observe_sent_cancel(
//|             libtransmission::SimpleObservable<tr_torrent*, tr_peer*, tr_block_index_t>::Observer observer) = 0;
// [no-equivalent: trait member; body in trait Wishlist__Mediator at class end]
//|         [[nodiscard]] virtual libtransmission::ObserverTag observe_sent_request(
//|             libtransmission::SimpleObservable<tr_torrent*, tr_peer*, tr_block_span_t>::Observer observer) = 0;
// [no-equivalent: trait member; body in trait Wishlist__Mediator at class end]
//|         [[nodiscard]] virtual libtransmission::ObserverTag observe_sequential_download_changed(
//|             libtransmission::SimpleObservable<tr_torrent*, bool>::Observer observer) = 0;
// [no-equivalent: trait member; body in trait Wishlist__Mediator at class end]
//|         [[nodiscard]] virtual libtransmission::ObserverTag observe_sequential_download_from_piece_changed(
//|             libtransmission::SimpleObservable<tr_torrent*, tr_piece_index_t>::Observer observer) = 0;
// [no-equivalent: trait member; body in trait Wishlist__Mediator at class end]
//|
//|         virtual ~Mediator() = default;
// [no-equivalent: destructor is implicit]
//|     };
pub trait Wishlist__Mediator {
    fn client_has_block(&self, block: tr_block_index_t) -> bool;
    fn client_has_piece(&self, piece: tr_piece_index_t) -> bool;
    fn client_wants_piece(&self, piece: tr_piece_index_t) -> bool;
    fn is_sequential_download(&self) -> bool;
    fn sequential_download_from_piece(&self) -> tr_piece_index_t;
    fn count_piece_replication(&self, piece: tr_piece_index_t) -> usize;
    fn block_span(&self, piece: tr_piece_index_t) -> tr_block_span_t;
    fn piece_count(&self) -> tr_piece_index_t;
    fn priority(&self, piece: tr_piece_index_t) -> tr_priority_t;
    fn observe_files_wanted_changed(&mut self, observer: SimpleObservable__Observer<(*mut tr_torrent, *const tr_file_index_t, tr_file_index_t, bool)>) -> ObserverTag;
    // [gap: observer argument by reference (tr_bitfield const&) passed as raw pointer in the Args tuple]
    fn observe_peer_disconnect(&mut self, observer: SimpleObservable__Observer<(*mut tr_torrent, *const tr_bitfield, *const tr_bitfield)>) -> ObserverTag;
    fn observe_got_bad_piece(&mut self, observer: SimpleObservable__Observer<(*mut tr_torrent, tr_piece_index_t)>) -> ObserverTag;
    // [gap: observer argument by reference (tr_bitfield const&) passed as raw pointer in the Args tuple]
    fn observe_got_bitfield(&mut self, observer: SimpleObservable__Observer<(*mut tr_torrent, *const tr_bitfield)>) -> ObserverTag;
    fn observe_got_block(&mut self, observer: SimpleObservable__Observer<(*mut tr_torrent, tr_block_index_t)>) -> ObserverTag;
    // [gap: observer argument by reference (tr_bitfield const&) passed as raw pointer in the Args tuple]
    fn observe_got_choke(&mut self, observer: SimpleObservable__Observer<(*mut tr_torrent, *const tr_bitfield)>) -> ObserverTag;
    fn observe_got_have(&mut self, observer: SimpleObservable__Observer<(*mut tr_torrent, tr_piece_index_t)>) -> ObserverTag;
    fn observe_got_have_all(&mut self, observer: SimpleObservable__Observer<(*mut tr_torrent,)>) -> ObserverTag;
    fn observe_got_reject(&mut self, observer: SimpleObservable__Observer<(*mut tr_torrent, *mut tr_peer, tr_block_index_t)>) -> ObserverTag;
    fn observe_piece_completed(&mut self, observer: SimpleObservable__Observer<(*mut tr_torrent, tr_piece_index_t)>) -> ObserverTag;
    fn observe_priority_changed(&mut self, observer: SimpleObservable__Observer<(*mut tr_torrent, *const tr_file_index_t, tr_file_index_t, tr_priority_t)>) -> ObserverTag;
    fn observe_sent_cancel(&mut self, observer: SimpleObservable__Observer<(*mut tr_torrent, *mut tr_peer, tr_block_index_t)>) -> ObserverTag;
    fn observe_sent_request(&mut self, observer: SimpleObservable__Observer<(*mut tr_torrent, *mut tr_peer, tr_block_span_t)>) -> ObserverTag;
    fn observe_sequential_download_changed(&mut self, observer: SimpleObservable__Observer<(*mut tr_torrent, bool)>) -> ObserverTag;
    fn observe_sequential_download_from_piece_changed(&mut self, observer: SimpleObservable__Observer<(*mut tr_torrent, tr_piece_index_t)>) -> ObserverTag;
}
//|
//|     explicit Wishlist(Mediator& mediator_in);
// [no-equivalent: declaration; definition in source section]
//|     ~Wishlist();
// [no-equivalent: declaration; definition in source section]
//|
//|     // the next blocks that we should request from a peer
//|     [[nodiscard]] std::vector<tr_block_span_t> next(
//|         size_t n_wanted_blocks,
//|         std::function<bool(tr_piece_index_t)> const& peer_has_piece);
// [no-equivalent: declaration; definition in source section]
//|
//| private:
// [no-equivalent: access specifier]
//|     class Impl;
// [no-equivalent: forward declaration]
//|     std::unique_ptr<Impl> impl_;
// [no-equivalent: field; see struct Wishlist below]
//| };
#[repr(C)]
pub struct Wishlist {
    impl_: Option<NonNull<Wishlist__Impl>>,
}

impl Drop for Wishlist {
    fn drop(&mut self) {
        if let Some(impl_ptr) = self.impl_.take() {
            // SAFETY: impl_ came from Box::into_raw in Wishlist__Impl::new and is reclaimed exactly once, here
            drop(unsafe { Box::from_raw(impl_ptr.as_ptr()) });
        }
    }
}
//@ upstream: libtransmission/peer-mgr-wishlist.cc
//| // This file Copyright © Mnemosyne LLC.
//| // It may be used under GPLv2 (SPDX: GPL-2.0-only), GPLv3 (SPDX: GPL-3.0-only),
//| // or any future license endorsed by Mnemosyne LLC.
//| // License text can be found in the licenses/ folder.
//|
//| #include <algorithm> // std::adjacent_find, std::sort
// [no-equivalent: #include of C++ standard library]
//| #include <cstddef>
// [no-equivalent: #include of C/C++ standard library]
//| #include <functional>
// [no-equivalent: #include of C++ standard library]
//| #include <utility>
// [no-equivalent: #include of C++ standard library]
//| #include <vector>
// [no-equivalent: #include of C++ standard library]
//|
//| #include <small/set.hpp>
// [no-equivalent: replaced library small]
use std::cmp::Reverse;
use std::collections::BTreeSet;
use std::ops::Bound;
use std::ptr::NonNull;
//| #include <small/vector.hpp>
// [no-equivalent: replaced library small]
//|
//| #define LIBTRANSMISSION_PEER_MODULE
// [no-equivalent: preprocessor directive]
//|
//| #include "libtransmission/transmission.h"
// [no-equivalent: already imported]
//|
//| #include "libtransmission/bitfield.h"
use crate::bitfield::*;
//| #include "libtransmission/crypto-utils.h" // for tr_salt_shaker
use crate::crypto_utils::*;
//| #include "libtransmission/tr-macros.h"
use crate::tr_macros::*;
use crate::torrent::*;
use crate::peer_common::*;
//| #include "libtransmission/peer-mgr-wishlist.h"
// [no-equivalent: header of this module is in the same file]
//|
//| namespace
// [no-equivalent: anonymous namespace; items are private]
//| {
// [no-equivalent: anonymous namespace; items are private]
//| [[nodiscard]] std::vector<tr_block_span_t> make_spans(small::vector<tr_block_index_t> const& blocks)
//| {
// [deviation: peer_mgr_wishlist.002]
fn make_spans(blocks: &Vec<tr_block_index_t>) -> Vec<tr_block_span_t> {
//|     if (std::empty(blocks))
//|     {
if blocks.is_empty() {
//|         return {};
return Vec::new();
//|     }
}
//|
//|     auto spans = std::vector<tr_block_span_t>{};
let mut spans: Vec<tr_block_span_t> = Vec::new();
//|     spans.reserve(std::size(blocks));
spans.reserve(blocks.len());
//|     for (auto span_begin = std::begin(blocks), end = std::end(blocks); span_begin != end;)
//|     {
let mut span_begin: usize = 0;
let end: usize = blocks.len();
while span_begin != end {
//|         static auto constexpr NotAdjacent = [](tr_block_index_t const lhs, tr_block_index_t const rhs)
//|         {
let not_adjacent = |lhs: tr_block_index_t, rhs: tr_block_index_t| -> bool {
//|             return lhs + 1U != rhs;
return lhs.wrapping_add(1) != rhs;
//|         };
};
//|
//|         auto const span_end = std::min(std::adjacent_find(span_begin, end, NotAdjacent), std::prev(end));
// [gap: stl adjacent_find]
let span_end: usize = std::cmp::min(blocks[span_begin..end].windows(2).position(|w| not_adjacent(w[0], w[1])).map_or(end, |i| span_begin + i), end - 1);
//|         spans.push_back({ *span_begin, *span_end + 1U });
spans.push(tr_block_span_t { begin: blocks[span_begin], end: blocks[span_end].wrapping_add(1) });
//|
//|         span_begin = std::next(span_end);
span_begin = span_end + 1;
//|     }
}
//|
//|     return spans;
return spans;
//| }
}
//| } // namespace
// [no-equivalent: anonymous namespace; items are private]
//|
//| class Wishlist::Impl
//| {
//|     struct Candidate
//|     {
//|         Candidate(tr_piece_index_t piece_in, tr_piece_index_t salt_in, Mediator const* mediator)
//|             : piece{ piece_in }
//|             , block_span{ mediator->block_span(piece_in) }
//|             , raw_block_span{ block_span }
//|             , replication{ mediator->count_piece_replication(piece_in) }
//|             , priority{ mediator->priority(piece_in) }
//|             , salt{ salt_in }
//|         {
impl Wishlist__Impl__Candidate {
pub fn new(piece_in: tr_piece_index_t, salt_in: tr_piece_index_t, mediator: &dyn Wishlist__Mediator) -> Self {
// [deviation: peer_mgr_wishlist.001]
let mut this = Self { piece: piece_in, block_span: mediator.block_span(piece_in), raw_block_span: tr_block_span_t::new(), unrequested: BTreeSet::new(), replication: mediator.count_piece_replication(piece_in), priority: mediator.priority(piece_in), salt: salt_in };
this.raw_block_span = this.block_span;
//|             unrequested.reserve(block_span.end - block_span.begin);
// [no-equivalent: BTreeSet has no capacity]
//|             for (auto [begin, i] = block_span; i > begin; --i)
//|             {
{ let (begin, mut i) = (this.block_span.begin, this.block_span.end); while i > begin {
//|                 if (auto const block = i - 1U; !mediator->client_has_block(block))
//|                 {
{ let block = i.wrapping_sub(1); if !mediator.client_has_block(block) {
//|                     unrequested.insert(block);
this.unrequested.insert(Reverse(block));
//|                 }
} }
//|             }
i = i.wrapping_sub(1);
} }
//|         }
this
} }
//|
//|         [[nodiscard]] int compare(Candidate const& that) const noexcept; // <=>
// [no-equivalent: declaration; definition in source section]
//|
//|         [[nodiscard]] auto operator<(Candidate const& that) const // less than
//|         {
impl Wishlist__Impl__Candidate {
pub fn operator_lt(&self, that: &Wishlist__Impl__Candidate) -> bool {
//|             return compare(that) < 0;
return self.compare(that) < 0;
//|         }
} }
//|
//|         [[nodiscard]] constexpr auto block_belongs(tr_block_index_t const block) const
//|         {
impl Wishlist__Impl__Candidate {
pub fn block_belongs(&self, block: tr_block_index_t) -> bool {
//|             return block_span.begin <= block && block < block_span.end;
return self.block_span.begin <= block && block < self.block_span.end;
//|         }
} }
//|
//|         tr_piece_index_t piece;
// [no-equivalent: field; see struct Wishlist__Impl__Candidate below]
//|         tr_block_span_t block_span;
// [no-equivalent: field; see struct Wishlist__Impl__Candidate below]
//|         tr_block_span_t raw_block_span;
// [no-equivalent: field; see struct Wishlist__Impl__Candidate below]
//|
//|         // This is sorted in descending order so that smaller blocks indices
//|         // can be taken from the end of the list, avoiding a move operation.
//|         small::set<tr_block_index_t, small::default_inline_storage_v<tr_block_index_t>, std::greater<>> unrequested;
// [no-equivalent: field; see struct Wishlist__Impl__Candidate below]
//|
//|         // Caching the following 2 values are highly beneficial, because:
//|         // - they are often used (mainly because resort_piece() is called
//|         //   every time we receive a block)
//|         // - does not change as often compared to missing blocks
//|         // - calculating their values involves sifting through bitfield(s),
//|         //   which is expensive.
//|         size_t replication;
// [no-equivalent: field; see struct Wishlist__Impl__Candidate below]
//|         tr_priority_t priority;
// [no-equivalent: field; see struct Wishlist__Impl__Candidate below]
//|
//|         tr_piece_index_t salt;
// [no-equivalent: field; see struct Wishlist__Impl__Candidate below]
//|     };
#[repr(C)]
#[derive(Clone)]
pub struct Wishlist__Impl__Candidate {
    pub piece: tr_piece_index_t,
    pub block_span: tr_block_span_t,
    pub raw_block_span: tr_block_span_t,
    // [deviation: peer_mgr_wishlist.001]
    pub unrequested: BTreeSet<Reverse<tr_block_index_t>>,
    pub replication: usize,
    pub priority: tr_priority_t,
    pub salt: tr_piece_index_t,
}
//|
//|     using CandidateVec = std::vector<Candidate>;
pub type Wishlist__Impl__CandidateVec = Vec<Wishlist__Impl__Candidate>;
//|
//| public:
// [no-equivalent: access specifier]
//|     explicit Impl(Mediator& mediator_in);
// [no-equivalent: declaration; definition in source section]
//|
//|     [[nodiscard]] std::vector<tr_block_span_t> next(
//|         size_t n_wanted_blocks,
//|         std::function<bool(tr_piece_index_t)> const& peer_has_piece);
// [no-equivalent: declaration; definition in source section]
//|
//| private:
// [no-equivalent: access specifier]
//|     TR_CONSTEXPR20 void dec_replication() noexcept
//|     {
impl Wishlist__Impl {
    // [deviation: peer_mgr_wishlist.112] one helper reads mediator_ (BUG-03)
    fn mediator(&self) -> &(dyn Wishlist__Mediator + 'static) {
        // SAFETY: mediator_ outlives this Wishlist, as upstream; the raw pointer is only read here
        unsafe { &*self.mediator_ }
    }
fn dec_replication(&mut self) {
//|         std::for_each(std::begin(candidates_), std::end(candidates_), [](Candidate& candidate) { --candidate.replication; });
self.candidates_.iter_mut().for_each(|candidate| candidate.replication = candidate.replication.wrapping_sub(1));
//|     }
} }
//|
//|     TR_CONSTEXPR20 void dec_replication_bitfield(tr_bitfield const& bitfield)
//|     {
impl Wishlist__Impl {
fn dec_replication_bitfield(&mut self, bitfield: &tr_bitfield) {
//|         if (bitfield.has_none())
//|         {
if bitfield.has_none() {
//|             return;
return;
//|         }
}
//|
//|         if (bitfield.has_all())
//|         {
if bitfield.has_all() {
//|             dec_replication();
self.dec_replication();
//|             return;
return;
//|         }
}
//|
//|         for (auto& candidate : candidates_)
//|         {
for candidate in self.candidates_.iter_mut() {
//|             if (bitfield.test(candidate.piece))
//|             {
if bitfield.test(candidate.piece as usize) {
//|                 --candidate.replication;
candidate.replication = candidate.replication.wrapping_sub(1);
//|             }
}
//|         }
}
//|
//|         std::sort(std::begin(candidates_), std::end(candidates_));
self.candidates_.sort_unstable_by(|a, b| a.compare(b).cmp(&0));
//|     }
} }
//|
//|     TR_CONSTEXPR20 void inc_replication() noexcept
//|     {
impl Wishlist__Impl {
fn inc_replication(&mut self) {
//|         std::for_each(std::begin(candidates_), std::end(candidates_), [](Candidate& candidate) { ++candidate.replication; });
self.candidates_.iter_mut().for_each(|candidate| candidate.replication = candidate.replication.wrapping_add(1));
//|     }
} }
//|
//|     void inc_replication_bitfield(tr_bitfield const& bitfield)
//|     {
impl Wishlist__Impl {
fn inc_replication_bitfield(&mut self, bitfield: &tr_bitfield) {
//|         if (bitfield.has_none())
//|         {
if bitfield.has_none() {
//|             return;
return;
//|         }
}
//|
//|         if (bitfield.has_all())
//|         {
if bitfield.has_all() {
//|             inc_replication();
self.inc_replication();
//|             return;
return;
//|         }
}
//|
//|         for (auto& candidate : candidates_)
//|         {
for candidate in self.candidates_.iter_mut() {
//|             if (bitfield.test(candidate.piece))
//|             {
if bitfield.test(candidate.piece as usize) {
//|                 ++candidate.replication;
candidate.replication = candidate.replication.wrapping_add(1);
//|             }
}
//|         }
}
//|
//|         std::sort(std::begin(candidates_), std::end(candidates_));
self.candidates_.sort_unstable_by(|a, b| a.compare(b).cmp(&0));
//|     }
} }
//|
//|     TR_CONSTEXPR20 void inc_replication_piece(tr_piece_index_t const piece)
//|     {
impl Wishlist__Impl {
fn inc_replication_piece(&mut self, piece: tr_piece_index_t) {
//|         if (auto iter = find_by_piece(piece); iter != std::end(candidates_))
//|         {
{ let mut iter = self.find_by_piece(piece);
if iter != self.candidates_.len() {
//|             ++iter->replication;
self.candidates_[iter].replication = self.candidates_[iter].replication.wrapping_add(1);
//|             resort_piece(iter);
self.resort_piece(iter);
//|         }
} }
//|     }
} }
//|
//|     // ---
//|
//|     TR_CONSTEXPR20 void requested_block_span(tr_block_span_t const block_span)
//|     {
impl Wishlist__Impl {
fn requested_block_span(&mut self, block_span: tr_block_span_t) {
//|         for (auto block = block_span.begin; block < block_span.end;)
//|         {
let mut block = block_span.begin;
while block < block_span.end {
//|             auto it_p = find_by_block(block);
let mut it_p = self.find_by_block(block);
//|             if (it_p == std::end(candidates_))
//|             {
if it_p == self.candidates_.len() {
//|                 // std::unreachable();
//|                 break;
break;
//|             }
}
//|
//|             auto& unreq = it_p->unrequested;
let unreq = &mut self.candidates_[it_p].unrequested;
//|
//|             auto it_b_end = std::end(unreq);
let mut it_b_end: Bound<Reverse<tr_block_index_t>> = Bound::Unbounded;
//|             it_b_end = *std::prev(it_b_end) >= block_span.begin ? it_b_end : unreq.upper_bound(block_span.begin);
// [upstream-bug: UB-peer_mgr_wishlist-001]
// [deviation: peer_mgr_wishlist.113] empty unrequested set is not unwrapped (BUG-03)
it_b_end = match unreq.last() { Some(last) if last.0 >= block_span.begin => it_b_end, _ => Bound::Included(Reverse(block_span.begin)) };
//|
//|             auto it_b_begin = std::begin(unreq);
let mut it_b_begin: Bound<Reverse<tr_block_index_t>> = Bound::Unbounded;
//|             it_b_begin = *it_b_begin < block_span.end ? it_b_begin : unreq.upper_bound(block_span.end);
// [deviation: peer_mgr_wishlist.113] empty unrequested set is not unwrapped (BUG-03)
it_b_begin = match unreq.first() { Some(first) if first.0 < block_span.end => it_b_begin, _ => Bound::Excluded(Reverse(block_span.end)) };
//|
//|             unreq.erase(it_b_begin, it_b_end);
let doomed: Vec<Reverse<tr_block_index_t>> = unreq.range((it_b_begin, it_b_end)).copied().collect();
for k in doomed { unreq.remove(&k); }
//|
//|             block = it_p->block_span.end;
block = self.candidates_[it_p].block_span.end;
//|
//|             resort_piece(it_p);
self.resort_piece(it_p);
//|         }
}
//|     }
} }
//|
//|     TR_CONSTEXPR20 void reset_block(tr_block_index_t block)
//|     {
impl Wishlist__Impl {
fn reset_block(&mut self, block: tr_block_index_t) {
//|         if (auto it_p = find_by_block(block); it_p != std::end(candidates_))
//|         {
{ let mut it_p = self.find_by_block(block);
if it_p != self.candidates_.len() {
//|             it_p->unrequested.insert(block);
self.candidates_[it_p].unrequested.insert(Reverse(block));
//|             resort_piece(it_p);
self.resort_piece(it_p);
//|         }
} }
//|     }
} }
//|
//|     TR_CONSTEXPR20 void reset_blocks_bitfield(tr_bitfield const& requests)
//|     {
impl Wishlist__Impl {
fn reset_blocks_bitfield(&mut self, requests: &tr_bitfield) {
//|         for (auto& candidate : candidates_)
//|         {
for candidate in self.candidates_.iter_mut() {
'cont: {
//|             auto const [begin, end] = candidate.block_span;
let (begin, end) = (candidate.block_span.begin, candidate.block_span.end);
//|             if (requests.count(begin, end) == 0U)
//|             {
if requests.count__2(begin as usize, end as usize) == 0 {
//|                 continue;
break 'cont;
//|             }
}
//|
//|             for (auto i = end; i > begin; --i)
//|             {
{ let mut i = end; while i > begin {
//|                 if (auto const block = i - 1U; requests.test(block))
//|                 {
{ let block = i.wrapping_sub(1); if requests.test(block as usize) {
//|                     candidate.unrequested.insert(block);
candidate.unrequested.insert(Reverse(block));
//|                 }
} }
//|             }
i = i.wrapping_sub(1);
} }
//|         }
} }
//|
//|         std::sort(std::begin(candidates_), std::end(candidates_));
self.candidates_.sort_unstable_by(|a, b| a.compare(b).cmp(&0));
//|     }
} }
//|
//|     // ---
//|
//|     TR_CONSTEXPR20 void client_got_block(tr_block_index_t block)
//|     {
impl Wishlist__Impl {
fn client_got_block(&mut self, block: tr_block_index_t) {
//|         if (auto const iter = find_by_block(block); iter != std::end(candidates_))
//|         {
{ let iter = self.find_by_block(block);
if iter != self.candidates_.len() {
//|             iter->unrequested.erase(block);
self.candidates_[iter].unrequested.remove(&Reverse(block));
//|             resort_piece(iter);
self.resort_piece(iter);
//|         }
} }
//|     }
} }
//|
//|     // ---
//|
//|     TR_CONSTEXPR20 void peer_disconnect(tr_bitfield const& have, tr_bitfield const& requests)
//|     {
impl Wishlist__Impl {
fn peer_disconnect(&mut self, have: &tr_bitfield, requests: &tr_bitfield) {
//|         dec_replication_bitfield(have);
self.dec_replication_bitfield(have);
//|         reset_blocks_bitfield(requests);
self.reset_blocks_bitfield(requests);
//|     }
} }
//|
//|     // ---
//|
//|     void got_bad_piece(tr_piece_index_t const piece)
//|     {
impl Wishlist__Impl {
fn got_bad_piece(&mut self, piece: tr_piece_index_t) {
//|         auto iter = find_by_piece(piece);
let mut iter = self.find_by_piece(piece);
//|         if (auto const salt = get_salt(piece); iter != std::end(candidates_))
//|         {
{ let salt = self.get_salt(piece);
if iter != self.candidates_.len() {
//|             *iter = { piece, salt, &mediator_ };
// SAFETY: mediator_ outlives this Wishlist, as upstream
self.candidates_[iter] = Wishlist__Impl__Candidate::new(piece, salt, self.mediator());
//|         }
//|         else
//|         {
} else {
//|             iter = candidates_.emplace(iter, piece, salt, &mediator_);
// SAFETY: mediator_ outlives this Wishlist, as upstream
self.candidates_.insert(iter, Wishlist__Impl__Candidate::new(piece, salt, self.mediator()));
//|         }
} }
//|
//|         if (piece > 0U)
//|         {
if piece > 0 {
//|             if (auto const prev = find_by_piece(piece - 1U); prev != std::end(candidates_))
//|             {
{ let prev = self.find_by_piece(piece.wrapping_sub(1));
if prev != self.candidates_.len() {
//|                 iter->block_span.begin = std::max(iter->block_span.begin, prev->block_span.end);
self.candidates_[iter].block_span.begin = std::cmp::max(self.candidates_[iter].block_span.begin, self.candidates_[prev].block_span.end);
//|                 TR_ASSERT(iter->block_span.begin == prev->block_span.end);
TR_ASSERT!(self.candidates_[iter].block_span.begin == self.candidates_[prev].block_span.end);
//|                 for (tr_block_index_t i = iter->block_span.begin; i > iter->raw_block_span.begin; --i)
//|                 {
{ let mut i = self.candidates_[iter].block_span.begin;
while i > self.candidates_[iter].raw_block_span.begin {
//|                     auto const block = i - 1U;
let block = i.wrapping_sub(1);
//|                     prev->unrequested.insert(block);
self.candidates_[prev].unrequested.insert(Reverse(block));
//|                     iter->unrequested.erase(block);
self.candidates_[iter].unrequested.remove(&Reverse(block));
//|                 }
i = i.wrapping_sub(1);
} }
//|             }
} }
//|         }
}
//|         if (piece < mediator_.piece_count() - 1U)
//|         {
// SAFETY: mediator_ outlives this Wishlist, as upstream
if piece < self.mediator().piece_count().wrapping_sub(1) {
//|             if (auto const next = find_by_piece(piece + 1U); next != std::end(candidates_))
//|             {
{ let next = self.find_by_piece(piece.wrapping_add(1));
if next != self.candidates_.len() {
//|                 iter->block_span.end = std::min(iter->block_span.end, next->block_span.begin);
self.candidates_[iter].block_span.end = std::cmp::min(self.candidates_[iter].block_span.end, self.candidates_[next].block_span.begin);
//|                 TR_ASSERT(iter->block_span.end == next->block_span.begin);
TR_ASSERT!(self.candidates_[iter].block_span.end == self.candidates_[next].block_span.begin);
//|                 for (tr_block_index_t i = iter->raw_block_span.end; i > iter->block_span.end; --i)
//|                 {
{ let mut i = self.candidates_[iter].raw_block_span.end;
while i > self.candidates_[iter].block_span.end {
//|                     auto const block = i - 1U;
let block = i.wrapping_sub(1);
//|                     next->unrequested.insert(block);
self.candidates_[next].unrequested.insert(Reverse(block));
//|                     iter->unrequested.erase(block);
self.candidates_[iter].unrequested.remove(&Reverse(block));
//|                 }
i = i.wrapping_sub(1);
} }
//|             }
} }
//|         }
}
//|
//|         std::sort(std::begin(candidates_), std::end(candidates_));
self.candidates_.sort_unstable_by(|a, b| a.compare(b).cmp(&0));
//|     }
} }
//|
//|     // ---
//|
//|     [[nodiscard]] TR_CONSTEXPR20 CandidateVec::iterator find_by_piece(tr_piece_index_t const piece)
//|     {
impl Wishlist__Impl {
fn find_by_piece(&mut self, piece: tr_piece_index_t) -> usize {
//|         return std::find_if(
//|             std::begin(candidates_),
//|             std::end(candidates_),
//|             [piece](auto const& c) { return c.piece == piece; });
return self.candidates_.iter().position(|c| c.piece == piece).unwrap_or(self.candidates_.len());
//|     }
} }
//|
//|     [[nodiscard]] TR_CONSTEXPR20 CandidateVec::iterator find_by_block(tr_block_index_t const block)
//|     {
impl Wishlist__Impl {
fn find_by_block(&mut self, block: tr_block_index_t) -> usize {
//|         return std::find_if(
//|             std::begin(candidates_),
//|             std::end(candidates_),
//|             [block](auto const& c) { return c.block_belongs(block); });
return self.candidates_.iter().position(|c| c.block_belongs(block)).unwrap_or(self.candidates_.len());
//|     }
} }
//|
//|     tr_piece_index_t get_salt(tr_piece_index_t const piece)
//|     {
impl Wishlist__Impl {
fn get_salt(&mut self, piece: tr_piece_index_t) -> tr_piece_index_t {
//|         auto const is_sequential = mediator_.is_sequential_download();
// SAFETY: mediator_ outlives this Wishlist, as upstream
let is_sequential = self.mediator().is_sequential_download();
//|         auto const sequential_download_from_piece = mediator_.sequential_download_from_piece();
// SAFETY: mediator_ outlives this Wishlist, as upstream
let sequential_download_from_piece = self.mediator().sequential_download_from_piece();
//|         auto const n_pieces = mediator_.piece_count();
// SAFETY: mediator_ outlives this Wishlist, as upstream
let n_pieces = self.mediator().piece_count();
//|
//|         if (!is_sequential)
//|         {
if !is_sequential {
//|             return salter_();
return self.salter_.operator_call();
//|         }
}
//|
//|         // Download first and last piece first
//|         if (piece == 0U)
//|         {
if piece == 0 {
//|             return 0U;
return 0;
//|         }
}
//|
//|         if (piece == n_pieces - 1U)
//|         {
if piece == n_pieces.wrapping_sub(1) {
//|             return 1U;
return 1;
//|         }
}
//|
//|         if (sequential_download_from_piece <= 1)
//|         {
if sequential_download_from_piece <= 1 {
//|             return piece + 1U;
return piece.wrapping_add(1);
//|         }
}
//|
//|         // Rotate remaining pieces
//|         // 1 2 3 4 5 -> 3 4 5 1 2 if sequential_download_from_piece is 3
//|         if (piece < sequential_download_from_piece)
//|         {
if piece < sequential_download_from_piece {
//|             return n_pieces - (sequential_download_from_piece - piece);
return n_pieces.wrapping_sub(sequential_download_from_piece.wrapping_sub(piece));
//|         }
}
//|
//|         return piece - sequential_download_from_piece + 2U;
return piece.wrapping_sub(sequential_download_from_piece).wrapping_add(2);
//|     }
} }
//|
//|     // ---
//|
//|     void candidate_list_upkeep()
//|     {
impl Wishlist__Impl {
fn candidate_list_upkeep(&mut self) {
//|         auto n_old_c = std::size(candidates_);
let mut n_old_c: usize = self.candidates_.len();
//|         auto const n_pieces = mediator_.piece_count();
// SAFETY: mediator_ outlives this Wishlist, as upstream
let n_pieces = self.mediator().piece_count();
//|         candidates_.reserve(n_pieces);
self.candidates_.reserve(n_pieces as usize);
//|
//|         std::sort(
//|             std::begin(candidates_),
//|             std::end(candidates_),
//|             [](auto const& lhs, auto const& rhs) { return lhs.piece < rhs.piece; });
self.candidates_.sort_unstable_by(|lhs, rhs| lhs.piece.cmp(&rhs.piece));
//|
//|         Candidate* prev = nullptr;
let mut prev: Option<usize> = None;
//|         for (tr_piece_index_t piece = 0U, idx_c = 0U; piece < n_pieces; ++piece)
//|         {
// [deviation: peer_mgr_wishlist.110]
{ let mut piece: tr_piece_index_t = 0; let mut idx_c: usize = 0; while piece < n_pieces {
//|             auto const existing_candidate = idx_c < n_old_c && piece == candidates_[idx_c].piece;
let existing_candidate = idx_c < n_old_c && piece == self.candidates_[idx_c].piece;
//|             auto const client_wants_piece = mediator_.client_wants_piece(piece);
// SAFETY: mediator_ outlives this Wishlist, as upstream
let client_wants_piece = self.mediator().client_wants_piece(piece);
//|             auto const client_has_piece = mediator_.client_has_piece(piece);
// SAFETY: mediator_ outlives this Wishlist, as upstream
let client_has_piece = self.mediator().client_has_piece(piece);
//|             if (client_wants_piece && !client_has_piece)
//|             {
if client_wants_piece && !client_has_piece {
//|                 if (existing_candidate)
//|                 {
if existing_candidate {
//|                     auto& candidate = candidates_[idx_c];
let candidate: usize = idx_c;
//|
//|                     if (auto& begin = candidate.block_span.begin; prev != nullptr)
//|                     {
let begin = self.candidates_[candidate].block_span.begin; if let Some(prev_idx) = prev {
//|                         // Shrink the block span of the previous candidate if the
//|                         // previous candidate shares the edge block with this candidate.
//|                         auto& previous_end = prev->block_span.end;
let previous_end = self.candidates_[prev_idx].block_span.end;
//|                         for (tr_block_index_t i = previous_end; i > begin; --i)
//|                         {
{ let mut i: tr_block_index_t = previous_end; while i > begin {
//|                             prev->unrequested.erase(i - 1U);
self.candidates_[prev_idx].unrequested.remove(&Reverse(i - 1));
//|                         }
i -= 1; } }
//|                         previous_end = std::min(previous_end, begin);
self.candidates_[prev_idx].block_span.end = std::cmp::min(previous_end, begin);
//|                     }
}
//|
//|                     ++idx_c;
idx_c += 1;
//|                     prev = &candidate;
prev = Some(candidate);
//|                 }
//|                 else
//|                 {
} else {
//|                     auto const salt = get_salt(piece);
let salt = self.get_salt(piece);
//|                     auto& candidate = candidates_.emplace_back(piece, salt, &mediator_);
// SAFETY: mediator_ outlives this Wishlist, as upstream
self.candidates_.push(Wishlist__Impl__Candidate::new(piece, salt, self.mediator()));
let candidate: usize = self.candidates_.len() - 1;
//|
//|                     if (auto& begin = candidate.block_span.begin; prev != nullptr)
//|                     {
let begin = self.candidates_[candidate].block_span.begin; if let Some(prev_idx) = prev {
//|                         // Shrink the block span of this candidate if the previous candidate
//|                         // shares the edge block with this candidate.
//|                         auto const previous_end = prev->block_span.end;
let previous_end = self.candidates_[prev_idx].block_span.end;
//|                         for (tr_block_index_t i = previous_end; i > begin; --i)
//|                         {
{ let mut i: tr_block_index_t = previous_end; while i > begin {
//|                             candidate.unrequested.erase(i - 1U);
self.candidates_[candidate].unrequested.remove(&Reverse(i - 1));
//|                         }
i -= 1; } }
//|                         begin = std::max(previous_end, begin);
self.candidates_[candidate].block_span.begin = std::cmp::max(previous_end, begin);
//|                     }
}
//|
//|                     prev = &candidate;
prev = Some(candidate);
//|                 }
}
//|             }
//|             else if (existing_candidate)
//|             {
} else if existing_candidate {
//|                 auto const iter = std::next(std::begin(candidates_), idx_c);
let iter: usize = idx_c;
//|
//|                 if (prev != nullptr && prev->piece + 1U == iter->piece)
//|                 {
if let Some(prev_idx) = prev.filter(|&p| self.candidates_[p].piece.wrapping_add(1) == self.candidates_[iter].piece) {
//|                     // If the previous candidate was consecutive with this candidate,
//|                     // reset its ending block index and transfer unrequested blocks to it.
//|                     for (auto i = prev->raw_block_span.end; i > prev->block_span.end; --i)
//|                     {
{ let mut i: tr_block_index_t = self.candidates_[prev_idx].raw_block_span.end; while i > self.candidates_[prev_idx].block_span.end {
//|                         if (auto const block = i - 1U; iter->unrequested.contains(block))
//|                         {
let block = i - 1; if self.candidates_[iter].unrequested.contains(&Reverse(block)) {
//|                             prev->unrequested.insert(block);
self.candidates_[prev_idx].unrequested.insert(Reverse(block));
//|                         }
}
//|                     }
i -= 1; } }
//|                     prev->block_span.end = prev->raw_block_span.end;
self.candidates_[prev_idx].block_span.end = self.candidates_[prev_idx].raw_block_span.end;
//|                 }
}
//|
//|                 if (auto const idx_next = idx_c + 1U; idx_next < n_old_c && candidates_[idx_next].piece == iter->piece + 1U)
//|                 {
let idx_next = idx_c + 1; if idx_next < n_old_c && self.candidates_[idx_next].piece == self.candidates_[iter].piece.wrapping_add(1) {
//|                     // If the next candidate was consecutive with this candidate,
//|                     // reset its beginning block index and transfer unrequested blocks to it.
//|                     auto& next = candidates_[idx_next];
let next: usize = idx_next;
//|                     for (auto i = next.block_span.begin; i > next.raw_block_span.begin; --i)
//|                     {
{ let mut i: tr_block_index_t = self.candidates_[next].block_span.begin; while i > self.candidates_[next].raw_block_span.begin {
//|                         if (auto const block = i - 1U; iter->unrequested.contains(block))
//|                         {
let block = i - 1; if self.candidates_[iter].unrequested.contains(&Reverse(block)) {
//|                             next.unrequested.insert(block);
self.candidates_[next].unrequested.insert(Reverse(block));
//|                         }
}
//|                     }
i -= 1; } }
//|                     next.block_span.begin = next.raw_block_span.begin;
self.candidates_[next].block_span.begin = self.candidates_[next].raw_block_span.begin;
//|                 }
}
//|
//|                 candidates_.erase(iter);
self.candidates_.remove(iter);
//|                 --n_old_c;
n_old_c -= 1;
//|
//|                 // We can be sure that the next candidate's first block will not
//|                 // be shared with the previous candidate
//|                 prev = nullptr;
prev = None;
//|             }
//|         }
} piece = piece.wrapping_add(1); }
//|
//|         std::sort(std::begin(candidates_), std::end(candidates_));
self.candidates_.sort_unstable_by(|a, b| a.compare(b).cmp(&0));
//|     }
} } }
//|
//|     // ---
//|
//|     TR_CONSTEXPR20 void remove_piece(tr_piece_index_t const piece)
//|     {
impl Wishlist__Impl {
fn remove_piece(&mut self, piece: tr_piece_index_t) {
//|         if (auto iter = find_by_piece(piece); iter != std::end(candidates_))
//|         {
let iter = self.find_by_piece(piece); if iter != self.candidates_.len() {
//|             candidates_.erase(iter);
self.candidates_.remove(iter);
//|         }
}
//|     }
} }
//|
//|     // ---
//|
//|     void recalculate_salt()
//|     {
impl Wishlist__Impl {
fn recalculate_salt(&mut self) {
//|         for (auto& candidate : candidates_)
//|         {
for idx in 0..self.candidates_.len() {
//|             candidate.salt = get_salt(candidate.piece);
let piece = self.candidates_[idx].piece; let salt = self.get_salt(piece); self.candidates_[idx].salt = salt;
//|         }
}
//|
//|         std::sort(std::begin(candidates_), std::end(candidates_));
self.candidates_.sort_unstable_by(|a, b| a.compare(b).cmp(&0));
//|     }
} }
//|
//|     // ---
//|
//|     void recalculate_priority()
//|     {
impl Wishlist__Impl {
fn recalculate_priority(&mut self) {
//|         for (auto& candidate : candidates_)
//|         {
for idx in 0..self.candidates_.len() {
//|             candidate.priority = mediator_.priority(candidate.piece);
// SAFETY: mediator_ outlives this Wishlist, as upstream
let piece = self.candidates_[idx].piece; let priority = self.mediator().priority(piece); self.candidates_[idx].priority = priority;
//|         }
}
//|
//|         std::sort(std::begin(candidates_), std::end(candidates_));
self.candidates_.sort_unstable_by(|a, b| a.compare(b).cmp(&0));
//|     }
} }
//|
//|     // ---
//|
//|     TR_CONSTEXPR20 void resort_piece(CandidateVec::iterator const& pos_old)
//|     {
impl Wishlist__Impl {
fn resort_piece(&mut self, pos_old: usize) {
//|         auto const pos_begin = std::begin(candidates_);
let pos_begin: usize = 0;
//|
//|         // Candidate needs to be moved towards the front of the list
//|         if (auto const pos_next = std::next(pos_old); pos_old > pos_begin && *pos_old < *std::prev(pos_old))
//|         {
let pos_next = pos_old + 1; if pos_old > pos_begin && self.candidates_[pos_old].operator_lt(&self.candidates_[pos_old - 1]) {
//|             auto const pos_new = std::lower_bound(pos_begin, pos_old, *pos_old);
let pos_new = pos_begin + self.candidates_[pos_begin..pos_old].partition_point(|c| c.operator_lt(&self.candidates_[pos_old]));
//|             std::rotate(pos_new, pos_old, pos_next);
self.candidates_[pos_new..pos_next].rotate_right(1);
//|         }
//|         // Candidate needs to be moved towards the end of the list
//|         else if (auto const pos_end = std::end(candidates_); pos_next < pos_end && *pos_next < *pos_old)
//|         {
} else if pos_next < self.candidates_.len() && self.candidates_[pos_next].operator_lt(&self.candidates_[pos_old]) {
let pos_end: usize = self.candidates_.len();
//|             auto const pos_new = std::lower_bound(pos_next, pos_end, *pos_old);
let pos_new = pos_next + self.candidates_[pos_next..pos_end].partition_point(|c| c.operator_lt(&self.candidates_[pos_old]));
//|             std::rotate(pos_old, pos_next, pos_new);
self.candidates_[pos_old..pos_new].rotate_left(pos_next - pos_old);
//|         }
}
//|     }
} }
//|
//|     // ---
//|
//|     CandidateVec candidates_;
// [no-equivalent: field; see struct Wishlist__Impl below]
//|
//|     std::array<libtransmission::ObserverTag, 15U> const tags_;
// [no-equivalent: field; see struct Wishlist__Impl below]
//|
//|     tr_salt_shaker<tr_piece_index_t> salter_ = {};
// [no-equivalent: field; see struct Wishlist__Impl below]
//|
//|     Mediator& mediator_;
// [no-equivalent: field; see struct Wishlist__Impl below]
//| };
pub struct Wishlist__Impl {
candidates_: Wishlist__Impl__CandidateVec,
tags_: [ObserverTag; 15],
salter_: tr_salt_shaker<tr_piece_index_t, 1024>,
mediator_: *mut (dyn Wishlist__Mediator + 'static),
}
//|
//| Wishlist::Impl::Impl(Mediator& mediator_in)
//|     : tags_{ {
//|           // candidates
//|           mediator_in.observe_files_wanted_changed([this](tr_torrent*, tr_file_index_t const*, tr_file_index_t, bool)
//|                                                    { candidate_list_upkeep(); }),
//|           // replication, unrequested
//|           mediator_in.observe_peer_disconnect([this](tr_torrent*, tr_bitfield const& b, tr_bitfield const& ar)
//|                                               { peer_disconnect(b, ar); }),
//|           // unrequested
//|           mediator_in.observe_got_bad_piece([this](tr_torrent*, tr_piece_index_t p) { got_bad_piece(p); }),
//|           // replication
//|           mediator_in.observe_got_bitfield([this](tr_torrent*, tr_bitfield const& b) { inc_replication_bitfield(b); }),
//|           // unrequested
//|           mediator_in.observe_got_block([this](tr_torrent*, tr_block_index_t b) { client_got_block(b); }),
//|           // unrequested
//|           mediator_in.observe_got_choke([this](tr_torrent*, tr_bitfield const& b) { reset_blocks_bitfield(b); }),
//|           // replication
//|           mediator_in.observe_got_have([this](tr_torrent*, tr_piece_index_t p) { inc_replication_piece(p); }),
//|           // replication
//|           mediator_in.observe_got_have_all([this](tr_torrent*) { inc_replication(); }),
//|           // unrequested
//|           mediator_in.observe_got_reject([this](tr_torrent*, tr_peer*, tr_block_index_t b) { reset_block(b); }),
//|           // candidates
//|           mediator_in.observe_piece_completed([this](tr_torrent*, tr_piece_index_t p) { remove_piece(p); }),
//|           // priority
//|           mediator_in.observe_priority_changed([this](tr_torrent*, tr_file_index_t const*, tr_file_index_t, tr_priority_t)
//|                                                { recalculate_priority(); }),
//|           // unrequested
//|           mediator_in.observe_sent_cancel([this](tr_torrent*, tr_peer*, tr_block_index_t b) { reset_block(b); }),
//|           // unrequested
//|           mediator_in.observe_sent_request([this](tr_torrent*, tr_peer*, tr_block_span_t bs) { requested_block_span(bs); }),
//|           // salt
//|           mediator_in.observe_sequential_download_changed([this](tr_torrent*, bool) { recalculate_salt(); }),
//|           // salt
//|           mediator_in.observe_sequential_download_from_piece_changed([this](tr_torrent*, tr_piece_index_t)
//|                                                                      { recalculate_salt(); }),
//|       } }
//|     , mediator_{ mediator_in }
//| {
impl Wishlist__Impl {
pub fn new(mediator_in: &mut dyn Wishlist__Mediator) -> NonNull<Self> {
// [deviation: peer_mgr_wishlist.102]
// SAFETY: the mediator outlives this Wishlist, as upstream; the lifetime is only erased for the stored pointer.
let mediator_ptr: *mut (dyn Wishlist__Mediator + 'static) = unsafe { std::mem::transmute::<*mut dyn Wishlist__Mediator, *mut (dyn Wishlist__Mediator + 'static)>(mediator_in as *mut dyn Wishlist__Mediator) };
// SAFETY: the Box is leaked to this_ptr only until Box::from_raw at the end of this constructor; mediator_ outlives this Wishlist, as upstream
let this_ptr: *mut Self = Box::into_raw(Box::new(Self { candidates_: Vec::new(), tags_: std::array::from_fn(|_| ObserverTag::new()), salter_: tr_salt_shaker::default(), mediator_: mediator_ptr }));
// SAFETY: this_ptr and mediator_ptr are valid until the Box is reclaimed below; the observers are stored in this_ptr's tags_ and the Wishlist owns them.
unsafe {
(*this_ptr).tags_ = [
(*mediator_ptr).observe_files_wanted_changed(Box::new(move |_: (*mut tr_torrent, *const tr_file_index_t, tr_file_index_t, bool)| (*this_ptr).candidate_list_upkeep())),
(*mediator_ptr).observe_peer_disconnect(Box::new(move |(_, b, ar): (*mut tr_torrent, *const tr_bitfield, *const tr_bitfield)| (*this_ptr).peer_disconnect(&*b, &*ar))),
(*mediator_ptr).observe_got_bad_piece(Box::new(move |(_, p): (*mut tr_torrent, tr_piece_index_t)| (*this_ptr).got_bad_piece(p))),
(*mediator_ptr).observe_got_bitfield(Box::new(move |(_, b): (*mut tr_torrent, *const tr_bitfield)| (*this_ptr).inc_replication_bitfield(&*b))),
(*mediator_ptr).observe_got_block(Box::new(move |(_, b): (*mut tr_torrent, tr_block_index_t)| (*this_ptr).client_got_block(b))),
(*mediator_ptr).observe_got_choke(Box::new(move |(_, b): (*mut tr_torrent, *const tr_bitfield)| (*this_ptr).reset_blocks_bitfield(&*b))),
(*mediator_ptr).observe_got_have(Box::new(move |(_, p): (*mut tr_torrent, tr_piece_index_t)| (*this_ptr).inc_replication_piece(p))),
(*mediator_ptr).observe_got_have_all(Box::new(move |_: (*mut tr_torrent,)| (*this_ptr).inc_replication())),
(*mediator_ptr).observe_got_reject(Box::new(move |(_, _, b): (*mut tr_torrent, *mut tr_peer, tr_block_index_t)| (*this_ptr).reset_block(b))),
(*mediator_ptr).observe_piece_completed(Box::new(move |(_, p): (*mut tr_torrent, tr_piece_index_t)| (*this_ptr).remove_piece(p))),
(*mediator_ptr).observe_priority_changed(Box::new(move |_: (*mut tr_torrent, *const tr_file_index_t, tr_file_index_t, tr_priority_t)| (*this_ptr).recalculate_priority())),
(*mediator_ptr).observe_sent_cancel(Box::new(move |(_, _, b): (*mut tr_torrent, *mut tr_peer, tr_block_index_t)| (*this_ptr).reset_block(b))),
(*mediator_ptr).observe_sent_request(Box::new(move |(_, _, bs): (*mut tr_torrent, *mut tr_peer, tr_block_span_t)| (*this_ptr).requested_block_span(bs))),
(*mediator_ptr).observe_sequential_download_changed(Box::new(move |_: (*mut tr_torrent, bool)| (*this_ptr).recalculate_salt())),
(*mediator_ptr).observe_sequential_download_from_piece_changed(Box::new(move |_: (*mut tr_torrent, tr_piece_index_t)| (*this_ptr).recalculate_salt())),
];
(*this_ptr).candidate_list_upkeep();
}
//|     candidate_list_upkeep();
//| }
NonNull::new(this_ptr).expect("Box::into_raw is never null")
} }
//|
//| std::vector<tr_block_span_t> Wishlist::Impl::next(
//|     size_t const n_wanted_blocks,
//|     std::function<bool(tr_piece_index_t)> const& peer_has_piece)
//| {
impl Wishlist__Impl {
pub fn next(&mut self, n_wanted_blocks: usize, peer_has_piece: &mut dyn FnMut(tr_piece_index_t) -> bool) -> Vec<tr_block_span_t> {
//|     if (n_wanted_blocks == 0U)
//|     {
if n_wanted_blocks == 0 {
//|         return {};
return Vec::new();
//|     }
}
//|
//|     auto blocks = small::vector<tr_block_index_t>{};
// [deviation: peer_mgr_wishlist.050]
let mut blocks: Vec<tr_block_index_t> = Vec::new();
//|     blocks.reserve(n_wanted_blocks);
blocks.reserve(n_wanted_blocks);
//|     for (auto const& candidate : candidates_)
//|     {
for candidate in self.candidates_.iter() {
//|         auto const n_added = std::size(blocks);
let n_added = blocks.len();
//|         TR_ASSERT(n_added <= n_wanted_blocks);
TR_ASSERT!(n_added <= n_wanted_blocks);
//|
//|         // do we have enough?
//|         if (n_added >= n_wanted_blocks)
//|         {
if n_added >= n_wanted_blocks {
//|             break;
break;
//|         }
}
//|
//|         // if the peer doesn't have this piece that we want...
//|         if (candidate.replication == 0 || !peer_has_piece(candidate.piece))
//|         {
if candidate.replication == 0 || !peer_has_piece(candidate.piece) {
//|             continue;
continue;
//|         }
}
//|
//|         // walk the blocks in this piece that we don't have or not requested
//|         auto const n_to_add = std::min(std::size(candidate.unrequested), n_wanted_blocks - n_added);
let n_to_add = std::cmp::min(candidate.unrequested.len(), n_wanted_blocks - n_added);
//|         std::copy_n(std::rbegin(candidate.unrequested), n_to_add, std::back_inserter(blocks));
blocks.extend(candidate.unrequested.iter().rev().take(n_to_add).map(|r| r.0));
//|     }
}
//|
//|     // Ensure the list of blocks are sorted
//|     // The list needs to be unique as well, but that should come naturally
//|     std::sort(std::begin(blocks), std::end(blocks));
blocks.sort_unstable();
//|     return make_spans(blocks);
return make_spans(&blocks);
//| }
} }
//|
//| int Wishlist::Impl::Candidate::compare(Candidate const& that) const noexcept
//| {
impl Wishlist__Impl__Candidate {
pub fn compare(&self, that: &Wishlist__Impl__Candidate) -> i32 {
//|     // prefer pieces closer to completion
//|     if (auto const val = tr_compare_3way(std::size(unrequested), std::size(that.unrequested)); val != 0)
//|     {
let val = tr_compare_3way(&self.unrequested.len(), &that.unrequested.len()); if val != 0 {
//|         return val;
return val;
//|     }
}
//|
//|     // prefer higher priority
//|     if (auto const val = tr_compare_3way(priority, that.priority); val != 0)
//|     {
let val = tr_compare_3way(&self.priority, &that.priority); if val != 0 {
//|         return -val;
return -val;
//|     }
}
//|
//|     // prefer rarer pieces
//|     if (auto const val = tr_compare_3way(replication, that.replication); val != 0)
//|     {
let val = tr_compare_3way(&self.replication, &that.replication); if val != 0 {
//|         return val;
return val;
//|     }
}
//|
//|     return tr_compare_3way(salt, that.salt);
return tr_compare_3way(&self.salt, &that.salt);
//| }
} }
//|
//| // ---
//|
//| Wishlist::Wishlist(Mediator& mediator_in)
//|     : impl_{ std::make_unique<Impl>(mediator_in) }
//| {
impl Wishlist {
pub fn new(mediator_in: &mut dyn Wishlist__Mediator) -> Self {
let mut this = Self { impl_: Some(Wishlist__Impl::new(mediator_in)) };
//| }
this
} }
//|
//| Wishlist::~Wishlist() = default;
// [no-equivalent: destructor is implicit]
//|
//| std::vector<tr_block_span_t> Wishlist::next(
//|     size_t const n_wanted_blocks,
//|     std::function<bool(tr_piece_index_t)> const& peer_has_piece)
//| {
impl Wishlist {
pub fn next(&mut self, n_wanted_blocks: usize, peer_has_piece: &mut dyn FnMut(tr_piece_index_t) -> bool) -> Vec<tr_block_span_t> {
//|     return impl_->next(n_wanted_blocks, peer_has_piece);
// [deviation: peer_mgr_wishlist.111] Wishlist holds NonNull from one Box::into_raw, freed by Drop (BUG-03)
// SAFETY: impl_ is set from Box::into_raw until Drop, and it is reached only through this pointer
return unsafe { self.impl_.unwrap().as_mut() }.next(n_wanted_blocks, peer_has_piece);
//| }
} }
