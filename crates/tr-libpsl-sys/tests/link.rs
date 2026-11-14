use std::ffi::{CStr, CString};
use tr_libpsl_sys::*;

#[test]
fn builtin_list_lookups() {
    unsafe {
        let psl = psl_builtin();
        assert!(!psl.is_null());

        let host = CString::new("www.example.co.uk").unwrap();
        let r = psl_registrable_domain(psl, host.as_ptr());
        assert!(!r.is_null());
        assert_eq!(CStr::from_ptr(r).to_str().unwrap(), "example.co.uk");

        let suffix = CString::new("co.uk").unwrap();
        assert_eq!(psl_is_public_suffix(psl, suffix.as_ptr()), 1);
    }
}

#[test]
fn utf8lower() {
    unsafe {
        let s = CString::new("WWW.Example.COM").unwrap();
        let mut lower: *mut std::os::raw::c_char = std::ptr::null_mut();
        let rc = psl_str_to_utf8lower(s.as_ptr(), std::ptr::null(), std::ptr::null(), &mut lower);
        assert_eq!(rc, psl_error_t::PSL_SUCCESS);
        assert_eq!(CStr::from_ptr(lower).to_str().unwrap(), "www.example.com");
        psl_free_string(lower);
    }
}
