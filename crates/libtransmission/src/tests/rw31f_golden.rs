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

// RW-31f S1 part 2 (design addendum S1/S2 sec. 5, review M3 option (a), D-10607): the second instance of the loop
// cases, on the Rust loop. Adapter-only (K5): `ev` re-exports evcompat with NO `extern "C"` block (a local item would
// shadow the glob import and call libevent's C function on a native key); evcompat exports `event_pending`,
// `event_base_got_exit` and `event_base_got_break` itself. The cases file is included unchanged. The thread cases and
// rw31f_migrated.rs (R1-R15, link) run natively from S2 (M3 (a): the migrated link tests need rpc_conn.rs's base type,
// flipped in S2).
pub(crate) mod native {
    /// The libevent subset on evcompat, plus the two bridge adapters on the native base.
    pub(crate) mod ev {
        pub(crate) use crate::ev_loop::evcompat::*;
        use crate::timer_ev::{EvTimerMaker, FdWatch};

        /// A persistent read watch on `fd`: the bridge's FdWatch, forwarded to the native loop. The cast is the key of
        /// the native base (never dereferenced; timer_ev.rs takes the tr-libevent-sys type until S2's import flip).
        pub(crate) fn watch_read(
            base: *mut event_base,
            fd: i32,
            cb: Box<dyn FnMut(i32) + Send>,
        ) -> Option<FdWatch> {
            FdWatch::new(base as *mut tr_libevent_sys::event_base, fd, cb)
        }
        /// The timer maker of `base`: the bridge's EvTimerMaker, forwarded to the native loop (same cast).
        pub(crate) fn timer_maker(base: *mut event_base) -> EvTimerMaker {
            EvTimerMaker::new(base as *mut tr_libevent_sys::event_base)
        }
    }
    // The cases file, unchanged, by `include!` (its spans and line numbers are the file's): the addendum's `#[path]`
    // through the inline modules does not build, rustc does not resolve `..` through the non-existent directory
    // tests/rw31f_golden/native/.
    pub(crate) mod loop_cases {
        include!("rw31f_loop_cases.rs");
    }
}

// RW-31f S1 (K11): the unit tests of ev_loop.rs, included here (design r4 sec. 3.5) instead of a tests/mod.rs line.
#[path = "rw31f_ev_loop_unit.rs"]
mod ev_loop_unit;
