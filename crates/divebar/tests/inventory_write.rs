//! Canonical inventory serialization and non-destructive file creation/replacement.

use std::{fs, io};

use divebar::{Catalog, CatalogError, Inventory};

/// A product/category relationship makes explicit-versus-derived stock testable.
fn catalog() -> Catalog {
    Catalog::new(
        vec![
            toml::from_str("id='gin'\nname='Gin'").unwrap(),
            toml::from_str("id='example-gin'\nname='Example Gin'\nparents=['gin']").unwrap(),
            toml::from_str("id='mint'\nname='Mint'").unwrap(),
        ],
        vec![],
    )
    .unwrap()
}

/// Exact IDs deduplicate and round-trip without adding ancestor categories.
#[test]
fn serialize_explicit_inventory_ids() {
    let catalog = catalog();
    let inventory = Inventory::from_ids(["mint", "example-gin", "mint"], &catalog).unwrap();
    assert!(inventory.has_ingredient("gin"));
    assert_eq!(inventory.to_text(), "example-gin\nmint\n");
    assert_eq!(
        Inventory::from_text(&inventory.to_text(), &catalog)
            .unwrap()
            .to_text(),
        inventory.to_text()
    );
    assert!(
        Inventory::from_ids(Vec::<String>::new(), &catalog)
            .unwrap()
            .to_text()
            .is_empty()
    );
    for id in ["unknown", "Gin", " gin", "gin\nmint", ""] {
        assert!(Inventory::from_ids([id], &catalog).is_err(), "{id:?}");
    }
}

/// Creating a new file and explicitly replacing it are separate authorized operations.
#[test]
fn create_and_replace_inventory_files() {
    let directory = tempfile::tempdir().unwrap();
    let path = directory.path().join("Inventory.txt");
    let catalog = catalog();
    let inventory = Inventory::from_ids(["mint"], &catalog).unwrap();
    inventory.write_file(&path, false).unwrap();
    assert_eq!(fs::read_to_string(&path).unwrap(), "mint\n");

    let replacement = Inventory::from_ids(["gin"], &catalog).unwrap();
    let error = replacement.write_file(&path, false).unwrap_err();
    assert!(
        matches!(error, CatalogError::Write { source, .. } if source.kind() == io::ErrorKind::AlreadyExists)
    );
    assert_eq!(fs::read_to_string(&path).unwrap(), "mint\n");
    replacement.write_file(&path, true).unwrap();
    assert_eq!(fs::read_to_string(&path).unwrap(), "gin\n");
    assert_eq!(fs::read_dir(directory.path()).unwrap().count(), 1);
}

/// Invalid target types and missing directories never destroy existing data.
#[test]
fn write_failures_preserve_targets() {
    let directory = tempfile::tempdir().unwrap();
    let inventory = Inventory::from_ids(["gin"], &catalog()).unwrap();
    assert!(inventory.write_file(directory.path(), true).is_err());
    assert!(
        inventory
            .write_file(directory.path().join("missing/Inventory.txt"), false)
            .is_err()
    );
    assert!(inventory.write_file("", false).is_err());
    assert_eq!(fs::read_dir(directory.path()).unwrap().count(), 0);
}

/// A symlink is never followed or replaced, and private output uses Unix 0600 permissions.
#[cfg(unix)]
#[test]
fn symlink_safety_and_private_permissions() {
    use std::os::unix::fs::{PermissionsExt, symlink};
    let directory = tempfile::tempdir().unwrap();
    let original = directory.path().join("original");
    let link = directory.path().join("link");
    fs::write(&original, "private user data").unwrap();
    symlink(&original, &link).unwrap();
    let inventory = Inventory::from_ids(["gin"], &catalog()).unwrap();
    assert!(inventory.write_file(&link, true).is_err());
    assert_eq!(fs::read_to_string(&original).unwrap(), "private user data");
    let output = directory.path().join("Inventory.txt");
    inventory.write_file(&output, false).unwrap();
    assert_eq!(
        fs::metadata(output).unwrap().permissions().mode() & 0o777,
        0o600
    );
}
