//! Regression checks for the checked-in recipe box, ingredient mappings, and index.

use std::{collections::HashSet, fs, path::Path};

use divebar::Catalog;

/// Load the repository's catalog from its workspace-relative source directories.
fn catalog() -> Catalog {
    Catalog::from_directory(Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")).unwrap()
}

/// Traverse the already-validated category graph for a collection assertion.
fn ancestors(catalog: &Catalog, id: &str) -> HashSet<String> {
    let mut found = HashSet::new();
    let mut pending = vec![id.to_owned()];
    while let Some(current) = pending.pop() {
        let ingredient = catalog
            .ingredients()
            .iter()
            .find(|i| i.id == current)
            .unwrap();
        for parent in &ingredient.parents {
            if found.insert(parent.clone()) {
                pending.push(parent.clone());
            }
        }
    }
    found
}

/// Every drink remains a practical one-serving recipe with at most six ingredients.
#[test]
fn recipes_obey_collection_conventions() {
    let catalog = catalog();
    assert_eq!(catalog.recipes().len(), 200);
    for recipe in catalog.recipes() {
        assert!((1..=6).contains(&recipe.ingredients.len()), "{}", recipe.id);
        assert!(
            recipe
                .sources
                .iter()
                .all(|source| source.starts_with("https://"))
        );
        assert!(recipe.notes.iter().all(|note| !note.trim().is_empty()));
    }
}

/// Brand/category relationships do not collapse products into generic aliases.
#[test]
fn ingredient_mappings_preserve_distinctions() {
    let catalog = catalog();
    assert!(ancestors(&catalog, "cointreau").contains("triple-sec"));
    assert!(ancestors(&catalog, "cointreau").contains("orange-liqueur"));
    assert!(ancestors(&catalog, "kahlua").contains("coffee-liqueur"));
    assert!(!ancestors(&catalog, "grand-marnier").contains("triple-sec"));
    for id in ["bourbon", "rye", "scotch"] {
        assert!(ancestors(&catalog, id).contains("whiskey"));
    }
    assert!(!ancestors(&catalog, "cynar-70").contains("cynar"));
    let triple_sec = catalog
        .ingredients()
        .iter()
        .find(|i| i.id == "triple-sec")
        .unwrap();
    assert!(triple_sec.aliases.contains(&"triplesec".into()));
    let coffee = catalog
        .ingredients()
        .iter()
        .find(|i| i.id == "coffee-liqueur")
        .unwrap();
    assert!(coffee.aliases.contains(&"coffee liqeur".into()));
}

/// Prepared syrups retain ingredient-level instructions and substitution caveats.
#[test]
fn syrups_are_documented() {
    let catalog = catalog();
    for id in [
        "simple-syrup",
        "honey-syrup",
        "ginger-syrup",
        "raspberry-syrup",
    ] {
        let ingredient = catalog.ingredients().iter().find(|i| i.id == id).unwrap();
        assert!(!ingredient.instructions.is_empty(), "{id}");
    }
    for ingredient in catalog.ingredients() {
        assert!(
            ingredient
                .instructions
                .iter()
                .all(|step| !step.trim().is_empty())
        );
        assert!(
            ingredient
                .substitutions
                .iter()
                .all(|s| !s.notes.trim().is_empty())
        );
    }
}

/// GitHub's recipe index links to each recipe exactly once, with no stale paths.
#[test]
fn readme_indexes_every_recipe() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let readme = fs::read_to_string(root.join("README.md")).unwrap();
    let links: Vec<_> = readme
        .split("](")
        .skip(1)
        .map(|part| part.split(')').next().unwrap())
        .collect();
    for link in &links {
        assert!(root.join(link).exists(), "broken README link: {link}");
    }
    let recipe_links: Vec<_> = links
        .into_iter()
        .filter(|link| link.starts_with("recipes/") && link.ends_with(".toml"))
        .collect();
    assert_eq!(recipe_links.len(), 200);
    let unique: HashSet<_> = recipe_links.into_iter().collect();
    assert_eq!(unique.len(), 200);
    for recipe in catalog().recipes() {
        assert!(unique.contains(format!("recipes/{}.toml", recipe.id).as_str()));
    }
}

/// The source-based expansion retains citations and notes explaining adapted measures.
#[test]
fn sourced_expansion_retains_references() {
    let catalog = catalog();

    let referenced: Vec<_> = catalog
        .recipes()
        .iter()
        .filter(|recipe| !recipe.sources.is_empty())
        .collect();

    assert!(referenced.len() >= 104);

    for id in [
        "angel-face",
        "sazerac",
        "white-negroni",
        "breakfast-martini",
        "hugo",
    ] {
        let recipe = catalog.recipe(id).unwrap();

        assert!(!recipe.sources.is_empty(), "{id}");
        assert!(!recipe.notes.is_empty(), "{id}");
    }
}

/// Missing citations are limited to explicitly acknowledged house specifications.
#[test]
fn uncited_house_recipes_are_explicit() {
    let catalog = catalog();

    let mut uncited: Vec<_> = catalog
        .recipes()
        .iter()
        .filter(|recipe| recipe.sources.is_empty())
        .map(|recipe| {
            assert!(
                recipe
                    .notes
                    .iter()
                    .any(|note| note.contains("no independently verified")),
                "{} needs a source or a candid house-provenance note",
                recipe.id
            );

            recipe.id.as_str()
        })
        .collect();

    uncited.sort_unstable();

    assert_eq!(
        uncited,
        [
            "campari-and-tonic",
            "licor-43-sour",
            "peanut-butter-whiskey-sour",
            "rum-cynar-sour"
        ]
    );
}
