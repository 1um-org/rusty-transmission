use std::os::raw::c_int;
use tr_libutp_sys::*;

unsafe extern "C" fn on_sendto(_args: *mut utp_callback_arguments) -> u64 {
    0
}

#[test]
fn init_set_callback_userdata_destroy() {
    unsafe {
        let ctx = utp_init(2);
        assert!(!ctx.is_null());
        utp_set_callback(ctx, UTP_SENDTO as c_int, Some(on_sendto));
        assert_eq!(utp_context_set_option(ctx, UTP_RCVBUF as c_int, 1 << 20), 0);
        let mut marker = 7_i32;
        utp_context_set_userdata(ctx, (&mut marker as *mut i32).cast());
        assert_eq!(
            utp_context_get_userdata(ctx),
            (&mut marker as *mut i32).cast()
        );
        // No sockets: timeouts check is a no-op that must not crash.
        utp_check_timeouts(ctx);
        utp_destroy(ctx);
    }
}

#[test]
fn error_code_names() {
    // Declared as `extern const char *utp_error_code_names[]` (unknown length): index via pointer.
    let base = std::ptr::addr_of!(utp_error_code_names).cast::<*const std::os::raw::c_char>();
    let name = unsafe { std::ffi::CStr::from_ptr(*base.add(UTP_ETIMEDOUT as usize)) };
    assert_eq!(name.to_str().unwrap(), "UTP_ETIMEDOUT");
}
