//! Verified source references, one-drink scaling, and ingredient distinctions in the latest additions.

use divebar::{Catalog, Inventory};
use std::path::Path;

/// Load the shared catalog without consulting any private inventory.
fn catalog() -> Catalog {
    Catalog::from_directory(Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")).unwrap()
}

/// Every addition has an individual source, notes, and no more than six ingredients.
#[test]
fn further_sources_and_recipe_conventions() {
    let catalog = catalog();
    for id in [
        "rose",
        "kirsch-au-cafe",
        "champs-elysees",
        "ward-eight",
        "black-manhattan",
        "whiskey-smash",
        "golden-cadillac",
        "queens-park-swizzle",
        "champagne-cobbler",
        "amaretto-sour",
        "mezcal-negroni",
        "illegal",
    ] {
        let recipe = catalog.recipe(id).unwrap();
        assert_eq!(recipe.sources.len(), 1, "{id}");
        let prefix = if id == "illegal" {
            "https://iba-world.com/iba-cocktail/"
        } else {
            "https://www.liquor.com/"
        };
        assert!(recipe.sources[0].starts_with(prefix), "{id}");
        assert!(!recipe.notes.is_empty(), "{id}");
        assert!(recipe.ingredients.len() <= 6, "{id}");
    }
}

/// Kirsch discovers both new drinks, and the two-serving coffee recipe is correctly halved.
#[test]
fn kirsch_discovery_scaling_and_identity() {
    let catalog = catalog();
    let kirsch = catalog.ingredient("kirsch").unwrap();
    assert_eq!(kirsch.id, "kirschwasser");
    assert_eq!(
        catalog.ingredient("kirshwasser").unwrap().id,
        "kirschwasser"
    );
    assert_eq!(catalog.recipes_by_ingredient("kirschwasser").count(), 2);
    let cafe = catalog.recipe("kirsch-au-cafe").unwrap();
    assert_eq!(
        cafe.ingredients
            .iter()
            .map(|i| i.amount.as_str())
            .collect::<Vec<_>>(),
        ["0.5", "0.375", "0.375", "0.25", "0.25", "0.75"]
    );
    let inventory =
        Inventory::from_text("heering-cherry-liqueur\nmaraschino-liqueur\n", &catalog).unwrap();
    assert!(!inventory.has_ingredient("kirschwasser"));
    assert!(
        catalog
            .recipe("rose")
            .unwrap()
            .ingredients
            .iter()
            .any(|i| i.ingredient == "raspberry-syrup")
    );
    for id in ["kirsch-au-cafe", "amaretto-sour"] {
        let white = catalog
            .recipe(id)
            .unwrap()
            .ingredients
            .iter()
            .find(|i| i.ingredient == "egg-white")
            .unwrap();
        assert_eq!(white.preparation.as_deref(), Some("pasteurized"));
        assert_eq!(white.unit, "fl_oz");
    }
}

/// Ordinary supplies cannot silently satisfy source-specific strength, preparation, and product requirements.
#[test]
fn narrower_source_requirements_stay_narrow() {
    let catalog = catalog();
    let broad = Inventory::from_text(
        "bourbon\nsimple-syrup\nmezcal\nwhite-rum\njamaican-rum\naromatic-bitters\namaro\n",
        &catalog,
    )
    .unwrap();
    for id in [
        "cask-strength-bourbon",
        "rich-simple-syrup",
        "espadin-mezcal",
        "jamaican-overproof-white-rum",
        "angostura-bitters",
        "averna",
    ] {
        assert!(!broad.has_ingredient(id), "{id}");
    }
    let specific = Inventory::from_text("cask-strength-bourbon\nespadin-mezcal\njamaican-overproof-white-rum\nangostura-bitters\naverna\n", &catalog).unwrap();
    for id in [
        "bourbon",
        "mezcal",
        "white-rum",
        "jamaican-rum",
        "aromatic-bitters",
        "amaro",
    ] {
        assert!(specific.has_ingredient(id), "{id}");
    }
    let illegal = catalog.recipe("illegal").unwrap();
    assert_eq!(illegal.ingredients.len(), 6);
    assert!(
        !illegal
            .ingredients
            .iter()
            .any(|i| i.ingredient == "egg-white")
    );
}
