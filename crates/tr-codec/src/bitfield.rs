//! BEP 3 MSB-first piece bitfield with have-all and have-none fast paths.

use crate::CodecError;

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Bitfield {
    flags: Vec<u8>,
    bit_count: usize,
    true_count: usize,
    have_all_hint: bool,
    have_none_hint: bool,
}

impl Bitfield {
    pub fn new(bit_count: usize) -> Self {
        Self {
            bit_count,
            ..Self::default()
        }
    }

    pub fn set_has_all(&mut self) {
        self.flags = Vec::new();
        (self.true_count, self.have_all_hint, self.have_none_hint) = (self.bit_count, true, false);
    }
    pub fn set_has_none(&mut self) {
        self.flags = Vec::new();
        (self.true_count, self.have_all_hint, self.have_none_hint) = (0, false, true);
    }
    pub const fn has_all(&self) -> bool {
        self.have_all_hint || (self.bit_count > 0 && self.bit_count == self.true_count)
    }
    pub const fn has_none(&self) -> bool {
        self.have_none_hint || (self.bit_count > 0 && self.true_count == 0)
    }

    pub fn test(&self, bit: usize) -> bool {
        !(self.bit_count > 0 && bit >= self.bit_count)
            && (self.has_all()
                || (!self.has_none()
                    && self
                        .flags
                        .get(bit >> 3)
                        .is_some_and(|&b| (b & (0x80u8 >> (bit & 7))) != 0)))
    }

    pub const fn count(&self) -> usize {
        self.true_count
    }
    pub const fn size(&self) -> usize {
        self.bit_count
    }
    pub const fn is_empty(&self) -> bool {
        self.bit_count == 0
    }
    pub fn is_valid(&self) -> bool {
        self.flags.is_empty() || self.true_count == pop_bytes(&self.flags)
    }

    pub fn count_range(&self, begin: usize, end: usize) -> usize {
        let end = end.min(self.bit_count);
        if self.bit_count == 0 || begin >= end || self.has_none() {
            return 0;
        }
        if self.has_all() {
            return end - begin;
        }
        let (fb, lb) = (begin >> 3, (end - 1) >> 3);
        if fb >= self.flags.len() {
            return 0;
        }
        let (fm, lm) = (0xffu8 >> (begin & 7), 0xffu8 << (7 - ((end - 1) & 7)));
        let pop = |i: usize, m: u8| -> usize {
            self.flags
                .get(i)
                .map_or(0, |&b| (b & m).count_ones() as usize)
        };
        if fb == lb {
            return pop(fb, fm & lm);
        }
        let mid = self
            .flags
            .get((fb + 1)..self.flags.len().min(lb))
            .map_or(0, pop_bytes);
        pop(fb, fm) + mid + pop(lb, lm)
    }

    pub fn percent(&self) -> f32 {
        if self.has_all() {
            1.0
        } else if self.has_none() || self.bit_count == 0 {
            0.0
        } else {
            self.true_count as f32 / self.bit_count as f32
        }
    }

    pub fn raw_slice(&self) -> Option<&[u8]> {
        (!self.flags.is_empty()).then_some(self.flags.as_slice())
    }
    pub fn raw(&self) -> Vec<u8> {
        if !self.flags.is_empty() {
            return self.flags.clone();
        }
        let mut out = vec![0u8; self.bit_count.div_ceil(8)];
        if self.has_all() {
            out.fill(0xff);
            mask_spare(&mut out, self.bit_count);
        }
        out
    }

    pub fn set_raw(&mut self, raw: &[u8]) -> Result<(), CodecError> {
        if raw.len() != self.bit_count.div_ceil(8) {
            return Err(CodecError::Invalid("bitfield byte length mismatch".into()));
        }
        let mut v = raw.to_vec();
        mask_spare(&mut v, self.bit_count);
        let err = || CodecError::Invalid("spare bits set".into());
        self.flags = (v == raw).then_some(v).ok_or_else(err)?;
        self.finalize_flags();
        Ok(())
    }

    pub fn set_from_bools(&mut self, flags: &[bool]) -> Result<(), CodecError> {
        if flags.len() != self.bit_count {
            return Err(CodecError::Invalid("bitfield bool length mismatch".into()));
        }
        self.flags.clear();
        self.flags.resize(self.bit_count.div_ceil(8), 0);
        let mut n = 0usize;
        for (i, &val) in flags.iter().enumerate() {
            if val {
                n += 1;
                if let Some(b) = self.flags.get_mut(i >> 3) {
                    *b |= 0x80u8 >> (i & 7);
                }
            }
        }
        self.set_true_count(n);
        Ok(())
    }

