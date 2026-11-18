//! `std::locale` stand-in (RULEBOOK section 11), enough for utils.cc `tr_locale_set_global`.
//!
//! C++ behaviour reproduced: `std::locale(name)` throws `std::runtime_error` when the name is not
//! a known locale (here: `new` returns `None`); `std::locale::global(loc)` installs `loc` as the
//! global locale (libstdc++ also calls `setlocale(LC_ALL, name)`) and returns the previous one;
//! `name()` returns the locale name.

use std::ffi::{CStr, CString};

#[cfg(test)]
thread_local! {
    /// BUG-69: the locale installed on this thread by `std_locale::global` (lib tests only).
    static THREAD_LOCALE: std::cell::RefCell<Option<(CString, libc::locale_t)>> = const { std::cell::RefCell::new(None) };
}

#[allow(non_camel_case_types)]
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct std_locale {
    name: CString,
}

impl std_locale {
    /// `std::locale(name)`; `None` where C++ throws.
    ///
    pub fn new(locale_name: &CStr) -> Option<std_locale> {
        // SAFETY: locale_name is a NUL-terminated string that outlives the call.
        let loc = unsafe {
            libc::newlocale(
                libc::LC_ALL_MASK,
                locale_name.as_ptr(),
                std::ptr::null_mut(),
            )
        };
        if loc.is_null() {
            return None;
        }
        // SAFETY: loc was just created and is not used again.
        unsafe { libc::freelocale(loc) };
        Some(std_locale {
            name: locale_name.to_owned(),
        })
    }

    /// `std::locale::global(locale)`: returns the previous global locale.
    ///
    /// BUG-69: in the lib test build the locale is installed for the calling thread only
    /// (`uselocale`), so a test that switches locale cannot change the errno text or decimal
    /// formatting seen by tests running on other threads. Production keeps the process-wide
    /// `setlocale`.
    pub fn global(locale: &std_locale) -> std_locale {
        let old = Self::current_name();
        Self::install(&locale.name);
        std_locale { name: old }
    }

    #[cfg(not(test))]
    fn current_name() -> CString {
        // SAFETY: setlocale(LC_ALL, NULL) returns a valid C string.
        unsafe { CStr::from_ptr(libc::setlocale(libc::LC_ALL, std::ptr::null())) }.to_owned()
    }

    #[cfg(not(test))]
    fn install(name: &CStr) {
        // SAFETY: name is NUL-terminated and outlives the call.
        unsafe { libc::setlocale(libc::LC_ALL, name.as_ptr()) };
    }

    #[cfg(test)]
    fn process_name() -> CString {
        // SAFETY: setlocale(LC_ALL, NULL) returns a valid C string.
        unsafe { CStr::from_ptr(libc::setlocale(libc::LC_ALL, std::ptr::null())) }.to_owned()
    }

    #[cfg(test)]
    fn current_name() -> CString {
        THREAD_LOCALE.with(|t| {
            t.borrow()
                .as_ref()
                .map(|(n, _)| n.clone())
                .unwrap_or_else(Self::process_name)
        })
    }

    #[cfg(test)]
    fn install(name: &CStr) {
        let process = Self::process_name();
        THREAD_LOCALE.with(|t| {
            let mut slot = t.borrow_mut();
            // SAFETY: name is NUL-terminated; every locale_t used here is created by newlocale below, and the previous one is freed only after uselocale switched away from it.
            unsafe {
                let new = if name == process.as_c_str() {
                    // back to the process locale: nothing to keep
                    libc::uselocale(-1isize as libc::locale_t); // LC_GLOBAL_LOCALE
                    None
                } else {
                    let loc =
                        libc::newlocale(libc::LC_ALL_MASK, name.as_ptr(), std::ptr::null_mut());
                    if loc.is_null() {
                        return;
                    }
                    libc::uselocale(loc);
                    Some((name.to_owned(), loc))
                };
                if let Some((_, old)) = slot.take() {
                    libc::freelocale(old);
                }
                *slot = new;
            }
        });
    }

    /// `std::locale::name()`
    pub fn name(&self) -> &CStr {
        &self.name
    }

    /// `std::locale::classic()`
    pub fn classic() -> std_locale {
        std_locale {
            name: c"C".to_owned(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn locale() {
        assert!(std_locale::new(c"no_SUCH.locale").is_none());
        let c = std_locale::new(c"C").unwrap();
        assert_eq!(c.name(), c"C");
        let old = std_locale::global(&c);
        let back = std_locale::global(&old);
        assert_eq!(back.name(), c"C");
        assert_eq!(std_locale::classic().name(), c"C");
    }

    fn fmt_1_5() -> Vec<u8> {
        let mut buf = [0u8; 32];
        // SAFETY: buf is large enough for the formatted number and the format is NUL-terminated.
        unsafe { libc::snprintf(buf.as_mut_ptr().cast(), 32, c"%.1f".as_ptr(), 1.5f64) };
        CStr::from_bytes_until_nul(&buf)
            .unwrap()
            .to_bytes()
            .to_vec()
    }

    /// BUG-69: switching the locale on one thread must not change another thread's view.
    #[test]
    fn locale_switch_is_thread_scoped() {
        let Some(fr) = ["fr_FR.UTF-8", "fr_FR.utf8", "de_DE.UTF-8", "de_DE.utf8"]
            .iter()
            .find_map(|n| std_locale::new(&CString::new(*n).unwrap()))
        else {
            return; // no comma-decimal locale installed: nothing to observe
        };
        let old = std_locale::global(&fr);
        let other = std::thread::spawn(fmt_1_5).join().unwrap();
        let mine = fmt_1_5();
        std_locale::global(&old);
        assert_eq!(other, b"1.5", "another thread saw the locale switch");
        assert_eq!(mine, b"1,5", "the switching thread did not get the locale");
        assert_eq!(fmt_1_5(), b"1.5");
    }
}
