// RW-31f S0 (D-697, D-10600; design docs/audit/batches/C100/RW-31f-design.md sec. 3.2): the instance of the RW-31f
// golden cases on the old driver (real libevent, crates/tr-libevent-sys). The cases files rw31f_loop_cases.rs and
// rw31f_thread_cases.rs never change; they name the libevent subset only through `super::ev`. S1 adds a second
// instance on the Rust loop (an adapter like this one whose `ev` re-exports evcompat); S2 flips the import line below
// to evcompat. Evidence: docs/audit/batches/C100/S0-goldens.md.

/// The libevent API subset the cases and the migrated tests (rw31f_migrated.rs) use (event_base_*, event_*, EV_*,
/// EVLOOP_*, timeval), plus the adapter of the two bridge APIs (`watch_read`, `timer_maker`).
pub(crate) mod ev {
    pub(crate) use crate::ev_loop::evcompat::*;
    use crate::timer_ev::{EvTimerMaker, FdWatch};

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

// RW-31f S2 (design addendum S1/S2 sec. 5, review M3 option (a), D-10607): the `ev` adapter above re-exports evcompat
// (its import line flipped, its `extern "C"` block of event_pending / event_base_got_exit / event_base_got_break removed:
// evcompat exports the three names, a local item would shadow the glob import and call libevent), so the loop cases, the
// thread cases and rw31f_migrated.rs (R1-R15, link) all run on the Rust loop. The S1 `native` instance duplicated it and
// is removed (S2-record.md).

// RW-31f S1 (K11): the unit tests of ev_loop.rs, included here (design r4 sec. 3.5) instead of a tests/mod.rs line.
#[path = "rw31f_ev_loop_unit.rs"]
mod ev_loop_unit;
