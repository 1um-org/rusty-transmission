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

/// `out = a * b` (schoolbook); `out.len() >= a.len() + b.len()`, every limb of `out` is
/// overwritten.
fn mul_into(a: &[u64], b: &[u64], out: &mut [u64]) {
    out.iter_mut().for_each(|l| *l = 0);
    for (i, &x) in a.iter().enumerate() {
        let mut carry = 0u128;
        for (j, &y) in b.iter().enumerate() {
            let t = (x as u128) * (y as u128) + out[i + j] as u128 + carry;
            out[i + j] = t as u64;
            carry = t >> 64;
        }
        out[i + b.len()] = carry as u64;
    }
}

// [deviation: shim.wide.001]
/// `u mod m` by Knuth's Algorithm D (TAOCP 4.3.1), as `eval_divide_knuth` of the replaced
/// wide-integer library does, on `u64` limbs with `u128` intermediates. Only the remainder is
/// wanted, so the quotient digits are not stored.
///
/// `m` is trimmed and non-zero (`n = m.len()` limbs); `u` holds the dividend in `u.len() - 1`
/// limbs plus one extra zero limb on top (`u.len() > n`); `v` is scratch of `n` limbs. On
/// return the remainder is in `u[..n]` (the limbs above are zero).
fn rem_in_place(u: &mut [u64], m: &[u64], v: &mut [u64]) {
    let n = m.len();
    let top = u.len() - 1;
    debug_assert!(n >= 1 && top >= n && u[top] == 0 && v.len() == n);

    if n == 1 {
        // single-limb divisor: schoolbook short division
        let d = m[0] as u128;
        let mut r = 0u128;
        for l in u.iter_mut().rev() {
            r = ((r << 64) | *l as u128) % d;
            *l = 0;
        }
        u[0] = r as u64;
        return;
    }

    // D1: normalise so that the top bit of the divisor's top limb is set
    let s = m[n - 1].leading_zeros() as usize;
    if s == 0 {
        v.copy_from_slice(m);
    } else {
        for i in (1..n).rev() {
            v[i] = (m[i] << s) | (m[i - 1] >> (64 - s));
        }
        v[0] = m[0] << s;
        for i in (1..=top).rev() {
            u[i] = (u[i] << s) | (u[i - 1] >> (64 - s));
        }
        u[0] <<= s;
    }

    let vn1 = v[n - 1] as u128;
    let vn2 = v[n - 2] as u128;
    const B: u128 = 1 << 64;
    // D2..D7
    for j in (0..=(top - n)).rev() {
        // D3: estimate the quotient digit from the top two limbs, then correct it with the
        // third (at most two decrements)
        let num = ((u[j + n] as u128) << 64) | u[j + n - 1] as u128;
        let mut qhat = num / vn1;
        let mut rhat = num % vn1;
        while qhat >= B || qhat * vn2 > ((rhat << 64) | u[j + n - 2] as u128) {
            qhat -= 1;
            rhat += vn1;
            if rhat >= B {
                break;
            }
        }
        // D4: multiply and subtract
        let mut borrow = 0i128;
        for i in 0..n {
            let p = qhat * v[i] as u128;
            let t = u[i + j] as i128 - borrow - (p as u64) as i128;
            u[i + j] = t as u64;
            borrow = (p >> 64) as i128 - (t >> 64);
        }
        let t = u[j + n] as i128 - borrow;
        u[j + n] = t as u64;
        // D5/D6: the estimate was one too large (rare): add the divisor back
        if t < 0 {
            let mut carry = 0u128;
            for i in 0..n {
                let t = u[i + j] as u128 + v[i] as u128 + carry;
                u[i + j] = t as u64;
                carry = t >> 64;
            }
            u[j + n] = u[j + n].wrapping_add(carry as u64);
        }
    }

    // D8: un-normalise the remainder
    if s != 0 {
        for i in 0..n {
            u[i] = (u[i] >> s) | (u[i + 1] << (64 - s));
        }
    }
    u[n..].iter_mut().for_each(|l| *l = 0);
}

/// `math::wide_integer::powm(b, p, m)`: `(b ^ p) mod m`.
///
/// Square-and-multiply from the low exponent bit. The four working buffers (the two `n`-limb
/// operands, the `2n + 1`-limb product and the normalised divisor) are allocated once per
/// call; no step allocates.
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

    let n = m_l.len();
    let mut prod = vec![0u64; 2 * n + 1];
    let mut v = vec![0u64; n];
    // y = b mod m (n limbs); b has at most `UintWide::<B>::LIMBS` limbs
    let mut y = vec![0u64; n];
    let mut b_l = b.limbs.clone();
    trim(&mut b_l);
    if b_l.len() < n {
        y[..b_l.len()].copy_from_slice(&b_l);
    } else {
        let mut u = vec![0u64; b_l.len() + 1];
        u[..b_l.len()].copy_from_slice(&b_l);
        rem_in_place(&mut u, &m_l, &mut v);
        y.copy_from_slice(&u[..n]);
    }
    let mut x = vec![0u64; n];
    x[0] = 1;

    // highest set bit of the exponent
    let top = (0..E).rev().find(|&i| p.bit(i)).unwrap();
    for i in 0..=top {
        if p.bit(i) {
            mul_into(&x, &y, &mut prod);
            rem_in_place(&mut prod, &m_l, &mut v);
            x.copy_from_slice(&prod[..n]);
        }
        if i != top {
            mul_into(&y, &y, &mut prod);
            rem_in_place(&mut prod, &m_l, &mut v);
            y.copy_from_slice(&prod[..n]);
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
