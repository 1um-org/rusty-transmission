use std::ffi::CStr;
use std::ptr;
use tr_miniupnpc_sys::*;

#[test]
fn error_string_known_codes() {
    let s = unsafe { CStr::from_ptr(strupnperror(UPNPCOMMAND_SUCCESS as i32)) };
    assert_eq!(s.to_str().unwrap(), "Success");
    let s = unsafe { CStr::from_ptr(strupnperror(UPNPDISCOVER_SOCKET_ERROR)) };
    assert_eq!(s.to_str().unwrap(), "Miniupnpc Socket error");
}

#[test]
fn discover_short_timeout_does_not_crash() {
    unsafe {
        let mut err: i32 = 12345;
        let list = upnpDiscover(10, ptr::null(), ptr::null(), 0, 0, 2, &mut err);
        if list.is_null() {
            // On failure/no devices, miniupnpc stores a defined status code.
            assert!(err == UPNPDISCOVER_SUCCESS as i32 || err < 0, "err={err}");
        } else {
            freeUPNPDevlist(list);
        }
    }
}
