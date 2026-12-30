//! Directed substitution records and strict field requirements.

use divebar::Substitution;

/// A substitution retains both its target and the contextual caveat.
#[test]
fn substitution_round_trip() {
    let substitution: Substitution =
        toml::from_str("ingredient = 'rye'\nnotes = 'Spicier variation.'").unwrap();
    assert_eq!(substitution.ingredient, "rye");
    assert_eq!(substitution.notes, "Spicier variation.");
    assert_eq!(
        toml::from_str::<Substitution>(&toml::to_string(&substitution).unwrap()).unwrap(),
        substitution
    );
}

/// Target, caveat, and field spelling are mandatory.
#[test]
fn substitution_schema_is_strict() {
    for text in [
        "ingredient = 'rye'",
        "notes = 'Spicier.'",
        "ingredient = 'rye'\nnotes = 'Spicier.'\nratio = 1",
    ] {
        assert!(toml::from_str::<Substitution>(text).is_err(), "{text}");
    }
}
