use crate::*;
//@ rewritten-from: libtransmission/peer-mgr-wishlist.h
//@ rewritten-from: libtransmission/peer-mgr-wishlist.cc
// This file Copyright © Mnemosyne LLC.
// It may be used under GPLv2 (SPDX: GPL-2.0-only), GPLv3 (SPDX: GPL-3.0-only),
// or any future license endorsed by Mnemosyne LLC.
// License text can be found in the licenses/ folder.
//
// RW-14: the wishlist is plain data, `Wishlist { candidates_, salter_ }`. The swarm calls the `on_*`
// methods at the places where it used to emit an observable (and from its own handlers of the
// torrent's signals); the methods that read torrent state take the mediator as an argument for the
// call, so the wishlist stores no pointer to it and no observer tags.
use std::cmp::Reverse;
use std::collections::BTreeSet;
use std::ops::Bound;

use crate::bitfield::*;
use crate::crypto_utils::*;
use crate::peer_common::*;
use crate::tr_macros::*;
use crate::transmission::*;
use crate::utils::*;

/// What the wishlist reads from the torrent and the swarm.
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
}

// [deviation: peer_mgr_wishlist.002]
fn make_spans(blocks: &[tr_block_index_t]) -> Vec<tr_block_span_t> {
    if blocks.is_empty() {
        return Vec::new();
    }

    let mut spans: Vec<tr_block_span_t> = Vec::new();
    spans.reserve(blocks.len());

    let mut span_begin: usize = 0;
    let end: usize = blocks.len();
    while span_begin != end {
        let not_adjacent = |lhs: tr_block_index_t, rhs: tr_block_index_t| -> bool { lhs.wrapping_add(1) != rhs };
        // [gap: stl adjacent_find]
        let span_end: usize = std::cmp::min(blocks[span_begin..end].windows(2).position(|w| not_adjacent(w[0], w[1])).map_or(end, |i| span_begin + i), end - 1);
        spans.push(tr_block_span_t { begin: blocks[span_begin], end: blocks[span_end].wrapping_add(1) });
        span_begin = span_end + 1;
    }
    spans
}

#[derive(Clone)]
pub struct Wishlist__Candidate {
    pub piece: tr_piece_index_t,
    pub block_span: tr_block_span_t,
    pub raw_block_span: tr_block_span_t,
    // [deviation: peer_mgr_wishlist.001]
    pub unrequested: BTreeSet<Reverse<tr_block_index_t>>,
    pub replication: usize,
    pub priority: tr_priority_t,
    pub salt: tr_piece_index_t,
}

impl Wishlist__Candidate {
    pub fn new(piece_in: tr_piece_index_t, salt_in: tr_piece_index_t, mediator: &dyn Wishlist__Mediator) -> Self {
        let block_span = mediator.block_span(piece_in);
        let mut unrequested = BTreeSet::new();
        for block in (block_span.begin..block_span.end).rev() {
            if !mediator.client_has_block(block) {
                unrequested.insert(Reverse(block));
            }
        }
        Self {
            piece: piece_in,
            block_span,
            raw_block_span: block_span,
            unrequested,
            replication: mediator.count_piece_replication(piece_in),
            priority: mediator.priority(piece_in),
            salt: salt_in,
        }
    }

    pub fn operator_lt(&self, that: &Wishlist__Candidate) -> bool {
        self.compare(that) < 0
    }

    pub fn block_belongs(&self, block: tr_block_index_t) -> bool {
        self.block_span.begin <= block && block < self.block_span.end
    }

    pub fn compare(&self, that: &Wishlist__Candidate) -> i32 {
        // prefer pieces closer to completion
        let val = tr_compare_3way(&self.unrequested.len(), &that.unrequested.len());
        if val.is_ne() {
            return val as i32;
        }

        // prefer higher priority
        let val = tr_compare_3way(&self.priority, &that.priority);
        if val.is_ne() {
            return val.reverse() as i32;
        }

        // prefer rarer pieces
        let val = tr_compare_3way(&self.replication, &that.replication);
        if val.is_ne() {
            return val as i32;
        }

        tr_compare_3way(&self.salt, &that.salt) as i32
    }
}

