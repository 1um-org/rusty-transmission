//! C++ output iterators and the `std::copy_n` / `std::copy` / `std::transform` algorithms
//! (RULEBOOK section 11; RULEBOOK 1.3 item 2). Not translated, no line format.
//!
//! An output iterator is anything that accepts values of `T` one at a time. `put` writes one
//! value and advances the iterator; the algorithms return the advanced iterator, as in C++.
//!
//! UNS-03 S4: everything here is safe. The raw-pointer iterator (`impl OutputIt<T> for *mut T`)
//! is replaced by [`SliceCursor`], a bounds-checked cursor over `&mut [T]`: writing past the end
//! panics instead of being undefined behaviour.

use crate::tr_strbuf::tr_strbuf;

/// C++ `OutputIterator` for values of type `T`.
pub trait OutputIt<T> {
    /// Writes `value` at the current position and advances to the next position.
    fn put(&mut self, value: T);
}

/// An output iterator over a mutable slice (the C++ `T*` output iterator, bounds-checked).
/// Build it with [`SliceCursor::new`]; [`SliceCursor::pos`] is the number of values written.
pub struct SliceCursor<'a, T> {
    buf: &'a mut [T],
    pos: usize,
}

impl<'a, T> SliceCursor<'a, T> {
    /// A cursor at the start of `buf`.
    pub fn new(buf: &'a mut [T]) -> Self {
        SliceCursor { buf, pos: 0 }
    }

    /// The current position: how far the cursor has advanced from the start of the slice.
    pub fn pos(&self) -> usize {
        self.pos
    }
}

impl<T: Copy> OutputIt<T> for SliceCursor<'_, T> {
    /// Panics when the cursor is at the end of the slice.
    fn put(&mut self, value: T) {
        self.buf[self.pos] = value;
        self.pos += 1;
    }
}

/// C++ `std::back_insert_iterator` over a container `C`. Build it with [`back_inserter`].
pub struct BackInserter<'a, C>(&'a mut C);

/// C++ `std::back_inserter(c)`.
pub fn back_inserter<C>(container: &mut C) -> BackInserter<'_, C> {
    BackInserter(container)
}

impl<'a, T> OutputIt<T> for BackInserter<'a, Vec<T>> {
    fn put(&mut self, value: T) {
        self.0.push(value);
    }
}

impl<'a, const N: usize> OutputIt<u8> for BackInserter<'a, tr_strbuf<u8, N>> {
    fn put(&mut self, value: u8) {
        self.0.append(&value);
    }
}

/// C++ `std::copy_n(src, n, out)`: writes the first `n` elements of `src`, returns the advanced
/// iterator. Panics if `n > src.len()`.
pub fn copy_n<T: Copy, O: OutputIt<T>>(src: &[T], n: usize, mut out: O) -> O {
    for &value in &src[..n] {
        out.put(value);
    }
    out
}

/// C++ `std::copy(first, last, out)` over a slice: writes every element of `src`, returns the
/// advanced iterator.
pub fn copy<T: Copy, O: OutputIt<T>>(src: &[T], out: O) -> O {
    copy_n(src, src.len(), out)
}

/// C++ `std::transform(first, last, out, f)` over a slice: writes `f(x)` for every element `x` of
/// `src`, returns the advanced iterator.
pub fn transform<S, T, O: OutputIt<T>>(src: &[S], mut out: O, mut f: impl FnMut(&S) -> T) -> O {
    for item in src {
        out.put(f(item));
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
        let end = copy(&[1, 2, 3], SliceCursor::new(&mut buf)).pos();
        assert_eq!(buf, [1, 2, 3, 0]);
        assert_eq!(end, 3);
    }

    #[test]
    fn copy_n_into_raw_pointer_writes_prefix() {
        let mut buf = [0u8; 4];
        let end = copy_n(&[7, 8, 9], 2, SliceCursor::new(&mut buf)).pos();
        assert_eq!(buf, [7, 8, 0, 0]);
        assert_eq!(end, 2);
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
