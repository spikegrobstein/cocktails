//! Ingredient deserialization defaults, metadata, and schema strictness.

use divebar::Ingredient;

/// Minimal definitions default all optional collections and descriptions.
#[test]
fn minimal_ingredient_defaults() {
    let ingredient: Ingredient = toml::from_str("id = 'gin'\nname = 'Gin'").unwrap();
    assert_eq!(ingredient.id, "gin");
    assert_eq!(ingredient.name, "Gin");
    assert!(ingredient.description.is_none());
    assert!(ingredient.aliases.is_empty());
    assert!(ingredient.parents.is_empty());
    assert!(ingredient.notes.is_empty());
    assert!(ingredient.substitutions.is_empty());
    assert!(ingredient.instructions.is_empty());
    let encoded = toml::to_string(&ingredient).unwrap();
    assert_eq!(encoded.lines().count(), 2);
}

/// Every metadata field is preserved, including Unicode and directed substitutions.
#[test]
fn full_ingredient_metadata() {
    let ingredient: Ingredient = toml::from_str(
        r#"
id = "kahlua"
name = "Kahlúa"
aliases = ["Kahlua"]
parents = ["coffee-liqueur"]
description = "Coffee liqueur."
notes = ["Adjust sweetness."]
instructions = ["Chill before use."]
substitutions = [{ ingredient = "coffee-liqueur", notes = "Check strength." }]
"#,
    )
    .unwrap();
    assert_eq!(ingredient.name, "Kahlúa");
    assert_eq!(ingredient.aliases, ["Kahlua"]);
    assert_eq!(ingredient.parents, ["coffee-liqueur"]);
    assert_eq!(ingredient.description.as_deref(), Some("Coffee liqueur."));
    assert_eq!(ingredient.notes, ["Adjust sweetness."]);
    assert_eq!(ingredient.instructions, ["Chill before use."]);
    assert_eq!(ingredient.substitutions[0].ingredient, "coffee-liqueur");
    assert_eq!(ingredient.substitutions[0].notes, "Check strength.");
    assert_eq!(ingredient.clone(), ingredient);
    assert!(format!("{ingredient:?}").contains("Kahlúa"));
}

/// Misspelled fields, omitted required fields, and incorrectly typed values fail.
#[test]
fn ingredient_schema_is_strict() {
    for text in [
        "id = 'gin'",
        "name = 'Gin'",
        "id = 'gin'\nname = 'Gin'\naliasses = []",
        "id = 'gin'\nname = 'Gin'\naliases = 'juniper'",
    ] {
        assert!(toml::from_str::<Ingredient>(text).is_err(), "{text}");
    }
}