pub struct Wishlist {
    candidates_: Vec<Wishlist__Candidate>,
    salter_: tr_salt_shaker<tr_piece_index_t, 1024>,
}

impl Wishlist {
    pub fn new(med: &dyn Wishlist__Mediator) -> Self {
        let mut this = Self { candidates_: Vec::new(), salter_: tr_salt_shaker::default() };
        this.upkeep(med);
        this
    }

    // the next blocks that we should request from a peer
    pub fn next(&mut self, _med: &dyn Wishlist__Mediator, n_wanted_blocks: usize, peer_has_piece: &mut dyn FnMut(tr_piece_index_t) -> bool) -> Vec<tr_block_span_t> {
        if n_wanted_blocks == 0 {
            return Vec::new();
        }

        // [deviation: peer_mgr_wishlist.050]
        let mut blocks: Vec<tr_block_index_t> = Vec::new();
        blocks.reserve(n_wanted_blocks);
        for candidate in self.candidates_.iter() {
            let n_added = blocks.len();
            TR_ASSERT!(n_added <= n_wanted_blocks);

            // do we have enough?
            if n_added >= n_wanted_blocks {
                break;
            }

            // if the peer doesn't have this piece that we want...
            if candidate.replication == 0 || !peer_has_piece(candidate.piece) {
                continue;
            }

            // walk the blocks in this piece that we don't have or not requested
            let n_to_add = std::cmp::min(candidate.unrequested.len(), n_wanted_blocks - n_added);
            blocks.extend(candidate.unrequested.iter().rev().take(n_to_add).map(|r| r.0));
        }

        // Ensure the list of blocks are sorted
        // The list needs to be unique as well, but that should come naturally
        blocks.sort_unstable();
        make_spans(&blocks)
    }

    // the files wanted, or the pieces wanted or had, changed
    pub fn upkeep(&mut self, med: &dyn Wishlist__Mediator) {
        let mut n_old_c: usize = self.candidates_.len();
        let n_pieces = med.piece_count();
        self.candidates_.reserve(n_pieces as usize);
        self.candidates_.sort_unstable_by(|lhs, rhs| lhs.piece.cmp(&rhs.piece));

        let mut prev: Option<usize> = None;
        // [deviation: peer_mgr_wishlist.110]
        let mut piece: tr_piece_index_t = 0;
        let mut idx_c: usize = 0;
        while piece < n_pieces {
            let existing_candidate = idx_c < n_old_c && piece == self.candidates_[idx_c].piece;
            let client_wants_piece = med.client_wants_piece(piece);
            let client_has_piece = med.client_has_piece(piece);

            if client_wants_piece && !client_has_piece {
                if existing_candidate {
                    let candidate: usize = idx_c;
                    let begin = self.candidates_[candidate].block_span.begin;
                    if let Some(prev_idx) = prev {
                        let previous_end = self.candidates_[prev_idx].block_span.end;
                        let mut i: tr_block_index_t = previous_end;
                        while i > begin {
                            self.candidates_[prev_idx].unrequested.remove(&Reverse(i - 1));
                            i -= 1;
                        }
                        self.candidates_[prev_idx].block_span.end = std::cmp::min(previous_end, begin);
                    }
                    idx_c += 1;
                    prev = Some(candidate);
                } else {
                    let salt = self.get_salt(med, piece);
                    self.candidates_.push(Wishlist__Candidate::new(piece, salt, med));
                    let candidate: usize = self.candidates_.len() - 1;
                    let begin = self.candidates_[candidate].block_span.begin;
                    if let Some(prev_idx) = prev {
                        let previous_end = self.candidates_[prev_idx].block_span.end;
                        let mut i: tr_block_index_t = previous_end;
                        while i > begin {
                            self.candidates_[candidate].unrequested.remove(&Reverse(i - 1));
                            i -= 1;
                        }
                        self.candidates_[candidate].block_span.begin = std::cmp::max(previous_end, begin);
                    }
                    prev = Some(candidate);
                }
            } else if existing_candidate {
                let iter: usize = idx_c;
                if let Some(prev_idx) = prev.filter(|&p| self.candidates_[p].piece.wrapping_add(1) == self.candidates_[iter].piece) {
                    let mut i: tr_block_index_t = self.candidates_[prev_idx].raw_block_span.end;
                    while i > self.candidates_[prev_idx].block_span.end {
                        let block = i - 1;
                        if self.candidates_[iter].unrequested.contains(&Reverse(block)) {
                            self.candidates_[prev_idx].unrequested.insert(Reverse(block));
                        }
                        i -= 1;
                    }
                    self.candidates_[prev_idx].block_span.end = self.candidates_[prev_idx].raw_block_span.end;
                }
                let idx_next = idx_c + 1;
                if idx_next < n_old_c && self.candidates_[idx_next].piece == self.candidates_[iter].piece.wrapping_add(1) {
                    let next: usize = idx_next;
                    let mut i: tr_block_index_t = self.candidates_[next].block_span.begin;
                    while i > self.candidates_[next].raw_block_span.begin {
                        let block = i - 1;
                        if self.candidates_[iter].unrequested.contains(&Reverse(block)) {
                            self.candidates_[next].unrequested.insert(Reverse(block));
                        }
                        i -= 1;
                    }
                    self.candidates_[next].block_span.begin = self.candidates_[next].raw_block_span.begin;
                }
                self.candidates_.remove(iter);
                n_old_c -= 1;
                prev = None;
            }
            piece = piece.wrapping_add(1);
        }

        self.sort_candidates();
    }

