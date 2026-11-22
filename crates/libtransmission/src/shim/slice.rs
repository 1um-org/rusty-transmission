//! `std::from_chars` for integers, `std::span`/pointer+length slices, `std::nullptr_t`, and per-type
//! static data members (RULEBOOK section 11). Not translated, no line format.
//!
//! C++ behaviour reproduced:
//! * `slice_from_raw_parts(ptr, 0)` is a valid empty range even when `ptr == nullptr` (std's
//!   `from_raw_parts` requires non-null).
//! * `from_chars_int`: libstdc++ `std::from_chars(first, last, int&, base)`: optional '-' only for
//!   signed types, no '+', no whitespace, no 0x prefix, base 2..36 (case-insensitive digits); no digits
//!   gives invalid_argument with ptr = first; overflow consumes all digits, returns
//!   result_out_of_range and leaves the value untouched.

use super::cint::CInt;
use super::fast_float::Errc;
use std::any::TypeId;
use std::collections::HashMap;
use std::sync::Mutex as StdMutex;

/// # Safety
/// As `std::slice::from_raw_parts` when `len > 0`; `ptr` may be null when `len == 0`.
pub unsafe fn slice_from_raw_parts<'a, T>(ptr: *const T, len: usize) -> &'a [T] {
    if len == 0 {
        return &[];
    }
    // SAFETY: len > 0 here and the caller upholds `from_raw_parts`' contract, per this fn's # Safety.
    unsafe { std::slice::from_raw_parts(ptr, len) }
}

/// # Safety
/// As `std::slice::from_raw_parts_mut` when `len > 0`; `ptr` may be null when `len == 0`.
pub unsafe fn slice_from_raw_parts_mut<'a, T>(ptr: *mut T, len: usize) -> &'a mut [T] {
    if len == 0 {
        return &mut [];
    }
    // SAFETY: len > 0 here and the caller upholds `from_raw_parts_mut`'s contract, per this fn's # Safety.
    unsafe { std::slice::from_raw_parts_mut(ptr, len) }
}

/// libstdc++ `std::__lower_bound` (bits/stl_algobase.h) and `std::__upper_bound` (bits/stl_algo.h) on
/// `slice[first..last]`: both are this loop, with `before(element)` true for the elements that stay left
/// of the result (`comp(element, key)` for the lower bound, `!comp(key, element)` for the upper bound).
fn partition_range<T>(
    slice: &[T],
    mut first: usize,
    last: usize,
    before: impl Fn(&T) -> bool,
) -> usize {
    let mut len = last - first;
    while len > 0 {
        let half = len >> 1;
        let middle = first + half;
        if before(&slice[middle]) {
            first = middle + 1;
            len = len - half - 1;
        } else {
            len = half;
        }
    }
    first
}

/// `std::equal_range(begin, end, key, comp)` as libstdc++ implements it (bits/stl_algo.h): a
/// mid-point search that narrows `[first, first + len)`, and on the first element equivalent to the
/// key a `lower_bound` on the left part and an `upper_bound` on the right part. On a range that is
/// partitioned with respect to `comp` this equals two `partition_point` calls; on a range that is
/// not (as `tr_clientForId`'s prefix table) the result is whatever this algorithm returns, which is
/// what upstream computes. Returns `(begin, end)` as indices.
pub fn equal_range<T, K: ?Sized>(
    slice: &[T],
    key: &K,
    comp_it_val: impl Fn(&T, &K) -> bool,
    comp_val_it: impl Fn(&K, &T) -> bool,
) -> (usize, usize) {
    let mut first = 0usize;
    let mut len = slice.len();
    while len > 0 {
        let half = len >> 1;
        let middle = first + half;
        if comp_it_val(&slice[middle], key) {
            first = middle + 1;
            len = len - half - 1;
        } else if comp_val_it(key, &slice[middle]) {
            len = half;
        } else {
            let left = partition_range(slice, first, middle, |e| comp_it_val(e, key));
            first += len;
            let right = partition_range(slice, middle + 1, first, |e| !comp_val_it(key, e));
            return (left, right);
        }
    }
    (first, first)
}

#[derive(Clone, Copy, Debug)]
pub struct FromCharsIntResult<T> {
    pub ptr: usize,
    pub ec: Errc,
    pub value: T,
}

