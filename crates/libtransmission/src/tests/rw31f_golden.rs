// RW-31f S0 (D-697, D-10600; design docs/audit/batches/C100/RW-31f-design.md sec. 3.2): the instance of the RW-31f
// golden cases on the old driver (real libevent, crates/tr-libevent-sys). The cases files rw31f_loop_cases.rs and
// rw31f_thread_cases.rs never change; they name the libevent subset only through `super::ev`. S1 adds a second
// instance on the Rust loop (an adapter like this one whose `ev` re-exports evcompat); S2 flips the import line below
// to evcompat. Evidence: docs/audit/batches/C100/S0-goldens.md.

/// The libevent API subset the cases use (event_base_*, event_*, EV_*, EVLOOP_*, timeval).
pub(crate) mod ev {
    pub(crate) use tr_libevent_sys::*;
}

#[path = "rw31f_loop_cases.rs"]
mod loop_cases;
#[path = "rw31f_thread_cases.rs"]
mod thread_cases;
