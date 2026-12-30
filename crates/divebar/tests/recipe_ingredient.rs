//! Ingredient requirement parsing and representation tests.

use divebar::RecipeIngredient;

/// Amounts are strings and optional preparation/alternatives default cleanly.
#[test]
fn minimal_requirement() {
    let requirement: RecipeIngredient =
        toml::from_str("ingredient = 'gin'\namount = '0.75'\nunit = 'fl_oz'").unwrap();
    assert_eq!(requirement.ingredient, "gin");
    assert_eq!(requirement.amount, "0.75");
    assert_eq!(requirement.unit, "fl_oz");
    assert!(requirement.preparation.is_none());
    assert!(requirement.alternatives.is_empty());
}

/// Recipe-specific alternatives and preparation survive a TOML round trip.
#[test]
fn requirement_metadata() {
    let requirement: RecipeIngredient = toml::from_str(
        "ingredient = 'bourbon'\namount = '2'\nunit = 'fl_oz'\npreparation = 'chilled'\nalternatives = ['rye']",
    ).unwrap();
    assert_eq!(requirement.preparation.as_deref(), Some("chilled"));
    assert_eq!(requirement.alternatives, ["rye"]);
    assert_eq!(
        toml::from_str::<RecipeIngredient>(&toml::to_string(&requirement).unwrap()).unwrap(),
        requirement
    );
}

/// Numeric TOML amounts, missing units, and unrecognized fields are rejected.
#[test]
fn requirement_schema_is_strict() {
    for text in [
        "ingredient = 'gin'\namount = 0.75\nunit = 'fl_oz'",
        "ingredient = 'gin'\namount = '2'",
        "ingredient = 'gin'\namount = '2'\nunit = 'fl_oz'\nunknown = true",
    ] {
        assert!(toml::from_str::<RecipeIngredient>(text).is_err(), "{text}");
    }
}
