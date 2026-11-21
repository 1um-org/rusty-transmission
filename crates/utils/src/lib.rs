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

/// Shared process entry of the four binaries (RS-15): collects the process arguments as C strings (as C's `argv`),
/// runs `tr_main` and turns its result into the exit code through `output_exit_code` (failed stdout/stderr writes,
/// BUG-50b). The OS keeps the low 8 bits of the code, as `std::process::exit` did.
pub fn run_main(tr_main: impl FnOnce(&[&std::ffi::CStr]) -> i32) -> std::process::ExitCode {
    let args: Vec<std::ffi::CString> = std::env::args_os()
        .map(|arg| std::ffi::CString::new(std::os::unix::ffi::OsStringExt::into_vec(arg)).unwrap())
        .collect();
    let cargs: Vec<&std::ffi::CStr> = args.iter().map(|arg| arg.as_c_str()).collect();
    let code = tr_main(&cargs);
    std::process::ExitCode::from(
        (libtransmission::shim::strings::output_exit_code(code) & 0xff) as u8,
    )
}
