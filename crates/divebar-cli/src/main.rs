//! Thin executable entry point; documented application behavior lives in `divebar_cli`.

#![deny(missing_docs)]

/// Delegate command parsing and execution to the CLI application's library.
fn main() -> std::process::ExitCode {
    divebar_cli::run()
}
