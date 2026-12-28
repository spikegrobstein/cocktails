//! Browser-style fuzzy discovery includes aliases/relationships without altering recipes.

use std::path::Path;

use divebar::Catalog;

/// Load the real catalog to exercise products, categories, and curated substitutions.
fn catalog() -> Catalog {
    Catalog::from_directory(Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")).unwrap()
}

/// Names, spelling aliases, accents, typos, and compact abbreviations are searchable.
#[test]
fn fuzzy_identity_searches() {
    let catalog = catalog();

    assert_eq!(catalog.fuzzy_ingredients("KAHLÚA", 5)[0].id, "kahlua");
    assert_eq!(catalog.fuzzy_recipes("negrnoi", 5)[0].id, "negroni");
    assert!(
        catalog
            .fuzzy_recipes("blvd", 200)
            .iter()
            .any(|recipe| recipe.id == "boulevardier")
    );
    assert!(
        catalog
            .fuzzy_ingredients("cofee liqeur", 154)
            .iter()
            .any(|i| i.id == "coffee-liqueur")
    );
}

/// Generic recipe requirements are discoverable by product aliases and substitution names.
#[test]
fn fuzzy_related_ingredient_searches() {
    let catalog = catalog();

    assert!(
        catalog
            .fuzzy_recipes("Kahlua", 200)
            .iter()
            .any(|r| r.id == "black-russian")
    );
    assert!(
        catalog
            .fuzzy_ingredients("Scotch", 154)
            .iter()
            .any(|i| i.id == "bourbon")
    );
    assert!(
        !catalog
            .fuzzy_ingredients("Kahlua", 154)
            .iter()
            .any(|i| i.id == "campari")
    );
    assert!(
        !catalog
            .recipes_by_ingredient("kahlua")
            .any(|r| r.id == "black-russian")
    );
}

/// Empty/unknown queries, limits, and repeated executions behave deterministically.
#[test]
fn fuzzy_boundaries_and_ordering() {
    let catalog = catalog();

    assert!(catalog.fuzzy_recipes("", 10).is_empty());
    assert!(catalog.fuzzy_ingredients(" ", 10).is_empty());
    assert!(catalog.fuzzy_recipes("gin", 0).is_empty());
    assert!(catalog.fuzzy_ingredients("gin", 0).is_empty());
    assert!(catalog.fuzzy_recipes("zzzzzzzzzz", 10).is_empty());
    assert!(
        catalog
            .fuzzy_ingredients("coffee zzzzzzzzzzz", 10)
            .is_empty()
    );
    assert_eq!(catalog.fuzzy_recipes("gin", 1).len(), 1);

    let first: Vec<_> = catalog
        .fuzzy_recipes("rum", 200)
        .iter()
        .map(|r| &r.id)
        .collect();
    let second: Vec<_> = catalog
        .fuzzy_recipes("rum", 200)
        .iter()
        .map(|r| &r.id)
        .collect();

    assert_eq!(first, second);

    let empty = Catalog::new(vec![], vec![]).unwrap();

    assert!(empty.fuzzy_ingredients("gin", 10).is_empty());
    assert!(empty.fuzzy_recipes("gin", 10).is_empty());
}
