// Thin entry shim: calls the translated `tr_main` wrapper, `utils::remote::main`.
fn main() -> std::process::ExitCode {
    utils::remote::main()
}
