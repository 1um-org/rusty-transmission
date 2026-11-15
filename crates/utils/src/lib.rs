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
    unused_unsafe,
    unused_macros,
    unused_comparisons
)]
#![allow(unreachable_code, unreachable_patterns, irrefutable_let_patterns)]
#![allow(
    static_mut_refs,
    private_interfaces,
    private_bounds,
    mismatched_lifetime_syntaxes
)]
#![allow(clippy::all, clippy::pedantic, clippy::nursery)]
#![allow(unsafe_op_in_unsafe_fn)]
#![recursion_limit = "1024"]

#[macro_use]
extern crate libtransmission;

#[cfg_attr(rustfmt, rustfmt::skip)]
pub mod create;
#[cfg_attr(rustfmt, rustfmt::skip)]
pub mod edit;
#[cfg_attr(rustfmt, rustfmt::skip)]
pub mod show;
#[cfg_attr(rustfmt, rustfmt::skip)]
pub mod remote;
