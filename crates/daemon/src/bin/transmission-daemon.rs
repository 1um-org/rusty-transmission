// Thin entry shim: calls the translated `tr_main` wrapper, `daemon::daemon::main`.
fn main() -> std::process::ExitCode {
    daemon::daemon::main()
}
