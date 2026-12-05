use tr_codec::crypto::Xoshiro256;

use super::{History, Rates};

#[derive(Clone, Debug, Default)]
pub(in crate::bandwidth) struct Band {
    pub(super) left: Option<u64>,
    pub(super) webseed_debt: u64,
    pub(super) raw: History,
    pub(super) piece: History,
}

impl Band {
    pub(super) fn has_limit_or_debt(&self, limit: Option<u64>) -> bool {
        limit.is_some() || self.left.is_some() || self.webseed_debt > 0
    }

    pub(super) fn refill(&mut self, limit: Option<u64>, period_ms: u64) {
        if limit.is_none() {
            self.webseed_debt = 0;
        }
        self.left = limit.map(|speed| {
            let tokens = speed.saturating_mul(period_ms) / 1000;
            let paid = tokens.min(self.webseed_debt);
            self.webseed_debt -= paid;
            tokens - paid
        });
    }

    pub(super) fn clamp(&self, requested: u64) -> u64 {
        self.left.map_or(requested, |left| left.min(requested))
    }

    pub(super) fn consume(&mut self, bytes: u64, piece: bool, now_ms: i64) {
        if piece {
            self.piece.add(now_ms, bytes);
        } else {
            self.raw.add(now_ms, bytes);
            if let Some(left) = &mut self.left {
                *left = left.saturating_sub(bytes);
            }
        }
    }

    pub(super) fn reserve(&mut self, bytes: u64) {
        if let Some(left) = &mut self.left {
            *left = left.saturating_sub(bytes);
        }
    }

    pub(super) fn reserve_webseed(&mut self, bytes: u64, limited: bool) -> u64 {
        if !limited {
            return 0;
        }
        let left = self.left.get_or_insert(0);
        let borrowed = bytes.saturating_sub(*left);
        self.webseed_debt = self.webseed_debt.saturating_add(borrowed);
        *left = left.saturating_sub(bytes);
        borrowed
    }

    pub(super) fn refund_webseed(
        &mut self,
        reserved: u64,
        used: u64,
        borrowed: u64,
        limit: Option<u64>,
    ) {
        let Some(rate) = limit else {
            self.left = None;
            self.webseed_debt = 0;
            return;
        };
        let refund = reserved.saturating_sub(used);
        let repay = refund.min(borrowed).min(self.webseed_debt);
        self.webseed_debt = self.webseed_debt.saturating_sub(repay);
        let left = self.left.get_or_insert(0);
        let cap = rate.saturating_mul(crate::bandwidth::BANDWIDTH_PERIOD_MS) / 1000;
        *left = left.saturating_add(refund.saturating_sub(repay)).min(cap);
    }

    pub(super) fn rates(&self, now_ms: i64) -> Rates {
        Rates {
            raw_bytes_per_second: self.raw.speed(now_ms),
            piece_bytes_per_second: self.piece.speed(now_ms),
        }
    }
}

pub(super) fn cap_share(share: u64, left: Option<u64>, weight: u64, total: u64) -> u64 {
    left.filter(|_| total > 0).map_or(share, |l| {
        share.min(((u128::from(l) * u128::from(weight)) / u128::from(total)) as u64)
    })
}

pub(super) fn shuffle<T>(items: &mut [T], rng: &mut Xoshiro256) {
    for len in (2..=items.len()).rev() {
        let swap_with = (rng.next_u64() % len as u64) as usize;
        items.swap(swap_with, len - 1);
    }
}
