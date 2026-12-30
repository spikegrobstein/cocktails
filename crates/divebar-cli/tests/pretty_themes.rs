//! Standard pretty cards share TUI palettes while unstyled formats remain isolated.

use std::{path::Path, process::Command};

/// Deterministic repository process with explicit palette/capability environment control.
fn command() -> Command {
    let mut command = Command::new(env!("CARGO_BIN_EXE_divebar"));
    command
        .current_dir(Path::new(env!("CARGO_MANIFEST_DIR")).join("../.."))
        .env("DIVEBAR_NO_INVENTORY", "true")
        .env("COLORTERM", "truecolor");
    for key in [
        "DIVEBAR_INGREDIENTS_DIR",
        "DIVEBAR_RECIPES_DIR",
        "DIVEBAR_INVENTORY_FILE",
        "DIVEBAR_COLORSCHEME",
        "DIVEBAR_COLOR_DEPTH",
        "NO_COLOR",
    ] {
        command.env_remove(key);
    }
    command
}

/// Both built-ins use exact RGB roles, and custom files work through env/CLI selection.
#[test]
fn pretty_uses_builtin_and_custom_palettes() {
    for (scheme, background) in [
        ("tokyonight", "48;2;26;27;38"),
        ("catppuccin", "48;2;30;30;46"),
    ] {
        let output = command()
            .args([
                "--color",
                "always",
                "--color-depth",
                "truecolor",
                "--colorscheme",
                scheme,
                "overview",
            ])
            .output()
            .unwrap();
        assert!(output.status.success());
        let text = String::from_utf8(output.stdout).unwrap();
        assert!(text.contains(background), "{text:?}");
        assert!(text.contains("DIVEBAR") && text.contains("Recipes:"));
    }

    let directory = tempfile::tempdir().unwrap();
    let plugin = directory.path().join("custom.toml");
    let text = include_str!("../../divebar-tui/colorschemes/tokyonight.toml")
        .replace("#1a1b26", "#010203");
    std::fs::write(&plugin, text).unwrap();
    let output = command()
        .env("DIVEBAR_COLORSCHEME", &plugin)
        .args(["--color", "always", "overview"])
        .output()
        .unwrap();
    assert!(output.status.success());
    assert!(String::from_utf8_lossy(&output.stdout).contains("48;2;1;2;3"));

    let output = command()
        .env("DIVEBAR_COLORSCHEME", &plugin)
        .args([
            "overview",
            "--color",
            "always",
            "--colorscheme",
            "catppuccin",
        ])
        .output()
        .unwrap();
    assert!(output.status.success());
    assert!(String::from_utf8_lossy(&output.stdout).contains("48;2;30;30;46"));
}

/// Depth overrides and disabled-color policy apply equally outside the TUI.
#[test]
fn pretty_depths_and_no_color() {
    for depth in ["256", "16"] {
        let output = command()
            .args(["--color", "always", "--color-depth", depth, "overview"])
            .output()
            .unwrap();
        assert!(output.status.success());
        let text = String::from_utf8(output.stdout).unwrap();
        assert!(!text.contains(";2;"));
        assert!(text.contains(";5;"));
    }
    let output = command()
        .args([
            "--color",
            "never",
            "--color-depth",
            "truecolor",
            "--colorscheme",
            "catppuccin",
            "overview",
        ])
        .output()
        .unwrap();
    assert!(output.status.success());
    assert!(!output.stdout.contains(&0x1b));
    assert!(String::from_utf8_lossy(&output.stdout).contains('╭'));
}

/// Invalid pretty schemes fail cleanly; plain and machine output never load them.
#[test]
fn pretty_errors_do_not_contaminate_other_formats() {
    let output = command()
        .args([
            "--color",
            "never",
            "--colorscheme",
            "missing-theme.toml",
            "overview",
        ])
        .output()
        .unwrap();
    assert_eq!(output.status.code(), Some(1));
    assert!(output.stdout.is_empty());
    assert!(!output.stderr.contains(&0x1b));
    assert!(String::from_utf8_lossy(&output.stderr).contains("could not read colorscheme"));

    for format in ["plain", "json", "toml"] {
        let output = command()
            .args([
                "--color",
                "always",
                "--colorscheme",
                "missing-theme.toml",
                "--output",
                format,
                "overview",
            ])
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
}
