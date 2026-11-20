// PORT-02c (D-19021): the build-specific glue of port02c_timer_regress.rs, libevent build (port 4c4da3c4, no FdWatch).
// Same signature as the bridge version (crates/libtransmission/src/tests/port02c_ev_adapter.rs), over raw libevent on
// the same base, as the old session.rs/tr_udp.rs udp code did: event_new(base, fd, EV_READ|EV_PERSIST, cb, arg) +
// event_add(ev, NULL); dropped: event_free (event_del first, which waits for a callback running on another thread).
// Used only to run the cases on the libevent build: copied into that worktree, never committed there.
use std::ffi::{c_short, c_void};
use std::sync::{Arc, Mutex};
use tr_libevent_sys::*;

type Cb = Arc<Mutex<Box<dyn FnMut(i32) + Send>>>;

pub(crate) struct ReadWatch {
    ev: *mut event,
    cb: *mut Cb,
}
// SAFETY: the event and the callback box are owned by this handle alone; libevent locking (tr_evthread_init) makes event_free from another thread wait for a running callback.
unsafe impl Send for ReadWatch {}

extern "C" fn on_read(fd: std::ffi::c_int, _: c_short, arg: *mut c_void) {
    // SAFETY: arg is the Cb box made in watch_read; it is freed only after event_free, which waits for this callback (or runs inside it, after the clone below).
    let cb = unsafe { (*(arg as *const Cb)).clone() };
    (cb.lock().unwrap_or_else(std::sync::PoisonError::into_inner))(fd);
}

// None when base is null or fd cannot be watched
pub(crate) fn watch_read(
    base: *mut event_base,
    fd: i32,
    cb: Box<dyn FnMut(i32) + Send>,
) -> Option<ReadWatch> {
    if base.is_null() {
        return None;
    }
    let cb: *mut Cb = Box::into_raw(Box::new(Arc::new(Mutex::new(cb))));
    // SAFETY: base is a live event_base; cb stays alive until the event is freed (Drop).
    let ev = unsafe {
        event_new(
            base,
            fd,
            (EV_READ | EV_PERSIST) as i16,
            Some(on_read),
            cb as *mut c_void,
        )
    };
    // SAFETY: ev is null or the event made above; a null event is never added.
    if ev.is_null() || unsafe { event_add(ev, std::ptr::null()) } != 0 {
        // SAFETY: ev (when not null) and cb were made above and are not referenced elsewhere.
        unsafe {
            if !ev.is_null() {
                event_free(ev);
            }
            drop(Box::from_raw(cb));
        }
        return None;
    }
    Some(ReadWatch { ev, cb })
}

impl Drop for ReadWatch {
    fn drop(&mut self) {
        // SAFETY: ev and cb were made in watch_read and are freed once, here, the event first.
        unsafe {
            event_free(self.ev);
            drop(Box::from_raw(self.cb));
        }
    }
}
