//! Strings as bytes (RULEBOOK R4.15, section 11).

use std::ffi::CStr;
use std::fmt;
use std::os::raw::c_char;

/// `"lit"sv`: a `&'static [u8]`.
#[macro_export]
macro_rules! sv {
    ($s:expr) => {
        $s.as_bytes()
    };
}

/// Display for byte strings: valid UTF-8 verbatim, each invalid sequence as U+FFFD.
/// Width, fill, alignment and precision are honoured as for `str`.
pub struct B<'a>(pub &'a [u8]);

impl fmt::Display for B<'_> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.pad(&String::from_utf8_lossy(self.0))
    }
}

impl fmt::Debug for B<'_> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        fmt::Debug::fmt(&*String::from_utf8_lossy(self.0), f)
    }
}

/// `std::string_view{c_str}`. A null pointer gives the empty view (upstream: undefined).
///
/// # Safety
/// `p` is null or points to a NUL-terminated string that outlives every use of the result.
pub unsafe fn cstr_to_sv(p: *const c_char) -> &'static [u8] {
    if p.is_null() {
        return b"";
    }
    // SAFETY: caller guarantees NUL termination and lifetime.
    CStr::from_ptr(p).to_bytes()
}

/// A NUL-terminated copy of a byte string (`s.c_str()`); must outlive the pointer use.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CStrTemp(Vec<u8>);

impl CStrTemp {
    pub fn as_ptr(&self) -> *const c_char {
        self.0.as_ptr() as *const c_char
    }
    /// The bytes without the trailing NUL.
    pub fn to_bytes(&self) -> &[u8] {
        &self.0[..self.0.len() - 1]
    }
}

pub fn c_str(s: &[u8]) -> CStrTemp {
    let mut v = Vec::with_capacity(s.len() + 1);
    v.extend_from_slice(s);
    v.push(0);
    CStrTemp(v)
}

/// `x.c_str()` as a method on byte strings and vectors.
pub trait HasCStr {
    fn c_str(&self) -> CStrTemp;
}

impl HasCStr for [u8] {
    fn c_str(&self) -> CStrTemp {
        c_str(self)
    }
}

impl HasCStr for Vec<u8> {
    fn c_str(&self) -> CStrTemp {
        c_str(self)
    }
}

/// What `sv.find(x)` accepts: a byte or a byte string.
pub trait SvNeedle {
    fn find_in(&self, hay: &[u8]) -> Option<usize>;
    fn is_prefix_of(&self, hay: &[u8]) -> bool;
    fn is_suffix_of(&self, hay: &[u8]) -> bool;
}

impl SvNeedle for u8 {
    fn find_in(&self, hay: &[u8]) -> Option<usize> {
        hay.iter().position(|b| b == self)
    }
    fn is_prefix_of(&self, hay: &[u8]) -> bool {
        hay.first() == Some(self)
    }
    fn is_suffix_of(&self, hay: &[u8]) -> bool {
        hay.last() == Some(self)
    }
}

impl SvNeedle for [u8] {
    fn find_in(&self, hay: &[u8]) -> Option<usize> {
        if self.is_empty() {
            return Some(0);
        }
        hay.windows(self.len()).position(|w| w == self)
    }
    fn is_prefix_of(&self, hay: &[u8]) -> bool {
        hay.starts_with(self)
    }
    fn is_suffix_of(&self, hay: &[u8]) -> bool {
        hay.ends_with(self)
    }
}

impl<const N: usize> SvNeedle for [u8; N] {
    fn find_in(&self, hay: &[u8]) -> Option<usize> {
        self[..].find_in(hay)
    }
    fn is_prefix_of(&self, hay: &[u8]) -> bool {
        hay.starts_with(self)
    }
    fn is_suffix_of(&self, hay: &[u8]) -> bool {
        hay.ends_with(self)
    }
}

impl SvNeedle for Vec<u8> {
    fn find_in(&self, hay: &[u8]) -> Option<usize> {
        self[..].find_in(hay)
    }
    fn is_prefix_of(&self, hay: &[u8]) -> bool {
        hay.starts_with(self)
    }
    fn is_suffix_of(&self, hay: &[u8]) -> bool {
        hay.ends_with(self)
    }
}

impl<T: SvNeedle + ?Sized> SvNeedle for &T {
    fn find_in(&self, hay: &[u8]) -> Option<usize> {
        (**self).find_in(hay)
    }
    fn is_prefix_of(&self, hay: &[u8]) -> bool {
        (**self).is_prefix_of(hay)
    }
    fn is_suffix_of(&self, hay: &[u8]) -> bool {
        (**self).is_suffix_of(hay)
    }
}

/// `sv.find(x)`: the position, or `usize::MAX` (`npos`).
pub fn sv_find<N: SvNeedle + ?Sized>(sv: &[u8], needle: &N) -> usize {
    needle.find_in(sv).unwrap_or(usize::MAX)
}

pub fn sv_starts_with<N: SvNeedle + ?Sized>(sv: &[u8], needle: &N) -> bool {
    needle.is_prefix_of(sv)
}

pub fn sv_ends_with<N: SvNeedle + ?Sized>(sv: &[u8], needle: &N) -> bool {
    needle.is_suffix_of(sv)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sv_macro_is_static_bytes() {
        let s: &'static [u8] = sv!("abc");
        assert_eq!(s, b"abc");
    }

    #[test]
    fn b_display_lossy_and_padding() {
        assert_eq!(format!("{}", B(b"abc")), "abc");
        assert_eq!(format!("{}", B(b"a\xffb")), "a\u{fffd}b");
        assert_eq!(format!("[{:<5}]", B(b"ab")), "[ab   ]");
        assert_eq!(format!("[{:>5}]", B(b"ab")), "[   ab]");
        let v: Vec<u8> = b"xyz".to_vec();
        assert_eq!(B(&v).to_string(), "xyz");
        assert_eq!(B(b"a\nb").to_string(), "a\nb");
    }

    #[test]
    fn c_strings() {
        let t = c_str(b"hello");
        // SAFETY: NUL-terminated copy owned by `t`.
        let back = unsafe { cstr_to_sv(t.as_ptr()) };
        assert_eq!(back, b"hello");
        assert_eq!(t.to_bytes(), b"hello");
        assert_eq!(b"hi".to_vec().c_str().to_bytes(), b"hi");
        assert_eq!(b"hi"[..].c_str().to_bytes(), b"hi");
        // SAFETY: null is allowed.
        assert_eq!(unsafe { cstr_to_sv(std::ptr::null()) }, b"");
    }

    #[test]
    fn find_starts_ends() {
        let s = b"hello world";
        assert_eq!(sv_find(s, b"world"), 6);
        assert_eq!(sv_find(s, b"xyz"), usize::MAX);
        assert_eq!(sv_find(s, &b' '), 5);
        assert_eq!(sv_find(s, &b"".to_vec()), 0);
        assert_eq!(sv_find(s, &b"hello world!"[..]), usize::MAX);
        assert!(sv_starts_with(s, b"hello"));
        assert!(!sv_starts_with(s, b"world"));
        assert!(sv_ends_with(s, b"world"));
        assert!(sv_ends_with(s, &b'd'));
        assert!(sv_starts_with(s, &b'h'));
        assert!(!sv_ends_with(b"", &b'd'));
    }
}