/// The digit value of `c` (`0-9`, `a-z`, `A-Z`) when it is below `base`.
fn digit_value(c: u8, base: i32) -> Option<i32> {
    let d = match c {
        b'0'..=b'9' => (c - b'0') as i32,
        b'a'..=b'z' => (c - b'a') as i32 + 10,
        b'A'..=b'Z' => (c - b'A') as i32 + 10,
        _ => return None,
    };
    (d < base).then_some(d)
}

/// The digits of `s` from `start` in `base`: their value as far as it fits the widest range any type needs
/// (`overflow` once it passes `limit + 1`) and the offset one past them.
fn scan_digits(s: &[u8], start: usize, base: i32, limit: i128) -> (i128, bool, usize) {
    let mut i = start;
    let mut acc: i128 = 0;
    let mut overflow = false;
    while let Some(d) = s.get(i).and_then(|&c| digit_value(c, base)) {
        if !overflow {
            // accumulate as a negative number for signed types is unnecessary: i128 holds 64 bits + margin
            acc = acc * base as i128 + d as i128;
            if acc > limit + 1 {
                overflow = true;
            }
        }
        i += 1;
    }
    (acc, overflow, i)
}

/// `std::from_chars` core: the value and the offset one past the digits, or the error with the offset it reports
/// (0 for `InvalidArgument`, past the digits for `ResultOutOfRange`).
fn parse_int<T: CInt>(s: &[u8], base: i32) -> Result<(T, usize), (Errc, usize)> {
    assert!((2..=36).contains(&base));
    let neg = T::IS_SIGNED && s.first() == Some(&b'-');
    let start = neg as usize;
    let (lo, hi) = (T::MIN.to_wide(), T::MAX.to_wide());
    let (acc, overflow, i) = scan_digits(s, start, base, hi.max(-lo));
    if i == start {
        return Err((Errc::InvalidArgument, 0));
    }
    let val = if neg { -acc } else { acc };
    if overflow || val < lo || val > hi {
        return Err((Errc::ResultOutOfRange, i));
    }
    Ok((T::from_wide(val), i))
}

/// `std::from_chars(s.begin(), s.end(), value, base)`; `value` of the result is the caller's
/// prior value only in the sense that it is `T::default`-free: pass it back via `from_chars_int_into`.
/// Here the untouched value on error is 0 (use `from_chars_int_into` to keep a previous value).
pub fn from_chars_int<T: CInt>(s: &[u8], base: i32) -> FromCharsIntResult<T> {
    let mut v = T::from_wide(0);
    let r = from_chars_int_into(s, base, &mut v);
    FromCharsIntResult {
        ptr: r.0,
        ec: r.1,
        value: v,
    }
}

/// As `from_chars_int` but writes into `value`, leaving it untouched on error.
pub fn from_chars_int_into<T: CInt>(s: &[u8], base: i32, value: &mut T) -> (usize, Errc) {
    match parse_int::<T>(s, base) {
        Ok((v, i)) => {
            *value = v;
            (i, Errc::Ok)
        }
        Err((ec, i)) => (i, ec),
    }
}

/// `std::nullptr_t`
#[allow(non_camel_case_types)]
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct nullptr_t;

/// One lazily created `V` per type `T`: a static data member of a class template.
///
/// A static needs `Sync`, which holds only for a `Send` value (BUG-15b, SHIM-B5):
///
/// ```compile_fail
/// static M: libtransmission::shim::TypeMap<std::rc::Rc<i32>> = libtransmission::shim::TypeMap::new();
/// ```
pub struct TypeMap<V: Send + 'static> {
    map: StdMutex<Option<HashMap<TypeId, V>>>,
}

