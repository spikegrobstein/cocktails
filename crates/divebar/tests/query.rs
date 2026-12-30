//! Shared lookup, fuzzy search, category expansion, and similarity regressions.

use std::path::Path;

use divebar::Catalog;

/// Load the real collection to exercise realistic ingredient/name relationships.
fn catalog() -> Catalog {
    Catalog::from_directory(Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")).unwrap()
}

/// Aliases, spelling variants, punctuation, accents, and case resolve consistently.
#[test]
fn resolves_ingredient_identity() {
    let catalog = catalog();
    for (query, expected) in [
        ("Kahlua", "kahlua"),
        ("KAHLÚA", "kahlua"),
        ("triplesec", "triple-sec"),
        ("triple sec", "triple-sec"),
        ("coffee liqeur", "coffee-liqueur"),
        ("Cynar 70", "cynar-70"),
    ] {
        assert_eq!(catalog.ingredient(query).unwrap().id, expected);
    }
    assert!(catalog.ingredient("unknown").is_none());
    assert!(catalog.ingredient(" ").is_none());
    assert_eq!(catalog.ingredient("Cynar").unwrap().id, "cynar");
}

/// Ingredient fulltext-ish matching requires all tokens, including description terms.
#[test]
fn searches_ingredient_text() {
    let catalog = catalog();
    assert!(
        catalog
            .search_ingredients("coffee")
            .iter()
            .any(|i| i.id == "kahlua")
    );
    assert!(
        catalog
            .search_ingredients("equal honey")
            .iter()
            .any(|i| i.id == "honey-syrup")
    );
    assert!(
        catalog
            .search_ingredients("coffee impossiblezzzz")
            .is_empty()
    );
    assert!(catalog.search_ingredients("").is_empty());
}

/// Cocktail-name search recognizes typos without making single-record lookup fuzzy.
#[test]
fn searches_recipe_names_fuzzily() {
    let catalog = catalog();
    assert_eq!(catalog.search_recipes("negrnoi", 5)[0].id, "negroni");
    assert_eq!(catalog.search_recipes("Negroni", 5)[0].id, "negroni");
    assert!(
        catalog
            .search_recipes("sour", 100)
            .iter()
            .any(|r| r.id == "whiskey-sour")
    );
    assert!(catalog.search_recipes("", 5).is_empty());
    assert!(catalog.search_recipes("negroni", 0).is_empty());
    assert!(catalog.search_recipes("zzzzzzzzzzzzzzzz", 5).is_empty());
    assert!(catalog.recipe("negrnoi").is_none());
    assert_eq!(catalog.recipe("Bee's Knees").unwrap().id, "bees-knees");
    assert!(catalog.recipe(" ").is_none());
}

/// Category expansion follows parents while preserving exact-index semantics.
#[test]
fn category_search_is_explicit_and_deduplicated() {
    let catalog = catalog();
    let expanded = catalog.recipes_in_category("whiskey");
    assert!(expanded.iter().any(|r| r.id == "sin-cyn"));
    assert!(expanded.iter().any(|r| r.id == "manhattan"));
    assert!(
        !catalog
            .recipes_by_ingredient("whiskey")
            .any(|r| r.id == "sin-cyn")
    );
    let ids: std::collections::HashSet<_> = expanded.iter().map(|r| &r.id).collect();
    assert_eq!(ids.len(), expanded.len());
    assert!(catalog.recipes_in_category("unknown").is_empty());
    assert!(
        catalog
            .recipes_in_category("cynar")
            .iter()
            .all(|r| r.id != "cynar-sour")
    );
}

/// Negroni relatives rank nearby with deterministic, specific ingredient explanations.
#[test]
fn recommends_explainable_similar_drinks() {
    let catalog = catalog();
    let matches = catalog.similar_recipes("negroni", 5);
    assert!(matches.iter().any(|m| m.recipe.id == "mezcal-negroni"));
    assert!(matches.iter().all(|m| m.recipe.id != "negroni"));
    assert!(
        matches
            .iter()
            .all(|m| m.score > 0.0 && m.score <= 1.0 && !m.reasons.is_empty())
    );
    assert!(
        matches
            .windows(2)
            .all(|pair| pair[0].score >= pair[1].score)
    );
    let again = catalog.similar_recipes("negroni", 5);
    assert_eq!(
        matches.iter().map(|m| &m.recipe.id).collect::<Vec<_>>(),
        again.iter().map(|m| &m.recipe.id).collect::<Vec<_>>()
    );
    let all_matches = catalog.similar_recipes("negroni", catalog.recipes().len());
    let boulevardier = all_matches
        .iter()
        .find(|m| m.recipe.id == "boulevardier")
        .unwrap();
    assert!(boulevardier.reasons[0].contains("Campari"));
    assert!(boulevardier.reasons[0].contains("Sweet vermouth"));
    assert!(catalog.similar_recipes("unknown", 5).is_empty());
    assert!(catalog.similar_recipes("negroni", 0).is_empty());
}

/// Empty catalogs expose the same safe, empty query behavior as nonmatching searches.
#[test]
fn empty_catalog_queries() {
    let catalog = Catalog::new(vec![], vec![]).unwrap();
    assert!(catalog.ingredient("gin").is_none());
    assert!(catalog.recipe("negroni").is_none());
    assert!(catalog.search_ingredients("gin").is_empty());
    assert!(catalog.search_recipes("negroni", 10).is_empty());
    assert!(catalog.similar_recipes("negroni", 10).is_empty());
}

/// Exact usage counts match the index and respect optional inventory filtering.
#[test]
fn ingredient_usage_counts_are_unique_and_inventory_aware() {
    let catalog = catalog();

    for ingredient in catalog.ingredients() {
        assert_eq!(
            catalog.ingredient_recipe_count(&ingredient.id, None),
            catalog.recipes_by_ingredient(&ingredient.id).count(),
        );
    }

    let inventory =
        divebar::Inventory::from_text("gin\ncampari\nsweet-vermouth", &catalog).unwrap();

    assert_eq!(catalog.ingredient_recipe_count("gin", Some(&inventory)), 1);
    assert_eq!(
        catalog.ingredient_recipe_count("campari", Some(&inventory)),
        2
    );
    assert_eq!(
        catalog.ingredient_recipe_count("sweet-vermouth", Some(&inventory)),
        1
    );
    assert_eq!(
        catalog.ingredient_recipe_count("bourbon", Some(&inventory)),
        0
    );
    assert_eq!(catalog.ingredient_recipe_count("unknown", None), 0);
    assert_eq!(catalog.ingredient_recipe_count("liqueur", None), 0);
}
