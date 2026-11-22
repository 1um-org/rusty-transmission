// PORT-02c (D-19021): the build-specific glue of port02c_timer_regress.rs, bridge build. A persistent read watch
// (libevent: event_new(base, fd, EV_READ|EV_PERSIST, cb, arg) + event_add(ev, NULL); dropped: event_free) is the
// bridge's FdWatch. The libevent build (port 4c4da3c4) has its own version of this file, recorded in
// docs/audit/batches/P02/C84-P02c-ev-adapter-lev.rs; the cases file is the same on both builds.
use crate::ev_loop::evcompat::event_base;

pub(crate) type ReadWatch = crate::timer_ev::FdWatch;

// None when base is null or fd cannot be watched
pub(crate) fn watch_read(
    base: *mut event_base,
    fd: i32,
    cb: Box<dyn FnMut(i32) + Send>,
) -> Option<ReadWatch> {
    crate::timer_ev::FdWatch::new(base, fd, cb)
}
