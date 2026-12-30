//! Optional ingredient shopping metadata, serialization, and aggregate validation.

use divebar::{Catalog, Ingredient, StoreLink};

/// Build a minimal ingredient with no shopping defaults inferred from identity.
fn ingredient() -> Ingredient {
    toml::from_str("id='gin'\nname='Gin'").unwrap()
}

/// Legacy records stay unchanged; enabled metadata round-trips through both serializers.
#[test]
fn shopping_metadata_defaults_and_round_trips() {
    let mut ingredient = ingredient();
    assert!(!ingredient.store_search);
    assert!(ingredient.store_links.is_empty());
    let text = toml::to_string(&ingredient).unwrap();
    assert!(!text.contains("store_search") && !text.contains("store_links"));

    ingredient.store_search = true;
    ingredient.store_links.push(StoreLink {
        name: "Gin at Example".into(),
        url: "https://example.com/products/gin?size=750#details".into(),
    });
    Catalog::new(vec![ingredient.clone()], vec![]).unwrap();
    let text = toml::to_string(&ingredient).unwrap();
    assert_eq!(toml::from_str::<Ingredient>(&text).unwrap(), ingredient);
    let json = serde_json::to_string(&ingredient).unwrap();
    assert_eq!(
        serde_json::from_str::<Ingredient>(&json).unwrap(),
        ingredient
    );

    assert!(toml::from_str::<Ingredient>("id='gin'\nname='Gin'\nstore_search='true'").is_err());
    assert!(toml::from_str::<Ingredient>("id='gin'\nname='Gin'\nstore_links=[{name='Shop',url='https://example.com',unknown=true}]").is_err());
}

/// Both independently invalid fields are rejected, including unsafe URI schemes and controls.
#[test]
fn shopping_link_validation_boundaries() {
    for url in [
        "javascript:alert(1)",
        "file:///etc/passwd",
        "/relative",
        "https://",
        "https://user:pass@example.com",
        "https://example.com/\n",
        "https://example.com/\x1b",
    ] {
        let mut ingredient = ingredient();
        ingredient.store_links.push(StoreLink {
            name: "Shop".into(),
            url: url.into(),
        });
        assert!(Catalog::new(vec![ingredient], vec![]).is_err(), "{url:?}");
    }
    for name in ["", "  ", "Shop\nName", "Shop\x1b"] {
        let mut ingredient = ingredient();
        ingredient.store_links.push(StoreLink {
            name: name.into(),
            url: "https://example.com".into(),
        });
        assert!(Catalog::new(vec![ingredient], vec![]).is_err());
    }
    let mut ingredient = ingredient();
    ingredient.store_links.push(StoreLink {
        name: "A shop".into(),
        url: "http://example.com".into(),
    });
    Catalog::new(vec![ingredient], vec![]).unwrap();
}

/// The validator collects every bad label and URL across all parsed ingredient files.
#[test]
fn aggregate_store_link_errors() {
    let directory = tempfile::tempdir().unwrap();
    let ingredients = directory.path().join("ingredients");
    let recipes = directory.path().join("recipes");
    std::fs::create_dir(&ingredients).unwrap();
    std::fs::create_dir(&recipes).unwrap();
    for id in ["one", "two"] {
        let mut ingredient = ingredient();
        ingredient.id = id.into();
        ingredient.name = id.into();
        ingredient.store_links.push(StoreLink {
            name: "".into(),
            url: "javascript:bad".into(),
        });
        std::fs::write(
            ingredients.join(format!("{id}.toml")),
            toml::to_string(&ingredient).unwrap(),
        )
        .unwrap();
    }
    let report = Catalog::validate_directories(&ingredients, &recipes);
    assert_eq!(report.errors.len(), 4);
    assert!(
        report
            .errors
            .iter()
            .all(|error| error.message.starts_with("store link 1:"))
    );
    assert!(
        report
            .errors
            .iter()
            .any(|error| error.message.contains("name must"))
    );
    assert!(
        report
            .errors
            .iter()
            .any(|error| error.message.contains("URL must"))
    );
}
