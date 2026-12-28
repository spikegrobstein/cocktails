//! Default/explicit interactive dispatch must never hang or emit control codes into pipes.

use std::{
    path::Path,
    process::{Command, Stdio},
};

/// Construct a process with no real terminal and deterministic data/inventory settings.
fn command() -> Command {
    let mut command = Command::new(env!("CARGO_BIN_EXE_divebar"));

    command
        .current_dir(Path::new(env!("CARGO_MANIFEST_DIR")).join("../.."))
        .env_remove("DIVEBAR_INGREDIENTS_DIR")
        .env_remove("DIVEBAR_RECIPES_DIR")
        .env_remove("DIVEBAR_INVENTORY_FILE")
        .env("DIVEBAR_NO_INVENTORY", "true")
        .stdin(Stdio::null());

    command
}

/// Both spellings dispatch to the TUI and reject non-terminal streams before setup.
#[test]
fn interactive_is_the_default_and_explicit_command() {
    for arguments in [
        vec![],
        vec!["interactive"],
        vec!["--color", "always", "interactive"],
    ] {
        let output = command().args(arguments).output().unwrap();
        let error = String::from_utf8(output.stderr).unwrap();

        assert_eq!(output.status.code(), Some(1));
        assert!(output.stdout.is_empty());
        assert!(error.contains("interactive mode requires terminal"));
        assert!(!error.contains('\x1b'));
    }
}

/// Help exposes the interactive command/default without needing terminal or data access.
#[test]
fn interactive_help_is_noninteractive() {
    let directory = tempfile::tempdir().unwrap();

    for arguments in [vec!["--help"], vec!["interactive", "--help"]] {
        let output = command()
            .current_dir(directory.path())
            .args(["--color", "never"])
            .args(arguments)
            .output()
            .unwrap();
        let text = String::from_utf8(output.stdout).unwrap();

        assert!(output.status.success());
        assert!(text.contains("interactive") || text.contains("browser"));
        assert!(!text.contains('\x1b'));
    }
}
