// Crate attributes (RULEBOOK 1.3).
#![allow(nonstandard_style)]
#![allow(
    dead_code,
    unused_variables,
    unused_assignments,
    unused_mut,
    unused_imports
)]
#![allow(
    unused_parens,
    unused_braces,
    unused_macros,
    unused_comparisons
)]
#![allow(unreachable_code, unreachable_patterns, irrefutable_let_patterns)]
#![allow(
    private_interfaces,
    private_bounds,
    mismatched_lifetime_syntaxes
)]
#![allow(clippy::needless_return, clippy::pedantic, clippy::nursery)]
#![warn(unsafe_op_in_unsafe_fn)]
#![recursion_limit = "1024"]

#[macro_use]
extern crate libtransmission;

#[rustfmt::skip]
pub mod daemon;
// RS-15: daemon_posix uses Linux-only facilities (fork/setsid, pthread_sigmask and signal-mask semantics); the reference build is Linux (D-014).
#[cfg(not(target_os = "linux"))]
compile_error!(
    "the daemon crate supports Linux only (daemon_posix needs fork, setsid and Linux signal-mask semantics)"
);
#[cfg(target_os = "linux")]
#[rustfmt::skip]
pub mod daemon_posix;
