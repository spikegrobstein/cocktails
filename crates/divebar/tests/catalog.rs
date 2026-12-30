//! Catalog invariants and full-collection index integration tests.

use std::path::{Path, PathBuf};

use divebar::{Catalog, Ingredient, Recipe};

/// Construct a minimal ingredient fixture from the same TOML shape as source data.
fn ingredient(id: &str) -> Ingredient {
    toml::from_str(&format!("id = {id:?}\nname = {id:?}")).unwrap()
}

/// Construct a recipe with both repeated ingredients and an explicit alternative.
fn recipe() -> Recipe {
    toml::from_str(
        r#"
id = "test-drink"
name = "Test drink"
ingredients = [
  { ingredient = "bourbon", alternatives = ["rye"], amount = "1.5", unit = "fl_oz" },
  { ingredient = "bourbon", amount = "0.25", unit = "fl_oz" },
]
instructions = ["Stir with ice."]
"#,
    )
    .unwrap()
}

#[test]
/// Exact-ID lookup includes alternatives, deduplicates, and stays case-sensitive.
fn index_includes_explicit_alternatives_without_duplicates() {
    let catalog = Catalog::new(
        vec![ingredient("bourbon"), ingredient("rye")],
        vec![recipe()],
    )
    .unwrap();
    assert_eq!(catalog.recipes_by_ingredient("bourbon").count(), 1);
    assert_eq!(catalog.recipes_by_ingredient("rye").count(), 1);
    assert_eq!(catalog.recipes_by_ingredient("unknown").count(), 0);
    assert_eq!(catalog.recipes_by_ingredient("Bourbon").count(), 0);
}

#[test]
/// Dangling recipe references and duplicate entity IDs prevent index construction.
fn rejects_unknown_references_and_duplicate_ids() {
    assert!(Catalog::new(vec![ingredient("bourbon")], vec![recipe()]).is_err());
    assert!(Catalog::new(vec![ingredient("bourbon"), ingredient("bourbon")], vec![]).is_err());
    assert!(
        Catalog::new(
            vec![ingredient("bourbon"), ingredient("rye")],
            vec![recipe(), recipe()]
        )
        .is_err()
    );
}

#[test]
/// Amount validation rejects nondecimal, nonpositive, or incomplete representations.
fn validates_decimal_amounts() {
    for amount in [
        "0", "-1", "1/2", "NaN", "1.", ".5", "1.2.3", "", "0.000", " 1", "+1", "1e2", "１",
    ] {
        let mut drink = recipe();
        drink.ingredients[0].amount = amount.into();
        assert!(
            Catalog::new(vec![ingredient("bourbon"), ingredient("rye")], vec![drink]).is_err(),
            "{amount:?} should be rejected"
        );
    }
}

#[test]
/// Parent references must exist and must not form a cycle.
fn rejects_cycles_and_unknown_taxonomy_references() {
    let mut bourbon = ingredient("bourbon");
    bourbon.parents.push("whiskey".into());
    assert!(Catalog::new(vec![bourbon.clone()], vec![]).is_err());
    let mut whiskey = ingredient("whiskey");
    whiskey.parents.push("bourbon".into());
    assert!(Catalog::new(vec![bourbon, whiskey], vec![]).is_err());
    let mut self_parent = ingredient("self-parent");
    self_parent.parents.push("self-parent".into());
    assert!(Catalog::new(vec![self_parent], vec![]).is_err());
}

#[test]
/// An explicitly empty catalog supports all read-only accessors and empty lookups.
fn empty_catalog_is_valid() {
    let catalog = Catalog::new(vec![], vec![]).unwrap();
    assert!(catalog.ingredients().is_empty());
    assert!(catalog.recipes().is_empty());
    assert_eq!(catalog.recipes_by_ingredient("gin").count(), 0);
}

#[test]
/// The real collection loads and its index agrees with a scan for every ingredient.
fn loads_the_entire_recipe_box() {
    let catalog = Catalog::from_directory(repository_root()).unwrap();
    assert_eq!(catalog.recipes().len(), 212);
    let sin_cyn = catalog
        .recipes_by_ingredient("cynar")
        .find(|recipe| recipe.id == "sin-cyn")
        .expect("Sin Cyn should be indexed under regular Cynar");
    assert_eq!(sin_cyn.ingredients.len(), 3);
    assert!(
        catalog
            .recipes_by_ingredient("cynar-70")
            .all(|r| r.id != "sin-cyn")
    );
    for ingredient in catalog.ingredients() {
        let indexed: Vec<_> = catalog
            .recipes_by_ingredient(&ingredient.id)
            .map(|r| &r.id)
            .collect();
        let scanned: Vec<_> = catalog
            .recipes()
            .iter()
            .filter(|r| {
                r.ingredients.iter().any(|i| {
                    i.ingredient == ingredient.id || i.alternatives.contains(&ingredient.id)
                })
            })
            .map(|r| &r.id)
            .collect();
        assert_eq!(indexed, scanned, "index mismatch for {}", ingredient.id);
    }
}

#[test]
/// Both main document types preserve every field through serialization.
fn data_types_round_trip_toml() {
    let catalog = Catalog::from_directory(repository_root()).unwrap();
    for ingredient in catalog.ingredients() {
        let encoded = toml::to_string(ingredient).unwrap();
        assert_eq!(&toml::from_str::<Ingredient>(&encoded).unwrap(), ingredient);
    }
    for recipe in catalog.recipes() {
        let encoded = toml::to_string(recipe).unwrap();
        assert_eq!(&toml::from_str::<Recipe>(&encoded).unwrap(), recipe);
    }
}

