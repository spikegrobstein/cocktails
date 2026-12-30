//! Applejack recipes, product distinctions, and restored explicit Jack Rose alternatives.

use divebar::{Catalog, Inventory};
use std::path::Path;

/// Load checked-in data independently from private stock.
fn catalog() -> Catalog {
    Catalog::from_directory(Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")).unwrap()
}

/// Both supported bottles discover seven drinks, including the unchanged Jack Rose specification.
#[test]
fn applejack_recipes_are_indexed_and_sourced() {
    let catalog = catalog();
    for bottle in ["lairds-applejack", "lairds-applejack-86"] {
        let recipes: Vec<_> = catalog.recipes_by_ingredient(bottle).collect();
        assert_eq!(recipes.len(), 7, "{bottle}");
        for id in [
            "apple-car",
            "apple-snap",
            "applejack-alexander",
            "applejack-negroni",
            "applejack-old-fashioned",
            "applejack-sour",
            "jack-rose",
        ] {
            let recipe = recipes.iter().find(|r| r.id == id).unwrap();
            assert!(!recipe.sources.is_empty(), "{id}");
            assert!(!recipe.notes.is_empty(), "{id}");
            assert!(recipe.ingredients.len() <= 6, "{id}");
        }
    }
    let rose = catalog.recipe("jack-rose").unwrap();
    assert_eq!(rose.ingredients[0].ingredient, "calvados");
    assert_eq!(rose.ingredients[0].amount, "1.5");
    assert_eq!(rose.ingredients[1].amount, "0.75");
    assert_eq!(rose.ingredients[2].amount, "0.5");
    assert_eq!(
        catalog.ingredient("Laird's Applejack").unwrap().id,
        "lairds-applejack"
    );
}

/// The complete mixer set makes seven drinks with either bottle without implying Calvados ownership.
#[test]
fn explicit_bottle_alternatives_establish_availability() {
    let catalog = catalog();
    for bottle in ["lairds-applejack", "lairds-applejack-86"] {
        let inventory = Inventory::from_text(&format!("{bottle}\ncointreau\nlemon-juice\nginger-beer\nsweet-vermouth\ncampari\nsimple-syrup\nangostura-bitters\norange-bitters\nwhite-creme-de-cacao\nheavy-cream\ngrenadine\n"), &catalog).unwrap();
        assert!(inventory.has_ingredient("applejack"));
        assert!(!inventory.has_ingredient("calvados"));
        for recipe in catalog.recipes_by_ingredient(bottle) {
            assert!(inventory.can_make(recipe), "{}", recipe.id);
        }
    }
    let blended = Inventory::from_text("lairds-applejack\n", &catalog).unwrap();
    assert!(!blended.has_ingredient("brandy"));
    assert!(!blended.has_ingredient("lairds-applejack-86"));
    let generic = Inventory::from_text("applejack\n", &catalog).unwrap();
    assert!(!generic.has_ingredient("lairds-applejack"));
    assert!(!generic.has_ingredient("lairds-applejack-86"));
}

/// Site inconsistencies and supplied house methods stay visible rather than masquerading as exact imports.
#[test]
fn incomplete_source_pages_have_candid_notes() {
    let catalog = catalog();
    assert!(
        catalog
            .recipe("apple-car")
            .unwrap()
            .notes
            .iter()
            .any(|note| note.contains("0.5 oz"))
    );
    assert!(
        catalog
            .recipe("apple-snap")
            .unwrap()
            .notes
            .iter()
            .any(|note| note.contains("garbled"))
    );
    for id in [
        "apple-car",
        "apple-snap",
        "applejack-negroni",
        "applejack-old-fashioned",
    ] {
        assert!(
            catalog
                .recipe(id)
                .unwrap()
                .notes
                .iter()
                .any(|note| note.contains("catalog")),
            "{id}"
        );
    }
}
