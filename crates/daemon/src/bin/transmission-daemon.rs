// Thin entry shim: calls the translated `tr_main` wrapper, `daemon::daemon::main`.
fn main() {
    daemon::daemon::main();
}
