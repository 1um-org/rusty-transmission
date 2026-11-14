use std::os::raw::{c_int, c_short, c_void};
use tr_libevent_sys::*;

unsafe extern "C" fn on_timer(_fd: c_int, _what: c_short, arg: *mut c_void) {
    *(arg as *mut c_int) += 1;
}

#[test]
fn evbuffer_round_trip() {
    unsafe {
        let buf = evbuffer_new();
        assert!(!buf.is_null());
        let data = b"hello libevent";
        assert_eq!(evbuffer_add(buf, data.as_ptr().cast(), data.len()), 0);
        assert_eq!(evbuffer_get_length(buf), data.len());
        let mut out = [0u8; 32];
        let n = evbuffer_remove(buf, out.as_mut_ptr().cast(), out.len());
        assert_eq!(n as usize, data.len());
        assert_eq!(&out[..data.len()], data);
        assert_eq!(evbuffer_get_length(buf), 0);
        evbuffer_free(buf);
    }
}

#[test]
fn zero_timeout_timer_fires_once() {
    unsafe {
        let base = event_base_new();
        assert!(!base.is_null());
        let mut count: c_int = 0;
        let ev = event_new(
            base,
            -1,
            0,
            Some(on_timer),
            (&mut count as *mut c_int).cast(),
        );
        assert!(!ev.is_null());
        let tv = timeval {
            tv_sec: 0,
            tv_usec: 0,
        };
        assert_eq!(event_add(ev, &tv), 0);
        // returns 1: loop ran and no events remain pending
        assert_eq!(event_base_loop(base, EVLOOP_NONBLOCK as c_int), 1);
        // Second pass: nothing pending, must not fire again.
        event_base_loop(base, EVLOOP_NONBLOCK as c_int);
        assert_eq!(count, 1);
        event_free(ev);
        event_base_free(base);
    }
}

#[test]
fn evhttp_new_succeeds() {
    unsafe {
        let base = event_base_new();
        let http = evhttp_new(base);
        assert!(!http.is_null());
        evhttp_free(http);
        event_base_free(base);
    }
}
