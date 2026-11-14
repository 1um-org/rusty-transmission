//! `std::locale` stand-in (RULEBOOK section 11), enough for utils.cc `tr_locale_set_global`.
//!
//! C++ behaviour reproduced: `std::locale(name)` throws `std::runtime_error` when the name is not
//! a known locale (here: `new` returns `None`); `std::locale::global(loc)` installs `loc` as the
//! global locale (libstdc++ also calls `setlocale(LC_ALL, name)`) and returns the previous one;
//! `name()` returns the locale name.

use std::ffi::{CStr, CString};
use std::os::raw::c_char;

#[allow(non_camel_case_types)]
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct std_locale {
    name: Vec<u8>,
}

impl std_locale {
    /// `std::locale(name)`; `None` where C++ throws.
    ///
    /// # Safety-ish
    /// `locale_name` must be a NUL-terminated string.
    pub fn new(locale_name: *const c_char) -> Option<std_locale> {
        // SAFETY: caller supplies a NUL-terminated string, as upstream.
        let loc = unsafe { libc::newlocale(libc::LC_ALL_MASK, locale_name, std::ptr::null_mut()) };
        if loc.is_null() {
            return None;
        }
        // SAFETY: loc was just created and is not used again.
        unsafe { libc::freelocale(loc) };
        // SAFETY: NUL-terminated as above.
        Some(std_locale {
            name: unsafe { CStr::from_ptr(locale_name) }.to_bytes().to_vec(),
        })
    }

    /// `std::locale::global(locale)`: returns the previous global locale.
    pub fn global(locale: &std_locale) -> std_locale {
        // SAFETY: setlocale(LC_ALL, NULL) returns a valid C string.
        let old = unsafe { CStr::from_ptr(libc::setlocale(libc::LC_ALL, std::ptr::null())) }
            .to_bytes()
            .to_vec();
        let name = CString::new(locale.name.clone()).unwrap();
        // SAFETY: name outlives the call.
        unsafe { libc::setlocale(libc::LC_ALL, name.as_ptr()) };
        std_locale { name: old }
    }

    /// `std::locale::name()`
    pub fn name(&self) -> &[u8] {
        &self.name
    }

    /// `std::locale::classic()`
    pub fn classic() -> std_locale {
        std_locale {
            name: b"C".to_vec(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn locale() {
        assert!(std_locale::new(c"no_SUCH.locale".as_ptr()).is_none());
        let c = std_locale::new(c"C".as_ptr()).unwrap();
        assert_eq!(c.name(), b"C");
        let old = std_locale::global(&c);
        let back = std_locale::global(&old);
        assert_eq!(back.name(), b"C");
        assert_eq!(std_locale::classic().name(), b"C");
    }
}
