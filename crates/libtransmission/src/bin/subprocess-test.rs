// Helper program the subprocess test spawns (upstream tests/libtransmission/subprocess-test-program.cc).
// Built as the `subprocess-test` binary target (Cargo.toml); the body is the translated file in tests/.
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
#![allow(non_local_definitions)]
#![allow(unused_must_use)]
#![recursion_limit = "1024"]


#[allow(clippy::deprecated_cfg_attr)]
#[cfg_attr(rustfmt, rustfmt::skip)]
#[path = "../tests/subprocess_test_program.rs"]
mod subprocess_test_program;

fn main() {
    subprocess_test_program::main();
}
