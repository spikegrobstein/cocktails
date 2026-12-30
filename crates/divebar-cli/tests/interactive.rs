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
        .env_remove("DIVEBAR_COLORSCHEME")
        .env_remove("DIVEBAR_COLOR_DEPTH")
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

/// Built-in names and valid plugins work before/after the command and without a subcommand.
#[test]
fn colorscheme_selection_and_cli_precedence() {
    for arguments in [
        vec!["--colorscheme", "tokyonight"],
        vec!["interactive", "--colorscheme", "catppuccin"],
        vec!["--colorscheme", "catppuccin", "interactive"],
    ] {
        let output = command()
            .env("DIVEBAR_COLORSCHEME", "missing-theme.toml")
            .env("DIVEBAR_COLOR_DEPTH", "invalid")
            .args(arguments)
            .args(["--color-depth", "256"])
            .output()
            .unwrap();
        assert_eq!(output.status.code(), Some(1));
        assert!(
            String::from_utf8_lossy(&output.stderr).contains("interactive mode requires terminal")
        );
    }
}

/// Theme errors are reported before terminal setup; no-color does not ignore malformed plugins.
#[test]
fn colorscheme_errors_are_noninteractive() {
    for arguments in [
        vec!["--colorscheme", "missing-theme.toml", "interactive"],
        vec!["--color", "never", "interactive"],
    ] {
        let output = command()
            .env("DIVEBAR_COLORSCHEME", "missing-theme.toml")
            .args(arguments)
            .output()
            .unwrap();
        assert_eq!(output.status.code(), Some(1));
        assert!(output.stdout.is_empty());
        let error = String::from_utf8(output.stderr).unwrap();
        assert!(error.contains("could not read colorscheme"));
        assert!(!error.contains('\x1b'));
    }

    let directory = tempfile::tempdir().unwrap();
    let path = directory.path().join("bad.toml");
    std::fs::write(&path, "version = 99\nname = 'Bad'").unwrap();
    let output = command().arg("--colorscheme").arg(path).output().unwrap();
    assert_eq!(output.status.code(), Some(1));
    assert!(String::from_utf8_lossy(&output.stderr).contains("invalid colorscheme"));
}

/// File paths are relative to cwd, independently of catalog locations.
#[test]
fn local_colorscheme_paths_and_environment_defaults() {
    let directory = tempfile::tempdir().unwrap();
    std::fs::write(
        directory.path().join("theme.toml"),
        include_str!("../../divebar-tui/colorschemes/tokyonight.toml"),
    )
    .unwrap();
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let output = command()
        .current_dir(directory.path())
        .env("DIVEBAR_INGREDIENTS_DIR", root.join("ingredients"))
        .env("DIVEBAR_RECIPES_DIR", root.join("recipes"))
        .env("DIVEBAR_COLORSCHEME", "theme.toml")
        .env("DIVEBAR_COLOR_DEPTH", "16")
        .output()
        .unwrap();
    assert_eq!(output.status.code(), Some(1));
    assert!(String::from_utf8_lossy(&output.stderr).contains("interactive mode requires terminal"));
}

/// Theme files are never consulted by noninteractive output or help/version.
#[test]
fn themes_do_not_affect_structured_output_or_help() {
    for format in ["pretty", "plain", "json", "toml"] {
        let output = command()
            .env("DIVEBAR_COLORSCHEME", "missing-theme.toml")
            .args(["--color", "never", "--output", format, "overview"])
            .output()
            .unwrap();
        assert!(output.status.success());
        assert!(!output.stdout.contains(&0x1b));
        if format == "json" {
            serde_json::from_slice::<serde_json::Value>(&output.stdout).unwrap();
        }
        if format == "toml" {
            toml::from_str::<toml::Value>(&String::from_utf8(output.stdout).unwrap()).unwrap();
        }
    }
    for arg in ["--help", "--version"] {
        let output = command()
            .args([
                "--colorscheme",
                "missing-theme.toml",
                "--color",
                "never",
                arg,
            ])
            .output()
            .unwrap();
        assert!(output.status.success());
        assert!(!output.stdout.contains(&0x1b));
    }
    let output = command().args(["--color-depth", "32"]).output().unwrap();
    assert_eq!(output.status.code(), Some(2));
    assert!(String::from_utf8_lossy(&output.stderr).contains("invalid value"));
}
