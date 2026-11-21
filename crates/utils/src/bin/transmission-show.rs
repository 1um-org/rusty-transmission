// Thin entry shim: calls the translated `tr_main` wrapper, `utils::show::main`.
fn main() -> std::process::ExitCode {
    utils::show::main()
}
