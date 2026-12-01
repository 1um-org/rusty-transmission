//! Rarest-first and endgame block wishlist (`<=32` request window, `UB-peer_mgr_wishlist-001` guard).

use std::cmp::Ordering;
use std::collections::{BTreeMap, BTreeSet};

use tr_codec::bitfield::Bitfield;
use tr_codec::crypto::Xoshiro256;
use tr_codec::geometry::Span;

pub const MAX_REQUEST_WINDOW: usize = 32;

pub trait WishlistMediator {
    fn client_has_block(&self, block: u32) -> bool;
    fn client_has_piece(&self, piece: u32) -> bool;
    fn client_wants_piece(&self, piece: u32) -> bool;
    fn is_sequential_download(&self) -> bool;
    fn sequential_download_from_piece(&self) -> u32;
    fn count_piece_replication(&self, piece: u32) -> usize;
    fn block_span(&self, piece: u32) -> Span<u32>;
    fn piece_count(&self) -> u32;
    fn priority(&self, piece: u32) -> i8;
}

/// Groups a sorted slice of block indices into contiguous half-open `[begin, end)` spans.
pub fn requested_block_span(blocks: &[u32]) -> Vec<Span<u32>> {
    let mut spans = Vec::new();
    for &block in blocks {
        match spans.last_mut() {
            Some(Span { end, .. }) if *end == block => *end = block.saturating_add(1),
            _ => spans.push(Span {
                begin: block,
                end: block.saturating_add(1),
            }),
        }
    }
    spans
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Candidate {
    pub piece: u32,
    pub block_span: Span<u32>,
    pub unrequested: BTreeSet<u32>,
    pub requested: BTreeSet<u32>,
    pub replication: usize,
    pub priority: i8,
    pub salt: u32,
}

impl Candidate {
    pub fn new(piece: u32, salt: u32, med: &dyn WishlistMediator) -> Self {
        let block_span = med.block_span(piece);
        let unrequested = (block_span.begin..block_span.end)
            .filter(|&b| !med.client_has_block(b))
            .collect();
        Self {
            piece,
            block_span,
            unrequested,
            requested: BTreeSet::new(),
            replication: med.count_piece_replication(piece),
            priority: med.priority(piece),
            salt,
        }
    }

    pub const fn block_belongs(&self, block: u32) -> bool {
        self.block_span.begin <= block && block < self.block_span.end
    }

    pub fn compare(&self, other: &Self) -> Ordering {
        self.unrequested
            .len()
            .cmp(&other.unrequested.len())
            .then_with(|| other.priority.cmp(&self.priority))
            .then_with(|| self.replication.cmp(&other.replication))
            .then_with(|| self.salt.cmp(&other.salt))
    }
}

#[derive(Debug, Clone)]
pub struct Wishlist {
    candidates: Vec<Candidate>,
    rng: Xoshiro256,
}

impl Wishlist {
    pub fn new(med: &dyn WishlistMediator, seed: u64) -> Self {
        let mut this = Self {
            candidates: Vec::new(),
            rng: Xoshiro256::from_seed(seed),
        };
        this.upkeep(med);
        this
    }

    pub fn candidates(&self) -> &[Candidate] {
        &self.candidates
    }

    pub fn is_endgame(&self) -> bool {
        !self.candidates.is_empty()
            && self.candidates.iter().all(|c| c.unrequested.is_empty())
            && self.candidates.iter().any(|c| !c.requested.is_empty())
    }

    /// Selects up to `min(n_wanted_blocks, 32)` rarest-first (or endgame) blocks for a peer.
    pub fn next(
        &self,
        n_wanted_blocks: usize,
        mut peer_has_piece: impl FnMut(u32) -> bool,
    ) -> Vec<Span<u32>> {
        let limit = n_wanted_blocks.min(MAX_REQUEST_WINDOW);
        if limit == 0 {
            return Vec::new();
        }
        let (mut blocks, mut eligible) = (Vec::with_capacity(limit), Vec::new());
        for c in self
            .candidates
            .iter()
            .filter(|c| c.replication > 0 && peer_has_piece(c.piece))
        {
            if blocks.len() >= limit {
                break;
            }
            eligible.push(c);
            blocks.extend(c.unrequested.iter().copied().take(limit - blocks.len()));
        }
        if blocks.len() < limit && self.is_endgame() {
            for c in eligible {
                if blocks.len() >= limit {
                    break;
                }
                blocks.extend(c.requested.iter().copied().take(limit - blocks.len()));
            }
        }
        blocks.sort_unstable();
        blocks.dedup();
        requested_block_span(&blocks)
    }

    pub fn upkeep(&mut self, med: &dyn WishlistMediator) {
        let mut prev: BTreeMap<u32, Candidate> = std::mem::take(&mut self.candidates)
            .into_iter()
            .map(|c| (c.piece, c))
            .collect();
        for piece in 0..med.piece_count() {
            if med.client_wants_piece(piece) && !med.client_has_piece(piece) {
                let mut c = prev.remove(&piece).unwrap_or_else(|| {
                    let s = self.get_salt(med, piece);
                    Candidate::new(piece, s, med)
                });
                (c.priority, c.replication) =
                    (med.priority(piece), med.count_piece_replication(piece));
                self.candidates.push(c);
            }
        }
        self.candidates.sort_unstable_by(Candidate::compare);
    }

    pub fn on_got_have(&mut self, piece: u32) {
        if let Some(c) = self.candidates.iter_mut().find(|c| c.piece == piece) {
            c.replication = c.replication.saturating_add(1);
            self.candidates.sort_unstable_by(Candidate::compare);
        }
    }

    /// Marks `span` as requested, guarding empty `unrequested` sets (`UB-peer_mgr_wishlist-001`).
    pub fn on_sent_request(&mut self, span: Span<u32>) {
        if span.begin >= span.end {
            return;
        }
        let mut changed = false;
        for c in &mut self.candidates {
            if c.block_span.end <= span.begin
                || c.block_span.begin >= span.end
                || c.unrequested.is_empty()
            {
                continue;
            }
            let moved: Vec<u32> = c.unrequested.range(span.begin..span.end).copied().collect();
            for b in moved {
                c.unrequested.remove(&b);
                c.requested.insert(b);
                changed = true;
            }
        }
        if changed {
            self.candidates.sort_unstable_by(Candidate::compare);
        }
    }

    pub fn on_got_block(&mut self, block: u32) {
        if let Some(c) = self.candidates.iter_mut().find(|c| c.block_belongs(block))
            && (c.unrequested.remove(&block) | c.requested.remove(&block))
        {
            self.candidates.sort_unstable_by(Candidate::compare);
        }
    }

    pub fn reset_block(&mut self, block: u32) {
        if let Some(c) = self.candidates.iter_mut().find(|c| c.block_belongs(block))
            && c.requested.remove(&block)
        {
            c.unrequested.insert(block);
            self.candidates.sort_unstable_by(Candidate::compare);
        }
    }

    pub fn on_piece_completed(&mut self, piece: u32) {
        self.candidates.retain(|c| c.piece != piece);
    }

    pub fn on_got_bad_piece(&mut self, med: &dyn WishlistMediator, piece: u32) {
        self.on_piece_completed(piece);
        let salt = self.get_salt(med, piece);
        self.candidates.push(Candidate::new(piece, salt, med));
        self.candidates.sort_unstable_by(Candidate::compare);
    }

    pub fn on_refresh_policy(&mut self, med: &dyn WishlistMediator, re_salt: bool) {
        for i in 0..self.candidates.len() {
            let Some(piece) = self.candidates.get(i).map(|c| c.piece) else {
                continue;
            };
            let salt = re_salt.then(|| self.get_salt(med, piece));
            if let Some(c) = self.candidates.get_mut(i) {
                c.priority = med.priority(piece);
                if let Some(s) = salt {
                    c.salt = s;
                }
            }
        }
        self.candidates.sort_unstable_by(Candidate::compare);
    }

    pub fn reset_blocks(&mut self, requests: &Bitfield) {
        for c in &mut self.candidates {
            if requests.count_range(c.block_span.begin as usize, c.block_span.end as usize) > 0 {
                for b in c.block_span.begin..c.block_span.end {
                    if requests.test(b as usize) && c.requested.remove(&b) {
                        c.unrequested.insert(b);
                    }
                }
            }
        }
        self.candidates.sort_unstable_by(Candidate::compare);
    }

    pub fn adjust_replication(&mut self, bf: &Bitfield, inc: bool) {
        if bf.has_none() {
            return;
        }
        let all = bf.has_all();
        for c in &mut self.candidates {
            if all || bf.test(c.piece as usize) {
                c.replication = if inc {
                    c.replication.saturating_add(1)
                } else {
                    c.replication.saturating_sub(1)
                };
            }
        }
        if !all {
            self.candidates.sort_unstable_by(Candidate::compare);
        }
    }

    fn get_salt(&mut self, med: &dyn WishlistMediator, piece: u32) -> u32 {
        if !med.is_sequential_download() {
            return self.rng.next_u64() as u32;
        }
        let (n, from) = (med.piece_count(), med.sequential_download_from_piece());
        match piece {
            0 => 0,
            p if p == n.saturating_sub(1) => 1,
            p if from <= 1 => p.saturating_add(1),
            p if p < from => n.saturating_sub(from.saturating_sub(p)),
            p => p.saturating_sub(from).saturating_add(2),
        }
    }
}
