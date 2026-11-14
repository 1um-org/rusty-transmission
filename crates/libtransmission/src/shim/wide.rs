//! Replacement for the parts of `math::wide_integer` that `peer-mse.cc` uses (RULEBOOK 5.5):
//! `uintwide_t<BITS>` and `powm`.
//!
//! API: `UintWide<BITS>` is an unsigned integer of exactly `BITS` bits (arithmetic wraps
//! modulo 2^BITS like `uintwide_t`), stored as little-endian `u64` limbs in a `Vec`
//! (const-generic array lengths are not available on stable, and `BITS` does not have to be
//! a multiple of 64). Differences from the "u128 limbs for <= 128 bits" hint of the
//! RULEBOOK: one representation is used for every width (reported).
//!
//! * `UintWide::<N>::from_u64(v)` / `UintWide::from(v)` = `uintwide_t{ 2U }`;
//!   `Default` is zero (`uintwide_t{}`); `from_hex_str("0x...")` = the `const char*` constructor.
//! * `UintWide::<N>::my_width2` is the bit width, `my_width2 / 8` the byte size.
//! * `x <<= n`, `x >>= n` (`ShlAssign<usize>`, `ShrAssign<usize>`), `x += u8/u32/u64`
//!   (`AddAssign`), `x & 0xFF` (`BitAnd<u64>`, returns `UintWide`), `as_u8()` for
//!   `static_cast<uint8_t>(x)`, `PartialEq`/`Eq`.
//! * `from_be_bytes(&[u8])` / `to_be_bytes() -> Vec<u8>` are the whole of `import_bits` /
//!   `export_bits` in one call (big-endian, exactly `my_width2 / 8` bytes out).
//! * `powm(&b, &p, &m)`: `(b ^ p) mod m` for bases/moduli of width `B` and an exponent of
//!   any width `E`. A zero modulus panics (undefined in C++). `p == 0` gives `1`
//!   (`0` when `m == 1`), as the C++ code does.

use std::ops::{AddAssign, BitAnd, ShlAssign, ShrAssign};

#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct UintWide<const BITS: usize> {
    limbs: Vec<u64>,
}

impl<const BITS: usize> UintWide<BITS> {
    pub const my_width2: usize = BITS;
    const LIMBS: usize = BITS.div_ceil(64);

    pub fn from_u64(v: u64) -> Self {
        let mut s = Self::default();
        s.limbs[0] = v;
        s.mask_top();
        s
    }

    /// Parses `0x...` (or bare) hexadecimal; digits beyond `BITS` bits are dropped.
    pub fn from_hex_str(s: &str) -> Self {
        let digits = s
            .strip_prefix("0x")
            .or_else(|| s.strip_prefix("0X"))
            .unwrap_or(s);
        let mut r = Self::default();
        for c in digits.chars() {
            let d = c.to_digit(16).expect("invalid hexadecimal digit");
            r <<= 4usize;
            r += d as u64;
        }
        r
    }

    pub fn from_be_bytes(bytes: &[u8]) -> Self {
        let mut r = Self::default();
        for &b in bytes {
            r <<= 8usize;
            r += b as u64;
        }
        r
    }

    /// Exactly `my_width2 / 8` bytes, most significant first.
    pub fn to_be_bytes(&self) -> Vec<u8> {
        let n = BITS / 8;
        let mut out = vec![0u8; n];
        for (i, slot) in out.iter_mut().rev().enumerate() {
            *slot = ((self.limbs[i / 8] >> (8 * (i % 8))) & 0xFF) as u8;
        }
        out
    }

    pub fn as_u8(&self) -> u8 {
        self.limbs[0] as u8
    }

    pub fn as_u64(&self) -> u64 {
        self.limbs[0]
    }

    pub fn is_zero(&self) -> bool {
        self.limbs.iter().all(|&l| l == 0)
    }

    fn mask_top(&mut self) {
        let rem = BITS % 64;
        if rem != 0 {
            let last = Self::LIMBS - 1;
            self.limbs[last] &= (1u64 << rem) - 1;
        }
    }

