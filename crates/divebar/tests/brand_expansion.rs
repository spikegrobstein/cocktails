//! Brand-source additions retain provenance, canonical ingredients, and useful search behavior.

use std::path::Path;

use divebar::{Catalog, Inventory};

/// Load the checked-in catalog without any private inventory file.
fn catalog() -> Catalog {
    Catalog::from_directory(Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")).unwrap()
}

/// Each new Licor 43 drink keeps its individual source and adaptation notes.
#[test]
fn licor_43_recipes_are_sourced_and_discoverable() {
    let catalog = catalog();
    let indexed: Vec<_> = catalog
        .recipes_by_ingredient("licor-43")
        .map(|r| r.id.as_str())
        .collect();
    for id in [
        "balon-43",
        "blanco-43",
        "caipiroska-43",
        "cold-brew-43",
        "espresso-43",
        "ginger-43",
        "hot-apple-pie-43",
        "ibiza-43-spritz",
        "maracuya-43",
        "pink-panther-43",
        "spanish-margarita-43",
        "spritz-43",
    ] {
        let recipe = catalog.recipe(id).unwrap();
        assert!(indexed.contains(&id), "{id}");
        assert_eq!(recipe.sources.len(), 1, "{id}");
        assert!(
            recipe.sources[0].starts_with("https://licor43.com/cocktails/"),
            "{id}"
        );
        assert!(!recipe.notes.is_empty(), "{id}");
        assert!(recipe.ingredients.len() <= 6, "{id}");
    }
    assert!(
        catalog
            .fuzzy_recipes("Licor 43", catalog.recipes().len())
            .iter()
            .any(|r| r.id == "cold-brew-43")
    );
    assert!(catalog.recipe("licor-43-sour").unwrap().sources.is_empty());
    assert_eq!(
        catalog.recipe("licor-43-sour").unwrap().ingredients.len(),
        3
    );
}

/// Related mixers are not interchangeable identities, and products satisfy wine categories.
#[test]
fn mixers_and_sparkling_wine_keep_directional_availability() {
    let catalog = catalog();
    let juice = Inventory::from_text("licor-43\npassion-fruit-puree\n", &catalog).unwrap();
    assert!(!juice.can_make(catalog.recipe("maracuya-43").unwrap()));
    let juice = Inventory::from_text("licor-43\npassion-fruit-juice\n", &catalog).unwrap();
    assert!(juice.can_make(catalog.recipe("maracuya-43").unwrap()));
    let products = Inventory::from_text("champagne\nprosecco\n", &catalog).unwrap();
    assert!(products.has_ingredient("sparkling-wine"));
    let category = Inventory::from_text("sparkling-wine\n", &catalog).unwrap();
    assert!(!category.has_ingredient("champagne"));
    assert!(!category.has_ingredient("prosecco"));
    let hot = catalog.recipe("hot-apple-pie-43").unwrap();
    assert!(
        hot.notes
            .iter()
            .any(|note| note.contains("conflicting ounce"))
    );
}

/// New Skrewball drinks keep brand attribution, scaling notes, and exact product references.
#[test]
fn skrewball_recipes_are_sourced_and_discoverable() {
    let catalog = catalog();
    let indexed: Vec<_> = catalog
        .recipes_by_ingredient("skrewball")
        .map(|r| r.id.as_str())
        .collect();
    for id in [
        "nutty-russian",
        "california-bulldog",
        "island-of-misfits",
        "skrewball-gold-rush",
        "misfit-manhattan",
        "tea-off-palmer",
        "skrewball-azalea",
        "skrewball-pineapple-margarita",
        "peanut-butter-espresso-martini",
        "the-flurry",
        "misfit-bonfire",
        "the-skrew-dolph",
        "skrewged",
        "skrewed-up-irish-coffee",
        "the-king",
        "peanut-butter-and-jealous",
    ] {
        let recipe = catalog.recipe(id).unwrap();
        assert!(indexed.contains(&id), "{id}");
        assert_eq!(recipe.sources.len(), 1, "{id}");
        assert!(
            recipe.sources[0].starts_with("https://www.skrewballwhiskey.com/"),
            "{id}"
        );
        assert!(
            recipe.notes.iter().any(|note| note.contains("per part")),
            "{id}"
        );
        assert!(recipe.ingredients.len() <= 6, "{id}");
    }
    assert_eq!(indexed.len(), 17);
    assert!(
        catalog
            .fuzzy_recipes("Skrewball", catalog.recipes().len())
            .iter()
            .any(|r| r.id == "island-of-misfits")
    );
    assert!(
        catalog
            .recipe("peanut-butter-whiskey-sour")
            .unwrap()
            .sources
            .is_empty()
    );
}

/// Named products do not become equivalent aliases for their broader categories.
#[test]
fn brand_products_and_prepared_mixers_remain_distinct() {
    let catalog = catalog();
    let gold = catalog.recipe("skrewball-gold-rush").unwrap();
    assert!(
        gold.ingredients
            .iter()
            .any(|i| i.ingredient == "jeffersons-bourbon")
    );
    let generic =
        Inventory::from_text("skrewball\nbourbon\nlemon-juice\nhoney-syrup\n", &catalog).unwrap();
    assert!(!generic.can_make(gold));
    let product = Inventory::from_text(
        "skrewball\njeffersons-bourbon\nlemon-juice\nhoney-syrup\n",
        &catalog,
    )
    .unwrap();
    assert!(product.can_make(gold));
    assert!(product.has_ingredient("bourbon"));
    let milk = Inventory::from_text("milk\nheavy-cream\nbrewed-coffee\n", &catalog).unwrap();
    for id in [
        "half-and-half",
        "whipped-cream",
        "chocolate-milk",
        "cold-brew-coffee",
    ] {
        assert!(!milk.has_ingredient(id), "{id}");
    }
    let manhattan = catalog.recipe("misfit-manhattan").unwrap();
    assert_eq!(manhattan.ingredients[0].amount, "1.5");
    assert_eq!(manhattan.ingredients[2].amount, "0.125");
    let eggnog = catalog.recipe("skrewged").unwrap();
    assert_eq!(eggnog.ingredients[1].amount, "3");
    assert!(
        eggnog
            .notes
            .iter()
            .any(|note| note.contains("older holiday article"))
    );
}