    pub fn on_files_wanted_changed(&mut self, med: &dyn Wishlist__Mediator) {
        self.upkeep(med);
    }

    pub fn on_peer_disconnect(&mut self, have: &tr_bitfield, requests: &tr_bitfield) {
        self.dec_replication_bitfield(have);
        self.reset_blocks_bitfield(requests);
    }

    pub fn on_got_bad_piece(&mut self, med: &dyn Wishlist__Mediator, piece: tr_piece_index_t) {
        let iter = self.find_by_piece(piece);
        let salt = self.get_salt(med, piece);
        let iter = if iter != self.candidates_.len() {
            self.candidates_[iter] = Wishlist__Candidate::new(piece, salt, med);
            iter
        } else {
            self.candidates_.insert(iter, Wishlist__Candidate::new(piece, salt, med));
            iter
        };

        if piece > 0 {
            let prev = self.find_by_piece(piece.wrapping_sub(1));
            if prev != self.candidates_.len() {
                self.candidates_[iter].block_span.begin = std::cmp::max(self.candidates_[iter].block_span.begin, self.candidates_[prev].block_span.end);
                TR_ASSERT!(self.candidates_[iter].block_span.begin == self.candidates_[prev].block_span.end);

                let mut i = self.candidates_[iter].block_span.begin;
                while i > self.candidates_[iter].raw_block_span.begin {
                    let block = i.wrapping_sub(1);
                    self.candidates_[prev].unrequested.insert(Reverse(block));
                    self.candidates_[iter].unrequested.remove(&Reverse(block));
                    i = i.wrapping_sub(1);
                }
            }
        }

        if piece < med.piece_count().wrapping_sub(1) {
            let next = self.find_by_piece(piece.wrapping_add(1));
            if next != self.candidates_.len() {
                self.candidates_[iter].block_span.end = std::cmp::min(self.candidates_[iter].block_span.end, self.candidates_[next].block_span.begin);
                TR_ASSERT!(self.candidates_[iter].block_span.end == self.candidates_[next].block_span.begin);

                let mut i = self.candidates_[iter].raw_block_span.end;
                while i > self.candidates_[iter].block_span.end {
                    let block = i.wrapping_sub(1);
                    self.candidates_[next].unrequested.insert(Reverse(block));
                    self.candidates_[iter].unrequested.remove(&Reverse(block));
                    i = i.wrapping_sub(1);
                }
            }
        }

        self.sort_candidates();
    }