    fn bit(&self, i: usize) -> bool {
        (self.limbs[i / 64] >> (i % 64)) & 1 != 0
    }
}

impl<const BITS: usize> Default for UintWide<BITS> {
    fn default() -> Self {
        Self {
            limbs: vec![0; Self::LIMBS],
        }
    }
}

impl<const BITS: usize> From<u64> for UintWide<BITS> {
    fn from(v: u64) -> Self {
        Self::from_u64(v)
    }
}

impl<const BITS: usize> ShlAssign<usize> for UintWide<BITS> {
    fn shl_assign(&mut self, n: usize) {
        if n >= BITS {
            self.limbs.iter_mut().for_each(|l| *l = 0);
            return;
        }
        let (words, bits) = (n / 64, n % 64);
        for i in (0..Self::LIMBS).rev() {
            let lo = if i >= words { self.limbs[i - words] } else { 0 };
            let lower = if i > words {
                self.limbs[i - words - 1]
            } else {
                0
            };
            self.limbs[i] = if bits == 0 {
                lo
            } else {
                (lo << bits) | (lower >> (64 - bits))
            };
        }
        self.mask_top();
    }
}

impl<const BITS: usize> ShrAssign<usize> for UintWide<BITS> {
    fn shr_assign(&mut self, n: usize) {
        if n >= BITS {
            self.limbs.iter_mut().for_each(|l| *l = 0);
            return;
        }
        let (words, bits) = (n / 64, n % 64);
        for i in 0..Self::LIMBS {
            let hi = self.limbs.get(i + words).copied().unwrap_or(0);
            let higher = self.limbs.get(i + words + 1).copied().unwrap_or(0);
            self.limbs[i] = if bits == 0 {
                hi
            } else {
                (hi >> bits) | (higher << (64 - bits))
            };
        }
    }
}

impl<const BITS: usize> AddAssign<u64> for UintWide<BITS> {
    fn add_assign(&mut self, v: u64) {
        let mut carry = v;
        for l in self.limbs.iter_mut() {
            let (s, c) = l.overflowing_add(carry);
            *l = s;
            carry = c as u64;
            if carry == 0 {
                break;
            }
        }
        self.mask_top();
    }
}

impl<const BITS: usize> AddAssign<u8> for UintWide<BITS> {
    fn add_assign(&mut self, v: u8) {
        *self += v as u64;
    }
}

impl<const BITS: usize> AddAssign<u32> for UintWide<BITS> {
    fn add_assign(&mut self, v: u32) {
        *self += v as u64;
    }
}

impl<const BITS: usize> BitAnd<u64> for UintWide<BITS> {
    type Output = UintWide<BITS>;
    fn bitand(self, rhs: u64) -> Self::Output {
        let mut r = Self::default();
        r.limbs[0] = self.limbs[0] & rhs;
        r
    }
}

impl<const BITS: usize> BitAnd<u64> for &UintWide<BITS> {
    type Output = UintWide<BITS>;
    fn bitand(self, rhs: u64) -> Self::Output {
        self.clone() & rhs
    }
}

// --- arbitrary-length helpers on little-endian u64 slices -------------------------------

fn trim(v: &mut Vec<u64>) {
    while v.last() == Some(&0) {
        v.pop();
    }
}

fn mul(a: &[u64], b: &[u64]) -> Vec<u64> {
    let mut r = vec![0u64; a.len() + b.len()];
    for (i, &x) in a.iter().enumerate() {
        let mut carry = 0u128;
        for (j, &y) in b.iter().enumerate() {
            let t = (x as u128) * (y as u128) + r[i + j] as u128 + carry;
            r[i + j] = t as u64;
            carry = t >> 64;
        }
        r[i + b.len()] = carry as u64;
    }
    trim(&mut r);
    r
}

fn ge(a: &[u64], b: &[u64]) -> bool {
    // both trimmed
    if a.len() != b.len() {
        return a.len() > b.len();
    }
    for i in (0..a.len()).rev() {
        if a[i] != b[i] {
            return a[i] > b[i];
        }
    }
    true
}