/// Locate the checked-in data relative to this workspace member's manifest.
fn repository_root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")
}

/// Identity checks reject blank names and non-kebab-case IDs for both entity types.
#[test]
fn rejects_invalid_identities() {
    for id in [
        "", "Bad", "-bad", "bad-", "bad--id", "bad id", "café", "bad_id",
    ] {
        let mut value = ingredient("bourbon");
        value.id = id.into();
        assert!(Catalog::new(vec![value], vec![]).is_err(), "{id:?}");
        let mut drink = recipe();
        drink.id = id.into();
        assert!(Catalog::new(vec![ingredient("bourbon"), ingredient("rye")], vec![drink]).is_err());
    }
    let mut value = ingredient("bourbon");
    value.name = " \n".into();
    assert!(Catalog::new(vec![value], vec![]).is_err());
    let mut drink = recipe();
    drink.name.clear();
    assert!(Catalog::new(vec![ingredient("bourbon"), ingredient("rye")], vec![drink]).is_err());
}

/// Empty ingredient lists, empty steps, and blank individual steps are invalid.
#[test]
fn rejects_incomplete_recipes() {
    for mode in 0..3 {
        let mut drink = recipe();
        match mode {
            0 => drink.ingredients.clear(),
            1 => drink.instructions.clear(),
            _ => drink.instructions.push(" \t".into()),
        }
        assert!(Catalog::new(vec![ingredient("bourbon"), ingredient("rye")], vec![drink]).is_err());
    }
}

/// All supported units and decimal formats work; unsupported units do not.
#[test]
fn validates_units_and_positive_decimals() {
    for unit in ["fl_oz", "dash", "leaf", "inch", "piece", "tsp"] {
        for amount in ["1", "0.25", "0.375", "12.5", "0.0001"] {
            let mut drink = recipe();
            drink.ingredients[0].amount = amount.into();
            drink.ingredients[0].unit = unit.into();
            assert!(
                Catalog::new(vec![ingredient("bourbon"), ingredient("rye")], vec![drink]).is_ok()
            );
        }
    }
    for unit in ["", "oz", "unknown"] {
        let mut drink = recipe();
        drink.ingredients[0].unit = unit.into();
        assert!(Catalog::new(vec![ingredient("bourbon"), ingredient("rye")], vec![drink]).is_err());
    }
}

/// Missing substitution targets fail even when there are no recipes to index.
#[test]
fn validates_substitution_targets() {
    let mut value = ingredient("bourbon");
    value.substitutions.push(divebar::Substitution {
        ingredient: "missing".into(),
        notes: "Different flavor.".into(),
    });
    assert!(Catalog::new(vec![value], vec![]).is_err());
}

/// Categories and general substitutions do not silently expand exact-ID results.
#[test]
fn exact_index_does_not_expand_relationships() {
    let mut bourbon = ingredient("bourbon");
    bourbon.parents.push("whiskey".into());
    bourbon.substitutions.push(divebar::Substitution {
        ingredient: "scotch".into(),
        notes: "An experimental variation.".into(),
    });
    let catalog = Catalog::new(
        vec![
            bourbon,
            ingredient("rye"),
            ingredient("whiskey"),
            ingredient("scotch"),
        ],
        vec![recipe()],
    )
    .unwrap();
    assert_eq!(catalog.recipes_by_ingredient("bourbon").count(), 1);
    assert_eq!(catalog.recipes_by_ingredient("whiskey").count(), 0);
    assert_eq!(catalog.recipes_by_ingredient("scotch").count(), 0);
}

/// Cloned catalogs keep an independent, valid copy of lists and index positions.
#[test]
fn cloned_catalog_retains_index() {
    let catalog = Catalog::new(
        vec![ingredient("bourbon"), ingredient("rye")],
        vec![recipe()],
    )
    .unwrap();
    let cloned = catalog.clone();
    drop(catalog);
    assert_eq!(
        cloned.recipes_by_ingredient("rye").next().unwrap().id,
        "test-drink"
    );
    assert!(format!("{cloned:?}").contains("test-drink"));
}

/// Ingredient lookup cannot silently choose between two identities sharing an alias.
#[test]
fn rejects_ambiguous_names_and_empty_aliases() {
    let mut first = ingredient("first");
    first.aliases.push("Café".into());
    let mut second = ingredient("second");
    second.aliases.push("cafe".into());
    assert!(Catalog::new(vec![first, second], vec![]).is_err());
    let mut value = ingredient("gin");
    value.aliases.push(" --- ".into());
    assert!(Catalog::new(vec![value], vec![]).is_err());
}

/// Ingredient advice must not be blank and substitutions cannot target themselves.
#[test]
fn validates_ingredient_advice() {
    for mode in 0..4 {
        let mut value = ingredient("gin");
        match mode {
            0 => value.instructions.push(" ".into()),
            1 => value.notes.push(" ".into()),
            _ => value.substitutions.push(divebar::Substitution {
                ingredient: if mode == 2 { "gin" } else { "vodka" }.into(),
                notes: if mode == 2 { "Variation" } else { " " }.into(),
            }),
        }
        assert!(Catalog::new(vec![value, ingredient("vodka")], vec![]).is_err());
    }
}

/// The catalog enforces the recipe box's six-ingredient limit, not just its data tests.
#[test]
fn rejects_overcomplicated_recipes() {
    let mut drink = recipe();
    drink.ingredients = vec![drink.ingredients[0].clone(); 7];
    assert!(Catalog::new(vec![ingredient("bourbon"), ingredient("rye")], vec![drink]).is_err());
}