    pub fn on_got_bitfield(&mut self, bitfield: &tr_bitfield) {
        if bitfield.has_none() {
            return;
        }
        if bitfield.has_all() {
            self.inc_replication();
            return;
        }
        for candidate in self.candidates_.iter_mut() {
            if bitfield.test(candidate.piece as usize) {
                candidate.replication = candidate.replication.wrapping_add(1);
            }
        }
        self.sort_candidates();
    }

    pub fn on_got_block(&mut self, block: tr_block_index_t) {
        let iter = self.find_by_block(block);
        if iter != self.candidates_.len() {
            self.candidates_[iter].unrequested.remove(&Reverse(block));
            self.resort_piece(iter);
        }
    }

    pub fn on_got_choke(&mut self, requests: &tr_bitfield) {
        self.reset_blocks_bitfield(requests);
    }

    pub fn on_got_have(&mut self, piece: tr_piece_index_t) {
        let iter = self.find_by_piece(piece);
        if iter != self.candidates_.len() {
            self.candidates_[iter].replication = self.candidates_[iter].replication.wrapping_add(1);
            self.resort_piece(iter);
        }
    }

    pub fn on_got_have_all(&mut self) {
        self.inc_replication();
    }

    pub fn on_got_reject(&mut self, block: tr_block_index_t) {
        self.reset_block(block);
    }

    pub fn on_piece_completed(&mut self, piece: tr_piece_index_t) {
        let iter = self.find_by_piece(piece);
        if iter != self.candidates_.len() {
            self.candidates_.remove(iter);
        }
    }

    pub fn on_priority_changed(&mut self, med: &dyn Wishlist__Mediator) {
        for idx in 0..self.candidates_.len() {
            let piece = self.candidates_[idx].piece;
            self.candidates_[idx].priority = med.priority(piece);
        }
        self.sort_candidates();
    }

    pub fn on_sent_cancel(&mut self, block: tr_block_index_t) {
        self.reset_block(block);
    }

    pub fn on_sent_request(&mut self, block_span: tr_block_span_t) {
        let mut block = block_span.begin;
        while block < block_span.end {
            let it_p = self.find_by_block(block);
            if it_p == self.candidates_.len() {
                break;
            }

            let unreq = &mut self.candidates_[it_p].unrequested;
            let mut it_b_end: Bound<Reverse<tr_block_index_t>> = Bound::Unbounded;
            // [upstream-bug: UB-peer_mgr_wishlist-001]
            // [deviation: peer_mgr_wishlist.113] empty unrequested set is not unwrapped (BUG-03)
            it_b_end = match unreq.last() {
                Some(last) if last.0 >= block_span.begin => it_b_end,
                _ => Bound::Included(Reverse(block_span.begin)),
            };
            let mut it_b_begin: Bound<Reverse<tr_block_index_t>> = Bound::Unbounded;
            // [deviation: peer_mgr_wishlist.113] empty unrequested set is not unwrapped (BUG-03)
            it_b_begin = match unreq.first() {
                Some(first) if first.0 < block_span.end => it_b_begin,
                _ => Bound::Excluded(Reverse(block_span.end)),
            };
            let doomed: Vec<Reverse<tr_block_index_t>> = unreq.range((it_b_begin, it_b_end)).copied().collect();
            for k in doomed {
                unreq.remove(&k);
            }

            block = self.candidates_[it_p].block_span.end;
            self.resort_piece(it_p);
        }
    }

    pub fn on_sequential_download_changed(&mut self, med: &dyn Wishlist__Mediator) {
        self.recalculate_salt(med);
    }

    pub fn on_sequential_download_from_piece_changed(&mut self, med: &dyn Wishlist__Mediator) {
        self.recalculate_salt(med);
    }

    fn sort_candidates(&mut self) {
        self.candidates_.sort_unstable_by(|a, b| a.compare(b).cmp(&0));
    }

