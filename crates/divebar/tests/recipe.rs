//! Recipe defaults, ordering, metadata, and one-drink format enforcement.

use divebar::Recipe;

/// Provide a small complete recipe fixture without optional metadata.
fn minimal() -> &'static str {
    r#"
id = "test"
name = "Test"
ingredients = [{ ingredient = "gin", amount = "2", unit = "fl_oz" }]
instructions = ["Add ice.", "Stir."]
"#
}

/// Ordered lists stay ordered and absent optional fields get empty defaults.
#[test]
fn minimal_recipe_defaults() {
    let recipe: Recipe = toml::from_str(minimal()).unwrap();
    assert_eq!(recipe.id, "test");
    assert_eq!(recipe.name, "Test");
    assert_eq!(recipe.ingredients[0].ingredient, "gin");
    assert_eq!(recipe.instructions, ["Add ice.", "Stir."]);
    assert!(recipe.description.is_none());
    assert!(recipe.notes.is_empty());
    assert!(recipe.sources.is_empty());
    assert_eq!(
        toml::from_str::<Recipe>(&toml::to_string(&recipe).unwrap()).unwrap(),
        recipe
    );
}

/// Descriptions, attribution URLs, and recipe notes deserialize at recipe scope.
#[test]
fn recipe_metadata() {
    let recipe: Recipe = toml::from_str(&format!(
        "description = 'A test.'\nsources = ['https://example.com']\nnotes = ['Serve cold.']\n{}",
        minimal()
    ))
    .unwrap();
    assert_eq!(recipe.description.as_deref(), Some("A test."));
    assert_eq!(recipe.sources, ["https://example.com"]);
    assert_eq!(recipe.notes, ["Serve cold."]);
}

/// Required fields cannot disappear and the removed servings field is rejected.
#[test]
fn recipe_schema_is_strict() {
    assert!(toml::from_str::<Recipe>("id = 'test'\nname = 'Test'").is_err());
    assert!(toml::from_str::<Recipe>(&format!("servings = 1\n{}", minimal())).is_err());
    assert!(toml::from_str::<Recipe>(&minimal().replace("instructions =", "steps =")).is_err());
}