fn sub_assign(a: &mut Vec<u64>, b: &[u64]) {
    let mut borrow = false;
    for i in 0..a.len() {
        let y = b.get(i).copied().unwrap_or(0);
        let (d1, b1) = a[i].overflowing_sub(y);
        let (d2, b2) = d1.overflowing_sub(borrow as u64);
        a[i] = d2;
        borrow = b1 || b2;
    }
    trim(a);
}

/// `a mod m` by binary long division (`m` trimmed, non-zero).
fn rem(a: &[u64], m: &[u64]) -> Vec<u64> {
    let mut a = a.to_vec();
    trim(&mut a);
    if !ge(&a, m) {
        return a;
    }
    let mut r: Vec<u64> = Vec::with_capacity(m.len() + 1);
    for i in (0..a.len() * 64).rev() {
        // r = (r << 1) | bit
        let bit = (a[i / 64] >> (i % 64)) & 1;
        let mut carry = bit;
        for l in r.iter_mut() {
            let nc = *l >> 63;
            *l = (*l << 1) | carry;
            carry = nc;
        }
        if carry != 0 {
            r.push(carry);
        }
        if ge(&r, m) {
            sub_assign(&mut r, m);
        }
    }
    trim(&mut r);
    r
}

/// `math::wide_integer::powm(b, p, m)`: `(b ^ p) mod m`.
pub fn powm<const B: usize, const E: usize>(
    b: &UintWide<B>,
    p: &UintWide<E>,
    m: &UintWide<B>,
) -> UintWide<B> {
    let mut m_l = m.limbs.clone();
    trim(&mut m_l);
    assert!(!m_l.is_empty(), "powm: modulus is zero");

    let mut result = UintWide::<B>::default();
    if p.is_zero() {
        result.limbs[0] = (m_l != [1]) as u64;
        return result;
    }

    let mut x: Vec<u64> = vec![1];
    let mut y = b.limbs.clone();
    trim(&mut y);
    // highest set bit of the exponent
    let top = (0..E).rev().find(|&i| p.bit(i)).unwrap();
    for i in 0..=top {
        if p.bit(i) {
            x = rem(&mul(&x, &y), &m_l);
        }
        if i != top {
            y = rem(&mul(&y, &y), &m_l);
        }
    }
    for (slot, v) in result
        .limbs
        .iter_mut()
        .zip(x.iter().chain(std::iter::repeat(&0)))
    {
        *slot = *v;
    }
    result.mask_top();
    result
}

#[cfg(test)]
mod tests {
    use super::*;

    type Key = UintWide<768>;
    type Priv = UintWide<160>;

    const PRIME: &str = "0xFFFFFFFFFFFFFFFFC90FDAA22168C234C4C6628B80DC1CD129024E088A67CC74020BBEA63B139B22514A08798E3404DDEF9519B3CD3A431B302B0A6DF25F14374FE1356D6D51C245E485B576625E7EC6F44C42E9A63A36210000000000090563";

    fn hex(b: &[u8]) -> String {
        b.iter().map(|x| format!("{x:02x}")).collect()
    }
    fn unhex(s: &str) -> Vec<u8> {
        (0..s.len() / 2)
            .map(|i| u8::from_str_radix(&s[2 * i..2 * i + 2], 16).unwrap())
            .collect()
    }

