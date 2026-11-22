// RW-31f S0 (D-697, D-10600; design docs/audit/batches/C100/RW-31f-design.md sec. 3.2): the instance of the RW-31f
// golden cases on the old driver (real libevent, crates/tr-libevent-sys). The cases files rw31f_loop_cases.rs and
// rw31f_thread_cases.rs never change; they name the libevent subset only through `super::ev`. S1 adds a second
// instance on the Rust loop (an adapter like this one whose `ev` re-exports evcompat); S2 flips the import line below
// to evcompat. Evidence: docs/audit/batches/C100/S0-goldens.md.

/// The libevent API subset the cases and the migrated tests (rw31f_migrated.rs) use (event_base_*, event_*, EV_*,
/// EVLOOP_*, timeval), plus the adapter of the two bridge APIs (`watch_read`, `timer_maker`).
pub(crate) mod ev {
    use crate::timer_ev::{EvTimerMaker, FdWatch};
    use std::ffi::{c_int, c_short};
    pub(crate) use tr_libevent_sys::*;

    // libevent 2.1.12 event.h functions of the subset that tr-libevent-sys does not bind (its allowlist,
    // crates/tr-libevent-sys/build.rs:7-66); they are in the same static libevent. evcompat provides the same names.
    extern "C" {
        // event.h: int event_pending(const struct event *ev, short events, struct timeval *tv);
        pub(crate) fn event_pending(ev: *const event, events: c_short, tv: *mut timeval) -> c_int;
        // event.h: int event_base_got_exit(struct event_base *);
        pub(crate) fn event_base_got_exit(base: *mut event_base) -> c_int;
        // event.h: int event_base_got_break(struct event_base *);
        pub(crate) fn event_base_got_break(base: *mut event_base) -> c_int;
    }

    /// A persistent read watch on `fd` (port02c adapter form): the bridge's FdWatch on this build.
    pub(crate) fn watch_read(
        base: *mut event_base,
        fd: i32,
        cb: Box<dyn FnMut(i32) + Send>,
    ) -> Option<FdWatch> {
        FdWatch::new(base, fd, cb)
    }
    /// The timer maker of `base`: the bridge's EvTimerMaker on this build.
    pub(crate) fn timer_maker(base: *mut event_base) -> EvTimerMaker {
        EvTimerMaker::new(base)
    }
}

#[path = "rw31f_loop_cases.rs"]
pub(crate) mod loop_cases;
#[path = "rw31f_thread_cases.rs"]
mod thread_cases;