    fn dec_replication(&mut self) {
        self.candidates_.iter_mut().for_each(|candidate| candidate.replication = candidate.replication.wrapping_sub(1));
    }

    fn dec_replication_bitfield(&mut self, bitfield: &tr_bitfield) {
        if bitfield.has_none() {
            return;
        }
        if bitfield.has_all() {
            self.dec_replication();
            return;
        }
        for candidate in self.candidates_.iter_mut() {
            if bitfield.test(candidate.piece as usize) {
                candidate.replication = candidate.replication.wrapping_sub(1);
            }
        }
        self.sort_candidates();
    }

    fn inc_replication(&mut self) {
        self.candidates_.iter_mut().for_each(|candidate| candidate.replication = candidate.replication.wrapping_add(1));
    }

    fn reset_block(&mut self, block: tr_block_index_t) {
        let it_p = self.find_by_block(block);
        if it_p != self.candidates_.len() {
            self.candidates_[it_p].unrequested.insert(Reverse(block));
            self.resort_piece(it_p);
        }
    }

    fn reset_blocks_bitfield(&mut self, requests: &tr_bitfield) {
        for candidate in self.candidates_.iter_mut() {
            let (begin, end) = (candidate.block_span.begin, candidate.block_span.end);
            if requests.count__2(begin as usize, end as usize) == 0 {
                continue;
            }
            let mut i = end;
            while i > begin {
                let block = i.wrapping_sub(1);
                if requests.test(block as usize) {
                    candidate.unrequested.insert(Reverse(block));
                }
                i = i.wrapping_sub(1);
            }
        }
        self.sort_candidates();
    }

    fn find_by_piece(&self, piece: tr_piece_index_t) -> usize {
        self.candidates_.iter().position(|c| c.piece == piece).unwrap_or(self.candidates_.len())
    }

    fn find_by_block(&self, block: tr_block_index_t) -> usize {
        self.candidates_.iter().position(|c| c.block_belongs(block)).unwrap_or(self.candidates_.len())
    }

    fn get_salt(&mut self, med: &dyn Wishlist__Mediator, piece: tr_piece_index_t) -> tr_piece_index_t {
        let is_sequential = med.is_sequential_download();
        let sequential_download_from_piece = med.sequential_download_from_piece();
        let n_pieces = med.piece_count();

        if !is_sequential {
            return self.salter_.operator_call();
        }

        if piece == 0 {
            return 0;
        }

        if piece == n_pieces.wrapping_sub(1) {
            return 1;
        }

        if sequential_download_from_piece <= 1 {
            return piece.wrapping_add(1);
        }

        if piece < sequential_download_from_piece {
            return n_pieces.wrapping_sub(sequential_download_from_piece.wrapping_sub(piece));
        }

        piece.wrapping_sub(sequential_download_from_piece).wrapping_add(2)
    }

    fn recalculate_salt(&mut self, med: &dyn Wishlist__Mediator) {
        for idx in 0..self.candidates_.len() {
            let piece = self.candidates_[idx].piece;
            let salt = self.get_salt(med, piece);
            self.candidates_[idx].salt = salt;
        }
        self.sort_candidates();
    }

    fn resort_piece(&mut self, pos_old: usize) {
        let pos_begin: usize = 0;
        let pos_next = pos_old + 1;
        if pos_old > pos_begin && self.candidates_[pos_old].operator_lt(&self.candidates_[pos_old - 1]) {
            let pos_new = pos_begin + self.candidates_[pos_begin..pos_old].partition_point(|c| c.operator_lt(&self.candidates_[pos_old]));
            self.candidates_[pos_new..pos_next].rotate_right(1);
        } else if pos_next < self.candidates_.len() && self.candidates_[pos_next].operator_lt(&self.candidates_[pos_old]) {
            let pos_end: usize = self.candidates_.len();
            let pos_new = pos_next + self.candidates_[pos_next..pos_end].partition_point(|c| c.operator_lt(&self.candidates_[pos_old]));
            self.candidates_[pos_old..pos_new].rotate_left(pos_next - pos_old);
        }
    }
}
