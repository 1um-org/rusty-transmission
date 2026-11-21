// Thin entry shim: calls the translated `tr_main` wrapper, `utils::create::main`.
fn main() -> std::process::ExitCode {
    utils::create::main()
}
