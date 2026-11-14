//! `<random>` replacements (RULEBOOK section 11): std::random_device, std::mt19937 and
//! std::uniform_int_distribution, following the libstdc++ algorithms. Not translated, no line format.

pub struct std_random_device;

impl std_random_device {
    pub fn new() -> Self {
        std_random_device
    }
    pub fn operator_call(&mut self) -> u32 {
        use std::io::Read;
        let mut bytes = [0u8; 4];
        std::fs::File::open("/dev/urandom")
            .unwrap()
            .read_exact(&mut bytes)
            .unwrap();
        u32::from_ne_bytes(bytes)
    }
}

/// std::mt19937 (fully specified by the C++ standard).
pub struct std_mt19937 {
    mt: [u32; 624],
    index: usize,
}

impl std_mt19937 {
    pub fn new(value: u32) -> Self {
        let mut mt = [0u32; 624];
        mt[0] = value;
        let mut i: usize = 1;
        while i < 624 {
            mt[i] = 1812433253u32
                .wrapping_mul(mt[i - 1] ^ (mt[i - 1] >> 30))
                .wrapping_add(i as u32);
            i += 1;
        }
        std_mt19937 { mt, index: 624 }
    }
    pub fn operator_call(&mut self) -> u32 {
        if self.index >= 624 {
            let mut k: usize = 0;
            while k < 624 {
                let y: u32 = (self.mt[k] & 0x80000000) | (self.mt[(k + 1) % 624] & 0x7fffffff);
                let mut v: u32 = self.mt[(k + 397) % 624] ^ (y >> 1);
                if (y & 1) != 0 {
                    v ^= 0x9908b0df;
                }
                self.mt[k] = v;
                k += 1;
            }
            self.index = 0;
        }
        let mut z: u32 = self.mt[self.index];
        self.index += 1;
        z ^= z >> 11;
        z ^= (z << 7) & 0x9d2c5680;
        z ^= (z << 15) & 0xefc60000;
        z ^= z >> 18;
        z
    }
}

/// uniform_int_distribution<unsigned long long>{}(mt19937&): the URBG range (2^32) is smaller than the
/// distribution range (2^64), so libstdc++ combines two draws: high word first.
pub fn std_uniform_int_distribution_ull(urng: &mut std_mt19937) -> u64 {
    let hi: u64 = urng.operator_call() as u64;
    let lo: u64 = urng.operator_call() as u64;
    (hi << 32).wrapping_add(lo)
}

/// libstdc++ uniform_int_distribution<T> over [0, urange] for a URBG whose range is the whole of T
/// (downscaling branch, Lemire's method). `W` is the double-width type of `T`.
pub fn uniform_int_below<T, W>(urange: T, mut next: impl FnMut() -> T) -> T
where
    T: UniformInt<W>,
    W: Copy,
{
    if urange == T::MAXV {
        return next();
    }
    let uerange: W = T::widen_plus1(urange);
    let mut product: W = T::mul_w(next(), uerange);
    let mut low: T = T::low(product);
    if T::widen_lt(low, uerange) {
        let threshold: T = T::rem_neg(uerange);
        while low < threshold {
            product = T::mul_w(next(), uerange);
            low = T::low(product);
        }
    }
    T::high(product)
}

pub trait UniformInt<W: Copy>: Copy + PartialEq + PartialOrd {
    const MAXV: Self;
    fn widen_plus1(x: Self) -> W;
    fn widen_lt(x: Self, w: W) -> bool;
    fn mul_w(a: Self, b: W) -> W;
    fn low(p: W) -> Self;
    fn high(p: W) -> Self;
    /// `(-uerange as T) % (uerange as T)`
    fn rem_neg(uerange: W) -> Self;
}

macro_rules! uniform_int_impl {
    ($T:ty, $W:ty) => {
        impl UniformInt<$W> for $T {
            const MAXV: $T = <$T>::MAX;
            fn widen_plus1(x: $T) -> $W {
                (x as $W) + 1
            }
            fn widen_lt(x: $T, w: $W) -> bool {
                (x as $W) < w
            }
            fn mul_w(a: $T, b: $W) -> $W {
                (a as $W) * b
            }
            fn low(p: $W) -> $T {
                p as $T
            }
            fn high(p: $W) -> $T {
                (p >> <$T>::BITS) as $T
            }
            fn rem_neg(uerange: $W) -> $T {
                (uerange as $T).wrapping_neg() % (uerange as $T)
            }
        }
    };
}
uniform_int_impl!(u8, u16);
uniform_int_impl!(u16, u32);
uniform_int_impl!(u32, u64);
uniform_int_impl!(u64, u128);
uniform_int_impl!(usize, u128);
