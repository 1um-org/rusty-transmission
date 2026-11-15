use std::ffi::CStr;
use tr_libnatpmp_sys::*;

#[test]
fn error_strings() {
    let s = unsafe { CStr::from_ptr(strnatpmperr(NATPMP_ERR_INVALIDARGS)) };
    assert_eq!(s.to_str().unwrap(), "invalid arguments");
    let s = unsafe { CStr::from_ptr(strnatpmperr(NATPMP_ERR_CANNOTGETGATEWAY)) };
    assert_eq!(s.to_str().unwrap(), "cannot get default gateway ip address");
}

#[test]
fn init_null_is_invalid_args() {
    let rc = unsafe { initnatpmp(std::ptr::null_mut(), 0, 0) };
    assert_eq!(rc, NATPMP_ERR_INVALIDARGS);
}

#[test]
fn init_with_explicit_gateway_and_close() {
    // Forcing the gateway (127.0.0.1) avoids default-gateway lookup; the UDP socket is created
    // but nothing is sent.
    let mut n: natpmp_t = unsafe { std::mem::zeroed() };
    let gw = u32::from_ne_bytes([127, 0, 0, 1]);
    let rc = unsafe { initnatpmp(&mut n, 1, gw) };
    assert_eq!(rc, 0);
    // SAFETY: `n` was initialised by `initnatpmp` above and is a live, exclusively borrowed
    // natpmp_t; closenatpmp only closes the socket it set up and does not retain the pointer.
    let uv = unsafe { closenatpmp(&mut n) };
    assert_eq!(uv, 0);
}
