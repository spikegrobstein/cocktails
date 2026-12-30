//! Theme listing aliases, structured output, color policy, and catalog independence.

use std::{
    path::Path,
    process::{Command, Stdio},
};

/// Start outside any catalog with deliberately missing data/inventory/theme paths.
fn command(directory: &Path) -> Command {
    let mut command = Command::new(env!("CARGO_BIN_EXE_divebar"));
    command
        .current_dir(directory)
        .stdin(Stdio::null())
        .env("DIVEBAR_INGREDIENTS_DIR", "missing-ingredients")
        .env("DIVEBAR_RECIPES_DIR", "missing-recipes")
        .env("DIVEBAR_INVENTORY_FILE", "missing-inventory")
        .env("DIVEBAR_NO_INVENTORY", "false")
        .env("DIVEBAR_COLORSCHEME", "missing-theme.toml")
        .env_remove("DIVEBAR_COLOR_DEPTH");
    command
}

/// All aliases and option positions produce identical listings without data access.
#[test]
fn aliases_and_all_output_formats() {
    let directory = tempfile::tempdir().unwrap();
    for format in ["pretty", "plain", "json", "toml"] {
        let mut expected = None;
        for name in ["colorschemes", "colorscheme", "color"] {
            for arguments in [
                vec!["--color", "never", "--output", format, name],
                vec![name, "--output", format, "--color", "never"],
            ] {
                let output = command(directory.path()).args(arguments).output().unwrap();
                assert!(
                    output.status.success(),
                    "{}",
                    String::from_utf8_lossy(&output.stderr)
                );
                assert!(output.stderr.is_empty());
                assert!(!output.stdout.contains(&0x1b));
                if let Some(expected) = &expected {
                    assert_eq!(&output.stdout, expected);
                }
                expected = Some(output.stdout);
            }
        }
        let text = String::from_utf8(expected.unwrap()).unwrap();
        match format {
            "json" => {
                let value: serde_json::Value = serde_json::from_str(&text).unwrap();
                assert_eq!(value["kind"], "colorschemes");
                assert_eq!(value["colorschemes"][0]["name"], "catppuccin");
                assert_eq!(value["colorschemes"][1]["name"], "tokyonight");
                assert_eq!(value["colorschemes"][1]["is_default"], true);
                assert_eq!(value["colorschemes"].as_array().unwrap().len(), 2);
            }
            "toml" => {
                let value: toml::Value = toml::from_str(&text).unwrap();
                assert_eq!(value["kind"].as_str(), Some("colorschemes"));
                assert_eq!(value["colorschemes"].as_array().unwrap().len(), 2);
            }
            _ => {
                assert!(text.contains("Catppuccin Mocha") && text.contains("Tokyo Night"));
                assert!(text.contains("default") && text.contains("--colorscheme"));
            }
        }
    }
}

/// Pretty supports explicit color; machine/plain output never receives ANSI or OSC 8.
#[test]
fn colors_and_usage_errors() {
    let directory = tempfile::tempdir().unwrap();
    for format in ["plain", "json", "toml", "pretty"] {
        let output = command(directory.path())
            .args(["color", "--color", "always", "--output", format])
            .output()
            .unwrap();
        assert!(output.status.success());
        assert_eq!(output.stdout.contains(&0x1b), format == "pretty");
    }
    for alias in ["colorschemes", "colorscheme", "color"] {
        let help = command(directory.path())
            .args([alias, "--help"])
            .output()
            .unwrap();
        assert!(help.status.success());
        assert!(String::from_utf8_lossy(&help.stdout).contains("colorschemes"));
        let invalid = command(directory.path())
            .args([alias, "unexpected"])
            .output()
            .unwrap();
        assert_eq!(invalid.status.code(), Some(2));
    }
}
