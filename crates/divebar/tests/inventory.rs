//! Inventory parsing, directional taxonomy matching, and availability regressions.

use std::{fs, path::Path};

use divebar::{Catalog, Inventory};

/// Load checked-in recipe and ingredient fixtures.
fn catalog() -> Catalog {
    Catalog::from_directory(Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")).unwrap()
}

/// Whitespace, CRLF, duplicates, blank lines, and comments have predictable behavior.
#[test]
fn parses_and_deduplicates_ids() {
    let catalog = catalog();
    let inventory =
        Inventory::from_text("# supplies\r\n gin \r\n\ncampari\ngin\n", &catalog).unwrap();
    assert_eq!(
        inventory.ingredient_ids().collect::<Vec<_>>(),
        ["campari", "gin"]
    );
    assert!(!inventory.has_ingredient("vodka"));
    assert!(
        Inventory::from_text("", &catalog)
            .unwrap()
            .ingredient_ids()
            .next()
            .is_none()
    );
    assert!(Inventory::from_text("coffee liqeur", &catalog).is_err());
    let error = Inventory::from_text("gin\nnot-real", &catalog).unwrap_err();
    assert!(error.to_string().contains("line 2"));
}

/// Specific products satisfy parents, but broader categories cannot satisfy products.
#[test]
fn respects_directional_categories_and_strengths() {
    let catalog = catalog();
    let inventory = Inventory::from_text("cointreau\nkahlua\nbourbon\ncynar-70", &catalog).unwrap();
    for id in ["triple-sec", "orange-liqueur", "coffee-liqueur", "whiskey"] {
        assert!(inventory.has_ingredient(id), "{id}");
    }
    for id in ["scotch", "rye", "cynar"] {
        assert!(!inventory.has_ingredient(id), "{id}");
    }
    let generic = Inventory::from_text("orange-liqueur", &catalog).unwrap();
    assert!(!generic.has_ingredient("cointreau"));
}

/// Complete requirements and explicit recipe alternatives determine availability.
#[test]
fn filters_recipes_by_all_requirements() {
    let catalog = catalog();
    let inventory = Inventory::from_text("rye\ncampari\nsweet-vermouth", &catalog).unwrap();
    assert!(inventory.can_make(catalog.recipe("boulevardier").unwrap()));
    assert!(!inventory.can_make(catalog.recipe("negroni").unwrap()));
    let coffee = Inventory::from_text("vodka\nkahlua", &catalog).unwrap();
    assert!(coffee.can_make(catalog.recipe("black-russian").unwrap()));
    assert!(!coffee.can_make(catalog.recipe("white-russian").unwrap()));
    assert!(inventory.clone().has_ingredient("rye"));
}

/// File errors retain paths, and malformed IDs include both path and line context.
#[test]
fn reports_file_errors() {
    let catalog = catalog();
    let directory = tempfile::tempdir().unwrap();
    let file = directory.path().join("Inventory.txt");
    assert!(
        Inventory::from_file(&file, &catalog)
            .unwrap_err()
            .to_string()
            .contains("Inventory.txt")
    );
    fs::write(&file, "missing").unwrap();
    let error = Inventory::from_file(&file, &catalog)
        .unwrap_err()
        .to_string();
    assert!(error.contains("Inventory.txt") && error.contains("line 1"));
    fs::write(&file, "gin").unwrap();
    assert!(
        Inventory::from_file(&file, &catalog)
            .unwrap()
            .has_ingredient("gin")
    );
}
