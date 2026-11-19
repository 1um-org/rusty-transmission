// Helper program the subprocess test spawns (upstream tests/libtransmission/subprocess-test-program.cc).
// Built as the `subprocess-test` binary target (Cargo.toml); the body is the translated file in tests/.
#![allow(clippy::needless_return, clippy::needless_range_loop)]
#![recursion_limit = "1024"]


#[allow(clippy::deprecated_cfg_attr)]
#[cfg_attr(rustfmt, rustfmt::skip)]
#[path = "../tests/subprocess_test_program.rs"]
mod subprocess_test_program;

fn main() {
    subprocess_test_program::main();
}
