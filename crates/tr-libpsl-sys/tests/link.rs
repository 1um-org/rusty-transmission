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

        let host = CString::new("a.b.example.com").unwrap();
        let r = psl_registrable_domain(psl, host.as_ptr());
        assert!(!r.is_null());
        assert_eq!(CStr::from_ptr(r).to_str().unwrap(), "example.com");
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

#[test]
fn version_string() {
    // BUG-53 A15-B18: the version comes from the vendored version.txt (0.21.5), not the stale 0.21.1.
    let v = unsafe { CStr::from_ptr(psl_get_version()) };
    // libpsl appends " (no IDNA support)" when built without libidn2; the version number is the prefix.
    assert!(v.to_str().unwrap().starts_with("0.21.5"), "{v:?}");
}
