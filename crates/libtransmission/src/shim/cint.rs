//! Numbers (RULEBOOK R4.18, section 11): `CInt`, the C integer operations as a trait.

use std::fmt::Debug;

/// C++ integer semantics for every primitive integer type.
pub trait CInt: Copy + PartialEq + PartialOrd + Debug + 'static {
    /// The unsigned type of the same width (`make_unsigned`).
    type Unsigned: CInt;
    const MAX: Self;
    const MIN: Self;
    const BITS: u32;
    const IS_SIGNED: bool;

    /// Exact value as `i128` (every supported type fits).
    fn to_wide(self) -> i128;
    /// Truncating conversion from `i128` (what `as` does).
    fn from_wide(v: i128) -> Self;

    /// `static_cast<U>(self)`: Rust `as` semantics (truncate / sign-extend).
    fn cast<U: CInt>(self) -> U {
        U::from_wide(self.to_wide())
    }
    fn wrapping_add(self, rhs: Self) -> Self;
    fn wrapping_sub(self, rhs: Self) -> Self;
    fn wrapping_mul(self, rhs: Self) -> Self;
    fn wrapping_neg(self) -> Self;
    fn count_ones(self) -> u32;
    fn leading_zeros(self) -> u32;
    fn trailing_zeros(self) -> u32;
}

macro_rules! impl_cint {
    ($($t:ty => $u:ty, $signed:expr);* $(;)?) => {$(
        impl CInt for $t {
            type Unsigned = $u;
            const MAX: Self = <$t>::MAX;
            const MIN: Self = <$t>::MIN;
            const BITS: u32 = <$t>::BITS;
            const IS_SIGNED: bool = $signed;
            fn to_wide(self) -> i128 { self as i128 }
            fn from_wide(v: i128) -> Self { v as $t }
            fn wrapping_add(self, rhs: Self) -> Self { <$t>::wrapping_add(self, rhs) }
            fn wrapping_sub(self, rhs: Self) -> Self { <$t>::wrapping_sub(self, rhs) }
            fn wrapping_mul(self, rhs: Self) -> Self { <$t>::wrapping_mul(self, rhs) }
            fn wrapping_neg(self) -> Self { <$t>::wrapping_neg(self) }
            fn count_ones(self) -> u32 { <$t>::count_ones(self) }
            fn leading_zeros(self) -> u32 { <$t>::leading_zeros(self) }
            fn trailing_zeros(self) -> u32 { <$t>::trailing_zeros(self) }
        }
    )*};
}

impl_cint! {
    u8 => u8, false; u16 => u16, false; u32 => u32, false; u64 => u64, false; usize => usize, false;
    i8 => u8, true; i16 => u16, true; i32 => u32, true; i64 => u64, true; isize => usize, true;
}

#[cfg(test)]
mod tests {
    use super::CInt;

    fn bits<T: CInt>() -> u32 {
        T::BITS
    }

    #[test]
    fn consts_and_unsigned() {
        assert_eq!(<u8 as CInt>::MAX, 255);
        assert_eq!(<i8 as CInt>::MIN, -128);
        assert_eq!(bits::<i64>(), 64);
        assert_eq!(bits::<usize>(), usize::BITS);
        assert!(<i32 as CInt>::IS_SIGNED && !<u32 as CInt>::IS_SIGNED);
        let u: <i32 as CInt>::Unsigned = 5u32;
        assert_eq!(u, 5);
    }

    #[test]
    fn casts_truncate_and_extend() {
        assert_eq!(300i32.cast::<u8>(), 44u8);
        assert_eq!((-1i32).cast::<u32>(), u32::MAX);
        assert_eq!((-1i8).cast::<u64>(), u64::MAX);
        assert_eq!(u64::MAX.cast::<i64>(), -1i64);
        assert_eq!(200u8.cast::<i8>(), -56i8);
        assert_eq!(u64::MAX.cast::<usize>(), usize::MAX);
    }

    #[test]
    fn wrapping_generic() {
        fn f<T: CInt>(a: T, b: T) -> (T, T, T, T) {
            (
                a.wrapping_add(b),
                a.wrapping_sub(b),
                a.wrapping_mul(b),
                a.wrapping_neg(),
            )
        }
        assert_eq!(f(250u8, 10), (4, 240, 196, 6));
        assert_eq!(
            f(i32::MAX, 1),
            (i32::MIN, i32::MAX - 1, i32::MAX, -i32::MAX)
        );
        assert_eq!(f(0u32, 1).1, u32::MAX);
        assert_eq!(0xF0u8.count_ones(), 4);
        assert_eq!(1u32.leading_zeros(), 31);
        assert_eq!(8u16.trailing_zeros(), 3);
    }
}
