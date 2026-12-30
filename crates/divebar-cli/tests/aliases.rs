//! Command alias parity and help discoverability regressions.

use std::{path::Path, process::Command};

/// Execute an alias/canonical query against the repository with inventory disabled.
fn output(args: &[&str]) -> String {
    let result = Command::new(env!("CARGO_BIN_EXE_divebar"))
        .current_dir(Path::new(env!("CARGO_MANIFEST_DIR")).join("../.."))
        .env_remove("DIVEBAR_INGREDIENTS_DIR")
        .env_remove("DIVEBAR_RECIPES_DIR")
        .env_remove("DIVEBAR_INVENTORY_FILE")
        .env_remove("DIVEBAR_COLORSCHEME")
        .env_remove("DIVEBAR_COLOR_DEPTH")
        .env("DIVEBAR_NO_INVENTORY", "true")
        .args(["--color", "never", "--output", "json"])
        .args(args)
        .output()
        .unwrap();

    assert!(
        result.status.success(),
        "{}",
        String::from_utf8_lossy(&result.stderr)
    );

    String::from_utf8(result.stdout).unwrap()
}

/// Singular groups and `ls` aliases produce the same data as canonical spellings.
#[test]
fn list_aliases_match_canonical_commands() {
    for (plural, singular) in [("ingredients", "ingredient"), ("recipes", "recipe")] {
        let expected = output(&[plural, "list"]);

        for args in [[plural, "ls"], [singular, "list"], [singular, "ls"]] {
            assert_eq!(output(&args), expected);
        }
    }
}

/// Singular spellings also work for nested recipe lookup and non-list operations.
#[test]
fn singular_aliases_work_beyond_listing() {
    assert_eq!(
        output(&["ingredient", "recipe", "gin"]),
        output(&["ingredients", "recipes", "gin"]),
    );
    assert_eq!(
        output(&["ingredient", "drinks", "gin"]),
        output(&["ingredients", "recipes", "gin"]),
    );
    assert_eq!(
        output(&["recipe", "show", "negroni", "--no-similar"]),
        output(&["recipes", "show", "negroni", "--no-similar"]),
    );
    assert_eq!(
        output(&["ingredient", "search", "coffee"]),
        output(&["ingredients", "search", "coffee"]),
    );
}

/// Users can discover singular and list aliases from the relevant help pages.
#[test]
fn aliases_are_visible_in_help() {
    let root = output(&["--help"]);

    assert!(root.contains("[alias: ingredient]"));
    assert!(root.contains("[alias: recipe]"));

    for group in ["ingredients", "recipes"] {
        assert!(output(&[group, "--help"]).contains("[alias: ls]"));
    }
}
