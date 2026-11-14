//! C++ output iterators and the `std::copy_n` / `std::copy` / `std::transform` algorithms
//! (RULEBOOK section 11; RULEBOOK 1.3 item 2). Not translated, no line format.
//!
//! An output iterator is anything that accepts values of `T` one at a time. `put` writes one
//! value and advances the iterator; the algorithms return the advanced iterator, as in C++.
//!
//! `put` and the algorithms are `unsafe` because the raw-pointer implementation writes through
//! a pointer that the safe type system cannot check. This matches the other raw-pointer helpers
//! in the shim (`slice_from_raw_parts`).

use crate::tr_strbuf::tr_strbuf;

/// C++ `OutputIterator` for values of type `T`.
pub trait OutputIt<T> {
    /// Writes `value` at the current position and advances to the next position.
    ///
    /// # Safety
    /// Implementation-defined. For `*mut T` the pointer must be valid for writing one `T`, and
    /// advancing it must stay within (or one past the end of) the same allocation.
    unsafe fn put(&mut self, value: T);
}

// SAFETY (impl): `put` assigns through `*self` and then advances it. The caller guarantees that the
// pointer is valid for writes of one `T` (see `OutputIt::put`). `T: Copy` means no drop glue runs
// on the old, possibly uninitialised, value that the assignment overwrites.
impl<T: Copy> OutputIt<T> for *mut T {
    unsafe fn put(&mut self, value: T) {
        unsafe {
            **self = value;
            // SAFETY: the caller guarantees the advanced pointer stays in or one past the allocation.
            *self = self.add(1);
        }
    }
}

/// C++ `std::back_insert_iterator` over a container `C`. Build it with [`back_inserter`].
pub struct BackInserter<'a, C>(&'a mut C);

/// C++ `std::back_inserter(c)`.
pub fn back_inserter<C>(container: &mut C) -> BackInserter<'_, C> {
    BackInserter(container)
}

impl<'a, T> OutputIt<T> for BackInserter<'a, Vec<T>> {
    unsafe fn put(&mut self, value: T) {
        self.0.push(value);
    }
}

impl<'a, const N: usize> OutputIt<u8> for BackInserter<'a, tr_strbuf<u8, N>> {
    unsafe fn put(&mut self, value: u8) {
        self.0.append(&value);
    }
}

/// C++ `std::copy_n(src, n, out)`: writes the first `n` elements of `src`, returns the advanced
/// iterator. Panics if `n > src.len()`.
///
/// # Safety
/// As [`OutputIt::put`] for `out`.
pub unsafe fn copy_n<T: Copy, O: OutputIt<T>>(src: &[T], n: usize, mut out: O) -> O {
    for &value in &src[..n] {
        // SAFETY: forwarded from this function's contract.
        unsafe { out.put(value) };
    }
    out
}

/// C++ `std::copy(first, last, out)` over a slice: writes every element of `src`, returns the
/// advanced iterator.
///
/// # Safety
/// As [`OutputIt::put`] for `out`.
pub unsafe fn copy<T: Copy, O: OutputIt<T>>(src: &[T], out: O) -> O {
    // SAFETY: forwarded from this function's contract.
    unsafe { copy_n(src, src.len(), out) }
}

/// C++ `std::transform(first, last, out, f)` over a slice: writes `f(x)` for every element `x` of
/// `src`, returns the advanced iterator.
///
/// # Safety
/// As [`OutputIt::put`] for `out`.
pub unsafe fn transform<S, T, O: OutputIt<T>>(
    src: &[S],
    mut out: O,
    mut f: impl FnMut(&S) -> T,
) -> O {
    for item in src {
        // SAFETY: forwarded from this function's contract.
        unsafe { out.put(f(item)) };
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn copy_n_appends_prefix_to_vec() {
        let mut v: Vec<i32> = vec![9];
        unsafe { copy_n(&[1, 2, 3, 4], 2, back_inserter(&mut v)) };
        assert_eq!(v, [9, 1, 2]);
    }

    #[test]
    #[should_panic]
    fn copy_n_past_end_of_src_panics() {
        let mut v: Vec<i32> = Vec::new();
        unsafe { copy_n(&[1, 2], 3, back_inserter(&mut v)) };
    }

    #[test]
    fn copy_appends_all_to_vec() {
        let mut v: Vec<u8> = Vec::new();
        unsafe { copy(&[5, 6, 7], back_inserter(&mut v)) };
        assert_eq!(v, [5, 6, 7]);
    }

    #[test]
    fn copy_into_raw_pointer_advances() {
        let mut buf = [0u8; 4];
        let base = buf.as_mut_ptr();
        let end = unsafe { copy(&[1, 2, 3], base) };
        assert_eq!(buf, [1, 2, 3, 0]);
        assert_eq!(unsafe { end.offset_from(base) }, 3);
    }

    #[test]
    fn copy_n_into_raw_pointer_writes_prefix() {
        let mut buf = [0u8; 4];
        let base = buf.as_mut_ptr();
        let end = unsafe { copy_n(&[7, 8, 9], 2, base) };
        assert_eq!(buf, [7, 8, 0, 0]);
        assert_eq!(unsafe { end.offset_from(base) }, 2);
    }

    #[test]
    fn transform_maps_into_vec() {
        let src = ["a", "bb", "ccc"];
        let mut v: Vec<u32> = Vec::new();
        unsafe { transform(&src, back_inserter(&mut v), |s| s.len() as u32) };
        assert_eq!(v, [1, 2, 3]);
    }

    #[test]
    fn copy_into_tr_strbuf_grows_past_inline_capacity() {
        let mut s: tr_strbuf<u8, 8> = tr_strbuf::new();
        unsafe { copy(b"hello", back_inserter(&mut s)) };
        assert_eq!(s.sv(), b"hello");
        let long = [b'x'; 20];
        unsafe { copy(&long, back_inserter(&mut s)) };
        assert_eq!(s.size(), 25);
        assert_eq!(&s.sv()[..5], b"hello");
        assert!(s.sv()[5..].iter().all(|&c| c == b'x'));
    }
}
