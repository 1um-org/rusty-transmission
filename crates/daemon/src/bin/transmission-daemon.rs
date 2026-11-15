// Thin entry shim [deviation: daemon.250]: calls the translated `tr_main` wrapper, `daemon::daemon::main`.
fn main() {
    daemon::daemon::main();
}