    pub fn set(&mut self, nth: usize, value: bool) {
        if self.bit_count == 0 || nth >= self.bit_count || self.test(nth) == value {
            return;
        }
        self.ensure_flags_alloced();
        if let Some(b) = self.flags.get_mut(nth >> 3) {
            *b ^= 0x80u8 >> (nth & 7);
        }
        self.set_true_count(if value {
            self.true_count + 1
        } else {
            self.true_count.saturating_sub(1)
        });
    }
    pub fn unset(&mut self, bit: usize) {
        self.set(bit, false);
    }

    pub fn set_span(&mut self, begin: usize, end: usize, value: bool) {
        let end = end.min(self.bit_count);
        if self.bit_count == 0 || begin >= end {
            return;
        }
        let (old, len) = (self.count_range(begin, end), end - begin);
        if old == if value { len } else { 0 } {
            return;
        }
        self.ensure_flags_alloced();
        let last_bit = end - 1;
        let (fb, lb) = (begin >> 3, last_bit >> 3);
        let (fm, lm) = (0xffu8 >> (begin & 7), 0xffu8 << (7 - (last_bit & 7)));
        let apply = |slot: Option<&mut u8>, m: u8| {
            if let Some(b) = slot {
                if value { *b |= m } else { *b &= !m }
            }
        };
        if fb == lb {
            apply(self.flags.get_mut(fb), fm & lm);
        } else {
            apply(self.flags.get_mut(fb), fm);
            if let Some(mid) = self.flags.get_mut((fb + 1)..lb) {
                mid.fill(if value { 0xff } else { 0 });
            }
            apply(self.flags.get_mut(lb), lm);
        }
        self.set_true_count(if value {
            self.true_count + (len - old)
        } else {
            self.true_count.saturating_sub(old)
        });
    }
    pub fn unset_span(&mut self, begin: usize, end: usize) {
        self.set_span(begin, end, false);
    }

    pub fn bit_or_assign(&mut self, other: &Self) {
        if self.has_all() || other.has_none() || self.bit_count == 0 {
            return;
        }
        if other.has_all() {
            self.set_has_all();
            return;
        }
        self.flags.resize(self.bit_count.div_ceil(8), 0);
        for (dst, &src) in self.flags.iter_mut().zip(other.flags.iter()) {
            *dst |= src;
        }
        self.finalize_flags();
    }

    pub fn bit_and_assign(&mut self, other: &Self) {
        if self.has_none() || other.has_all() || self.bit_count == 0 {
            return;
        }
        if other.has_none() {
            self.set_has_none();
            return;
        }
        if self.has_all() {
            self.ensure_flags_alloced();
        }
        self.flags.resize(self.bit_count.div_ceil(8), 0);
        for (i, dst) in self.flags.iter_mut().enumerate() {
            *dst &= other.flags.get(i).copied().unwrap_or(0);
        }
        self.finalize_flags();
    }

    pub fn intersects(&self, other: &Self) -> bool {
        if self.has_none() || other.has_none() {
            return false;
        }
        self.has_all()
            || other.has_all()
            || self
                .flags
                .iter()
                .zip(other.flags.iter())
                .any(|(&a, &b)| (a & b) != 0)
    }

    fn ensure_flags_alloced(&mut self) {
        let needed = self.bit_count.div_ceil(8);
        if self.flags.len() >= needed {
            return;
        }
        let was_all = self.has_all();
        self.flags.resize(needed, 0);
        if was_all {
            self.flags.fill(0xff);
            mask_spare(&mut self.flags, self.bit_count);
        }
    }
    fn finalize_flags(&mut self) {
        mask_spare(&mut self.flags, self.bit_count);
        self.set_true_count(pop_bytes(&self.flags));
    }
    fn set_true_count(&mut self, n: usize) {
        self.true_count = n;
        self.have_all_hint = self.bit_count > 0 && n == self.bit_count;
        self.have_none_hint = self.bit_count > 0 && n == 0;
        if self.has_all() || self.has_none() {
            self.flags = Vec::new();
        }
    }
}

#[cfg(test)]
mod tests;

fn pop_bytes(buf: &[u8]) -> usize {
    buf.iter().map(|&b| b.count_ones() as usize).sum()
}
fn mask_spare(buf: &mut [u8], bit_count: usize) {
    let rem = bit_count & 7;
    if rem != 0
        && let Some(last) = buf.last_mut()
    {
        *last &= 0xffu8 << (8 - rem);
    }
}
impl core::ops::BitOrAssign<&Self> for Bitfield {
    fn bitor_assign(&mut self, rhs: &Self) {
        self.bit_or_assign(rhs);
    }
}
impl core::ops::BitAndAssign<&Self> for Bitfield {
    fn bitand_assign(&mut self, rhs: &Self) {
        self.bit_and_assign(rhs);
    }
}