impl<V: Send + 'static> TypeMap<V> {
    pub const fn new() -> Self {
        TypeMap {
            map: StdMutex::new(None),
        }
    }
    /// Runs `f` on the value for `T` (created by `init` on first use, once per `T`) while holding
    /// the map's lock, so concurrent callers are serialised.
    pub fn with<T: 'static, R>(&self, init: impl FnOnce() -> V, f: impl FnOnce(&mut V) -> R) -> R {
        let mut g = self.map.lock().unwrap();
        let v = g
            .get_or_insert_with(HashMap::new)
            .entry(TypeId::of::<T>())
            .or_insert_with(init);
        f(v)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn type_map_two_threads_same_type() {
        static M: TypeMap<u64> = TypeMap::new();
        std::thread::scope(|s| {
            for _ in 0..2 {
                s.spawn(|| {
                    for _ in 0..1000 {
                        M.with::<u8, _>(|| 0, |v| *v += 1);
                    }
                });
            }
        });
        assert_eq!(M.with::<u8, _>(|| 0, |v| *v), 2000);
        assert_eq!(M.with::<u16, _>(|| 7, |v| *v), 7);
    }

    #[test]
    fn equal_range_matches_partition_point_on_partitioned_input() {
        let v = [1, 2, 2, 2, 5, 7, 7, 9];
        for key in 0..11 {
            let lt = |e: &i32, k: &i32| e < k;
            let gt = |k: &i32, e: &i32| k < e;
            let expect = (
                v.partition_point(|e| lt(e, &key)),
                v.partition_point(|e| !gt(&key, e)),
            );
            assert_eq!(equal_range(&v, &key, lt, gt), expect, "key {key}");
        }
        assert_eq!(
            equal_range::<i32, i32>(&[], &3, |e, k| e < k, |k, e| k < e),
            (0, 0)
        );
    }

    fn p<T: CInt>(s: &str, b: i32) -> (usize, Errc, i128) {
        let r = from_chars_int::<T>(s.as_bytes(), b);
        (r.ptr, r.ec, r.value.to_wide())
    }

    #[test]
    fn slices() {
        // SAFETY: len 0 / valid pointer.
        unsafe {
            assert!(slice_from_raw_parts::<u8>(std::ptr::null(), 0).is_empty());
            assert!(slice_from_raw_parts_mut::<u8>(std::ptr::null_mut(), 0).is_empty());
            let a = [1, 2, 3];
            assert_eq!(slice_from_raw_parts(a.as_ptr(), 2), &[1, 2]);
        }
    }

    #[test]
    fn ints() {
        assert_eq!(p::<i32>("-12x", 10), (3, Errc::Ok, -12));
        assert_eq!(p::<u32>("-12", 10), (0, Errc::InvalidArgument, 0));
        assert_eq!(p::<i32>("+1", 10), (0, Errc::InvalidArgument, 0));
        assert_eq!(p::<i32>(" 1", 10), (0, Errc::InvalidArgument, 0));
        assert_eq!(p::<i32>("-", 10), (0, Errc::InvalidArgument, 0));
        assert_eq!(p::<u32>("0x10", 16), (1, Errc::Ok, 0));
        assert_eq!(p::<u32>("ff", 16), (2, Errc::Ok, 255));
        assert_eq!(p::<u32>("FFz", 16), (2, Errc::Ok, 255));
        assert_eq!(p::<u8>("256", 10), (3, Errc::ResultOutOfRange, 0));
        assert_eq!(p::<u8>("255", 10), (3, Errc::Ok, 255));
        assert_eq!(p::<i8>("-128", 10), (4, Errc::Ok, -128));
        assert_eq!(p::<i8>("-129", 10), (4, Errc::ResultOutOfRange, 0));
        assert_eq!(p::<u64>("18446744073709551615", 10).1, Errc::Ok);
        assert_eq!(
            p::<u64>("18446744073709551616", 10).1,
            Errc::ResultOutOfRange
        );
        assert_eq!(p::<i64>("-9223372036854775808", 10).2, i64::MIN as i128);
        assert_eq!(
            p::<u32>("999999999999999999999999999999999999999999999", 10).1,
            Errc::ResultOutOfRange
        );
        assert_eq!(p::<u32>("101", 2), (3, Errc::Ok, 5));
        assert_eq!(p::<u32>("12", 2), (1, Errc::Ok, 1));
        let mut v = 7u32;
        assert_eq!(
            from_chars_int_into(b"x", 10, &mut v).1,
            Errc::InvalidArgument
        );
        assert_eq!(v, 7);
    }

    #[test]
    fn nullptr_and_typemap() {
        assert_eq!(nullptr_t, nullptr_t::default());
        static M: TypeMap<i32> = TypeMap::new();
        M.with::<u8, _>(|| 1, |v| *v += 1);
        assert_eq!(M.with::<u8, _>(|| 100, |v| *v), 2);
        assert_eq!(M.with::<u16, _>(|| 100, |v| *v), 100);
    }
}
