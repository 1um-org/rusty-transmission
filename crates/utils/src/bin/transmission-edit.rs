// Thin entry shim: calls the translated `tr_main` wrapper, `utils::edit::main`.
fn main() -> std::process::ExitCode {
    utils::edit::main()
}
