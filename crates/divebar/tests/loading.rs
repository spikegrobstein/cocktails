//! Filesystem loading, deterministic ordering, and contextual error reporting.

use std::{error::Error, fs, path::Path};

use divebar::{Catalog, CatalogError};
use tempfile::{TempDir, tempdir};

/// Create isolated, empty source directories for a catalog fixture.
fn fixture() -> TempDir {
    let root = tempdir().unwrap();
    fs::create_dir(root.path().join("ingredients")).unwrap();
    fs::create_dir(root.path().join("recipes")).unwrap();
    root
}

/// Write a minimal ingredient document into a fixture root.
fn write_ingredient(root: &Path, id: &str) {
    fs::write(
        root.join("ingredients").join(format!("{id}.toml")),
        format!("id = {id:?}\nname = {id:?}"),
    )
    .unwrap();
}

/// Write a complete one-ingredient recipe document into a fixture root.
fn write_recipe(root: &Path, id: &str) {
    fs::write(
        root.join("recipes").join(format!("{id}.toml")),
        format!(
            "id = {id:?}\nname = {id:?}\ningredients = [{{ ingredient = 'gin', amount = '2', unit = 'fl_oz' }}]\ninstructions = ['Stir.']"
        ),
    ).unwrap();
}

/// Filenames, rather than filesystem insertion order, determine record/result order.
#[test]
fn sorts_records_and_ignores_non_toml_entries() {
    let root = fixture();
    write_ingredient(root.path(), "vodka");
    write_ingredient(root.path(), "gin");
    write_recipe(root.path(), "z-drink");
    write_recipe(root.path(), "a-drink");
    fs::write(root.path().join("recipes/README.md"), "not TOML").unwrap();
    fs::create_dir(root.path().join("recipes/notes")).unwrap();
    let catalog = Catalog::from_directory(root.path()).unwrap();
    assert_eq!(catalog.ingredients()[0].id, "gin");
    assert_eq!(catalog.recipes()[0].id, "a-drink");
    assert_eq!(
        catalog
            .recipes_by_ingredient("gin")
            .map(|r| r.id.as_str())
            .collect::<Vec<_>>(),
        ["a-drink", "z-drink"]
    );
}

/// A missing source directory reports its path and retains the underlying error.
#[test]
fn missing_directory_has_context() {
    let root = tempdir().unwrap();
    let error = Catalog::from_directory(root.path()).unwrap_err();
    assert!(error.to_string().contains("ingredients"));
    assert!(error.source().is_some());
    match error {
        CatalogError::Read { path, .. } => assert_eq!(path, root.path().join("ingredients")),
        other => panic!("unexpected error: {other}"),
    }
}

/// The second source directory is required even if the first one is valid.
#[test]
fn missing_recipe_directory_has_context() {
    let root = tempdir().unwrap();
    fs::create_dir(root.path().join("ingredients")).unwrap();
    let error = Catalog::from_directory(root.path()).unwrap_err();
    assert!(matches!(error, CatalogError::Read { ref path, .. } if path.ends_with("recipes")));
}

/// Malformed TOML and unknown fields report the exact offending file.
#[test]
fn parse_errors_have_context() {
    for text in ["not = [valid", "id = 'bad'\nname = 'Bad'\nunknown = true"] {
        let root = fixture();
        let file = root.path().join("ingredients/bad.toml");
        fs::write(&file, text).unwrap();
        let error = Catalog::from_directory(root.path()).unwrap_err();
        assert!(error.source().is_some());
        assert!(error.to_string().contains("bad.toml"));
        assert!(matches!(error, CatalogError::Parse { path, .. } if path == file));
    }
}

/// File reads, not just directory reads, retain the offending path.
#[test]
fn unreadable_toml_entry_has_context() {
    let root = fixture();
    let file = root.path().join("ingredients/not-a-file.toml");
    fs::create_dir(&file).unwrap();
    let error = Catalog::from_directory(root.path()).unwrap_err();
    assert!(matches!(error, CatalogError::Read { path, .. } if path == file));
}

/// Document IDs must match their file stems for ingredients and recipes alike.
#[test]
fn filenames_must_match_ids() {
    for directory in ["ingredients", "recipes"] {
        let root = fixture();
        write_ingredient(root.path(), "gin");
        write_recipe(root.path(), "drink");
        let original = if directory == "ingredients" {
            "gin"
        } else {
            "drink"
        };
        fs::rename(
            root.path().join(directory).join(format!("{original}.toml")),
            root.path().join(directory).join("wrong.toml"),
        )
        .unwrap();
        let error = Catalog::from_directory(root.path()).unwrap_err();
        assert!(error.to_string().contains("wrong.toml"));
        assert!(matches!(error, CatalogError::InvalidData(_)));
        assert!(error.source().is_none());
    }
}

/// Source directories may legitimately contain no records.
#[test]
fn empty_directories_load() {
    let root = fixture();
    let catalog = Catalog::from_directory(root.path()).unwrap();
    assert!(catalog.ingredients().is_empty());
    assert!(catalog.recipes().is_empty());
}

/// Source directories may be supplied from unrelated parent directories.
#[test]
fn independently_configured_directories_load() {
    let first = fixture();
    let second = fixture();
    write_ingredient(first.path(), "gin");
    write_recipe(second.path(), "drink");
    let catalog = Catalog::from_directories(
        first.path().join("ingredients"),
        second.path().join("recipes"),
    )
    .unwrap();
    assert_eq!(catalog.ingredients()[0].id, "gin");
    assert_eq!(catalog.recipes()[0].id, "drink");
}
