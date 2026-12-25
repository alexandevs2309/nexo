#[cfg(not(target_arch = "wasm32"))]
fn main() -> std::process::ExitCode {
    basilisco::cli::main()
}

#[cfg(target_arch = "wasm32")]
fn main() {}
