//! Inventory command parsing, path precedence, loading, and non-terminal safeguards.

use std::{
    fs,
    path::Path,
    process::{Command, Output, Stdio},
};

/// Launch without a real terminal, with catalog locations independent from cwd.
fn command(directory: &Path) -> Command {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let mut command = Command::new(env!("CARGO_BIN_EXE_divebar"));
    command
        .current_dir(directory)
        .env("DIVEBAR_INGREDIENTS_DIR", root.join("ingredients"))
        .env("DIVEBAR_RECIPES_DIR", root.join("recipes"))
        .env_remove("DIVEBAR_INVENTORY_FILE")
        .env_remove("DIVEBAR_NO_INVENTORY")
        .env_remove("DIVEBAR_COLORSCHEME")
        .env_remove("DIVEBAR_COLOR_DEPTH")
        .stdin(Stdio::null());
    command
}

/// Non-terminal failures are clean errors without ANSI or changes to stdout.
fn assert_error(output: Output, expected: &str) {
    assert_eq!(output.status.code(), Some(1));
    assert!(output.stdout.is_empty());
    let error = String::from_utf8(output.stderr).unwrap();
    assert!(error.contains(expected), "{error}");
    assert!(!error.contains('\x1b'));
}

/// Help parses without a catalog or terminal and accepts only one optional filename.
#[test]
fn inventory_help_and_filename_parsing() {
    let directory = tempfile::tempdir().unwrap();
    let output = command(directory.path())
        .env("DIVEBAR_INGREDIENTS_DIR", "missing")
        .args(["--color", "never", "inventory", "--help"])
        .output()
        .unwrap();
    assert!(output.status.success());
    let help = String::from_utf8(output.stdout).unwrap();
    assert!(help.contains("[FILENAME]"));
    assert!(help.contains("--inventory-file"));
    assert!(!help.contains('\x1b'));
    let output = command(directory.path())
        .args(["--color", "never", "inventory", "one", "two"])
        .output()
        .unwrap();
    assert_eq!(output.status.code(), Some(2));
    assert!(String::from_utf8_lossy(&output.stderr).contains("unexpected argument"));
    assert!(fs::read_dir(directory.path()).unwrap().next().is_none());
}

/// Missing targets start empty, and all output/color settings still require a terminal.
#[test]
fn inventory_rejects_pipes_without_creating_files() {
    let directory = tempfile::tempdir().unwrap();
    for format in ["pretty", "plain", "json", "toml"] {
        for color in ["always", "never"] {
            assert_error(
                command(directory.path())
                    .args([
                        "--output",
                        format,
                        "--color",
                        color,
                        "inventory",
                        "new-stock.txt",
                    ])
                    .output()
                    .unwrap(),
                "inventory mode requires terminal",
            );
        }
    }
    assert_error(
        command(directory.path()).arg("inventory").output().unwrap(),
        "inventory mode requires terminal",
    );
    assert!(fs::read_dir(directory.path()).unwrap().next().is_none());
}

/// Editing loads the existing target even when browsing inventory is disabled.
#[test]
fn existing_inventory_is_loaded_and_validated() {
    let directory = tempfile::tempdir().unwrap();
    let path = directory.path().join("Inventory.txt");
    fs::write(&path, "# personal note\n#gin\nmint\n").unwrap();
    assert_error(
        command(directory.path()).arg("inventory").output().unwrap(),
        "inventory mode requires terminal",
    );
    fs::write(&path, "# gin\nunknown-active-id\n").unwrap();
    assert_error(
        command(directory.path())
            .args(["--no-inventory", "inventory"])
            .output()
            .unwrap(),
        "unknown-active-id",
    );
    assert_eq!(
        fs::read_to_string(path).unwrap(),
        "# gin\nunknown-active-id\n"
    );
}

/// Positional filename wins over global CLI/environment paths, never loading unrelated inventory.
#[test]
fn filename_precedence_is_independent_of_catalog_paths() {
    let directory = tempfile::tempdir().unwrap();
    fs::write(directory.path().join("Inventory.txt"), "invalid-default\n").unwrap();
    fs::write(
        directory.path().join("environment.txt"),
        "invalid-environment\n",
    )
    .unwrap();
    fs::write(directory.path().join("global.txt"), "invalid-global\n").unwrap();
    fs::write(directory.path().join("chosen.txt"), "# gin\nmint\n").unwrap();
    assert_error(
        command(directory.path())
            .env("DIVEBAR_INVENTORY_FILE", "environment.txt")
            .args(["inventory"])
            .output()
            .unwrap(),
        "invalid-environment",
    );
    for args in [
        vec!["--inventory-file", "global.txt", "inventory"],
        vec!["inventory", "--inventory-file", "global.txt"],
    ] {
        assert_error(
            command(directory.path())
                .env("DIVEBAR_INVENTORY_FILE", "environment.txt")
                .args(args)
                .output()
                .unwrap(),
            "invalid-global",
        );
    }
    assert_error(
        command(directory.path())
            .env("DIVEBAR_INVENTORY_FILE", "environment.txt")
            .args(["--inventory-file", "global.txt", "inventory", "chosen.txt"])
            .output()
            .unwrap(),
        "inventory mode requires terminal",
    );
    assert_error(
        command(directory.path())
            .args(["inventory", "--inventory-file", "new.txt"])
            .output()
            .unwrap(),
        "inventory mode requires terminal",
    );
    assert!(!directory.path().join("new.txt").exists());
}

/// Invalid themes and unsafe target types fail before raw mode.
#[test]
fn editor_reports_theme_and_target_errors() {
    let directory = tempfile::tempdir().unwrap();
    assert_error(
        command(directory.path())
            .args(["inventory", "--colorscheme", "missing-theme.toml"])
            .output()
            .unwrap(),
        "could not read colorscheme",
    );
    assert_error(
        command(directory.path())
            .args(["inventory", "."])
            .output()
            .unwrap(),
        "regular file",
    );
    #[cfg(unix)]
    {
        use std::os::unix::fs::symlink;

        fs::write(directory.path().join("original"), "mint\n").unwrap();
        symlink("original", directory.path().join("link")).unwrap();
        assert_error(
            command(directory.path())
                .args(["inventory", "link"])
                .output()
                .unwrap(),
            "regular file",
        );
        assert_eq!(
            fs::read_to_string(directory.path().join("original")).unwrap(),
            "mint\n"
        );
    }
}