    // Known answers computed with Python's pow(2, priv, P) over the Transmission prime.
    const PRIV_A: &str = "0102030405060708090a0b0c0d0e0f1011121314";
    const PRIV_B: &str = "a1b2c3d4e5f60718293a4b5c6d7e8f9091929394";
    const PUB_A: &str = "96e112dab29e8c5272accb9b17b26887ce54a144a4e3b697c7d159b7a817e556b0918db2b4c658e02a87f7e5fb14b18a553e084cbf3dad2d30f16596ccb982d406258c61b30c5c1dae2ddc60bdbd48d79896312aad63238c39e1a633821eb693";
    const PUB_B: &str = "bbc296a4d240e8cbe3c339173669dc0cc2a0761654139139fdb8cfc43897f9a6af8fc5fd75480721f149b91575e2925e8c621252d6a64381010841093577e706e8c7ee8a7e21d69b4bb5f2e9ed01d1aeed423963a9714f4100b2902d06bf941d";
    const SECRET: &str = "92606f4c1a15e173b54cc36d5deaedd4d57368ffc1c340e61f3416aebfd5995841f3154963c032c5636bebbe73a9d467e50659293bed4177ee6b016c0a2697efcac485d2936ede139ace8082a858fb215d37334a6bfa7b82837ca0b9b3b36020";

    #[test]
    fn dh_known_answers() {
        let prime = Key::from_hex_str(PRIME);
        let g = Key::from_u64(2);
        let a = Priv::from_be_bytes(&unhex(PRIV_A));
        let b = Priv::from_be_bytes(&unhex(PRIV_B));
        let pub_a = powm(&g, &a, &prime);
        let pub_b = powm(&g, &b, &prime);
        assert_eq!(hex(&pub_a.to_be_bytes()), PUB_A);
        assert_eq!(hex(&pub_b.to_be_bytes()), PUB_B);
        let s1 = powm(&Key::from_be_bytes(&pub_b.to_be_bytes()), &a, &prime);
        let s2 = powm(&pub_a, &b, &prime);
        assert_eq!(hex(&s1.to_be_bytes()), SECRET);
        assert_eq!(s1, s2);
    }

    #[test]
    fn powm_small_cases() {
        type W = UintWide<128>;
        let p = |b: u64, e: u64, m: u64| {
            powm(&W::from_u64(b), &W::from_u64(e), &W::from_u64(m)).as_u64()
        };
        assert_eq!(p(4, 13, 497), 445);
        assert_eq!(p(2, 10, 1000), 24);
        assert_eq!(p(7, 0, 13), 1);
        assert_eq!(p(7, 0, 1), 0);
        assert_eq!(p(7, 1, 4), 3);
        assert_eq!(p(7, 2, 10), 9);
        assert_eq!(p(123456789, 1000003, 998244353), 633049247);
        // base larger than the modulus
        assert_eq!(p(1000, 3, 7), 1000u64.pow(3) % 7);
        // odd width that is not a limb multiple
        type V = UintWide<70>;
        let r = powm(
            &V::from_u64(3),
            &V::from_u64(200),
            &V::from_hex_str("0x3fffffffffffffffff"),
        );
        // python: pow(3, 200, 2**70 - 1)
        assert_eq!(r, V::from_hex_str("0x1d7ab23ade98d470b5"));
    }

    #[test]
    fn import_export_roundtrip_and_shifts() {
        let bytes: Vec<u8> = (0..96u8).collect();
        let k = Key::from_be_bytes(&bytes);
        assert_eq!(k.to_be_bytes(), bytes);
        let mut x = Priv::from_u64(1);
        x <<= 159usize;
        assert_eq!(x.to_be_bytes()[0], 0x80);
        x <<= 1usize;
        assert!(x.is_zero(), "wraps modulo 2^BITS");
        let mut y = Priv::from_be_bytes(&[0xff; 20]);
        y >>= 156usize;
        assert_eq!(y.as_u64(), 0xf);
        assert_eq!((Priv::from_u64(0x1234) & 0xFF).as_u8(), 0x34);
        let mut z = UintWide::<8>::from_u64(255);
        z += 1u8;
        assert!(z.is_zero());
    }

    #[test]
    fn hex_constructor() {
        let k = Key::from_hex_str(PRIME);
        let be = k.to_be_bytes();
        assert_eq!(be.len(), 96);
        assert_eq!(&be[..8], &[0xff; 8]);
        assert_eq!(&be[88..], &[0, 0, 0, 0, 0, 0x09, 0x05, 0x63][..]);
    }
}
